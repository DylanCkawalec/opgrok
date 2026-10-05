//! `cap.authorized.cover`: per class, the charter's authorized shares cover what is issued plus what
//! is reserved against it (MODE2-CIRCUITS.md §1; NASPP red flag "unauthorized issuances").
//!
//! * Preferred class: issued (ledger) <= authorized.
//! * Common: issued common + reserved-unissued pool (outstanding options + available; exercised
//!   shares are already issued common) + as-converted preferred (each preferred share converts into
//!   one common share: no conversionPrice adjustment is recorded, so conversionPrice =
//!   originalIssuePrice) + instrument conversions **only under an owner-locked scenario** (q8; ban
//!   `CONVERT_SILENT`) <= authorized.
//!
//! A class with no authorized number in the charter extract is a typed Absence
//! `authorized_unstated`; a class whose need exceeds its authorization is a Gap
//! `unauthorized_issuance` (it spawns q7). An unreconciled ledger blocks the circuit (q7 first), as
//! in `cap.fd.compute`. Pure: no clock, integers only.

use super::{convert, ledger, pool, Finding, Report, Verdict};
use crate::fixture::Fixture;
use std::collections::BTreeMap;

pub const ID: &str = "cap.authorized.cover";

pub fn cover(fx: &Fixture, scenario_locked: bool) -> Report {
    if !ledger::reconcile(fx).passes() {
        return Report::of(
            ID,
            vec![Finding::new(
                format!("company:{}", fx.company.issuer_id),
                Verdict::Blocked,
                "fd_inputs_unreconciled",
            )
            .with("ledger", "cap.ledger.reconcile has open findings (q7)")],
        );
    }
    let mut issued: BTreeMap<&str, i128> = BTreeMap::new();
    for r in &fx.ledger.rows {
        *issued.entry(r.class_id.as_str()).or_insert(0) += r.shares;
    }
    let ps = pool::state(fx);
    let pool_unissued = ps.outstanding + ps.available;
    let preferred: i128 = fx
        .classes
        .iter()
        .filter(|c| c.class_id != "common")
        .map(|c| issued.get(c.class_id.as_str()).copied().unwrap_or(0))
        .sum();
    // Instrument conversions count only under an owner-locked scenario (CONVERT_SILENT otherwise).
    let (conversions, conv_basis) = if scenario_locked {
        match convert::scenario(fx, true) {
            Ok(s) => (
                s.note_shares + s.safe_shares,
                format!("scenario {} (owner-locked)", fx.scenario.scenario_id),
            ),
            Err(f) => {
                return Report::of(ID, vec![Finding::new(&f.subject, Verdict::Blocked, f.code)])
            }
        }
    } else {
        (0, "none: no owner-locked scenario (q8); SAFEs and notes are not counted".to_string())
    };
    let mut out = Vec::new();
    for c in &fx.classes {
        let id = c.class_id.as_str();
        let subject = format!("class:{id}");
        let iss = issued.get(id).copied().unwrap_or(0);
        let need = if id == "common" {
            iss + pool_unissued + preferred + conversions
        } else {
            iss
        };
        let Some(&auth) = fx.company.authorized_by_class.get(id) else {
            out.push(
                Finding::new(&subject, Verdict::Gap, "authorized_unstated")
                    .with("issued", iss)
                    .with("required", need),
            );
            continue;
        };
        let mut f = if need <= auth {
            Finding::new(&subject, Verdict::Pass, "authorized_covers")
        } else {
            Finding::new(&subject, Verdict::Gap, "unauthorized_issuance")
                .with("shortfall", need - auth)
                .with("spawns", "cap.q.contradiction_ack")
        };
        f = f
            .with("authorized", auth)
            .with("issued", iss)
            .with("required", need);
        if need <= auth {
            f = f.with("headroom", auth - need);
        }
        if id == "common" {
            f = f
                .with("poolUnissued", pool_unissued)
                .with("asConvertedPreferred", preferred)
                .with("instrumentConversions", conversions)
                .with("conversionBasis", &conv_basis);
        }
        out.push(f);
    }
    Report::of(ID, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after_q7() -> Fixture {
        let mut fx = Fixture::ferrow();
        fx.ledger
            .rows
            .iter_mut()
            .find(|r| r.holding_id == "hd.emp-2.common")
            .unwrap()
            .shares = 60_000;
        fx
    }
    fn get<'a>(r: &'a Report, s: &str) -> &'a Finding {
        r.findings.iter().find(|f| f.subject == s).unwrap()
    }

    #[test]
    fn ferrow_after_q7_every_class_is_covered() {
        let r = cover(&after_q7(), false);
        assert!(r.passes(), "{r:?}");
        let c = get(&r, "class:common");
        // 8,060,000 issued + 2,540,000 pool (680,000 outstanding + 1,860,000 available)
        // + 7,055,555 as-converted preferred = 17,655,555 = FD; headroom 7,344,445 of 25,000,000.
        assert_eq!(c.detail["issued"], "8060000");
        assert_eq!(c.detail["poolUnissued"], "2540000");
        assert_eq!(c.detail["asConvertedPreferred"], "7055555");
        assert_eq!(c.detail["instrumentConversions"], "0");
        assert_eq!(c.detail["required"], "17655555");
        assert_eq!(c.detail["headroom"], "7344445");
        assert_eq!(get(&r, "class:seed").detail["headroom"], "0");
        assert_eq!(get(&r, "class:seed1").detail["headroom"], "0");
    }

    #[test]
    fn as_uploaded_ledger_blocks_until_q7() {
        let r = cover(&Fixture::ferrow(), false);
        assert_eq!(r.verdict, Verdict::Blocked);
        assert_eq!(r.findings[0].code, "fd_inputs_unreconciled");
    }

    #[test]
    fn over_issuance_is_a_gap_with_the_shortfall() {
        let mut fx = after_q7();
        fx.company.authorized_by_class.insert("seed".into(), 5_999_999);
        fx.company.authorized_by_class.insert("common".into(), 17_000_000);
        let r = cover(&fx, false);
        assert_eq!(r.verdict, Verdict::Gap);
        let s = get(&r, "class:seed");
        assert_eq!((s.code.as_str(), s.detail["shortfall"].as_str()), ("unauthorized_issuance", "1"));
        assert_eq!(get(&r, "class:common").detail["shortfall"], "655555");
    }

    #[test]
    fn missing_authorization_is_a_typed_absence() {
        let mut fx = after_q7();
        fx.company.authorized_by_class.remove("seed1");
        let r = cover(&fx, false);
        let s = get(&r, "class:seed1");
        assert_eq!((s.verdict, s.code.as_str()), (Verdict::Gap, "authorized_unstated"));
    }

    #[test]
    fn locked_scenario_counts_instrument_conversions_on_common() {
        // Scenario (q8 locked): note 182,360 + bridge SAFE 615,100 = 797,460 more common needed.
        let r = cover(&after_q7(), true);
        let c = get(&r, "class:common");
        assert_eq!(c.detail["instrumentConversions"], "797460");
        assert_eq!(c.detail["required"], "18453015");
        assert!(r.passes());
    }
}
