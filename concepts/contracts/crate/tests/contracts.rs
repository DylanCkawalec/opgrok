use opgrok_contracts::*;
use proptest::prelude::*;
use std::collections::HashSet;

fn ev(seq: u64, kind: EventKind, pct: Option<u8>) -> JobEvent {
    JobEvent {
        v: 1, job_id: "j1".into(), app: "op_journey".into(), tool: "journey.shot.to_video".into(),
        seq, at_ms: seq as i64, kind, progress_pct: pct, stage: None, idempotency_key: None, credits: None,
        error: (kind == EventKind::Failed).then(|| ErrorBody::new(ErrorCode::Timeout, None)),
        title: None, event_id: None,
    }
}

#[test]
fn every_error_code_has_a_message_and_sane_metadata() {
    let mut seen = HashSet::new();
    for &c in ErrorCode::ALL {
        let m = c.message();
        assert!(m.len() >= 20, "{c:?} message too short");
        assert!(m.ends_with('.'), "{c:?} message must be a full sentence");
        assert!(!m.contains('_'), "{c:?} message must be plain words, no identifiers");
        assert!((400..=599).contains(&c.http_status()), "{c:?}");
        assert!(seen.insert(c.code()), "duplicate code {}", c.code());
        assert_eq!(ErrorCode::from_code(c.code()), Some(c));
        let wire = serde_json::to_value(c).unwrap();
        assert_eq!(wire, serde_json::json!(c.code()), "serde form == code()");
    }
}

#[test]
fn required_codes_present() {
    for c in ["validation","licence_blocked","price_unknown","budget_exceeded","hold_missing","ram_insufficient",
              "gpu_unavailable","provider_error","timeout","seal_mismatch","parity_fail","idempotency_replay"] {
        assert!(ErrorCode::from_code(c).is_some(), "missing {c}");
    }
}

#[test]
fn refund_rules_are_consistent() {
    for &c in ErrorCode::ALL {
        // Fail-closed gates never reserve credits.
        if matches!(c, ErrorCode::PriceUnknown | ErrorCode::BudgetExceeded | ErrorCode::LicenceBlocked
            | ErrorCode::ConfirmRequired | ErrorCode::InsufficientCredits | ErrorCode::Validation) {
            assert_eq!(c.refund(), RefundPolicy::NothingReserved, "{c:?}");
        }
        if c == ErrorCode::IdempotencyReplay { assert_eq!(c.refund(), RefundPolicy::NoNewCharge); assert!(!c.retryable()); }
    }
}

#[test]
fn transition_table_is_exact() {
    use EventKind as E; use JobState as S;
    let expected: HashSet<(Option<S>, E)> = [
        (None, E::Queued),
        (Some(S::Queued), E::Running), (Some(S::Queued), E::Failed), (Some(S::Queued), E::Cancelled),
        (Some(S::Running), E::Progress), (Some(S::Running), E::Succeeded), (Some(S::Running), E::Failed), (Some(S::Running), E::Cancelled),
        (Some(S::Succeeded), E::Refunded), (Some(S::Failed), E::Refunded), (Some(S::Cancelled), E::Refunded),
    ].into_iter().collect();
    let froms = std::iter::once(None).chain(S::ALL.iter().copied().map(Some));
    let mut n = 0;
    for f in froms { for &e in &E::ALL { assert_eq!(legal(f, e), expected.contains(&(f, e)), "{f:?} {e:?}"); n += legal(f,e) as usize; } }
    assert_eq!(n, 11);
    for &e in &E::ALL { assert!(!legal(Some(S::Refunded), e), "refunded is terminal"); }
}

#[test]
fn happy_path_and_guards() {
    let mut m = JobMachine::default();
    m.apply(&ev(1, EventKind::Queued, None)).unwrap();
    m.apply(&ev(2, EventKind::Running, None)).unwrap();
    m.apply(&ev(3, EventKind::Progress, Some(40))).unwrap();
    assert!(matches!(m.apply(&ev(4, EventKind::Progress, Some(10))), Err(TransitionError::ProgressBackwards{..})));
    assert!(matches!(m.apply(&ev(3, EventKind::Progress, Some(50))), Err(TransitionError::SeqNotIncreasing{..})));
    let mut bad = ev(5, EventKind::Failed, None); bad.error = None;
    assert_eq!(m.apply(&bad), Err(TransitionError::FailedWithoutError));
    assert_eq!(m.apply(&ev(6, EventKind::Succeeded, None)), Ok(JobState::Succeeded));
    assert_eq!(m.apply(&ev(7, EventKind::Refunded, None)), Ok(JobState::Refunded));
    assert!(m.apply(&ev(8, EventKind::Refunded, None)).is_err());
}

