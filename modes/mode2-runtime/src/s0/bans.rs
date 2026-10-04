//! `m2.ban.scan` — nothing the app forbids appears in the graph or the letter.
//!
//! The ban set comes from the app definition: `graph.schema.json forbiddenRelations`,
//! `forbiddenKinds`, `originRejected`; `relations.catalog.csv` rows with status
//! `forbidden` (a row whose ends say "forbidden kind" bans a kind); and an optional
//! `bans.json` for bans the baseline states only in prose (desk `originRule`, dispute
//! `AVERAGE` ends "no property midpoint, blend, or mean", prior `novelRule`) — assumption
//! A-BANS. Plan 01 §2 lists the per-app reading.
//!
//! * **C-BN1** no edge uses a banned verb. **C-BN2** no node has a banned kind.
//! * **C-BN3** no node/edge property is named with a banned property name.
//! * **C-BN4** no `origin` value is banned. **C-BN5** where `originAllowed` is declared,
//!   every `origin` is in it. **C-BN6** no letter line contains a banned token (whole word,
//!   case-insensitive).

use super::appdef::AppDef;
use super::kit::{seal, Rule, Spec};
use super::{GraphIn, LetterLine};
use crate::RunClock;
use opgrok_circuit_artifact::Envelope;
use serde_json::{json, Map, Value};

pub const CIRCUIT_ID: &str = "m2.ban.scan";
pub const CIRCUIT_VERSION: &str = "0.1.0";

fn origins(p: &Map<String, Value>) -> Vec<String> {
    match p.get("origin") {
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect(),
        _ => vec![],
    }
}

pub fn has_token(text: &str, token: &str) -> bool {
    let t = token.to_ascii_lowercase();
    text.to_ascii_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|w| w == t)
}

pub fn run(def: &AppDef, g: &GraphIn, letter: &[LetterLine]) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let b = &def.bans;
    let mut r1 = Rule::new("C-BN1", "no edge uses a banned verb");
    let mut r2 = Rule::new("C-BN2", "no node has a banned kind");
    let mut r3 = Rule::new("C-BN3", "no property carries a banned name");
    let mut r4 = Rule::new("C-BN4", "no origin value is banned");
    let mut r5 = Rule::new(
        "C-BN5",
        "origin values are in originAllowed (where declared)",
    );
    let mut r6 = Rule::new("C-BN6", "no letter line contains a banned token");
    for e in &g.view.edges {
        if b.verbs.contains(&e.verb) {
            r1.fail(format!("{}: verb {}", e.id, e.verb));
        }
    }
    let mut scan_props = |id: &str, p: &Map<String, Value>| {
        for k in p.keys() {
            if b.properties.iter().any(|x| x.eq_ignore_ascii_case(k)) {
                r3.fail(format!("{id}.p.{k}"));
            }
        }
        for o in origins(p) {
            if b.origins.contains(&o) {
                r4.fail(format!("{id}: origin `{o}`"));
            }
            if !def.origin_allowed.is_empty() && !def.origin_allowed.contains(&o) {
                r5.fail(format!(
                    "{id}: origin `{o}` not in originAllowed {:?}",
                    def.origin_allowed
                ));
            }
        }
    };
    for n in &g.view.nodes {
        scan_props(&n.id, &n.p);
    }
    for e in &g.view.edges {
        scan_props(&e.id, &e.p);
    }
    for n in &g.view.nodes {
        if b.kinds.contains(&n.kind) {
            r2.fail(format!("{}: kind {}", n.id, n.kind));
        }
    }
    for (i, l) in letter.iter().enumerate() {
        for t in &b.tokens {
            if has_token(&l.text, t) {
                r6.fail(format!("line {}: token `{t}`", i + 1));
            }
        }
    }
    let output = json!({
        "app": def.app,
        "bans": {"verbs": b.verbs, "kinds": b.kinds, "properties": b.properties, "origins": b.origins, "tokens": b.tokens},
        "origin_allowed": def.origin_allowed,
        "cited": b.cited,
        "letter_lines": letter.len(),
    });
    let input =
        json!({"app_definition": def.summary(), "graph": g.input(), "letter_lines": letter.len()});
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2banscan"],
        },
        &clock,
        input,
        output,
        vec![r1, r2, r3, r4, r5, r6],
        format!("{}: {} bans checked.", g.source, b.cited.len()),
    )
}
