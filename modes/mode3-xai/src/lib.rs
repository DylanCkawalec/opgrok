//! supergrok-tracn **Mode 3** — dynamic xAI context & research gateway.
//!
//! Mode 3 is kept to a minimum. Its only job is to produce a *predicted response*
//! for specific ERD node/relation ids. The result is a
//! [`Prediction`](opgrok_circuit_artifact::cert::Prediction): always
//! `provenance = generated`, always `status = uncertified`, always naming its bin-concept
//! staging folder. It never becomes a fact; only a Mode 1 certificate backs an element.
//!
//! Rules (enforced by `modes/gate`): depends only on the shared artifact crate (never
//! on Mode 1 or Mode 2 crates); every call goes through the typed contract
//! ([`contract`]), the token bucket and backoff ([`limiter`]), and a [`client::Transport`].
//!
//! **xAI is macOS-only.** On Linux Mode 3 is structure only: typed contracts, prompts / ERD
//! targets, `--dry-run` request bodies, and `--replay` of recorded fixtures (labelled as
//! fixtures). The endpoint and the key live in [`mac_live`], compiled only on macOS; the
//! `http` feature is a compile error anywhere else. Unit tests use mock transports.

#[cfg(all(feature = "http", not(target_os = "macos")))]
compile_error!("opgrok-mode3-xai: the `http` (live xAI) feature is macOS-only. Policy: the xAI API is never called on Linux. Use --dry-run or --replay <fixture>.");

/// True only in a macOS build with the `http` feature: the one configuration that can call xAI.
pub const LIVE_XAI_AVAILABLE: bool = cfg!(all(feature = "http", target_os = "macos"));

pub mod client;
pub mod config;
pub mod contract;
pub mod limiter;
#[cfg(target_os = "macos")]
pub mod mac_live;

pub const BINARY_NAME: &str = "opgrok-m3";
pub const BINARY_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const CIRCUIT_ID: &str = "m3.xai.predict";
pub const GIT_COMMIT: &str = env!("SUPERGROK_GIT_COMMIT");
