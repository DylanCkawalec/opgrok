//! `opgrok-m3` — supergrok-tracn Mode 3: a predicted response for specific ERD ids.
//!
//! ```text
//! opgrok-m3 predict --request R.json --store DIR --dry-run        # no call; prints the body (no key)
//! opgrok-m3 predict --request R.json --store DIR --replay reply.json  # parse a recorded reply
//! opgrok-m3 predict --request R.json --store DIR                  # live: macOS build with --features http only
//! ```
//! On Linux the live path does not exist (policy: xAI is never called on Linux).
//! Output is a Prediction: provenance=generated, status=uncertified. Never a fact.

use clap::{Parser, Subcommand};
use opgrok_circuit_artifact::cert::{
    now_rfc3339, BinaryInfo, ErdRef, Prediction, Provenance, PREDICTION_SPEC,
};
use opgrok_circuit_artifact::{
    canonical_json, sha256_tag, Envelope, FieldSpec, FieldType as T, Guidance, Mode, SchemaRef,
    Staging, Verdict,
};
use opgrok_mode3_xai::config::XaiConfig;
use opgrok_mode3_xai::contract::PredictionRequest;
use opgrok_mode3_xai::{BINARY_NAME, BINARY_VERSION, CIRCUIT_ID, GIT_COMMIT};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "opgrok-m3",
    version,
    about = "supergrok-tracn Mode 3: generated ERD predictions (never facts)"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Predict {
        #[arg(long)]
        request: PathBuf,
        #[arg(long)]
        store: PathBuf,
        #[arg(long, default_value_t = false)]
        dry_run: bool,
        /// Parse a recorded Chat Completions reply instead of calling xAI
        #[arg(long, conflicts_with = "dry_run")]
        replay: Option<PathBuf>,
        #[arg(long)]
        now: Option<String>,
    },
}

fn write_json(path: &Path, v: &impl serde::Serialize) -> Result<(), String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(
        path,
        serde_json::to_string_pretty(v).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| format!("write {}: {e}", path.display()))
}

fn schemas() -> (SchemaRef, SchemaRef) {
    (
        SchemaRef::new(
            "m3.xai.predict.input",
            1,
            vec![
                FieldSpec::req("request_id", T::String, ""),
                FieldSpec::req(
                    "concept",
                    T::String,
                    "bin-concept staging folder under concepts/",
                ),
                FieldSpec::req("graph_source", T::String, ""),
                FieldSpec::req("graph_sha256", T::String, ""),
                FieldSpec::req("targets", T::Array, "ERD ids predicted for"),
                FieldSpec::req("question", T::String, ""),
                FieldSpec::req(
                    "request_sha256",
                    T::String,
                    "sha256 of the canonical chat body",
                ),
                FieldSpec::req("transport", T::String, "dry-run | replay | live"),
            ],
        ),
        SchemaRef::new(
            "m3.xai.predict.output",
            1,
            vec![
                FieldSpec::req("prediction_id", T::String, ""),
                FieldSpec::req("target_ids", T::Array, ""),
                FieldSpec::req("predicted", T::Object, "GENERATED, not a fact"),
                FieldSpec::req("rationale", T::String, ""),
                FieldSpec::req("confidence", T::Number, "model self-report"),
                FieldSpec::opt(
                    "testable_by",
                    T::String,
                    "Mode 1 claim kind that could certify it",
                ),
                FieldSpec::req("provenance", T::String, "always generated"),
                FieldSpec::req("status", T::String, "always uncertified"),
            ],
        ),
    )
}

