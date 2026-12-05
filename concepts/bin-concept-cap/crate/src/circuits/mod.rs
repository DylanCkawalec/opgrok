//! Cap's Mode 2 circuits (plans/research/cap/MODE2-CIRCUITS.md §1), in the brief's priority order.
//!
//! Pure and deterministic: no network, no model, no clock (the as-of date is an input). Shares are
//! integers, prices and percentages are exact rationals ([`crate::q::Q`]); rounding happens only at
//! print. A circuit never fixes a record: it reports a contradiction, a gap or a flag, and the owner
//! decides (QUESTIONS.md q6/q7).

pub mod approval;
pub mod authorized;
pub mod convert;
pub mod fd;
pub mod ledger;
pub mod pool;
pub mod pref;
pub mod statement;
pub mod valuation;
pub mod vdr;

use serde::Serialize;
use std::collections::BTreeMap;

/// What a finding means for the seal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    /// The rule holds.
    Pass,
    /// Two records disagree (`CONTRADICTS`); never averaged.
    Contradiction,
    /// A typed Absence (`gap` node, `BLOCKED_BY`).
    Gap,
    /// A printed flag; no question and no conclusion.
    Flag,
    /// A value without its document; printed "Needs evidence".
    NeedsEvidence,
    /// The circuit refuses to run (for example a conversion outside a locked scenario).
    Blocked,
}

/// One finding on one subject.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub subject: String,
    pub verdict: Verdict,
    /// Machine code (an absence code, a ban, or a rule name).
    pub code: String,
    /// Exact values as strings (`"num/den"` or integers), sorted by key.
    pub detail: BTreeMap<String, String>,
}

impl Finding {
    pub fn new(subject: impl Into<String>, verdict: Verdict, code: impl Into<String>) -> Finding {
        Finding {
            subject: subject.into(),
            verdict,
            code: code.into(),
            detail: BTreeMap::new(),
        }
    }
    pub fn with(mut self, k: &str, v: impl ToString) -> Finding {
        self.detail.insert(k.to_string(), v.to_string());
        self
    }
}

/// A circuit run: its id, the overall verdict and every finding (passes included).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Report {
    pub circuit: &'static str,
    pub verdict: Verdict,
    pub findings: Vec<Finding>,
}

impl Report {
    /// Overall verdict = the worst finding (Blocked > Contradiction > Gap > NeedsEvidence > Flag > Pass).
    pub fn of(circuit: &'static str, findings: Vec<Finding>) -> Report {
        let rank = |v: Verdict| match v {
            Verdict::Pass => 0,
            Verdict::Flag => 1,
            Verdict::NeedsEvidence => 2,
            Verdict::Gap => 3,
            Verdict::Contradiction => 4,
            Verdict::Blocked => 5,
        };
        let verdict = findings
            .iter()
            .map(|f| f.verdict)
            .max_by_key(|v| rank(*v))
            .unwrap_or(Verdict::Pass);
        Report {
            circuit,
            verdict,
            findings,
        }
    }
    pub fn failing(&self) -> Vec<&Finding> {
        self.findings
            .iter()
            .filter(|f| f.verdict != Verdict::Pass)
            .collect()
    }
    pub fn passes(&self) -> bool {
        self.verdict == Verdict::Pass
    }
}

/// Every implemented circuit on one fixture, in priority order (12 reports). Deterministic.
pub fn run_all(fx: &crate::fixture::Fixture) -> Vec<Report> {
    let mut out = vec![ledger::reconcile(fx)];
    let fd = fd::compute(fx);
    out.push(fd.report.clone());
    out.push(pool::balance(fx));
    out.push(valuation::strike_vs_409a(fx));
    out.push(valuation::freshness(fx));
    out.push(approval::cover(fx));
    out.push(authorized::cover(fx, false));
    out.push(convert::safe_at_close(fx));
    out.push(convert::scenario_report(fx, false));
    out.push(pref::stack(fx));
    out.push(vdr::reconcile(fx));
    out.push(statement::diff(fx));
    out
}
