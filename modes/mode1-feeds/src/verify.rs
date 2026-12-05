//! Claim verification. One claim in, one sealed [`Certificate`] out — always, even
//! when the answer is `inconclusive`.

use crate::feed::{parse_csv, FeedManifest};
use crate::intake::*;
use opgrok_circuit_artifact::cert::*;
use opgrok_circuit_artifact::{sha256_tag, Envelope, Mode};
use opgrok_mode2_runtime::s0::{appdef as s0appdef, pack as s0pack, suite as s0suite};
use opgrok_mode2_runtime::{graph as m2graph, sim as m2sim};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

pub struct Context<'a> {
    pub binary: BinaryInfo,
    pub manifest: &'a FeedManifest,
    pub manifest_dir: &'a Path,
    pub intake: &'a IntakeDigest,
    pub intake_digest: &'a str,
    pub graph_source: &'a str,
    pub graph_bytes: &'a [u8],
    pub graph: &'a Value,
    pub now: String,
}

pub struct Verified {
    pub certificate: Certificate,
    /// Mode 2 envelopes produced while verifying (stored next to the certificate).
    pub mode2_envelopes: Vec<Envelope>,
}

struct Steps(Vec<MethodStep>);

impl Steps {
    fn push(&mut self, op: &str, detail: impl Into<String>, ok: bool) {
        let seq = self.0.len() as u32 + 1;
        self.0.push(MethodStep {
            seq,
            op: op.into(),
            detail: detail.into(),
            ok,
        });
    }
}

fn graph_ids(g: &Value) -> BTreeSet<String> {
    let mut s = BTreeSet::new();
    for k in ["nodes", "edges"] {
        for x in g[k].as_array().into_iter().flatten() {
            if let Some(id) = x["id"].as_str() {
                s.insert(id.to_string());
            }
        }
    }
    s
}

