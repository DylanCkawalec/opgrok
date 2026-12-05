//! The **app definition** every S0 circuit is parameterized by.
//!
//! An app definition is the folder of catalogs an app's `docs/` already carries — no
//! per-app code. Two layout profiles exist in the baseline:
//!
//! * **canonical** (`docs/schemas/`): `entities.csv`, `relations.catalog.csv`,
//!   `slots.catalog.csv`, `probes.catalog.json`, `guide.catalog.json`, `graph.schema.json`
//!   (the five rooms: `APPENDIX/{correction,desk,dispute,preprint,prior}/docs/schemas/`).
//! * **vdr** (`docs/10-vdr-tab/contracts/`): `packet-schema.json` (`nodeKinds`,
//!   `edgeTypes`, `trustEnum`), `relations.catalog.csv` with explicit `from_kind`/`to_kind`,
//!   `slots.catalog.csv`, `probes.catalog.json` (`slotId`, `provenance`), `guide.catalog.json`
//!   (`questions`), `fixture-spine.json`.
//!
//! A new app (the 7th and beyond) uses the canonical profile; `opgrok-mode-gate concept new`
//! writes a starter definition. An optional `bans.json` next to the catalogs makes bans that
//! the baseline states only in prose machine-readable (assumption A-BANS in
//! `docs/S0_FOUNDATION.md`).

use opgrok_circuit_artifact::sha256_tag;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Canonical,
    Vdr,
}

