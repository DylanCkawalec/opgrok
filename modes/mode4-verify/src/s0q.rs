//! Mode 4 pieces that come from the S0 foundation:
//!
//! * **Layout profile** (canonical `docs/schemas/` vs vdr `docs/10-vdr-tab/contracts/`),
//!   detected from the baseline app's path set (or the concept's own, for a new app).
//! * **Sealed files**: bytes the five-room plan freezes. They are never promoted; Mode 4
//!   reports them as "kept from baseline". Sources: `five-rooms-execution-plan.md:101`
//!   ("Frozen bytes (`graph.json`, `letter.pdf`, `CERTIFICATE.json`, `out/**`, the six
//!   JPGs, `wireframe.html`) are read in Phase F and not rewritten"), `:141` ("Bytes under
//!   `out/`, the six frame JPGs, and `wireframe.html` are not rewritten") and `:912` ("No
//!   edit to `APPENDIX/<room>/docs/out/`, the six JPGs, or `wireframe.html`").
//! * **Q7**: the ten S0 Mode 2 circuits on the concept's own definition and ERD, mapped to
//!   the plan's defect list D-1..D-12 (plan 01 §1.6). A concept may inherit a baseline
//!   defect (reported) but may not add one: its failing enforced constraints must be a
//!   subset of its baseline app's (the read-only fixture run); a new app must fail none.

use opgrok_mode2_runtime::s0::{appdef::AppDef, fixtures, suite};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Canonical,
    Vdr,
}

impl Layout {
    pub fn tag(self) -> &'static str {
        match self {
            Layout::Canonical => "canonical",
            Layout::Vdr => "vdr",
        }
    }
    /// Folder of the app catalogs (entities/relations/probes/graph schema), `docs`-relative.
    pub fn catalog_dir(self) -> &'static str {
        match self {
            Layout::Canonical => "schemas",
            Layout::Vdr => "10-vdr-tab/contracts",
        }
    }
}

/// vdr when the path set has the vdr contracts folder; canonical otherwise.
pub fn layout_of<'a>(paths: impl IntoIterator<Item = &'a str>) -> Layout {
    if paths
        .into_iter()
        .any(|p| p == "10-vdr-tab/contracts" || p.starts_with("10-vdr-tab/contracts/"))
    {
        Layout::Vdr
    } else {
        Layout::Canonical
    }
}

pub const SEALED_CITE: &str = "five-rooms-execution-plan.md:101, :141, :912";

/// Is `path` (`docs`-relative) a sealed byte? Returns the rule that seals it.
pub fn sealed(path: &str, layout: Layout) -> Option<&'static str> {
    let jpg_in = |dir: &str| {
        path.strip_prefix(dir)
            .and_then(|r| r.strip_prefix('/'))
            .is_some_and(|r| !r.contains('/') && r.ends_with(".jpg"))
    };
    if matches!(path, "graph.json" | "letter.pdf" | "CERTIFICATE.json") {
        return Some("frozen root bytes (graph.json, letter.pdf, CERTIFICATE.json)");
    }
    if path == "out" || path.starts_with("out/") {
        return Some("frozen out/**");
    }
    if jpg_in("design/frames") {
        return Some("frozen frame JPG");
    }
    if path == "design/wireframe.html" {
        return Some("frozen wireframe.html");
    }
    if layout == Layout::Vdr {
        if jpg_in("10-vdr-tab/design/frames") {
            return Some("frozen frame JPG (vdr)");
        }
        if path == "10-vdr-tab/design/wireframe.html" {
            return Some("frozen wireframe.html (vdr)");
        }
        // Assumption A-VDRPACK: a sealed historical pack is frozen like out/**.
        if path.starts_with("10-vdr-tab/evidence/packs/") {
            return Some("sealed historical pack (assumption A-VDRPACK: frozen like out/**)");
        }
    }
    None
}