#[test]
fn schema_file_matches_generated() {
    let gen = serde_json::to_string_pretty(&job_event_schema()).unwrap() + "\n";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(JOB_EVENT_SCHEMA_PATH);
    if std::env::var_os("UPDATE_SCHEMA").is_some() { std::fs::write(&path, &gen).unwrap(); }
    assert_eq!(std::fs::read_to_string(&path).expect("run with UPDATE_SCHEMA=1"), gen);
    let s = job_event_schema();
    assert_eq!(s["$defs"]["ErrorCode"]["enum"].as_array().unwrap().len(), ErrorCode::ALL.len());
    assert_eq!(s["properties"]["kind"]["enum"].as_array().unwrap().len(), 7);
    assert_eq!(s["properties"]["app"]["enum"].as_array().unwrap().len(), JOB_EVENT_APPS.len());
    assert!(s["properties"]["app"]["enum"].as_array().unwrap().iter().any(|v| v == "linux_video"));
    assert!(s["properties"]["title"].is_object());
    assert_eq!(s["properties"]["event_id"]["description"], "Stable delivery id in the form tool:job_id:seq");
}

#[test]
fn confirm_notice_schema_file_matches_generated() {
    let gen = serde_json::to_string_pretty(&confirm_notice_schema()).unwrap() + "\n";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(CONFIRM_NOTICE_SCHEMA_PATH);
    if std::env::var_os("UPDATE_SCHEMA").is_some() { std::fs::write(&path, &gen).unwrap(); }
    assert_eq!(std::fs::read_to_string(&path).expect("run with UPDATE_SCHEMA=1"), gen);
    let s = confirm_notice_schema();
    assert_eq!(s["properties"]["app"]["enum"].as_array().unwrap().len(), JOB_EVENT_APPS.len());
    assert!(s["properties"].get("job_id").is_none(), "confirm notice has no job_id yet");
    assert!(s["required"].as_array().unwrap().iter().any(|v| v == "quote_id"));
    assert!(s["anyOf"].as_array().unwrap().len() >= 2);
}

#[test]
fn confirm_notice_roundtrips_credits_and_currency() {
    let credits = ConfirmNotice {
        v: 1,
        app: "linux_video".into(),
        tool: "tripo.job".into(),
        quote_id: "q1".into(),
        amount: "1.2500".into(),
        currency: None,
        credits: Some("1.2500".into()),
        hold_id: Some("h1".into()),
        expires_at_ms: 1_700_000_000_000,
        idempotency_key: "idem-1".into(),
        request_id: "req-1".into(),
        message: "This costs credits. Check the price and confirm to go ahead.".into(),
    };
    assert!(credits.has_unit());
    let j = serde_json::to_string(&credits).unwrap();
    assert!(!j.contains("currency"));
    assert!(j.contains("\"credits\":\"1.2500\""));
    assert_eq!(serde_json::from_str::<ConfirmNotice>(&j).unwrap(), credits);

    let fiat = ConfirmNotice {
        currency: Some("USD".into()),
        credits: None,
        amount: "0.0400".into(),
        ..credits.clone()
    };
    assert!(fiat.has_unit());
    let j2 = serde_json::to_string(&fiat).unwrap();
    assert!(j2.contains("\"currency\":\"USD\""));
    assert!(!j2.contains("\"credits\":"));
    assert_eq!(serde_json::from_str::<ConfirmNotice>(&j2).unwrap(), fiat);
}

#[test]
fn job_event_additive_fields_roundtrip_and_event_id_form() {
    let mut e = ev(3, EventKind::Running, None);
    e.app = "linux_video".into();
    e.title = Some("Tripo crate".into());
    e.event_id = Some(JobEvent::make_event_id(&e.tool, &e.job_id, e.seq));
    assert_eq!(e.event_id.as_deref(), Some("journey.shot.to_video:j1:3"));
    let j = serde_json::to_string(&e).unwrap();
    assert!(j.contains("\"title\":\"Tripo crate\""));
    assert!(j.contains("\"event_id\":\"journey.shot.to_video:j1:3\""));
    assert_eq!(serde_json::from_str::<JobEvent>(&j).unwrap(), e);
    // Omitting the new fields still deserializes (backward compatible).
    let legacy = r#"{"v":1,"job_id":"j1","app":"studio","tool":"t","seq":1,"at_ms":0,"kind":"queued"}"#;
    let parsed: JobEvent = serde_json::from_str(legacy).unwrap();
    assert_eq!(parsed.title, None);
    assert_eq!(parsed.event_id, None);
}

