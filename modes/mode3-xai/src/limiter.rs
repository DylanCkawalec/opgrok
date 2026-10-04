//! Token bucket + capped exponential backoff, in integer milli-units so the Rust code
//! matches the Nat model stated in `proofs/` (constraints C-TB1, C-BO1). The refill rate is
//! an exact rational with a carried remainder (C-TB2), so rpm below 60 is not rounded up.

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

/// Upper bounds for the bucket. Larger values from the environment or a caller are clamped.
pub const MAX_RPM: u32 = 600;
pub const MAX_BURST: u32 = 20;

/// Milli-tokens per request.
pub const MILLI: u64 = 1000;
/// The refill rate is the exact rational `rpm * MILLI / RATE_DEN_MS` milli-tokens per ms.
pub const RATE_DEN_MS: u64 = 60_000;

/// Token bucket in milli-tokens (1 request = 1000). The refill rate is an exact fraction
/// (`rate_num / RATE_DEN_MS` milli-tokens per ms) with the remainder carried between calls, so
/// any rpm from 1 to [`MAX_RPM`] is honoured exactly. There is no integer rounding to a 1/ms floor.
#[derive(Debug, Clone)]
pub struct TokenBucket {
    pub cap_milli: u64,
    pub tokens_milli: u64,
    /// Numerator of the refill rate: `rpm * MILLI` milli-tokens per `RATE_DEN_MS` ms.
    pub rate_num: u64,
    /// Carried remainder (`< RATE_DEN_MS`) of `rate_num * dt` not yet whole milli-tokens.
    pub rem: u64,
    pub last_ms: u64,
}

impl TokenBucket {
    /// `rpm` requests per minute (clamped to `1..=MAX_RPM`), `burst` max stored requests
    /// (clamped to `1..=MAX_BURST`). Starts full.
    pub fn per_minute(rpm: u32, burst: u32, now_ms: u64) -> Self {
        let cap = (burst.clamp(1, MAX_BURST) as u64) * MILLI;
        let rate_num = (rpm.clamp(1, MAX_RPM) as u64) * MILLI;
        TokenBucket {
            cap_milli: cap,
            tokens_milli: cap,
            rate_num,
            rem: 0,
            last_ms: now_ms,
        }
    }

    /// Requests per minute this bucket refills at.
    pub fn rpm(&self) -> u64 {
        self.rate_num / MILLI
    }

    fn advance(&mut self, now_ms: u64) {
        let dt = now_ms.saturating_sub(self.last_ms);
        // u128: rate_num <= 600_000, so this cannot overflow for any u64 dt.
        let total = self.rem as u128 + self.rate_num as u128 * dt as u128;
        let add = u64::try_from(total / RATE_DEN_MS as u128).unwrap_or(u64::MAX);
        self.rem = (total % RATE_DEN_MS as u128) as u64;
        // C-TB1: refill(tokens, cap, 1, add) = min(cap, tokens + add) <= cap
        self.tokens_milli = refill(self.tokens_milli, self.cap_milli, 1, add);
        if self.tokens_milli == self.cap_milli {
            self.rem = 0; // a full bucket stores no partial credit
        }
        self.last_ms = now_ms.max(self.last_ms);
    }

    /// Take one request if available; otherwise return ms to wait (exact, rounded up).
    pub fn try_take(&mut self, now_ms: u64) -> Result<(), u64> {
        self.advance(now_ms);
        if self.tokens_milli >= MILLI {
            self.tokens_milli -= MILLI;
            Ok(())
        } else {
            let need = (MILLI - self.tokens_milli) * RATE_DEN_MS - self.rem;
            Err(need.div_ceil(self.rate_num))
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
        Backoff {
            base_ms,
            cap_ms,
            max_attempts,
            seed: seed | 1,
        }
    }

    /// Full jitter in `[delay/2, delay]`, deterministic per seed (xorshift64).
    pub fn delay_ms(&mut self, attempt: u32) -> u64 {
        let d = backoff_delay(self.base_ms, self.cap_ms, attempt);
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        let half = d / 2;
        half + if d - half == 0 {
            0
        } else {
            self.seed % (d - half + 1)
        }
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
    v.trim()
        .parse::<f64>()
        .ok()
        .filter(|s| s.is_finite() && *s >= 0.0)
        .map(|s| (s * 1000.0) as u64)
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

    /// Count requests admitted by a bucket that is polled every `step` ms for `window` ms.
    fn admitted(rpm: u32, burst: u32, window: u64, step: u64) -> u64 {
        let mut b = TokenBucket::per_minute(rpm, burst, 0);
        let mut n = 0;
        let mut t = 0;
        while t <= window {
            while b.try_take(t).is_ok() {
                n += 1;
            }
            t += step;
        }
        n
    }

    #[test]
    fn sub_60_rpm_is_honoured_not_rounded_to_60() {
        // Regression: integer rounding used to make every rpm < 60 refill at 60/min.
        // Over 10 minutes at rpm 30, burst 2: at most 2 + 30*10 = 302 requests.
        assert_eq!(admitted(30, 2, 600_000, 8), 302); // the old code admitted 2 + 600 = 602
        assert_eq!(admitted(1, 1, 600_000, 10), 1 + 10);
        assert_eq!(admitted(59, 2, 60_000, 1), 2 + 59);
        assert_eq!(admitted(61, 2, 60_000, 1), 2 + 61);
        let mut b = TokenBucket::per_minute(30, 1, 0);
        assert!(b.try_take(0).is_ok());
        assert_eq!(
            b.try_take(0).unwrap_err(),
            2000,
            "30 rpm = one request every 2 s"
        );
        assert!(b.try_take(1999).is_err());
        assert!(b.try_take(2000).is_ok());
        let mut b = TokenBucket::per_minute(7, 1, 0);
        assert!(b.try_take(0).is_ok());
        let w = b.try_take(0).unwrap_err();
        assert_eq!(w, 60_000u64.div_ceil(7));
        assert!(b.try_take(w - 1).is_err());
        assert!(b.try_take(w).is_ok(), "the reported wait is exact");
    }

    #[test]
    fn window_bound_holds_for_many_rates() {
        // C-TB2 (runtime-checked): over a window of W ms the bucket admits at most
        // burst + floor(rpm * W / 60_000) requests, and the bucket never exceeds its cap.
        for rpm in [1u32, 2, 7, 29, 30, 59, 60, 61, 120, 599, 600] {
            for burst in [1u32, 2, 5] {
                for (w, step) in [(60_000u64, 1u64), (125_000, 17), (600_000, 997)] {
                    let n = admitted(rpm, burst, w, step);
                    let bound = burst as u64 + rpm as u64 * w / 60_000;
                    assert!(
                        n <= bound,
                        "rpm {rpm} burst {burst} window {w}: {n} > {bound}"
                    );
                }
            }
        }
    }

    #[test]
    fn rpm_and_burst_are_clamped() {
        let b = TokenBucket::per_minute(u32::MAX, u32::MAX, 0);
        assert_eq!(b.rpm(), MAX_RPM as u64);
        assert_eq!(b.cap_milli, MAX_BURST as u64 * MILLI);
        let b = TokenBucket::per_minute(0, 0, 0);
        assert_eq!(b.rpm(), 1);
        assert_eq!(b.cap_milli, MILLI);
        let mut b = TokenBucket::per_minute(600, 1, 0);
        assert!(b.try_take(0).is_ok());
        assert!(
            b.try_take(u64::MAX).is_ok(),
            "huge dt saturates, no overflow"
        );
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
