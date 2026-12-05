//! supergrok-tracn circuit envelope — the one artifact shape every mode emits.
//!
//! An [`Envelope`] is a sealed, typed record of one circuit run:
//!
//! * `mode` — exactly one of [`Mode::Mode1Feed`], [`Mode::Mode2Runtime`], [`Mode::Mode3Xai`], [`Mode::Mode4Verify`]
//! * `circuit_id` / `circuit_version` — the roadmap-board identity (`ROADMAP.circuits.json`)
//! * `input_schema` / `output_schema` — typed field specs; `input` / `output` are validated
//!   against them before sealing
//! * `constraints` — runtime checks of declared bounds, each tagged with its proof status
//! * `telemetry` — state transitions + counters (excluded from the content hash, because
//!   wall-clock data is not deterministic)
//! * `guidance` — human-readable summary and next actions (Mode 3 gateway renders this)
//! * `content_hash` — `sha256:` over the canonical JSON of the deterministic body
//!
//! This crate is shared by all modes, so it must stay free of network, process, and AI
//! dependencies (enforced by `modes/gate`).

pub mod baseline;
pub mod cert;
pub mod pack;
pub mod pack_v2;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt;

/// Envelope spec identifier. Bump on breaking changes to the envelope shape.
pub const ENVELOPE_SPEC: &str = "supergrok-tracn.envelope.v1";

/// The three circuit modes. Every circuit belongs to exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Mode {
    /// Known feeds and controlled agent loops over verified feed contexts.
    #[serde(rename = "mode1")]
    Mode1Feed,
    /// Pure local deterministic runtime. No network, no AI.
    #[serde(rename = "mode2")]
    Mode2Runtime,
    /// Dynamic xAI context and research gateway. Staged inside its bin-concept folder.
    #[serde(rename = "mode3")]
    Mode3Xai,
    /// Local readiness verification of a bin-concept against the read-only APPENDIX
    /// baseline. No network, no AI, never writes to the baseline.
    #[serde(rename = "mode4")]
    Mode4Verify,
}

impl Mode {
    pub fn tag(self) -> &'static str {
        match self {
            Mode::Mode1Feed => "mode1",
            Mode::Mode2Runtime => "mode2",
            Mode::Mode3Xai => "mode3",
            Mode::Mode4Verify => "mode4",
        }
    }
    /// Latency class. Latencies are never blurred: a circuit has exactly one.
    pub fn latency_class(self) -> &'static str {
        match self {
            Mode::Mode1Feed => "external-feed-io",
            Mode::Mode2Runtime => "local-compute",
            Mode::Mode3Xai => "external-xai",
            Mode::Mode4Verify => "local-verify",
        }
    }
    pub fn may_use_network(self) -> bool {
        !matches!(self, Mode::Mode2Runtime | Mode::Mode4Verify)
    }
    pub fn may_use_ai(self) -> bool {
        matches!(self, Mode::Mode3Xai)
    }
    /// Mode 3 artifacts must name the bin-concept folder they are staged in.
    pub fn requires_staging(self) -> bool {
        matches!(self, Mode::Mode3Xai)
    }
    pub fn parse(s: &str) -> Option<Mode> {
        match s {
            "mode1" => Some(Mode::Mode1Feed),
            "mode2" => Some(Mode::Mode2Runtime),
            "mode3" => Some(Mode::Mode3Xai),
            "mode4" => Some(Mode::Mode4Verify),
            _ => None,
        }
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.tag())
    }
}

/// JSON field types the schema layer understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Integer,
    Number,
    Bool,
    Array,
    Object,
    /// Any JSON value (use sparingly; it weakens the contract).
    Any,
}

