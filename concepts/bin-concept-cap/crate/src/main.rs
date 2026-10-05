//! `bin-concept-cap` — the cap app (Ferrow cap table, SYNTHETIC) as a predictable Mode 1 binary.
//!
//! ```text
//! bin-concept-cap derive  [--concept DIR] [--write]     (Mode 2 derived table; drift check without --write)
//! bin-concept-cap build   [--concept DIR] [--now RFC3339]
//! bin-concept-cap certify --intake I --manifest M --store S [--now T]   (reproduce one run)
//! bin-concept-cap circuits [--fixture F] [--supersede-p1] [--out FILE]
//! bin-concept-cap trace   <cert-id | erd-id> [--concept DIR]
//! bin-concept-cap verify-pack [--concept DIR]
//! ```
//!
//! `build` is the whole concept loop, all local and deterministic (modelled on
//! `concepts/bin-concept-desk`): Cap's Mode 2 circuits re-derive the pinned table (drift is
//! refused) -> intake digest -> claim certificates (this binary is the named producer) -> ERD
//! usefulness (Mode 2) -> sealed concept pack in `docs/out/` with the APPENDIX room-pack members
//! (graph.json, graph-rag.json, letter.pdf, sources/source.json, CERTIFICATE.json, tamper/).
//! No Mode 3 step runs here, so nothing in the pack is generated.

#[allow(dead_code)]
mod pdf;

use clap::{Parser, Subcommand};
use opgrok_circuit_artifact::cert::{BinaryInfo, CertVerdict, Certificate, Prediction};
use opgrok_circuit_artifact::pack::ClaimRef;
use opgrok_circuit_artifact::pack_v2::{self, Binding};
use opgrok_circuit_artifact::{
    sha256_tag, ConstraintCheck, Envelope, FieldSpec, FieldType as T, Guidance, Mode, ProofStatus,
    SchemaRef, Verdict,
};
use opgrok_concept_cap::{circuits, derive, fixture::Fixture};
use opgrok_mode1_feeds::store;
use opgrok_mode2_runtime::usefulness::{self, load_dir};
use pdf::{Doc, Style};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const CONCEPT: &str = "bin-concept-cap";
const NAME: &str = "bin-concept-cap";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const BUILD_CIRCUIT: &str = "concept.cap.build";
const FIXTURE: &str = "inputs/fixtures/cap-ferrow-q3.json";
const DERIVED: &str = "inputs/datasets/cap-ferrow-derived.v1.csv";
const DERIVED_FEED: &str = "cap-ferrow-derived";

fn me() -> BinaryInfo {
    BinaryInfo::current(
        NAME,
        VERSION,
        Mode::Mode1Feed,
        opgrok_mode1_feeds::GIT_COMMIT,
    )
}

fn default_concept() -> PathBuf {
    let rel = PathBuf::from("concepts").join(CONCEPT);
    if rel.join("CONCEPT.json").is_file() {
        rel
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }
}

#[derive(Parser)]
#[command(
    name = "bin-concept-cap",
    version,
    about = "bin-concept-cap: Cap circuits -> derived table -> certificates -> sealed concept pack (Mode 1)"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Re-derive inputs/datasets/cap-ferrow-derived.v1.csv from the fixture (Mode 2 circuits)
    Derive {
        #[arg(long)]
        concept: Option<PathBuf>,
        /// Write the table; without it, fail when the pinned table differs (drift)
        #[arg(long)]
        write: bool,
    },
    /// Run the full concept loop into <concept>/docs/out
    Build {
        #[arg(long)]
        concept: Option<PathBuf>,
        #[arg(long)]
        now: Option<String>,
    },
    /// One Mode 1 certify run (the command a trace's `reproduce` line names)
    Certify {
        #[arg(long, default_value = "concepts/bin-concept-cap/inputs/intake.json")]
        intake: PathBuf,
        #[arg(long, default_value = "concepts/bin-concept-cap/inputs/feeds.json")]
        manifest: PathBuf,
        #[arg(long, default_value = "concepts/bin-concept-cap/docs/out")]
        store: PathBuf,
        #[arg(long)]
        now: Option<String>,
    },
    /// Run Cap's Mode 2 circuits on a fixture and print (or write) the reports as JSON
    Circuits {
        #[arg(
            long,
            default_value = "concepts/bin-concept-cap/inputs/fixtures/cap-ferrow-q3.json"
        )]
        fixture: PathBuf,
        /// Apply the owner's q7 supersede for P1 (exercise notice row) before running
        #[arg(long)]
        supersede_p1: bool,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Explain which binary produced a fact, and how
    Trace {
        id: String,
        #[arg(long)]
        concept: Option<PathBuf>,
    },
    /// Write inputs/fixtures/questions.tokens.json: each question's callback token over the room
    /// graph (axiom 4 fixture; m2.question.conform recomputes it byte for byte)
    QuestionTokens {
        #[arg(long)]
        concept: Option<PathBuf>,
        #[arg(long, default_value_t = 1)]
        attempt: u64,
    },
    /// Verify docs/out/CERTIFICATE.json, that tamper/ fails closed, and the root copies
    VerifyPack {
        #[arg(long)]
        concept: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    let r = match Cli::parse().cmd {
        Cmd::Derive { concept, write: w } => derive_cmd(&concept.unwrap_or_else(default_concept), w),
        Cmd::Build { concept, now } => build(&concept.unwrap_or_else(default_concept), now),
        Cmd::Certify {
            intake,
            manifest,
            store: s,
            now,
        } => store::certify_as(me(), &intake, &manifest, &s, now).map(|(env, certs)| {
            let mut o = String::new();
            for c in &certs {
                let _ = writeln!(
                    o,
                    "{}  {:<12} {}",
                    c.certificate_id,
                    format!("{:?}", c.verdict).to_lowercase(),
                    c.claim.claim_id
                );
            }
            let _ = writeln!(o, "run {} {:?} {}", env.circuit_id, env.verdict, env.content_hash);
            o
        }),
        Cmd::Circuits {
            fixture,
            supersede_p1,
            out,
        } => circuits_cmd(&fixture, supersede_p1, out.as_deref()),
        Cmd::Trace { id, concept } => store::trace_as(
            &me(),
            &concept.unwrap_or_else(default_concept).join("docs/out"),
            &id,
        ),
        Cmd::QuestionTokens { concept, attempt } => {
            question_tokens(&concept.unwrap_or_else(default_concept), attempt)
        }
        Cmd::VerifyPack { concept } => verify_pack(&concept.unwrap_or_else(default_concept))
            .map(|lines| lines.join("\n") + "\n"),
    };
    match r {
        Ok(s) => {
            print!("{s}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(if e.starts_with("VERIFY FAIL") { 2 } else { 1 })
        }
    }
}

fn read(p: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| format!("read {}: {e}", p.display()))
}
fn read_json(p: &Path) -> Result<Value, String> {
    serde_json::from_slice(&read(p)?).map_err(|e| format!("parse {}: {e}", p.display()))
}
fn write(p: &Path, b: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
    }
    std::fs::write(p, b).map_err(|e| format!("write {}: {e}", p.display()))
}
fn write_json(p: &Path, v: &impl serde::Serialize) -> Result<(), String> {
    let mut s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    s.push('\n');
    write(p, s.as_bytes())
}

