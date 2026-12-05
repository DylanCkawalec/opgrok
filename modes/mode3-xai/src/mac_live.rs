#![cfg(target_os = "macos")]
//! xai-mac-only: the ONLY place in the workspace that names the xAI endpoint or reads the
//! xAI key. Compiled on macOS only (file-level cfg above); on Linux this module does not
//! exist, so no Linux build or run path can reach xAI. Policy: the xAI API is called only
//! by a macOS binary running locally with the owner's own key (see
//! docs/ARCHITECTURE_MODES.md, "xAI is macOS-only").

pub const XAI_BASE_URL: &str = "https://api.x.ai/v1";
const KEY_VAR: &str = "XAI_API_KEY";

/// The owner's key from the macOS environment (never printed).
pub fn key_from_env() -> Option<String> {
    std::env::var(KEY_VAR).ok().filter(|k| !k.trim().is_empty())
}

/// Live HTTPS transport (macOS + feature `http`).
#[cfg(feature = "http")]
pub struct UreqTransport;

#[cfg(feature = "http")]
impl crate::client::Transport for UreqTransport {
    fn post_json(
        &mut self,
        url: &str,
        bearer: &str,
        body: &serde_json::Value,
        timeout_s: u64,
    ) -> Result<crate::client::HttpReply, String> {
        use crate::limiter::parse_retry_after;
        let req = ureq::post(url)
            .set("Authorization", bearer)
            .set("Content-Type", "application/json")
            .set("User-Agent", "supergrok-tracn-m3/0.1")
            .timeout(std::time::Duration::from_secs(timeout_s));
        match req.send_json(body.clone()) {
            Ok(resp) => {
                let status = resp.status();
                let body: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
                Ok(crate::client::HttpReply {
                    status,
                    retry_after_ms: None,
                    body,
                })
            }
            Err(ureq::Error::Status(status, resp)) => {
                let retry_after_ms = resp.header("retry-after").and_then(parse_retry_after);
                let body = resp
                    .into_json::<serde_json::Value>()
                    .unwrap_or(serde_json::Value::Null);
                Ok(crate::client::HttpReply {
                    status,
                    retry_after_ms,
                    body,
                })
            }
            Err(e) => Err(e.to_string()),
        }
    }
}
