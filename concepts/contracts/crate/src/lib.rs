//! OpGrok shared contracts: `ErrorCode` (typed errors), `JobEvent` (callbacks) with a
//! legal-transition state machine, and `ConfirmNotice` (428 confirm wake to Grok). Source of truth
//! for the table in `/workspace/shared/opgrok-gravy/ERRORS-AND-CALLBACKS.md` and the DB enums in
//! `0124_job_events.sql`.
//!
//! State machine (job lifecycle):
//! ```text
//!  queued ──► running ──► succeeded ──► refunded
//!    │  │        │ ▲progress    
//!    │  │        ├──► failed ─────────► refunded
//!    │  │        └──► cancelled ──────► refunded
//!    │  └──────────► failed / cancelled
//! ```
//! `progress` is a self-loop on `running` with a non-decreasing percent 0..=100.
//! `refunded` is terminal and only follows a state in which credits could have been settled.

use serde::{Deserialize, Serialize};

/// Callback / job state names, identical to the Postgres enum `ops.job_state` (0124).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Refunded,
}

impl JobState {
    pub const ALL: [JobState; 6] = [
        JobState::Queued,
        JobState::Running,
        JobState::Succeeded,
        JobState::Failed,
        JobState::Cancelled,
        JobState::Refunded,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            JobState::Queued => "queued",
            JobState::Running => "running",
            JobState::Succeeded => "succeeded",
            JobState::Failed => "failed",
            JobState::Cancelled => "cancelled",
            JobState::Refunded => "refunded",
        }
    }
    /// No further transitions at all.
    pub fn is_final(self) -> bool {
        matches!(self, JobState::Refunded)
    }
    /// Work is over (only a refund may follow).
    pub fn is_settled(self) -> bool {
        matches!(
            self,
            JobState::Succeeded | JobState::Failed | JobState::Cancelled | JobState::Refunded
        )
    }
}

/// Callback kinds. `Progress` is not a state; it keeps the job `running`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Queued,
    Running,
    Progress,
    Succeeded,
    Failed,
    Cancelled,
    Refunded,
}

impl EventKind {
    pub const ALL: [EventKind; 7] = [
        EventKind::Queued,
        EventKind::Running,
        EventKind::Progress,
        EventKind::Succeeded,
        EventKind::Failed,
        EventKind::Cancelled,
        EventKind::Refunded,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            EventKind::Queued => "queued",
            EventKind::Running => "running",
            EventKind::Progress => "progress",
            EventKind::Succeeded => "succeeded",
            EventKind::Failed => "failed",
            EventKind::Cancelled => "cancelled",
            EventKind::Refunded => "refunded",
        }
    }
    /// The state a job is in after this event.
    pub fn target(self) -> JobState {
        match self {
            EventKind::Queued => JobState::Queued,
            EventKind::Running | EventKind::Progress => JobState::Running,
            EventKind::Succeeded => JobState::Succeeded,
            EventKind::Failed => JobState::Failed,
            EventKind::Cancelled => JobState::Cancelled,
            EventKind::Refunded => JobState::Refunded,
        }
    }
}

/// Is `ev` legal when the job is in `from` (`None` = no event yet)?
pub fn legal(from: Option<JobState>, ev: EventKind) -> bool {
    use EventKind as E;
    use JobState as S;
    matches!(
        (from, ev),
        (None, E::Queued)
            | (Some(S::Queued), E::Running | E::Failed | E::Cancelled)
            | (Some(S::Running), E::Progress | E::Succeeded | E::Failed | E::Cancelled)
            | (Some(S::Succeeded | S::Failed | S::Cancelled), E::Refunded)
    )
}

/// What happens to reserved/settled credits when an error ends a request or job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefundPolicy {
    /// Refused before any quote/hold existed: nothing reserved, nothing charged.
    NothingReserved,
    /// The hold is released in full (`usage_ledger` kind `release`); nothing charged.
    ReleaseHold,
    /// The provider billed us: settle the actual cost (≤ hold), release the rest; a refund
    /// row follows only if the provider refunds.
    SettleActual,
    /// Replay of an existing key: no new ledger rows; the original job/result is returned.
    NoNewCharge,
}

