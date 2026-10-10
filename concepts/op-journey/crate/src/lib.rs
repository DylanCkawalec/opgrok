//! # op-journey-core
//!
//! Pure logic for OP-JOURNEY: a Story (folder) of image assets, anchors, a lane storyboard and a
//! screenplay, gated by seven rules and sealed into a deterministic `StoryBundle`.
//! Port target: Studio server (opgrok-studio-agent). Axioms: GRAVY `STABILITY_AXIOMS.md`.
//!
//! | Rule | Function | Error variants |
//! |---|---|---|
//! | 1 Starting Scene first | [`rules::check_starting_scene`] | `NoStartingScene`, `StartingSceneUnresolved` |
//! | 2 Consistency | [`rules::check_consistency`] | `Inconsistent`, `UnknownRef`, `AnchorCanonical`, `AnchorStale`, `GenerationUnrecorded` |
//! | 3 Next Second | [`rules::check_next_second`] | `NextSecond`, `FrameUnresolved` |
//! | 4 Yarn DAG | [`rules::check_yarn`] | `ParentUnresolved`, `Cycle`, `DuplicateAsset`, `BadSha` |
//! | 5 Save Story + Seal | [`rules::save_story`] | all above + `License` |
//! | 6 E2E statement | [`rules::authorize_video_job`] | `StatementShot`, `StatementMismatch`, `StatementInvalid` |
//! | 7 Pure projection | [`board::project`] | (total function) |
//!
//! ```mermaid
//! erDiagram
//!   STORY ||--|| STORY_FOLDER : "is"
//!   STORY ||--o| IMAGE_ASSET : "starting_scene_sha"
//!   STORY ||--o{ IMAGE_ASSET : assets
//!   IMAGE_ASSET }o--o{ IMAGE_ASSET : "parents (Yarn DAG)"
//!   STORY ||--o{ ANCHOR : "character/location/style"
//!   ANCHOR }o--|{ IMAGE_ASSET : "canonical (by sha)"
//!   IMAGE_ASSET }o--o{ ANCHOR : "refs"
//!   STORY ||--|| STORYBOARD : has
//!   STORYBOARD ||--o{ LANE : "action/dialogue/notes"
//!   LANE ||--o{ SHOT : "time-ordered"
//!   SHOT ||--o| SHOT_SPEC : specifies
//!   SHOT_SPEC }o--|| IMAGE_ASSET : "start_frame_sha / end_frame_sha"
//!   STORY ||--o{ SCREENPLAY_SCENE : has
//!   SCREENPLAY_SCENE ||--o{ BEAT : has
//!   BEAT ||--o{ DIALOGUE : has
//!   BEAT ||--o{ NOTE : has
//!   BEAT }o--o{ SHOT : illustrates
//!   STORY ||--o{ DIRECTORS_CUT : has
//!   DIRECTORS_CUT }o--o{ SHOT : selects
//!   VIDEO_STATEMENT }o--|| SHOT : "authorizes job for"
//!   STORY ||--o{ STORY_BUNDLE : "Save Story gate -> seal"
//! ```
pub mod board;
pub mod demo;
pub mod export;
pub mod model;
pub mod rules;
pub mod seal;

pub use model::*;
pub use rules::{authorize_video_job, save_story, validate_story, JobTicket, RuleError};

/// JSON Schemas shipped with the crate.
pub const STORY_BUNDLE_SCHEMA: &str = include_str!("../schemas/story-bundle.v1.schema.json");
pub const VIDEO_STATEMENT_SCHEMA: &str = include_str!("../schemas/video-statement.v1.schema.json");