impl Profile {
    pub fn tag(self) -> &'static str {
        match self {
            Profile::Canonical => "canonical",
            Profile::Vdr => "vdr",
        }
    }
    /// Folder (relative to `docs/`) that holds the catalogs.
    pub fn catalog_dir(self) -> &'static str {
        match self {
            Profile::Canonical => "schemas",
            Profile::Vdr => "10-vdr-tab/contracts",
        }
    }
    /// Detect the profile of an app `docs/` folder from which catalogs exist.
    pub fn detect(docs: &Path) -> Option<Profile> {
        if docs.join("schemas/entities.csv").is_file() {
            Some(Profile::Canonical)
        } else if docs
            .join("10-vdr-tab/contracts/relations.catalog.csv")
            .is_file()
        {
            Some(Profile::Vdr)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Kind {
    pub name: String,
    /// Declared in the entity catalog (`entities.csv`; vdr: `packet-schema.json.nodeKinds`).
    pub catalogued: bool,
    /// Declared only in `graph.schema.json.nodeProperties` (D-2 when used).
    pub schema_only: bool,
    pub properties: BTreeSet<String>,
    /// Collapse fields: declared properties named by `nodeProperties.collapse`
    /// (fallback: `entities.csv collapses_on`), in order of appearance.
    pub collapse: Vec<String>,
    pub collapse_text: String,
    /// Role vocabulary parsed from the kind's notes (`claimRole is a, b, or c.`).
    pub roles: BTreeSet<String>,
    pub fam: Option<String>,
}

/// Resolved (from kinds, to kinds); `None` = unconstrained on that side.
pub type Ends = (Option<BTreeSet<String>>, Option<BTreeSet<String>>);

#[derive(Debug, Clone, Default)]
pub struct Relation {
    pub verb: String,
    pub forbidden: bool,
    pub properties: BTreeSet<String>,
    pub ends_text: String,
    /// Resolved `from` kinds; `None` = unconstrained / not fully resolvable.
    pub from_kinds: Option<BTreeSet<String>>,
    pub to_kinds: Option<BTreeSet<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct Probe {
    pub id: String,
    pub slot_id: String,
    pub origin: String,
    pub value_type: String,
    pub memory_class: String,
    pub property: String,
}

#[derive(Debug, Clone, Default)]
pub struct Slot {
    pub id: String,
    pub default_pcvc: String,
    pub required: bool,
    pub complete_when: String,
}

#[derive(Debug, Clone, Default)]
pub struct Bans {
    pub verbs: BTreeSet<String>,
    pub kinds: BTreeSet<String>,
    pub properties: BTreeSet<String>,
    pub origins: BTreeSet<String>,
    pub tokens: BTreeSet<String>,
    /// Where each ban came from (`verb:AVERAGE` -> `schemas/graph.schema.json#forbiddenRelations`).
    pub cited: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default)]
pub struct AppDef {
    pub app: String,
    pub profile: Option<Profile>,
    pub docs: PathBuf,
    /// Catalog files read, `docs`-relative path -> sha256 (the definition's identity).
    pub files: BTreeMap<String, String>,
    pub kinds: BTreeMap<String, Kind>,
    pub relations: BTreeMap<String, Relation>,
    pub bans: Bans,
    pub origin_allowed: BTreeSet<String>,
    pub record_node: Vec<String>,
    pub record_edge: Vec<String>,
    pub trust: BTreeSet<String>,
    pub fam_node: BTreeSet<String>,
    pub fam_edge: BTreeSet<String>,
    pub share_values: BTreeSet<String>,
    pub shared_spellings: BTreeSet<String>,
    pub probes: Vec<Probe>,
    pub slots: BTreeMap<String, Slot>,
    /// slot id -> guide `helperMay` (`none` when the card says so or no card exists).
    pub helper_may: BTreeMap<String, String>,
    /// `Some(true)` the app names an outside API, `Some(false)` it says none, `None` unknown.
    pub names_api: Option<bool>,
    /// Properties a router must treat as owner-only regardless of probe origin (D-12 policy).
    pub owner_only: BTreeSet<String>,
    /// Property holding a list of lock/measure ids that numerals bind to.
    pub number_refs: String,
    /// Properties scanned for numerals and quotes.
    pub text_properties: BTreeSet<String>,
    /// The record declares a lineup (`graph.schema.json record.lineup`); vdr has none.
    pub declares_lineup: bool,
    pub notes: Vec<String>,
}

// ------------------------------------------------------------------ small parsers

/// RFC 4180-ish CSV (quoted fields, doubled quotes). Lines starting with `#` are comments.
pub fn csv_rows(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut f = String::new();
    let mut q = false;
    let mut at_start = true;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if at_start && !q && c == '#' {
            for c2 in chars.by_ref() {
                if c2 == '\n' {
                    break;
                }
            }
            continue;
        }
        at_start = false;
        if q {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    f.push('"');
                    chars.next();
                } else {
                    q = false;
                }
            } else {
                f.push(c);
            }
            continue;
        }
        match c {
            '"' => q = true,
            ',' => row.push(std::mem::take(&mut f)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut f));
                if !(row.len() == 1 && row[0].is_empty()) {
                    rows.push(std::mem::take(&mut row));
                }
                row.clear();
                at_start = true;
            }
            _ => f.push(c),
        }
    }
    if !f.is_empty() || !row.is_empty() {
        row.push(f);
        rows.push(row);
    }
    rows
}

pub fn csv_maps(text: &str) -> Vec<BTreeMap<String, String>> {
    let rows = csv_rows(text);
    let Some((head, body)) = rows.split_first() else {
        return vec![];
    };
    body.iter()
        .map(|r| {
            head.iter()
                .enumerate()
                .map(|(i, h)| (h.trim().to_string(), r.get(i).cloned().unwrap_or_default()))
                .collect()
        })
        .collect()
}

/// Split a prose list (`"a, b, or c"`, `"a + b"`, `"a|b"`) into trimmed items.
pub fn list_items(s: &str) -> Vec<String> {
    s.replace(" or ", ",")
        .replace(" and ", ",")
        .replace(['+', '|', ';', '~'], ",")
        .split(',')
        .map(|x| {
            x.trim()
                .trim_start_matches("or ")
                .trim_start_matches("and ")
                .trim_end_matches('.')
                .trim()
                .to_string()
        })
        .filter(|x| !x.is_empty())
        .collect()
}

fn ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
}

