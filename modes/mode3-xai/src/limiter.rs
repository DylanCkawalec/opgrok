//! Token bucket + capped exponential backoff, in integer milli-units so the Rust code
//! matches the Nat model stated in `proofs/` (constraints C-TB1, C-BO1).

/// Monotonic millisecond clock (injectable for tests).
pub trait Clock {
    fn now_ms(&self) -> u64;
}

pub trait Sleeper {
    fn sleep_ms(&mut self, ms: u64);
}

pub struct SystemClock(std::time::Instant);

impl Default for SystemClock {
    fn default() -> Self {
        SystemClock(std::time::Instant::now())
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        self.0.elapsed().as_millis() as u64
    }
}

pub struct ThreadSleeper;

impl Sleeper for ThreadSleeper {
    fn sleep_ms(&mut self, ms: u64) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

/// `refill(tokens, cap, rate, dt) = min(cap, tokens + rate * dt)` — the function the
/// Lean statement `refill_le_cap` is about.
pub fn refill(tokens: u64, cap: u64, rate_per_ms: u64, dt_ms: u64) -> u64 {
    cap.min(tokens.saturating_add(rate_per_ms.saturating_mul(dt_ms)))
}

/// Token bucket in milli-tokens (1 request = 1000).
#[derive(Debug, Clone)]
pub struct TokenBucket {
    pub cap_milli: u64,
    pub tokens_milli: u64,
    /// milli-tokens added per millisecond.
    pub rate_milli_per_ms: u64,
    pub last_ms: u64,
}

impl TokenBucket {
    /// `rpm` requests per minute, `burst` max stored requests. Starts full.
    pub fn per_minute(rpm: u32, burst: u32, now_ms: u64) -> Self {
        let cap = (burst.max(1) as u64) * 1000;
        // rpm * 1000 milli-tokens / 60_000 ms, at least 1 so it always refills.
        let rate = ((rpm.max(1) as u64) * 1000 / 60_000).max(1);
        TokenBucket { cap_milli: cap, tokens_milli: cap, rate_milli_per_ms: rate, last_ms: now_ms }
    }

    fn advance(&mut self, now_ms: u64) {
        let dt = now_ms.saturating_sub(self.last_ms);
        self.tokens_milli = refill(self.tokens_milli, self.cap_milli, self.rate_milli_per_ms, dt);
        self.last_ms = now_ms.max(self.last_ms);
    }

    /// Take one request if available; otherwise return ms to wait.
    pub fn try_take(&mut self, now_ms: u64) -> Result<(), u64> {
        self.advance(now_ms);
        if self.tokens_milli >= 1000 {
            self.tokens_milli -= 1000;
            Ok(())
        } else {
            let need = 1000 - self.tokens_milli;
            Err(need.div_ceil(self.rate_milli_per_ms))
        }
    }
}

/// `delay(n) = min(cap, base * 2^n)` — the function `backoff_le_cap` is about.
pub fn backoff_delay(base_ms: u64, cap_ms: u64, attempt: u32) -> u64 {
    let factor = 1u64.checked_shl(attempt.min(63)).unwrap_or(u64::MAX);
    cap_ms.min(base_ms.saturating_mul(factor))
}

#[derive(Debug, Clone)]
pub struct Backoff {
    pub base_ms: u64,
    pub cap_ms: u64,
    pub max_attempts: u32,
    seed: u64,
}

impl Backoff {
    pub fn new(base_ms: u64, cap_ms: u64, max_attempts: u32, seed: u64) -> Self {
        Backoff { base_ms, cap_ms, max_attempts, seed: seed | 1 }
    }

    /// Full jitter in `[delay/2, delay]`, deterministic per seed (xorshift64).
    pub fn delay_ms(&mut self, attempt: u32) -> u64 {
        let d = backoff_delay(self.base_ms, self.cap_ms, attempt);
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        let half = d / 2;
        half + if d - half == 0 { 0 } else { self.seed % (d - half + 1) }
    }

    /// Server `Retry-After` wins when present, still capped.
    pub fn delay_with_hint(&mut self, attempt: u32, retry_after_ms: Option<u64>) -> u64 {
        match retry_after_ms {
            Some(ms) => ms.min(self.cap_ms),
            None => self.delay_ms(attempt),
        }
    }
}

/// Parse an HTTP `Retry-After` value given in seconds.
pub fn parse_retry_after(v: &str) -> Option<u64> {
    v.trim().parse::<f64>().ok().filter(|s| s.is_finite() && *s >= 0.0).map(|s| (s * 1000.0) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refill_never_exceeds_cap() {
        for t in [0u64, 500, 1000, 2000] {
            for dt in [0u64, 1, 10, 1_000_000, u64::MAX] {
                assert!(refill(t.min(2000), 2000, 3, dt) <= 2000);
            }
        }
    }

    #[test]
    fn bucket_throttles_then_refills() {
        let mut b = TokenBucket::per_minute(60, 2, 0); // 1 req/s, burst 2
        assert!(b.try_take(0).is_ok());
        assert!(b.try_take(0).is_ok());
        let wait = b.try_take(0).unwrap_err();
        assert_eq!(wait, 1000);
        assert!(b.try_take(999).is_err());
        assert!(b.try_take(1000).is_ok());
        assert!(b.tokens_milli <= b.cap_milli);
    }

    #[test]
    fn backoff_is_capped_and_jitter_bounded() {
        assert_eq!(backoff_delay(100, 5000, 0), 100);
        assert_eq!(backoff_delay(100, 5000, 3), 800);
        assert_eq!(backoff_delay(100, 5000, 10), 5000);
        assert_eq!(backoff_delay(100, 5000, 200), 5000);
        let mut b = Backoff::new(100, 5000, 5, 42);
        for a in 0..40 {
            let d = b.delay_ms(a);
            let full = backoff_delay(100, 5000, a);
            assert!(d <= full && d >= full / 2, "attempt {a}: {d} vs {full}");
        }
        assert_eq!(b.delay_with_hint(0, Some(60_000)), 5000);
    }

    #[test]
    fn retry_after_parse() {
        assert_eq!(parse_retry_after("2"), Some(2000));
        assert_eq!(parse_retry_after("0.5"), Some(500));
        assert_eq!(parse_retry_after("soon"), None);
    }
}