impl RefundPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            RefundPolicy::NothingReserved => "nothing_reserved",
            RefundPolicy::ReleaseHold => "release_hold",
            RefundPolicy::SettleActual => "settle_actual",
            RefundPolicy::NoNewCharge => "no_new_charge",
        }
    }
}

macro_rules! error_codes {
    ($( $v:ident => $code:literal, $http:literal, $retry:literal, $refund:ident, $msg:literal; )*) => {
        /// Every typed error across OpGrok. `code` strings are the wire form (snake_case).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum ErrorCode { $( $v, )* }

        impl ErrorCode {
            pub const ALL: &'static [ErrorCode] = &[ $( ErrorCode::$v, )* ];
            pub fn code(self) -> &'static str { match self { $( ErrorCode::$v => $code, )* } }
            pub fn http_status(self) -> u16 { match self { $( ErrorCode::$v => $http, )* } }
            pub fn retryable(self) -> bool { match self { $( ErrorCode::$v => $retry, )* } }
            pub fn refund(self) -> RefundPolicy { match self { $( ErrorCode::$v => RefundPolicy::$refund, )* } }
            /// Plain-words, user-facing message (the design phase uses these verbatim).
            pub fn message(self) -> &'static str { match self { $( ErrorCode::$v => $msg, )* } }
            pub fn from_code(s: &str) -> Option<ErrorCode> { match s { $( $code => Some(ErrorCode::$v), )* _ => None } }
        }
    };
}