fn load_fixture(c: &Path) -> Result<Fixture, String> {
    let p = c.join(FIXTURE);
    Fixture::parse(&String::from_utf8(read(&p)?).map_err(|e| e.to_string())?)
}

fn derive_cmd(c: &Path, w: bool) -> Result<String, String> {
    let fx = load_fixture(c)?;
    let csv = derive::csv(&fx)?;
    let p = c.join(DERIVED);
    let rows = csv.lines().count().saturating_sub(1);
    if w {
        write(&p, csv.as_bytes())?;
        return Ok(format!("derive  wrote {} ({rows} rows) {}\n", p.display(), sha256_tag(csv.as_bytes())));
    }
    match std::fs::read(&p) {
        Ok(b) if b == csv.as_bytes() => Ok(format!("derive  {} is current ({rows} rows) {}\n", p.display(), sha256_tag(&b))),
        Ok(_) => Err(format!("derived table drift: {} differs from the circuits; run `bin-concept-cap derive --write` and re-pin", p.display())),
        Err(e) => Err(format!("derived table missing ({e}); run `bin-concept-cap derive --write`")),
    }
}

/// The axiom 4 token fixture, computed with the same functions the conformance circuit uses
/// (`opgrok_mode2_runtime::question`, room-kernel canonical JSON), over the room graph header's
/// roomId and ccv.
fn question_tokens(c: &Path, attempt: u64) -> Result<String, String> {
    use opgrok_mode2_runtime::question::{context_values, token};
    let cat = read_json(&c.join("docs/schemas/questions.catalog.json"))?;
    let erd_bytes = read(&c.join("inputs/erd.graph.json"))?;
    let erd: Value = serde_json::from_slice(&erd_bytes).map_err(|e| e.to_string())?;
    let app = cat["app"].as_str().unwrap_or("").to_string();
    let mut fx = json!({
        "note": "SYNTHETIC. Axiom 4 fixture: token = <app>:<qid>:<ctx16>:<nonce8> over inputs/erd.graph.json (written by `bin-concept-cap question-tokens`; m2.question.conform recomputes it).",
        "graph_sha256": opgrok_circuit_artifact::sha256_hex(&erd_bytes),
        "room_id": erd["roomId"], "ccv": erd["ccv"], "attempt": attempt,
        "questions": {},
    });
    let mut n = 0;
    for q in cat["questions"].as_array().into_iter().flatten() {
        let id = q["id"].as_str().unwrap_or("");
        let vals = context_values(q, &erd);
        let (tok, ctx16, nonce8) = token(&app, id, &vals, &fx);
        fx["questions"][id] = json!({"token": tok, "ctx16": ctx16, "nonce8": nonce8, "context_in_values": vals});
        n += 1;
    }
    let p = c.join("inputs/fixtures/questions.tokens.json");
    write_json(&p, &fx)?;
    Ok(format!("question-tokens  {n} question(s) -> {}\n", p.display()))
}

fn circuits_json(fx: &Fixture, run: &str, reports: &[circuits::Report]) -> Value {
    json!({
        "spec": "tracn.cap.circuits.v1",
        "synthetic": fx.synthetic,
        "asOf": fx.company.as_of,
        "run": run,
        "supersedeP1": run == "after-q7",
        "reports": reports,
    })
}

