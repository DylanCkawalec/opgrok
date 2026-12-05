//! `cap.safe.convert` and `cap.note.convert`.
//!
//! Post-money SAFE (YC, valuation cap only): Safe Price = Post-Money Valuation Cap ÷ Company
//! Capitalization, where CC includes the converting SAFEs themselves and the unissued pool but
//! excludes a pool increase made in connection with the financing; shares = max(Purchase ÷ standard
//! price, Purchase ÷ Safe Price), floored. A recorded issuance must be floor or ceil of the exact value.
//! Note: amount = principal + simple interest on the extract's day count; price = min(round price ×
//! (1 − discount), cap ÷ the extract's cap denominator); shares = floor(amount ÷ price).
//! Unconverted instruments convert **only** inside an owner-locked scenario (ban `CONVERT_SILENT`).

use super::{fd, Finding, Report, Verdict};
use crate::civil::Date;
use crate::fixture::{Fixture, Instrument};
use crate::q::Q;
use std::collections::BTreeMap;

pub const SAFE: &str = "cap.safe.convert";
pub const NOTE: &str = "cap.note.convert";
pub const SCENARIO: &str = "cap.scenario.convert";

fn is_post_money_safe(i: &Instrument) -> bool {
    i.kind == "post-money SAFE" && i.cap_basis.as_deref() == Some("post-money")
}

/// Company Capitalization for post-money SAFEs on `base` (everything but the converting SAFEs):
/// CC = base + Σ S_i with S_i = own_i · CC, so CC = base / (1 − Σ own_i), own_i = purchase_i / cap_i.
pub fn company_capitalization(base: Q, safes: &[&Instrument]) -> Result<Q, String> {
    let mut own = Q::ZERO;
    for s in safes {
        let cap = s
            .valuation_cap
            .ok_or_else(|| format!("{}: valuation cap Absence", s.instrument_id))?;
        own = own + Q::new(s.purchase_amount, cap);
    }
    if own >= Q::ONE {
        return Err("SAFE ownership >= 100%".into());
    }
    Ok(base / (Q::ONE - own))
}

/// Shares for one post-money SAFE at `cc` and `standard` price: (shares, exact chosen value, safe price).
pub fn safe_shares(s: &Instrument, cc: Q, standard: Q) -> Result<(i128, Q, Q), String> {
    let cap = s
        .valuation_cap
        .ok_or_else(|| format!("{}: valuation cap Absence", s.instrument_id))?;
    let price = Q::int(cap) / cc;
    let at_cap = Q::int(s.purchase_amount) / price;
    let at_std = Q::int(s.purchase_amount) / standard;
    let exact = at_cap.max(at_std);
    Ok((exact.floor(), exact, price))
}

/// Recorded conversions at a priced close (the pre-seed SAFEs at the seed close).
pub fn safe_at_close(fx: &Fixture) -> Report {
    let mut f = Vec::new();
    let mut by_round: BTreeMap<&str, Vec<&Instrument>> = BTreeMap::new();
    for i in fx.instruments.iter().filter(|i| i.converted_at.is_some()) {
        by_round
            .entry(i.converted_at.as_deref().unwrap())
            .or_default()
            .push(i);
    }
    let p = &fx.pre_seed_capitalization;
    for (round, safes) in by_round {
        if safes.iter().any(|s| !is_post_money_safe(s)) {
            for s in safes.iter().filter(|s| !is_post_money_safe(s)) {
                f.push(
                    Finding::new(
                        &s.instrument_id,
                        Verdict::Blocked,
                        "unsupported_instrument_terms",
                    )
                    .with("kind", &s.kind),
                );
            }
            continue;
        }
        let base = Q::int(p.issued_common + p.options_outstanding + p.unissued_pool);
        let standard = match fx
            .rounds
            .iter()
            .find(|r| r.round_id == round)
            .map(|r| Q::parse(&r.price_per_share))
        {
            Some(Ok(x)) => x,
            _ => match Q::parse(&p.standard_price) {
                Ok(x) => x,
                Err(e) => {
                    f.push(
                        Finding::new(round, Verdict::Blocked, "standard_price_absent")
                            .with("error", e),
                    );
                    continue;
                }
            },
        };
        let cc = match company_capitalization(base, &safes) {
            Ok(c) => c,
            Err(e) => {
                f.push(Finding::new(round, Verdict::Gap, "safe_terms_absent").with("error", e));
                continue;
            }
        };
        for s in safes {
            let (_, exact, price) = safe_shares(s, cc, standard).expect("cap checked above");
            let x = |v: Verdict, c: &str| {
                Finding::new(&s.instrument_id, v, c)
                    .with("companyCapitalization", cc)
                    .with("safePrice", price)
                    .with("exactShares", exact)
                    .with("round", round)
            };
            match s.recorded_shares {
                Some(r) if r == exact.floor() || r == exact.ceil() => {
                    f.push(x(Verdict::Pass, "recorded_conversion_matches").with("recorded", r))
                }
                Some(r) => f.push(
                    x(Verdict::Contradiction, "recorded_conversion_differs")
                        .with("recorded", r)
                        .with("floor", exact.floor()),
                ),
                None => f.push(x(Verdict::Gap, "recorded_shares_absent")),
            }
        }
    }
    Report::of(SAFE, f)
}

