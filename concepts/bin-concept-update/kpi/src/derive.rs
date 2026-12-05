//! The Update circuits. Each one is a pure function of the pinned Current Context
//! (ledger, founder draft, last sealed update, last sealed VDR packet), sealed as a
//! Mode 2 envelope, and each row it adds to the derived table names the envelope that
//! produced it (`source = <circuit>@<hash12>`).
//!
//! ```text
//! update.kpi.burn         monthly operating net burn, trailing-3-month mean per quarter
//! update.kpi.rollforward  bank cash explained by flows, month and quarter residuals
//! update.kpi.growth       MRR, ARR = 12 x MRR, QoQ / MoM growth, revenue, headcount, customers
//! update.kpi.runway       bank cash / T3M burn, floored to a tenth; DefaultAlive is typed
//! update.kpi.reconcile    last sealed update vs the ledger, same period (restatements)
//! update.kpi.vdr_check    last sealed VDR packet vs the ledger at the packet's as-of
//! update.kpi.stated_check the founder's draft vs the computed figure, current period
//! ```
//!
//! A mismatch is a finding, not a failure: the envelope passes, the row says
//! `mismatch`, both figures and the signed delta are kept. Nothing is averaged.

use crate::math::{self, Cents, Recon, Runway};
use crate::rows::{self, Row};
use opgrok_circuit_artifact::{
    ConstraintCheck, Envelope, FieldSpec, FieldType as T, Guidance, Mode, ProofStatus, SchemaRef,
    Verdict,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const CIRCUIT_VERSION: &str = "0.1.0";
pub const CIRCUITS: [&str; 7] = [
    "update.kpi.burn",
    "update.kpi.rollforward",
    "update.kpi.growth",
    "update.kpi.runway",
    "update.kpi.reconcile",
    "update.kpi.vdr_check",
    "update.kpi.stated_check",
];

/// KPI key -> (derived attribute, unit). The reconciliation circuits compare on these.
pub const KPI_MAP: [(&str, &str, &str); 9] = [
    ("mrr", "mrr.end", "USD"),
    ("arr", "arr.end", "USD"),
    ("revenue", "revenue.total", "USD"),
    ("growth", "growth.mrr_qoq", "pct"),
    ("cash", "cash.end", "USD"),
    ("burn", "burn.t3m", "USD"),
    ("runway", "runway.months", "months"),
    ("headcount", "headcount.end", "count"),
    ("customers", "customers.end", "count"),
];

pub struct Inputs<'a> {
    pub subject: &'a str,
    /// Current reporting period: a quarter (`2026-Q3`) or a month (`2026-09`).
    pub current: &'a str,
    pub ledger: &'a [Row],
    pub draft: &'a [Row],
    pub prior: &'a [Row],
    pub vdr: &'a [Row],
}

#[derive(Debug, Clone)]
pub struct Derived {
    pub rows: Vec<Row>,
    pub envelopes: Vec<Envelope>,
}

impl Derived {
    pub fn csv(&self) -> Result<String, String> {
        rows::write(
            &[
                "SYNTHETIC - bin-concept-update derived KPI table (Mode 2). Do not edit: `bin-concept-update derive --write` re-derives it.",
                "Every row names the Mode 2 envelope that produced it (source = circuit@hash12). Fictional company.",
            ],
            &self.rows,
        )
    }
    pub fn get(&self, attribute: &str, period: &str) -> Option<&Row> {
        self.rows
            .iter()
            .find(|r| r.attribute == attribute && r.period == period)
    }
}

// ---------- calendar helpers (no clock: periods are strings) ----------

pub fn is_month(p: &str) -> bool {
    p.len() == 7
        && p.as_bytes()[4] == b'-'
        && p[..4].bytes().all(|b| b.is_ascii_digit())
        && p[5..]
            .parse::<u32>()
            .map(|m| (1..=12).contains(&m))
            .unwrap_or(false)
}

pub fn quarter_of_month(m: &str) -> String {
    let mo: u32 = m[5..7].parse().unwrap_or(1);
    format!("{}-Q{}", &m[..4], (mo - 1) / 3 + 1)
}