error_codes! {
    // --- the 12 required codes ---
    Validation         => "validation", 400, false, NothingReserved, "Something in this request isn't right. Check the highlighted field and try again.";
    LicenceBlocked     => "licence_blocked", 422, false, NothingReserved, "This uses an asset or model whose licence doesn't allow it here, so it was blocked. Swap it for a commercially licensed one.";
    PriceUnknown       => "price_unknown", 422, false, NothingReserved, "We don't have a confirmed price for this generator yet, so it can't run. Nothing was charged.";
    BudgetExceeded     => "budget_exceeded", 402, false, NothingReserved, "This would go over your spending limit for one job or for today. Raise the limit or pick a cheaper option.";
    HoldMissing        => "hold_missing", 409, false, NothingReserved, "There's no credit hold for this job, so it can't be charged or finished. Start it again from the price quote.";
    RamInsufficient    => "ram_insufficient", 409, true, NothingReserved, "The computer doesn't have enough free memory to run this right now. Try again later or use the fast paid option.";
    GpuUnavailable     => "gpu_unavailable", 503, false, NothingReserved, "This needs a graphics card, and none is connected yet. Use a paid generator or try again once one is added.";
    ProviderError      => "provider_error", 502, true, ReleaseHold, "The generator service had a problem and didn't finish. Your held credits were returned.";
    Timeout            => "timeout", 504, true, ReleaseHold, "This took too long and was stopped. Your held credits were returned; you can try again.";
    SealMismatch       => "seal_mismatch", 409, false, NothingReserved, "This story's signed record doesn't match its contents, so it may have been changed. It wasn't opened or exported.";
    ParityFail         => "parity_fail", 422, false, NothingReserved, "The build doesn't behave the same as the checked version, so it wasn't released.";
    IdempotencyReplay  => "idempotency_replay", 409, false, NoNewCharge, "This exact request already ran. Here is the original result; you weren't charged again.";
    // --- found in the code ---
    ConfirmRequired    => "confirm_required", 428, false, NothingReserved, "This costs credits. Check the price and confirm to go ahead.";
    InsufficientCredits => "insufficient_credits", 402, false, NothingReserved, "There aren't enough credits left for this. Top up and try again.";
    HoldExpired        => "hold_expired", 409, false, ReleaseHold, "The price hold ran out before the job started, so the credits were returned. Get a new quote.";
    RefundTooLarge     => "refund_too_large", 409, false, NoNewCharge, "That refund is more than was charged, so it wasn't applied.";
    NotFound           => "not_found", 404, false, NothingReserved, "We couldn't find that. It may have been moved or deleted.";
    NotConfigured      => "not_configured", 503, false, NothingReserved, "This service isn't connected yet. Add its key in settings first.";
    NotAvailable       => "not_available", 501, false, NothingReserved, "No generator is connected for this yet. Nothing was generated or charged.";
    RateLimited        => "rate_limited", 429, true, ReleaseHold, "The service is busy. Wait a moment and try again.";
    UrlExpired         => "url_expired", 410, true, NothingReserved, "The download link expired. Refresh to get a new one.";
    TaskFailed         => "task_failed", 422, false, SettleActual, "The generator finished but couldn't make a result. You're only charged what the service billed.";
    VerifyFailed       => "verify_failed", 422, true, SettleActual, "The video was made but its first or last frame doesn't match the plan. It wasn't added to the timeline.";
    StoryGateFailed    => "story_gate_failed", 409, false, NothingReserved, "Save Story is blocked until the listed checks pass.";
    NextSecondBroken   => "next_second_broken", 422, false, NothingReserved, "This shot doesn't start on the last frame of the one before. Match the frames or mark a cut.";
    AnchorMissing      => "anchor_missing", 422, false, NothingReserved, "This image isn't linked to a locked character, location, style or the Starting Scene, so it can't stay consistent.";
    StartingSceneMissing => "starting_scene_missing", 422, false, NothingReserved, "Every story needs a Starting Scene first. Pick or make one.";
    StartingSceneSet   => "starting_scene_set", 409, false, NothingReserved, "The Starting Scene is already set, and every frame refers to it, so it can't be replaced.";
    YarnCycle          => "yarn_cycle", 422, false, NothingReserved, "That link would make a loop in how images were made, so it was refused.";
    StaleCheckpoint    => "stale_checkpoint", 409, true, NothingReserved, "The scene changed since this edit was proposed. Reload and propose it again.";
    StaleBase          => "stale_base", 409, true, NothingReserved, "Your edit was based on an older checkpoint; refresh and try again.";
    AssetNotAdmitted   => "asset_not_admitted", 422, false, NothingReserved, "This asset has not passed Admit yet.";
    NotImplemented     => "not_implemented", 501, false, NothingReserved, "This feature is not available yet.";
    InvariantViolated  => "invariant_violated", 422, false, NothingReserved, "This change would break a rule of the game world, so it was undone and nothing changed.";
    BadCertificate     => "bad_certificate", 422, false, NothingReserved, "This change's certificate doesn't check out, so it wasn't applied.";
    PathRefused        => "path_refused", 403, false, NothingReserved, "That file is outside the allowed folders, so it was refused.";
    AdmitRefused       => "admit_refused", 403, false, NothingReserved, "This file is marked not to go into the library (or is concept art), so it wasn't added.";
    PayloadTooLarge    => "payload_too_large", 413, false, NothingReserved, "That file is too large to upload here.";
    ServiceUnavailable => "service_unavailable", 503, true, NothingReserved, "A part of the studio is offline right now. Try again in a moment.";
    MethodNotFound     => "method_not_found", 404, false, NothingReserved, "That tool doesn't exist in this server.";
    Internal           => "internal", 500, false, ReleaseHold, "Something went wrong on our side. Any held credits were returned.";
    // --- auth / state (non-reserved; gateway + agent; GROK-ROUTING-MAP §1b) ---
    Unauthenticated    => "unauthenticated", 401, false, NothingReserved, "Sign in to continue.";
    Forbidden          => "forbidden", 403, false, NothingReserved, "This request came from somewhere that isn't allowed.";
    InvalidTransition  => "invalid_transition", 409, false, NothingReserved, "This item can't move to that state from where it is now.";
    // --- reserved: multiplayer (post-launch; not in the v1 / Oct 22 critical path) ---
    // Refund is nothing_reserved (= no charge): these never place a hold.
    // desync_detected is 409 (client/server parity conflict; recover by resync), not 500.
    SessionNotFound    => "session_not_found", 404, false, NothingReserved, "That multiplayer session isn't here. It may have ended or the link is wrong.";
    StaleInputFrame    => "stale_input_frame", 409, true, NothingReserved, "Your move arrived for an old game frame. The session moved on; send it again for the current frame.";
    NotSessionMember   => "not_session_member", 403, false, NothingReserved, "You aren't in this multiplayer session, so that action was refused.";
    DesyncDetected     => "desync_detected", 409, true, NothingReserved, "Your game state no longer matches the host. Re-syncing from the last shared checkpoint.";
    // --- reserved: multiplayer LAN rooms (post-launch; not in the v1 / Oct 22 critical path) ---
    RoomCodeInvalid    => "room_code_invalid", 400, false, NothingReserved, "That room code isn't valid. Check the letters and try again.";
    RoomFull           => "room_full", 409, true, NothingReserved, "That multiplayer room is full. Wait for a spot or start a new one.";
    RoomClosed         => "room_closed", 410, false, NothingReserved, "That multiplayer room has closed. Ask the host for a new invite.";
}

