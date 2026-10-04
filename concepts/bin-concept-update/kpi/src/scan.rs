//! numerals.scan + quote.in_bytes, app-specific until the shared circuits land.
//!
//! The helper (pcvc) may draft narrative prose. It may never write a number. A sentence
//! passes only when every numeral in it appears, byte for byte, in the display text of
//! a node the sentence cites as `[n.id]`, and every cited node is Saved (certified).
//! A sentence with no numeral passes as prose. Everything else is rejected and listed.

use opgrok_circuit_artifact::{
    ConstraintCheck, Envelope, FieldSpec, FieldType as T, Guidance, Mode, ProofStatus, SchemaRef,
    Verdict,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const CIRCUIT_ID: &str = "update.narrative.numerals_scan";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scan {
    pub sentence: String,
    pub cites: Vec<String>,
    pub numerals: Vec<String>,
    pub pass: bool,
    pub reason: String,
}

/// Numeral tokens: a run that starts with `$` or a digit not glued to a letter
/// (so `Q3` and `SOC2` are words), continuing over digits, `,` `.` `-` `%`.
/// Trailing `,` `.` `-` are sentence punctuation and are dropped.
pub fn numerals(s: &str) -> Vec<String> {
    let b: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let glued = i > 0 && (b[i - 1].is_alphanumeric() || b[i - 1] == '_' || b[i - 1] == '.');
        let starts = (c == '$' && i + 1 < b.len() && b[i + 1].is_ascii_digit())
            || (c.is_ascii_digit() && !glued);
        if !starts {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < b.len() && (b[j].is_ascii_digit() || matches!(b[j], ',' | '.' | '-' | '%')) {
            j += 1;
        }
        // a digit run glued to letters after it (`2026Q3`, `3rd`) is a word, not a figure
        if j < b.len() && b[j].is_alphabetic() && !matches!(b[j - 1], ',' | '.' | '-') {
            while j < b.len() && b[j].is_alphanumeric() {
                j += 1;
            }
            i = j;
            continue;
        }
        let mut t: String = b[i..j].iter().collect();
        while t.ends_with([',', '.', '-']) {
            t.pop();
        }
        if t.chars().any(|c| c.is_ascii_digit()) {
            out.push(t);
        }
        i = j;
    }
    out
}

/// `[n.kpi.q3.mrr]` refs in a sentence.
pub fn refs(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(a) = rest.find("[n.") {
        let tail = &rest[a + 1..];
        match tail.find(']') {
            Some(b) => {
                out.push(tail[..b].to_string());
                rest = &tail[b + 1..];
            }
            None => break,
        }
    }
    out
}

/// quote.in_bytes: the numeral's bytes occur in the cited node's display text.
pub fn quote_in_bytes(numeral: &str, display: &str) -> bool {
    !numeral.is_empty() && display.contains(numeral)
}

/// Scan one sentence. `saved` maps certified node id -> display text.
pub fn scan_sentence(sentence: &str, saved: &BTreeMap<String, String>) -> Scan {
    let cites = refs(sentence);
    let body = {
        let mut b = sentence.to_string();
        for r in &cites {
            b = b.replace(&format!("[{r}]"), "");
        }
        b
    };
    let nums = numerals(&body);
    let uncertified: Vec<&String> = cites.iter().filter(|c| !saved.contains_key(*c)).collect();
    let unquoted: Vec<&String> = nums
        .iter()
        .filter(|n| {
            !cites
                .iter()
                .filter_map(|c| saved.get(c))
                .any(|d| quote_in_bytes(n, d))
        })
        .collect();
    let (pass, reason) = if !uncertified.is_empty() {
        (
            false,
            format!("cites a node that is not Saved: {uncertified:?}"),
        )
    } else if !unquoted.is_empty() && cites.is_empty() {
        (
            false,
            format!("figure(s) {unquoted:?} with no certified citation"),
        )
    } else if !unquoted.is_empty() {
        (
            false,
            format!("figure(s) {unquoted:?} not quoted from the cited node(s)"),
        )
    } else if nums.is_empty() {
        (true, "prose without figures".into())
    } else {
        (true, "every figure quotes a cited Saved node".into())
    };
    Scan {
        sentence: sentence.to_string(),
        cites,
        numerals: nums,
        pass,
        reason,
    }
}

/// Scan a whole draft and seal the result as a Mode 2 envelope. The envelope passes
/// (it measured correctly) even when sentences are rejected; the rejections are output.
pub fn scan_draft(
    sentences: &[String],
    saved: &BTreeMap<String, String>,
    source: &str,
) -> Result<(Vec<Scan>, Envelope), String> {
    let scans: Vec<Scan> = sentences.iter().map(|s| scan_sentence(s, saved)).collect();
    let mut env = Envelope::new(
        CIRCUIT_ID,
        crate::derive::CIRCUIT_VERSION,
        Mode::Mode2Runtime,
        SchemaRef {
            id: format!("{CIRCUIT_ID}.input"),
            version: 1,
            fields: vec![
                FieldSpec::req("source", T::String, "prediction id the prose came from"),
                FieldSpec::req("sentences", T::Array, ""),
                FieldSpec::req("saved", T::Object, "certified node id -> display text"),
            ],
            closed: true,
        },
        SchemaRef {
            id: format!("{CIRCUIT_ID}.output"),
            version: 1,
            fields: vec![
                FieldSpec::req("scans", T::Array, ""),
                FieldSpec::req("passed", T::Integer, ""),
                FieldSpec::req("rejected", T::Integer, ""),
            ],
            closed: true,
        },
    );
    let saved_v: serde_json::Map<String, Value> = saved
        .iter()
        .map(|(k, v)| (k.clone(), Value::String(v.clone())))
        .collect();
    env.input = json!({"source": source, "sentences": sentences, "saved": saved_v});
    let passed = scans.iter().filter(|s| s.pass).count();
    env.output = json!({
        "scans": scans.iter().map(|s| json!({"sentence": s.sentence, "cites": s.cites, "numerals": s.numerals, "pass": s.pass, "reason": s.reason})).collect::<Vec<_>>(),
        "passed": passed,
        "rejected": scans.len() - passed,
    });
    let leaked = scans
        .iter()
        .filter(|s| s.pass && !s.numerals.is_empty() && s.cites.is_empty())
        .count();
    env.constraints = vec![ConstraintCheck {
        constraint_id: "C-UN1".into(),
        holds: leaked == 0,
        proof_status: ProofStatus::RuntimeChecked,
        detail: format!("{leaked} passed sentence(s) carry a figure without a certified citation"),
    }];
    env.verdict = if leaked == 0 {
        Verdict::Pass
    } else {
        Verdict::Fail
    };
    env.guidance = Guidance {
        summary: format!(
            "{passed} of {} helper sentence(s) pass; rejected sentences never reach the packet",
            scans.len()
        ),
        next_actions: vec![],
        read_first: vec![],
    };
    env.telemetry.run_id = format!("{CIRCUIT_ID}-{source}");
    let env = env.seal().map_err(|e| e.to_string())?;
    Ok((scans, env))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn saved() -> BTreeMap<String, String> {
        let mut m = BTreeMap::new();
        m.insert("n.kpi.q3.mrr".into(), "$163,400".into());
        m.insert("n.kpi.q3.runway".into(), "15.8 months".into());
        m.insert(
            "n.ms.soc2".into(),
            "SOC 2 Type I report issued 2026-08-14".into(),
        );
        m
    }
    #[test]
    fn tokens() {
        assert_eq!(
            numerals("MRR reached $163,400, up 15.2%."),
            vec!["$163,400", "15.2%"]
        );
        assert!(numerals("In Q3 we shipped SOC2 work").is_empty());
        assert_eq!(numerals("issued 2026-08-14."), vec!["2026-08-14"]);
        assert_eq!(
            refs("a [n.kpi.q3.mrr] b [n.x]"),
            vec!["n.kpi.q3.mrr", "n.x"]
        );
    }
    #[test]
    fn pass_and_reject() {
        let s = saved();
        assert!(scan_sentence("MRR reached $163,400 [n.kpi.q3.mrr].", &s).pass);
        assert!(scan_sentence("We kept hiring with discipline.", &s).pass);
        assert!(!scan_sentence("ARR will pass $3,000,000 next year.", &s).pass);
        assert!(!scan_sentence("MRR reached $170,000 [n.kpi.q3.mrr].", &s).pass);
        assert!(!scan_sentence("Runway is 18 months [n.kpi.q3.runway].", &s).pass);
        assert!(!scan_sentence("MRR $163,400 [n.kpi.q3.customers].", &s).pass);
        assert!(
            scan_sentence(
                "Our SOC 2 Type I report was issued 2026-08-14 [n.ms.soc2].",
                &s
            )
            .pass
        );
    }
}