pub fn quarter_months(q: &str) -> Option<[String; 3]> {
    let (y, n) = q.split_once("-Q")?;
    let n: u32 = n.parse().ok().filter(|n| (1..=4).contains(n))?;
    let f = |i: u32| format!("{y}-{:02}", (n - 1) * 3 + i);
    Some([f(1), f(2), f(3)])
}

pub fn prev_quarter(q: &str) -> Option<String> {
    let (y, n) = q.split_once("-Q")?;
    let y: i32 = y.parse().ok()?;
    let n: u32 = n.parse().ok()?;
    Some(if n == 1 {
        format!("{}-Q4", y - 1)
    } else {
        format!("{y}-Q{}", n - 1)
    })
}

pub fn prev_month(m: &str) -> Option<String> {
    let y: i32 = m.get(..4)?.parse().ok()?;
    let mo: u32 = m.get(5..7)?.parse().ok()?;
    Some(if mo == 1 {
        format!("{}-12", y - 1)
    } else {
        format!("{y}-{:02}", mo - 1)
    })
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

pub fn month_end(m: &str) -> String {
    let y: i32 = m[..4].parse().unwrap_or(2000);
    let mo: u32 = m[5..7].parse().unwrap_or(1);
    format!("{m}-{:02}", days_in_month(y, mo))
}

pub fn quarter_end(q: &str) -> String {
    quarter_months(q)
        .map(|ms| month_end(&ms[2]))
        .unwrap_or_default()
}

/// `2026-03-31` -> `2026-Q1` when the date is a quarter end.
pub fn quarter_of_date(d: &str) -> Option<String> {
    let m = d.get(..7)?;
    if !is_month(m) {
        return None;
    }
    let q = quarter_of_month(m);
    (quarter_end(&q) == d).then_some(q)
}

/// Last day of a month (`2026-09` -> `2026-09-30`) or of a quarter.
pub fn period_end(p: &str) -> String {
    if is_month(p) {
        month_end(p)
    } else {
        quarter_end(p)
    }
}

/// `true` for `YYYY-QN`.
pub fn is_quarter(p: &str) -> bool {
    quarter_months(p).is_some() && prev_quarter(p).is_some()
}

/// The closed months a reporting period spans: a quarter's three, or the month itself.
pub fn bucket_months(p: &str) -> Option<Vec<String>> {
    if is_month(p) {
        Some(vec![p.to_string()])
    } else {
        quarter_months(p).map(|m| m.to_vec())
    }
}

/// The reporting period before `p` at the same cadence.
pub fn prev_period(p: &str) -> Option<String> {
    if is_month(p) {
        prev_month(p)
    } else {
        prev_quarter(p)
    }
}

/// The trailing three months T3M burn averages for period `p`: a quarter's own
/// months, or a month and the two before it.
pub fn burn_window(p: &str) -> Option<Vec<String>> {
    if is_month(p) {
        let b = prev_month(p)?;
        let a = prev_month(&b)?;
        Some(vec![a, b, p.to_string()])
    } else {
        quarter_months(p).map(|m| m.to_vec())
    }
}

/// The id token a period takes in node ids: `2026-Q3` -> `q3`, `2026-09` -> `m09`.
pub fn period_token(p: &str) -> String {
    if is_month(p) {
        format!("m{}", &p[5..7])
    } else {
        p.split_once("-Q")
            .map(|(_, n)| format!("q{n}"))
            .unwrap_or_default()
    }
}

/// The growth attribute for a cadence: quarter over quarter, or month over month.
pub fn growth_attr(p: &str) -> &'static str {
    if is_month(p) {
        "growth.mrr_mom"
    } else {
        "growth.mrr_qoq"
    }
}

/// A KPI key's derived attribute and unit at the cadence of `current`.
pub fn kpi_attr(key: &str, current: &str) -> Option<(&'static str, &'static str)> {
    KPI_MAP.iter().find(|(k, _, _)| *k == key).map(|(k, a, u)| {
        if *k == "growth" {
            (growth_attr(current), *u)
        } else {
            (*a, *u)
        }
    })
}

/// A sealed as-of date mapped to a reporting period at the cadence of `current`:
/// a month end under monthly cadence, a quarter end under quarterly cadence.
pub fn period_of_date(d: &str, current: &str) -> Option<String> {
    if is_month(current) {
        let m = d.get(..7)?;
        (is_month(m) && month_end(m) == d).then(|| m.to_string())
    } else {
        quarter_of_date(d)
    }
}