impl ErrorCode {
    /// Multiplayer-only codes reserved for post-launch. Not in the v1 / Oct 22 critical path.
    pub const RESERVED_MULTIPLAYER: &'static [ErrorCode] = &[
        ErrorCode::SessionNotFound,
        ErrorCode::StaleInputFrame,
        ErrorCode::NotSessionMember,
        ErrorCode::DesyncDetected,
        ErrorCode::RoomCodeInvalid,
        ErrorCode::RoomFull,
        ErrorCode::RoomClosed,
    ];
    pub fn is_reserved(self) -> bool {
        Self::RESERVED_MULTIPLAYER.contains(&self)
    }
}

/// Reserved proposal kinds for the GRAVY gate (MCPPropose path). These are **not**
/// `EventKind` lifecycle callbacks. `PlayerInput` is reserved for multiplayer lockstep
/// (see `/workspace/shared/opgrok-gravy/MULTIPLAYER-FEASIBILITY.md`); not in the v1 critical path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    PlayerInput,
}

impl ProposalKind {
    pub const ALL: [ProposalKind; 1] = [ProposalKind::PlayerInput];
    pub const RESERVED_MULTIPLAYER: &'static [ProposalKind] = &[ProposalKind::PlayerInput];
    pub fn as_str(self) -> &'static str {
        match self {
            ProposalKind::PlayerInput => "player_input",
        }
    }
    pub fn is_reserved(self) -> bool {
        Self::RESERVED_MULTIPLAYER.contains(&self)
    }
    pub fn from_code(s: &str) -> Option<ProposalKind> {
        match s {
            "player_input" => Some(ProposalKind::PlayerInput),
            _ => None,
        }
    }
}

/// Error body carried by a `failed` event or an error HTTP/MCP response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
    pub refund: RefundPolicy,
    /// Technical detail for logs (never shown as the headline).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ErrorBody {
    pub fn new(code: ErrorCode, detail: Option<String>) -> Self {
        ErrorBody {
            code,
            message: code.message().to_string(),
            retryable: code.retryable(),
            refund: code.refund(),
            detail,
        }
    }
}

/// One callback. Credits are decimal strings in numeric(12,4) form ("12.5000"), never floats.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobEvent {
    pub v: u8,
    pub job_id: String,
    pub app: String,
    pub tool: String,
    pub seq: u64,
    pub at_ms: i64,
    pub kind: EventKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress_pct: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credits: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorBody>,
    /// Short human label for the job (wake / inbox title). Additive; older emitters omit it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Stable delivery id: `{tool}:{job_id}:{seq}`. Additive; older emitters omit it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
}

impl JobEvent {
    /// Wire form of `event_id`: `tool:job_id:seq`.
    pub fn make_event_id(tool: &str, job_id: &str, seq: u64) -> String {
        format!("{tool}:{job_id}:{seq}")
    }
}

