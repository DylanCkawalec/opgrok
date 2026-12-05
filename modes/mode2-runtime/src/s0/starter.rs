//! A **starter app definition** for a brand-new app (the 7th and beyond), in the canonical
//! profile. `opgrok-mode-gate concept new <APP>` writes it into the concept's
//! `docs/schemas/` + `inputs/`, then runs the S0 suite against it; the S0 tests use it as
//! the generic, passing reference. Every file is marked `SCAFFOLD-STUB` so the APPENDIX parity check (Q6)
//! reports APPENDIX parity NOT READY until the designer replaces it with the new app's real grammar.
//!
//! The vocabulary (record shape, trust, fam, share, shared spellings, rule texts) is the
//! one all five canonical rooms share in `APPENDIX/<room>/docs/schemas/graph.schema.json`;
//! the kinds and relations are deliberately neutral placeholders.

use opgrok_circuit_artifact::sha256_hex;
use serde_json::{json, Value};
use std::path::Path;

pub const STUB: &str = "SCAFFOLD-STUB: starter app definition written by `opgrok-mode-gate concept new`; replace with this app's own grammar.";
pub const SOURCE_FILE: &str = "starter-source.txt";
pub const SOURCE_TEXT: &str = "Starter source. The period revenue grew 12% against the prior period, per the filed statement.\n";
pub const QUOTE: &str = "revenue grew 12% against the prior period";

pub fn entities_csv() -> String {
    format!("# {STUB}\nkind,collapses_on,properties,note\n\
subject,subjectId,\"subjectId, name\",Class anchor.\n\
claim,claimRole,\"claimRole, wordingNorm, numberRefs\",\"claimRole is thesis, ask, or scope. numberRefs lists measure ids; a numeral in wordingNorm without a ref fails.\"\n\
measure,measureRole + period + unit,\"measureRole, period, unit, value, lockId, absenceCode\",\"measureRole is metric or base.\"\n\
evidence,sha256,\"sha256, sourceId, quote, observedOn\",A pinned file. Class evidence.\n\
process,cutoff,\"cutoff, audience\",The room clock.\n\
gap,absenceCode,\"absenceCode, items\",An Absence is a complete answer.\n")
}

pub fn relations_csv() -> String {
    format!("# {STUB}\nrel,status,lock,note,properties,ends\n\
STATES,allowed,owner lock or explicit owner_claim,Both ends must exist.,numberRefs,subject to claim\n\
SOURCED_FROM,allowed,owner lock or explicit owner_claim,Both ends must exist.,sha256,measure or claim to evidence\n\
GATES,allowed,owner lock or explicit owner_claim,Both ends must exist.,cutoff,process to claim\n\
WRITE_PUBLIC,forbidden,never,forbidden,,forbidden\n")
}

pub fn slots_csv() -> String {
    format!("# {STUB}\nn,slot_id,module,prompt,input_kind,required_entities,sufficient_relations,default_pcvc,required,complete_when\n\
1,slot.00_root.cutoff,00_root,Evidence cutoff,date,process,GATES,never,true,cutoff on process via GATES\n\
2,slot.01_subject.subject,01_subject,Subject,text,subject,STATES,never,true,subjectId on subject via STATES\n\
3,slot.02_claim.thesis,02_claim,Thesis,text,claim,STATES,draft,true,wordingNorm and numberRefs via STATES; scanNumerals passes\n\
4,slot.03_evidence.file,03_evidence,Evidence file,file,evidence,SOURCED_FROM,never,false,sha256 on evidence via SOURCED_FROM\n")
}

pub fn probes_json(app: &str) -> Value {
    let p = |id: &str, slot: &str, prop: &str, origin: &str, vt: &str, text: &str| json!({"id": id, "slot_id": slot, "property": prop, "origin": origin, "valueType": vt, "memoryClass": "anchor", "memoryShare": "workspace", "absenceCode": "waits", "text": text, "savedNeeds": "A lock on this check, or an explicit Absence. A helper return is not enough."});
    json!({
        "$comment": STUB,
        "kind": format!("tracn.{app}.probes"),
        "probeCount": 4,
        "rule": "A helper may return coverage for a public probe. It may not mark the probe Saved. Owner probes are never searched.",
        "probes": [
            p("p.01.cutoff", "slot.00_root.cutoff", "cutoff", "owner", "date", "evidence cutoff"),
            p("p.02.subject_id", "slot.01_subject.subject", "subjectId", "public", "id", "subject id"),
            p("p.03.thesis", "slot.02_claim.thesis", "wordingNorm", "either", "string", "thesis wording"),
            p("p.04.file_hash", "slot.03_evidence.file", "sha256", "owner", "sha256", "evidence file hash"),
        ],
    })
}