fn circuits_cmd(fixture: &Path, supersede_p1: bool, out: Option<&Path>) -> Result<String, String> {
    let text =
        std::fs::read_to_string(fixture).map_err(|e| format!("{}: {e}", fixture.display()))?;
    let mut fx = Fixture::parse(&text)?;
    if supersede_p1 {
        fx = derive::after_q7(&fx)?;
    }
    let reports = circuits::run_all(&fx);
    let run = if supersede_p1 { "after-q7" } else { "as-uploaded" };
    let json = serde_json::to_string_pretty(&circuits_json(&fx, run, &reports)).map_err(|e| e.to_string())? + "\n";
    let summary: String = reports
        .iter()
        .map(|r| format!("{}  {:?}  {} finding(s)\n", r.circuit, r.verdict, r.failing().len()))
        .collect();
    match out {
        Some(p) => {
            write(p, json.as_bytes())?;
            Ok(summary)
        }
        None => Ok(json),
    }
}

/// Remove what a previous build wrote, so a removed claim leaves no stale certificate behind.
/// `mode2/` (the S0 suite) and `mode4/` (the parity report) are written by other tools and kept.
fn clean_out(out: &Path) -> Result<(), String> {
    let Ok(rd) = std::fs::read_dir(out) else {
        return Ok(());
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name == "mode2" || name == "mode4" {
            continue;
        }
        let p = e.path();
        let r = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
        r.map_err(|e| format!("clean {}: {e}", p.display()))?;
    }
    Ok(())
}