impl FieldType {
    pub fn matches(self, v: &Value) -> bool {
        match self {
            FieldType::String => v.is_string(),
            FieldType::Integer => v.is_i64() || v.is_u64(),
            FieldType::Number => v.is_number(),
            FieldType::Bool => v.is_boolean(),
            FieldType::Array => v.is_array(),
            FieldType::Object => v.is_object(),
            FieldType::Any => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldSpec {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: FieldType,
    pub required: bool,
    #[serde(default)]
    pub doc: String,
}

impl FieldSpec {
    pub fn req(name: &str, ty: FieldType, doc: &str) -> Self {
        FieldSpec {
            name: name.into(),
            ty,
            required: true,
            doc: doc.into(),
        }
    }
    pub fn opt(name: &str, ty: FieldType, doc: &str) -> Self {
        FieldSpec {
            name: name.into(),
            ty,
            required: false,
            doc: doc.into(),
        }
    }
}

/// A typed, versioned object schema (a deliberately small subset of JSON Schema:
/// top-level object, named fields, primitive types, required flag, no extra keys
/// when `closed`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaRef {
    pub id: String,
    pub version: u32,
    pub fields: Vec<FieldSpec>,
    /// When true, keys not declared in `fields` are a violation.
    #[serde(default)]
    pub closed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaViolation {
    pub schema: String,
    pub field: String,
    pub problem: String,
}

impl fmt::Display for SchemaViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: field `{}` {}",
            self.schema, self.field, self.problem
        )
    }
}

impl SchemaRef {
    pub fn new(id: &str, version: u32, fields: Vec<FieldSpec>) -> Self {
        SchemaRef {
            id: id.into(),
            version,
            fields,
            closed: true,
        }
    }

    pub fn validate(&self, v: &Value) -> Result<(), Vec<SchemaViolation>> {
        let mut out = Vec::new();
        let Some(obj) = v.as_object() else {
            return Err(vec![SchemaViolation {
                schema: self.id.clone(),
                field: "$".into(),
                problem: "is not an object".into(),
            }]);
        };
        for f in &self.fields {
            match obj.get(&f.name) {
                None | Some(Value::Null) if f.required => out.push(SchemaViolation {
                    schema: self.id.clone(),
                    field: f.name.clone(),
                    problem: "is required".into(),
                }),
                None | Some(Value::Null) => {}
                Some(val) if !f.ty.matches(val) => out.push(SchemaViolation {
                    schema: self.id.clone(),
                    field: f.name.clone(),
                    problem: format!("expected {:?}", f.ty).to_lowercase(),
                }),
                Some(_) => {}
            }
        }
        if self.closed {
            for k in obj.keys() {
                if !self.fields.iter().any(|f| &f.name == k) {
                    out.push(SchemaViolation {
                        schema: self.id.clone(),
                        field: k.clone(),
                        problem: "is not declared (closed schema)".into(),
                    });
                }
            }
        }
        if out.is_empty() {
            Ok(())
        } else {
            Err(out)
        }
    }
}

/// One state transition. Mode 1 / Mode 3 loops record these so the planning agent can
/// reconstruct what happened; Mode 2 records coarse phase changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateTransition {
    pub seq: u64,
    pub from: String,
    pub to: String,
    /// Microseconds since the run started (monotonic clock; not hashed).
    pub at_us: u64,
    #[serde(default)]
    pub detail: String,
}

/// Run telemetry. Not part of the content hash.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Telemetry {
    pub run_id: String,
    pub latency_class: String,
    pub wall_time_us: u64,
    #[serde(default)]
    pub transitions: Vec<StateTransition>,
    #[serde(default)]
    pub counters: BTreeMap<String, f64>,
    #[serde(default)]
    pub notes: Vec<String>,
}

impl Telemetry {
    pub fn transition(&mut self, from: &str, to: &str, at_us: u64, detail: impl Into<String>) {
        let seq = self.transitions.len() as u64;
        self.transitions.push(StateTransition {
            seq,
            from: from.into(),
            to: to.into(),
            at_us,
            detail: detail.into(),
        });
    }
    pub fn count(&mut self, key: &str, v: f64) {
        *self.counters.entry(key.into()).or_insert(0.0) += v;
    }
}