pub fn guide_json() -> Value {
    let c = |slot: &str, may: &str| json!({"slot": slot, "prompt": slot, "helperMay": may, "helperMayNot": "mark anything Saved", "ownerTypes": "", "absence": "Absence is a complete answer where the face allows it. It is not a verified negative."});
    json!({"$comment": STUB, "cards": [
        c("slot.00_root.cutoff", "none"),
        c("slot.01_subject.subject", "subjectId"),
        c("slot.02_claim.thesis", "a Draft wording"),
        c("slot.03_evidence.file", "none"),
    ]})
}

pub fn graph_schema_json(app: &str) -> Value {
    let np = |collapse: &str, fam: &str, props: &[&str]| json!({"collapse": collapse, "fam": fam, "properties": props, "share": "workspace", "note": ""});
    json!({
        "$comment": STUB,
        "kind": format!("tracn.{app}.graph-schema"),
        "record": {"node": ["id", "k", "fam", "trust", "share", "key", "p"], "edge": ["id", "v", "from", "to", "fam", "p"], "lineup": ["spine", "support", "gaps", "bans", "omit"], "events": ["n", "h", "ref"]},
        "trust": ["Saved", "Draft", "Needs evidence", "Absence"],
        "famNode": ["fact", "measurement", "classification", "pointer", "evidence", "gap", "ban"],
        "famEdge": ["spine", "support", "gate"],
        "shareValues": ["workspace", "profile-only", "pointer"],
        "sharedSpellings": ["sha256", "fetchedAt", "coverage", "cutoff", "absenceCode", "wordingNorm", "share", "lockId", "publicId", "fam", "lineup", "memory.class", "memory.share"],
        "nodeKinds": ["subject", "claim", "measure", "evidence", "process", "gap"],
        "edgeVerbs": ["STATES", "SOURCED_FROM", "GATES"],
        "nodeProperties": {
            "subject": np("subjectId", "pointer", &["subjectId", "name"]),
            "claim": np("claimRole", "fact", &["claimRole", "wordingNorm", "numberRefs"]),
            "measure": np("measureRole + period + unit", "measurement", &["measureRole", "period", "unit", "value", "lockId", "absenceCode"]),
            "evidence": np("sha256", "evidence", &["sha256", "sourceId", "quote", "observedOn"]),
            "process": np("cutoff", "fact", &["cutoff", "audience"]),
            "gap": np("absenceCode", "gap", &["absenceCode", "items"]),
        },
        "edgeProperties": {
            "STATES": {"ends": "subject to claim", "properties": "numberRefs"},
            "SOURCED_FROM": {"ends": "measure or claim to evidence", "properties": "sha256"},
            "GATES": {"ends": "process to claim", "properties": "cutoff"},
            "WRITE_PUBLIC": {"ends": "forbidden", "properties": ""},
        },
        "forbiddenRelations": ["WRITE_PUBLIC"],
        "forbiddenKinds": [],
        "originAllowed": null,
        "originRejected": null,
        "letterRule": "The letter is a subset of the graph. An underlined name must be a node. A stated relation must be an edge.",
        "project": "project(graph) walks lineup and fails when a printed id is missing from nodes or edges.",
        "memory": "lineup ids whose share is workspace or pointer. Draft stays out. Profile-only ids sit in omit.",
        "helperRule": "A helper return is Draft. It is not an edge until the owner locks it.",
        "pcvcSavedWrites": 0,
    })
}

pub fn bans_json() -> Value {
    json!({
        "$comment": "SCAFFOLD-STUB: machine-readable bans for this app (A-BANS). List any verb, kind, property, origin or letter token the app forbids; the S0 m2.ban.scan circuit enforces them.",
        "verbs": [], "kinds": [], "properties": ["average"], "origins": ["model"], "tokens": ["guaranteed"],
        "ownerOnly": [], "textProperties": ["wordingNorm"], "numberRefs": "numberRefs",
    })
}

pub fn api_requirement(app: &str) -> String {
    format!("{app} — API requirements\nSCAFFOLD-STUB: name each outside API under Required, or write None.\n\nRequired\nNone.\n")
}

pub fn source_sha() -> String {
    sha256_hex(SOURCE_TEXT.as_bytes())
}

