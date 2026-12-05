//! Same Current Context -> same derived bytes and the same envelope hashes, run after run.

use opgrok_concept_update_kpi::derive::{self, Inputs};
use opgrok_concept_update_kpi::rows::{self, Row};

fn ctx() -> (Vec<Row>, Vec<Row>, Vec<Row>, Vec<Row>) {
    let ledger = rows::parse(
        b"# synthetic\nsubject,attribute,period,unit,value,as_of,source,note\n\
co,cash.end,2026-03,USD,1000000,2026-03-31,bank,\n\
co,cash.collections,2026-04,USD,100,2026-04-30,bank,\nco,cash.disbursements,2026-04,USD,50100,2026-04-30,bank,\nco,cash.end,2026-04,USD,950000,2026-04-30,bank,\n\
co,cash.collections,2026-05,USD,100,2026-05-31,bank,\nco,cash.disbursements,2026-05,USD,50100,2026-05-31,bank,\nco,cash.end,2026-05,USD,900000,2026-05-31,bank,\n\
co,cash.collections,2026-06,USD,100,2026-06-30,bank,\nco,cash.disbursements,2026-06,USD,50100,2026-06-30,bank,\nco,cash.end,2026-06,USD,850000,2026-06-30,bank,\n\
co,mrr,2026-03,USD,1000,2026-03-31,billing,\nco,mrr,2026-06,USD,1100,2026-06-30,billing,\n\
co,headcount,2026-06,count,5,2026-06-30,hris,\n",
    )
    .unwrap();
    let draft = vec![
        Row::new("co", "stated.runway", "2026-Q2", "months", "18.0"),
        Row::new("co", "stated.cash", "2026-Q2", "USD", "850000"),
    ];
    let prior = vec![Row::new("co", "sealed.cash", "2026-Q1", "USD", "1000000")];
    let vdr = vec![Row::new("co", "vdr.cash", "2026-03-31", "USD", "1100000")];
    (ledger, draft, prior, vdr)
}

#[test]
fn same_context_same_bytes() {
    let (l, d, p, v) = ctx();
    let i = Inputs {
        subject: "co",
        current: "2026-Q2",
        ledger: &l,
        draft: &d,
        prior: &p,
        vdr: &v,
    };
    let a = derive::derive(&i).unwrap();
    let b = derive::derive(&i).unwrap();
    assert_eq!(a.csv().unwrap(), b.csv().unwrap());
    for (x, y) in a.envelopes.iter().zip(&b.envelopes) {
        assert_eq!(x.content_hash, y.content_hash);
        assert_eq!(x.to_pretty_json(), y.to_pretty_json());
        x.verify().unwrap();
    }
    assert_eq!(a.envelopes.len(), derive::CIRCUITS.len());
    // runway 850000 / 50000 = 17.0 months; the draft's 18.0 is a mismatch
    assert_eq!(a.get("runway.months", "2026-Q2").unwrap().value, "17.0");
    assert_eq!(
        a.get("check.stated.runway", "2026-Q2").unwrap().value,
        "mismatch"
    );
    assert_eq!(
        a.get("check.stated.runway.delta", "2026-Q2").unwrap().value,
        "-1.0"
    );
    assert_eq!(
        a.get("check.stated.cash", "2026-Q2").unwrap().value,
        "match"
    );
    assert_eq!(a.get("check.prior.cash", "2026-Q1").unwrap().value, "match");
    assert_eq!(
        a.get("check.vdr.cash", "2026-Q1").unwrap().value,
        "mismatch"
    );
    assert_eq!(
        a.get("check.vdr.cash.delta", "2026-Q1").unwrap().value,
        "-100000"
    );
    // every derived row names the envelope that produced it
    for r in &a.rows {
        let (c, h) = r.source.split_once('@').unwrap();
        let e = a.envelopes.iter().find(|e| e.circuit_id == c).unwrap();
        assert_eq!(&e.content_hash[7..19], h);
    }
}

#[test]
fn changing_one_input_changes_the_hash() {
    let (mut l, d, p, v) = ctx();
    let i = |l: &[Row]| {
        derive::derive(&Inputs {
            subject: "co",
            current: "2026-Q2",
            ledger: l,
            draft: &d,
            prior: &p,
            vdr: &v,
        })
        .unwrap()
    };
    let a = i(&l);
    l.iter_mut()
        .find(|r| r.attribute == "cash.end" && r.period == "2026-06")
        .unwrap()
        .value = "849999".into();
    let b = i(&l);
    assert_ne!(a.envelopes[1].content_hash, b.envelopes[1].content_hash);
    assert_eq!(
        b.get("rollforward.status", "2026-Q2").unwrap().value,
        "residual"
    );
    assert_eq!(
        b.get("rollforward.residual", "2026-Q2").unwrap().value,
        "-1"
    );
}

#[test]
fn missing_bank_balance_stops_runway() {
    let (mut l, d, p, v) = ctx();
    l.retain(|r| !(r.attribute == "cash.end" && r.period == "2026-06"));
    let a = derive::derive(&Inputs {
        subject: "co",
        current: "2026-Q2",
        ledger: &l,
        draft: &d,
        prior: &p,
        vdr: &v,
    })
    .unwrap();
    assert_eq!(
        a.get("runway.status", "2026-Q2").unwrap().value,
        "needs_evidence"
    );
    assert!(a.get("runway.months", "2026-Q2").is_none());
    assert_eq!(
        a.get("rollforward.status", "2026-Q2").unwrap().value,
        "unverifiable"
    );
    assert_eq!(
        a.get("check.stated.runway", "2026-Q2").unwrap().value,
        "unverifiable"
    );
}

#[test]
fn duplicate_rows_are_refused() {
    let (mut l, d, p, v) = ctx();
    l.push(l[0].clone());
    assert!(derive::derive(&Inputs {
        subject: "co",
        current: "2026-Q2",
        ledger: &l,
        draft: &d,
        prior: &p,
        vdr: &v,
    })
    .is_err());
}
