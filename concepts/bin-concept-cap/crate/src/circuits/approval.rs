//! `cap.approval.cover`: every grant has `APPROVED_BY` → an approval with a document hash whose
//! extract names it; otherwise a typed Absence `board_approval_absent` that spawns q6. Cap never
//! removes the grant (it stays in FD, flagged). The brief's fixture records consents for grants only.

use super::{Finding, Report, Verdict};
use crate::fixture::Fixture;

pub const ID: &str = "cap.approval.cover";

pub fn cover(fx: &Fixture) -> Report {
    let mut f = Vec::new();
    for g in &fx.pool.grants {
        let hit = g
            .approval
            .as_ref()
            .and_then(|id| fx.approvals.iter().find(|a| &a.approval_id == id));
        match hit {
            Some(a) if a.covers.iter().any(|c| c == &g.grant_id) && a.approval_hash.is_some() => f
                .push(
                    Finding::new(&g.grant_id, Verdict::Pass, "approved")
                        .with("approval", &a.approval_id),
                ),
            Some(a) => f.push(
                Finding::new(&g.grant_id, Verdict::Gap, "approval_does_not_name_grant")
                    .with("approval", &a.approval_id),
            ),
            None => f.push(
                Finding::new(&g.grant_id, Verdict::Gap, "board_approval_absent")
                    .with("shares", g.shares)
                    .with("spawns", "cap.q.board_approval"),
            ),
        }
    }
    Report::of(ID, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p4_g5_has_no_consent() {
        let r = cover(&Fixture::ferrow());
        let bad = r.failing();
        assert_eq!(bad.len(), 1);
        assert_eq!(
            (bad[0].subject.as_str(), bad[0].code.as_str()),
            ("g.5", "board_approval_absent")
        );
        assert_eq!(bad[0].detail["shares"], "100000");
    }

    #[test]
    fn control_attached_consent_passes_and_a_wrong_consent_does_not() {
        let mut fx = Fixture::ferrow();
        fx.pool
            .grants
            .iter_mut()
            .find(|g| g.grant_id == "g.5")
            .unwrap()
            .approval = Some("bc.2026-07-20".into());
        assert_eq!(cover(&fx).failing()[0].code, "approval_does_not_name_grant");
        fx.approvals[2].covers.push("g.5".into());
        assert!(cover(&fx).passes());
    }
}
