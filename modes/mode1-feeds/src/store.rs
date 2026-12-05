//! Certificate store + the `certify` loop + `trace` (explain which binary produced a
//! fact and how it ran).
//!
//! ```text
//! <store>/certificates/<cert-id>.json
//! <store>/predictions/<pred-id>.json        (written by Mode 3)
//! <store>/envelopes/<circuit>-<hash12>.json (Mode 1 run + Mode 2 calls)
//! <store>/INDEX.json                        (rebuilt from the directory, sorted)
//! ```

use crate::feed::FeedManifest;
use crate::intake::IntakeDigest;
use crate::verify::{app_id, binary_info, verify_claim, Context};
use opgrok_circuit_artifact::cert::{BinaryInfo, CertVerdict, Certificate, Prediction, Provenance};
use opgrok_circuit_artifact::{
    sha256_tag, ConstraintCheck, Envelope, FieldSpec, FieldType as T, Guidance, Mode, ProofStatus,
    SchemaRef, Verdict,
};
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub const RUN_CIRCUIT_ID: &str = "m1.intake.certify";
pub const INDEX_SPEC: &str = "supergrok-tracn.store-index.v1";

fn write_json(path: &Path, v: &impl serde::Serialize) -> Result<(), String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
    }
    let body = serde_json::to_string_pretty(v).map_err(|e| e.to_string())? + "\n";
    std::fs::write(path, body).map_err(|e| format!("write {}: {e}", path.display()))
}

pub fn envelope_file(env: &Envelope) -> String {
    format!(
        "envelopes/{}-{}.json",
        env.circuit_id,
        &env.content_hash[7..19]
    )
}

fn input_schema() -> SchemaRef {
    SchemaRef::new(
        "m1.intake.certify.input",
        1,
        vec![
            FieldSpec::req("intake_path", T::String, ""),
            FieldSpec::req("intake_id", T::String, ""),
            FieldSpec::req(
                "intake_digest",
                T::String,
                "sha256 of canonical intake JSON",
            ),
            FieldSpec::req("manifest_path", T::String, ""),
            FieldSpec::req("manifest_sha256", T::String, ""),
            FieldSpec::req("graph_source", T::String, ""),
            FieldSpec::req("graph_sha256", T::String, ""),
        ],
    )
}

fn output_schema() -> SchemaRef {
    SchemaRef::new(
        "m1.intake.certify.output",
        1,
        vec![
            FieldSpec::req("graph", T::String, "app graph id"),
            FieldSpec::req(
                "certificates",
                T::Array,
                "[{certificate_id, claim_id, verdict, provenance, path}]",
            ),
            FieldSpec::req("counts", T::Object, "verdict -> count"),
        ],
    )
}

/// Run the Mode 1 loop: intake -> per-claim verification -> sealed certificates.
/// Certificates name `opgrok-m1` as the producing binary.
pub fn certify(
    intake_path: &Path,
    manifest_path: &Path,
    store: &Path,
    now: Option<String>,
) -> Result<(Envelope, Vec<Certificate>), String> {
    certify_as(binary_info(), intake_path, manifest_path, store, now)
}

