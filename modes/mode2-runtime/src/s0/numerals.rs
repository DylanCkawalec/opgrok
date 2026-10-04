//! `m2.numerals.scan` — every numeral binds to a lock.
//!
//! Source: desk `entities.csv claim` note ("recommendation.numberRefs is a list of measure
//! ids. A numeral in wordingNorm without a ref fails compile."), desk guide
//! (`scanNumerals passes`), dispute `matchRule` ("No third measure is stored") and guide
//! ("fill … a third number" is helperMayNot); plan 01 §2 ("tokenize numerals; each binds to
//! a lock id").
//!
//! Generic form: a numeral in a text property (default `wordingNorm`, or the definition's
//! `textProperties`) or in a letter line is **bound** when the same node (or line) lists, in
//! its number-ref property (default `numberRefs`), a node that is locked (trust `Saved` or a
//! `lockId`) and whose `p.value` equals the numeral.
//!
//! * **C-NU1** every numeral in a node text property is bound.
//! * **C-NU2** every number ref resolves to a node.
//! * **C-NU3** every numeral in a letter line is bound by that line's names.
//!
//! Tokenizer (assumption A-NUMERAL): a numeral is a maximal run `[+-]?[$]?digits[,digits]*
//! [.digits]?[%]?` not glued to a letter, `_` or `-`/`.` + letter (so `p.01`, `v2`,
//! `desk-01` are identifiers, not figures); ISO dates are dates, not figures.

use super::appdef::{trust_norm, AppDef, GraphView};
use super::cutoff::iso_date;
use super::kit::{seal, Rule, Spec};
use super::{GraphIn, LetterLine};
use crate::RunClock;
use opgrok_circuit_artifact::Envelope;
use serde_json::{json, Value};

pub const CIRCUIT_ID: &str = "m2.numerals.scan";
pub const CIRCUIT_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, PartialEq)]
pub struct Numeral {
    pub raw: String,
    pub value: f64,
    pub at: usize,
}

/// Tokenize the figures in `text` (see module docs for the rule).
pub fn tokenize(text: &str) -> Vec<Numeral> {
    let b: Vec<char> = text.chars().collect();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        // a figure starts at a digit that is not inside an identifier
        let prev = if i > 0 { Some(b[i - 1]) } else { None };
        let inside = match prev {
            Some(p) if word(p) => true,
            Some('.') | Some('-') | Some('/') => i >= 2 && word(b[i - 2]),
            _ => false,
        };
        if !c.is_ascii_digit() || inside {
            i += 1;
            continue;
        }
        let tail: String = b[i..b.len().min(i + 11)].iter().collect();
        if iso_date(&tail).is_some() {
            i += 10;
            continue;
        }
        let mut e = i;
        while e < b.len()
            && (b[e].is_ascii_digit()
                || ((b[e] == ',' || b[e] == '.') && e + 1 < b.len() && b[e + 1].is_ascii_digit()))
        {
            e += 1;
        }
        let pct = e < b.len() && b[e] == '%';
        let end = if pct { e + 1 } else { e };
        let next = b.get(end).copied();
        let glued = match next {
            Some(n) if word(n) => true,
            Some('-') | Some('.') | Some('_') => b.get(end + 1).is_some_and(|x| word(*x)),
            _ => false,
        };
        if !glued {
            // sign / currency directly before the digits
            let mut s = i;
            if s > 0 && b[s - 1] == '$' {
                s -= 1;
            }
            let neg = s > 0 && matches!(b[s - 1], '-' | '−') && (s < 2 || !word(b[s - 2]));
            if neg || (s > 0 && b[s - 1] == '+' && (s < 2 || !word(b[s - 2]))) {
                s -= 1;
            }
            let num: String = b[i..e].iter().filter(|c| **c != ',').collect();
            if let Ok(v) = num.parse::<f64>() {
                out.push(Numeral {
                    raw: b[s..end].iter().collect(),
                    value: if neg { -v } else { v },
                    at: s,
                });
            }
        }
        // skip the whole run (and any identifier tail it was glued to)
        let mut j = end;
        while glued && j < b.len() && (word(b[j]) || matches!(b[j], '-' | '.' | '_')) {
            j += 1;
        }
        i = j.max(i + 1);
    }
    out
}