/// A small graph that passes every S0 circuit under the starter definition.
pub fn graph(app: &str) -> Value {
    let sha = source_sha();
    json!({
        "$comment": STUB,
        "appId": format!("tracn.{app}"),
        "specVersion": 2,
        "cutoff": "2026-09-30",
        "forbidden": "WRITE_PUBLIC",
        "nodes": [
            {"id": "n.subject", "k": "subject", "fam": "pointer", "trust": "Saved", "share": "workspace", "key": "subject-1", "p": {"subjectId": "subject-1", "name": "Starter subject"}},
            {"id": "n.claim", "k": "claim", "fam": "fact", "trust": "Saved", "share": "workspace", "key": "thesis", "p": {"claimRole": "thesis", "wordingNorm": "revenue grew 12% in the period", "numberRefs": ["n.measure"]}},
            {"id": "n.measure", "k": "measure", "fam": "measurement", "trust": "Saved", "share": "workspace", "key": "metric~FY2026~percent", "p": {"measureRole": "metric", "period": "FY2026", "unit": "percent", "value": 12, "lockId": "lock-1"}},
            {"id": "n.evidence", "k": "evidence", "fam": "evidence", "trust": "Saved", "share": "pointer", "key": sha, "p": {"sha256": sha, "quote": QUOTE, "observedOn": "2026-09-29"}},
            {"id": "n.process", "k": "process", "fam": "fact", "trust": "Saved", "share": "workspace", "key": "2026-09-30", "p": {"cutoff": "2026-09-30", "audience": "the owner"}},
            {"id": "n.gap", "k": "gap", "fam": "gap", "trust": "Absence", "share": "workspace", "key": "not_seen", "p": {"absenceCode": "not_seen", "items": []}},
        ],
        "edges": [
            {"id": "e.states", "v": "STATES", "from": "n.subject", "to": "n.claim", "fam": "spine", "p": {"numberRefs": ["n.measure"]}},
            {"id": "e.sourced", "v": "SOURCED_FROM", "from": "n.measure", "to": "n.evidence", "fam": "support", "p": {"sha256": sha}},
            {"id": "e.gates", "v": "GATES", "from": "n.process", "to": "n.claim", "fam": "gate", "p": {"cutoff": "2026-09-30"}},
        ],
        "lineup": {"spine": ["e.states"], "support": ["n.measure", "n.evidence"], "gaps": ["n.gap"], "bans": [], "omit": []},
    })
}

pub fn letter() -> Value {
    json!({"$comment": STUB, "lines": [
        {"text": "On [[n.subject]], the thesis holds: revenue grew 12% in the period.", "names": ["n.measure"], "relations": ["e.states"]},
        {"text": "The figure is sourced to [[n.evidence]].", "names": [], "relations": []},
    ]})
}

fn put(p: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(p, bytes).map_err(|e| format!("{}: {e}", p.display()))
}

fn pretty(v: &Value) -> Vec<u8> {
    (serde_json::to_string_pretty(v).expect("json") + "\n").into_bytes()
}

/// The starter definition files, `docs`-relative path -> bytes.
pub fn definition_files(app: &str) -> Vec<(String, Vec<u8>)> {
    vec![
        ("schemas/entities.csv".into(), entities_csv().into_bytes()),
        (
            "schemas/relations.catalog.csv".into(),
            relations_csv().into_bytes(),
        ),
        ("schemas/slots.catalog.csv".into(), slots_csv().into_bytes()),
        (
            "schemas/probes.catalog.json".into(),
            pretty(&probes_json(app)),
        ),
        ("schemas/guide.catalog.json".into(), pretty(&guide_json())),
        (
            "schemas/graph.schema.json".into(),
            pretty(&graph_schema_json(app)),
        ),
        ("schemas/bans.json".into(), pretty(&bans_json())),
        (
            "api requirement.txt".into(),
            api_requirement(app).into_bytes(),
        ),
    ]
}

/// The starter inputs, concept-relative path -> bytes (graph, letter lines, source bytes).
pub fn input_files(app: &str) -> Vec<(String, Vec<u8>)> {
    vec![
        ("inputs/erd.graph.json".into(), pretty(&graph(app))),
        ("inputs/letter.lines.json".into(), pretty(&letter())),
        (
            format!("inputs/sources/{SOURCE_FILE}"),
            SOURCE_TEXT.as_bytes().to_vec(),
        ),
    ]
}

/// Write a complete starter app (definition under `<root>/docs`, inputs under `<root>`).
pub fn write_all(root: &Path, app: &str) -> Result<(), String> {
    for (rel, b) in definition_files(app) {
        put(&root.join("docs").join(rel), &b)?;
    }
    for (rel, b) in input_files(app) {
        put(&root.join(rel), &b)?;
    }
    Ok(())
}
