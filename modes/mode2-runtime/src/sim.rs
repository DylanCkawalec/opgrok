//! `m2.sim.oscillator` — deterministic RK4 simulation of a damped harmonic
//! oscillator `x'' + c x' + k x = 0` (unit mass), compared against the
//! closed-form prediction. This is the template for "simulate, then test the
//! prediction against a stated bound" circuits.

use crate::RunClock;
use opgrok_circuit_artifact::{
    ConstraintCheck, Envelope, FieldSpec, FieldType as T, Guidance, Mode, ProofStatus, SchemaRef,
    Verdict,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

pub const CIRCUIT_ID: &str = "m2.sim.oscillator";
pub const CIRCUIT_VERSION: &str = "0.1.0";
pub const MAX_STEPS: u64 = 50_000_000;
pub const MAX_SAMPLES: u64 = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OscParams {
    pub k: f64,
    pub c: f64,
    pub x0: f64,
    pub v0: f64,
    pub dt: f64,
    pub steps: u64,
    pub sample_every: u64,
    /// Max allowed |x_sim - x_exact| over the run (constraint C-S2).
    pub error_bound: f64,
}

impl Default for OscParams {
    fn default() -> Self {
        OscParams {
            k: 4.0,
            c: 0.4,
            x0: 1.0,
            v0: 0.0,
            dt: 1e-3,
            steps: 10_000,
            sample_every: 250,
            error_bound: 1e-6,
        }
    }
}

impl OscParams {
    pub fn check(&self) -> Result<(), String> {
        let finite = [self.k, self.c, self.x0, self.v0, self.dt, self.error_bound]
            .iter()
            .all(|v| v.is_finite());
        if !finite {
            return Err("all parameters must be finite".into());
        }
        if self.k <= 0.0 {
            return Err("k must be > 0".into());
        }
        if self.c < 0.0 {
            return Err("c must be >= 0".into());
        }
        if self.dt <= 0.0 {
            return Err("dt must be > 0".into());
        }
        if self.steps == 0 || self.steps > MAX_STEPS {
            return Err(format!("steps must be in 1..={MAX_STEPS}"));
        }
        if self.sample_every == 0 || self.steps / self.sample_every > MAX_SAMPLES {
            return Err(format!(
                "sample_every must be >= 1 and yield <= {MAX_SAMPLES} samples"
            ));
        }
        if self.error_bound <= 0.0 {
            return Err("error_bound must be > 0".into());
        }
        Ok(())
    }
}

pub fn input_schema() -> SchemaRef {
    let n = |name: &str, doc: &str| FieldSpec::req(name, T::Number, doc);
    SchemaRef::new(
        "m2.sim.oscillator.input",
        1,
        vec![
            n("k", "stiffness (> 0)"),
            n("c", "damping (>= 0)"),
            n("x0", "initial position"),
            n("v0", "initial velocity"),
            n("dt", "RK4 step (> 0)"),
            FieldSpec::req("steps", T::Integer, "number of RK4 steps"),
            FieldSpec::req("sample_every", T::Integer, "sample stride"),
            n("error_bound", "C-S2 bound on |x_sim - x_exact|"),
        ],
    )
}

pub fn output_schema() -> SchemaRef {
    SchemaRef::new(
        "m2.sim.oscillator.output",
        1,
        vec![
            FieldSpec::req("regime", T::String, "underdamped | critical | overdamped"),
            FieldSpec::req("omega0", T::Number, "sqrt(k)"),
            FieldSpec::req("zeta", T::Number, "damping ratio c / (2 sqrt k)"),
            FieldSpec::req("energy_initial", T::Number, ""),
            FieldSpec::req("final", T::Object, "{t, x, v, energy, x_exact}"),
            FieldSpec::req(
                "max_energy_step_increase",
                T::Number,
                "max(E[n+1]-E[n]); <= 0 when monotone",
            ),
            FieldSpec::req("max_abs_error", T::Number, "max |x_sim - x_exact|"),
            FieldSpec::req("samples", T::Array, "[t, x, v, energy, x_exact] rows"),
        ],
    )
}

fn deriv(k: f64, c: f64, x: f64, v: f64) -> (f64, f64) {
    (v, -k * x - c * v)
}

/// One RK4 step. Pure; same inputs give bit-identical outputs on a given target.
pub fn rk4_step(k: f64, c: f64, x: f64, v: f64, h: f64) -> (f64, f64) {
    let (a1, b1) = deriv(k, c, x, v);
    let (a2, b2) = deriv(k, c, x + 0.5 * h * a1, v + 0.5 * h * b1);
    let (a3, b3) = deriv(k, c, x + 0.5 * h * a2, v + 0.5 * h * b2);
    let (a4, b4) = deriv(k, c, x + h * a3, v + h * b3);
    (
        x + h / 6.0 * (a1 + 2.0 * a2 + 2.0 * a3 + a4),
        v + h / 6.0 * (b1 + 2.0 * b2 + 2.0 * b3 + b4),
    )
}

pub fn energy(k: f64, x: f64, v: f64) -> f64 {
    0.5 * v * v + 0.5 * k * x * x
}

/// Closed-form position (the "prediction").
pub fn exact_x(p: &OscParams, t: f64) -> (f64, &'static str) {
    let w0 = p.k.sqrt();
    let disc = p.c * p.c - 4.0 * p.k;
    if disc.abs() < 1e-12 {
        (
            (p.x0 + (p.v0 + w0 * p.x0) * t) * (-w0 * t).exp(),
            "critical",
        )
    } else if disc < 0.0 {
        let zeta = p.c / (2.0 * w0);
        let wd = w0 * (1.0 - zeta * zeta).sqrt();
        let b = (p.v0 + zeta * w0 * p.x0) / wd;
        (
            (-zeta * w0 * t).exp() * (p.x0 * (wd * t).cos() + b * (wd * t).sin()),
            "underdamped",
        )
    } else {
        let sq = disc.sqrt();
        let (r1, r2) = ((-p.c + sq) / 2.0, (-p.c - sq) / 2.0);
        let a = (p.v0 - r2 * p.x0) / (r1 - r2);
        let b = p.x0 - a;
        (a * (r1 * t).exp() + b * (r2 * t).exp(), "overdamped")
    }
}

pub fn simulate(p: &OscParams) -> Result<Envelope, String> {
    p.check()?;
    let clock = RunClock::start();
    let mut env = Envelope::new(
        CIRCUIT_ID,
        CIRCUIT_VERSION,
        Mode::Mode2Runtime,
        input_schema(),
        output_schema(),
    );
    env.telemetry.run_id = format!("m2-sim-{}", p.steps);
    env.telemetry
        .transition("init", "integrating", clock.us(), "params validated");

    let (mut x, mut v) = (p.x0, p.v0);
    let e0 = energy(p.k, x, v);
    let mut e_prev = e0;
    let mut max_inc = f64::NEG_INFINITY;
    let mut max_err: f64 = 0.0;
    let (_, regime) = exact_x(p, 0.0);
    let mut samples = vec![json!([0.0, x, v, e0, p.x0])];
    for n in 1..=p.steps {
        (x, v) = rk4_step(p.k, p.c, x, v, p.dt);
        let t = n as f64 * p.dt;
        let e = energy(p.k, x, v);
        max_inc = max_inc.max(e - e_prev);
        e_prev = e;
        let (xe, _) = exact_x(p, t);
        max_err = max_err.max((x - xe).abs());
        if n % p.sample_every == 0 {
            samples.push(json!([t, x, v, e, xe]));
        }
    }
    let t_end = p.steps as f64 * p.dt;
    let (xe_end, _) = exact_x(p, t_end);
    env.telemetry.transition(
        "integrating",
        "checked",
        clock.us(),
        format!("{} RK4 steps", p.steps),
    );

    // C-S1: with c >= 0 the continuous energy is non-increasing (dE/dt = -c v^2).
    // We check the discrete trajectory with a tolerance of 1e-12 * E0.
    let tol = 1e-12 * e0.max(f64::MIN_POSITIVE);
    let s1 = max_inc <= tol;
    let s2 = max_err <= p.error_bound;
    env.constraints = vec![
        ConstraintCheck {
            constraint_id: "C-S1".into(),
            holds: s1,
            proof_status: ProofStatus::RuntimeChecked,
            detail: format!("max step energy increase {max_inc:e} vs tolerance {tol:e}"),
        },
        ConstraintCheck {
            constraint_id: "C-S2".into(),
            holds: s2,
            proof_status: ProofStatus::RuntimeChecked,
            detail: format!(
                "max |x_sim - x_exact| = {max_err:e} vs bound {:e}",
                p.error_bound
            ),
        },
    ];
    env.verdict = if s1 && s2 {
        Verdict::Pass
    } else {
        Verdict::Fail
    };
    let w0 = p.k.sqrt();
    env.input = serde_json::to_value(p).expect("params serialize");
    env.output = json!({
        "regime": regime,
        "omega0": w0,
        "zeta": p.c / (2.0 * w0),
        "energy_initial": e0,
        "final": {"t": t_end, "x": x, "v": v, "energy": e_prev, "x_exact": xe_end},
        "max_energy_step_increase": max_inc,
        "max_abs_error": max_err,
        "samples": samples,
    });
    env.guidance = Guidance {
        summary: format!(
            "{regime} oscillator over t∈[0,{t_end}]: prediction error {max_err:.3e} (bound {:.1e}) — {}; energy {} .",
            p.error_bound,
            if s2 { "within bound" } else { "BOUND EXCEEDED" },
            if s1 { "non-increasing" } else { "INCREASED on some step" }
        ),
        next_actions: vec![
            "Tighten dt or error_bound to probe the RK4 O(dt^4) global-error regime.".into(),
            "C-S1/C-S2 are runtime checks only; see proofs/CONSTRAINTS.json for the Lean plan.".into(),
        ],
        read_first: vec!["docs/ARCHITECTURE_MODES.md#mode-2".into()],
    };
    env.telemetry.count("rk4_steps", p.steps as f64);
    env.telemetry.count(
        "samples",
        (env.output["samples"]
            .as_array()
            .map(|a| a.len())
            .unwrap_or(0)) as f64,
    );
    env.telemetry.wall_time_us = clock.us();
    env.telemetry.transition(
        "checked",
        "sealed",
        clock.us(),
        format!("verdict {:?}", env.verdict),
    );
    env.seal().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_run_passes_and_is_deterministic() {
        let p = OscParams::default();
        let a = simulate(&p).unwrap();
        let b = simulate(&p).unwrap();
        assert_eq!(a.verdict, Verdict::Pass, "{:?}", a.constraints);
        assert_eq!(a.content_hash, b.content_hash);
        assert_eq!(a.output["regime"], "underdamped");
        a.verify().unwrap();
    }

    #[test]
    fn overdamped_and_critical_predictions_match() {
        for (c, regime) in [(5.0, "overdamped"), (4.0, "critical")] {
            let p = OscParams {
                c,
                ..OscParams::default()
            };
            let e = simulate(&p).unwrap();
            assert_eq!(e.output["regime"], regime);
            assert_eq!(e.verdict, Verdict::Pass, "{regime}: {:?}", e.constraints);
        }
    }

    #[test]
    fn coarse_step_violates_error_bound() {
        let p = OscParams {
            dt: 0.2,
            steps: 50,
            sample_every: 1,
            error_bound: 1e-9,
            ..OscParams::default()
        };
        let e = simulate(&p).unwrap();
        assert_eq!(e.verdict, Verdict::Fail);
        assert!(!e.constraints[1].holds);
    }

    #[test]
    fn invalid_params_rejected() {
        assert!(simulate(&OscParams {
            k: 0.0,
            ..OscParams::default()
        })
        .is_err());
        assert!(simulate(&OscParams {
            dt: f64::NAN,
            ..OscParams::default()
        })
        .is_err());
        assert!(simulate(&OscParams {
            steps: MAX_STEPS + 1,
            ..OscParams::default()
        })
        .is_err());
    }

    #[test]
    fn rk4_matches_exact_at_one_step() {
        let p = OscParams::default();
        let (x, _) = rk4_step(p.k, p.c, p.x0, p.v0, p.dt);
        let (xe, _) = exact_x(&p, p.dt);
        assert!((x - xe).abs() < 1e-12);
    }
}