/// Proof status of a declared constraint. Never claim `LeanVerified` unless a
/// `lake build` of `proofs/` checked the named theorem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProofStatus {
    /// Checked at runtime on this run's data only.
    RuntimeChecked,
    /// A Lean statement exists in `proofs/` but has not been machine-checked here.
    LeanStated,
    /// `lake build` succeeded on the theorem named in `proofs/CONSTRAINTS.json`.
    LeanVerified,
    /// No formal statement yet.
    None,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConstraintCheck {
    /// Id from `proofs/CONSTRAINTS.json`.
    pub constraint_id: String,
    pub holds: bool,
    pub proof_status: ProofStatus,
    #[serde(default)]
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Verdict {
    /// All schema checks and constraints held.
    Pass,
    /// A constraint or validation failed. Output still describes why.
    Fail,
    /// No external call was made (Mode 1 / Mode 3 dry run). Never a PASS.
    Dry,
}

/// Human-readable context: what this artifact says, what to do next.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Guidance {
    pub summary: String,
    #[serde(default)]
    pub next_actions: Vec<String>,
    #[serde(default)]
    pub read_first: Vec<String>,
}

/// Where a Mode 3 artifact is staged before promotion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Staging {
    /// bin-concept folder name directly under `concepts/` (e.g. `bin-concept-desk`).
    pub concept: String,
    /// `staged` until an APPENDIX parity readiness report says the concept may be proposed.
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub spec: String,
    pub circuit_id: String,
    pub circuit_version: String,
    pub mode: Mode,
    pub input_schema: SchemaRef,
    pub output_schema: SchemaRef,
    pub input: Value,
    pub output: Value,
    pub verdict: Verdict,
    #[serde(default)]
    pub constraints: Vec<ConstraintCheck>,
    #[serde(default)]
    pub staging: Option<Staging>,
    pub guidance: Guidance,
    pub telemetry: Telemetry,
    /// `sha256:<hex>` over [`Envelope::hash_body`]. Empty until sealed.
    #[serde(default)]
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EnvelopeError {
    Schema(Vec<SchemaViolation>),
    MissingStaging,
    StagingNotAllowed(Mode),
    VerdictInconsistent(String),
    HashMismatch { expected: String, actual: String },
    BadSpec(String),
}

impl fmt::Display for EnvelopeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EnvelopeError::Schema(v) => {
                let msgs: Vec<String> = v.iter().map(|x| x.to_string()).collect();
                write!(f, "schema violations: {}", msgs.join("; "))
            }
            EnvelopeError::MissingStaging => {
                f.write_str("mode3 envelope must name the bin-concept folder it is staged in")
            }
            EnvelopeError::StagingNotAllowed(m) => write!(f, "{m} envelopes carry no staging"),
            EnvelopeError::VerdictInconsistent(s) => write!(f, "verdict inconsistent: {s}"),
            EnvelopeError::HashMismatch { expected, actual } => {
                write!(
                    f,
                    "content hash mismatch: recorded {expected}, recomputed {actual}"
                )
            }
            EnvelopeError::BadSpec(s) => write!(f, "unknown envelope spec {s}"),
        }
    }
}

impl std::error::Error for EnvelopeError {}

/// Canonical JSON, byte-identical to TRACN room-kernel `canonical()` in
/// `room-kernel/src/hash.ts` (`JSON.stringify(sortValue(value))`), so opgrok seals and
/// production hashes agree. Independent of serde_json's `preserve_order` feature.
///
/// Matches the ECMAScript semantics room-kernel inherits (cross-checked by
/// `tests/canonical_xcheck.rs` against the real hash.ts; see `xcheck/run.sh`):
/// - **Key order:** array-index keys ("0".."4294967294", no leading zeros) come first in
///   numeric order, because JS objects enumerate them first whatever the insertion order;
///   every other key follows, sorted by UTF-16 code units (`Array.prototype.sort`).
/// - **`__proto__` keys are dropped**, because `out["__proto__"] = v` in sortValue sets the
///   prototype instead of an own property. Concepts must never use that key.
/// - **Numbers** print as `Number.prototype.toString`: `1.0` is `1`, `-0` is `0`, `1e21` is
///   `1e+21`, `1e20` is `100000000000000000000`, `1e-6` is `0.000001`; integers beyond
///   2^53 are rounded to the nearest f64 first, as `JSON.parse` does.
/// - **Strings** escape exactly as `JSON.stringify` (`\b \f \n \r \t`, other controls as
///   lowercase `\u00xx`, U+2028/U+2029 and DEL left raw), which serde_json already matches.
pub fn canonical_json(v: &Value) -> String {
    let mut s = String::new();
    write_canonical(v, &mut s);
    s
}

