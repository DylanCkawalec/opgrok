//! Rate-limited, retrying client over an abstract [`Transport`].

use crate::config::XaiConfig;
use crate::limiter::{parse_retry_after, Backoff, Clock, Sleeper, TokenBucket};
use opgrok_circuit_artifact::Telemetry;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct HttpReply {
    pub status: u16,
    pub retry_after_ms: Option<u64>,
    pub body: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum XaiError {
    NoKey,
    Transport(String),
    Status(u16, String),
    Exhausted { attempts: u32, last: String },
}

impl std::fmt::Display for XaiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            XaiError::NoKey => f.write_str("no xAI key: live calls exist only in the macOS build (Linux: --dry-run / --replay)"),
            XaiError::Transport(s) => write!(f, "transport: {s}"),
            XaiError::Status(c, s) => write!(f, "http {c}: {s}"),
            XaiError::Exhausted { attempts, last } => write!(f, "gave up after {attempts} attempts: {last}"),
        }
    }
}

impl std::error::Error for XaiError {}

pub trait Transport {
    fn post_json(
        &mut self,
        url: &str,
        bearer: &str,
        body: &Value,
        timeout_s: u64,
    ) -> Result<HttpReply, String>;
}

fn retryable(status: u16) -> bool {
    status == 429 || status == 408 || (500..600).contains(&status)
}

pub struct XaiClient<T: Transport, C: Clock, S: Sleeper> {
    pub cfg: XaiConfig,
    pub transport: T,
    pub clock: C,
    pub sleeper: S,
    pub bucket: TokenBucket,
    pub backoff: Backoff,
}

impl<T: Transport, C: Clock, S: Sleeper> XaiClient<T, C, S> {
    pub fn new(cfg: XaiConfig, transport: T, clock: C, sleeper: S) -> Self {
        let bucket = TokenBucket::per_minute(cfg.rpm, cfg.burst, clock.now_ms());
        let backoff = Backoff::new(500, 30_000, cfg.max_attempts.max(1), 0x5eed);
        XaiClient {
            cfg,
            transport,
            clock,
            sleeper,
            bucket,
            backoff,
        }
    }

    /// POST the body with rate limiting, honoring Retry-After, retrying 408/429/5xx.
    /// Every wait and attempt is a telemetry transition.
    pub fn chat(&mut self, body: &Value, tel: &mut Telemetry) -> Result<Value, XaiError> {
        let bearer = self.cfg.bearer().ok_or(XaiError::NoKey)?;
        let url = self.cfg.chat_url();
        let mut last = String::new();
        for attempt in 0..self.backoff.max_attempts {
            while let Err(wait) = self.bucket.try_take(self.clock.now_ms()) {
                tel.transition(
                    "ready",
                    "throttled",
                    self.clock.now_ms() * 1000,
                    format!("token bucket: wait {wait} ms"),
                );
                tel.count("throttle_wait_ms", wait as f64);
                self.sleeper.sleep_ms(wait);
            }
            tel.transition(
                "ready",
                &format!("request:{attempt}"),
                self.clock.now_ms() * 1000,
                url.clone(),
            );
            tel.count("http_attempts", 1.0);
            match self
                .transport
                .post_json(&url, &bearer, body, self.cfg.timeout_s)
            {
                Ok(r) if (200..300).contains(&r.status) => {
                    tel.transition(
                        &format!("request:{attempt}"),
                        "replied",
                        self.clock.now_ms() * 1000,
                        format!("http {}", r.status),
                    );
                    return Ok(r.body);
                }
                Ok(r) if retryable(r.status) => {
                    let wait = self.backoff.delay_with_hint(attempt, r.retry_after_ms);
                    last = format!("http {}", r.status);
                    tel.transition(
                        &format!("request:{attempt}"),
                        "backoff",
                        self.clock.now_ms() * 1000,
                        format!("{last}; wait {wait} ms"),
                    );
                    tel.count("backoff_wait_ms", wait as f64);
                    self.sleeper.sleep_ms(wait);
                }
                Ok(r) => {
                    let detail: String = r.body.to_string().chars().take(500).collect();
                    tel.transition(
                        &format!("request:{attempt}"),
                        "failed",
                        self.clock.now_ms() * 1000,
                        format!("http {}", r.status),
                    );
                    return Err(XaiError::Status(r.status, detail));
                }
                Err(e) => {
                    let wait = self.backoff.delay_ms(attempt);
                    last = e.clone();
                    tel.transition(
                        &format!("request:{attempt}"),
                        "backoff",
                        self.clock.now_ms() * 1000,
                        format!("transport {e}; wait {wait} ms"),
                    );
                    self.sleeper.sleep_ms(wait);
                }
            }
        }
        Err(XaiError::Exhausted {
            attempts: self.backoff.max_attempts,
            last,
        })
    }
}

