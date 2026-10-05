//! `bin-concept-desk` — the desk app as a predictable, measurable Mode 1 binary.
//!
//! ```text
//! bin-concept-desk build   [--concept concepts/bin-concept-desk] [--now RFC3339]
//! bin-concept-desk certify --intake I --manifest M --store S [--now T]   (reproduce one run)
//! bin-concept-desk trace   <cert-id | pred-id | erd-id> [--concept DIR]
//! bin-concept-desk verify-pack [--concept DIR]
//! ```
//!
//! `build` is the whole concept loop, all local and deterministic:
//! intake digest -> pinned dataset / Mode 2 compute -> claim certificates (this binary
//! is the named producer) -> ERD usefulness (Mode 2) -> sealed concept pack in
//! `docs/out/` with the same members as an APPENDIX room pack (graph.json,
//! graph-rag.json, letter.pdf, sources/source.json, CERTIFICATE.json, tamper/).
//! Mode 3 predictions are read from `docs/out/predictions/` if `opgrok-m3` wrote any;
//! they are shown as generated and never become facts.

mod pdf;

use clap::{Parser, Subcommand};
use opgrok_circuit_artifact::cert::{BinaryInfo, CertVerdict, Certificate, Prediction};
use opgrok_circuit_artifact::pack::{ClaimRef, PackCertificate};
use opgrok_circuit_artifact::{
    sha256_tag, ConstraintCheck, Envelope, FieldSpec, FieldType as T, Guidance, Mode, ProofStatus,
    SchemaRef, Verdict,
};
use opgrok_mode1_feeds::store;
use opgrok_mode2_runtime::usefulness::{self, load_dir};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const CONCEPT: &str = "bin-concept-desk";
const NAME: &str = "bin-concept-desk";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const BUILD_CIRCUIT: &str = "concept.desk.build";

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
    name = "bin-concept-desk",
    version,
    about = "bin-concept-desk: intake -> certificates -> sealed concept pack (Mode 1)"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run the full concept loop into <concept>/docs/out
    Build {
        #[arg(long)]
        concept: Option<PathBuf>,
        #[arg(long)]
        now: Option<String>,
    },
    /// One Mode 1 certify run (the command a trace's `reproduce` line names)
    Certify {
        #[arg(long)]
        intake: PathBuf,
        #[arg(long)]
        manifest: PathBuf,
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        now: Option<String>,
    },
    /// Explain which binary produced a fact or prediction, and how
    Trace {
        id: String,
        #[arg(long)]
        concept: Option<PathBuf>,
    },
    /// Verify docs/out/CERTIFICATE.json, that tamper/ fails closed, and the root copies
    VerifyPack {
        #[arg(long)]
        concept: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    let r = match Cli::parse().cmd {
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
            let _ = writeln!(
                o,
                "run {} {:?} {}",
                env.circuit_id, env.verdict, env.content_hash
            );
            o
        }),
        Cmd::Trace { id, concept } => store::trace_as(
            &me(),
            &concept.unwrap_or_else(default_concept).join("docs/out"),
            &id,
        ),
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

