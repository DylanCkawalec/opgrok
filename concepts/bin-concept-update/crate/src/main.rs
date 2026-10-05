//! `bin-concept-update` — app 7, Update, as a predictable, measurable Mode 1 binary.
//!
//! ```text
//! bin-concept-update build    [--concept DIR] [--now RFC3339]     the whole loop into docs/out
//! bin-concept-update derive   [--scenario DIR] [--write]          Mode 2 derived table (drift check)
//! bin-concept-update compile  --scenario DIR --store DIR [--now]  one scenario -> packet or STOP
//! bin-concept-update smoke    [--concept DIR] [--now]             happy, contradiction, unacked, gap
//! bin-concept-update certify  --intake I --manifest M --store S   reproduce one Mode 1 run
//! bin-concept-update trace    <cert-id | pred-id | erd-id>
//! bin-concept-update verify-pack [--concept DIR]
//! ```
//!
//! `build`: Mode 2 circuits (opgrok-concept-update-kpi) re-derive the KPI table from the
//! pinned ledger and refuse drift -> Mode 1 certificates named after this binary ->
//! trust projection and readiness gate -> sealed update packet (JSON, CSV, PDF) and LP
//! roll-up -> usefulness (Mode 2) -> concept pack with the APPENDIX room members
//! (graph.json, graph-rag.json, letter.pdf, sources/source.json, CERTIFICATE.json,
//! tamper/) -> probe resolution -> preview. Mode 3 predictions are read from
//! docs/out/predictions/ when `opgrok-m3` wrote one (a replay fixture on Linux); they
//! are prose drafts, shown as generated, and never become facts.

use opgrok_concept_update::{compile, onboard, preview, probes};

use clap::{Parser, Subcommand};
use compile::{read, read_json, write, write_json};
use opgrok_circuit_artifact::cert::{BinaryInfo, CertVerdict, Certificate, Prediction};
use opgrok_circuit_artifact::pack::ClaimRef;
use opgrok_circuit_artifact::pack_v2::{self, Binding};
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