fn run(
    request: &Path,
    store: &Path,
    dry: bool,
    replay: Option<PathBuf>,
    now: Option<String>,
) -> Result<ExitCode, String> {
    let t0 = Instant::now();
    let raw =
        std::fs::read_to_string(request).map_err(|e| format!("read {}: {e}", request.display()))?;
    let req: PredictionRequest =
        serde_json::from_str(&raw).map_err(|e| format!("request schema: {e}"))?;
    let gpath = request.parent().unwrap_or(Path::new(".")).join(&req.graph);
    let gbytes =
        std::fs::read(&gpath).map_err(|e| format!("read graph {}: {e}", gpath.display()))?;
    let graph: Value = serde_json::from_slice(&gbytes).map_err(|e| e.to_string())?;
    req.check(&graph).map_err(|e| e.to_string())?;
    let cfg = XaiConfig::from_env();
    let body = req.chat_body(&graph, &cfg);
    let request_sha = sha256_tag(canonical_json(&body).as_bytes());
    let transport = if dry {
        "dry-run"
    } else if replay.is_some() {
        "replay"
    } else {
        "live"
    };

    let (i, o) = schemas();
    let mut env = Envelope::new(CIRCUIT_ID, BINARY_VERSION, Mode::Mode3Xai, i, o);
    env.staging = Some(Staging {
        concept: req.concept.clone(),
        status: "staged".into(),
    });
    env.telemetry.run_id = format!("m3-{}", req.request_id);
    env.telemetry.transition(
        "idle",
        "request_validated",
        t0.elapsed().as_micros() as u64,
        format!("{} target(s)", req.targets().len()),
    );
    env.input = json!({
        "request_id": req.request_id, "concept": req.concept, "graph_source": gpath.display().to_string(),
        "graph_sha256": sha256_tag(&gbytes), "targets": req.targets(), "question": req.question,
        "request_sha256": request_sha, "transport": transport,
    });

    if dry {
        env.verdict = Verdict::Dry;
        env.guidance = Guidance {
            summary: format!("DRY: no xAI call. Body for {} is {} bytes (key never included).", req.request_id, body.to_string().len()),
            next_actions: vec!["Live generation runs only in the macOS build (--features http, owner key). On Linux use --replay with a recorded fixture.".into()],
            read_first: vec![format!("concepts/{}/docs/schemas/BINARY.md", req.concept)],
        };
        let env = env.seal().map_err(|e| e.to_string())?;
        let path = store.join(format!(
            "envelopes/{}-{}.json",
            env.circuit_id,
            &env.content_hash[7..19]
        ));
        write_json(&path, &env)?;
        println!("{}", serde_json::to_string_pretty(&body).unwrap());
        eprintln!("DRY {} -> {}", env.content_hash, path.display());
        return Ok(ExitCode::SUCCESS);
    }

    let reply: Value = if let Some(rp) = &replay {
        let r = std::fs::read_to_string(rp).map_err(|e| format!("read {}: {e}", rp.display()))?;
        serde_json::from_str(&r).map_err(|e| format!("replay json: {e}"))?
    } else {
        live_call(&cfg, &body, &mut env.telemetry)?
    };
    let response_sha = sha256_tag(canonical_json(&reply).as_bytes());
    let (resp, model) = req.parse_reply(&reply).map_err(|e| e.to_string())?;
    env.telemetry.transition(
        "replied",
        "contract_ok",
        t0.elapsed().as_micros() as u64,
        format!("model {model}"),
    );

    let mut notes = vec![
        "GENERATED: a predicted response, not a fact. Backing requires a Mode 1 certificate."
            .to_string(),
    ];
    if let Some(rp) = &replay {
        notes.push(format!(
            "Replayed from {} — no xAI call was made for this record.",
            rp.display()
        ));
    }
    let pred = Prediction {
        spec: PREDICTION_SPEC.into(),
        prediction_id: String::new(),
        question: req.question.clone(),
        erd: ErdRef {
            graph: graph.get("app").or_else(|| graph.get("appId")).and_then(Value::as_str).unwrap_or("unknown").into(),
            graph_source: gpath.display().to_string(),
            graph_sha256: sha256_tag(&gbytes),
            entity_ids: req.entity_ids.iter().filter(|i| resp.target_ids.contains(i)).cloned().collect(),
            relation_ids: req.relation_ids.iter().filter(|i| resp.target_ids.contains(i)).cloned().collect(),
        },
        predicted: json!({"value": resp.predicted, "rationale": resp.rationale, "confidence": resp.confidence, "testable_by": resp.testable_by}),
        provenance: Provenance::Generated,
        status: "uncertified".into(),
        binary: BinaryInfo::current(BINARY_NAME, BINARY_VERSION, Mode::Mode3Xai, GIT_COMMIT),
        model: model.clone(),
        request_sha256: request_sha,
        response_sha256: response_sha,
        replay: replay.is_some(),
        concept: req.concept.clone(),
        created_at: now.unwrap_or_else(now_rfc3339),
        notes,
        prediction_sha256: String::new(),
    }
    .seal()?;
    write_json(
        &store.join(format!("predictions/{}.json", pred.prediction_id)),
        &pred,
    )?;

    env.output = json!({
        "prediction_id": pred.prediction_id, "target_ids": resp.target_ids, "predicted": resp.predicted,
        "rationale": resp.rationale, "confidence": resp.confidence, "testable_by": resp.testable_by,
        "provenance": "generated", "status": "uncertified",
    });
    // Replay made no external call: DRY. Live and contract-valid: PASS (contract, not truth).
    env.verdict = if replay.is_some() {
        Verdict::Dry
    } else {
        Verdict::Pass
    };
    env.guidance = Guidance {
        summary: format!("GENERATED prediction {} for {:?} — uncertified until a Mode 1 certificate covers these ids.", pred.prediction_id, resp.target_ids),
        next_actions: vec![match &resp.testable_by {
            Some(k) => format!("Write a `{k}` intake claim for {:?} and run `opgrok-m1 certify`.", resp.target_ids),
            None => "Decide whether a Mode 1 claim can test this; otherwise it stays a prediction.".into(),
        }],
        read_first: vec![format!("concepts/{}/docs/schemas/BINARY.md", req.concept)],
    };
    env.telemetry.wall_time_us = t0.elapsed().as_micros() as u64;
    let env = env.seal().map_err(|e| e.to_string())?;
    let path = store.join(format!(
        "envelopes/{}-{}.json",
        env.circuit_id,
        &env.content_hash[7..19]
    ));
    write_json(&path, &env)?;
    println!(
        "{}  GENERATED/uncertified  {:?}  model {}  -> predictions/{}.json",
        pred.prediction_id, resp.target_ids, model, pred.prediction_id
    );
    Ok(ExitCode::SUCCESS)
}