// The live transport lives in `crate::mac_live` (macOS only).
#[cfg(not(all(feature = "http", target_os = "macos")))]
#[allow(dead_code)]
fn _keep_parse_retry_after_used() -> Option<u64> {
    parse_retry_after("0")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[derive(Clone)]
    struct FakeClock(Rc<Cell<u64>>);
    impl Clock for FakeClock {
        fn now_ms(&self) -> u64 {
            self.0.get()
        }
    }
    struct FakeSleeper(Rc<Cell<u64>>, Vec<u64>);
    impl Sleeper for FakeSleeper {
        fn sleep_ms(&mut self, ms: u64) {
            self.0.set(self.0.get() + ms);
            self.1.push(ms);
        }
    }
    struct Script(Vec<Result<HttpReply, String>>, u32);
    impl Transport for Script {
        fn post_json(
            &mut self,
            _u: &str,
            b: &str,
            _body: &Value,
            _t: u64,
        ) -> Result<HttpReply, String> {
            assert!(b.starts_with("Bearer "));
            self.1 += 1;
            self.0.remove(0)
        }
    }

    fn cfg(key: bool) -> XaiConfig {
        let c = XaiConfig::from_lookup(|k| match k {
            "SUPERGROK_XAI_RPM" => Some("60".into()),
            "SUPERGROK_XAI_BURST" => Some("1".into()),
            _ => None,
        });
        if key {
            c.with_api_key("xai-test")
        } else {
            c
        }
    }

    fn client(
        key: bool,
        script: Vec<Result<HttpReply, String>>,
    ) -> XaiClient<Script, FakeClock, FakeSleeper> {
        let t = Rc::new(Cell::new(0));
        XaiClient::new(
            cfg(key),
            Script(script, 0),
            FakeClock(t.clone()),
            FakeSleeper(t, vec![]),
        )
    }

    fn ok() -> Result<HttpReply, String> {
        Ok(HttpReply {
            status: 200,
            retry_after_ms: None,
            body: serde_json::json!({"ok": true}),
        })
    }

    #[test]
    fn no_key_no_call() {
        let mut c = client(false, vec![]);
        assert_eq!(
            c.chat(&Value::Null, &mut Telemetry::default()),
            Err(XaiError::NoKey)
        );
        assert_eq!(c.transport.1, 0);
    }

    #[test]
    fn retries_429_with_retry_after_then_succeeds() {
        let mut c = client(
            true,
            vec![
                Ok(HttpReply {
                    status: 429,
                    retry_after_ms: Some(2000),
                    body: Value::Null,
                }),
                ok(),
            ],
        );
        let mut tel = Telemetry::default();
        assert!(c.chat(&Value::Null, &mut tel).is_ok());
        assert_eq!(c.transport.1, 2);
        assert_eq!(c.sleeper.1[0], 2000, "Retry-After honoured");
        assert!(tel.transitions.iter().any(|t| t.to == "backoff"));
    }

    #[test]
    fn bucket_throttles_back_to_back_calls() {
        let mut c = client(true, vec![ok(), ok()]);
        let mut tel = Telemetry::default();
        c.chat(&Value::Null, &mut tel).unwrap();
        c.chat(&Value::Null, &mut tel).unwrap();
        assert!(
            tel.transitions.iter().any(|t| t.to == "throttled"),
            "burst=1 forces a wait"
        );
    }

    #[test]
    fn non_retryable_status_fails_fast_and_exhaustion_is_bounded() {
        let mut c = client(
            true,
            vec![Ok(HttpReply {
                status: 400,
                retry_after_ms: None,
                body: Value::Null,
            })],
        );
        assert!(matches!(
            c.chat(&Value::Null, &mut Telemetry::default()),
            Err(XaiError::Status(400, _))
        ));
        let mut c = client(
            true,
            (0..4)
                .map(|_| {
                    Ok(HttpReply {
                        status: 503,
                        retry_after_ms: None,
                        body: Value::Null,
                    })
                })
                .collect(),
        );
        assert!(matches!(
            c.chat(&Value::Null, &mut Telemetry::default()),
            Err(XaiError::Exhausted { attempts: 4, .. })
        ));
        assert_eq!(c.transport.1, 4);
    }
}
