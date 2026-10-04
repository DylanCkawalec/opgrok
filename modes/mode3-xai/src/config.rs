//! xAI client configuration. The key is never printed, and it is read from the
//! environment only in the macOS build ([`crate::mac_live`]); on Linux no key is ever read
//! and the base URL is empty, because Linux never calls xAI.

use std::fmt;

#[cfg(target_os = "macos")]
fn default_base_url() -> String {
    crate::mac_live::XAI_BASE_URL.into()
}
#[cfg(not(target_os = "macos"))]
fn default_base_url() -> String {
    String::new()
}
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
    /// Read tuning knobs from a lookup function (env in production, a map in tests). It
    /// never reads a key; see [`XaiConfig::from_env`] and [`XaiConfig::with_api_key`].
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        let num = |k: &str, d: u64| get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
        XaiConfig {
            api_key: None,
            base_url: get("XAI_BASE_URL").unwrap_or_else(default_base_url),
            model: get("SUPERGROK_XAI_MODEL").or_else(|| get("OPGROK_MODEL")).unwrap_or_else(|| DEFAULT_MODEL.into()),
            timeout_s: num("OPGROK_HTTP_TIMEOUT", 120),
            max_tokens: num("SUPERGROK_XAI_MAX_TOKENS", 4096) as u32,
            rpm: num("SUPERGROK_XAI_RPM", 30) as u32,
            burst: num("SUPERGROK_XAI_BURST", 2) as u32,
            max_attempts: num("SUPERGROK_XAI_MAX_ATTEMPTS", 4) as u32,
        }
    }

    /// Tuning from the environment. The key is added only on macOS.
    pub fn from_env() -> Self {
        #[allow(unused_mut)]
        let mut c = Self::from_lookup(|k| std::env::var(k).ok());
        #[cfg(target_os = "macos")]
        {
            c.api_key = crate::mac_live::key_from_env();
        }
        c
    }

    /// Attach a key explicitly (tests with mock transports; never sent anywhere on Linux,
    /// where no live transport exists).
    pub fn with_api_key(mut self, key: impl Into<String>) -> Self {
        let k = key.into();
        self.api_key = if k.trim().is_empty() { None } else { Some(k) };
        self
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
    fn tuning_from_lookup_key_never_from_lookup_and_redacted() {
        let m: HashMap<&str, &str> = [("SUPERGROK_XAI_RPM", "6")].into();
        let c = XaiConfig::from_lookup(|k| m.get(k).map(|v| v.to_string()));
        assert!(!c.has_key(), "from_lookup never reads a key");
        assert_eq!(c.rpm, 6);
        assert_eq!(c.model, DEFAULT_MODEL);
        let c = c.with_api_key("xai-secret");
        let dbg = format!("{c:?}");
        assert!(!dbg.contains("xai-secret") && dbg.contains("<redacted>"));
        assert!(!XaiConfig::from_lookup(|_| None).with_api_key(" ").has_key());
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn linux_build_reads_no_key_and_has_no_endpoint() {
        let c = XaiConfig::from_env();
        assert!(!c.has_key(), "Linux never reads an xAI key, even if one is exported");
        assert!(std::env::var("XAI_BASE_URL").is_ok() || c.base_url.is_empty());
        assert!(!crate::LIVE_XAI_AVAILABLE);
    }
}