pub fn app_id(g: &Value) -> String {
    g.get("app")
        .or_else(|| g.get("appId"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string()
}

pub fn verify_claim(ctx: &Context, claim: &IntakeClaim) -> Result<Verified, String> {
    let mut steps = Steps(Vec::new());
    let mut envs = Vec::new();
    let graph_sha = sha256_tag(ctx.graph_bytes);
    let erd = ErdRef {
        graph: app_id(ctx.graph),
        graph_source: ctx.graph_source.into(),
        graph_sha256: graph_sha.clone(),
        entity_ids: claim.entity_ids.clone(),
        relation_ids: claim.relation_ids.clone(),
    };
    let ids = graph_ids(ctx.graph);
    let missing: Vec<&String> = erd.all_ids().filter(|i| !ids.contains(*i)).collect();
    steps.push(
        "erd.resolve",
        if missing.is_empty() {
            format!(
                "{} ERD id(s) resolve in {}",
                erd.all_ids().count(),
                erd.graph
            )
        } else {
            format!("missing ERD ids {missing:?}")
        },
        missing.is_empty(),
    );

    let (source, provenance, method_id, verdict, result, mode2_calls) = if !missing.is_empty() {
        (
            SourceRef {
                kind: "system".into(),
                id: "erd-graph".into(),
                uri: ctx.graph_source.into(),
                version: "-".into(),
                sha256: graph_sha.clone(),
            },
            Provenance::Core,
            "erd.resolve.v1".to_string(),
            CertVerdict::Inconclusive,
            json!({"reason": "claim names ERD ids that are not in the graph", "missing": missing}),
            vec![],
        )
    } else {
        match claim.kind {
            ClaimKind::DatasetEquals => dataset_equals(ctx, claim, &mut steps)?,
            ClaimKind::GraphStructure => {
                let p: GraphStructureParams =
                    serde_json::from_value(claim.params.clone()).map_err(|e| e.to_string())?;
                let env = m2graph::validate(ctx.graph_source, ctx.graph_bytes, &[])?;
                steps.push(
                    "mode2.call",
                    format!(
                        "{} {} -> {:?} {}",
                        env.circuit_id, env.circuit_version, env.verdict, env.content_hash
                    ),
                    true,
                );
                let required: Vec<&str> = if p.require.is_empty() {
                    env.constraints
                        .iter()
                        .map(|c| c.constraint_id.as_str())
                        .collect()
                } else {
                    p.require.iter().map(String::as_str).collect()
                };
                let mut all = true;
                let mut detail = Vec::new();
                for r in &required {
                    let hold = env
                        .constraints
                        .iter()
                        .find(|c| c.constraint_id == *r)
                        .map(|c| c.holds);
                    let ok = hold == Some(true);
                    all &= ok;
                    detail.push(json!({"constraint": r, "holds": hold}));
                    steps.push(
                        "constraint.check",
                        format!(
                            "{r}: {}",
                            match hold {
                                Some(true) => "holds",
                                Some(false) => "FAILS",
                                None => "unknown constraint",
                            }
                        ),
                        ok,
                    );
                }
                let call = Mode2Call {
                    circuit_id: env.circuit_id.clone(),
                    circuit_version: env.circuit_version.clone(),
                    envelope_hash: env.content_hash.clone(),
                };
                let out = json!({"constraints": detail, "node_count": env.output["node_count"], "edge_count": env.output["edge_count"]});
                envs.push(env);
                (
                    SourceRef {
                        kind: "system".into(),
                        id: "erd-graph".into(),
                        uri: ctx.graph_source.into(),
                        version: ctx
                            .graph
                            .get("specVersion")
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "-".into()),
                        sha256: graph_sha.clone(),
                    },
                    Provenance::Core,
                    "graph_structure.v1".to_string(),
                    if all {
                        CertVerdict::Certified
                    } else {
                        CertVerdict::Refuted
                    },
                    out,
                    vec![call],
                )
            }
            ClaimKind::RuleHolds | ClaimKind::PackVerifies | ClaimKind::GrammarConforms => {
                let r = match claim.kind {
                    ClaimKind::RuleHolds => rule_holds(ctx, claim, &mut steps, &mut envs),
                    ClaimKind::PackVerifies => pack_verifies(ctx, claim, &mut steps, &mut envs),
                    _ => grammar_conforms(ctx, claim, &mut steps, &mut envs),
                };
                // An unreadable app definition, graph or pack is like an unreachable source:
                // the claim is inconclusive, never certified, and the run continues.
                r.unwrap_or_else(|e| {
                    steps.push("s0.inputs", format!("cannot run: {e}"), false);
                    (
                        SourceRef {
                            kind: "system".into(),
                            id: "app-definition".into(),
                            uri: "-".into(),
                            version: "-".into(),
                            sha256: "-".into(),
                        },
                        Provenance::Core,
                        format!(
                            "{}.v1",
                            serde_json::to_value(claim.kind)
                                .ok()
                                .and_then(|v| v.as_str().map(String::from))
                                .unwrap_or_default()
                        ),
                        CertVerdict::Inconclusive,
                        json!({"error": e}),
                        vec![],
                    )
                })
            }
            ClaimKind::FeedRecordEquals => {
                steps.push(
                    "feed_record_equals",
                    "type defined; verification needs m1.feed.http (S1, not built): no fetch is made",
                    false,
                );
                (
                    SourceRef {
                        kind: "feed".into(),
                        id: claim.feed.clone().unwrap_or_default(),
                        uri: "-".into(),
                        version: "-".into(),
                        sha256: "-".into(),
                    },
                    Provenance::Core,
                    "feed_record_equals.v0".to_string(),
                    CertVerdict::Inconclusive,
                    json!({"reason": "feed_record_equals is defined but not implemented until m1.feed.http (S1); nothing was fetched", "params": claim.params}),
                    vec![],
                )
            }
            ClaimKind::SimPrediction => {
                let p: SimPredictionParams =
                    serde_json::from_value(claim.params.clone()).map_err(|e| e.to_string())?;
                let env = m2sim::simulate(&p.osc)?;
                steps.push(
                    "mode2.call",
                    format!(
                        "{} {} -> {:?} {}",
                        env.circuit_id, env.circuit_version, env.verdict, env.content_hash
                    ),
                    true,
                );
                let observed = env.output.pointer(&p.pointer).and_then(Value::as_f64);
                let (verdict, ok) = match observed {
                    None => (CertVerdict::Inconclusive, false),
                    Some(x) => {
                        let ok = match p.op {
                            PredOp::Le => x <= p.value,
                            PredOp::Ge => x >= p.value,
                            PredOp::AbsLe => x.abs() <= p.value,
                        };
                        (
                            if ok {
                                CertVerdict::Certified
                            } else {
                                CertVerdict::Refuted
                            },
                            ok,
                        )
                    }
                };
                steps.push(
                    "predicate",
                    format!(
                        "{} {:?} {} with observed {:?}",
                        p.pointer, p.op, p.value, observed
                    ),
                    ok,
                );
                let call = Mode2Call {
                    circuit_id: env.circuit_id.clone(),
                    circuit_version: env.circuit_version.clone(),
                    envelope_hash: env.content_hash.clone(),
                };
                let src = SourceRef {
                    kind: "simulation".into(),
                    id: env.circuit_id.clone(),
                    uri: "modes/mode2-runtime".into(),
                    version: env.circuit_version.clone(),
                    sha256: env.content_hash.clone(),
                };
                envs.push(env);
                (
                    src,
                    Provenance::Simulated,
                    "sim_prediction.v1".to_string(),
                    verdict,
                    json!({"pointer": p.pointer, "observed": observed, "op": p.op, "value": p.value}),
                    vec![call],
                )
            }
        }
    };

    let cert = Certificate {
        spec: CERTIFICATE_SPEC.into(),
        certificate_id: String::new(),
        claim: ClaimRef {
            claim_id: claim.claim_id.clone(),
            text: claim.text.clone(),
            kind: serde_json::to_value(claim.kind)
                .unwrap()
                .as_str()
                .unwrap_or("")
                .into(),
        },
        erd,
        intake: IntakeRef {
            intake_id: ctx.intake.intake_id.clone(),
            schema: INTAKE_SPEC.into(),
            digest_sha256: ctx.intake_digest.into(),
        },
        source: source.clone(),
        binary: ctx.binary.clone(),
        method: Method {
            id: method_id,
            steps: steps.0,
            mode2_calls,
        },
        result,
        verdict,
        provenance,
        timestamps: Timestamps {
            issued_at: ctx.now.clone(),
            intake_observed_at: ctx.intake.observed_at.clone(),
            source_as_of: ctx
                .manifest
                .feeds
                .iter()
                .find(|f| f.id == source.id)
                .map(|f| f.as_of.clone())
                .unwrap_or_default(),
        },
        certificate_sha256: String::new(),
    }
    .seal()
    .map_err(|e| e.to_string())?;
    Ok(Verified {
        certificate: cert,
        mode2_envelopes: envs,
    })
}

fn s0_input(ctx: &Context, docs: &str, app: &str) -> s0suite::SuiteInput {
    s0suite::SuiteInput {
        app: app.to_string(),
        docs: ctx.manifest_dir.join(docs),
        ..Default::default()
    }
}

fn opt_path(ctx: &Context, p: &Option<String>) -> Option<std::path::PathBuf> {
    p.as_ref().map(|x| ctx.manifest_dir.join(x))
}

fn record_call(env: &Envelope, steps: &mut Steps) -> Mode2Call {
    steps.push(
        "mode2.call",
        format!(
            "{} {} -> {:?} {}",
            env.circuit_id, env.circuit_version, env.verdict, env.content_hash
        ),
        true,
    );
    Mode2Call {
        circuit_id: env.circuit_id.clone(),
        circuit_version: env.circuit_version.clone(),
        envelope_hash: env.content_hash.clone(),
    }
}

fn definition_source(i: &s0suite::SuiteInput, docs_as_written: &str) -> SourceRef {
    let def = s0appdef::AppDef::load(&i.docs, &i.app).ok();
    SourceRef {
        kind: "system".into(),
        id: format!("app-definition:{}", i.app),
        uri: docs_as_written.to_string(),
        version: def
            .as_ref()
            .and_then(|d| d.profile)
            .map(|p| p.tag().to_string())
            .unwrap_or_else(|| "-".into()),
        sha256: def.map(|d| d.digest()).unwrap_or_else(|| "-".into()),
    }
}

/// `rule_holds`: an S0 circuit on a local fixture gives the expected verdict.
fn rule_holds(
    ctx: &Context,
    claim: &IntakeClaim,
    steps: &mut Steps,
    envs: &mut Vec<Envelope>,
) -> Result<Outcome, String> {
    let p: RuleHoldsParams =
        serde_json::from_value(claim.params.clone()).map_err(|e| e.to_string())?;
    let mut i = s0_input(ctx, &p.docs, &p.app);
    i.graph = opt_path(ctx, &p.graph);
    i.letter = opt_path(ctx, &p.letter);
    i.sources_dir = opt_path(ctx, &p.sources);
    i.overlay = opt_path(ctx, &p.overlay);
    let intake_graph =
        opgrok_mode2_runtime::s0::GraphIn::from_bytes(ctx.graph_source, ctx.graph_bytes)?;
    let env = s0suite::run_one(
        &p.circuit,
        &i,
        if i.graph.is_none() {
            Some(&intake_graph)
        } else {
            None
        },
    )?;
    let call = record_call(&env, steps);
    let verdict_s = if env.verdict == opgrok_circuit_artifact::Verdict::Pass {
        "PASS"
    } else {
        "FAIL"
    };
    let failing: BTreeSet<String> = env
        .constraints
        .iter()
        .filter(|c| !c.holds)
        .map(|c| c.constraint_id.clone())
        .collect();
    let mut ok = verdict_s == p.expect;
    steps.push(
        "verdict.compare",
        format!("{} gave {verdict_s}, expected {}", env.circuit_id, p.expect),
        ok,
    );
    if !p.constraints.is_empty() {
        let want: BTreeSet<String> = p.constraints.iter().cloned().collect();
        let c_ok = if p.expect == "FAIL" {
            failing == want
        } else {
            want.iter().all(|c| {
                env.constraints
                    .iter()
                    .any(|x| &x.constraint_id == c && x.holds)
            })
        };
        steps.push(
            "constraint.compare",
            format!(
                "expected {} {:?}; failing {:?}",
                if p.expect == "FAIL" {
                    "failing"
                } else {
                    "holding"
                },
                want,
                failing
            ),
            c_ok,
        );
        ok &= c_ok;
    }
    let src = definition_source(&i, &p.docs);
    let out = json!({"circuit": env.circuit_id, "verdict": verdict_s, "expect": p.expect, "failing": failing, "findings": env.output["findings"].as_array().map(|a| a.len()).unwrap_or(0)});
    envs.push(env);
    Ok((
        src,
        Provenance::Core,
        "rule_holds.v1".into(),
        if ok {
            CertVerdict::Certified
        } else {
            CertVerdict::Refuted
        },
        out,
        vec![call],
    ))
}

/// `pack_verifies`: `m2.pack.verify` passes on the named certificate.
fn pack_verifies(
    ctx: &Context,
    claim: &IntakeClaim,
    steps: &mut Steps,
    envs: &mut Vec<Envelope>,
) -> Result<Outcome, String> {
    let p: PackVerifiesParams =
        serde_json::from_value(claim.params.clone()).map_err(|e| e.to_string())?;
    let cert = ctx.manifest_dir.join(&p.certificate);
    let input = s0pack::PackInput {
        label: p.certificate.clone(),
        cert: cert.clone(),
        tamper: p
            .tamper
            .as_ref()
            .map(|t| (t.member.clone(), ctx.manifest_dir.join(&t.path))),
        legacy: p.legacy.iter().map(|l| ctx.manifest_dir.join(l)).collect(),
    };
    let docs = cert.parent().map(|x| x.to_path_buf()).unwrap_or_default();
    let env = s0pack::run(&p.app, &docs, &[input])?;
    let call = record_call(&env, steps);
    let ok = env.verdict == opgrok_circuit_artifact::Verdict::Pass;
    steps.push("pack.verdict", format!("{:?}", env.verdict), ok);
    let sha = std::fs::read(&cert)
        .map(|b| sha256_tag(&b))
        .unwrap_or_else(|_| "-".into());
    let out = json!({"packs": env.output["packs"], "legacy": env.output["legacy"], "failing": env.constraints.iter().filter(|c| !c.holds).map(|c| c.constraint_id.clone()).collect::<Vec<_>>()});
    envs.push(env);
    Ok((
        SourceRef {
            kind: "system".into(),
            id: "pack-certificate".into(),
            uri: p.certificate.clone(),
            version: "-".into(),
            sha256: sha,
        },
        Provenance::Core,
        "pack_verifies.v1".into(),
        if ok {
            CertVerdict::Certified
        } else {
            CertVerdict::Refuted
        },
        out,
        vec![call],
    ))
}

/// `grammar_conforms`: the intake's ERD graph speaks the app definition's grammar.
fn grammar_conforms(
    ctx: &Context,
    claim: &IntakeClaim,
    steps: &mut Steps,
    envs: &mut Vec<Envelope>,
) -> Result<Outcome, String> {
    let p: GrammarConformsParams =
        serde_json::from_value(claim.params.clone()).map_err(|e| e.to_string())?;
    let mut i = s0_input(ctx, &p.docs, &p.app);
    i.overlay = opt_path(ctx, &p.overlay);
    let g = opgrok_mode2_runtime::s0::GraphIn::from_bytes(ctx.graph_source, ctx.graph_bytes)?;
    let env = s0suite::run_one(opgrok_mode2_runtime::s0::grammar::CIRCUIT_ID, &i, Some(&g))?;
    let call = record_call(&env, steps);
    let required: Vec<String> = if p.require.is_empty() {
        env.constraints
            .iter()
            .map(|c| c.constraint_id.clone())
            .collect()
    } else {
        p.require.clone()
    };
    let mut all = true;
    let mut detail = Vec::new();
    for r in &required {
        let hold = env
            .constraints
            .iter()
            .find(|c| &c.constraint_id == r)
            .map(|c| c.holds);
        let ok = hold == Some(true);
        all &= ok;
        detail.push(json!({"constraint": r, "holds": hold}));
        steps.push(
            "constraint.check",
            format!(
                "{r}: {}",
                match hold {
                    Some(true) => "holds",
                    Some(false) => "FAILS",
                    None => "unknown constraint",
                }
            ),
            ok,
        );
    }
    let src = definition_source(&i, &p.docs);
    let out = json!({"constraints": detail, "findings": env.output["findings"].as_array().map(|a| a.len()).unwrap_or(0)});
    envs.push(env);
    Ok((
        src,
        Provenance::Core,
        "grammar_conforms.v1".into(),
        if all {
            CertVerdict::Certified
        } else {
            CertVerdict::Refuted
        },
        out,
        vec![call],
    ))
}

type Outcome = (
    SourceRef,
    Provenance,
    String,
    CertVerdict,
    Value,
    Vec<Mode2Call>,
);

fn dataset_equals(
    ctx: &Context,
    claim: &IntakeClaim,
    steps: &mut Steps,
) -> Result<Outcome, String> {
    let p: DatasetEqualsParams =
        serde_json::from_value(claim.params.clone()).map_err(|e| e.to_string())?;
    let feed_id = claim.feed.clone().unwrap_or_default();
    let feed = ctx
        .manifest
        .open(&feed_id, ctx.manifest_dir)
        .map_err(|e| e.to_string())?;
    let d = feed.descriptor().clone();
    let src = SourceRef {
        kind: d.kind.clone(),
        id: d.id.clone(),
        uri: d.uri.clone(),
        version: d.version.clone(),
        sha256: d.sha256.clone(),
    };
    let bytes = match feed.fetch() {
        Ok(b) => {
            steps.push(
                "feed.fetch",
                format!(
                    "{} {} bytes, pin {} verified",
                    d.id,
                    b.bytes.len(),
                    b.sha256
                ),
                true,
            );
            b
        }
        Err(e) => {
            steps.push("feed.fetch", e.to_string(), false);
            return Ok((
                src,
                Provenance::Source,
                "dataset_equals.v1".into(),
                CertVerdict::Inconclusive,
                json!({"reason": e.to_string()}),
                vec![],
            ));
        }
    };
    let rows = parse_csv(&bytes.bytes, &d.record_schema).map_err(|e| e.to_string())?;
    steps.push(
        "dataset.parse",
        format!(
            "{} rows typed against {} v{}",
            rows.len(),
            d.record_schema.id,
            d.record_schema.version
        ),
        true,
    );
    let hits: Vec<_> = rows
        .iter()
        .filter(|r| {
            p.match_
                .iter()
                .all(|(k, v)| r.get(k).and_then(Value::as_str) == Some(v.as_str()))
        })
        .collect();
    steps.push(
        "dataset.match",
        format!("{} row(s) match {:?}", hits.len(), p.match_),
        hits.len() == 1,
    );
    if hits.len() != 1 {
        return Ok((
            src,
            Provenance::Source,
            "dataset_equals.v1".into(),
            CertVerdict::Inconclusive,
            json!({"reason": if hits.is_empty() { "no matching row" } else { "ambiguous: several rows match" }, "matches": hits.len()}),
            vec![],
        ));
    }
    let observed = hits[0].get(&p.field).cloned().unwrap_or(Value::Null);
    let equal = match (&p.expected, &observed) {
        (Value::Number(a), Value::Number(b)) => {
            (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() <= p.tolerance
        }
        (Value::Number(a), Value::String(b)) => b
            .parse::<f64>()
            .map(|b| (a.as_f64().unwrap() - b).abs() <= p.tolerance)
            .unwrap_or(false),
        (a, b) => a == b,
    };
    steps.push(
        "compare",
        format!(
            "field `{}`: expected {} observed {} (tolerance {})",
            p.field, p.expected, observed, p.tolerance
        ),
        equal,
    );
    Ok((
        src,
        Provenance::Source,
        "dataset_equals.v1".into(),
        if equal {
            CertVerdict::Certified
        } else {
            CertVerdict::Refuted
        },
        json!({"field": p.field, "expected": p.expected, "observed": observed, "row": hits[0]}),
        vec![],
    ))
}

/// Mode check helper used by tests and the binary.
pub fn binary_info() -> BinaryInfo {
    BinaryInfo::current(
        crate::BINARY_NAME,
        crate::BINARY_VERSION,
        Mode::Mode1Feed,
        crate::GIT_COMMIT,
    )
}