#[test]
fn event_roundtrips() {
    let e = ev(1, EventKind::Failed, None);
    let j = serde_json::to_string(&e).unwrap();
    assert!(j.contains("\"code\":\"timeout\""));
    assert_eq!(serde_json::from_str::<JobEvent>(&j).unwrap(), e);
}

fn any_kind() -> impl Strategy<Value = EventKind> { prop::sample::select(EventKind::ALL.to_vec()) }

proptest! {
    /// Random event streams: the machine accepts exactly the events `legal` allows, never leaves
    /// refunded, and state always equals the last accepted event's target.
    #[test]
    fn machine_only_takes_legal_steps(kinds in prop::collection::vec((any_kind(), 0u8..=120), 0..40)) {
        let mut m = JobMachine::default();
        let mut seq = 0;
        for (k, pct) in kinds {
            seq += 1;
            let before = m.clone();
            let p = if k == EventKind::Progress { Some(pct) } else { None };
            let r = m.apply(&ev(seq, k, p));
            let ok_expected = legal(before.state, k) && !(p.is_some_and(|x| x > 100 || x < before.progress));
            prop_assert_eq!(r.is_ok(), ok_expected);
            if r.is_ok() { prop_assert_eq!(m.state, Some(k.target())); } else { prop_assert_eq!(&m, &before); }
            if before.state == Some(JobState::Refunded) { prop_assert!(r.is_err()); }
            prop_assert!(m.progress <= 100);
        }
    }

    /// Every reachable state is reachable only via a legal path from `queued`.
    #[test]
    fn refunded_requires_prior_terminal(kinds in prop::collection::vec(any_kind(), 0..30)) {
        let mut m = JobMachine::default();
        let mut hist = vec![];
        for (i, k) in kinds.into_iter().enumerate() {
            if m.apply(&ev(i as u64 + 1, k, None)).is_ok() { hist.push(m.state.unwrap()); }
        }
        if let Some(pos) = hist.iter().position(|s| *s == JobState::Refunded) {
            prop_assert!(pos > 0 && hist[pos-1].is_settled());
            prop_assert_eq!(pos, hist.len() - 1);
        }
        if let Some(first) = hist.first() { prop_assert_eq!(*first, JobState::Queued); }
    }
}

#[test]
fn reserved_multiplayer_codes() {
    use ErrorCode::*;
    let reserved = [SessionNotFound, StaleInputFrame, NotSessionMember, DesyncDetected, RoomCodeInvalid, RoomFull, RoomClosed];
    assert_eq!(ErrorCode::RESERVED_MULTIPLAYER, &reserved);
    assert_eq!(ErrorCode::ALL.len(), 48);
    for c in reserved {
        assert!(c.is_reserved(), "{c:?}");
        assert_eq!(c.refund(), RefundPolicy::NothingReserved, "{c:?} is no-charge");
    }
    assert_eq!(SessionNotFound.http_status(), 404);
    assert!(!SessionNotFound.retryable());
    assert_eq!(StaleInputFrame.http_status(), 409);
    assert!(StaleInputFrame.retryable());
    assert_eq!(NotSessionMember.http_status(), 403);
    assert!(!NotSessionMember.retryable());
    // 409 not 500: client/server parity conflict; recover by resync, not an internal fault.
    assert_eq!(DesyncDetected.http_status(), 409);
    assert!(DesyncDetected.retryable());
    assert_eq!(RoomCodeInvalid.http_status(), 400);
    assert!(!RoomCodeInvalid.retryable());
    assert_eq!(RoomFull.http_status(), 409);
    assert!(RoomFull.retryable());
    assert_eq!(RoomClosed.http_status(), 410);
    assert!(!RoomClosed.retryable());
    assert_eq!(ProposalKind::PlayerInput.as_str(), "player_input");
    assert!(ProposalKind::PlayerInput.is_reserved());
    assert_eq!(ProposalKind::from_code("player_input"), Some(ProposalKind::PlayerInput));
}
