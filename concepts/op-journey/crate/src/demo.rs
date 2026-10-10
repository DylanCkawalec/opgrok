//! Demo A from CONCEPT-PACK §7: "The Lighthouse" film previs. Frame/image bytes are stand-ins
//! (sha256 of a label) so the fixture is deterministic without a GPU.
use crate::model::*;
use crate::seal::sha256_hex;

pub fn h(label: &str) -> Sha {
    sha256_hex(format!("op-journey-demo:{label}").as_bytes())
}

fn gen(label: &str, parents: &[&str], refs: Vec<String>, prompt: &str, seed: u64) -> ImageAsset {
    ImageAsset {
        sha256: h(label),
        origin: AssetOrigin::Generated,
        parents: parents.iter().map(|p| h(p)).collect(),
        model: Some("flux.1-schnell@local".into()),
        seed: Some(seed),
        prompt: Some(prompt.into()),
        refs,
        license: License::CommercialOk,
        license_source_url: Some("https://huggingface.co/black-forest-labs/FLUX.1-schnell".into()),
    }
}

pub fn lighthouse() -> Story {
    let photo = ImageAsset {
        sha256: h("photo"),
        origin: AssetOrigin::Uploaded,
        parents: vec![],
        model: None,
        seed: None,
        prompt: None,
        refs: vec![],
        license: License::CommercialOk,
        license_source_url: Some("user-owned upload".into()),
    };
    let sketch = ImageAsset {
        sha256: h("keeper-sketch"),
        origin: AssetOrigin::Uploaded,
        ..photo.clone()
    };
    let loc = Anchor::new(
        "lighthouse",
        AnchorKind::Location,
        "The Lighthouse",
        "White tower, red lamp room, basalt cliff, dusk.",
        vec![h("photo")],
    );
    let chr = Anchor::new(
        "keeper",
        AnchorKind::Character,
        "The Keeper",
        "Old keeper, grey beard, yellow oilskin.",
        vec![h("keeper-sketch")],
    );
    let (l, c) = (loc.ref_key(), chr.ref_key());
    let keeper = gen(
        "keeper",
        &["keeper-sketch", "photo"],
        vec![c.clone(), l.clone()],
        "the keeper at the door at dusk",
        7,
    );
    let f = |n: &str, p: &[&str], s| gen(n, p, vec![l.clone(), c.clone()], n, s);
    let assets = vec![
        photo,
        sketch,
        keeper,
        f("s1-start", &["photo"], 11),
        f("s1-end", &["s1-start"], 12),
        f("s2-end", &["s1-end"], 21),
        f("s3-start", &["keeper"], 31),
        f("s3-end", &["s3-start"], 32),
    ];
    let spec = |a: &str, lens, mv: &str, d, s: &str, e: &str| {
        Some(ShotSpec {
            angle: a.into(),
            lens_mm: lens,
            movement: mv.into(),
            duration_ms: d,
            start_frame_sha: h(s),
            end_frame_sha: h(e),
        })
    };
    let shot = |id: &str, lane: &str, t, sp, cut, note: Option<&str>| Shot {
        id: id.into(),
        lane_id: lane.into(),
        scene_id: Some("sc1".into()),
        t_start_ms: t,
        spec: sp,
        cut_before: cut,
        note: note.map(Into::into),
        layout_hint: None,
    };
    let lanes = vec![
        Lane {
            id: "action".into(),
            kind: LaneKind::Action,
            name: "Action".into(),
            order: 0,
        },
        Lane {
            id: "dialogue".into(),
            kind: LaneKind::Dialogue,
            name: "Dialogue".into(),
            order: 1,
        },
        Lane {
            id: "notes".into(),
            kind: LaneKind::Notes,
            name: "Notes".into(),
            order: 2,
        },
    ];
    let shots = vec![
        shot(
            "s1",
            "action",
            0,
            spec("wide", 24, "slow push", 4000, "s1-start", "s1-end"),
            false,
            None,
        ),
        shot(
            "s2",
            "action",
            4000,
            spec("wide", 35, "static", 3000, "s1-end", "s2-end"),
            false,
            Some("Next Second from s1"),
        ),
        shot(
            "s3",
            "action",
            7000,
            spec("close", 85, "static", 2500, "s3-start", "s3-end"),
            true,
            Some("CUT TO keeper"),
        ),
        shot(
            "d1",
            "dialogue",
            7000,
            None,
            false,
            Some("KEEPER: Not tonight."),
        ),
        shot(
            "n1",
            "notes",
            0,
            None,
            false,
            Some("Golden hour; lamp not yet lit"),
        ),
    ];
    Story {
        id: "lighthouse".into(),
        title: "The Lighthouse".into(),
        kind: StoryKind::Film,
        logline: "A keeper refuses to light the lamp on the last night.".into(),
        starting_scene_sha: Some(h("photo")),
        assets,
        anchors: vec![chr, loc],
        storyboard: Storyboard { lanes, shots },
        screenplay: vec![ScreenplayScene {
            id: "sc1".into(),
            heading: "EXT. LIGHTHOUSE - DUSK".into(),
            beats: vec![
                Beat {
                    id: "b1".into(),
                    action: "The tower stands against a bruised sky. We push in.".into(),
                    shot_ids: vec!["s1".into(), "s2".into()],
                    dialogue: vec![],
                    notes: vec![Note {
                        text: "Lamp dark".into(),
                    }],
                },
                Beat {
                    id: "b2".into(),
                    action: "The KEEPER watches from the door.".into(),
                    shot_ids: vec!["s3".into(), "d1".into()],
                    dialogue: vec![Dialogue {
                        character: "Keeper".into(),
                        parenthetical: Some("quiet".into()),
                        line: "Not tonight.".into(),
                    }],
                    notes: vec![],
                },
            ],
        }],
        directors_cuts: vec![DirectorsCut {
            id: "dc1".into(),
            name: "Previs v1".into(),
            shot_ids: vec!["s1".into(), "s2".into(), "s3".into()],
        }],
    }
}

/// Statement for shot s2 (chained from s1 by Next Second).
pub fn lighthouse_s2_statement() -> VideoStatement {
    VideoStatement {
        shot_id: "s2".into(),
        input_refs: vec![
            h("s1-end"),
            "anchor:lighthouse".into(),
            "anchor:keeper".into(),
        ],
        start_frame_sha: h("s1-end"),
        end_frame_sha: h("s2-end"),
        duration_ms: 3000,
        model: "wan2.2-flf2v@local".into(),
        seed: 21,
        expected: ExpectedOutput {
            width: 1280,
            height: 720,
            fps: 24,
            frame_count: 72,
            container: "mp4".into(),
            first_frame_sha: h("s1-end"),
            last_frame_sha: h("s2-end"),
        },
    }
}