fn build(c: &Path, now: Option<String>) -> Result<String, String> {
    let inputs = c.join("inputs");
    let docs = c.join("docs");
    let out = docs.join("out");
    let now = now.unwrap_or_else(opgrok_circuit_artifact::cert::now_rfc3339);
    let mut log = String::new();

    // 0. Mode 2: Cap's circuits re-derive the pinned table; drift is refused.
    let fx = load_fixture(c)?;
    let _ = write!(log, "{}", derive_cmd(c, false)?);
    clean_out(&out)?;
    let runs = derive::reports(&fx)?;
    let after = derive::after_q7(&fx)?;
    for (run, reports) in &runs {
        let f = if *run == "after-q7" { &after } else { &fx };
        write_json(&out.join(format!("circuits/ferrow-q3.{run}.json")), &circuits_json(f, run, reports))?;
        let failing: usize = reports.iter().map(|r| r.failing().len()).sum();
        let _ = writeln!(log, "mode2     cap circuits {run}: {} circuits, {failing} finding(s) not pass", reports.len());
    }

    // 1. Mode 1: intake digest -> certificates named after this binary.
    let (run, certs_issued) = store::certify_as(
        me(),
        &inputs.join("intake.json"),
        &inputs.join("feeds.json"),
        &out,
        Some(now.clone()),
    )?;
    let count = |v: CertVerdict| certs_issued.iter().filter(|c| c.verdict == v).count();
    let _ = writeln!(
        log,
        "certify   {} {:?} -> {} certificate(s): {} certified, {} refuted, {} inconclusive",
        run.circuit_id,
        run.verdict,
        certs_issued.len(),
        count(CertVerdict::Certified),
        count(CertVerdict::Refuted),
        count(CertVerdict::Inconclusive)
    );

    // 2. Mode 2: deterministic graph check of the ERD (also recorded as a run).
    let erd_path = inputs.join("erd.graph.json");
    let erd_bytes = read(&erd_path)?;
    let erd: Value = serde_json::from_slice(&erd_bytes).map_err(|e| format!("erd json: {e}"))?;
    let app = erd["appId"].as_str().unwrap_or("").to_string();
    let gv =
        opgrok_mode2_runtime::graph::validate(&erd_path.display().to_string(), &erd_bytes, &[])?;
    write_json(&out.join("runs/m2.graph.validate.erd.json"), &gv)?;
    let _ = writeln!(log, "mode2     m2.graph.validate {:?} {}", gv.verdict, gv.content_hash);

    // 3. Mode 2: usefulness over every certificate in the store (no prediction: no Mode 3 step).
    let certs = load_dir::<Certificate>(&out, "certificates")?;
    let preds = load_dir::<Prediction>(&out, "predictions")?;
    let useful = usefulness::evaluate(&erd_path.display().to_string(), &erd_bytes, &certs, &preds)?;
    write_json(&out.join(format!("usefulness/{app}.json")), &useful)?;
    let m = &useful.output["metrics"];
    let _ = writeln!(
        log,
        "mode2     m2.erd.usefulness {:?} usefulness {:.3} ({} of {} backed, {} generated-only)",
        useful.verdict,
        m["usefulness"].as_f64().unwrap_or(0.0),
        m["backed"],
        m["total_elements"],
        m["generated_only"]
    );

    // 4. Pack members.
    let elements: BTreeMap<String, Value> = useful.output["elements"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["id"].as_str().map(|id| (id.to_string(), e.clone())))
        .collect();
    let claims: Vec<ClaimRef> = certs
        .iter()
        .map(|c| ClaimRef {
            id: c.item.certificate_id.clone(),
            certificate_sha256: c.item.certificate_sha256.clone(),
            verdict: format!("{:?}", c.item.verdict).to_lowercase(),
        })
        .collect();
    let binding = cap_binding(&docs.join("schemas"), &erd, &app)?;
    let probe_count = read_json(&docs.join("schemas/probes.catalog.json"))?["probeCount"]
        .as_u64()
        .unwrap_or(0);
    let note = inputs.join("sources/owner-note.md");
    write(&out.join("sources/owner-note.md"), &read(&note)?)?;
    let (items, derived) = sources_doc(&inputs, &out, &erd_path, &erd_bytes)?;
    let pack_graph = pack_graph(&erd, &erd_path, &erd_bytes, &elements, &useful, &binding, &items, probe_count, &claims);
    write_json(&out.join("graph.json"), &pack_graph)?;
    let graph_bytes = read(&out.join("graph.json"))?;
    let mut sources = pack_v2::source_header(&binding, &graph_bytes);
    let owner = items.iter().filter(|i| i["origin"] == "owner").count();
    sources.insert("originCounts".into(), json!({"owner": owner, "tracn": items.len() - owner}));
    sources.insert("items".into(), json!(items));
    sources.insert("derived".into(), json!(derived));
    sources.insert("derivedRule".into(), json!(DERIVED_RULE));
    write_json(&out.join("sources/source.json"), &Value::Object(sources))?;
    let mut rag = pack_v2::rag_header(&binding, &graph_bytes);
    for (k, v) in graph_rag(&elements, &certs).as_object().into_iter().flatten() {
        rag.insert(k.clone(), v.clone());
    }
    write_json(&out.join("graph-rag.json"), &Value::Object(rag))?;
    let lines = read_json(&inputs.join("letter.lines.json"))?;
    let letter = letter(&erd, &lines, &certs, &runs, &now)?;
    write(&out.join("letter.pdf"), &letter)?;
    let pc = pack_v2::seal(&out, &binding, &now, None)?;
    write_json(&out.join("CERTIFICATE.json"), &pc)?;
    let pc_sha = pc["certificateSha256"].as_str().unwrap_or("").to_string();
    let pc_saved_writes = pc["pcvcSavedWrites"].as_u64().unwrap_or(u64::MAX);

    // Tamper copy: one element without a certified certificate presented as a fact. It must
    // fail closed; a tamper copy equal to the real graph is an error, never a pass.
    let mut tamper = pack_graph.clone();
    let picked = tamper["nodes"]
        .as_array_mut()
        .and_then(|a| a.iter_mut().find(|n| n["status"] != "certified" && n["status"] != "simulated"))
        .map(|n| {
            n["status"] = json!("certified");
            n["fact"] = json!(true);
            n["trustState"] = json!("Saved");
            n["id"].as_str().unwrap_or("").to_string()
        })
        .ok_or("no element to tamper: every node is already backed")?;
    write_json(&out.join("tamper/graph.json"), &tamper)?;
    let _ = writeln!(log, "tamper    {picked} presented as fact in tamper/graph.json");
    // Root copies, as in an APPENDIX room folder (docs/graph.json, letter.pdf, CERTIFICATE.json).
    for f in ["graph.json", "letter.pdf", "CERTIFICATE.json"] {
        write(&docs.join(f), &read(&out.join(f))?)?;
    }

    // 5. Index + traces: one per verdict, then the printed figures' nodes.
    store::rebuild_index(&out)?;
    let mut trace = String::new();
    let mut ids: Vec<String> = Vec::new();
    for v in [CertVerdict::Certified, CertVerdict::Refuted, CertVerdict::Inconclusive] {
        if let Some(c) = certs.iter().find(|c| c.item.verdict == v) {
            ids.push(c.item.certificate_id.clone());
        }
    }
    ids.extend(["n.company", "n.hd.emp-2.common", "n.gap.g5-approval"].map(String::from));
    for id in &ids {
        let _ = writeln!(trace, "$ bin-concept-cap trace {id}");
        trace.push_str(&store::trace_as(&me(), &out, id).unwrap_or_else(|e| format!("error: {e}\n")));
        trace.push('\n');
    }
    write(&out.join("TRACE.txt"), trace.as_bytes())?;

    // 6. Build envelope: the measurable view container for this whole run.
    let checks = verify_pack(c);
    let ok = checks.is_ok();
    let mut env = Envelope::new(
        BUILD_CIRCUIT,
        VERSION,
        Mode::Mode1Feed,
        SchemaRef {
            id: "concept.build.input".into(),
            version: 1,
            fields: vec![
                FieldSpec::req("concept", T::String, ""),
                FieldSpec::req("intake_digest", T::String, ""),
                FieldSpec::req("erd_sha256", T::String, ""),
                FieldSpec::req("derived_sha256", T::String, ""),
            ],
            closed: true,
        },
        SchemaRef {
            id: "concept.build.output".into(),
            version: 1,
            fields: vec![
                FieldSpec::req("pack_certificate_sha256", T::String, ""),
                FieldSpec::req("members", T::Object, ""),
                FieldSpec::req("certificates", T::Integer, ""),
                FieldSpec::req("predictions", T::Integer, ""),
                FieldSpec::req("usefulness", T::Number, ""),
            ],
            closed: true,
        },
    );
    env.input = json!({"concept": CONCEPT, "intake_digest": run.input["intake_digest"], "erd_sha256": sha256_tag(&erd_bytes),
        "derived_sha256": sha256_tag(&read(&c.join(DERIVED))?)});
    env.output = json!({"pack_certificate_sha256": pc_sha, "members": pc["members"], "certificates": certs.len(), "predictions": preds.len(), "usefulness": m["usefulness"]});
    env.constraints = vec![
        ConstraintCheck {
            constraint_id: "C-PK1".into(),
            holds: ok,
            proof_status: ProofStatus::RuntimeChecked,
            detail: "pack certificate verifies, tamper/ fails closed, root copies equal out/".into(),
        },
        ConstraintCheck {
            constraint_id: "C-PK2".into(),
            holds: pc_saved_writes == 0,
            proof_status: ProofStatus::RuntimeChecked,
            detail: "pcvcSavedWrites is 0: no element without a certified certificate is marked as fact".into(),
        },
        ConstraintCheck {
            constraint_id: "C-PK3".into(),
            holds: true,
            proof_status: ProofStatus::RuntimeChecked,
            detail: "every FACTS figure in letter.pdf names its node's certified certificate (the build refuses otherwise)".into(),
        },
    ];
    env.verdict = if ok { Verdict::Pass } else { Verdict::Fail };
    env.guidance = Guidance {
        summary: format!("{CONCEPT}: {} certificates, {} predictions, usefulness {}", certs.len(), preds.len(), m["usefulness"]),
        next_actions: vec!["Run `opgrok-m4 verify concepts/bin-concept-cap --baseline <APPENDIX>` for the APPENDIX parity readiness report.".into()],
        read_first: vec!["concepts/bin-concept-cap/docs/schemas/BINARY.md".into()],
    };
    env.telemetry.run_id = format!("concept-cap-{}", pc_sha.get(7..19).unwrap_or(""));
    let env = env.seal().map_err(|e| e.to_string())?;
    write_json(&out.join(store::envelope_file(&env)), &env)?;
    let _ = writeln!(log, "pack      CERTIFICATE.json {} ({:?})", pc_sha, env.verdict);
    match checks {
        Ok(lines) => {
            for l in lines {
                let _ = writeln!(log, "          {l}");
            }
            Ok(log)
        }
        Err(e) => Err(format!("{log}{e}")),
    }
}