/// Words of `text` that are declared property names, in first-appearance order.
pub fn mentioned(text: &str, props: &BTreeSet<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.')) {
        if props.contains(w) && !out.iter().any(|x| x == w) {
            out.push(w.to_string());
        }
    }
    out
}

/// Role vocabulary from notes such as `claimRole is question, recommendation, or kill.`
/// Only lists that follow a declared property name are taken.
pub fn role_values(note: &str, props: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for sentence in note.split(". ") {
        let s = sentence.trim();
        if let Some((head, tail)) = s.split_once(" is ") {
            let prop = head.split_whitespace().last().unwrap_or("");
            let prop = prop.split('.').next_back().unwrap_or(prop);
            if !props.contains(prop) {
                continue;
            }
            let items = list_items(tail);
            if items.len() >= 2 && items.iter().all(|x| ident(x)) {
                out.extend(items);
            }
        }
    }
    out
}

fn str_list(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect(),
        Value::String(s) => list_items(s),
        _ => vec![],
    }
}

/// Read `api requirement.txt`: the `Required` section names an API with `- ` items and
/// says `None.` when there is none (all five canonical rooms use this shape).
pub fn names_api(text: &str) -> Option<bool> {
    let mut in_req = false;
    let mut items = 0;
    let mut none = false;
    for l in text.lines().map(str::trim) {
        if l.eq_ignore_ascii_case("required") {
            in_req = true;
            continue;
        }
        if !in_req {
            continue;
        }
        if l.to_ascii_lowercase().starts_with("not required") || l.starts_with("Rule:") {
            break;
        }
        if l.starts_with("- ") {
            items += 1;
        } else if l.trim_end_matches('.').eq_ignore_ascii_case("none") {
            none = true;
        }
    }
    if items > 0 {
        Some(true)
    } else if none {
        Some(false)
    } else {
        None
    }
}

// ------------------------------------------------------------------ ends resolution

const STOP: &[&str] = &["a", "an", "the", "its", "own", "one", "to", "each", "every"];

fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty() && !STOP.contains(w))
        .map(|w| w.to_ascii_lowercase())
        .collect()
}

impl AppDef {
    /// Resolve a phrase to a kind: a kind name or a role value of a kind, trying the
    /// last (left side) or first (right side) one or two words, singularized.
    pub fn resolve_phrase(&self, phrase: &str, left: bool) -> Option<String> {
        let w = words(phrase);
        if w.is_empty() {
            return None;
        }
        let cands: Vec<String> = if left {
            let n = w.len();
            let mut c = vec![];
            if n >= 2 {
                c.push(format!("{}_{}", w[n - 2], w[n - 1]));
            }
            c.push(w[n - 1].clone());
            c
        } else {
            let mut c = vec![];
            if w.len() >= 2 {
                c.push(format!("{}_{}", w[0], w[1]));
            }
            c.push(w[0].clone());
            c
        };
        for c in cands {
            for form in [c.clone(), c.trim_end_matches('s').to_string()] {
                if self.kinds.contains_key(&form) {
                    return Some(form);
                }
                for k in self.kinds.values() {
                    if k.roles.contains(&form) {
                        return Some(k.name.clone());
                    }
                }
            }
        }
        None
    }

    /// Parse catalog `ends` prose into resolved from/to kind sets. A side is `Some` only
    /// when every alternative on that side of every `X to Y` clause resolves.
    pub fn resolve_ends(&self, ends: &str) -> Ends {
        let mut from = BTreeSet::new();
        let mut to = BTreeSet::new();
        let (mut from_ok, mut to_ok, mut any) = (true, true, false);
        for clause in ends.split(';') {
            for piece in clause.split(", ") {
                let piece = piece.trim().trim_start_matches("or ").trim();
                let Some((l, r)) = piece.split_once(" to ") else {
                    continue;
                };
                if l.trim().is_empty() {
                    from_ok = false;
                }
                any = true;
                for alt in l.split(" or ").filter(|x| !x.trim().is_empty()) {
                    match self.resolve_phrase(alt, true) {
                        Some(k) => {
                            from.insert(k);
                        }
                        None => from_ok = false,
                    }
                }
                for alt in r.split(" or ") {
                    let alt = alt.trim().trim_start_matches("to ").trim();
                    match self.resolve_phrase(alt, false) {
                        Some(k) => {
                            to.insert(k);
                        }
                        None => to_ok = false,
                    }
                }
            }
        }
        (
            (any && from_ok && !from.is_empty()).then_some(from),
            (any && to_ok && !to.is_empty()).then_some(to),
        )
    }