/// The note amount (principal + simple interest) from `start` to `to`. Absence of any term blocks.
pub fn note_amount(n: &Instrument, to: &str) -> Result<(i64, Q), String> {
    let rate = Q::parse(n.interest_rate.as_deref().ok_or("interest rate Absence")?)?;
    match (n.interest.as_deref(), n.day_count.as_deref()) {
        (Some("simple"), Some("actual/365")) => {}
        (i, d) => return Err(format!("interest {i:?} / day count {d:?}: not stated as simple actual/365 in the extract (Absence)")),
    }
    let start = Date::parse(n.date.as_deref().ok_or("note date Absence")?)?;
    let days = start.days_to(&Date::parse(to)?);
    Ok((
        days,
        Q::int(n.purchase_amount) + Q::int(n.purchase_amount) * rate * Q::new(days as i128, 365),
    ))
}

/// A locked conversion scenario: note shares, bridge SAFE shares, new shares, post FD, holder %.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioResult {
    pub scenario_id: String,
    pub label: String,
    pub note_days: i64,
    pub note_interest: Q,
    pub note_price: Q,
    pub note_shares: i128,
    pub safe_cc: Q,
    pub safe_price: Q,
    pub safe_shares: i128,
    pub new_shares: i128,
    pub post_fd: i128,
    pub pct: BTreeMap<String, Q>,
}

/// Runs the owner's scenario (q8). `locked` must be true: without an owner lock nothing converts.
pub fn scenario(fx: &Fixture, locked: bool) -> Result<ScenarioResult, Finding> {
    if !locked {
        return Err(
            Finding::new(&fx.scenario.scenario_id, Verdict::Blocked, "CONVERT_SILENT").with(
                "why",
                "no owner-locked scenario (q8); instruments print unconverted",
            ),
        );
    }
    let t = fd::compute(fx);
    let Some(fd_prior) = t.fd else {
        return Err(Finding::new(
            &fx.scenario.scenario_id,
            Verdict::Blocked,
            "fd_inputs_unreconciled",
        ));
    };
    let sc = &fx.scenario;
    let bad = |c: &str, e: String| Finding::new(&sc.scenario_id, Verdict::Gap, c).with("error", e);
    let price = Q::parse(&sc.price).map_err(|e| bad("scenario_price_absent", e))?;
    let open: Vec<&Instrument> = fx
        .instruments
        .iter()
        .filter(|i| i.converted_at.is_none())
        .collect();
    let mut holders: BTreeMap<String, i128> =
        t.rows.iter().map(|(h, (s, _))| (h.clone(), *s)).collect();
    // Notes first: their cap denominator is FD immediately prior, excluding Notes and SAFEs (extract).
    let mut note_shares = 0i128;
    let (mut nd, mut ni, mut np) = (0i64, Q::ZERO, Q::ZERO);
    for n in open.iter().filter(|i| i.kind == "convertible note") {
        let (days, amount) = note_amount(n, &sc.date).map_err(|e| bad("note_terms_absent", e))?;
        let disc = Q::parse(n.discount.as_deref().unwrap_or("0"))
            .map_err(|e| bad("note_terms_absent", e))?;
        let cap = n
            .valuation_cap
            .ok_or_else(|| bad("note_terms_absent", "cap Absence".into()))?;
        let p = (price * (Q::ONE - disc)).min(Q::new(cap, fd_prior));
        let sh = (amount / p).floor();
        note_shares += sh;
        *holders.entry(n.holder_id.clone()).or_default() += sh;
        (nd, ni, np) = (days, amount - Q::int(n.purchase_amount), p);
    }
    // Then post-money SAFEs: CC includes all converting securities, incl. the notes and this SAFE.
    let safes: Vec<&Instrument> = open
        .iter()
        .copied()
        .filter(|i| is_post_money_safe(i))
        .collect();
    let cc = company_capitalization(Q::int(fd_prior + note_shares), &safes)
        .map_err(|e| bad("safe_terms_absent", e))?;
    let (mut safe_total, mut sp) = (0i128, Q::ZERO);
    for s in &safes {
        let (sh, _, p) = safe_shares(s, cc, price).map_err(|e| bad("safe_terms_absent", e))?;
        safe_total += sh;
        sp = p;
        *holders.entry(s.holder_id.clone()).or_default() += sh;
    }
    let new_shares = (Q::int(sc.new_money) / price).floor();
    let post_fd = fd_prior + note_shares + safe_total + new_shares;
    let pct = holders
        .iter()
        .map(|(h, s)| (h.clone(), Q::pct(*s, post_fd)))
        .collect();
    Ok(ScenarioResult {
        scenario_id: sc.scenario_id.clone(),
        label: sc.label.clone(),
        note_days: nd,
        note_interest: ni,
        note_price: np,
        note_shares,
        safe_cc: cc,
        safe_price: sp,
        safe_shares: safe_total,
        new_shares,
        post_fd,
        pct,
    })
}