/// Why an event was rejected by the state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransitionError {
    Illegal { from: Option<JobState>, event: EventKind },
    SeqNotIncreasing { last: u64, got: u64 },
    ProgressOutOfRange(u8),
    ProgressBackwards { last: u8, got: u8 },
    FailedWithoutError,
    ErrorOnNonFailure,
    WrongJob,
}

/// Folds events for one job, enforcing the legal transitions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobMachine {
    pub job_id: Option<String>,
    pub state: Option<JobState>,
    pub last_seq: Option<u64>,
    pub progress: u8,
}

impl JobMachine {
    pub fn apply(&mut self, e: &JobEvent) -> Result<JobState, TransitionError> {
        if let Some(j) = &self.job_id {
            if *j != e.job_id {
                return Err(TransitionError::WrongJob);
            }
        }
        if let Some(last) = self.last_seq {
            if e.seq <= last {
                return Err(TransitionError::SeqNotIncreasing { last, got: e.seq });
            }
        }
        if !legal(self.state, e.kind) {
            return Err(TransitionError::Illegal { from: self.state, event: e.kind });
        }
        match (e.kind, &e.error) {
            (EventKind::Failed, None) => return Err(TransitionError::FailedWithoutError),
            (EventKind::Failed, Some(_)) => {}
            (_, Some(_)) => return Err(TransitionError::ErrorOnNonFailure),
            _ => {}
        }
        if let Some(p) = e.progress_pct {
            if p > 100 {
                return Err(TransitionError::ProgressOutOfRange(p));
            }
            if e.kind == EventKind::Progress && p < self.progress {
                return Err(TransitionError::ProgressBackwards { last: self.progress, got: p });
            }
        }
        if e.kind == EventKind::Progress {
            self.progress = e.progress_pct.unwrap_or(self.progress);
        }
        if e.kind == EventKind::Succeeded {
            self.progress = 100;
        }
        self.job_id = Some(e.job_id.clone());
        self.last_seq = Some(e.seq);
        let s = e.kind.target();
        self.state = Some(s);
        Ok(s)
    }
}

/// JSON Schema (draft 2020-12) for `JobEvent`, generated from the enums so it can't drift.
pub fn job_event_schema() -> serde_json::Value {
    use serde_json::json;
    let codes: Vec<&str> = ErrorCode::ALL.iter().map(|c| c.code()).collect();
    let kinds: Vec<&str> = EventKind::ALL.iter().map(|k| k.as_str()).collect();
    let apps: Vec<&str> = JOB_EVENT_APPS.to_vec();
    let refunds = ["nothing_reserved", "release_hold", "settle_actual", "no_new_charge"];
    json!({
      "$schema": "https://json-schema.org/draft/2020-12/schema",
      "$id": "https://opgrok.local/schemas/job-event.v1.schema.json",
      "title": "OpGrok JobEvent v1",
      "type": "object",
      "additionalProperties": false,
      "required": ["v","job_id","app","tool","seq","at_ms","kind"],
      "properties": {
        "v": {"const": 1},
        "job_id": {"type": "string", "minLength": 1},
        "app": {"enum": apps},
        "tool": {"type": "string", "minLength": 1},
        "seq": {"type": "integer", "minimum": 0},
        "at_ms": {"type": "integer"},
        "kind": {"enum": kinds},
        "progress_pct": {"type": "integer", "minimum": 0, "maximum": 100},
        "stage": {"type": "string"},
        "idempotency_key": {"type": "string"},
        "credits": {"type": "string", "pattern": "^-?[0-9]{1,8}(\\.[0-9]{1,4})?$"},
        "error": {"$ref": "#/$defs/ErrorBody"},
        "title": {"type": "string", "minLength": 1},
        "event_id": {
          "type": "string",
          "minLength": 1,
          "description": "Stable delivery id in the form tool:job_id:seq"
        }
      },
      "allOf": [
        {"if": {"properties": {"kind": {"const": "failed"}}}, "then": {"required": ["error"]},
         "else": {"not": {"required": ["error"]}}}
      ],
      "$defs": {
        "ErrorCode": {"enum": codes},
        "ErrorBody": {
          "type": "object", "additionalProperties": false,
          "required": ["code","message","retryable","refund"],
          "properties": {
            "code": {"$ref": "#/$defs/ErrorCode"},
            "message": {"type": "string", "minLength": 1},
            "retryable": {"type": "boolean"},
            "refund": {"enum": refunds},
            "detail": {"type": "string"}
          }
        }
      }
    })
}

