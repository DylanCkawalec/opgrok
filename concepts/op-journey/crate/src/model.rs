//! Data model. Identity is `content_sha256` (lowercase hex, 64 chars) for every byte-bearing thing.
use serde::{Deserialize, Serialize};

/// Lowercase hex sha256 of content bytes.
pub type Sha = String;

/// Licence enum, identical to Studio's `admit` licence (migration 0120).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum License {
    CommercialOk,
    CommercialWithAttribution,
    NonCommercial,
    Unknown,
}
impl License {
    /// Export allow-list. `Unknown` fails closed.
    pub fn exportable(self) -> bool {
        matches!(
            self,
            License::CommercialOk | License::CommercialWithAttribution
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetOrigin {
    /// Brought in by the user (photo, sketch). Not generated.
    Uploaded,
    /// Produced by a model.
    Generated,
}

/// One image (or frame). `refs` are steering references: anchor ids, or asset shas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageAsset {
    pub sha256: Sha,
    pub origin: AssetOrigin,
    /// Provenance parents (assets this one was derived from). Must resolve; DAG must be acyclic.
    pub parents: Vec<Sha>,
    pub model: Option<String>,
    pub seed: Option<u64>,
    pub prompt: Option<String>,
    /// Anchor ids (`anchor:<id>`) or asset shas used as references.
    pub refs: Vec<String>,
    pub license: License,
    /// Source of the licence claim (server-side table; never client-sent).
    pub license_source_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorKind {
    Character,
    Location,
    Style,
}

/// A consistency anchor. Versioned by `version_sha` = sha256 over its canonical JSON
/// (kind, name, bible, canonical shas). A changed anchor is a new version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchor {
    pub id: String,
    pub kind: AnchorKind,
    pub name: String,
    pub bible: String,
    /// Canonical images (>= 1), by sha.
    pub canonical: Vec<Sha>,
    pub version_sha: Sha,
}
impl Anchor {
    pub fn new(id: &str, kind: AnchorKind, name: &str, bible: &str, canonical: Vec<Sha>) -> Self {
        let mut a = Anchor {
            id: id.into(),
            kind,
            name: name.into(),
            bible: bible.into(),
            canonical,
            version_sha: String::new(),
        };
        a.version_sha = a.compute_version();
        a
    }
    pub fn compute_version(&self) -> Sha {
        crate::seal::sha256_canonical(&serde_json::json!({
            "kind": self.kind, "name": self.name, "bible": self.bible, "canonical": self.canonical
        }))
    }
    pub fn ref_key(&self) -> String {
        format!("anchor:{}", self.id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaneKind {
    Action,
    Dialogue,
    Notes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lane {
    pub id: String,
    pub kind: LaneKind,
    pub name: String,
    /// Vertical order (top = 0).
    pub order: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShotSpec {
    /// e.g. "wide", "close", "over-shoulder"
    pub angle: String,
    pub lens_mm: u32,
    /// e.g. "slow push", "static"
    pub movement: String,
    pub duration_ms: u32,
    pub start_frame_sha: Sha,
    pub end_frame_sha: Sha,
}

/// UI hint persisted by a client (pixel position). NEVER authoritative (Rule 7).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutHint {
    pub x: i64,
    pub y: i64,
}

/// A panel on a lane. Shots in Action lanes carry a ShotSpec.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shot {
    pub id: String,
    pub lane_id: String,
    pub scene_id: Option<String>,
    pub t_start_ms: u64,
    pub spec: Option<ShotSpec>,
    /// A marked Cut before this shot: Next Second does not apply.
    pub cut_before: bool,
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout_hint: Option<LayoutHint>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Storyboard {
    pub lanes: Vec<Lane>,
    pub shots: Vec<Shot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dialogue {
    pub character: String,
    pub parenthetical: Option<String>,
    pub line: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Beat {
    pub id: String,
    pub action: String,
    pub shot_ids: Vec<String>,
    pub dialogue: Vec<Dialogue>,
    pub notes: Vec<Note>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenplayScene {
    pub id: String,
    /// Slugline, e.g. "EXT. LIGHTHOUSE - DUSK"
    pub heading: String,
    pub beats: Vec<Beat>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectorsCut {
    pub id: String,
    pub name: String,
    pub shot_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoryKind {
    Film,
    Game,
    Ad,
    Speech,
}

/// A Story is a folder in the library. This is its in-memory model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Story {
    pub id: String,
    pub title: String,
    pub kind: StoryKind,
    pub logline: String,
    /// The ★ Starting Scene (an asset sha).
    pub starting_scene_sha: Option<Sha>,
    pub assets: Vec<ImageAsset>,
    pub anchors: Vec<Anchor>,
    pub storyboard: Storyboard,
    pub screenplay: Vec<ScreenplayScene>,
    pub directors_cuts: Vec<DirectorsCut>,
}

/// End-to-end statement for one video generation job (Rule 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoStatement {
    pub shot_id: String,
    /// Anchor ref keys or asset shas.
    pub input_refs: Vec<String>,
    pub start_frame_sha: Sha,
    pub end_frame_sha: Sha,
    pub duration_ms: u32,
    pub model: String,
    pub seed: u64,
    pub expected: ExpectedOutput,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpectedOutput {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub frame_count: u32,
    /// "mp4" | "webm"
    pub container: String,
    /// First decoded frame must hash to start_frame_sha's frame, last to end's (checked post-run).
    pub first_frame_sha: Sha,
    pub last_frame_sha: Sha,
}

/// Sealed export manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryBundle {
    pub schema: String,
    pub story_id: String,
    pub title: String,
    pub kind: StoryKind,
    pub logline: String,
    pub starting_scene_sha: Sha,
    pub anchors: Vec<Anchor>,
    pub assets: Vec<ImageAsset>,
    pub lanes: Vec<Lane>,
    /// Shots in projection order (Rule 7), layout hints stripped.
    pub shots: Vec<Shot>,
    pub screenplay: Vec<ScreenplayScene>,
    pub directors_cuts: Vec<DirectorsCut>,
    pub attributions: Vec<String>,
    /// sha256 over canonical JSON of every other field.
    pub seal: Sha,
}