fn num_of(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => {
            let t: String = s
                .chars()
                .filter(|c| !matches!(c, ',' | '$' | '%' | ' '))
                .collect();
            t.parse().ok()
        }
        _ => None,
    }
}

fn ref_ids(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect(),
        Some(Value::String(s)) => vec![s.clone()],
        _ => vec![],
    }
}

/// Locked values reachable from `refs`; unresolved refs are returned separately.
fn locked_values(v: &GraphView, refs: &[String]) -> (Vec<f64>, Vec<String>) {
    let mut vals = Vec::new();
    let mut missing = Vec::new();
    for r in refs {
        match v.node(r) {
            None => missing.push(r.clone()),
            Some(n) => {
                let locked = trust_norm(&n.trust) == "saved"
                    || n.p
                        .get("lockId")
                        .and_then(|x| x.as_str())
                        .is_some_and(|s| !s.is_empty());
                if locked {
                    if let Some(x) = n.p.get("value").and_then(num_of) {
                        vals.push(x);
                    }
                }
            }
        }
    }
    (vals, missing)
}

fn bound(x: f64, vals: &[f64]) -> bool {
    vals.iter()
        .any(|v| (v - x).abs() <= 1e-9 * v.abs().max(1.0))
}

pub fn run(def: &AppDef, g: &GraphIn, letter: &[LetterLine]) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let mut n1 = Rule::new(
        "C-NU1",
        "every numeral in a node text property binds to a locked value",
    );
    let mut n2 = Rule::new("C-NU2", "every number ref resolves to a node");
    let mut n3 = Rule::new(
        "C-NU3",
        "every numeral in a letter line binds to a locked value it names",
    );
    let mut scanned = 0;
    let mut seen = 0;
    for n in &g.view.nodes {
        let refs = ref_ids(n.p.get(&def.number_refs));
        let (vals, missing) = locked_values(&g.view, &refs);
        for m in missing {
            n2.fail(format!("{}.p.{}: {m} is not a node", n.id, def.number_refs));
        }
        for tp in &def.text_properties {
            let Some(t) = n.p.get(tp).and_then(|x| x.as_str()) else {
                continue;
            };
            scanned += 1;
            for num in tokenize(t) {
                seen += 1;
                if !bound(num.value, &vals) {
                    n1.fail(format!(
                        "{}.p.{tp}: numeral `{}` has no locked ref",
                        n.id, num.raw
                    ));
                }
            }
        }
    }
    for (i, l) in letter.iter().enumerate() {
        let (vals, _) = locked_values(&g.view, &l.all_names());
        for num in tokenize(&l.text) {
            seen += 1;
            if !bound(num.value, &vals) {
                n3.fail(format!(
                    "line {}: numeral `{}` has no locked ref",
                    i + 1,
                    num.raw
                ));
            }
        }
    }
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2numeralsscan"],
        },
        &clock,
        json!({"app_definition": def.summary(), "graph": g.input(), "letter_lines": letter.len()}),
        json!({"app": def.app, "text_properties": def.text_properties, "number_refs": def.number_refs, "texts_scanned": scanned, "numerals": seen}),
        vec![n1, n2, n3],
        format!(
            "{}: {seen} numerals in {scanned} texts and {} letter lines.",
            g.source,
            letter.len()
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_and_dates_are_not_numerals() {
        let t = tokenize("p.01 v2 desk-01 claim_3 2026-09-30 raised 12.5% to $1,200 and -3");
        let raws: Vec<&str> = t.iter().map(|n| n.raw.as_str()).collect();
        assert_eq!(raws, vec!["12.5%", "$1,200", "-3"]);
        assert_eq!(t[1].value, 1200.0);
        assert_eq!(t[2].value, -3.0);
    }
}
