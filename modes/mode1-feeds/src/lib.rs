//! supergrok-tracn **Mode 1** — known feeds and controlled loops: the
//! intake-to-verification path.
//!
//! ```text
//! IntakeDigest (typed, hashed)
//!   └─ for each claim ─► verify against a pinned feed/dataset ─┐
//!                        or a Mode 2 circuit (in-process)     ├─► Certificate (sealed)
//!                        or the ERD graph itself (core)       ┘
//! ```
//!
//! Rules (enforced by `modes/gate`): may read external/verified feeds; may link Mode 2
//! crates for pure compute; must never depend on Mode 3 / xAI. Every state transition
//! of the loop is recorded in the run envelope's telemetry.

pub mod feed;
pub mod intake;
pub mod store;
pub mod verify;

pub const BINARY_NAME: &str = "opgrok-m1";
pub const BINARY_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GIT_COMMIT: &str = env!("SUPERGROK_GIT_COMMIT");
