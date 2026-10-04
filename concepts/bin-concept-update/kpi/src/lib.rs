//! `opgrok-concept-update-kpi`: the Mode 2 circuits of bin-concept-update (app 7, Update).
//!
//! Every function here is pure, local and deterministic. Money is integer cents,
//! runway and growth are integer tenths, so the same Current Context gives the same
//! bytes on every machine. No network, no AI, no clock.
//!
//! ```text
//! rows.rs   the closed row shape every feed and the derived table share (no quoting)
//! math.rs   burn, runway, growth, ARR, roll-forward residual, reconcile
//! derive.rs the circuits, each sealed as a Mode 2 envelope, and the derived table
//! scan.rs   numerals.scan + quote.in_bytes for helper-drafted prose
//! ```

pub mod derive;
pub mod math;
pub mod rows;
pub mod scan;

pub use derive::{derive, Derived, Inputs};
pub use rows::Row;
