//! **S0 shared foundation** — generic, app-agnostic Mode 2 circuits.
//!
//! Every circuit is a pure function of an [`appdef::AppDef`] (the catalogs in an app's
//! `docs/`) plus local inputs (a graph, optional letter lines, optional local source
//! bytes). Nothing is hard-coded per app: the six APPENDIX apps are read-only
//! conformance fixtures, and a new app gets a starter definition from
//! `opgrok-mode-gate concept new <APP>`. Rule sources, assumptions and the fixture results
//! are in `docs/S0_FOUNDATION.md`.
//!
//! | circuit | module | constraint ids |
//! |---|---|---|
//! | `m2.grammar.conform` | [`grammar`] | C-GR1..C-GR6 |
//! | `m2.graph.collapse` | [`collapse`] | C-CO1..C-CO3 |
//! | `m2.ban.scan` | [`bans`] | C-BN1..C-BN6 |
//! | `m2.cutoff.gate` | [`cutoff`] | C-CU1..C-CU3 |
//! | `m2.lineup.project` | [`lineup`] | C-LP1..C-LP7 |
//! | `m2.letter.subset` | [`letter`] | C-LS1..C-LS3 |
//! | `m2.pack.verify` | [`pack`] | C-PV1..C-PV6 |
//! | `m2.numerals.scan` | [`numerals`] | C-NU1..C-NU3 |
//! | `m2.quote.in_bytes` | [`quote`] | C-QB1..C-QB3 |
//! | `m2.probe.route` | [`route`] | C-PR1..C-PR5 |

pub mod appdef;
pub mod bans;
pub mod collapse;
pub mod cutoff;
pub mod fixtures;
pub mod grammar;
pub mod kit;
pub mod letter;
pub mod lineup;
pub mod numerals;
pub mod pack;
pub mod quote;
pub mod route;
pub mod starter;
pub mod suite;

use opgrok_circuit_artifact::sha256_tag;
use serde_json::{json, Value};

/// A graph as read: label, exact bytes hash, parsed value and normalized view.
#[derive(Debug, Clone)]
pub struct GraphIn {
    pub source: String,
    pub sha256: String,
    pub value: Value,
    pub view: appdef::GraphView,
}

impl GraphIn {
    pub fn from_bytes(source: &str, bytes: &[u8]) -> Result<GraphIn, String> {
        let value: Value =
            serde_json::from_slice(bytes).map_err(|e| format!("{source}: graph json: {e}"))?;
        Ok(GraphIn {
            source: source.to_string(),
            sha256: sha256_tag(bytes),
            view: appdef::GraphView::parse(&value),
            value,
        })
    }
    pub fn input(&self) -> Value {
        json!({"source": self.source, "sha256": self.sha256})
    }
}

/// One letter line from the concept's own pre-render line list (never parsed from a PDF:
/// plan 01 §2, `m2.letter.subset`). `names` are underlined node ids, `relations` stated
/// edge ids; `[[id]]` markers inside `text` are read as names too.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LetterLine {
    pub text: String,
    #[serde(default)]
    pub names: Vec<String>,
    #[serde(default)]
    pub relations: Vec<String>,
}

impl LetterLine {
    pub fn all_names(&self) -> Vec<String> {
        let mut out = self.names.clone();
        let mut rest = self.text.as_str();
        while let Some(i) = rest.find("[[") {
            let after = &rest[i + 2..];
            match after.find("]]") {
                Some(j) => {
                    out.push(after[..j].trim().to_string());
                    rest = &after[j + 2..];
                }
                None => break,
            }
        }
        out
    }
}

/// Parse a letter line list: `{"lines": [...]}` or a bare array; items are objects or strings.
pub fn parse_letter(v: &Value) -> Result<Vec<LetterLine>, String> {
    let arr = v
        .get("lines")
        .unwrap_or(v)
        .as_array()
        .ok_or("letter lines: expected an array or {\"lines\": [...]}")?;
    arr.iter()
        .map(|x| match x {
            Value::String(s) => Ok(LetterLine {
                text: s.clone(),
                ..Default::default()
            }),
            o => serde_json::from_value(o.clone()).map_err(|e| format!("letter line: {e}")),
        })
        .collect()
}