/// D-item -> the S0 constraint ids that detect it (enforced or informational). D-9, D-10
/// and D-11 are document drift (version label, packet id, member count) that no S0
/// circuit reads.
pub const D_MAP: [(&str, &str, &[&str]); 12] = [
    (
        "D-1",
        "node records use kind/name/collapse, not the schema's record shape",
        &["C-GR4", "C-GR5"],
    ),
    (
        "D-2",
        "kind declared only in graph.schema nodeProperties",
        &["C-GR1.D2"],
    ),
    (
        "D-3",
        "placeholder values (number refs that resolve to nothing)",
        &["C-NU2"],
    ),
    ("D-4", "spine names an omitted endpoint", &["C-LP5"]),
    ("D-5", "edge runs against its catalog ends", &["C-GR3"]),
    ("D-6", "lineup.support holds edge ids", &["C-LP.D6"]),
    ("D-7", "probe property is not an ERD property", &["C-PR.D7"]),
    ("D-8", "required slot without a probe", &["C-PR.D8"]),
    ("D-9", "version label drift (document)", &[]),
    ("D-10", "packet id / relation drift (document)", &[]),
    ("D-11", "member-count drift between plans (document)", &[]),
    (
        "D-12",
        "owner-only declarations routed to search or generation",
        &["C-PR3"],
    ),
];

/// (failing enforced ids, failing informational ids) of a suite run.
pub fn failing(run: &suite::SuiteRun) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut enforced = BTreeSet::new();
    let mut info = BTreeSet::new();
    for e in &run.envelopes {
        for c in e.constraints.iter().filter(|c| !c.holds) {
            enforced.insert(c.constraint_id.clone());
        }
        for r in e.output["rules"].as_array().into_iter().flatten() {
            if r["enforced"] == false && r["holds"] == false {
                if let Some(id) = r["id"].as_str() {
                    info.insert(id.to_string());
                }
            }
        }
    }
    (enforced, info)
}

pub struct Q7 {
    pub pass: bool,
    pub detail: String,
    pub items: Vec<String>,
    pub report: Value,
}

