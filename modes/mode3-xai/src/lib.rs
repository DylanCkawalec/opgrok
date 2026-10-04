//! supergrok-tracn **Mode 3** — dynamic xAI context & research gateway.
//!
//! Mode 3 is kept to a minimum. Its only job is to produce a *predicted response*
//! for specific ERD node/relation ids. The result is a
//! [`Prediction`](opgrok_circuit_artifact::cert::Prediction): always
//! `provenance = generated`, always `status = uncertified`, always naming its APPENDIX
//! staging folder. It never becomes a fact; only a Mode 1 certificate backs an element.
//!
//! Rules (enforced by `modes/gate`): depends only on the shared artifact crate (never
//! on Mode 1 or Mode 2 crates); every call goes through the typed contract
//! ([`contract`]), the token bucket and backoff ([`limiter`]), and a [`client::Transport`].
//! The live HTTPS transport is behind the `http` feature; unit tests use mocks.

pub mod client;
pub mod config;
pub mod contract;
pub mod limiter;

pub const BINARY_NAME: &str = "opgrok-m3";
pub const BINARY_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const CIRCUIT_ID: &str = "m3.xai.predict";
pub const GIT_COMMIT: &str = env!("SUPERGROK_GIT_COMMIT");