// ---------- typed values ----------

/// Parse a cell by unit into the integer the circuits compare (cents, tenths, count).
pub fn parse_unit(unit: &str, v: &str) -> Result<i64, String> {
    match unit {
        "USD" => math::parse_usd(v),
        "months" | "pct" => math::parse_tenths(v),
        "count" => v
            .trim()
            .parse::<i64>()
            .map_err(|_| format!("not a count: `{v}`")),
        u => Err(format!("unit `{u}` is not numeric")),
    }
}

pub fn fmt_unit(unit: &str, x: i64) -> String {
    match unit {
        "USD" => math::fmt_usd(x),
        "months" | "pct" => math::fmt_tenths(x),
        _ => x.to_string(),
    }
}

/// Display text for prose and the PDF: `$163,400`, `15.8 months`, `15.2%`, `22`.
pub fn display(unit: &str, v: &str) -> String {
    match (unit, parse_unit(unit, v)) {
        ("USD", Ok(c)) => math::usd_display(c),
        ("months", Ok(t)) => format!("{} months", math::fmt_tenths(t)),
        ("pct", Ok(t)) => format!("{}%", math::fmt_tenths(t)),
        ("count", Ok(n)) => math::count_display(n),
        _ => v.to_string(),
    }
}

struct Ledger<'a> {
    ix: BTreeMap<(String, String), &'a Row>,
}

impl Ledger<'_> {
    fn usd(&self, attr: &str, p: &str) -> Result<Option<Cents>, String> {
        match self.ix.get(&(attr.to_string(), p.to_string())) {
            None => Ok(None),
            Some(r) if r.value.is_empty() => Ok(None),
            Some(r) => math::parse_usd(&r.value)
                .map(Some)
                .map_err(|e| format!("{attr} {p}: {e}")),
        }
    }
    fn count(&self, attr: &str, p: &str) -> Result<Option<i64>, String> {
        match self.ix.get(&(attr.to_string(), p.to_string())) {
            None => Ok(None),
            Some(r) if r.value.is_empty() => Ok(None),
            Some(r) => parse_unit("count", &r.value)
                .map(Some)
                .map_err(|e| format!("{attr} {p}: {e}")),
        }
    }
}

// ---------- envelope plumbing ----------

fn schema(id: &str, fields: &[&str]) -> SchemaRef {
    SchemaRef {
        id: id.into(),
        version: 1,
        fields: fields
            .iter()
            .map(|f| FieldSpec::req(f, T::Any, ""))
            .collect(),
        closed: true,
    }
}

fn check(id: &str, holds: bool, detail: String) -> ConstraintCheck {
    ConstraintCheck {
        constraint_id: id.into(),
        holds,
        proof_status: ProofStatus::RuntimeChecked,
        detail,
    }
}

struct Pending {
    circuit: &'static str,
    input: Value,
    output: Value,
    constraints: Vec<ConstraintCheck>,
    rows: Vec<Row>,
    summary: String,
}

fn seal(p: Pending, subject: &str, current: &str) -> Result<(Envelope, Vec<Row>), String> {
    let mut env = Envelope::new(
        p.circuit,
        CIRCUIT_VERSION,
        Mode::Mode2Runtime,
        schema(
            &format!("{}.input", p.circuit),
            &["subject", "current", "rows"],
        ),
        schema(&format!("{}.output", p.circuit), &["rows", "findings"]),
    );
    env.input = p.input;
    env.output = p.output;
    env.verdict = if p.constraints.iter().all(|c| c.holds) {
        Verdict::Pass
    } else {
        Verdict::Fail
    };
    env.constraints = p.constraints;
    env.guidance = Guidance {
        summary: p.summary,
        next_actions: vec![],
        read_first: vec!["concepts/bin-concept-update/docs/schemas/BINARY.md".into()],
    };
    env.telemetry.run_id = format!("{}-{subject}-{current}", p.circuit);
    let env = env.seal().map_err(|e| format!("{}: {e}", p.circuit))?;
    let tag = format!("{}@{}", p.circuit, &env.content_hash[7..19]);
    let rows = p
        .rows
        .into_iter()
        .map(|mut r| {
            r.subject = subject.to_string();
            r.as_of = period_end(&r.period);
            r.source = tag.clone();
            r
        })
        .collect();
    Ok((env, rows))
}