/// ECMAScript array index: canonical decimal string of an integer in 0..2^32-1.
fn js_array_index(k: &str) -> Option<u32> {
    if k.is_empty() || k.len() > 10 || !k.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if k.len() > 1 && k.starts_with('0') {
        return None;
    }
    let n: u64 = k.parse().ok()?;
    (n < u32::MAX as u64).then_some(n as u32)
}

fn js_key_order(a: &str, b: &str) -> std::cmp::Ordering {
    match (js_array_index(a), js_array_index(b)) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.encode_utf16().cmp(b.encode_utf16()),
    }
}

/// `Number.prototype.toString(10)` for a finite f64 (ECMA-262 Number::toString).
/// Rust's `{:e}` gives the shortest round-trip digits, the same digit string JS picks.
pub fn js_number_to_string(f: f64) -> String {
    if f == 0.0 || !f.is_finite() {
        // serde_json Values are always finite; -0 prints as "0" like JS.
        return "0".into();
    }
    let a = f.abs();
    let mut sci = format!("{:e}", a);
    // Shortest mode can round a halfway tie up; ECMA-262 picks the candidate closest to
    // the exact value and, on a tie, the even one. Rust's exact mode rounds half to even,
    // so re-round the exact value to the same digit count and keep it if it round-trips.
    let k0 = sci
        .split_once('e')
        .map_or(1, |(m, _)| m.chars().filter(|c| c.is_ascii_digit()).count());
    let exact = format!("{:.*e}", k0 - 1, a);
    if exact != sci && exact.parse::<f64>().ok() == Some(a) {
        sci = exact;
    }
    let (mant, exp) = sci
        .split_once('e')
        .expect("LowerExp always has an exponent");
    let exp: i32 = exp.parse().expect("integer exponent");
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let digits = match digits.trim_end_matches('0') {
        "" => "0".to_string(),
        d => d.to_string(),
    };
    let k = digits.len() as i32;
    let n = exp + 1;
    let mut s = String::new();
    if f < 0.0 {
        s.push('-');
    }
    if k <= n && n <= 21 {
        s.push_str(&digits);
        s.push_str(&"0".repeat((n - k) as usize));
    } else if 0 < n && n <= 21 {
        s.push_str(&digits[..n as usize]);
        s.push('.');
        s.push_str(&digits[n as usize..]);
    } else if -6 < n && n <= 0 {
        s.push_str("0.");
        s.push_str(&"0".repeat((-n) as usize));
        s.push_str(&digits);
    } else {
        s.push_str(&digits[..1]);
        if k > 1 {
            s.push('.');
            s.push_str(&digits[1..]);
        }
        let e = n - 1;
        s.push('e');
        s.push(if e >= 0 { '+' } else { '-' });
        s.push_str(&e.abs().to_string());
    }
    s
}

const JS_MAX_SAFE: u64 = 1 << 53;

fn write_number(n: &serde_json::Number, out: &mut String) {
    if let Some(i) = n.as_i64() {
        if i.unsigned_abs() <= JS_MAX_SAFE {
            out.push_str(&i.to_string());
            return;
        }
    } else if let Some(u) = n.as_u64() {
        if u <= JS_MAX_SAFE {
            out.push_str(&u.to_string());
            return;
        }
    }
    out.push_str(&js_number_to_string(n.as_f64().unwrap_or(0.0)));
}

fn write_canonical(v: &Value, out: &mut String) {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().filter(|k| k.as_str() != "__proto__").collect();
            keys.sort_by(|a, b| js_key_order(a, b));
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String((*k).clone()).to_string());
                out.push(':');
                write_canonical(&m[*k], out);
            }
            out.push('}');
        }
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(x, out);
            }
            out.push(']');
        }
        Value::Number(n) => write_number(n, out),
        other => out.push_str(&other.to_string()),
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

pub fn sha256_tag(bytes: &[u8]) -> String {
    format!("sha256:{}", sha256_hex(bytes))
}