/// Same loop, but the certificates name `binary` (a bin-concept Mode 1 binary that
/// links this library). "The binary is the fact": the name, version, commit and
/// executable hash recorded are those of the process that ran.
pub fn certify_as(
    binary: BinaryInfo,
    intake_path: &Path,
    manifest_path: &Path,
    store: &Path,
    now: Option<String>,
) -> Result<(Envelope, Vec<Certificate>), String> {
    if binary.mode != Mode::Mode1Feed {
        return Err(format!(
            "{} is {}, only mode1 binaries certify",
            binary.name, binary.mode
        ));
    }
    let t0 = Instant::now();
    let us = || t0.elapsed().as_micros() as u64;
    let mut tel = opgrok_circuit_artifact::Telemetry {
        latency_class: Mode::Mode1Feed.latency_class().into(),
        ..Default::default()
    };

    let raw = std::fs::read_to_string(intake_path)
        .map_err(|e| format!("read {}: {e}", intake_path.display()))?;
    let (intake, digest) = IntakeDigest::parse(&raw)?;
    tel.transition(
        "idle",
        "intake_validated",
        us(),
        format!("{} claims, digest {digest}", intake.claims.len()),
    );

    let manifest_bytes = std::fs::read(manifest_path)
        .map_err(|e| format!("read {}: {e}", manifest_path.display()))?;
    let (manifest, mdir) = FeedManifest::load(manifest_path).map_err(|e| e.to_string())?;
    tel.transition(
        "intake_validated",
        "manifest_loaded",
        us(),
        format!("{} verified feed(s)", manifest.feeds.len()),
    );

    let gpath = intake_path
        .parent()
        .unwrap_or(Path::new("."))
        .join(&intake.graph);
    let gbytes =
        std::fs::read(&gpath).map_err(|e| format!("read graph {}: {e}", gpath.display()))?;
    let graph: Value = serde_json::from_slice(&gbytes).map_err(|e| format!("graph json: {e}"))?;
    let gsource = gpath.display().to_string();
    tel.transition(
        "manifest_loaded",
        "erd_loaded",
        us(),
        format!("{} {}", app_id(&graph), sha256_tag(&gbytes)),
    );

    let run_binary = binary.name.clone();
    let ctx = Context {
        binary,
        manifest: &manifest,
        manifest_dir: &mdir,
        intake: &intake,
        intake_digest: &digest,
        graph_source: &gsource,
        graph_bytes: &gbytes,
        graph: &graph,
        now: now.unwrap_or_else(opgrok_circuit_artifact::cert::now_rfc3339),
    };

    let mut certs = Vec::new();
    let mut rows = Vec::new();
    for claim in &intake.claims {
        tel.transition(
            "erd_loaded",
            &format!("verifying:{}", claim.claim_id),
            us(),
            format!("{:?}", claim.kind),
        );
        let v = verify_claim(&ctx, claim)?;
        for e in &v.mode2_envelopes {
            write_json(&store.join(envelope_file(e)), e)?;
            tel.count("mode2_calls", 1.0);
        }
        let c = v.certificate;
        let rel = format!("certificates/{}.json", c.certificate_id);
        write_json(&store.join(&rel), &c)?;
        tel.transition(
            &format!("verifying:{}", claim.claim_id),
            &format!("{:?}", c.verdict).to_lowercase(),
            us(),
            c.certificate_id.clone(),
        );
        tel.count(&format!("verdict.{:?}", c.verdict).to_lowercase(), 1.0);
        rows.push(json!({"certificate_id": c.certificate_id, "claim_id": c.claim.claim_id, "verdict": c.verdict, "provenance": c.provenance, "path": rel}));
        certs.push(c);
    }

    let mut env = Envelope::new(
        RUN_CIRCUIT_ID,
        crate::BINARY_VERSION,
        Mode::Mode1Feed,
        input_schema(),
        output_schema(),
    );
    env.telemetry = tel;
    env.telemetry.run_id = format!("m1-{}-{}", intake.intake_id, &digest[7..15]);
    env.telemetry
        .counters
        .insert(format!("binary.{run_binary}"), 1.0);
    let count = |v: CertVerdict| certs.iter().filter(|c| c.verdict == v).count();
    env.input = json!({
        "intake_path": intake_path.display().to_string(),
        "intake_id": intake.intake_id,
        "intake_digest": digest,
        "manifest_path": manifest_path.display().to_string(),
        "manifest_sha256": sha256_tag(&manifest_bytes),
        "graph_source": gsource,
        "graph_sha256": sha256_tag(&gbytes),
    });
    env.output = json!({
        "graph": app_id(&graph),
        "certificates": rows,
        "counts": {"certified": count(CertVerdict::Certified), "refuted": count(CertVerdict::Refuted), "inconclusive": count(CertVerdict::Inconclusive)},
    });
    let one_each = certs.len() == intake.claims.len();
    let none_generated = certs.iter().all(|c| c.provenance != Provenance::Generated);
    env.constraints = vec![
        ConstraintCheck {
            constraint_id: "C-M1".into(),
            holds: one_each,
            proof_status: ProofStatus::RuntimeChecked,
            detail: format!(
                "{} claims -> {} sealed certificates",
                intake.claims.len(),
                certs.len()
            ),
        },
        ConstraintCheck {
            constraint_id: "C-M2".into(),
            holds: none_generated,
            proof_status: ProofStatus::RuntimeChecked,
            detail: "no certificate carries provenance=generated".into(),
        },
    ];
    env.verdict = if one_each && none_generated {
        Verdict::Pass
    } else {
        Verdict::Fail
    };
    env.guidance = Guidance {
        summary: format!(
            "{}: {} claim(s) -> {} certified, {} refuted, {} inconclusive.",
            intake.intake_id, certs.len(), count(CertVerdict::Certified), count(CertVerdict::Refuted), count(CertVerdict::Inconclusive)
        ),
        next_actions: vec![
            "Explain any certificate with `opgrok-m1 trace <cert-id> --store <store>`.".into(),
            "Recompute the ERD usefulness metric with `opgrok-m2 usefulness --graph <graph> --store <store>`.".into(),
        ],
        read_first: vec!["docs/ARCHITECTURE_MODES.md#certificates".into()],
    };
    env.telemetry.wall_time_us = us();
    env.telemetry.transition(
        "certifying",
        "sealed",
        us(),
        format!("verdict {:?}", env.verdict),
    );
    let env = env.seal().map_err(|e| e.to_string())?;
    write_json(&store.join(envelope_file(&env)), &env)?;
    rebuild_index(store)?;
    Ok((env, certs))
}