pub const JOB_EVENT_SCHEMA_PATH: &str = "schemas/job-event.v1.schema.json";

/// Apps that may appear on JobEvent / ConfirmNotice wires. Keep in sync with `job_event_schema`.
/// Note: Postgres `billing.app` is a separate enum and does **not** automatically gain new values
/// (adding `linux_video` there needs a migration + Dylan's OK).
pub const JOB_EVENT_APPS: [&str; 7] = [
    "op_journey",
    "blender_tripo",
    "sound",
    "reactor",
    "gravy",
    "studio",
    "linux_video",
];

/// 428 `confirm_required` wake payload to Grok. There is no `job_id` yet — the job starts only after confirm.
/// `amount` is a decimal string (numeric(12,4)); denominate it with `currency` (fiat code) and/or `credits`
/// (same decimal form as [`JobEvent::credits`]). At least one of `currency` / `credits` must be present.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmNotice {
    pub v: u8,
    pub app: String,
    pub tool: String,
    pub quote_id: String,
    /// Decimal string in numeric(12,4) form ("12.5000"), never a float.
    pub amount: String,
    /// Fiat currency code when `amount` is money (e.g. "USD").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Credits decimal when the quote is in credits (same pattern as JobEvent.credits).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credits: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold_id: Option<String>,
    pub expires_at_ms: i64,
    pub idempotency_key: String,
    pub request_id: String,
    pub message: String,
}

impl ConfirmNotice {
    /// True when the notice names a denomination (`currency` and/or `credits`).
    pub fn has_unit(&self) -> bool {
        self.currency.as_ref().is_some_and(|c| !c.is_empty())
            || self.credits.as_ref().is_some_and(|c| !c.is_empty())
    }
}

/// JSON Schema (draft 2020-12) for [`ConfirmNotice`], generated so it can't drift from the type.
pub fn confirm_notice_schema() -> serde_json::Value {
    use serde_json::json;
    let apps: Vec<&str> = JOB_EVENT_APPS.to_vec();
    let decimal = json!({"type": "string", "pattern": "^-?[0-9]{1,8}(\\.[0-9]{1,4})?$"});
    json!({
      "$schema": "https://json-schema.org/draft/2020-12/schema",
      "$id": "https://opgrok.local/schemas/confirm-notice.v1.schema.json",
      "title": "OpGrok ConfirmNotice v1",
      "description": "428 confirm_required wake to Grok. No job_id — the job starts only after the owner confirms.",
      "type": "object",
      "additionalProperties": false,
      "required": ["v","app","tool","quote_id","amount","expires_at_ms","idempotency_key","request_id","message"],
      "properties": {
        "v": {"const": 1},
        "app": {"enum": apps},
        "tool": {"type": "string", "minLength": 1},
        "quote_id": {"type": "string", "minLength": 1},
        "amount": decimal,
        "currency": {"type": "string", "minLength": 1, "description": "Fiat code when amount is money (e.g. USD)"},
        "credits": {"type": "string", "pattern": "^-?[0-9]{1,8}(\\.[0-9]{1,4})?$", "description": "Credits decimal when the quote is in credits"},
        "hold_id": {"type": "string", "minLength": 1},
        "expires_at_ms": {"type": "integer"},
        "idempotency_key": {"type": "string", "minLength": 1},
        "request_id": {"type": "string", "minLength": 1},
        "message": {"type": "string", "minLength": 1}
      },
      "anyOf": [
        {"required": ["currency"]},
        {"required": ["credits"]}
      ]
    })
}

pub const CONFIRM_NOTICE_SCHEMA_PATH: &str = "schemas/confirm-notice.v1.schema.json";