    /// Merge a `bans.json` document (the definition's own, or a fixture overlay):
    /// `{verbs, kinds, properties, origins, tokens, ownerOnly, numberRefs, textProperties,
    /// cite: {"property:novel": "schemas/graph.schema.json#novelRule", ...}}`.
    pub fn apply_bans(&mut self, bans: &Value, label: &str) {
        for (field, key) in [
            ("verbs", "verb"),
            ("kinds", "kind"),
            ("properties", "property"),
            ("origins", "origin"),
            ("tokens", "token"),
        ] {
            for x in str_list(&bans[field]) {
                let k = format!("{key}:{x}");
                let src = bans["cite"][&k]
                    .as_str()
                    .map(|c| format!("{label} <- {c}"))
                    .unwrap_or_else(|| label.to_string());
                self.bans.cited.entry(k).or_insert(src);
                let set = match field {
                    "verbs" => &mut self.bans.verbs,
                    "kinds" => &mut self.bans.kinds,
                    "properties" => &mut self.bans.properties,
                    "origins" => &mut self.bans.origins,
                    _ => &mut self.bans.tokens,
                };
                set.insert(x);
            }
        }
        self.owner_only.extend(str_list(&bans["ownerOnly"]));
        if let Some(n) = bans["numberRefs"].as_str() {
            self.number_refs = n.to_string();
        }
        let tp = str_list(&bans["textProperties"]);
        if !tp.is_empty() {
            self.text_properties = tp.into_iter().collect();
        }
    }