fn build(c: &Path, now: Option<String>) -> Result<String, String> {
    let inputs = c.join("inputs");
    let docs = c.join("docs");
    let out = docs.join("out");
    let now = now.unwrap_or_else(opgrok_circuit_artifact::cert::now_rfc3339);
    let mut log = String::new();

    // 1. Mode 1: intake digest -> certificates named after this binary.
    let (run, certs_issued) = store::certify_as(
        me(),
        &inputs.join("intake.json"),
        &inputs.join("feeds.json"),
        &out,
        Some(now.clone()),
    )?;
    let _ = writeln!(
        log,
        "certify   {} {:?} -> {} certificate(s)",
        run.circuit_id,
        run.verdict,
        certs_issued.len()
    );

    // 2. Mode 2: deterministic graph check of the ERD (also recorded as a run).
    let erd_path = inputs.join("erd.graph.json");
    let erd_bytes = read(&erd_path)?;
    let erd: Value = serde_json::from_slice(&erd_bytes).map_err(|e| format!("erd json: {e}"))?;
    let app = erd
        .get("appId")
        .or_else(|| erd.get("app"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let gv =
        opgrok_mode2_runtime::graph::validate(&erd_path.display().to_string(), &erd_bytes, &[])?;
    write_json(&out.join("runs/m2.graph.validate.erd.json"), &gv)?;
    let _ = writeln!(
        log,
        "mode2     m2.graph.validate {:?} {}",
        gv.verdict, gv.content_hash
    );

    // 3. Mode 2: usefulness over every certificate and prediction in the store.
    let certs = load_dir::<Certificate>(&out, "certificates")?;
    let preds = load_dir::<Prediction>(&out, "predictions")?;
    let useful = usefulness::evaluate(&erd_path.display().to_string(), &erd_bytes, &certs, &preds)?;
    let ufile = format!("usefulness/{app}.json");
    write_json(&out.join(&ufile), &useful)?;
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
    let pack_graph = pack_graph(&erd, &erd_path, &erd_bytes, &elements, &useful, &app);
    write_json(&out.join("graph.json"), &pack_graph)?;
    let sources = sources_doc(&inputs, &out, &erd_path, &erd_bytes, &app)?;
    write_json(&out.join("sources/source.json"), &sources)?;
    write_json(
        &out.join("graph-rag.json"),
        &graph_rag(&elements, &certs, &preds, &app),
    )?;
    let letter = letter_lines(&app, &erd_bytes, &elements, &useful, &now);
    write(
        &out.join("letter.pdf"),
        &pdf::render("bin-concept-desk concept note", &letter),
    )?;

    let claims: Vec<ClaimRef> = certs
        .iter()
        .map(|c| ClaimRef {
            id: c.item.certificate_id.clone(),
            certificate_sha256: c.item.certificate_sha256.clone(),
            verdict: format!("{:?}", c.item.verdict).to_lowercase(),
        })
        .collect();
    let pc = PackCertificate::seal(&out, &app, CONCEPT, &now, me(), claims)?;
    write_json(&out.join("CERTIFICATE.json"), &pc)?;

    // Tamper copy: one generated-only element presented as a fact (or, when every
    // generated element is now backed, one refuted/inconclusive/unbacked element). Must
    // fail closed; a tamper copy equal to the real graph is an error, never a pass.
    let mut tamper = pack_graph.clone();
    let pick = |want: &dyn Fn(&Value) -> bool, g: &mut Value| -> bool {
        if let Some(n) = g["nodes"]
            .as_array_mut()
            .and_then(|a| a.iter_mut().find(|n| want(n)))
        {
            n["status"] = json!("certified");
            n["fact"] = json!(true);
            true
        } else {
            false
        }
    };
    if !pick(&|n| n["status"] == "generated", &mut tamper)
        && !pick(
            &|n| n["status"] != "certified" && n["status"] != "simulated",
            &mut tamper,
        )
    {
        return Err("no element to tamper: every node is already backed".into());
    }
    write_json(&out.join("tamper/graph.json"), &tamper)?;
    // Root copies, as in an APPENDIX room folder (docs/graph.json, letter.pdf, CERTIFICATE.json).
    for f in ["graph.json", "letter.pdf", "CERTIFICATE.json"] {
        write(&docs.join(f), &read(&out.join(f))?)?;
    }

    // 5. Index + traces.
    store::rebuild_index(&out)?;
    let mut trace = String::new();
    let mut ids: Vec<String> = Vec::new();
    for v in [
        CertVerdict::Certified,
        CertVerdict::Refuted,
        CertVerdict::Inconclusive,
    ] {
        if let Some(c) = certs.iter().find(|c| c.item.verdict == v) {
            ids.push(c.item.certificate_id.clone());
        }
    }
    ids.extend(["n.measure".to_string(), "n.gap".to_string()]);
    ids.extend(preds.iter().map(|p| p.item.prediction_id.clone()));
    for id in &ids {
        if id.starts_with("pred-") {
            let _ = writeln!(trace, "$ bin-concept-desk trace {id}   # a GENERATED prediction (uncertified), never a fact");
        } else {
            let _ = writeln!(trace, "$ bin-concept-desk trace {id}");
        }
        trace.push_str(
            &store::trace_as(&me(), &out, id).unwrap_or_else(|e| format!("error: {e}\n")),
        );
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
    env.input = json!({"concept": CONCEPT, "intake_digest": run.input["intake_digest"], "erd_sha256": sha256_tag(&erd_bytes)});
    env.output = json!({"pack_certificate_sha256": pc.certificate_sha256, "members": pc.members, "certificates": certs.len(), "predictions": preds.len(), "usefulness": m["usefulness"]});
    env.constraints = vec![
        ConstraintCheck {
            constraint_id: "C-PK1".into(),
            holds: ok,
            proof_status: ProofStatus::RuntimeChecked,
            detail: "pack certificate verifies, tamper/ fails closed, root copies equal out/"
                .into(),
        },
        ConstraintCheck {
            constraint_id: "C-PK2".into(),
            holds: pc.generated_saved_writes == 0,
            proof_status: ProofStatus::RuntimeChecked,
            detail: "no generated-only element is marked as fact".into(),
        },
    ];
    env.verdict = if ok { Verdict::Pass } else { Verdict::Fail };
    env.guidance = Guidance {
        summary: format!("{CONCEPT}: {} certificates, {} predictions, usefulness {}", certs.len(), preds.len(), m["usefulness"]),
        next_actions: vec!["Run `opgrok-m4 verify concepts/bin-concept-desk --baseline <APPENDIX>` for the APPENDIX parity readiness report.".into()],
        read_first: vec!["concepts/bin-concept-desk/docs/schemas/BINARY.md".into()],
    };
    env.telemetry.run_id = format!("concept-desk-{}", &pc.certificate_sha256[7..19]);
    let env = env.seal().map_err(|e| e.to_string())?;
    write_json(&out.join(store::envelope_file(&env)), &env)?;
    let _ = writeln!(
        log,
        "pack      CERTIFICATE.json {} ({:?})",
        pc.certificate_sha256, env.verdict
    );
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

fn pack_graph(
    erd: &Value,
    erd_path: &Path,
    erd_bytes: &[u8],
    el: &BTreeMap<String, Value>,
    useful: &Envelope,
    app: &str,
) -> Value {
    let tag = |x: &Value| -> Value {
        let id = x["id"].as_str().unwrap_or("");
        let e = el.get(id).cloned().unwrap_or(json!({}));
        let status = e["status"].as_str().unwrap_or("none").to_string();
        let mut n = x.clone();
        n["status"] = json!(status);
        n["fact"] = json!(status == "certified" || status == "simulated");
        n["certificates"] = json!(e["certificates"].as_array().map(|a| a.iter().map(|c| json!({"id": c["id"], "verdict": c["verdict"], "provenance": c["provenance"], "path": c["path"]})).collect::<Vec<_>>()).unwrap_or_default());
        n["predictions"] = json!(e["predictions"]
            .as_array()
            .map(|a| a
                .iter()
                .map(|p| json!({"id": p["id"], "status": p["status"], "path": p["path"]}))
                .collect::<Vec<_>>())
            .unwrap_or_default());
        n
    };
    let nodes: Vec<Value> = erd["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(tag)
        .collect();
    let edges: Vec<Value> = erd["edges"]
        .as_array()
        .into_iter()
        .flatten()
        .map(tag)
        .collect();
    json!({
        "kind": "supergrok-tracn.concept-graph.v1",
        "appId": app,
        "conceptId": CONCEPT,
        "erdSource": erd_path.display().to_string(),
        "erdSha256": sha256_tag(erd_bytes),
        "baselineReference": "APPENDIX/desk/docs/graph.json (read-only; copied once into inputs/erd.graph.json)",
        "nodes": nodes,
        "edges": edges,
        "lineup": erd["lineup"],
        "forbidden": erd["forbidden"],
        "usefulness": useful.output["metrics"],
        "rule": "fact is true only for status certified or simulated (a verified, current-graph Mode 1 certificate). generated is never a fact.",
    })
}

fn sources_doc(
    inputs: &Path,
    out: &Path,
    erd_path: &Path,
    erd_bytes: &[u8],
    app: &str,
) -> Result<Value, String> {
    let feeds = read_json(&inputs.join("feeds.json"))?;
    let mut items = Vec::new();
    for f in feeds["feeds"].as_array().into_iter().flatten() {
        let uri = f["uri"].as_str().unwrap_or("");
        let bytes = read(&inputs.join(uri))?;
        let name = Path::new(uri)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        write(&out.join("sources").join(&name), &bytes)?;
        items.push(json!({"id": f["id"], "filename": name, "mime": "text/csv", "sha256": sha256_tag(&bytes), "size": bytes.len(),
            "origin": "owner", "url": null, "observedOn": f["as_of"], "pinnedBy": "inputs/feeds.json",
            "preview": "Synthetic fixture dataset. Local bytes, no URL: origin owner in the room vocabulary."}));
    }
    let note = out.join("sources/owner-note.md");
    if let Ok(b) = std::fs::read(&note) {
        items.push(json!({"id": "owner-note", "filename": "owner-note.md", "mime": "text/markdown", "sha256": sha256_tag(&b), "size": b.len(),
            "origin": "owner", "url": null, "preview": "The owner's answerable notes (route d). Typed by a person or an MCP client acting for them."}));
    }
    items.push(json!({"id": "erd", "filename": erd_path.file_name().map(|n| n.to_string_lossy().to_string()), "mime": "application/json",
        "sha256": sha256_tag(erd_bytes), "size": erd_bytes.len(), "origin": "owner", "url": null,
        "preview": "The ERD the claims are about; byte copy of the APPENDIX desk fixture graph (read-only reference)."}));
    let owner = items.iter().filter(|i| i["origin"] == "owner").count();
    Ok(
        json!({"appId": app, "conceptId": CONCEPT, "items": items, "originCounts": {"owner": owner, "tracn": items.len() - owner}}),
    )
}

fn graph_rag(
    el: &BTreeMap<String, Value>,
    certs: &[usefulness::Loaded<Certificate>],
    preds: &[usefulness::Loaded<Prediction>],
    app: &str,
) -> Value {
    let mut chunks = Vec::new();
    for (id, e) in el {
        for c in e["certificates"].as_array().into_iter().flatten() {
            let full = certs
                .iter()
                .find(|x| x.item.certificate_id == c["id"].as_str().unwrap_or(""));
            chunks.push(json!({"id": format!("chunk.{}.{}", c["id"].as_str().unwrap_or(""), id), "elementId": id, "kind": "certificate",
                "certificateId": c["id"], "verdict": c["verdict"], "provenance": c["provenance"],
                "sourceId": full.map(|f| f.item.source.id.clone()), "origin": full.map(|f| if f.item.source.kind == "dataset" { "owner" } else { "system" }),
                "text": c["claim"]}));
        }
        for p in e["predictions"].as_array().into_iter().flatten() {
            let full = preds
                .iter()
                .find(|x| x.item.prediction_id == p["id"].as_str().unwrap_or(""));
            chunks.push(json!({"id": format!("chunk.{}.{}", p["id"].as_str().unwrap_or(""), id), "elementId": id, "kind": "prediction",
                "predictionId": p["id"], "status": "uncertified", "provenance": "generated", "origin": "generated",
                "text": format!("GENERATED (not a fact): {}", full.map(|f| f.item.question.as_str()).unwrap_or(""))}));
        }
        if e["status"] == "none" {
            chunks.push(json!({"id": format!("chunk.gap.{id}"), "elementId": id, "kind": "uncovered", "origin": null, "text": format!("{id} has no certificate and no prediction.")}));
        }
    }
    let mut stats = BTreeMap::new();
    for c in &chunks {
        *stats
            .entry(c["kind"].as_str().unwrap_or("").to_string())
            .or_insert(0) += 1;
    }
    json!({"kind": "supergrok-tracn.concept-graph-rag.v1", "appId": app, "conceptId": CONCEPT, "chunks": chunks, "stats": stats})
}

fn letter_lines(
    app: &str,
    erd_bytes: &[u8],
    el: &BTreeMap<String, Value>,
    useful: &Envelope,
    now: &str,
) -> Vec<String> {
    let b = me();
    let m = &useful.output["metrics"];
    let mut l = vec![
        "bin-concept-desk - concept note".to_string(),
        format!("App {app}   ERD {}", sha256_tag(erd_bytes)),
        format!(
            "Packed {now}   by {} {} commit {}",
            b.name, b.version, b.git_commit
        ),
        String::new(),
    ];
    let section = |l: &mut Vec<String>, title: &str, statuses: &[&str], fact: bool| {
        l.push(title.to_string());
        let mut any = false;
        for (id, e) in el {
            if !statuses.contains(&e["status"].as_str().unwrap_or("")) {
                continue;
            }
            any = true;
            if e["status"] == "generated" || e["status"] == "none" {
                let p: Vec<String> = e["predictions"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|p| p["id"].as_str().map(String::from))
                    .collect();
                l.push(format!(
                    "  - {id}: {}",
                    if p.is_empty() {
                        "no certificate, no prediction".into()
                    } else {
                        format!("predicted by {} (uncertified)", p.join(", "))
                    }
                ));
            } else {
                for c in e["certificates"].as_array().into_iter().flatten() {
                    if fact && c["verdict"] != "certified" {
                        continue;
                    }
                    l.push(format!(
                        "  - {id}: {} [{} {} {}]",
                        c["claim"].as_str().unwrap_or(""),
                        c["id"].as_str().unwrap_or(""),
                        c["verdict"].as_str().unwrap_or(""),
                        c["provenance"].as_str().unwrap_or("")
                    ));
                }
            }
        }
        if !any {
            l.push("  (none)".into());
        }
        l.push(String::new());
    };
    section(
        &mut l,
        "FACTS - backed by a verified Mode 1 certificate (certified or simulated)",
        &["certified", "simulated"],
        true,
    );
    section(
        &mut l,
        "REFUTED - a certificate says the claim is false",
        &["refuted"],
        false,
    );
    section(
        &mut l,
        "INCONCLUSIVE - a certificate could not decide",
        &["inconclusive"],
        false,
    );
    section(
        &mut l,
        "GENERATED - Mode 3 predictions, NOT facts",
        &["generated"],
        false,
    );
    section(&mut l, "UNCOVERED", &["none"], false);
    l.push(format!(
        "Usefulness {} of {} elements backed = {:.1}%   backed vs generated {:.1}%",
        m["backed"],
        m["total_elements"],
        100.0 * m["usefulness"].as_f64().unwrap_or(0.0),
        100.0 * m["backed_vs_generated"].as_f64().unwrap_or(0.0)
    ));
    l.push("A refuted or inconclusive element is a reason to ask the owner, not an answer. The owner locks.".into());
    l
}

fn verify_pack(c: &Path) -> Result<Vec<String>, String> {
    let docs = c.join("docs");
    let out = docs.join("out");
    let pc: PackCertificate = serde_json::from_value(read_json(&out.join("CERTIFICATE.json"))?)
        .map_err(|e| format!("CERTIFICATE.json: {e}"))?;
    let mut lines = Vec::new();
    let mut errs = Vec::new();
    match pc.verify(&out) {
        Ok(()) => lines.push(format!(
            "pack verifies: {} members, {}",
            pc.members.len(),
            pc.certificate_sha256
        )),
        Err(e) => errs.push(format!("pack does not verify: {}", e.join("; "))),
    }
    let mut ov = BTreeMap::new();
    ov.insert("graph.json".to_string(), out.join("tamper/graph.json"));
    match pc.verify_with(&out, &ov) {
        Ok(()) => errs.push("tamper/graph.json VERIFIED — it must fail closed".into()),
        Err(e) => lines.push(format!(
            "tamper/graph.json fails closed ({} reason(s))",
            e.len()
        )),
    }
    for f in ["graph.json", "letter.pdf", "CERTIFICATE.json"] {
        if read(&docs.join(f))? != read(&out.join(f))? {
            errs.push(format!("docs/{f} differs from docs/out/{f}"));
        }
    }
    for cr in &pc.claim_certificates {
        let p = out.join("certificates").join(format!("{}.json", cr.id));
        let cert: Certificate =
            serde_json::from_value(read_json(&p)?).map_err(|e| e.to_string())?;
        if let Err(e) = cert.verify() {
            errs.push(format!("{}: {e}", cr.id));
        } else if cert.certificate_sha256 != cr.certificate_sha256 {
            errs.push(format!("{}: sha differs from the pack record", cr.id));
        }
    }
    lines.push(format!(
        "{} claim certificate(s) verify and match the pack record",
        pc.claim_certificates.len()
    ));
    if errs.is_empty() {
        Ok(lines)
    } else {
        Err(format!("VERIFY FAIL: {}", errs.join("; ")))
    }
}
