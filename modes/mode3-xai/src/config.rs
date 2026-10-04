//! xAI configuration from the environment. The key is never printed.

use std::fmt;

pub const DEFAULT_BASE_URL: &str = "https://api.x.ai/v1";
pub const DEFAULT_MODEL: &str = "grok-4.6";

#[derive(Clone)]
pub struct XaiConfig {
    api_key: Option<String>,
    pub base_url: String,
    pub model: String,
    pub timeout_s: u64,
    pub max_tokens: u32,
    /// Token bucket: requests per minute and burst.
    pub rpm: u32,
    pub burst: u32,
    pub max_attempts: u32,
}

impl fmt::Debug for XaiConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("XaiConfig")
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("timeout_s", &self.timeout_s)
            .field("max_tokens", &self.max_tokens)
            .field("rpm", &self.rpm)
            .field("burst", &self.burst)
            .field("max_attempts", &self.max_attempts)
            .finish()
    }
}

impl XaiConfig {
    /// Read from a lookup function (env in production, a map in tests).
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        let num = |k: &str, d: u64| get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
        XaiConfig {
            api_key: get("XAI_API_KEY").filter(|k| !k.trim().is_empty()),
            base_url: get("XAI_BASE_URL").unwrap_or_else(|| DEFAULT_BASE_URL.into()),
            model: get("SUPERGROK_XAI_MODEL").or_else(|| get("OPGROK_MODEL")).unwrap_or_else(|| DEFAULT_MODEL.into()),
            timeout_s: num("OPGROK_HTTP_TIMEOUT", 120),
            max_tokens: num("SUPERGROK_XAI_MAX_TOKENS", 4096) as u32,
            rpm: num("SUPERGROK_XAI_RPM", 30) as u32,
            burst: num("SUPERGROK_XAI_BURST", 2) as u32,
            max_attempts: num("SUPERGROK_XAI_MAX_ATTEMPTS", 4) as u32,
        }
    }

    pub fn from_env() -> Self {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    pub fn has_key(&self) -> bool {
        self.api_key.is_some()
    }

    pub fn bearer(&self) -> Option<String> {
        self.api_key.as_ref().map(|k| format!("Bearer {k}"))
    }

    pub fn chat_url(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches('/'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn reads_env_and_redacts() {
        let m: HashMap<&str, &str> = [("XAI_API_KEY", "xai-secret"), ("SUPERGROK_XAI_RPM", "6")].into();
        let c = XaiConfig::from_lookup(|k| m.get(k).map(|v| v.to_string()));
        assert!(c.has_key());
        assert_eq!(c.rpm, 6);
        assert_eq!(c.model, DEFAULT_MODEL);
        let dbg = format!("{c:?}");
        assert!(!dbg.contains("xai-secret") && dbg.contains("<redacted>"));
        let empty = XaiConfig::from_lookup(|k| if k == "XAI_API_KEY" { Some(" ".into()) } else { None });
        assert!(!empty.has_key());
    }
}