const CONCEPT: &str = "bin-concept-update";
const NAME: &str = "bin-concept-update";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const BUILD_CIRCUIT: &str = "concept.update.build";
const SCENARIOS: [&str; 6] = [
    "happy",
    "contradiction",
    "unacked",
    "gap",
    "monthly",
    "restated",
];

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
    name = "bin-concept-update",
    version,
    about = "bin-concept-update: investor update packet as a Mode 1 binary (ledger -> Mode 2 KPIs -> certificates -> sealed packet)"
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
    /// Re-derive the Mode 2 KPI table for a scenario; --write re-pins it
    Derive {
        #[arg(long)]
        scenario: Option<PathBuf>,
        #[arg(long)]
        write: bool,
    },
    /// Compile one scenario into a store: sealed packet, or STOP with blockers
    Compile {
        #[arg(long)]
        scenario: PathBuf,
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        concept: Option<PathBuf>,
        #[arg(long)]
        now: Option<String>,
    },
    /// Run every smoke path into docs/out/smoke and check the expected outcome
    Smoke {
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
    /// Seed a new Update room from a sealed VDR deal artifact (fresh ids, Draft prefill)
    Onboard {
        #[arg(long)]
        vdr: PathBuf,
        #[arg(long, default_value = "quarterly")]
        cadence: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Verify docs/out/CERTIFICATE.json, that tamper/ fails closed, and the root copies
    VerifyPack {
        #[arg(long)]
        concept: Option<PathBuf>,
    },
}

const NOW: &str = "2026-10-03T20:00:00-07:00";

fn main() -> ExitCode {
    let r = match Cli::parse().cmd {
        Cmd::Build { concept, now } => build(&concept.unwrap_or_else(default_concept), now),
        Cmd::Derive { scenario, write } => {
            let dir = scenario.unwrap_or_else(|| default_concept().join("inputs"));
            if write {
                compile::derive_write(&dir)
            } else {
                compile::derive_dir(&dir).and_then(|(d, _, same)| {
                    if same {
                        Ok(format!(
                            "derived {} rows; pinned copy matches\n",
                            d.rows.len()
                        ))
                    } else {
                        Err(format!(
                            "VERIFY FAIL: derived table drift in {}",
                            dir.display()
                        ))
                    }
                })
            }
        }
        Cmd::Compile {
            scenario,
            store: s,
            concept,
            now,
        } => {
            let c = concept.unwrap_or_else(default_concept);
            let pred = narrative_prediction(&c.join("docs/out"));
            compile::compile(
                me(),
                &scenario,
                &s,
                &c.join("docs/schemas"),
                &now.unwrap_or_else(|| NOW.into()),
                pred.as_ref(),
            )
            .and_then(|r| {
                store::rebuild_index(&s)?;
                Ok(r.log)
            })
        }
        Cmd::Smoke { concept, now } => smoke(
            &concept.unwrap_or_else(default_concept),
            &now.unwrap_or_else(|| NOW.into()),
        ),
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
        Cmd::Onboard { vdr, cadence, out } => read(&vdr)
            .and_then(|b| onboard::seed(&b, &cadence))
            .and_then(|v| match out {
                Some(o) => write_json(&o, &v).map(|_| format!("room seed -> {}\n", o.display())),
                None => serde_json::to_string_pretty(&v)
                    .map(|t| t + "\n")
                    .map_err(|e| e.to_string()),
            }),
        Cmd::VerifyPack { concept } => {
            verify_pack(&concept.unwrap_or_else(default_concept)).map(|l| l.join("\n") + "\n")
        }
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

/// The Mode 3 prose draft, if `opgrok-m3` staged one for n.narrative in this concept.
fn narrative_prediction(out: &Path) -> Option<Prediction> {
    load_dir::<Prediction>(out, "predictions")
        .ok()?
        .into_iter()
        .map(|l| l.item)
        .find(|p| p.erd.entity_ids.iter().any(|e| e == "n.narrative") && p.verify().is_ok())
}

fn clean(out: &Path) -> Result<(), String> {
    for d in [
        "certificates",
        "runs",
        "usefulness",
        "tamper",
        "packet",
        "preview",
        "smoke",
        "onboarding",
    ] {
        let _ = std::fs::remove_dir_all(out.join(d));
    }
    for f in [
        "INDEX.json",
        "TRACE.txt",
        "graph.json",
        "graph-rag.json",
        "letter.pdf",
        "CERTIFICATE.json",
        "probe-resolution.json",
    ] {
        let _ = std::fs::remove_file(out.join(f));
    }
    // keep the Mode 3 envelope opgrok-m3 wrote; drop everything this binary re-derives
    if let Ok(rd) = std::fs::read_dir(out.join("envelopes")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if !n.starts_with("m3.") {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    Ok(())
}

fn build(c: &Path, now: Option<String>) -> Result<String, String> {
    let inputs = c.join("inputs");
    let docs = c.join("docs");
    let out = docs.join("out");
    let schemas = docs.join("schemas");
    let now = now.unwrap_or_else(|| NOW.into());
    clean(&out)?;
    let mut log = String::new();
    let pred = narrative_prediction(&out);

    // 1-3. Mode 2 derive (drift refused) -> Mode 1 certify -> trust + gate -> packet.
    let cmp = compile::compile(me(), &inputs, &out, &schemas, &now, pred.as_ref())?;
    log.push_str(&cmp.log);
    if cmp.status != "sealed" {
        return Err(format!(
            "{log}the canonical room did not seal; see docs/out/packet/STOP.json"
        ));
    }

    // 3b. Onboarding: the sealed VDR artifact seeds a next room (fresh ids, Draft prefill).
    for cad in ["quarterly", "monthly"] {
        let seed = onboard::seed(
            &read(&inputs.join("datasets/ferrow-vdr-deal-artifact.json"))?,
            cad,
        )?;
        write_json(&out.join(format!("onboarding/room-seed.{cad}.json")), &seed)?;
    }
    let _ = writeln!(
        log,
        "onboard   room seeds from the sealed VDR artifact -> out/onboarding/room-seed.{{quarterly,monthly}}.json"
    );

    // 4. Mode 2: graph validation and usefulness.
    let erd_path = &cmp.erd_path;
    let erd_bytes = &cmp.erd_bytes;
    let erd = &cmp.erd;
    let app = erd["appId"].as_str().unwrap_or("").to_string();
    let gv =
        opgrok_mode2_runtime::graph::validate(&erd_path.display().to_string(), erd_bytes, &[])?;
    write_json(&out.join("runs/m2.graph.validate.erd.json"), &gv)?;
    let _ = writeln!(
        log,
        "mode2     m2.graph.validate {:?} {}",
        gv.verdict, gv.content_hash
    );
    let certs = load_dir::<Certificate>(&out, "certificates")?;
    let preds = load_dir::<Prediction>(&out, "predictions")?;
    let useful = usefulness::evaluate(&erd_path.display().to_string(), erd_bytes, &certs, &preds)?;
    write_json(&out.join(format!("usefulness/{app}.json")), &useful)?;
    let m = useful.output["metrics"].clone();
    let _ = writeln!(
        log,
        "mode2     m2.erd.usefulness {:?} usefulness {:.3} ({} of {} backed, {} generated-only)",
        useful.verdict,
        m["usefulness"].as_f64().unwrap_or(0.0),
        m["backed"],
        m["total_elements"],
        m["generated_only"]
    );

    // 5. Pack members (room-kernel spec v2: graph first, then the members bound to its bytes).
    let binding = update_binding(&schemas, &cmp.packet, &app)?;
    let routing = read_json(&schemas.join("probe-routing.json"))?;
    let intake = read_json(&inputs.join("intake.json"))?;
    let all_certs: Vec<Certificate> = certs.iter().map(|c| c.item.clone()).collect();
    let all_preds: Vec<Prediction> = preds.iter().map(|p| p.item.clone()).collect();
    let resolution = probes::resolve(&routing, &intake, &all_certs, &all_preds);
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
    // sources first (in memory): graph.provenance counts them, and they name the graph's hash
    let (items, derived) = sources_doc(&inputs, &out, erd_path, erd_bytes, &cmp.files)?;
    let pack_graph = pack_graph(
        &PackGraphIn {
            erd,
            erd_path,
            erd_bytes,
            el: &elements,
            useful: &useful,
            trust: &cmp.trust,
        },
        &binding,
        &items,
        &resolution,
        &cmp.packet,
        &claims,
    );
    write_json(&out.join("graph.json"), &pack_graph)?;
    let graph_bytes = read(&out.join("graph.json"))?;
    let mut sources = pack_v2::source_header(&binding, &graph_bytes);
    let owner = items.iter().filter(|i| i["origin"] == "owner").count();
    sources.insert(
        "originCounts".into(),
        json!({"owner": owner, "tracn": items.len() - owner}),
    );
    sources.insert("items".into(), json!(items));
    sources.insert("derived".into(), json!(derived));
    sources.insert("derivedRule".into(), json!(DERIVED_RULE));
    write_json(&out.join("sources/source.json"), &Value::Object(sources))?;
    let mut rag = pack_v2::rag_header(&binding, &graph_bytes);
    for (k, v) in graph_rag(&elements, &certs, &preds)
        .as_object()
        .into_iter()
        .flatten()
    {
        rag.insert(k.clone(), v.clone());
    }
    write_json(&out.join("graph-rag.json"), &Value::Object(rag))?;
    // The letter is the update packet's PDF, byte for byte.
    write(
        &out.join("letter.pdf"),
        &read(&out.join("packet/update-packet.pdf"))?,
    )?;
    let pc = pack_v2::seal(&out, &binding, &now, None)?;
    write_json(&out.join("CERTIFICATE.json"), &pc)?;
    let pc_sha = pc["certificateSha256"].as_str().unwrap_or("").to_string();
    let mut tamper = pack_graph.clone();
    if let Some(n) = tamper["nodes"]
        .as_array_mut()
        .and_then(|a| a.iter_mut().find(|n| n["status"] == "generated"))
    {
        n["status"] = json!("certified");
        n["fact"] = json!(true);
        n["trustState"] = json!("Saved");
    }
    write_json(&out.join("tamper/graph.json"), &tamper)?;
    for f in ["graph.json", "letter.pdf", "CERTIFICATE.json"] {
        write(&docs.join(f), &read(&out.join(f))?)?;
    }

    // 6. Probe resolution (computed above for graph.provenance), index, traces.
    write_json(&out.join("probe-resolution.json"), &resolution)?;
    let _ = writeln!(
        log,
        "probes    {} probes resolved at {}",
        resolution["probeCount"], resolution["counts"]
    );
    store::rebuild_index(&out)?;
    let mut trace = String::new();
    let mut ids: Vec<String> = Vec::new();
    for (v, prefer) in [
        (CertVerdict::Certified, "update.c14.runway-q3"),
        (CertVerdict::Refuted, "update.c26.stated-runway"),
        (CertVerdict::Inconclusive, "update.c04.customers-q3"),
    ] {
        let pick = certs
            .iter()
            .find(|c| c.item.verdict == v && c.item.claim.claim_id == prefer)
            .or_else(|| certs.iter().find(|c| c.item.verdict == v));
        if let Some(c) = pick {
            ids.push(c.item.certificate_id.clone());
        }
    }
    ids.extend(["n.kpi.q3.runway", "e.c.q2.cash", "n.gap.customers"].map(String::from));
    ids.extend(preds.iter().map(|p| p.item.prediction_id.clone()));
    for id in &ids {
        if id.starts_with("pred-") {
            let _ = writeln!(trace, "$ bin-concept-update trace {id}   # a GENERATED prediction (uncertified prose draft), never a fact");
        } else {
            let _ = writeln!(trace, "$ bin-concept-update trace {id}");
        }
        trace.push_str(
            &store::trace_as(&me(), &out, id).unwrap_or_else(|e| format!("error: {e}\n")),
        );
        trace.push('\n');
    }
    write(&out.join("TRACE.txt"), trace.as_bytes())?;

    // 7. Preview (ERD tagged certified / simulated / generated) from the real outputs.
    let html = preview::render(
        &pack_graph,
        &cmp.packet,
        &useful.to_json_value(),
        &resolution,
        None,
    );
    write(&out.join("preview/index.html"), html.as_bytes())?;

    // 8. Build envelope.
    let checks = verify_pack(c);
    let ok = checks.is_ok();
    let mut env = Envelope::new(
        BUILD_CIRCUIT,
        VERSION,
        Mode::Mode1Feed,
        SchemaRef {
            id: "concept.build.input".into(),
            version: 1,
            closed: true,
            fields: vec![
                FieldSpec::req("concept", T::String, ""),
                FieldSpec::req("intake_digest", T::String, ""),
                FieldSpec::req("erd_sha256", T::String, ""),
            ],
        },
        SchemaRef {
            id: "concept.build.output".into(),
            version: 1,
            closed: true,
            fields: vec![
                FieldSpec::req("pack_certificate_sha256", T::String, ""),
                FieldSpec::req("members", T::Object, ""),
                FieldSpec::req("certificates", T::Integer, ""),
                FieldSpec::req("predictions", T::Integer, ""),
                FieldSpec::req("usefulness", T::Number, ""),
                FieldSpec::req("packet_content_hash", T::String, ""),
                FieldSpec::req("packet_status", T::String, ""),
            ],
        },
    );
    env.input = json!({"concept": CONCEPT, "intake_digest": cmp.run.input["intake_digest"], "erd_sha256": sha256_tag(erd_bytes)});
    env.output = json!({"pack_certificate_sha256": pc_sha, "members": pc["members"], "certificates": certs.len(), "predictions": preds.len(),
        "usefulness": m["usefulness"], "packet_content_hash": cmp.packet["contentHash"], "packet_status": cmp.status});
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
            holds: pc["pcvcSavedWrites"] == 0,
            proof_status: ProofStatus::RuntimeChecked,
            detail: "pcvcSavedWrites is 0: no PCVC or generated value is Saved, and no generated-only element is marked as fact".into(),
        },
        ConstraintCheck {
            constraint_id: "C-UP1".into(),
            holds: cmp.packet["pcvcSavedWrites"] == 0,
            proof_status: ProofStatus::RuntimeChecked,
            detail: "the helper wrote no Saved value and no number".into(),
        },
    ];
    env.verdict = if ok { Verdict::Pass } else { Verdict::Fail };
    env.guidance = Guidance {
        summary: format!("{CONCEPT}: {} certificates, {} predictions, usefulness {}, packet {}", certs.len(), preds.len(), m["usefulness"], cmp.status),
        next_actions: vec!["Run `bin-concept-update smoke`, then `opgrok-m4 verify concepts/bin-concept-update --baseline <APPENDIX>`.".into()],
        read_first: vec!["concepts/bin-concept-update/docs/schemas/BINARY.md".into()],
    };
    env.telemetry.run_id = format!("concept-update-{}", &pc_sha[7..19]);
    let env = env.seal().map_err(|e| e.to_string())?;
    write_json(&out.join(store::envelope_file(&env)), &env)?;
    store::rebuild_index(&out)?;
    let _ = writeln!(
        log,
        "pack      CERTIFICATE.json {} ({:?})",
        pc_sha, env.verdict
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

trait ToJson {
    fn to_json_value(&self) -> Value;
}
impl ToJson for Envelope {
    fn to_json_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

fn smoke(c: &Path, now: &str) -> Result<String, String> {
    let out = c.join("docs/out");
    let sm = out.join("smoke");
    let _ = std::fs::remove_dir_all(&sm);
    let pred = narrative_prediction(&out);
    let schemas = c.join("docs/schemas");
    let mut results = Vec::new();
    let mut log = String::new();
    let mut all_ok = true;
    for scn in SCENARIOS {
        let dir = if scn == "contradiction" {
            c.join("inputs")
        } else {
            c.join("inputs/scenarios").join(scn)
        };
        let store_dir = sm.join(scn);
        let r = compile::compile(me(), &dir, &store_dir, &schemas, now, pred.as_ref())?;
        store::rebuild_index(&store_dir)?;
        // determinism: compile the same scenario again into a scratch store; packet bytes must match
        let tmp = std::env::temp_dir().join(format!(
            "bin-concept-update-smoke-{scn}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        let r2 = compile::compile(me(), &dir, &tmp, &schemas, now, pred.as_ref())?;
        let same_bytes =
            r.files.iter().zip(&r2.files).all(|(a, b)| a == b) && r.files.len() == r2.files.len();
        let _ = std::fs::remove_dir_all(&tmp);
        let p = &r.packet;
        let conflicts = p["conflicts"].as_array().map(|a| a.len()).unwrap_or(0);
        let acked = p["conflicts"]
            .as_array()
            .map(|a| a.iter().filter(|c| c["acknowledged"] == true).count())
            .unwrap_or(0);
        let needs: Vec<String> = p["gaps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|g| {
                g["trustState"] == "Needs evidence"
                    && g["id"]
                        .as_str()
                        .map(|s| s.starts_with("n."))
                        .unwrap_or(false)
            })
            .filter_map(|g| g["id"].as_str().map(String::from))
            .collect();
        let mut counts = BTreeMap::<String, usize>::new();
        for x in &r.certs {
            *counts
                .entry(format!("{:?}", x.verdict).to_lowercase())
                .or_default() += 1;
        }
        let (expect, pass) = match scn {
            "happy" => (
                "sealed, 0 contradictions, no Needs evidence",
                r.status == "sealed" && conflicts == 0 && needs.is_empty(),
            ),
            "contradiction" => (
                "sealed, 4 CONTRADICTS kept and acknowledged, customers Needs evidence",
                r.status == "sealed"
                    && conflicts == 4
                    && acked == 4
                    && needs.iter().any(|n| n == "n.kpi.q3.customers"),
            ),
            "unacked" => (
                "STOP: 4 unacknowledged contradictions",
                r.status == "stopped"
                    && r.blockers
                        .iter()
                        .filter(|b| b.contains("not acknowledged"))
                        .count()
                        == 4,
            ),
            "monthly" => (
                "sealed monthly room 2026-09: buckets are months, growth is MoM, 0 contradictions",
                r.status == "sealed"
                    && conflicts == 0
                    && p["cadence"] == "monthly"
                    && p["period"]["id"] == "2026-09"
                    && p["kpis"]
                        .as_array()
                        .map(|a| {
                            a.iter().any(|k| {
                                k["node"] == "n.kpi.m09.growth" && k["trustState"] == "Saved"
                            })
                        })
                        .unwrap_or(false),
            ),
            "restated" => (
                "sealed version 2 superseding the sealed Q3 v1: 2 restatements, both acknowledged",
                r.status == "sealed"
                    && p["version"] == 2
                    && p["supersedes"]["verified"] == true
                    && p["restatements"]
                        .as_array()
                        .map(|a| a.len() == 2 && a.iter().all(|x| x["acknowledged"] == true))
                        .unwrap_or(false),
            ),
            _ => (
                "STOP: bank cash missing -> cash, runway and roll-forward blocked",
                r.status == "stopped"
                    && r.blockers.iter().any(|b| b.starts_with("slot.10_cash"))
                    && r.blockers.iter().any(|b| b.starts_with("slot.12_runway")),
            ),
        };
        let pass = pass && same_bytes;
        all_ok &= pass;
        let _ = writeln!(log, "smoke {scn:<14} {:<8} {} conflicts ({} acked), {} needs-evidence, {} blocker(s), deterministic {} -> {}",
            r.status, conflicts, acked, needs.len(), r.blockers.len(), same_bytes, if pass { "PASS" } else { "FAIL" });
        results.push(json!({"scenario": scn, "inputs": dir.strip_prefix(c).unwrap_or(&dir).display().to_string(), "store": format!("out/smoke/{scn}"),
            "status": r.status, "expect": expect, "pass": pass, "deterministic": same_bytes, "certificates": counts,
            "contradictions": conflicts, "acknowledged": acked, "needsEvidence": needs, "blockers": r.blockers,
            "packetContentHash": p["contentHash"], "files": r.files.iter().map(|(f, h)| json!({"path": f, "sha256": h})).collect::<Vec<_>>(),
            "readiness": {"required": p["readiness"]["required"], "requiredResolved": p["readiness"]["requiredResolved"]}}));
    }
    // negative path: a drifted canvas value must stop the room (compile cross-check)
    {
        let src = c.join("inputs/scenarios/happy");
        let tmp =
            std::env::temp_dir().join(format!("bin-concept-update-drift-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        copy_dir(&src, &tmp.join("room"))?;
        relocate(&tmp.join("room"), c)?;
        let gp = tmp.join("room/erd.graph.json");
        let mut g = read_json(&gp)?;
        let mut drifted = String::new();
        for n in g["nodes"].as_array_mut().into_iter().flatten() {
            if n["id"] == "n.kpi.q3.cash" {
                let v = n["p"]["value"].as_f64().unwrap_or(0.0) + 1000.0;
                n["p"]["value"] = json!(v);
                drifted = format!("n.kpi.q3.cash p.value -> {v}");
            }
        }
        write_json(&gp, &g)?;
        let r = compile::compile(
            me(),
            &tmp.join("room"),
            &tmp.join("store"),
            &schemas,
            now,
            pred.as_ref(),
        )?;
        // the intended blocker is present and nothing is environmental (no inconclusive certificate)
        let caught = r.status == "stopped"
            && !r.blockers.iter().any(|b| b.contains("inconclusive"))
            && r.blockers
                .iter()
                .any(|b| b.starts_with("crosscheck: n.kpi.q3.cash"));
        let _ = std::fs::remove_dir_all(&tmp);
        all_ok &= caught;
        let _ = writeln!(
            log,
            "smoke {:<14} {:<8} canvas drift ({drifted}) caught by the cross-check -> {}",
            "drift",
            r.status,
            if caught { "PASS" } else { "FAIL" }
        );
        results.push(json!({"scenario": "drift", "inputs": "inputs/scenarios/happy (copied; erd p.value edited in a scratch dir)", "store": null,
            "status": r.status, "expect": "STOP: crosscheck blocker on n.kpi.q3.cash (c75 letter-numerals is also refuted: defense in depth); no inconclusive certificate", "pass": caught, "deterministic": true,
            "blockers": r.blockers, "mutation": drifted}));
    }
    // role-force path: a restatement acknowledged by a non-owner (notes re-pinned, so only the
    // permissions rule can catch it) must stop the room with an attributable permissions blocker
    {
        let src = c.join("inputs/scenarios/restated");
        let tmp =
            std::env::temp_dir().join(format!("bin-concept-update-forged-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        copy_dir(&src, &tmp.join("room"))?;
        relocate(&tmp.join("room"), c)?;
        let np = tmp.join("room/datasets/ferrow-room-notes.v1.csv");
        let text = String::from_utf8(read(&np)?).map_err(|e| e.to_string())?;
        let forged: String = text
            .lines()
            .map(|l| {
                if l.starts_with("restate,cash,") {
                    l.replace(",full_owner,", ",investor_relations,")
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        write(&np, forged.as_bytes())?;
        let fp = tmp.join("room/feeds.json");
        let mut feeds = read_json(&fp)?;
        for f in feeds["feeds"].as_array_mut().into_iter().flatten() {
            if f["id"] == "ferrow-room-notes" {
                f["sha256"] = json!(sha256_tag(forged.as_bytes()));
            }
        }
        write_json(&fp, &feeds)?;
        let r = compile::compile(
            me(),
            &tmp.join("room"),
            &tmp.join("store"),
            &schemas,
            now,
            pred.as_ref(),
        )?;
        // the intended blocker is present and nothing is environmental (no inconclusive certificate)
        let caught = r.status == "stopped"
            && !r.blockers.iter().any(|b| b.contains("inconclusive"))
            && r.blockers
                .iter()
                .any(|b| b.starts_with("permissions: restate.cash"));
        let _ = std::fs::remove_dir_all(&tmp);
        all_ok &= caught;
        let _ = writeln!(
            log,
            "smoke {:<14} {:<8} restate.cash acknowledged by investor_relations caught by the permissions rule -> {}",
            "forged",
            r.status,
            if caught { "PASS" } else { "FAIL" }
        );
        results.push(json!({"scenario": "forged", "inputs": "inputs/scenarios/restated (copied; restate.cash note source changed to investor_relations and the notes feed re-pinned, in a scratch dir)", "store": null,
            "status": r.status, "expect": "STOP: permissions blocker on restate.cash; no inconclusive certificate", "pass": caught, "deterministic": true,
            "blockers": r.blockers, "mutation": "restate.cash source full_owner -> investor_relations"}));
    }
    let summary = json!({"kind": "tracn.update.smoke", "synthetic": "SYNTHETIC Ferrow Systems Inc. data", "now": now, "allPass": all_ok, "results": results});
    write_json(&sm.join("SMOKE-RESULTS.json"), &summary)?;
    // refresh the preview with the smoke table
    if let (Ok(g), Ok(p), Ok(u), Ok(res)) = (
        read_json(&out.join("graph.json")),
        read_json(&out.join("packet/update-packet.json")),
        read_json(&out.join("usefulness/tracn.update.json")),
        read_json(&out.join("probe-resolution.json")),
    ) {
        write(
            &out.join("preview/index.html"),
            preview::render(&g, &p, &u, &res, Some(&summary)).as_bytes(),
        )?;
    }
    if all_ok {
        Ok(log)
    } else {
        Err(format!(
            "VERIFY FAIL: a smoke path did not end as expected\n{log}"
        ))
    }
}

/// What `pack_graph` reads from the compile and the Mode 2 usefulness run.
struct PackGraphIn<'a> {
    erd: &'a Value,
    erd_path: &'a Path,
    erd_bytes: &'a [u8],
    el: &'a BTreeMap<String, Value>,
    useful: &'a Envelope,
    trust: &'a BTreeMap<String, String>,
}

/// Derived files are outputs, not sources. room-kernel's `origin` has two values: `owner`
/// (the owner's bytes) and `tracn` (TRACN fetched the bytes from `url`, which is then
/// required). A file this binary computed from owner sources is neither, so it is listed
/// under `derived`, bound by sha256 and by what it was derived from, and never counted in
/// `originCounts`.
const DERIVED_RULE: &str = "items are sources: origin owner (the owner's bytes, no URL) or tracn (fetched by TRACN, URL required). derived lists files bin-concept-update computed deterministically from the owner items; they are outputs bound by sha256, not sources, and are not counted in originCounts.";

/// The room binding for the Update pack. The API owns real room and profile ids; these are
/// the dev binding labels (`profileId` follows room-kernel's dev default).
fn update_binding(schemas: &Path, packet: &Value, app: &str) -> Result<Binding, String> {
    let face = read_json(&schemas.join("packet-schema.json"))?;
    Ok(Binding {
        app_id: app.to_string(),
        slug: "update".into(),
        room_id: packet["roomId"]
            .as_str()
            .ok_or("packet has no roomId")?
            .into(),
        profile_id: "local-dev-owner".into(),
        cutoff: packet["cutoff"].as_str().map(String::from),
        ccv: 1,
        packet_schema_id: face["packetSchemaId"]
            .as_str()
            .ok_or("packet-schema.json has no packetSchemaId")?
            .into(),
        packet_schema_hash: pack_v2::canonical_hash_hex(&face),
        probes_catalog_hash: pack_v2::canonical_hash_hex(&read_json(
            &schemas.join("probes.catalog.json"),
        )?),
        grammar_hash: pack_v2::canonical_hash_hex(&read_json(&schemas.join("graph.schema.json"))?),
    })
}

/// room-kernel `provenanceCounts`: sources by origin, and hidden checks (probes) by who found
/// them. A probe settled by core memory, a Mode 1 certificate or a Mode 2 computation was
/// found in an owner source (every Update source is owner-origin, and a finding's origin must
/// equal its source's). An owner note is a statement, never a finding, so it counts as none,
/// as do drafts, absences and needs-evidence.
fn provenance_counts(items: &[Value], resolution: &Value) -> Value {
    let owner = items.iter().filter(|i| i["origin"] == "owner").count();
    let tracn = items.iter().filter(|i| i["origin"] == "tracn").count();
    let (mut f_owner, mut f_none) = (0usize, 0usize);
    for p in resolution["probes"].as_array().into_iter().flatten() {
        let found = p["state"] == "resolved"
            && matches!(
                p["resolved_at"].as_str(),
                Some("core-memory" | "m1-certificate" | "m2-compute")
            );
        if found {
            f_owner += 1;
        } else {
            f_none += 1;
        }
    }
    json!({"sources": {"owner": owner, "tracn": tracn}, "findings": {"owner": f_owner, "tracn": 0, "none": f_none}})
}

/// The production contract fields for one element (ARCHITECTURE-FOR-SUPERGROK.md Q1: private
/// memory lives in Postgres plus contract fields, not Neo4j). A proposal for the API to adopt;
/// the mapping table is in docs/pcvc/PROVENANCE-REMAP.md.
fn contract_fields(status: &str, trust_state: &str) -> Value {
    let generated = status == "generated";
    // certified, simulated, refuted and inconclusive all come from a Mode 1 certificate run
    let deterministic = !generated && status != "none";
    let trust = match trust_state {
        "Saved" => "supported",
        "Needs evidence" => "disputed",
        _ => "open",
    };
    json!({
        "origin_kind": if generated || status == "none" { Value::Null } else { json!("first-party-attestation") },
        "trust_state": trust,
        "firstPartyAttestation": !generated && status != "none",
        "extraction": if generated {
            json!({"agent": "opgrok-m3", "tool": "mode3.predict.replay", "model": null})
        } else if deterministic {
            json!({"agent": NAME, "tool": "mode1.certify", "model": null})
        } else {
            Value::Null
        },
        "privateInfluenced": true,
    })
}

fn pack_graph(
    g: &PackGraphIn,
    binding: &Binding,
    items: &[Value],
    resolution: &Value,
    packet: &Value,
    claims: &[ClaimRef],
) -> Value {
    let tag = |x: &Value| -> Value {
        let mut n = x.clone();
        let id = n["id"].as_str().unwrap_or("").to_string();
        let e = g.el.get(&id);
        let status = e.map(|e| e["status"].clone()).unwrap_or(json!("none"));
        n["status"] = status.clone();
        n["fact"] = json!(status == "certified" || status == "simulated");
        n["declaredTrust"] = n["trust"].clone();
        n["trustState"] = json!(g.trust.get(&id).cloned().unwrap_or_else(|| "Draft".into()));
        n["trust"] = n["trustState"].clone();
        n["contract"] = contract_fields(
            status.as_str().unwrap_or("none"),
            n["trustState"].as_str().unwrap_or("Draft"),
        );
        n["certificates"] = e.map(|e| e["certificates"].clone()).unwrap_or_default();
        n["predictions"] = e.map(|e| e["predictions"].clone()).unwrap_or_default();
        n
    };
    let nodes: Vec<Value> = g.erd["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(tag)
        .collect();
    let edges: Vec<Value> = g.erd["edges"]
        .as_array()
        .into_iter()
        .flatten()
        .map(tag)
        .collect();
    // room-kernel event names: the cutoff was set, the compile ran, and (sealed only) the
    // owner committed; a sealed Update packet means every conflict was acknowledged.
    let mut events = vec!["CutoffSet", "Compiled"];
    if packet["status"] == "sealed" {
        events.push("Committed");
    }
    let mut doc = pack_v2::graph_header(binding);
    let rest = json!({
        "pcvc": {"coverage": null, "savedWrites": packet["pcvcSavedWrites"].as_u64().unwrap_or(0)},
        "provenance": provenance_counts(items, resolution),
        "nodes": nodes, "edges": edges, "events": events,
        "lineup": g.erd["lineup"], "forbidden": g.erd["forbidden"],
        "conceptId": CONCEPT,
        "binary": me(),
        "claimCertificates": claims,
        "synthetic": g.erd["synthetic"],
        "erdSource": g.erd_path.display().to_string(), "erdSha256": sha256_tag(g.erd_bytes),
        "baselineReference": "none copied: the update ERD is authored for app 7 (inputs/make_inputs.py); APPENDIX/desk/docs is the read-only layout reference",
        "usefulness": g.useful.output["metrics"],
        "rule": "fact is true only for status certified or simulated (a verified, current-graph Mode 1 certificate). generated is never a fact. trustState is the compile's projection (Saved | Draft | Needs evidence | Absence). contract carries the production fields (origin_kind, trust_state, firstPartyAttestation, extraction, privateInfluenced); see docs/pcvc/PROVENANCE-REMAP.md.",
    });
    for (k, v) in rest.as_object().into_iter().flatten() {
        doc.insert(k.clone(), v.clone());
    }
    Value::Object(doc)
}

/// The pack's sources (owner uploads; no TRACN fetches in this fixture) and its derived files.
fn sources_doc(
    inputs: &Path,
    out: &Path,
    erd_path: &Path,
    erd_bytes: &[u8],
    files: &[(String, String)],
) -> Result<(Vec<Value>, Vec<Value>), String> {
    let feeds = read_json(&inputs.join("feeds.json"))?;
    let mut items = Vec::new();
    let mut derived = Vec::new();
    for f in feeds["feeds"].as_array().into_iter().flatten() {
        let uri = f["uri"].as_str().unwrap_or("");
        let bytes = read(&inputs.join(uri))?;
        let name = Path::new(uri)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        write(&out.join("sources").join(&name), &bytes)?;
        let preview = format!("SYNTHETIC. {}", f["description"].as_str().unwrap_or(""));
        if f["id"] == "update-kpi-derived" {
            derived.push(json!({"id": f["id"], "filename": name, "mime": "text/csv", "sha256": sha256_tag(&bytes), "size": bytes.len(),
                "derivedFrom": ["ferrow-ledger"], "by": "opgrok-concept-update-kpi (Mode 2; re-derived every build, drift refused)",
                "pinnedBy": "inputs/feeds.json", "preview": preview}));
            continue;
        }
        items.push(json!({"id": f["id"], "filename": name, "mime": "text/csv", "sha256": sha256_tag(&bytes), "size": bytes.len(),
            "origin": "owner", "url": null, "observedOn": f["as_of"], "pinnedBy": "inputs/feeds.json", "preview": preview}));
    }
    for (name, why) in [("ferrow-vdr-deal-artifact.json", "Memory: the sealed VDR deal artifact the VDR room produced at round close (synthetic)."),
                        ("ferrow-update-packet-2026-Q2.json", "Memory: the sealed Q2 2026 update packet (synthetic).")] {
        let b = read(&inputs.join("datasets").join(name))?;
        write(&out.join("sources").join(name), &b)?;
        items.push(json!({"id": name.trim_end_matches(".json"), "filename": name, "mime": "application/json", "sha256": sha256_tag(&b), "size": b.len(),
            "origin": "owner", "url": null, "preview": why}));
    }
    let note = out.join("sources/owner-note.md");
    if let Ok(b) = std::fs::read(&note) {
        items.push(json!({"id": "owner-note", "filename": "owner-note.md", "mime": "text/markdown", "sha256": sha256_tag(&b), "size": b.len(),
            "origin": "owner", "url": null, "preview": "How the owner's answerable notes (route d) enter the room."}));
    }
    items.push(json!({"id": "erd", "filename": erd_path.file_name().map(|n| n.to_string_lossy().to_string()), "mime": "application/json",
        "sha256": sha256_tag(erd_bytes), "size": erd_bytes.len(), "origin": "owner", "url": null,
        "preview": "The room graph the claims are about (authored for app 7; synthetic)."}));
    for (path, sha) in files {
        let mime = if path.ends_with(".pdf") {
            "application/pdf"
        } else if path.ends_with(".csv") {
            "text/csv"
        } else {
            "application/json"
        };
        derived.push(json!({"id": path, "filename": path, "mime": mime, "sha256": sha,
            "derivedFrom": ["ferrow-ledger", "ferrow-update-draft", "ferrow-sealed-update-q2", "ferrow-vdr-packet", "ferrow-room-notes", "update-kpi-derived"],
            "by": "bin-concept-update compile (Mode 2 projection of the Current Context)",
            "preview": "Built by bin-concept-update compile: a deterministic projection of the Current Context above."}));
    }
    Ok((items, derived))
}

fn graph_rag(
    el: &BTreeMap<String, Value>,
    certs: &[usefulness::Loaded<Certificate>],
    preds: &[usefulness::Loaded<Prediction>],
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
    json!({"conceptId": CONCEPT, "chunks": chunks, "stats": stats,
        "limitations": ["Private, room-scoped graph. Not accepted TRACN Context Map state, Trust, or Output."]})
}

fn verify_pack(c: &Path) -> Result<Vec<String>, String> {
    let docs = c.join("docs");
    let out = docs.join("out");
    let mut lines = Vec::new();
    let mut errs = Vec::new();
    let summary = match pack_v2::verify_concept_pack(&out) {
        Ok(s) => {
            if s.spec_version != pack_v2::SPEC_VERSION {
                errs.push(format!(
                    "CERTIFICATE.json is spec v{}; Update seals spec v2",
                    s.spec_version
                ));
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
    if read(&out.join("letter.pdf"))? != read(&out.join("packet/update-packet.pdf"))? {
        errs.push("letter.pdf differs from packet/update-packet.pdf".into());
    }
    // the packet files are bound through sources/source.json `derived` (a pack member)
    let src = read_json(&out.join("sources/source.json"))?;
    for it in src["derived"].as_array().into_iter().flatten() {
        let id = it["id"].as_str().unwrap_or("");
        if id.starts_with("packet/") {
            let b = read(&out.join(id))?;
            if it["sha256"].as_str() != Some(sha256_tag(&b).as_str()) {
                errs.push(format!(
                    "{id} differs from its sha256 in sources/source.json"
                ));
            }
        }
    }
    let claims = summary.map(|s| s.claim_certificates).unwrap_or_default();
    for cr in &claims {
        let p = out.join("certificates").join(format!("{}.json", cr.id));
        let cert: Certificate =
            serde_json::from_value(read_json(&p)?).map_err(|e| e.to_string())?;
        if let Err(e) = cert.verify() {
            errs.push(format!("{}: {e}", cr.id));
        } else if cert.certificate_sha256 != cr.certificate_sha256 {
            errs.push(format!("{}: sha differs from the pack record", cr.id));
        }
    }
    if claims.is_empty() {
        errs.push("graph.json names no claim certificates".into());
    }
    lines.push(format!("{} claim certificate(s) verify and match graph.json claimCertificates; packet files match sources/source.json derived", claims.len()));
    if errs.is_empty() {
        Ok(lines)
    } else {
        Err(format!("VERIFY FAIL: {}", errs.join("; ")))
    }
}

/// A scratch copy of a room lives outside the concept tree: re-anchor the intake's relative
/// app-definition pointer (`../../../docs`) to the concept's docs, so the copy certifies the same.
fn relocate(room: &Path, c: &Path) -> Result<(), String> {
    let ip = room.join("intake.json");
    let text = String::from_utf8(read(&ip)?).map_err(|e| e.to_string())?;
    let abs = c.join("docs");
    let abs = abs.canonicalize().unwrap_or(abs);
    let fixed = text.replace(
        "\"../../../docs\"",
        &format!("{:?}", abs.display().to_string()),
    );
    write(&ip, fixed.as_bytes())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("mkdir {}: {e}", to.display()))?;
    for e in std::fs::read_dir(from).map_err(|e| format!("read {}: {e}", from.display()))? {
        let e = e.map_err(|e| e.to_string())?;
        let p = e.path();
        let t = to.join(e.file_name());
        if p.is_dir() {
            copy_dir(&p, &t)?;
        } else {
            std::fs::copy(&p, &t).map_err(|e| format!("copy {}: {e}", p.display()))?;
        }
    }
    Ok(())
}
