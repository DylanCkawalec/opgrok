//! The seven rules, as pure functions returning typed errors.
use crate::model::*;
use crate::{board, seal};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RuleError {
    // Rule 1
    #[error("R1 no Starting Scene, but {count} generated asset(s)/shot(s) exist")]
    NoStartingScene { count: usize },
    #[error("R1 Starting Scene {0} does not resolve to an asset")]
    StartingSceneUnresolved(Sha),
    // Rule 2
    #[error("R2 generated asset {asset} references no anchor and not the Starting Scene")]
    Inconsistent { asset: Sha },
    #[error("R2 asset {asset} references unknown ref {reference}")]
    UnknownRef { asset: Sha, reference: String },
    #[error("R2 anchor {anchor} has no canonical image or an unresolved one ({sha})")]
    AnchorCanonical { anchor: String, sha: Sha },
    #[error("R2 anchor {anchor} version_sha is stale")]
    AnchorStale { anchor: String },
    #[error("R2 generated asset {asset} lacks model/seed/prompt")]
    GenerationUnrecorded { asset: Sha },
    // Rule 3
    #[error("R3 Next Second broken at shot {shot}: start {start} != previous end {prev_end} (mark a Cut to allow)")]
    NextSecond {
        shot: String,
        start: Sha,
        prev_end: Sha,
    },
    #[error("R3 shot {shot} frame {sha} does not resolve to an asset")]
    FrameUnresolved { shot: String, sha: Sha },
    // Rule 4
    #[error("R4 Yarn: asset {asset} parent {parent} does not resolve")]
    ParentUnresolved { asset: Sha, parent: Sha },
    #[error("R4 Yarn: provenance cycle through {0:?}")]
    Cycle(Vec<Sha>),
    #[error("R4 duplicate asset sha {0}")]
    DuplicateAsset(Sha),
    #[error("R4 malformed sha {0:?} (need 64 lowercase hex)")]
    BadSha(String),
    // Rule 5
    #[error("R5 licence gate: asset {asset} is {license:?} (only commercial_ok / commercial_with_attribution export; unknown fails closed)")]
    License { asset: Sha, license: License },
    // Rule 6
    #[error("R6 statement for unknown shot {0}")]
    StatementShot(String),
    #[error("R6 statement field {field} disagrees with shot spec")]
    StatementMismatch { field: &'static str },
    #[error("R6 statement invalid: {0}")]
    StatementInvalid(String),
    // Structure
    #[error("structure: {0}")]
    Structure(String),
}

pub fn is_sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn asset_index(story: &Story) -> BTreeMap<&str, &ImageAsset> {
    story
        .assets
        .iter()
        .map(|a| (a.sha256.as_str(), a))
        .collect()
}

/// Rule 1: a Starting Scene must exist (and resolve) before any generated asset or shot.
pub fn check_starting_scene(story: &Story) -> Result<(), RuleError> {
    let count = story
        .assets
        .iter()
        .filter(|a| a.origin == AssetOrigin::Generated)
        .count()
        + story
            .storyboard
            .shots
            .iter()
            .filter(|s| s.spec.is_some())
            .count();
    match &story.starting_scene_sha {
        None if count > 0 => Err(RuleError::NoStartingScene { count }),
        None => Ok(()),
        Some(s) if !asset_index(story).contains_key(s.as_str()) => {
            Err(RuleError::StartingSceneUnresolved(s.clone()))
        }
        Some(_) => Ok(()),
    }
}

/// Rule 2: every generated image references >= 1 anchor or the Starting Scene; anchors are well-formed.
pub fn check_consistency(story: &Story) -> Result<(), Vec<RuleError>> {
    let idx = asset_index(story);
    let mut errs = vec![];
    let anchors: BTreeMap<String, &Anchor> =
        story.anchors.iter().map(|a| (a.ref_key(), a)).collect();
    for a in &story.anchors {
        if a.canonical.is_empty() {
            errs.push(RuleError::AnchorCanonical {
                anchor: a.id.clone(),
                sha: String::new(),
            });
        }
        for c in &a.canonical {
            if !idx.contains_key(c.as_str()) {
                errs.push(RuleError::AnchorCanonical {
                    anchor: a.id.clone(),
                    sha: c.clone(),
                });
            }
        }
        if a.compute_version() != a.version_sha {
            errs.push(RuleError::AnchorStale {
                anchor: a.id.clone(),
            });
        }
    }
    let start = story.starting_scene_sha.as_deref();
    for asset in story
        .assets
        .iter()
        .filter(|a| a.origin == AssetOrigin::Generated)
    {
        if asset.model.is_none() || asset.seed.is_none() || asset.prompt.is_none() {
            errs.push(RuleError::GenerationUnrecorded {
                asset: asset.sha256.clone(),
            });
        }
        let mut grounded = false;
        for r in &asset.refs {
            if anchors.contains_key(r) || Some(r.as_str()) == start {
                grounded = true;
            } else if !idx.contains_key(r.as_str()) {
                errs.push(RuleError::UnknownRef {
                    asset: asset.sha256.clone(),
                    reference: r.clone(),
                });
            }
        }
        // The Starting Scene itself may be a generated image (Neon Market demo): it is the root.
        if !grounded && Some(asset.sha256.as_str()) != start {
            errs.push(RuleError::Inconsistent {
                asset: asset.sha256.clone(),
            });
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

/// Rule 3: Next Second. Within each lane, in time order, shot[i].start == shot[i-1].end unless Cut.
/// Frame shas must resolve to assets.
pub fn check_next_second(story: &Story) -> Result<(), Vec<RuleError>> {
    let idx = asset_index(story);
    let mut errs = vec![];
    for lane in &story.storyboard.lanes {
        let mut prev: Option<&ShotSpec> = None;
        for shot in board::lane_shots(&story.storyboard, &lane.id) {
            let Some(spec) = &shot.spec else { continue };
            for f in [&spec.start_frame_sha, &spec.end_frame_sha] {
                if !idx.contains_key(f.as_str()) {
                    errs.push(RuleError::FrameUnresolved {
                        shot: shot.id.clone(),
                        sha: f.clone(),
                    });
                }
            }
            if let Some(p) = prev {
                if !shot.cut_before && spec.start_frame_sha != p.end_frame_sha {
                    errs.push(RuleError::NextSecond {
                        shot: shot.id.clone(),
                        start: spec.start_frame_sha.clone(),
                        prev_end: p.end_frame_sha.clone(),
                    });
                }
            }
            prev = Some(spec);
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

/// Rule 4: Yarn. Shas well-formed and unique, every parent resolves, DAG acyclic (Kahn).
/// Returns a deterministic topological order (roots first, ties by sha).
pub fn check_yarn(assets: &[ImageAsset]) -> Result<Vec<Sha>, Vec<RuleError>> {
    let mut errs = vec![];
    let mut seen = BTreeSet::new();
    for a in assets {
        if !is_sha(&a.sha256) {
            errs.push(RuleError::BadSha(a.sha256.clone()));
        }
        if !seen.insert(a.sha256.as_str()) {
            errs.push(RuleError::DuplicateAsset(a.sha256.clone()));
        }
    }
    let mut indeg: BTreeMap<&str, usize> = seen.iter().map(|s| (*s, 0)).collect();
    let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for a in assets {
        for p in &a.parents {
            if !seen.contains(p.as_str()) {
                errs.push(RuleError::ParentUnresolved {
                    asset: a.sha256.clone(),
                    parent: p.clone(),
                });
                continue;
            }
            *indeg.get_mut(a.sha256.as_str()).unwrap() += 1;
            children
                .entry(p.as_str())
                .or_default()
                .push(a.sha256.as_str());
        }
    }
    let mut ready: BTreeSet<&str> = indeg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(s, _)| *s)
        .collect();
    let mut order = vec![];
    while let Some(n) = ready.pop_first() {
        order.push(n.to_string());
        for c in children.get(n).cloned().unwrap_or_default() {
            let d = indeg.get_mut(c).unwrap();
            *d -= 1;
            if *d == 0 {
                ready.insert(c);
            }
        }
    }
    if order.len() < indeg.len() {
        let cyc: Vec<Sha> = indeg
            .iter()
            .filter(|(_, d)| **d > 0)
            .map(|(s, _)| s.to_string())
            .collect();
        errs.push(RuleError::Cycle(cyc));
    }
    if errs.is_empty() {
        Ok(order)
    } else {
        Err(errs)
    }
}

/// Licence gate (part of Rule 5). Unknown fails closed.
pub fn check_licenses(story: &Story) -> Result<(), Vec<RuleError>> {
    let errs: Vec<_> = story
        .assets
        .iter()
        .filter(|a| !a.license.exportable())
        .map(|a| RuleError::License {
            asset: a.sha256.clone(),
            license: a.license,
        })
        .collect();
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

fn check_structure(story: &Story) -> Vec<RuleError> {
    let mut errs = vec![];
    let lanes: BTreeSet<&str> = story
        .storyboard
        .lanes
        .iter()
        .map(|l| l.id.as_str())
        .collect();
    let mut shot_ids = BTreeSet::new();
    for s in &story.storyboard.shots {
        if !lanes.contains(s.lane_id.as_str()) {
            errs.push(RuleError::Structure(format!(
                "shot {} on unknown lane {}",
                s.id, s.lane_id
            )));
        }
        if !shot_ids.insert(s.id.as_str()) {
            errs.push(RuleError::Structure(format!("duplicate shot id {}", s.id)));
        }
        if let Some(sp) = &s.spec {
            if sp.duration_ms == 0 {
                errs.push(RuleError::Structure(format!(
                    "shot {} duration_ms = 0",
                    s.id
                )));
            }
        }
    }
    let refs = story
        .screenplay
        .iter()
        .flat_map(|sc| sc.beats.iter().flat_map(|b| b.shot_ids.iter()))
        .chain(story.directors_cuts.iter().flat_map(|c| c.shot_ids.iter()));
    for id in refs {
        if !shot_ids.contains(id.as_str()) {
            errs.push(RuleError::Structure(format!(
                "reference to unknown shot {id}"
            )));
        }
    }
    errs
}

/// Run rules 1-4 + structure, collecting every error (no short-circuit).
pub fn validate_story(story: &Story) -> Vec<RuleError> {
    let mut errs = check_structure(story);
    if let Err(e) = check_starting_scene(story) {
        errs.push(e);
    }
    if let Err(e) = check_consistency(story) {
        errs.extend(e);
    }
    if let Err(e) = check_next_second(story) {
        errs.extend(e);
    }
    if let Err(e) = check_yarn(&story.assets) {
        errs.extend(e);
    }
    errs
}

pub const BUNDLE_SCHEMA: &str = "op-journey.story-bundle.v1";

/// Rule 5: Save Story gate. All rules + licence gate pass, then emit a sealed bundle.
/// Deterministic: assets sorted in Yarn topological order, anchors by id, shots by projection.
pub fn save_story(story: &Story) -> Result<StoryBundle, Vec<RuleError>> {
    let mut errs = validate_story(story);
    if story.starting_scene_sha.is_none() {
        errs.push(RuleError::NoStartingScene { count: 0 });
    }
    if let Err(e) = check_licenses(story) {
        errs.extend(e);
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let order = check_yarn(&story.assets).expect("validated");
    let idx = asset_index(story);
    let assets: Vec<ImageAsset> = order.iter().map(|s| idx[s.as_str()].clone()).collect();
    let mut anchors = story.anchors.clone();
    anchors.sort_by(|a, b| a.id.cmp(&b.id));
    let mut lanes = story.storyboard.lanes.clone();
    lanes.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
    let shots: Vec<Shot> = board::project(&story.storyboard)
        .into_iter()
        .map(|p| {
            let mut s = story
                .storyboard
                .shots
                .iter()
                .find(|s| s.id == p.shot_id)
                .unwrap()
                .clone();
            s.layout_hint = None;
            s
        })
        .collect();
    let attributions = assets
        .iter()
        .filter(|a| a.license == License::CommercialWithAttribution)
        .map(|a| {
            format!(
                "{} ({})",
                a.sha256,
                a.license_source_url
                    .as_deref()
                    .unwrap_or("source url missing")
            )
        })
        .collect();
    let mut b = StoryBundle {
        schema: BUNDLE_SCHEMA.into(),
        story_id: story.id.clone(),
        title: story.title.clone(),
        kind: story.kind,
        logline: story.logline.clone(),
        starting_scene_sha: story.starting_scene_sha.clone().unwrap(),
        anchors,
        assets,
        lanes,
        shots,
        screenplay: story.screenplay.clone(),
        directors_cuts: story.directors_cuts.clone(),
        attributions,
        seal: String::new(),
    };
    b.seal = seal::compute_seal(&b);
    Ok(b)
}

/// Ticket proving a statement was validated; a job runner must hold one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobTicket {
    pub statement_sha: Sha,
}

pub const MAX_CLIP_MS: u32 = 30_000;

/// Rule 6: validate the end-to-end statement against the story before a video job may run.
pub fn authorize_video_job(
    story: &Story,
    st: &VideoStatement,
) -> Result<JobTicket, Vec<RuleError>> {
    let mut errs = vec![];
    // The story must already be rule-clean (R1-R4) so the job cannot build on a broken base.
    errs.extend(validate_story(story));
    let idx = asset_index(story);
    let Some(shot) = story.storyboard.shots.iter().find(|s| s.id == st.shot_id) else {
        errs.push(RuleError::StatementShot(st.shot_id.clone()));
        return Err(errs);
    };
    let Some(spec) = &shot.spec else {
        errs.push(RuleError::StatementInvalid(format!(
            "shot {} has no ShotSpec",
            shot.id
        )));
        return Err(errs);
    };
    if st.start_frame_sha != spec.start_frame_sha {
        errs.push(RuleError::StatementMismatch {
            field: "start_frame_sha",
        });
    }
    if st.end_frame_sha != spec.end_frame_sha {
        errs.push(RuleError::StatementMismatch {
            field: "end_frame_sha",
        });
    }
    if st.duration_ms != spec.duration_ms {
        errs.push(RuleError::StatementMismatch {
            field: "duration_ms",
        });
    }
    if st.duration_ms == 0 || st.duration_ms > MAX_CLIP_MS {
        errs.push(RuleError::StatementInvalid(format!(
            "duration_ms {} outside 1..={MAX_CLIP_MS}",
            st.duration_ms
        )));
    }
    if st.model.trim().is_empty() {
        errs.push(RuleError::StatementInvalid("model empty".into()));
    }
    let e = &st.expected;
    if e.width == 0 || e.height == 0 || e.fps == 0 {
        errs.push(RuleError::StatementInvalid("expected dims/fps zero".into()));
    }
    let frames = (st.duration_ms as u64 * e.fps as u64).div_ceil(1000) as u32;
    if e.frame_count != frames {
        errs.push(RuleError::StatementInvalid(format!(
            "frame_count {} != ceil(duration*fps/1000) = {frames}",
            e.frame_count
        )));
    }
    if !matches!(e.container.as_str(), "mp4" | "webm") {
        errs.push(RuleError::StatementInvalid(format!(
            "container {}",
            e.container
        )));
    }
    if e.first_frame_sha != st.start_frame_sha {
        errs.push(RuleError::StatementMismatch {
            field: "expected.first_frame_sha",
        });
    }
    if e.last_frame_sha != st.end_frame_sha {
        errs.push(RuleError::StatementMismatch {
            field: "expected.last_frame_sha",
        });
    }
    let anchors: BTreeSet<String> = story.anchors.iter().map(|a| a.ref_key()).collect();
    let mut grounded = false;
    for r in &st.input_refs {
        if anchors.contains(r) || story.starting_scene_sha.as_deref() == Some(r) {
            grounded = true;
        } else if !idx.contains_key(r.as_str()) {
            errs.push(RuleError::StatementInvalid(format!(
                "input ref {r} unresolved"
            )));
        }
    }
    if !grounded {
        errs.push(RuleError::StatementInvalid(
            "input_refs has no anchor or Starting Scene".into(),
        ));
    }
    if !st.input_refs.contains(&st.start_frame_sha) {
        errs.push(RuleError::StatementInvalid(
            "input_refs must include the start frame".into(),
        ));
    }
    if errs.is_empty() {
        Ok(JobTicket {
            statement_sha: seal::sha256_canonical(st),
        })
    } else {
        Err(errs)
    }
}

/// Rule 6 + paywall: a paid video job needs a valid statement AND a billing hold for the same
/// idempotency key (the statement sha). Free/local models pass `None` quote only if the catalog
/// prices them at 0; an unpriced model fails closed in `billing_core::quote`.
#[allow(clippy::too_many_arguments)]
pub fn authorize_paid_video_job(
    story: &Story,
    st: &VideoStatement,
    ledger: &mut billing_core::Ledger,
    catalog: &[billing_core::PriceRow],
    policy: &billing_core::BudgetPolicy,
    spent_today: billing_core::Amount,
    confirmed: bool,
    now_ms: u64,
) -> Result<(JobTicket, billing_core::Quote), PaidJobError> {
    let ticket = authorize_video_job(story, st).map_err(PaidJobError::Rules)?;
    let (provider, sku) = st
        .model
        .split_once('/')
        .unwrap_or((st.model.as_str(), "video"));
    let secs = (st.duration_ms as i64 + 999) / 1000;
    let q = billing_core::quote(
        catalog,
        billing_core::App::OpJourney,
        &ticket.statement_sha,
        provider,
        sku,
        secs,
        now_ms,
    )
    .map_err(PaidJobError::Billing)?;
    ledger
        .hold(&q, policy, spent_today, confirmed)
        .map_err(PaidJobError::Billing)?;
    Ok((ticket, q))
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PaidJobError {
    #[error("rules: {0:?}")]
    Rules(Vec<RuleError>),
    #[error("billing: {0}")]
    Billing(billing_core::BillingError),
}
