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

    // 5. Pack members.
    let elements: BTreeMap<String, Value> = useful.output["elements"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["id"].as_str().map(|id| (id.to_string(), e.clone())))
        .collect();
    let pack_graph = pack_graph(
        erd, erd_path, erd_bytes, &elements, &useful, &app, &cmp.trust,
    );
    write_json(&out.join("graph.json"), &pack_graph)?;
    let sources = sources_doc(&inputs, &out, erd_path, erd_bytes, &app, &cmp.files)?;
    write_json(&out.join("sources/source.json"), &sources)?;
    write_json(
        &out.join("graph-rag.json"),
        &graph_rag(&elements, &certs, &preds, &app),
    )?;
    // The letter is the update packet's PDF, byte for byte.
    write(
        &out.join("letter.pdf"),
        &read(&out.join("packet/update-packet.pdf"))?,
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

    // 6. Probe resolution, index, traces.
    let routing = read_json(&schemas.join("probe-routing.json"))?;
    let intake = read_json(&inputs.join("intake.json"))?;
    let all_certs: Vec<Certificate> = certs.iter().map(|c| c.item.clone()).collect();
    let all_preds: Vec<Prediction> = preds.iter().map(|p| p.item.clone()).collect();
    let resolution = probes::resolve(&routing, &intake, &all_certs, &all_preds);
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
    env.output = json!({"pack_certificate_sha256": pc.certificate_sha256, "members": pc.members, "certificates": certs.len(), "predictions": preds.len(),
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
            holds: pc.generated_saved_writes == 0,
            proof_status: ProofStatus::RuntimeChecked,
            detail: "no generated-only element is marked as fact".into(),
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
    env.telemetry.run_id = format!("concept-update-{}", &pc.certificate_sha256[7..19]);
    let env = env.seal().map_err(|e| e.to_string())?;
    write_json(&out.join(store::envelope_file(&env)), &env)?;
    store::rebuild_index(&out)?;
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

fn pack_graph(
    erd: &Value,
    erd_path: &Path,
    erd_bytes: &[u8],
    el: &BTreeMap<String, Value>,
    useful: &Envelope,
    app: &str,
    trust: &BTreeMap<String, String>,
) -> Value {
    let tag = |x: &Value| -> Value {
        let mut n = x.clone();
        let id = n["id"].as_str().unwrap_or("").to_string();
        let e = el.get(&id);
        let status = e.map(|e| e["status"].clone()).unwrap_or(json!("none"));
        n["status"] = status.clone();
        n["fact"] = json!(status == "certified" || status == "simulated");
        n["declaredTrust"] = n["trust"].clone();
        n["trustState"] = json!(trust.get(&id).cloned().unwrap_or_else(|| "Draft".into()));
        n["trust"] = n["trustState"].clone();
        n["certificates"] = e.map(|e| e["certificates"].clone()).unwrap_or_default();
        n["predictions"] = e.map(|e| e["predictions"].clone()).unwrap_or_default();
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
        "kind": "supergrok-tracn.concept-graph.v1", "appId": app, "conceptId": CONCEPT,
        "synthetic": erd["synthetic"],
        "erdSource": erd_path.display().to_string(), "erdSha256": sha256_tag(erd_bytes),
        "baselineReference": "none copied: the update ERD is authored for app 7 (inputs/make_inputs.py); APPENDIX/desk/docs is the read-only layout reference",
        "nodes": nodes, "edges": edges, "lineup": erd["lineup"], "forbidden": erd["forbidden"],
        "usefulness": useful.output["metrics"],
        "rule": "fact is true only for status certified or simulated (a verified, current-graph Mode 1 certificate). generated is never a fact. trustState is the compile's projection (Saved | Draft | Needs evidence | Absence).",
    })
}

fn sources_doc(
    inputs: &Path,
    out: &Path,
    erd_path: &Path,
    erd_bytes: &[u8],
    app: &str,
    files: &[(String, String)],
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
        let origin = if f["id"] == "update-kpi-derived" {
            "tracn"
        } else {
            "owner"
        };
        items.push(json!({"id": f["id"], "filename": name, "mime": "text/csv", "sha256": sha256_tag(&bytes), "size": bytes.len(),
            "origin": origin, "url": null, "observedOn": f["as_of"], "pinnedBy": "inputs/feeds.json",
            "preview": format!("SYNTHETIC. {}", f["description"].as_str().unwrap_or(""))}));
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
    for (path, sha) in files {
        let mime = if path.ends_with(".pdf") {
            "application/pdf"
        } else if path.ends_with(".csv") {
            "text/csv"
        } else {
            "application/json"
        };
        items.push(json!({"id": path, "filename": path, "mime": mime, "sha256": sha, "origin": "tracn", "url": null,
            "preview": "Built by bin-concept-update compile: a deterministic projection of the Current Context above."}));
    }
    items.push(json!({"id": "erd", "filename": erd_path.file_name().map(|n| n.to_string_lossy().to_string()), "mime": "application/json",
        "sha256": sha256_tag(erd_bytes), "size": erd_bytes.len(), "origin": "owner", "url": null,
        "preview": "The room graph the claims are about (authored for app 7; synthetic)."}));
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
    if read(&out.join("letter.pdf"))? != read(&out.join("packet/update-packet.pdf"))? {
        errs.push("letter.pdf differs from packet/update-packet.pdf".into());
    }
    // the packet files are bound through sources/source.json (a pack member)
    let src = read_json(&out.join("sources/source.json"))?;
    for it in src["items"].as_array().into_iter().flatten() {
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
    lines.push(format!("{} claim certificate(s) verify and match the pack record; packet files match sources/source.json", pc.claim_certificates.len()));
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