/// Run the S0 suite on the concept (`docs/` + `inputs/erd.graph.json`, letter lines and
/// sources when present) and, for a baseline app, on the read-only baseline fixture.
pub fn q7(concept: &Path, base: &Path, app: &str, target_app: &str) -> Q7 {
    let opt = |p: &str| {
        let x = concept.join(p);
        x.exists().then_some(x)
    };
    let mine = suite::run(&suite::SuiteInput {
        app: target_app.to_string(),
        docs: concept.join("docs"),
        graph: opt("inputs/erd.graph.json"),
        letter: opt("inputs/letter.lines.json"),
        sources_dir: opt("inputs/sources"),
        ..Default::default()
    });
    let mine = match mine {
        Ok(r) => r,
        Err(e) => {
            return Q7 {
                pass: false,
                detail: "S0 suite could not run on the concept".into(),
                items: vec![e],
                report: Value::Null,
            }
        }
    };
    let in_baseline = base.join(app).join("docs").is_dir() && app == target_app;
    let theirs = if in_baseline {
        let ov = fixtures::overlay_dir().join(format!("{app}.bans.json"));
        suite::run(&suite::SuiteInput {
            app: app.to_string(),
            docs: base.join(app).join("docs"),
            overlay: ov.is_file().then_some(ov),
            ..Default::default()
        })
        .ok()
    } else {
        None
    };
    let (m_enf, m_info) = failing(&mine);
    let (b_enf, b_info) = theirs.as_ref().map(failing).unwrap_or_default();
    let new: Vec<String> = m_enf.difference(&b_enf).cloned().collect();
    let inherited: Vec<String> = m_enf.intersection(&b_enf).cloned().collect();
    let fixed: Vec<String> = b_enf.difference(&m_enf).cloned().collect();
    let owner_only = AppDef::load(&concept.join("docs"), target_app)
        .map(|d| !d.owner_only.is_empty())
        .unwrap_or(false);
    let ditems: Vec<Value> = D_MAP
        .iter()
        .map(|(d, what, ids)| {
            let hit = |set: &BTreeSet<String>| ids.iter().any(|i| set.contains(*i));
            let status = if ids.is_empty() {
                "not machine-checked (document drift)"
            } else if *d == "D-12" && !owner_only {
                if hit(&m_enf) {
                    "present"
                } else {
                    "clear (no ownerOnly list declared; C-PR3 covers origin=owner only)"
                }
            } else if hit(&m_enf) || hit(&m_info) {
                if theirs.is_some() && (hit(&b_enf) || hit(&b_info)) {
                    "inherited from baseline"
                } else {
                    "present"
                }
            } else if theirs.is_some() && (hit(&b_enf) || hit(&b_info)) {
                "fixed vs baseline"
            } else {
                "clear"
            };
            json!({"id": d, "what": what, "constraints": ids, "status": status})
        })
        .collect();
    let mut items: Vec<String> = new
        .iter()
        .map(|c| format!("new failing constraint {c} (not failing on the baseline app)"))
        .collect();
    if !in_baseline {
        items = m_enf
            .iter()
            .map(|c| format!("{c} fails on a new app's own definition"))
            .collect();
    }
    let pass = items.is_empty();
    let detail = format!(
        "{}/{} circuits PASS on the concept; {} inherited, {} new, {} fixed vs {}; D-items: {}",
        mine.report["pass"],
        mine.report["total"],
        inherited.len(),
        new.len(),
        fixed.len(),
        if in_baseline {
            format!("APPENDIX/{app} (read-only fixture run)")
        } else {
            "no baseline app (new app: must fail none)".into()
        },
        ditems
            .iter()
            .filter(|d| d["status"] != "clear"
                && !d["status"]
                    .as_str()
                    .unwrap_or("")
                    .starts_with("not machine"))
            .map(|d| format!(
                "{} {}",
                d["id"].as_str().unwrap_or(""),
                d["status"].as_str().unwrap_or("")
            ))
            .collect::<Vec<_>>()
            .join("; ")
    );
    Q7 {
        pass,
        detail,
        items,
        report: json!({
            "suite": mine.report,
            "baseline_suite": theirs.as_ref().map(|t| t.report.clone()),
            "failing": m_enf, "info": m_info,
            "baseline_failing": b_enf,
            "inherited": inherited, "new": new, "fixed": fixed,
            "d_items": ditems,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_canonical_and_vdr() {
        let c = Layout::Canonical;
        for p in [
            "graph.json",
            "letter.pdf",
            "CERTIFICATE.json",
            "out/graph.json",
            "out/tamper/graph.json",
            "design/frames/01-empty.jpg",
            "design/wireframe.html",
        ] {
            assert!(sealed(p, c).is_some(), "{p}");
        }
        for p in [
            "schemas/graph.json",
            "design/frames/README.md",
            "design/frames/x/y.jpg",
            "outline.md",
            "schemas/bans.json",
            "10-vdr-tab/evidence/packs/a/CERTIFICATE.json",
        ] {
            assert!(sealed(p, c).is_none(), "{p}");
        }
        let v = Layout::Vdr;
        for p in [
            "10-vdr-tab/design/frames/01-empty-v3.jpg",
            "10-vdr-tab/design/wireframe.html",
            "10-vdr-tab/evidence/packs/a/pack.zip",
        ] {
            assert!(sealed(p, v).is_some(), "{p}");
        }
        assert!(sealed("10-vdr-tab/design/frames/README.md", v).is_none());
    }

    #[test]
    fn layout_detection() {
        assert_eq!(
            layout_of(["schemas/entities.csv", "README.md"]),
            Layout::Canonical
        );
        assert_eq!(
            layout_of(["10-vdr-tab/contracts/relations.catalog.csv"]),
            Layout::Vdr
        );
        assert_eq!(Layout::Vdr.catalog_dir(), "10-vdr-tab/contracts");
    }
}