impl Envelope {
    /// Start an envelope. Telemetry latency class is set from the mode.
    pub fn new(
        circuit_id: &str,
        circuit_version: &str,
        mode: Mode,
        input_schema: SchemaRef,
        output_schema: SchemaRef,
    ) -> Self {
        Envelope {
            spec: ENVELOPE_SPEC.into(),
            circuit_id: circuit_id.into(),
            circuit_version: circuit_version.into(),
            mode,
            input_schema,
            output_schema,
            input: Value::Null,
            output: Value::Null,
            verdict: Verdict::Fail,
            constraints: Vec::new(),
            staging: None,
            guidance: Guidance::default(),
            telemetry: Telemetry {
                latency_class: mode.latency_class().into(),
                ..Default::default()
            },
            content_hash: String::new(),
        }
    }

    /// The deterministic part of the envelope (everything except telemetry,
    /// guidance prose, and the hash itself).
    pub fn hash_body(&self) -> Value {
        serde_json::json!({
            "spec": self.spec,
            "circuit_id": self.circuit_id,
            "circuit_version": self.circuit_version,
            "mode": self.mode,
            "input_schema": self.input_schema,
            "output_schema": self.output_schema,
            "input": self.input,
            "output": self.output,
            "verdict": self.verdict,
            "constraints": self.constraints,
            "staging": self.staging,
        })
    }

    pub fn compute_hash(&self) -> String {
        sha256_tag(canonical_json(&self.hash_body()).as_bytes())
    }

    /// Validate mode rules + schemas, then compute `content_hash`.
    pub fn seal(mut self) -> Result<Self, EnvelopeError> {
        self.check_rules()?;
        self.content_hash = self.compute_hash();
        Ok(self)
    }

    /// Structural checks shared by `seal` and `verify`.
    pub fn check_rules(&self) -> Result<(), EnvelopeError> {
        if self.spec != ENVELOPE_SPEC {
            return Err(EnvelopeError::BadSpec(self.spec.clone()));
        }
        match (self.mode.requires_staging(), &self.staging) {
            (true, None) => return Err(EnvelopeError::MissingStaging),
            (false, Some(_)) => return Err(EnvelopeError::StagingNotAllowed(self.mode)),
            _ => {}
        }
        if self.verdict == Verdict::Dry
            && matches!(self.mode, Mode::Mode2Runtime | Mode::Mode4Verify)
        {
            return Err(EnvelopeError::VerdictInconsistent(
                "mode2 has no external call, so it has no DRY verdict".into(),
            ));
        }
        if self.verdict == Verdict::Pass && self.constraints.iter().any(|c| !c.holds) {
            return Err(EnvelopeError::VerdictInconsistent(
                "PASS with a failing constraint".into(),
            ));
        }
        let mut viol = Vec::new();
        if let Err(v) = self.input_schema.validate(&self.input) {
            viol.extend(v);
        }
        // A DRY envelope may have no output yet.
        if !(self.verdict == Verdict::Dry && self.output.is_null()) {
            if let Err(v) = self.output_schema.validate(&self.output) {
                viol.extend(v);
            }
        }
        if viol.is_empty() {
            Ok(())
        } else {
            Err(EnvelopeError::Schema(viol))
        }
    }

    /// Re-check rules and recompute the hash of a received envelope.
    pub fn verify(&self) -> Result<(), EnvelopeError> {
        self.check_rules()?;
        let actual = self.compute_hash();
        if actual != self.content_hash {
            return Err(EnvelopeError::HashMismatch {
                expected: self.content_hash.clone(),
                actual,
            });
        }
        Ok(())
    }

    pub fn to_pretty_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("envelope serializes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn schemas() -> (SchemaRef, SchemaRef) {
        (
            SchemaRef::new("t.in", 1, vec![FieldSpec::req("x", FieldType::Number, "")]),
            SchemaRef::new(
                "t.out",
                1,
                vec![
                    FieldSpec::req("y", FieldType::Number, ""),
                    FieldSpec::opt("note", FieldType::String, ""),
                ],
            ),
        )
    }

    fn env(mode: Mode) -> Envelope {
        let (i, o) = schemas();
        let mut e = Envelope::new("t.circuit", "0.1.0", mode, i, o);
        e.input = json!({"x": 2.0});
        e.output = json!({"y": 4.0});
        e.verdict = Verdict::Pass;
        e
    }