const DERIVED_RULE: &str = "items are sources: origin owner (the owner's bytes, no URL) or tracn (fetched by TRACN, URL required). Every Cap item is owner-origin (SYNTHETIC). derived lists what bin-concept-cap computed from them: the circuit table cap-ferrow-derived (re-derived every build, drift refused) and the circuit reports.";

/// The room binding for the Cap pack, read from the room graph header (`inputs/erd.graph.json`:
/// roomId, profileId, ccv, cutoff) and hashed over this concept's own schemas, as room-kernel
/// `GraphBinding` does.
fn cap_binding(schemas: &Path, erd: &Value, app: &str) -> Result<Binding, String> {
    let face = read_json(&schemas.join("packet-schema.json"))?;
    Ok(Binding {
        app_id: app.to_string(),
        slug: "cap".into(),
        room_id: erd["roomId"].as_str().ok_or("erd.graph.json has no roomId")?.into(),
        profile_id: erd["profileId"].as_str().ok_or("erd.graph.json has no profileId")?.into(),
        cutoff: erd["cutoff"].as_str().map(String::from),
        ccv: erd["ccv"].as_u64().unwrap_or(1),
        packet_schema_id: face["packetSchemaId"]
            .as_str()
            .ok_or("packet-schema.json has no packetSchemaId")?
            .into(),
        packet_schema_hash: pack_v2::canonical_hash_hex(&face),
        probes_catalog_hash: pack_v2::canonical_hash_hex(&read_json(&schemas.join("probes.catalog.json"))?),
        grammar_hash: pack_v2::canonical_hash_hex(&read_json(&schemas.join("graph.schema.json"))?),
    })
}

/// room-kernel `provenanceCounts`: sources by origin, and hidden checks (probes) by who found
/// them. bin-concept-cap resolves no probe, so every catalog probe counts as none.
fn provenance_counts(items: &[Value], probe_count: u64) -> Value {
    let owner = items.iter().filter(|i| i["origin"] == "owner").count();
    let tracn = items.iter().filter(|i| i["origin"] == "tracn").count();
    json!({"sources": {"owner": owner, "tracn": tracn}, "findings": {"owner": 0, "tracn": 0, "none": probe_count}})
}

/// The production contract fields for one element (same rule as bin-concept-desk; mapping in
/// docs/pcvc/PROVENANCE-REMAP.md). A proposal for the API to adopt.
fn contract_fields(status: &str, trust_state: &str) -> Value {
    let deterministic = status != "generated" && status != "none";
    let trust = match (status, trust_state) {
        ("refuted", _) => "disputed",
        ("inconclusive", _) => "open",
        (_, "Saved") => "supported",
        (_, "Needs evidence") => "disputed",
        _ => "open",
    };
    json!({
        "origin_kind": if deterministic { json!("first-party-attestation") } else { Value::Null },
        "trust_state": trust,
        "firstPartyAttestation": deterministic,
        "extraction": if deterministic { json!({"agent": NAME, "tool": "mode1.certify", "model": null}) } else { Value::Null },
        "privateInfluenced": true,
    })
}