    /// Load and merge a fixture overlay file (never written into the app's docs).
    pub fn with_overlay(mut self, path: &Path) -> Result<AppDef, String> {
        let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let v: Value =
            serde_json::from_slice(&b).map_err(|e| format!("{}: {e}", path.display()))?;
        let label = format!(
            "overlay:{}",
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        self.files.insert(label.clone(), sha256_tag(&b));
        self.apply_bans(&v, &label);
        Ok(self)
    }

    pub fn kind_props(&self, kind: &str) -> BTreeSet<String> {
        self.kinds
            .get(kind)
            .map(|k| k.properties.clone())
            .unwrap_or_default()
    }

    /// Hash over the catalog files read (sorted path + sha), the definition's identity.
    pub fn digest(&self) -> String {
        let v: Value = self
            .files
            .iter()
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect::<Map<String, Value>>()
            .into();
        sha256_tag(opgrok_circuit_artifact::canonical_json(&v).as_bytes())
    }

    pub fn summary(&self) -> Value {
        json!({
            "app": self.app,
            "profile": self.profile.map(|p| p.tag()),
            "definition_sha256": self.digest(),
            "files": self.files,
            "kinds": self.kinds.len(),
            "relations": self.relations.len(),
            "probes": self.probes.len(),
            "slots": self.slots.len(),
        })
    }

    // -------------------------------------------------------------- loading

    /// Load the app definition from an app `docs/` folder (baseline or concept).
    /// `app` is the app slug used in collapse keys (`(app, kind, collapse)`).
    pub fn load(docs: &Path, app: &str) -> Result<AppDef, String> {
        let profile = Profile::detect(docs).ok_or_else(|| {
            format!(
                "{}: no app definition (neither schemas/entities.csv nor 10-vdr-tab/contracts/)",
                docs.display()
            )
        })?;
        let mut d = AppDef {
            app: app.to_string(),
            profile: Some(profile),
            docs: docs.to_path_buf(),
            number_refs: "numberRefs".into(),
            ..Default::default()
        };
        let cat = profile.catalog_dir();
        let mut read = |rel: &str| -> Option<Vec<u8>> {
            let p = docs.join(rel);
            let b = std::fs::read(&p).ok()?;
            d.files.insert(rel.to_string(), sha256_tag(&b));
            Some(b)
        };
        let text = |b: Option<Vec<u8>>| b.map(|b| String::from_utf8_lossy(&b).into_owned());
        let json_of = |b: Option<Vec<u8>>| -> Value {
            b.and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or(Value::Null)
        };
        let gs = json_of(read(&format!("{cat}/graph.schema.json")));
        let packet = json_of(read(&format!("{cat}/packet-schema.json")));
        let entities = text(read(&format!("{cat}/entities.csv")));
        let relations = text(read(&format!("{cat}/relations.catalog.csv")));
        let slots = text(read(&format!("{cat}/slots.catalog.csv")));
        let probes = json_of(read(&format!("{cat}/probes.catalog.json")));
        let guide = json_of(read(&format!("{cat}/guide.catalog.json")));
        let bans = json_of(read(&format!("{cat}/bans.json")));
        let api = text(read("api requirement.txt"));

        // kinds: entity catalog first, then graph.schema nodeProperties
        if let Some(t) = &entities {
            for r in csv_maps(t) {
                let name = r.get("kind").cloned().unwrap_or_default();
                if name.is_empty() {
                    continue;
                }
                let props: BTreeSet<String> = list_items(r.get("properties").map_or("", |s| s))
                    .into_iter()
                    .filter(|x| ident(x))
                    .collect();
                let note = r.get("note").cloned().unwrap_or_default();
                let k = Kind {
                    name: name.clone(),
                    catalogued: true,
                    roles: role_values(&note, &props),
                    collapse_text: r.get("collapses_on").cloned().unwrap_or_default(),
                    properties: props,
                    ..Default::default()
                };
                d.kinds.insert(name, k);
            }
        }
        for k in str_list(&packet["nodeKinds"]) {
            d.kinds.entry(k.clone()).or_insert_with(|| Kind {
                name: k,
                catalogued: true,
                ..Default::default()
            });
        }
        if let Some(np) = gs["nodeProperties"].as_object() {
            for (name, spec) in np {
                let k = d.kinds.entry(name.clone()).or_insert_with(|| Kind {
                    name: name.clone(),
                    schema_only: true,
                    ..Default::default()
                });
                k.properties.extend(str_list(&spec["properties"]));
                if let Some(c) = spec["collapse"].as_str() {
                    k.collapse_text = c.to_string();
                }
                k.fam = spec["fam"].as_str().map(String::from);
                let note = spec["note"].as_str().unwrap_or("");
                let props = k.properties.clone();
                k.roles.extend(role_values(note, &props));
            }
        }
        for k in d.kinds.values_mut() {
            k.collapse = mentioned(&k.collapse_text, &k.properties);
        }

        // relations
        if let Some(t) = &relations {
            for r in csv_maps(t) {
                let verb = r.get("rel").cloned().unwrap_or_default();
                if verb.is_empty() {
                    continue;
                }
                let status = r.get("status").cloned().unwrap_or_default();
                let mut rel = Relation {
                    verb: verb.clone(),
                    forbidden: status == "forbidden",
                    properties: list_items(r.get("properties").map_or("", |s| s))
                        .into_iter()
                        .filter(|x| ident(x))
                        .collect(),
                    ends_text: r.get("ends").cloned().unwrap_or_default(),
                    ..Default::default()
                };
                let side = |s: Option<&String>| -> Option<BTreeSet<String>> {
                    let s = s?.trim();
                    if s.is_empty() || s == "any" {
                        return None;
                    }
                    Some(s.split('|').map(|x| x.trim().to_string()).collect())
                };
                if r.contains_key("from_kind") || r.contains_key("to_kind") {
                    rel.from_kinds = side(r.get("from_kind"));
                    rel.to_kinds = side(r.get("to_kind"));
                }
                d.relations.insert(verb, rel);
            }
        }
        for v in str_list(&packet["edgeTypes"]) {
            d.relations.entry(v.clone()).or_insert_with(|| Relation {
                verb: v,
                ends_text: "declared in packet-schema.json edgeTypes only".into(),
                ..Default::default()
            });
        }
        if let Some(ep) = gs["edgeProperties"].as_object() {
            for (verb, spec) in ep {
                let r = d.relations.entry(verb.clone()).or_insert_with(|| Relation {
                    verb: verb.clone(),
                    ..Default::default()
                });
                r.properties.extend(
                    str_list(&spec["properties"])
                        .into_iter()
                        .filter(|x| ident(x)),
                );
                if spec["ends"]
                    .as_str()
                    .is_some_and(|e| e.starts_with("forbidden"))
                {
                    r.forbidden = true;
                }
            }
        }
        let resolved: Vec<(String, Ends)> = d
            .relations
            .values()
            .filter(|r| r.from_kinds.is_none() && r.to_kinds.is_none() && !r.forbidden)
            .map(|r| (r.verb.clone(), d.resolve_ends(&r.ends_text)))
            .collect();
        for (v, (f, t)) in resolved {
            let r = d.relations.get_mut(&v).expect("relation");
            r.from_kinds = f;
            r.to_kinds = t;
        }

        // bans
        let cite = |b: &mut Bans, key: String, src: &str| {
            b.cited.entry(key).or_insert_with(|| src.to_string());
        };
        let gsp = format!("{cat}/graph.schema.json");
        for v in str_list(&gs["forbiddenRelations"]) {
            cite(
                &mut d.bans,
                format!("verb:{v}"),
                &format!("{gsp}#forbiddenRelations"),
            );
            d.bans.verbs.insert(v);
        }
        for k in str_list(&gs["forbiddenKinds"]) {
            cite(
                &mut d.bans,
                format!("kind:{k}"),
                &format!("{gsp}#forbiddenKinds"),
            );
            d.bans.kinds.insert(k);
        }
        let relp = format!("{cat}/relations.catalog.csv");
        let forbidden_rows: Vec<(String, String)> = d
            .relations
            .values()
            .filter(|r| r.forbidden)
            .map(|r| (r.verb.clone(), r.ends_text.clone()))
            .collect();
        for (v, ends) in forbidden_rows {
            // a forbidden row whose `ends` says "forbidden kind" bans a kind, not a verb
            if ends.contains("forbidden kind") {
                cite(&mut d.bans, format!("kind:{v}"), &format!("{relp}#{v}"));
                d.bans.kinds.insert(v.clone());
                d.relations.remove(&v);
            } else {
                cite(&mut d.bans, format!("verb:{v}"), &format!("{relp}#{v}"));
                d.bans.verbs.insert(v);
            }
        }
        for o in str_list(&gs["originRejected"]) {
            cite(
                &mut d.bans,
                format!("origin:{o}"),
                &format!("{gsp}#originRejected"),
            );
            d.bans.origins.insert(o);
        }
        d.origin_allowed = str_list(&gs["originAllowed"]).into_iter().collect();
        if bans.is_object() {
            d.apply_bans(&bans, &format!("{cat}/bans.json"));
        }

        // record shapes and vocabularies
        d.record_node = str_list(&gs["record"]["node"]);
        d.record_edge = str_list(&gs["record"]["edge"]);
        d.declares_lineup = !str_list(&gs["record"]["lineup"]).is_empty();
        d.trust = str_list(&gs["trust"])
            .into_iter()
            .chain(str_list(&packet["trustEnum"]))
            .collect();
        d.fam_node = str_list(&gs["famNode"]).into_iter().collect();
        d.fam_edge = str_list(&gs["famEdge"]).into_iter().collect();
        d.share_values = str_list(&gs["shareValues"]).into_iter().collect();
        d.shared_spellings = str_list(&gs["sharedSpellings"]).into_iter().collect();
        if d.text_properties.is_empty() {
            // `wordingNorm` is the shared spelling for normalized wording (sharedSpellings)
            d.text_properties.insert("wordingNorm".into());
        }

        // probes / slots / guide
        for p in probes["probes"].as_array().into_iter().flatten() {
            let s = |k: &[&str]| {
                k.iter()
                    .find_map(|k| p[*k].as_str())
                    .unwrap_or("")
                    .to_string()
            };
            d.probes.push(Probe {
                id: s(&["id"]),
                slot_id: s(&["slot_id", "slotId"]),
                origin: s(&["origin", "provenance"]),
                value_type: s(&["valueType"]),
                memory_class: s(&["memoryClass", "tier"]),
                property: s(&["property"]),
            });
        }
        if let Some(t) = &slots {
            for r in csv_maps(t) {
                let id = r.get("slot_id").cloned().unwrap_or_default();
                if id.is_empty() {
                    continue;
                }
                d.slots.insert(
                    id.clone(),
                    Slot {
                        id,
                        default_pcvc: r.get("default_pcvc").cloned().unwrap_or_default(),
                        required: r.get("required").is_some_and(|x| x == "true"),
                        complete_when: r.get("complete_when").cloned().unwrap_or_default(),
                    },
                );
            }
        }
        for c in guide["cards"].as_array().into_iter().flatten() {
            if let Some(slot) = c["slot"].as_str() {
                d.helper_may.insert(
                    slot.to_string(),
                    c["helperMay"].as_str().unwrap_or("none").to_string(),
                );
            }
        }
        for q in guide["questions"].as_array().into_iter().flatten() {
            if let Some(slot) = q["id"].as_str() {
                let hm = q["helperMay"].as_str().unwrap_or("none").to_string();
                d.helper_may.entry(slot.to_string()).or_insert(hm);
            }
        }
        d.names_api = api.as_deref().and_then(names_api);
        if d.names_api.is_none() {
            d.notes
                .push("no `api requirement.txt`: R2 treated as unavailable".into());
        }
        Ok(d)
    }
}

// ------------------------------------------------------------------ graph view

#[derive(Debug, Clone, Default)]
pub struct GNode {
    pub id: String,
    pub kind: String,
    /// Which record key carried the kind (`k`, `kind`, or empty).
    pub kind_key: String,
    pub keys: Vec<String>,
    pub fam: String,
    pub trust: String,
    pub share: String,
    pub key: Option<String>,
    pub p: Map<String, Value>,
}

#[derive(Debug, Clone, Default)]
pub struct GEdge {
    pub id: String,
    pub verb: String,
    pub verb_key: String,
    pub keys: Vec<String>,
    pub from: String,
    pub to: String,
    pub fam: String,
    pub trust: String,
    pub p: Map<String, Value>,
}

#[derive(Debug, Clone, Default)]
pub struct Lineup {
    pub spine: Vec<String>,
    pub support: Vec<String>,
    pub gaps: Vec<String>,
    pub bans: Vec<String>,
    pub omit: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct GraphView {
    pub app: String,
    pub cutoff: Option<String>,
    pub nodes: Vec<GNode>,
    pub edges: Vec<GEdge>,
    pub lineup: Option<Lineup>,
}

fn sv(v: &Value, keys: &[&str]) -> (String, String) {
    for k in keys {
        if let Some(s) = v.get(*k).and_then(|x| x.as_str()) {
            return (s.to_string(), (*k).to_string());
        }
    }
    (String::new(), String::new())
}

fn ids(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect(),
        _ => vec![],
    }
}

impl GraphView {
    pub fn parse(g: &Value) -> GraphView {
        let nodes = g["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|n| {
                let (kind, kind_key) = sv(n, &["k", "kind"]);
                GNode {
                    id: sv(n, &["id"]).0,
                    kind,
                    kind_key,
                    keys: n
                        .as_object()
                        .map(|m| m.keys().cloned().collect())
                        .unwrap_or_default(),
                    fam: sv(n, &["fam"]).0,
                    trust: sv(n, &["trust"]).0,
                    share: sv(n, &["share"]).0,
                    key: n.get("key").map(|k| match k {
                        Value::String(s) => s.clone(),
                        other => opgrok_circuit_artifact::canonical_json(other),
                    }),
                    p: n.get("p")
                        .or_else(|| n.get("props"))
                        .and_then(|x| x.as_object())
                        .cloned()
                        .unwrap_or_default(),
                }
            })
            .collect();
        let edges = g["edges"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| {
                let (verb, verb_key) = sv(e, &["v", "verb", "rel"]);
                let from = sv(e, &["from", "src"]).0;
                let to = sv(e, &["to", "dst"]).0;
                let id = sv(e, &["id"]).0;
                GEdge {
                    id: if id.is_empty() {
                        format!("{from}-{verb}->{to}")
                    } else {
                        id
                    },
                    verb,
                    verb_key,
                    keys: e
                        .as_object()
                        .map(|m| m.keys().cloned().collect())
                        .unwrap_or_default(),
                    from,
                    to,
                    fam: sv(e, &["fam"]).0,
                    trust: sv(e, &["trust"]).0,
                    p: e.get("p")
                        .or_else(|| e.get("props"))
                        .and_then(|x| x.as_object())
                        .cloned()
                        .unwrap_or_default(),
                }
            })
            .collect();
        let lineup = g.get("lineup").filter(|l| l.is_object()).map(|l| Lineup {
            spine: ids(&l["spine"]),
            support: ids(&l["support"]),
            gaps: ids(&l["gaps"]),
            bans: ids(&l["bans"]),
            omit: ids(&l["omit"]),
        });
        let cutoff = g
            .get("cutoff")
            .or_else(|| g.get("evidenceCutOff"))
            .and_then(|c| c.as_str())
            .map(String::from)
            .or_else(|| {
                g["nodes"].as_array().into_iter().flatten().find_map(|n| {
                    n.get("p")
                        .and_then(|p| p.get("cutoff"))
                        .and_then(|c| c.as_str())
                        .map(String::from)
                })
            });
        GraphView {
            app: g
                .get("appId")
                .or_else(|| g.get("app"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            cutoff,
            nodes,
            edges,
            lineup,
        }
    }

    pub fn node(&self, id: &str) -> Option<&GNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
    pub fn edge(&self, id: &str) -> Option<&GEdge> {
        self.edges.iter().find(|e| e.id == id)
    }
}

/// Trust spellings differ (`Needs evidence` in the canonical schema, `NeedsEvidence` in
/// some payloads); compare on the space-free lowercase form.
pub fn trust_norm(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && *c != '_')
        .collect::<String>()
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_quotes_and_comments() {
        let r = csv_rows("# c\na,b\n\"x, y\",\"q\"\"z\"\n");
        assert_eq!(r, vec![vec!["a", "b"], vec!["x, y", "q\"z"]]);
    }

    #[test]
    fn api_requirement_sections() {
        assert_eq!(
            names_api("X\n\nRequired\nNone.\n\nThe public node..."),
            Some(false)
        );
        assert_eq!(
            names_api("Required\n- SEC EDGAR\n\nNot required\n- price"),
            Some(true)
        );
        assert_eq!(names_api("no sections"), None);
    }

    #[test]
    fn role_values_need_a_declared_property() {
        let p: BTreeSet<String> = ["claimRole".to_string()].into();
        let r = role_values(
            "claimRole is question, kill, or falsifier. Other is a, b.",
            &p,
        );
        assert_eq!(r.len(), 3);
        assert!(r.contains("falsifier"));
    }
}