    #[test]
    fn mode_tags_roundtrip() {
        for m in [
            Mode::Mode1Feed,
            Mode::Mode2Runtime,
            Mode::Mode3Xai,
            Mode::Mode4Verify,
        ] {
            let s = serde_json::to_string(&m).unwrap();
            assert_eq!(s, format!("\"{}\"", m.tag()));
            assert_eq!(Mode::parse(m.tag()), Some(m));
        }
        assert!(!Mode::Mode2Runtime.may_use_network());
        assert!(!Mode::Mode1Feed.may_use_ai());
        assert!(Mode::Mode3Xai.may_use_ai());
        assert!(!Mode::Mode4Verify.may_use_network());
        assert!(!Mode::Mode4Verify.may_use_ai());
    }

    #[test]
    fn canonical_json_sorts_keys() {
        let a = json!({"b": 1, "a": {"d": [1, 2], "c": null}});
        assert_eq!(canonical_json(&a), r#"{"a":{"c":null,"d":[1,2]},"b":1}"#);
    }

    #[test]
    fn canonical_json_follows_room_kernel_js_semantics() {
        let v: Value = serde_json::from_str(
            r#"{"b":1.0,"10":-0.0,"9":1e21,"a":1e-7,"__proto__":3,"c":0.000001,"d":18446744073709551615}"#,
        )
        .unwrap();
        assert_eq!(
            canonical_json(&v),
            r#"{"9":1e+21,"10":0,"a":1e-7,"b":1,"c":0.000001,"d":18446744073709552000}"#
        );
    }

    #[test]
    fn seal_and_verify_roundtrip() {
        let e = env(Mode::Mode2Runtime).seal().unwrap();
        assert!(e.content_hash.starts_with("sha256:"));
        let back: Envelope = serde_json::from_str(&e.to_pretty_json()).unwrap();
        back.verify().unwrap();
    }

    #[test]
    fn telemetry_does_not_change_hash() {
        let a = env(Mode::Mode2Runtime).seal().unwrap();
        let mut b = env(Mode::Mode2Runtime);
        b.telemetry.wall_time_us = 999;
        b.telemetry.transition("a", "b", 5, "x");
        let b = b.seal().unwrap();
        assert_eq!(a.content_hash, b.content_hash);
    }

    #[test]
    fn tamper_is_detected() {
        let mut e = env(Mode::Mode2Runtime).seal().unwrap();
        e.output = json!({"y": 5.0});
        assert!(matches!(
            e.verify(),
            Err(EnvelopeError::HashMismatch { .. })
        ));
    }

    #[test]
    fn schema_violations_block_seal() {
        let mut e = env(Mode::Mode2Runtime);
        e.output = json!({"y": "four", "extra": 1});
        match e.seal() {
            Err(EnvelopeError::Schema(v)) => assert_eq!(v.len(), 2),
            other => panic!("expected schema error, got {other:?}"),
        }
    }

    #[test]
    fn mode3_requires_staging_and_others_refuse_it() {
        assert_eq!(
            env(Mode::Mode3Xai).seal().unwrap_err(),
            EnvelopeError::MissingStaging
        );
        let mut e = env(Mode::Mode3Xai);
        e.staging = Some(Staging {
            concept: "bin-concept-desk".into(),
            status: "staged".into(),
        });
        e.seal().unwrap();
        let mut m2 = env(Mode::Mode2Runtime);
        m2.staging = Some(Staging {
            concept: "bin-concept-x".into(),
            status: "staged".into(),
        });
        assert!(matches!(
            m2.seal(),
            Err(EnvelopeError::StagingNotAllowed(_))
        ));
    }

    #[test]
    fn mode2_cannot_be_dry_and_pass_needs_constraints_to_hold() {
        let mut e = env(Mode::Mode2Runtime);
        e.verdict = Verdict::Dry;
        assert!(matches!(
            e.seal(),
            Err(EnvelopeError::VerdictInconsistent(_))
        ));
        let mut e = env(Mode::Mode2Runtime);
        e.constraints.push(ConstraintCheck {
            constraint_id: "C".into(),
            holds: false,
            proof_status: ProofStatus::RuntimeChecked,
            detail: String::new(),
        });
        assert!(matches!(
            e.seal(),
            Err(EnvelopeError::VerdictInconsistent(_))
        ));
    }

    #[test]
    fn sha256_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
