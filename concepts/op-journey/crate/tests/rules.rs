use op_journey_core::demo::{h, lighthouse, lighthouse_s2_statement};
use op_journey_core::rules::*;
use op_journey_core::*;

fn has(errs: &[RuleError], f: impl Fn(&RuleError) -> bool) -> bool {
    errs.iter().any(f)
}

// Rule 1
#[test]
fn r1_pass() {
    assert!(check_starting_scene(&lighthouse()).is_ok());
}
#[test]
fn r1_fail_missing() {
    let mut s = lighthouse();
    s.starting_scene_sha = None;
    assert!(matches!(
        check_starting_scene(&s),
        Err(RuleError::NoStartingScene { .. })
    ));
}
#[test]
fn r1_fail_unresolved() {
    let mut s = lighthouse();
    s.starting_scene_sha = Some(h("nope"));
    assert!(matches!(
        check_starting_scene(&s),
        Err(RuleError::StartingSceneUnresolved(_))
    ));
}
#[test]
fn r1_empty_story_ok() {
    let mut s = lighthouse();
    s.starting_scene_sha = None;
    s.assets.clear();
    s.anchors.clear();
    s.storyboard.shots.clear();
    assert!(check_starting_scene(&s).is_ok());
}
// Rule 2
#[test]
fn r2_pass() {
    assert!(check_consistency(&lighthouse()).is_ok());
}
#[test]
fn r2_fail_ungrounded() {
    let mut s = lighthouse();
    s.assets[3].refs.clear();
    assert!(has(&check_consistency(&s).unwrap_err(), |e| matches!(
        e,
        RuleError::Inconsistent { .. }
    )));
}
#[test]
fn r2_starting_scene_ref_is_enough() {
    let mut s = lighthouse();
    s.assets[3].refs = vec![h("photo")];
    assert!(check_consistency(&s).is_ok());
}
#[test]
fn r2_fail_stale_anchor() {
    let mut s = lighthouse();
    s.anchors[0].bible.push_str(" changed");
    assert!(has(&check_consistency(&s).unwrap_err(), |e| matches!(
        e,
        RuleError::AnchorStale { .. }
    )));
}
#[test]
fn r2_fail_unknown_ref_and_unrecorded() {
    let mut s = lighthouse();
    s.assets[3].refs.push("anchor:ghost".into());
    s.assets[3].seed = None;
    let e = check_consistency(&s).unwrap_err();
    assert!(has(&e, |e| matches!(e, RuleError::UnknownRef { .. })));
    assert!(has(&e, |e| matches!(
        e,
        RuleError::GenerationUnrecorded { .. }
    )));
}
#[test]
fn r2_fail_anchor_canonical_unresolved() {
    let mut s = lighthouse();
    s.anchors[0] = Anchor::new(
        "keeper",
        AnchorKind::Character,
        "K",
        "b",
        vec![h("missing")],
    );
    assert!(has(&check_consistency(&s).unwrap_err(), |e| matches!(
        e,
        RuleError::AnchorCanonical { .. }
    )));
}
// Rule 3
#[test]
fn r3_pass() {
    assert!(check_next_second(&lighthouse()).is_ok());
}
#[test]
fn r3_fail_without_cut() {
    let mut s = lighthouse();
    s.storyboard.shots[2].cut_before = false;
    assert!(has(
        &check_next_second(&s).unwrap_err(),
        |e| matches!(e, RuleError::NextSecond { shot, .. } if shot == "s3")
    ));
}
#[test]
fn r3_fail_unresolved_frame() {
    let mut s = lighthouse();
    s.storyboard.shots[0].spec.as_mut().unwrap().start_frame_sha = h("zzz");
    assert!(has(&check_next_second(&s).unwrap_err(), |e| matches!(
        e,
        RuleError::FrameUnresolved { .. }
    )));
}
#[test]
fn r3_uses_time_not_vec_order() {
    let mut s = lighthouse();
    s.storyboard.shots.reverse();
    assert!(check_next_second(&s).is_ok());
}
// Rule 4
#[test]
fn r4_pass_topo_roots_first() {
    let order = check_yarn(&lighthouse().assets).unwrap();
    let pos = |l: &str| order.iter().position(|x| *x == h(l)).unwrap();
    assert!(
        pos("photo") < pos("s1-start")
            && pos("s1-start") < pos("s1-end")
            && pos("s1-end") < pos("s2-end")
    );
}
#[test]
fn r4_fail_cycle() {
    let mut s = lighthouse();
    s.assets[0].parents = vec![h("s2-end")];
    assert!(has(&check_yarn(&s.assets).unwrap_err(), |e| matches!(
        e,
        RuleError::Cycle(_)
    )));
}
#[test]
fn r4_fail_self_loop() {
    let mut s = lighthouse();
    s.assets[1].parents = vec![h("keeper-sketch")];
    assert!(has(&check_yarn(&s.assets).unwrap_err(), |e| matches!(
        e,
        RuleError::Cycle(_)
    )));
}
#[test]
fn r4_fail_unresolved_parent_dup_badsha() {
    let mut s = lighthouse();
    s.assets[2].parents.push(h("ghost"));
    let d = s.assets[0].clone();
    s.assets.push(d);
    s.assets[1].sha256 = "ABC".into();
    let e = check_yarn(&s.assets).unwrap_err();
    assert!(has(&e, |e| matches!(e, RuleError::ParentUnresolved { .. })));
    assert!(has(&e, |e| matches!(e, RuleError::DuplicateAsset(_))));
    assert!(has(&e, |e| matches!(e, RuleError::BadSha(_))));
}
// Rule 5
#[test]
fn r5_pass_and_seal_verifies() {
    let b = save_story(&lighthouse()).unwrap();
    assert!(seal::verify_seal(&b));
    assert!(b.shots.iter().all(|s| s.layout_hint.is_none()));
}
#[test]
fn r5_fail_unknown_licence_closed() {
    for lic in [License::Unknown, License::NonCommercial] {
        let mut s = lighthouse();
        s.assets[4].license = lic;
        assert!(has(
            &save_story(&s).unwrap_err(),
            |e| matches!(e, RuleError::License { license, .. } if *license == lic)
        ));
    }
}
#[test]
fn r5_attribution_listed() {
    let mut s = lighthouse();
    s.assets[0].license = License::CommercialWithAttribution;
    let b = save_story(&s).unwrap();
    assert_eq!(b.attributions.len(), 1);
}
#[test]
fn r5_fail_collects_all_rules() {
    let mut s = lighthouse();
    s.storyboard.shots[2].cut_before = false;
    s.assets[3].refs.clear();
    s.assets[5].license = License::Unknown;
    let e = save_story(&s).unwrap_err();
    assert!(e.len() >= 3);
}
#[test]
fn r5_tamper_detected() {
    let mut b = save_story(&lighthouse()).unwrap();
    b.title.push('!');
    assert!(!seal::verify_seal(&b));
}
#[test]
fn r5_structure_unknown_shot_ref() {
    let mut s = lighthouse();
    s.directors_cuts[0].shot_ids.push("ghost".into());
    assert!(has(&save_story(&s).unwrap_err(), |e| matches!(
        e,
        RuleError::Structure(_)
    )));
}
// Rule 6
#[test]
fn r6_pass() {
    assert!(authorize_video_job(&lighthouse(), &lighthouse_s2_statement()).is_ok());
}
#[test]
fn r6_fail_mismatch() {
    let mut st = lighthouse_s2_statement();
    st.end_frame_sha = h("s3-end");
    st.duration_ms = 5000;
    let e = authorize_video_job(&lighthouse(), &st).unwrap_err();
    assert!(has(&e, |e| matches!(
        e,
        RuleError::StatementMismatch {
            field: "end_frame_sha"
        }
    )));
    assert!(has(&e, |e| matches!(
        e,
        RuleError::StatementMismatch {
            field: "duration_ms"
        }
    )));
}
#[test]
fn r6_fail_frames_refs_model() {
    let mut st = lighthouse_s2_statement();
    st.expected.frame_count = 70;
    st.input_refs = vec![h("s1-end")];
    st.model = " ".into();
    let e = authorize_video_job(&lighthouse(), &st).unwrap_err();
    assert!(
        e.iter()
            .filter(|e| matches!(e, RuleError::StatementInvalid(_)))
            .count()
            >= 3
    );
}
#[test]
fn r6_fail_unknown_shot_and_broken_story() {
    let mut st = lighthouse_s2_statement();
    st.shot_id = "zz".into();
    assert!(has(
        &authorize_video_job(&lighthouse(), &st).unwrap_err(),
        |e| matches!(e, RuleError::StatementShot(_))
    ));
    let mut s = lighthouse();
    s.starting_scene_sha = None;
    assert!(authorize_video_job(&s, &lighthouse_s2_statement()).is_err());
}
#[test]
fn r6_ticket_deterministic() {
    let a = authorize_video_job(&lighthouse(), &lighthouse_s2_statement()).unwrap();
    let b = authorize_video_job(&lighthouse(), &lighthouse_s2_statement()).unwrap();
    assert_eq!(a, b);
}
// Rule 7
#[test]
fn r7_layout_hint_ignored() {
    let a = board::project(&lighthouse().storyboard);
    let mut s = lighthouse();
    s.storyboard.shots[0].layout_hint = Some(LayoutHint { x: 9999, y: -5 });
    assert_eq!(a, board::project(&s.storyboard));
    assert_eq!(
        save_story(&lighthouse()).unwrap().seal,
        save_story(&s).unwrap().seal
    );
}
#[test]
fn r7_order_by_time_then_lane() {
    let ids: Vec<_> = board::project(&lighthouse().storyboard)
        .into_iter()
        .map(|p| p.shot_id)
        .collect();
    assert_eq!(ids, ["s1", "n1", "s2", "s3", "d1"]);
}
// Schemas: shipped, parse, and list every bundle/statement key as required.
#[test]
fn schemas_cover_outputs() {
    let check = |schema: &str, v: serde_json::Value| {
        let s: serde_json::Value = serde_json::from_str(schema).unwrap();
        let req: Vec<&str> = s["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap())
            .collect();
        let keys: Vec<&String> = v.as_object().unwrap().keys().collect();
        assert_eq!(req.len(), keys.len());
        for k in keys {
            assert!(req.contains(&k.as_str()), "{k}");
        }
    };
    check(
        STORY_BUNDLE_SCHEMA,
        serde_json::to_value(save_story(&lighthouse()).unwrap()).unwrap(),
    );
    check(
        VIDEO_STATEMENT_SCHEMA,
        serde_json::to_value(lighthouse_s2_statement()).unwrap(),
    );
}

#[test]
fn r6_paid_job_needs_price_and_hold() {
    use billing_core::*;
    let pol = BudgetPolicy {
        app: App::OpJourney,
        max_credits_per_job: Amount::from_units(50),
        max_credits_per_day: Amount::from_units(100),
        require_confirm_above: Amount::from_units(100),
    };
    let mut st = lighthouse_s2_statement();
    st.model = "fal/wan-flf2v".into();
    let mut l = Ledger::new(Amount::from_units(10));
    let e = authorize_paid_video_job(&lighthouse(), &st, &mut l, &[], &pol, Amount(0), false, 0)
        .unwrap_err();
    assert!(matches!(
        e,
        PaidJobError::Billing(BillingError::UnknownPrice { .. })
    ));
    let cat = vec![PriceRow {
        provider: "fal".into(),
        sku: "wan-flf2v".into(),
        version: 1,
        credits_per_unit: Some(Amount::from_units(2)),
        usd_per_unit: Some(Amount(500)),
        source_url: None,
        effective_from_ms: 0,
    }];
    let (t, q) =
        authorize_paid_video_job(&lighthouse(), &st, &mut l, &cat, &pol, Amount(0), false, 0)
            .unwrap();
    assert_eq!(q.credits, Amount::from_units(6));
    assert_eq!(q.idempotency_key, t.statement_sha);
    assert!(
        authorize_paid_video_job(&lighthouse(), &st, &mut l, &cat, &pol, Amount(0), false, 0)
            .is_err()
    ); // idempotent: no double hold
}