fn read_dir_json<T: serde::de::DeserializeOwned>(dir: &Path) -> Vec<(String, T)> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    for p in paths {
        if let Ok(raw) = std::fs::read_to_string(&p) {
            if let Ok(v) = serde_json::from_str::<T>(&raw) {
                out.push((p.file_name().unwrap().to_string_lossy().to_string(), v));
            }
        }
    }
    out
}

pub fn rebuild_index(store: &Path) -> Result<Value, String> {
    let certs: Vec<(String, Certificate)> = read_dir_json(&store.join("certificates"));
    let preds: Vec<(String, Prediction)> = read_dir_json(&store.join("predictions"));
    let envs: Vec<(String, Envelope)> = read_dir_json(&store.join("envelopes"));
    let idx = json!({
        "spec": INDEX_SPEC,
        "certificates": certs.iter().map(|(f, c)| json!({
            "id": c.certificate_id, "path": format!("certificates/{f}"), "claim_id": c.claim.claim_id, "claim": c.claim.text,
            "graph": c.erd.graph, "entity_ids": c.erd.entity_ids, "relation_ids": c.erd.relation_ids,
            "verdict": c.verdict, "provenance": c.provenance,
            "binary": format!("{}@{}", c.binary.name, c.binary.version), "git_commit": c.binary.git_commit,
            "certificate_sha256": c.certificate_sha256, "integrity": c.verify().is_ok(),
        })).collect::<Vec<_>>(),
        "predictions": preds.iter().map(|(f, p)| json!({
            "id": p.prediction_id, "path": format!("predictions/{f}"), "graph": p.erd.graph,
            "entity_ids": p.erd.entity_ids, "relation_ids": p.erd.relation_ids, "status": p.status,
            "provenance": p.provenance, "model": p.model, "replay": p.replay, "concept": p.concept,
            "integrity": p.verify().is_ok(),
        })).collect::<Vec<_>>(),
        "envelopes": envs.iter().map(|(f, e)| json!({
            "path": format!("envelopes/{f}"), "circuit_id": e.circuit_id, "mode": e.mode, "verdict": e.verdict,
            "content_hash": e.content_hash, "integrity": e.verify().is_ok(),
        })).collect::<Vec<_>>(),
    });
    write_json(&store.join("INDEX.json"), &idx)?;
    Ok(idx)
}

