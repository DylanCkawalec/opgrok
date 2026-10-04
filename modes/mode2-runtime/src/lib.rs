//! supergrok-tracn **Mode 2** — pure local system runtimes.
//!
//! Rules (enforced by `modes/gate`): no network, process-spawn, or AI dependency;
//! depends only on `opgrok-circuit-artifact` plus pure crates. Every circuit is a
//! deterministic function `input -> output`; the envelope hash is reproducible on
//! the same target platform.
//!
//! Circuits:
//! * [`graph`] — `m2.graph.validate`: validate a TRACN room `graph.json` and render a
//!   mermaid view.
//! * [`sim`] — `m2.sim.oscillator`: RK4 damped oscillator vs closed-form prediction.
//! * [`usefulness`] — `m2.erd.usefulness`: share of ERD elements backed by certificates
//!   vs generated-only predictions.

pub mod graph;
pub mod sim;
pub mod usefulness;

use std::time::Instant;

/// Monotonic run clock for telemetry (never hashed).
pub struct RunClock(Instant);

impl RunClock {
    pub fn start() -> Self {
        RunClock(Instant::now())
    }
    pub fn us(&self) -> u64 {
        self.0.elapsed().as_micros() as u64
    }
}

impl Default for RunClock {
    fn default() -> Self {
        Self::start()
    }
}