#[allow(clippy::too_many_arguments)]
fn pack_graph(
    erd: &Value,
    erd_path: &Path,
    erd_bytes: &[u8],
    el: &BTreeMap<String, Value>,
    useful: &Envelope,
    binding: &Binding,
    items: &[Value],
    probe_count: u64,
    claims: &[ClaimRef],
) -> Value {
    let tag = |x: &Value| -> Value {
        let id = x["id"].as_str().unwrap_or("");
        let e = el.get(id).cloned().unwrap_or(json!({}));
        let status = e["status"].as_str().unwrap_or("none").to_string();
        let mut n = x.clone();
        n["status"] = json!(status);
        n["fact"] = json!(status == "certified" || status == "simulated");
        let trust_state = x["trust"].as_str().unwrap_or("Draft").to_string();
        n["trustState"] = json!(trust_state);
        n["contract"] = contract_fields(&status, &trust_state);
        n["certificates"] = json!(e["certificates"].as_array().map(|a| a.iter().map(|c| json!({"id": c["id"], "verdict": c["verdict"], "provenance": c["provenance"], "path": c["path"]})).collect::<Vec<_>>()).unwrap_or_default());
        n["predictions"] = json!([]);
        n
    };
    let nodes: Vec<Value> = erd["nodes"].as_array().into_iter().flatten().map(tag).collect();
    let edges: Vec<Value> = erd["edges"].as_array().into_iter().flatten().map(tag).collect();
    let mut doc = pack_v2::graph_header(binding);
    let rest = json!({
        "synthetic": true,
        "asOf": erd["asOf"],
        "pcvc": {"coverage": erd["pcvc"]["coverage"], "savedWrites": erd["pcvc"]["savedWrites"].as_u64().unwrap_or(0)},
        "provenance": provenance_counts(items, probe_count),
        "nodes": nodes, "edges": edges,
        "events": erd["events"],
        "lineup": erd["lineup"], "forbidden": erd["forbidden"],
        "conceptId": CONCEPT,
        "binary": me(),
        "claimCertificates": claims,
        "erdSource": erd_path.display().to_string(),
        "erdSha256": sha256_tag(erd_bytes),
        "baselineReference": "APPENDIX/cap (read-only reference; Cap's room graph is authored by inputs/make_inputs.py over the SYNTHETIC Ferrow fixture)",
        "usefulness": useful.output["metrics"],
        "rule": "fact is true only for status certified (a verified, current-graph Mode 1 certificate). trustState is the room's trust (Saved | Draft | Needs evidence | Absence). p.value is the one figure the letter prints for a node and p.lockId names the claim whose certificate certifies it. contract carries the production fields (origin_kind, trust_state, firstPartyAttestation, extraction, privateInfluenced); see docs/pcvc/PROVENANCE-REMAP.md.",
    });
    for (k, v) in rest.as_object().into_iter().flatten() {
        doc.insert(k.clone(), v.clone());
    }
    Value::Object(doc)
}

/// The pack's sources: owner uploads (SYNTHETIC, no URL), the owner note and the room graph;
/// `derived` lists what this binary computed (the pinned circuit table and the circuit reports).
fn sources_doc(
    inputs: &Path,
    out: &Path,
    erd_path: &Path,
    erd_bytes: &[u8],
) -> Result<(Vec<Value>, Vec<Value>), String> {
    let feeds = read_json(&inputs.join("feeds.json"))?;
    let mut items = Vec::new();
    let mut derived = Vec::new();
    for f in feeds["feeds"].as_array().into_iter().flatten() {
        let uri = f["uri"].as_str().unwrap_or("");
        let bytes = read(&inputs.join(uri))?;
        let name = Path::new(uri).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let preview = format!("SYNTHETIC. {}", f["description"].as_str().unwrap_or(""));
        if f["id"] == DERIVED_FEED {
            write(&out.join("sources/derived").join(&name), &bytes)?;
            derived.push(json!({"id": f["id"], "filename": format!("derived/{name}"), "mime": "text/csv", "sha256": sha256_tag(&bytes), "size": bytes.len(),
                "derivedFrom": ["cap-ferrow-q3 fixture", "ev.exercise-notice-g2 (q7 supersede)"], "by": "bin-concept-cap derive (Mode 2 circuits; re-derived every build, drift refused)",
                "pinnedBy": "inputs/feeds.json", "preview": preview}));
            continue;
        }
        write(&out.join("sources").join(&name), &bytes)?;
        items.push(json!({"id": f["id"], "filename": name, "mime": "text/csv", "sha256": sha256_tag(&bytes), "size": bytes.len(),
            "origin": "owner", "url": null, "observedOn": f["as_of"], "pinnedBy": "inputs/feeds.json", "preview": preview}));
    }
    let b = read(&out.join("sources/owner-note.md"))?;
    items.push(json!({"id": "owner-note", "filename": "owner-note.md", "mime": "text/markdown", "sha256": sha256_tag(&b), "size": b.len(),
        "origin": "owner", "url": null, "preview": "SYNTHETIC. The owner's answers (q7 supersede, q8 scenario left Draft) and how they enter the room."}));
    items.push(json!({"id": "erd", "filename": erd_path.file_name().map(|n| n.to_string_lossy().to_string()), "mime": "application/json",
        "sha256": sha256_tag(erd_bytes), "size": erd_bytes.len(), "origin": "owner", "url": null,
        "preview": "SYNTHETIC. The room graph the claims are about (authored by inputs/make_inputs.py)."}));
    for run in derive::RUNS {
        let p = format!("circuits/ferrow-q3.{run}.json");
        let b = read(&out.join(&p))?;
        derived.push(json!({"id": p, "filename": p, "mime": "application/json", "sha256": sha256_tag(&b), "size": b.len(),
            "derivedFrom": ["cap-ferrow-q3 fixture"], "by": "bin-concept-cap circuits (Mode 2)",
            "preview": format!("Every Cap circuit report for the {run} run.")}));
    }
    Ok((items, derived))
}