fn row(attr: &str, period: &str, unit: &str, v: String) -> Row {
    Row::new("", attr, period, unit, &v)
}

fn rows_json(rows: &[Row]) -> Value {
    Value::Array(
        rows.iter()
            .map(|r| json!([r.attribute, r.period, r.unit, r.value]))
            .collect(),
    )
}

fn input_rows(rows: &[&Row]) -> Value {
    let mut v: Vec<Value> = rows
        .iter()
        .map(|r| json!([r.attribute, r.period, r.unit, r.value]))
        .collect();
    v.sort_by_key(|x| x.to_string());
    Value::Array(v)
}

/// Run every circuit over the Current Context. Pure: no I/O, no clock.
pub fn derive(i: &Inputs) -> Result<Derived, String> {
    let monthly_mode = is_month(i.current);
    if !monthly_mode && !is_quarter(i.current) {
        return Err(format!(
            "current period `{}` is neither a month (YYYY-MM) nor a quarter (YYYY-QN)",
            i.current
        ));
    }
    let ix = rows::index(i.ledger, i.subject)?;
    let led = Ledger { ix };
    let months: BTreeSet<String> = led
        .ix
        .keys()
        .filter(|(_, p)| is_month(p))
        .map(|(_, p)| p.clone())
        .collect();
    // Reporting buckets at the room's cadence: every quarter, or every month.
    let quarters: BTreeSet<String> = if monthly_mode {
        months.clone()
    } else {
        months.iter().map(|m| quarter_of_month(m)).collect()
    };
    let ledger_rows: Vec<&Row> = led.ix.values().copied().collect();
    let base_input =
        |rows: Value| json!({"subject": i.subject, "current": i.current, "rows": rows});

    let mut envelopes = Vec::new();
    let mut all: Vec<Row> = Vec::new();

    // ---- update.kpi.burn ----
    let mut out = Vec::new();
    let mut monthly: BTreeMap<String, Cents> = BTreeMap::new();
    for m in &months {
        if let (Some(c), Some(d)) = (
            led.usd("cash.collections", m)?,
            led.usd("cash.disbursements", m)?,
        ) {
            let b = math::net_burn(c, d);
            monthly.insert(m.clone(), b);
            out.push(row("burn.net", m, "USD", math::fmt_usd(b)));
        }
    }
    let mut ok1 = true;
    let mut detail1 = Vec::new();
    for q in &quarters {
        let ms = burn_window(q).unwrap();
        let w: Option<Vec<Cents>> = ms.iter().map(|m| monthly.get(m).copied()).collect();
        if let Some(w) = w {
            let t3m = math::mean(&w).unwrap();
            let total: Cents = w.iter().sum();
            let gap = (3 * t3m - total).abs();
            ok1 &= gap <= 2;
            detail1.push(format!("{q} |3*t3m-total|={gap}c"));
            out.push(row("burn.t3m", q, "USD", math::fmt_usd(t3m)));
            if !monthly_mode {
                out.push(row("burn.total", q, "USD", math::fmt_usd(total)));
            }
        }
    }
    let flows: Vec<&Row> = ledger_rows
        .iter()
        .copied()
        .filter(|r| r.attribute == "cash.collections" || r.attribute == "cash.disbursements")
        .collect();
    let (env, r) = seal(
        Pending {
            circuit: "update.kpi.burn",
            input: base_input(input_rows(&flows)),
            output: json!({"rows": rows_json(&out), "findings": []}),
            constraints: vec![check(
                "C-UK1",
                ok1,
                format!("T3M mean within 2 cents of total/3 ({})", detail1.join("; ")),
            )],
            rows: out,
            summary: "Operating net burn = disbursements - collections; financing excluded. T3M = mean of the quarter's three months.".into(),
        },
        i.subject,
        i.current,
    )?;
    envelopes.push(env);
    all.extend(r);

    // ---- update.kpi.rollforward ----
    let mut out = Vec::new();
    let mut findings = Vec::new();
    let mut monthly_res: BTreeMap<String, Cents> = BTreeMap::new();
    for m in &months {
        let pm = prev_month(m).unwrap();
        if let (Some(open), Some(close), Some(c), Some(d)) = (
            led.usd("cash.end", &pm)?,
            led.usd("cash.end", m)?,
            led.usd("cash.collections", m)?,
            led.usd("cash.disbursements", m)?,
        ) {
            let f = led.usd("cash.financing", m)?.unwrap_or(0);
            monthly_res.insert(m.clone(), math::residual(open, c, d, f, close));
        }
    }
    let mut ok2 = true;
    for q in &quarters {
        let ms = bucket_months(q).unwrap();
        let pq_last = prev_month(&ms[0]).unwrap();
        let open = led.usd("cash.end", &pq_last)?;
        let close = led.usd("cash.end", ms.last().unwrap())?;
        let mut sum = Some((0i64, 0i64, 0i64));
        for m in &ms {
            match (
                led.usd("cash.collections", m)?,
                led.usd("cash.disbursements", m)?,
            ) {
                (Some(c), Some(d)) => {
                    let f = led.usd("cash.financing", m)?.unwrap_or(0);
                    sum = sum.map(|(a, b, e)| (a + c, b + d, e + f));
                }
                _ => sum = None,
            }
        }
        if let Some(c) = close {
            out.push(row("cash.end", q, "USD", math::fmt_usd(c)));
        }
        let status = match (open, close, sum) {
            (Some(o), Some(c), Some((co, di, fi))) => {
                let res = math::residual(o, co, di, fi, c);
                out.push(row(
                    "cash.implied",
                    q,
                    "USD",
                    math::fmt_usd(o + co - di + fi),
                ));
                out.push(row("rollforward.residual", q, "USD", math::fmt_usd(res)));
                let mres: Option<Vec<Cents>> =
                    ms.iter().map(|m| monthly_res.get(m).copied()).collect();
                if let Some(mres) = mres {
                    ok2 &= mres.iter().sum::<Cents>() == res;
                }
                if res == 0 {
                    "ties"
                } else {
                    findings.push(json!({"period": q, "residual": math::fmt_usd(res)}));
                    "residual"
                }
            }
            (Some(o), None, Some((co, di, fi))) => {
                out.push(row(
                    "cash.implied",
                    q,
                    "USD",
                    math::fmt_usd(o + co - di + fi),
                ));
                findings.push(json!({"period": q, "missing": "bank cash.end at quarter end"}));
                "unverifiable"
            }
            _ => {
                findings.push(json!({"period": q, "missing": "opening or closing bank balance, or a month of flows"}));
                "unverifiable"
            }
        };
        out.push(row("rollforward.status", q, "status", status.into()));
    }
    let cash_rows: Vec<&Row> = ledger_rows
        .iter()
        .copied()
        .filter(|r| r.attribute.starts_with("cash."))
        .collect();
    let (env, r) = seal(
        Pending {
            circuit: "update.kpi.rollforward",
            input: base_input(input_rows(&cash_rows)),
            output: json!({"rows": rows_json(&out), "findings": findings}),
            constraints: vec![check(
                "C-UK2",
                ok2,
                "monthly residuals telescope to the quarter residual".into(),
            )],
            rows: out,
            summary: "Bank close = open + collections - disbursements + financing. A non-zero residual or a missing bank balance is surfaced, never plugged.".into(),
        },
        i.subject,
        i.current,
    )?;
    envelopes.push(env);
    all.extend(r);

    // ---- update.kpi.growth ----
    let mut out = Vec::new();
    let mut findings = Vec::new();
    let mut ok3 = true;
    let mut qmrr: BTreeMap<String, Cents> = BTreeMap::new();
    for q in &quarters {
        let ms = bucket_months(q).unwrap();
        let last = ms.last().unwrap();
        match led.usd("mrr", last)? {
            Some(m) => {
                qmrr.insert(q.clone(), m);
                let a = math::arr(m);
                ok3 &= a == m * 12;
                out.push(row("mrr.end", q, "USD", math::fmt_usd(m)));
                out.push(row("arr.end", q, "USD", math::fmt_usd(a)));
            }
            None => {
                out.push(row("mrr.status", q, "status", "missing".into()));
                findings.push(json!({"period": q, "missing": "mrr"}));
            }
        }
        let rev: Option<Vec<Cents>> = ms
            .iter()
            .map(|m| led.usd("revenue", m))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .collect();
        if let Some(rev) = rev {
            out.push(row(
                "revenue.total",
                q,
                "USD",
                math::fmt_usd(rev.iter().sum()),
            ));
        }
        for (attr, key) in [("headcount", "headcount"), ("customers", "customers")] {
            match led.count(attr, last)? {
                Some(n) => out.push(row(&format!("{key}.end"), q, "count", n.to_string())),
                None => {
                    out.push(row(&format!("{key}.status"), q, "status", "missing".into()));
                    findings.push(json!({"period": q, "missing": attr}));
                }
            }
        }
    }
    for q in quarters.iter().filter(|_| !monthly_mode) {
        let pq = prev_quarter(q).unwrap();
        if let (Some(a), Some(b)) = (qmrr.get(&pq), qmrr.get(q)) {
            if let Some(g) = math::growth_tenths(*a, *b) {
                out.push(row("growth.mrr_qoq", q, "pct", math::fmt_tenths(g)));
            }
        }
    }
    for m in &months {
        let pm = prev_month(m).unwrap();
        if let (Some(a), Some(b)) = (led.usd("mrr", &pm)?, led.usd("mrr", m)?) {
            if let Some(g) = math::growth_tenths(a, b) {
                out.push(row("growth.mrr_mom", m, "pct", math::fmt_tenths(g)));
            }
        }
    }
    let g_rows: Vec<&Row> = ledger_rows
        .iter()
        .copied()
        .filter(|r| ["mrr", "revenue", "headcount", "customers"].contains(&r.attribute.as_str()))
        .collect();
    let (env, r) = seal(
        Pending {
            circuit: "update.kpi.growth",
            input: base_input(input_rows(&g_rows)),
            output: json!({"rows": rows_json(&out), "findings": findings}),
            constraints: vec![check("C-UK3", ok3, "ARR = 12 x end-of-quarter MRR for every quarter".into())],
            rows: out,
            summary: "MRR at quarter end, ARR = 12 x MRR (one definition), growth in tenths of a percent, revenue summed, headcount and customers at quarter end; a missing month is a typed `missing`, never interpolated.".into(),
        },
        i.subject,
        i.current,
    )?;
    envelopes.push(env);
    all.extend(r);

    // ---- update.kpi.runway ----
    let get = |all: &[Row], a: &str, p: &str| -> Option<String> {
        all.iter()
            .find(|r| r.attribute == a && r.period == p)
            .map(|r| r.value.clone())
    };
    let mut out = Vec::new();
    let mut findings = Vec::new();
    let mut ok4 = true;
    let mut used = Vec::new();
    for q in &quarters {
        let Some(b) = get(&all, "burn.t3m", q) else {
            continue;
        };
        let burn = math::parse_usd(&b)?;
        used.push(row("burn.t3m", q, "USD", b.clone()));
        match get(&all, "cash.end", q) {
            Some(c) => {
                let cash = math::parse_usd(&c)?;
                used.push(row("cash.end", q, "USD", c.clone()));
                match math::runway(cash, burn) {
                    Runway::Months(t) => {
                        if cash > 0 {
                            let lo = t as i128 * burn as i128;
                            let hi = (t as i128 + 1) * burn as i128;
                            ok4 &= lo <= cash as i128 * 10 && (cash as i128 * 10) < hi;
                        }
                        out.push(row("runway.months", q, "months", math::fmt_tenths(t)));
                        out.push(row("runway.status", q, "status", "computed".into()));
                    }
                    Runway::DefaultAlive => {
                        out.push(row("runway.status", q, "status", "default_alive".into()))
                    }
                }
            }
            None => {
                findings.push(json!({"period": q, "missing": "bank cash.end; runway is not computed from implied cash"}));
                out.push(row("runway.status", q, "status", "needs_evidence".into()));
            }
        }
    }
    let used_refs: Vec<&Row> = used.iter().collect();
    let (env, r) = seal(
        Pending {
            circuit: "update.kpi.runway",
            input: base_input(input_rows(&used_refs)),
            output: json!({"rows": rows_json(&out), "findings": findings}),
            constraints: vec![check("C-UK4", ok4, "runway t satisfies t*burn <= 10*cash < (t+1)*burn (floor to a tenth)".into())],
            rows: out,
            summary: "Runway = bank cash / T3M net burn, floored to a tenth of a month. Burn <= 0 is DefaultAlive (typed). Missing bank cash stops the number.".into(),
        },
        i.subject,
        i.current,
    )?;
    envelopes.push(env);
    all.extend(r);

    // ---- reconciliation circuits ----
    for (circuit, reported, prefix, label) in [
        ("update.kpi.reconcile", i.prior, "sealed.", "prior"),
        ("update.kpi.vdr_check", i.vdr, "vdr.", "vdr"),
        ("update.kpi.stated_check", i.draft, "stated.", "stated"),
    ] {
        let mut out = Vec::new();
        let mut findings = Vec::new();
        let mut used = Vec::new();
        let mut ok5 = true;
        let mut reported_rows: Vec<&Row> = reported
            .iter()
            .filter(|r| r.subject == i.subject && r.attribute.starts_with(prefix))
            .collect();
        reported_rows.sort();
        for r in reported_rows {
            let key = &r.attribute[prefix.len()..];
            let Some((attr, unit)) = kpi_attr(key, i.current) else {
                continue; // pointers (packet hashes, holdings) are not KPIs
            };
            let unit = &unit;
            let period = if label == "vdr" {
                match period_of_date(&r.period, i.current) {
                    Some(q) => q,
                    None => {
                        findings.push(json!({"key": key, "reported": r.value, "status": "unverifiable", "why": if monthly_mode { "as-of is not a month end" } else { "as-of is not a quarter end" }}));
                        out.push(row(
                            &format!("check.{label}.{key}"),
                            &r.period,
                            "status",
                            "unverifiable".into(),
                        ));
                        continue;
                    }
                }
            } else {
                r.period.clone()
            };
            if label == "stated" && period != i.current {
                continue;
            }
            used.push(r);
            let rep = parse_unit(unit, &r.value).map_err(|e| format!("{circuit}: {e}"))?;
            match get(&all, attr, &period) {
                None => {
                    findings.push(json!({"key": key, "period": period, "reported": r.value, "status": "unverifiable"}));
                    out.push(row(
                        &format!("check.{label}.{key}"),
                        &period,
                        "status",
                        "unverifiable".into(),
                    ));
                }
                Some(v) => {
                    let mut led_v = parse_unit(unit, &v)?;
                    // A founder states dollars; compare the computed figure at whole dollars.
                    if label == "stated" && *unit == "USD" {
                        led_v = math::div_round(led_v as i128, 100) as i64 * 100;
                    }
                    let (st, d) = math::reconcile(rep, led_v, 0);
                    ok5 &= rep + d == led_v; // both kept, delta exact, nothing blended
                    if st == Recon::Mismatch {
                        findings.push(json!({"key": key, "period": period, "reported": fmt_unit(unit, rep), "ledger": fmt_unit(unit, led_v), "delta": fmt_unit(unit, d), "averaged": false}));
                    }
                    out.push(row(
                        &format!("check.{label}.{key}"),
                        &period,
                        "status",
                        st.as_str().into(),
                    ));
                    out.push(row(
                        &format!("check.{label}.{key}.delta"),
                        &period,
                        unit,
                        fmt_unit(unit, d),
                    ));
                }
            }
        }
        let n = findings.len();
        let (env, r) = seal(
            Pending {
                circuit,
                input: base_input(input_rows(&used)),
                output: json!({"rows": rows_json(&out), "findings": findings}),
                constraints: vec![check("C-UK5", ok5, "reported and ledger figures both kept; delta = ledger - reported exactly; no averaged value".into())],
                rows: out,
                summary: format!("{label} figures vs the ledger-derived figure for the same period: {n} finding(s). A mismatch becomes a CONTRADICTS edge; it is never silently edited."),
            },
            i.subject,
            i.current,
        )?;
        envelopes.push(env);
        all.extend(r);
    }

    all.sort();
    Ok(Derived {
        rows: all,
        envelopes,
    })
}