#[cfg(all(feature = "http", target_os = "macos"))]
fn live_call(
    cfg: &XaiConfig,
    body: &Value,
    tel: &mut opgrok_circuit_artifact::Telemetry,
) -> Result<Value, String> {
    use opgrok_mode3_xai::client::XaiClient;
    use opgrok_mode3_xai::limiter::{SystemClock, ThreadSleeper};
    use opgrok_mode3_xai::mac_live::UreqTransport;
    let mut c = XaiClient::new(
        cfg.clone(),
        UreqTransport,
        SystemClock::default(),
        ThreadSleeper,
    );
    c.chat(body, tel).map_err(|e| e.to_string())
}

#[cfg(not(all(feature = "http", target_os = "macos")))]
fn live_call(
    _cfg: &XaiConfig,
    _body: &Value,
    _tel: &mut opgrok_circuit_artifact::Telemetry,
) -> Result<Value, String> {
    Err("live xAI calls are disabled in this build: they exist only in the macOS build with --features http (policy: the xAI API is never called on Linux). Use --dry-run or --replay <recorded fixture>.".into())
}

fn main() -> ExitCode {
    match Cli::parse().cmd {
        Cmd::Predict {
            request,
            store,
            dry_run,
            replay,
            now,
        } => match run(&request, &store, dry_run, replay, now) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        },
    }
}