fn graph_rag(el: &BTreeMap<String, Value>, certs: &[usefulness::Loaded<Certificate>]) -> Value {
    let mut chunks = Vec::new();
    for (id, e) in el {
        for c in e["certificates"].as_array().into_iter().flatten() {
            let full = certs.iter().find(|x| x.item.certificate_id == c["id"].as_str().unwrap_or(""));
            chunks.push(json!({"id": format!("chunk.{}.{}", c["id"].as_str().unwrap_or(""), id), "elementId": id, "kind": "certificate",
                "certificateId": c["id"], "verdict": c["verdict"], "provenance": c["provenance"],
                "sourceId": full.map(|f| f.item.source.id.clone()), "origin": full.map(|f| if f.item.source.kind == "dataset" { "owner" } else { "system" }),
                "text": c["claim"]}));
        }
        if e["status"] == "none" {
            chunks.push(json!({"id": format!("chunk.gap.{id}"), "elementId": id, "kind": "uncovered", "origin": null, "text": format!("{id} has no certificate.")}));
        }
    }
    let mut stats = BTreeMap::new();
    for c in &chunks {
        *stats.entry(c["kind"].as_str().unwrap_or("").to_string()).or_insert(0) += 1;
    }
    json!({"conceptId": CONCEPT, "chunks": chunks, "stats": stats,
        "limitations": ["SYNTHETIC. Private, room-scoped graph. Not accepted TRACN Context Map state, Trust, or Output."]})
}

fn verdict_str(v: CertVerdict) -> String {
    format!("{v:?}").to_lowercase()
}
fn prov_str(c: &Certificate) -> String {
    serde_json::to_value(&c.provenance).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
}
fn cert_tag(c: &Certificate) -> String {
    format!("[{} {} {}]", c.certificate_id, verdict_str(c.verdict), prov_str(c))
}
fn observed(c: &Certificate) -> String {
    match &c.result["observed"] {
        Value::String(s) => s.clone(),
        Value::Null => "no matching row".into(),
        v => v.to_string(),
    }
}