pub fn scenario_report(fx: &Fixture, locked: bool) -> Report {
    match scenario(fx, locked) {
        Err(f) => Report::of(SCENARIO, vec![f]),
        Ok(s) => Report::of(
            SCENARIO,
            vec![
                Finding::new(&s.scenario_id, Verdict::Pass, "scenario_locked")
                    .with("label", &s.label)
                    .with("noteShares", s.note_shares)
                    .with("safeShares", s.safe_shares)
                    .with("newShares", s.new_shares)
                    .with("postFd", s.post_fd),
            ],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exp() -> serde_json::Value {
        serde_json::from_str(crate::fixture::FERROW_Q3).unwrap()
    }
    fn corrected() -> Fixture {
        let mut fx = Fixture::ferrow();
        fx.ledger
            .rows
            .iter_mut()
            .find(|r| r.holding_id == "hd.emp-2.common")
            .unwrap()
            .shares = 60_000;
        fx
    }

    #[test]
    fn control_seed_close_conversion_matches_floor_rule() {
        let r = safe_at_close(&Fixture::ferrow());
        assert!(r.passes(), "{:?}", r.failing());
        let e = exp();
        let j = r
            .findings
            .iter()
            .find(|x| x.subject == "i.safe-juniper")
            .unwrap();
        assert_eq!(
            j.detail["safePrice"],
            e["expected"]["pre_seed"]["safePrice"].as_str().unwrap()
        ); // 72/95
        assert_eq!(j.detail["companyCapitalization"], "95000000/9");
        assert_eq!(j.detail["recorded"], "659722");
        let c = r
            .findings
            .iter()
            .find(|x| x.subject == "i.safe-calder")
            .unwrap();
        assert_eq!(c.detail["recorded"], "395833"); // 659,722 + 395,833 = 1,055,555
    }

    #[test]
    fn mutated_recorded_conversion_is_a_contradiction() {
        let mut fx = Fixture::ferrow();
        fx.instruments
            .iter_mut()
            .find(|i| i.instrument_id == "i.safe-juniper")
            .unwrap()
            .recorded_shares = Some(659_724);
        let r = safe_at_close(&fx);
        assert_eq!(r.failing()[0].code, "recorded_conversion_differs");
    }

    #[test]
    fn unlocked_scenario_refuses_convert_silent() {
        let e = scenario(&corrected(), false).unwrap_err();
        assert_eq!(
            (e.verdict, e.code.as_str()),
            (Verdict::Blocked, "CONVERT_SILENT")
        );
    }

    #[test]
    fn note_interest_q3_is_77_days_3164_38() {
        let fx = Fixture::ferrow();
        let (d, amt) = note_amount(fx.instrument("i.note-harbor").unwrap(), "2026-09-30").unwrap();
        assert_eq!(d, 77);
        assert_eq!((amt - Q::int(250_000)).to_string(), "231000/73");
        assert_eq!((amt - Q::int(250_000)).fixed(2), "3164.38");
    }

    #[test]
    fn note_without_day_count_blocks() {
        let mut fx = corrected();
        fx.instruments
            .iter_mut()
            .find(|i| i.instrument_id == "i.note-harbor")
            .unwrap()
            .day_count = None;
        assert_eq!(scenario(&fx, true).unwrap_err().code, "note_terms_absent");
    }

    #[test]
    fn locked_series_a_scenario_matches_the_brief() {
        let s = scenario(&corrected(), true).unwrap();
        let e = &exp()["expected"]["scenario"];
        assert_eq!(s.note_days, 200);
        assert_eq!(
            s.note_interest.to_string(),
            e["noteInterest"].as_str().unwrap()
        );
        assert_eq!(s.note_interest.fixed(2), "8219.18");
        assert_eq!(s.note_price.to_string(), e["notePrice"].as_str().unwrap()); // cap price beats $2.00
        assert_eq!(s.note_shares, 182_360);
        assert_eq!(
            s.safe_cc.to_string(),
            e["bridgeCompanyCapitalization"].as_str().unwrap()
        );
        assert_eq!(s.safe_cc.fixed(2), "18453015.52");
        assert_eq!(s.safe_price.fixed(6), "1.625751");
        assert_eq!(s.safe_shares, 615_100);
        assert_eq!(s.new_shares, 4_000_000);
        assert_eq!(s.post_fd, 22_453_015);
        for (h, want) in e["pct"].as_object().unwrap() {
            assert_eq!(s.pct[h].to_string(), want.as_str().unwrap(), "{h}");
        }
        assert_eq!(s.pct["h.cobalt-ridge-ii"].fixed(2), "16.10");
    }
}