fn bin_line(b: &BinaryInfo) -> String {
    format!(
        "{} {} ({})  commit {}  binary {}",
        b.name,
        b.version,
        b.mode,
        b.git_commit,
        if b.content_hash.is_empty() {
            "(unread)"
        } else {
            &b.content_hash
        }
    )
}

/// Explain an id: a certificate id, a prediction id, or an ERD node/edge id.
pub fn trace(store: &Path, id: &str) -> Result<String, String> {
    trace_as(&binary_info(), store, id)
}

/// [`trace`], comparing recorded executable hashes against `me` (the running binary).
pub fn trace_as(me: &BinaryInfo, store: &Path, id: &str) -> Result<String, String> {
    let certs: Vec<(String, Certificate)> = read_dir_json(&store.join("certificates"));
    let preds: Vec<(String, Prediction)> = read_dir_json(&store.join("predictions"));
    let envs: Vec<(String, Envelope)> = read_dir_json(&store.join("envelopes"));
    let mut o = String::new();

    if let Some((file, c)) = certs.iter().find(|(_, c)| c.certificate_id == id) {
        let integrity = match c.verify() {
            Ok(()) => "OK (certificate_id re-derived, certificate_sha256 recomputed)".to_string(),
            Err(e) => format!("TAMPERED: {e}"),
        };
        let same = if c.binary.content_hash == me.content_hash {
            "identical to the binary running this trace"
        } else {
            "differs from the binary running this trace (rebuilt since?)"
        };
        let _ = writeln!(o, "TRACE {id}");
        let _ = writeln!(o, "  file           certificates/{file}");
        let _ = writeln!(o, "  integrity      {integrity}");
        let _ = writeln!(
            o,
            "  claim          {} — \"{}\" [{}]",
            c.claim.claim_id, c.claim.text, c.claim.kind
        );
        let _ = writeln!(
            o,
            "  verdict        {:?}   provenance {:?}",
            c.verdict, c.provenance
        );
        let _ = writeln!(
            o,
            "  erd            {}  entities {:?}  relations {:?}",
            c.erd.graph, c.erd.entity_ids, c.erd.relation_ids
        );
        let _ = writeln!(
            o,
            "                 graph {}  {}",
            c.erd.graph_source, c.erd.graph_sha256
        );
        let _ = writeln!(o, "  produced by    {}", bin_line(&c.binary));
        let _ = writeln!(o, "                 {same}");
        let _ = writeln!(
            o,
            "  intake         {}  digest {}  observed {}",
            c.intake.intake_id, c.intake.digest_sha256, c.timestamps.intake_observed_at
        );
        let _ = writeln!(
            o,
            "  source         {} {} v{}  {}  {}  as-of {}",
            c.source.kind,
            c.source.id,
            c.source.version,
            c.source.uri,
            c.source.sha256,
            c.timestamps.source_as_of
        );
        let _ = writeln!(o, "  method         {}", c.method.id);
        for s in &c.method.steps {
            let _ = writeln!(
                o,
                "    {:>2}. {:<17} {}  {}",
                s.seq,
                s.op,
                if s.ok { "ok  " } else { "FAIL" },
                s.detail
            );
        }
        for m in &c.method.mode2_calls {
            let file = envs
                .iter()
                .find(|(_, e)| e.content_hash == m.envelope_hash)
                .map(|(f, _)| format!("envelopes/{f}"))
                .unwrap_or_else(|| "(envelope not in store)".into());
            let _ = writeln!(
                o,
                "  mode2 call     {} {}  envelope {}  -> {file}",
                m.circuit_id, m.circuit_version, m.envelope_hash
            );
        }
        let _ = writeln!(
            o,
            "  result         {}",
            serde_json::to_string(&c.result).unwrap_or_default()
        );
        let _ = writeln!(o, "  issued         {}", c.timestamps.issued_at);
        let _ = writeln!(o, "  sha256         {}", c.certificate_sha256);
        if let Some((f, run)) = envs.iter().find(|(_, e)| {
            e.circuit_id == RUN_CIRCUIT_ID
                && e.output["certificates"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|r| r["certificate_id"] == id))
        }) {
            let _ = writeln!(o, "  run envelope   envelopes/{f}  {}", run.content_hash);
            let _ = writeln!(
                o,
                "  reproduce      {} certify --intake {} --manifest {} --store {}",
                c.binary.name,
                run.input["intake_path"].as_str().unwrap_or("?"),
                run.input["manifest_path"].as_str().unwrap_or("?"),
                store.display()
            );
        }
        return Ok(o);
    }

    if let Some((file, p)) = preds.iter().find(|(_, p)| p.prediction_id == id) {
        let backed: Vec<&str> = certs
            .iter()
            .filter(|(_, c)| {
                c.verdict == CertVerdict::Certified && p.erd.all_ids().any(|i| c.covers(i))
            })
            .map(|(_, c)| c.certificate_id.as_str())
            .collect();
        let _ = writeln!(o, "TRACE {id}  (GENERATED — not a fact)");
        let _ = writeln!(o, "  file           predictions/{file}");
        let _ = writeln!(
            o,
            "  integrity      {}",
            match p.verify() {
                Ok(()) => "OK".to_string(),
                Err(e) => format!("TAMPERED: {e}"),
            }
        );
        let _ = writeln!(o, "  question       {}", p.question);
        let _ = writeln!(
            o,
            "  erd            {}  entities {:?}  relations {:?}  graph {}",
            p.erd.graph, p.erd.entity_ids, p.erd.relation_ids, p.erd.graph_sha256
        );
        let _ = writeln!(o, "  produced by    {}", bin_line(&p.binary));
        let _ = writeln!(
            o,
            "  model          {}  replay={}  request {}  response {}",
            p.model, p.replay, p.request_sha256, p.response_sha256
        );
        let _ = writeln!(o, "  staged in      concepts/{}", p.concept);
        let _ = writeln!(
            o,
            "  status         {} (provenance {:?})",
            p.status, p.provenance
        );
        let _ = writeln!(
            o,
            "  certificates   {}",
            if backed.is_empty() {
                "none cover these ERD ids — remains a prediction".to_string()
            } else {
                format!(
                    "{backed:?} back some of these ids; the prediction itself stays uncertified"
                )
            }
        );
        for n in &p.notes {
            let _ = writeln!(o, "  note           {n}");
        }
        return Ok(o);
    }

    let covering: Vec<&(String, Certificate)> =
        certs.iter().filter(|(_, c)| c.covers(id)).collect();
    let pcover: Vec<&(String, Prediction)> = preds
        .iter()
        .filter(|(_, p)| p.erd.all_ids().any(|i| i == id))
        .collect();
    if covering.is_empty() && pcover.is_empty() {
        return Err(format!(
            "`{id}` is not a certificate id, prediction id, or covered ERD id in {}",
            store.display()
        ));
    }
    let _ = writeln!(o, "TRACE ERD element {id}");
    for (f, c) in &covering {
        let _ = writeln!(
            o,
            "  certificate    {}  {:?}/{:?}  by {}@{} ({})  certificates/{f}",
            c.certificate_id,
            c.verdict,
            c.provenance,
            c.binary.name,
            c.binary.version,
            c.binary.git_commit
        );
        let _ = writeln!(o, "                 \"{}\"", c.claim.text);
    }
    for (f, p) in &pcover {
        let _ = writeln!(
            o,
            "  prediction     {}  GENERATED/{}  by {}@{}  model {}  predictions/{f}",
            p.prediction_id, p.status, p.binary.name, p.binary.version, p.model
        );
    }
    let fact = covering
        .iter()
        .any(|(_, c)| c.verdict == CertVerdict::Certified && c.verify().is_ok());
    let _ = writeln!(
        o,
        "  fact?          {}",
        if fact {
            "yes — backed by a verified certified certificate"
        } else {
            "no — no verified certified certificate covers it"
        }
    );
    let _ = writeln!(
        o,
        "  explain more   opgrok-m1 trace <certificate-id> --store {}",
        store.display()
    );
    Ok(o)
}