/// The letter: the pre-render lines (`inputs/letter.lines.json`, which the S0 suite checks) with
/// each `[[node]]` marker replaced by the certificate of the claim the node's `p.lockId` names.
/// A FACTS figure whose certificate is not certified stops the build.
fn letter(
    erd: &Value,
    lines: &Value,
    certs: &[usefulness::Loaded<Certificate>],
    runs: &[(&'static str, Vec<circuits::Report>)],
    now: &str,
) -> Result<Vec<u8>, String> {
    let nodes: BTreeMap<&str, &Value> = erd["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n["id"].as_str().map(|id| (id, n)))
        .collect();
    let by_claim: BTreeMap<&str, &Certificate> = certs.iter().map(|c| (c.item.claim.claim_id.as_str(), &c.item)).collect();
    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut errs = Vec::new();
    let mut render = |text: &str, strict: bool, used: &mut BTreeSet<String>| -> String {
        let mut o = String::new();
        let mut rest = text;
        while let Some(i) = rest.find("[[") {
            o.push_str(&rest[..i]);
            let after = &rest[i + 2..];
            let j = after.find("]]").unwrap_or(after.len());
            let id = &after[..j];
            let lock = nodes.get(id).and_then(|n| n["p"]["lockId"].as_str());
            match lock.and_then(|l| by_claim.get(l)) {
                Some(c) => {
                    if strict && c.verdict != CertVerdict::Certified {
                        errs.push(format!("FACTS figure {id}: {} is {}", c.certificate_id, verdict_str(c.verdict)));
                    }
                    used.insert(c.certificate_id.clone());
                    o.push_str(&cert_tag(c));
                }
                None => {
                    if strict {
                        errs.push(format!("FACTS figure {id} has no certificate (lockId {lock:?})"));
                    }
                    let n = nodes.get(id);
                    o.push_str(&format!("[{} {}]", id, n.and_then(|n| n["trust"].as_str()).unwrap_or("not in graph")));
                }
            }
            rest = after.get(j + 2..).unwrap_or("");
        }
        o.push_str(rest);
        o
    };
    let sec = |name: &str| -> Vec<&str> {
        lines["lines"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|l| l["section"] == name)
            .filter_map(|l| l["text"].as_str())
            .collect()
    };
    let b = me();
    let mut d = Doc::new();
    d.line(Style::Title, "Ferrow Systems Inc. - cap table (SYNTHETIC)");
    for t in sec("head") {
        d.line(Style::Text, &render(t, false, &mut used));
    }
    d.line(Style::Small, &format!("Room {}   cutoff {}   packed {now}   by {} {} commit {}", erd["roomId"].as_str().unwrap_or(""), erd["cutoff"].as_str().unwrap_or(""), b.name, b.version, b.git_commit));
    d.rule();
    d.line(Style::Heading, "OWNERSHIP PER HOLDING - fully diluted, computed (never typed); each figure names its certified certificate");
    for t in sec("ownership") {
        d.line(Style::Text, &format!(" {}", render(t, true, &mut used)));
    }
    d.blank();
    d.line(Style::Heading, "PREFERENCE STACK - rank, class and amount from the charter, SAFE and note extracts only");
    for t in sec("prefstack") {
        d.line(Style::Text, &format!(" {}", render(t, true, &mut used)));
    }
    d.line(Style::Small, "  A class whose preference page is missing is listed under NEEDS EVIDENCE, never ranked by guess. Payouts are app 32 Waterfall's job.");
    d.blank();
    d.line(Style::Heading, "OTHER FACTS - every figure names the certified Mode 1 certificate that holds it");
    for t in sec("facts") {
        d.line(Style::Text, &format!(" {}", render(t, true, &mut used)));
    }
    d.blank();
    d.line(Style::Heading, "CONTRADICTIONS - an uploaded figure disagrees; the refuted check shows what was read");
    for t in sec("contradictions") {
        d.line(Style::Text, &format!("  {}", render(t, false, &mut used)));
    }
    for c in certs.iter().map(|c| &c.item).filter(|c| c.verdict == CertVerdict::Refuted) {
        used.insert(c.certificate_id.clone());
        d.line(Style::Text, &format!("  - {} {}: read {}", c.claim.text, cert_tag(c), observed(c)));
    }
    d.blank();
    d.line(Style::Heading, "NEEDS EVIDENCE / ABSENCE - not answered by the upload");
    for t in sec("absence") {
        d.line(Style::Text, &format!("  {}", render(t, false, &mut used)));
    }
    for c in certs.iter().map(|c| &c.item).filter(|c| c.verdict == CertVerdict::Inconclusive) {
        used.insert(c.certificate_id.clone());
        d.line(Style::Text, &format!("  - {} {}: {}", c.claim.text, cert_tag(c), observed(c)));
    }
    d.blank();
    d.line(Style::Heading, "RECONCILIATION");
    for t in sec("reconcile") {
        d.line(Style::Text, &format!("  {}", render(t, false, &mut used)));
    }
    d.blank();
    d.line(Style::Heading, "OTHER CERTIFIED CHECKS");
    for c in certs.iter().map(|c| &c.item).filter(|c| c.verdict == CertVerdict::Certified && !used.contains(&c.certificate_id)) {
        d.line(Style::Small, &format!("  - {} {}", c.claim.text, cert_tag(c)));
    }
    d.blank();
    d.line(Style::Heading, "FLAGS - circuit findings after the owner's q7 answer");
    if let Some((_, reports)) = runs.iter().find(|(r, _)| *r == "after-q7") {
        for r in reports {
            for f in r.failing() {
                d.line(Style::Small, &format!("  - {} {}: {} ({:?})", r.circuit, f.subject, f.code, f.verdict));
            }
        }
    }
    d.blank();
    d.line(Style::Heading, "SCENARIO");
    d.line(Style::Text, "  The Series A conversion scenario is Draft: the owner has not locked it (q8). No SAFE or note is shown as converted.");
    d.rule();
    d.line(Style::Warn, "SYNTHETIC DATA. Cap reports what the owner's documents show and where they disagree. It gives no legal or valuation opinion; the owner locks.");
    if !errs.is_empty() {
        return Err(format!("letter refused: {}", errs.join("; ")));
    }
    Ok(d.render("bin-concept-cap - Ferrow cap table (SYNTHETIC)"))
}

fn verify_pack(c: &Path) -> Result<Vec<String>, String> {
    let docs = c.join("docs");
    let out = docs.join("out");
    let mut lines = Vec::new();
    let mut errs = Vec::new();
    let summary = match pack_v2::verify_concept_pack(&out) {
        Ok(s) => {
            if s.spec_version != pack_v2::SPEC_VERSION {
                errs.push(format!("CERTIFICATE.json is spec v{}; Cap seals spec v2", s.spec_version));
            }
            lines.push(format!(
                "pack verifies (room-kernel spec v2 port): {} members, pcvcSavedWrites {}, {}",
                s.members, s.pcvc_saved_writes, s.certificate_sha256
            ));
            lines.push("tamper/ fails closed (member hash mismatch)".into());
            Some(s)
        }
        Err(e) => {
            errs.push(format!("pack does not verify: {}", e.join("; ")));
            None
        }
    };
    for f in ["graph.json", "letter.pdf", "CERTIFICATE.json"] {
        if read(&docs.join(f))? != read(&out.join(f))? {
            errs.push(format!("docs/{f} differs from docs/out/{f}"));
        }
    }
    let src = read_json(&out.join("sources/source.json"))?;
    for it in src["derived"].as_array().into_iter().flatten() {
        let f = it["filename"].as_str().unwrap_or("");
        let p = if f.starts_with("circuits/") { out.join(f) } else { out.join("sources").join(f) };
        if it["sha256"].as_str() != Some(sha256_tag(&read(&p)?).as_str()) {
            errs.push(format!("{f} differs from its sha256 in sources/source.json"));
        }
    }
    let claims = summary.map(|s| s.claim_certificates).unwrap_or_default();
    for cr in &claims {
        let p = out.join("certificates").join(format!("{}.json", cr.id));
        let cert: Certificate = serde_json::from_value(read_json(&p)?).map_err(|e| e.to_string())?;
        if let Err(e) = cert.verify() {
            errs.push(format!("{}: {e}", cr.id));
        } else if cert.certificate_sha256 != cr.certificate_sha256 {
            errs.push(format!("{}: sha differs from the pack record", cr.id));
        }
    }
    if claims.is_empty() {
        errs.push("graph.json names no claim certificates".into());
    }
    lines.push(format!("{} claim certificate(s) verify and match graph.json claimCertificates; derived files match sources/source.json", claims.len()));
    if errs.is_empty() {
        Ok(lines)
    } else {
        Err(format!("VERIFY FAIL: {}", errs.join("; ")))
    }
}
