//! The G2/G5/G6/G8 starter documents `concept new` adds to every new concept, so a builder
//! starts from the standards instead of a blank page:
//!
//! * `docs/pcvc/MAPPING.json`: `tools/mapping_skeleton.py` with the v2 rules and `--carry`
//!   from Update's MAPPING (G2). Needs `--mapped-at YYYY-MM-DD` (the scaffold reads no
//!   clock), python3 and the standards folder; otherwise it is skipped with a TODO line.
//! * `docs/PIPE-FIT.md`: the standards template, with §3/§4 filled from MAPPING, §7 from the
//!   `pcvc_impact` fields and §8 seeded with every `"new"` definition row as a proposed
//!   tracn-api delta (G5, G8).
//! * `docs/IMPLEMENTATION.md`: the Reuse table (the five baseline items) and the
//!   `interfaceTable(slug)` routes diffed against the concept's `docs/openapi.yaml` (G6).
//! * `docs/pcvc/SHELF-BANS.proposal.json`: the gateway `shelfBans` entry built from the
//!   concept's `docs/schemas/bans.json` (+ `forbiddenRelations`).
//! * `docs/JUDGES.md` (template) and `docs/schemas/questions.catalog.json` (a question
//!   callback v1.1 stub).
//!
//! Every gap is written as `TODO-fill`, `TODO-justify` or `TODO-judgment`. The MAPPING checker
//! fails `TODO-judgment` rows, and the APPENDIX parity check Q6 fails while any of the three
//! markers (or `SCAFFOLD-STUB`) is left in `docs/`. Deterministic: no clock, no randomness,
//! no network; the same inputs give the same bytes.

use opgrok_circuit_artifact::sha256_tag;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DEFAULT_STANDARDS: &str = "/workspace/bot/supervision/standards";
/// Pinned read-only copy of tracn-private-apps `packages/room-kernel/src/interfaces.ts`.
pub const KERNEL_PIN: &str = "tools/_source/room-kernel/interfaces.ts";
pub const KERNEL_COMMIT: &str = "3863cca";
pub const UPDATE_MAPPING: &str = "concepts/bin-concept-update/docs/pcvc/MAPPING.json";

pub struct Opts {
    pub mapped_at: Option<String>,
    pub standards: PathBuf,
    pub python: String,
    pub carry: Vec<PathBuf>,
}

#[derive(Default)]
pub struct Extras {
    /// (concept-relative path, bytes) for the scaffold's writer.
    pub files: Vec<(String, Vec<u8>)>,
    /// Paths a child process wrote directly (MAPPING.json).
    pub written_by_tools: Vec<String>,
    /// Lines for SCAFFOLD-TODO.md.
    pub todo: Vec<String>,
    /// One-line results for the command output.
    pub summary: Vec<String>,
}

pub fn valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

fn rel(p: &Path, root: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).display().to_string()
}

/// Run `tools/mapping_skeleton.py`, then `check_mapping.py` on the result.
/// Ok(checker lines) or Err(reason the step was skipped).
pub fn mapping(repo: &Path, root: &Path, o: &Opts) -> Result<Vec<String>, String> {
    let date = o.mapped_at.as_deref().ok_or(
        "no --mapped-at YYYY-MM-DD given (the scaffold reads no clock, so it cannot date the MAPPING)",
    )?;
    if !valid_date(date) {
        return Err(format!("--mapped-at {date} is not YYYY-MM-DD"));
    }
    let checker = o.standards.join("check_mapping.py");
    if !checker.is_file() {
        return Err(format!(
            "standards folder {} has no check_mapping.py",
            o.standards.display()
        ));
    }
    let script = repo.join("tools/mapping_skeleton.py");
    if !script.is_file() {
        return Err(format!("{} missing", script.display()));
    }
    let out = root.join("docs/pcvc/MAPPING.json");
    let schemas = root.join("docs/schemas");
    let types = schemas.join("graph.schema.json");
    // The starter entities.csv opens with a `# SCAFFOLD-STUB` line that csv.DictReader (in
    // check_mapping.concept_types) cannot read. Stage a comment-free copy of the two grammar
    // files, run on it, then point typeSource back at the concept's own graph.schema.json.
    let ent = std::fs::read_to_string(schemas.join("entities.csv")).unwrap_or_default();
    let staged = ent.lines().any(|l| l.starts_with('#'));
    let stage = root.join("docs/pcvc/.types-stage");
    let use_types = if staged {
        std::fs::create_dir_all(&stage).map_err(|e| format!("mkdir {}: {e}", stage.display()))?;
        std::fs::copy(&types, stage.join("graph.schema.json"))
            .map_err(|e| format!("stage graph.schema.json: {e}"))?;
        let clean: String = ent
            .lines()
            .filter(|l| !l.starts_with('#'))
            .flat_map(|l| [l, "\n"])
            .collect();
        std::fs::write(stage.join("entities.csv"), clean)
            .map_err(|e| format!("stage entities.csv: {e}"))?;
        stage.join("graph.schema.json")
    } else {
        types.clone()
    };
    let result = run_mapping(root, o, &script, date, &out, &use_types, &checker, &types);
    if staged {
        let _ = std::fs::remove_dir_all(&stage);
    }
    result
}

#[allow(clippy::too_many_arguments)]
fn run_mapping(
    root: &Path,
    o: &Opts,
    script: &Path,
    date: &str,
    out: &Path,
    use_types: &Path,
    checker: &Path,
    types: &Path,
) -> Result<Vec<String>, String> {
    let mut cmd = Command::new(&o.python);
    cmd.arg(script)
        .arg(root)
        .args(["--mapped-at", date, "--standards"])
        .arg(&o.standards)
        .arg("--types")
        .arg(use_types)
        .arg("--out")
        .arg(out)
        .env("PYTHONDONTWRITEBYTECODE", "1");
    for c in &o.carry {
        cmd.arg("--carry").arg(c);
    }
    let r = cmd
        .output()
        .map_err(|e| format!("{} not runnable ({e})", o.python))?;
    if !r.status.success() {
        return Err(format!(
            "mapping_skeleton.py failed: {}",
            String::from_utf8_lossy(&r.stderr).trim()
        ));
    }
    let tally = String::from_utf8_lossy(&r.stderr)
        .lines()
        .find(|l| l.starts_with("rows "))
        .unwrap_or("")
        .to_string();
    if use_types != types {
        let mut m: Value = serde_json::from_slice(&std::fs::read(out).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let abs = types.canonicalize().unwrap_or_else(|_| types.to_path_buf());
        m["concept"]["typeSource"] = json!(abs.display().to_string());
        let mut t = serde_json::to_string_pretty(&m).unwrap();
        t.push('\n');
        std::fs::write(out, t).map_err(|e| e.to_string())?;
    }
    let c = Command::new(&o.python)
        .arg(checker)
        .arg(out)
        .arg("--types")
        .arg(use_types)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .map_err(|e| format!("{} not runnable ({e})", o.python))?;
    let mut lines: Vec<String> = String::from_utf8_lossy(&c.stdout)
        .lines()
        .take(6)
        .map(|l| l.replace(&root.display().to_string(), "<concept>"))
        .collect();
    lines.push(format!("skeleton: {tally}"));
    Ok(lines)
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn cell(x: &str) -> String {
    x.replace('|', "\\|").replace('\n', " ")
}

fn owner_of(part: &str, r: &Value) -> String {
    match part {
        "nodes" => format!("node:{}", s(&r["kind"])),
        "relations" => format!("relation:{}", s(&r["verb"])),
        _ => s(&r["owner"]).to_string(),
    }
}

/// PIPE-FIT §3 (boundary list), §4 (fields that never leave), §7 (PCVC impact), §8 (deltas)
/// as markdown, from a MAPPING.json value.
pub fn pipe_fit_sections(m: &Value) -> (String, String, String, String) {
    let parts = ["nodes", "relations", "properties"];
    let rows = |part: &str| m[part].as_array().cloned().unwrap_or_default();
    // §3: every must_not_cross_boundary=true entry, grouped by owner kind.
    let mut s3 = String::from("- Fields that must not cross a boundary (every MAPPING entry with `must_not_cross_boundary.value = true`, grouped by kind):\n");
    let mut groups: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for part in parts {
        for r in rows(part) {
            if r["must_not_cross_boundary"]["value"] != true {
                continue;
            }
            let o = owner_of(part, &r);
            let (g, item) = match part {
                "properties" => (o.clone(), s(&r["name"]).to_string()),
                _ => (o.clone(), "(the record itself)".into()),
            };
            groups.entry(g).or_default().push(item);
        }
    }
    let total: usize = groups.values().map(|v| v.len()).sum();
    for (g, items) in &groups {
        s3.push_str(&format!("  - `{g}`: {}\n", items.join(", ")));
    }
    s3.push_str(&format!(
        "  - ({total} entries; generated from `docs/pcvc/MAPPING.json`. Regenerate with `opgrok-mode-gate concept derive <concept> pipe-fit` after any MAPPING edit.)\n"
    ));
    // §4: property rows that never leave private memory.
    let mut s4 =
        String::from("| Owner (node/relation) | Field | Reason (from MAPPING) |\n|---|---|---|\n");
    for r in rows("properties") {
        if r["must_not_cross_boundary"]["value"] == true {
            s4.push_str(&format!(
                "| `{}` | `{}` | {} |\n",
                s(&r["owner"]),
                s(&r["name"]),
                cell(s(&r["must_not_cross_boundary"]["reason"]))
            ));
        }
    }
    // §7: concept-level impact, then every entry whose impact is not all-none.
    let imp = |i: &Value| {
        [
            "memory_schema",
            "possible_memory_return_shape",
            "expectations",
            "dev_branch",
        ]
        .map(|k| cell(s(&i[k])))
    };
    let mut s7 = String::from("| Change | memory schema | 'possible memory' return shape | expectations | PCVC dev branch / PR | status |\n|---|---|---|---|---|---|\n");
    let c = imp(&m["pcvc_impact"]);
    let status = |v: &[String; 4]| {
        let b = v[3].as_str();
        if v.iter().any(|x| x.starts_with("TODO")) {
            "TODO-fill".to_string()
        } else if b == "not-started" || b.is_empty() {
            "not-started".to_string()
        } else {
            b.to_string()
        }
    };
    s7.push_str(&format!(
        "| concept `{}` (MAPPING `pcvc_impact`) | {} | {} | {} | {} | {} |\n",
        s(&m["concept"]["appId"]),
        c[0],
        c[1],
        c[2],
        c[3],
        status(&c)
    ));
    let mut none_rows = 0;
    for part in parts {
        for r in rows(part) {
            let i = &r["pcvc_impact"];
            if i.is_null() {
                continue;
            }
            let v = imp(i);
            if v[0] == "none" && v[1] == "none" {
                none_rows += 1;
                continue;
            }
            s7.push_str(&format!(
                "| `{}`{} | {} | {} | {} | {} | {} |\n",
                owner_of(part, &r),
                if part == "properties" {
                    format!(".`{}`", s(&r["name"]))
                } else {
                    String::new()
                },
                v[0],
                v[1],
                v[2],
                v[3],
                status(&v)
            ));
        }
    }
    s7.push_str(&format!("\n{none_rows} per-node / per-relation entries declare `memory_schema: none` and `possible_memory_return_shape: none` (MAPPING), so they add no row.\n"));
    // §8: every "new" definition row is a proposed tracn-api delta.
    let mut s8 = String::new();
    let mut n = 0;
    for part in parts {
        for r in rows(part) {
            if r["entity_intelligence_definition"] != "new" {
                continue;
            }
            n += 1;
            let what = match part {
                "properties" => format!("`{}.{}`", s(&r["owner"]), s(&r["name"])),
                _ => format!("`{}`", owner_of(part, &r)),
            };
            s8.push_str(&format!(
                "{n}. **Proposed tracn-api delta** for {what}: MAPPING names definition `new` (no Entity Intelligence definition fits). Owner: tracn-api (`contracts/pcvc/**`). Status: not-started. Stays `feeds: [\"none\"]` and `must_not_cross_boundary: true` until the owner decides. Notes: {}\n",
                cell(s(&r["notes"]))
            ));
        }
    }
    if n == 0 {
        s8.push_str("1. TODO-fill: no MAPPING row names definition `new`. List the production-vs-design deltas found, or write \"none found\" and why (G5 rejects an empty list).\n");
    }
    (s3, s4, s7, s8)
}

/// Fill the PIPE-FIT template: blanks become TODO-fill, §3/§4/§7/§8 come from MAPPING.
pub fn pipe_fit(
    template: &str,
    concept: &str,
    app: &str,
    m: Option<&Value>,
    checker: &[String],
) -> String {
    let mut out = format!("<!-- SCAFFOLD-STUB: generated by `opgrok-mode-gate concept new {app}` from supervision/standards/PIPE-FIT.template.md. Replace every TODO-fill, then delete this line. -->\n");
    let secs = m.map(pipe_fit_sections);
    let mut section = String::new();
    let mut skip = false;
    for line in template.lines() {
        if line.starts_with("## ") {
            section = line.to_string();
            skip = false;
            out.push_str(line);
            out.push('\n');
            if let Some((s3, s4, s7, s8)) = &secs {
                let body = if line.starts_with("## 4.") {
                    Some(s4)
                } else if line.starts_with("## 7.") {
                    Some(s7)
                } else if line.starts_with("## 8.") {
                    Some(s8)
                } else {
                    None
                };
                if let Some(b) = body {
                    out.push_str(b);
                    out.push('\n');
                    skip = true;
                }
                if line.starts_with("## 3.") {
                    // keep the template's bullets, replace the boundary bullet below
                    let _ = s3;
                }
            }
            continue;
        }
        if skip {
            continue;
        }
        let l = if line.starts_with("# PIPE-FIT") {
            format!("# PIPE-FIT — {concept} (`tracn.{app}`)")
        } else if line.starts_with("- Concept / appId:") {
            format!("- Concept / appId: {concept} / `tracn.{app}`")
        } else if line.starts_with("- MAPPING file + checker result:") {
            if checker.is_empty() {
                "- MAPPING file + checker result: TODO-fill (MAPPING was not generated; see SCAFFOLD-TODO.md)".to_string()
            } else {
                format!(
                    "- MAPPING file + checker result: `python3 check_mapping.py docs/pcvc/MAPPING.json` at scaffold time → {} TODO-fill: re-run after the judgment rows are filled.",
                    checker
                        .iter()
                        .map(|c| format!("`{}`", c.trim()))
                        .collect::<Vec<_>>()
                        .join(" · ")
                )
            }
        } else if section.starts_with("## 3.")
            && line.starts_with("- Fields that must not cross a boundary")
        {
            match &secs {
                Some((s3, ..)) => s3.trim_end().to_string(),
                None => format!("{line} TODO-fill"),
            }
        } else if line.starts_with("- ") && line.trim_end().ends_with(':') {
            format!("{} TODO-fill", line.trim_end())
        } else if line.starts_with('|') && !line.starts_with("|---") {
            fill_cells(line)
        } else if line.trim() == "1." || line.trim() == "-" {
            format!("{} TODO-fill", line.trim_end())
        } else {
            line.to_string()
        };
        out.push_str(&l);
        out.push('\n');
    }
    out
}

fn fill_cells(line: &str) -> String {
    let cells: Vec<&str> = line.split('|').collect();
    if cells.len() < 3 {
        return line.to_string();
    }
    let n = cells.len();
    cells
        .iter()
        .enumerate()
        .map(|(i, c)| {
            if i > 0 && i < n - 1 && c.trim().is_empty() {
                " TODO-fill ".to_string()
            } else {
                c.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("|")
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub method: String,
    pub path: String,
    pub operation_id: String,
    pub moves: bool,
}

/// Parse `interfaceTable(slug)` out of the pinned interfaces.ts (rows in registration order).
pub fn kernel_table(ts: &str, slug: &str) -> Vec<Route> {
    let Some(start) = ts.find("export function interfaceTable") else {
        return Vec::new();
    };
    let body = &ts[start..];
    let end = body.find("\n}\n").unwrap_or(body.len());
    let mut rest = &body[..end];
    let mut out = Vec::new();
    let room = format!("/api/{slug}");
    while let Some(i) = rest.find("method: '") {
        rest = &rest[i + 9..];
        let method: String = rest.chars().take_while(|c| *c != '\'').collect();
        let Some(p) = rest.find("path: ") else { break };
        rest = &rest[p + 6..];
        let q = rest.chars().next().unwrap_or('\'');
        let path: String = rest[1..].chars().take_while(|c| *c != q).collect();
        let Some(o) = rest.find("operationId: ") else {
            break;
        };
        rest = &rest[o + 13..];
        let op = if let Some(r) = rest.strip_prefix('\'') {
            r.chars().take_while(|c| *c != '\'').collect::<String>()
        } else {
            let id: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if id == "helper" {
                "<helper>".into()
            } else {
                id
            }
        };
        let moves = rest
            .find("moves: ")
            .map(|m| rest[m + 7..].starts_with("true"))
            .unwrap_or(false);
        out.push(Route {
            method,
            path: path.replace("${room}", &room),
            operation_id: op,
            moves,
        });
    }
    out
}

/// (method, path, operationId) of every operation in an OpenAPI YAML (block style).
pub fn openapi_ops(yaml: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let mut in_paths = false;
    let mut path = String::new();
    for line in yaml.lines() {
        if !line.starts_with(' ') && !line.trim().is_empty() && !line.starts_with('#') {
            in_paths = line.trim_end() == "paths:";
            continue;
        }
        if !in_paths {
            continue;
        }
        let ind = line.len() - line.trim_start().len();
        let t = line.trim();
        if ind == 2 && t.ends_with(':') {
            path = t
                .trim_end_matches(':')
                .trim_matches(|c| c == '"' || c == '\'')
                .to_string();
        } else if ind == 4 {
            let k = t.trim_end_matches(':');
            if ["get", "post", "put", "patch", "delete"].contains(&k) {
                out.push((k.to_uppercase(), path.clone(), String::new()));
            }
        } else if ind == 6 && t.starts_with("operationId:") {
            if let Some(last) = out.last_mut() {
                last.2 = t["operationId:".len()..].trim().to_string();
            }
        }
    }
    out
}

/// Comparison key: `/apps/<slug>` and `/api/<slug>` both become `/api/<slug>`, every path
/// parameter (`:x` or `{x}`) becomes `:_`.
pub fn route_key(method: &str, path: &str, slug: &str) -> String {
    let mut p = path.to_string();
    for pre in [format!("/apps/{slug}"), format!("/api/{slug}")] {
        if p == pre || p.starts_with(&format!("{pre}/")) {
            p = format!("/api/{slug}{}", &p[pre.len()..]);
            break;
        }
    }
    let segs: Vec<String> = p
        .split('/')
        .map(|s| {
            if s.starts_with(':') || (s.starts_with('{') && s.ends_with('}')) {
                ":_".to_string()
            } else {
                s.to_string()
            }
        })
        .collect();
    format!("{} {}", method.to_uppercase(), segs.join("/"))
}

pub struct Anchor {
    pub item: &'static str,
    pub anchor: &'static str,
}

/// The five G6 baseline items (tracn-private-apps @3863cca; see tools/_source/room-kernel/PROVENANCE.md).
pub const REUSE: &[Anchor] = &[
    Anchor { item: "room-kernel `createRoomApp` + pack/verify", anchor: "`packages/room-kernel/src/app.ts:247` `createRoomApp`; `pack.ts:501` `sealCertificate`, `:609` `verifyPackZip`, `:621` `verifyMembers`" },
    Anchor { item: "room-shell `RoomWorkspace.vue`", anchor: "`packages/room-shell/RoomWorkspace.vue`" },
    Anchor { item: "gateway `catalog.ts` registration", anchor: "`gateway/src/catalog.ts:49` `apps: PrivacyApp[]` (vdr + `roomApp(correction|desk|dispute|preprint|prior)`)" },
    Anchor { item: "gateway `memory.ts` `shelfBans`", anchor: "`gateway/src/memory.ts:117-124` `shelfBans`; unlisted apps default to `['WRITE_PUBLIC']` (`assertShelf`, `:127`)" },
    Anchor { item: "room-kernel `market-maps.ts` `requires`", anchor: "`packages/room-kernel/src/market-maps.ts:24` `requires: MapNeed[]`; app helpers exist only for vdr, correction, desk, dispute, preprint, prior" },
];

/// The proposed-gap row every Reuse table carries: room-kernel does not implement
/// Idempotency-Key replay or 428-on-missing-ccv, so no concept may claim them as reused.
pub const GAP_IDEMPOTENCY_ROW: &str = "| G1 | Idempotency-Key replay (200 stored / 409 `token_replayed`) and 428 on a missing `expectedCcv` | `packages/room-kernel/src/app.ts` @3863cca: no `Idempotency-Key` handling and no 428 (`tools/_source/room-kernel/PROVENANCE.md`; `modes/schemas/VALIDATION-v1.1.md`); the kernel enforces only `expectedCcv` 409 (`app.ts:623`) | no: **proposed gap** (not reused; the kernel does not have it) | The question-callback contract requires both; room-kernel does not implement them. Issue to raise in tracn-private-apps: add Idempotency-Key replay and 428-on-missing-ccv to the `createRoomApp` routes that move the room. |\n";

/// IMPLEMENTATION.md: Reuse table + interface diff.
pub fn implementation_md(
    concept: &str,
    app: &str,
    kernel: Option<&[Route]>,
    ops: &[(String, String, String)],
) -> String {
    let mut s = format!("<!-- SCAFFOLD-STUB: generated by `opgrok-mode-gate concept new {app}`. Replace every TODO-justify / TODO-fill, then delete this line. -->\n# IMPLEMENTATION — {concept} (`tracn.{app}`)\n\n");
    s.push_str("## Reuse (DoD G6)\n\nThe runtime reuses each baseline item, or this table says what is missing, why, and the issue it raises in tracn-private-apps. Anchors: tracn-private-apps @");
    s.push_str(KERNEL_COMMIT);
    s.push_str(" (`tools/_source/room-kernel/PROVENANCE.md`).\n\n| # | Baseline item | Anchor | Reused? | Justification (what is missing, why, issue to raise in tracn-private-apps) |\n|---|---|---|---|---|\n");
    for (i, a) in REUSE.iter().enumerate() {
        s.push_str(&format!(
            "| R{} | {} | {} | TODO-justify | TODO-justify |\n",
            i + 1,
            a.item,
            a.anchor
        ));
    }
    // Never claimed as reused: room-kernel has no Idempotency-Key handling and no 428
    // (tools/_source/room-kernel/PROVENANCE.md, modes/schemas/VALIDATION-v1.1.md).
    s.push_str(GAP_IDEMPOTENCY_ROW);
    s.push_str("\nThe shelfBans proposal is `docs/pcvc/SHELF-BANS.proposal.json` (built from `docs/schemas/bans.json`).\n\n## Interface (`interfaceTable(slug)` vs `docs/openapi.yaml`)\n\n");
    let Some(k) = kernel else {
        s.push_str(&format!("TODO-fill: `{KERNEL_PIN}` (the pinned room-kernel interfaces.ts) was not found, so the route diff could not be generated.\n"));
        return s;
    };
    let cmap: std::collections::BTreeMap<String, &(String, String, String)> = ops
        .iter()
        .map(|o| (route_key(&o.0, &o.1, app), o))
        .collect();
    let kkeys: std::collections::BTreeSet<String> = k
        .iter()
        .map(|r| route_key(&r.method, &r.path, app))
        .collect();
    let matched = k
        .iter()
        .filter(|r| cmap.contains_key(&route_key(&r.method, &r.path, app)))
        .count();
    let extra: Vec<&(String, String, String)> = ops
        .iter()
        .filter(|o| !kkeys.contains(&route_key(&o.0, &o.1, app)))
        .collect();
    s.push_str(&format!("`interfaceTable('{app}')` has {} routes in total, including `GET /health` and `POST /mcp` ({} under `/api/{app}`). `docs/openapi.yaml` has {} operations. Matched {} of {}; {} kernel routes missing from the OpenAPI; {} OpenAPI operations not in the table. Paths compare with `/apps/{app}` = `/api/{app}` and every path parameter equal.\n\n",
        k.len(), k.iter().filter(|r| r.path.starts_with("/api/")).count(), ops.len(), matched, k.len(), k.len() - matched, extra.len()));
    s.push_str("| # | Method | Kernel route | operationId | Moves the room | In docs/openapi.yaml | Status |\n|---|---|---|---|---|---|---|\n");
    for (i, r) in k.iter().enumerate() {
        let key = route_key(&r.method, &r.path, app);
        let (inapi, status) = match cmap.get(&key) {
            Some(o) => (
                format!(
                    "`{} {}` ({})",
                    o.0,
                    o.1,
                    if o.2.is_empty() {
                        "no operationId"
                    } else {
                        &o.2
                    }
                ),
                "matched".to_string(),
            ),
            None => (
                "no".to_string(),
                "TODO-justify: add it to docs/openapi.yaml, or say why this room does not serve it"
                    .to_string(),
            ),
        };
        s.push_str(&format!(
            "| K{} | {} | `{}` | `{}` | {} | {} | {} |\n",
            i + 1,
            r.method,
            r.path,
            r.operation_id,
            if r.moves { "yes (expectedCcv)" } else { "no" },
            inapi,
            status
        ));
    }
    if !extra.is_empty() {
        s.push_str("\nOpenAPI operations the kernel does not declare (drift):\n\n| # | Method | Path | operationId | Status |\n|---|---|---|---|---|\n");
        for (i, o) in extra.iter().enumerate() {
            s.push_str(&format!("| X{} | {} | `{}` | `{}` | TODO-justify: concept-only route; register it in room-kernel (`tools/:name` is the kernel's extension point) or justify it |\n", i + 1, o.0, o.1, o.2));
        }
    }
    s
}

/// The gateway `shelfBans` entry for this app, from bans.json verbs + forbiddenRelations.
pub fn shelf_bans(app: &str, bans: Option<&[u8]>, graph_schema: Option<&Value>) -> Value {
    let b: Value = bans
        .and_then(|x| serde_json::from_slice(x).ok())
        .unwrap_or(Value::Null);
    let mut verbs: Vec<String> = vec!["WRITE_PUBLIC".into()];
    let mut add = |v: &Value| {
        for x in v
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str())
        {
            if !verbs.iter().any(|y| y == x) {
                verbs.push(x.to_string());
            }
        }
    };
    add(&b["verbs"]);
    let forbidden = graph_schema
        .map(|g| g["forbiddenRelations"].clone())
        .unwrap_or(Value::Null);
    add(&forbidden);
    let quoted: Vec<String> = verbs.iter().map(|v| format!("'{v}'")).collect();
    let stub = bans.is_some_and(|x| x.windows(13).any(|w| w == b"SCAFFOLD-STUB"));
    let mut v = json!({
        "spec": "supergrok-tracn.shelf-bans-proposal.v1",
        "appId": format!("tracn.{app}"),
        "status": "proposal: not applied; the tracn-private-apps owner applies it",
        "target": {
            "repo": "tracn-private-apps",
            "file": "gateway/src/memory.ts",
            "symbol": "shelfBans",
            "anchor": format!("memory.ts:117-124 @{KERNEL_COMMIT}"),
            "default_when_unlisted": ["WRITE_PUBLIC"],
        },
        "verbs": verbs,
        "entry": format!("  'tracn.{app}': [{}],", quoted.join(", ")),
        "derived_from": {
            "docs/schemas/bans.json": bans.map(sha256_tag),
            "docs/schemas/bans.json verbs": b["verbs"],
            "docs/schemas/graph.schema.json forbiddenRelations": forbidden,
        },
    });
    if stub || bans.is_none() {
        v["review"] = json!("TODO-fill: docs/schemas/bans.json is still the starter stub (or missing). Write the app's bans, then regenerate with `opgrok-mode-gate concept derive <concept> shelf-bans`.");
    }
    v
}

pub fn judges_md(
    template: &str,
    app: &str,
    concept: &str,
    like: &str,
    date: Option<&str>,
) -> String {
    let body = template
        .replace("{{APP}}", app)
        .replace("{{CONCEPT}}", concept)
        .replace("{{N}}", "1")
        .replace("{{DATE}}", date.unwrap_or("TODO-fill"))
        .replace("{{COMMIT}}", "TODO-fill")
        .replace("{{BASELINE_APP}}", like);
    format!("<!-- SCAFFOLD-STUB: generated by `opgrok-mode-gate concept new {app}` from bin-concept-template/docs/JUDGES.md.tmpl. TODO-fill: run the judge panel, fill every verdict, then delete this line. -->\n{body}")
}

/// A question callback v1.1 catalog stub: one hidden root question on the kernel answer route.
pub fn questions_stub(app: &str) -> Value {
    json!({
        "$comment": format!("SCAFFOLD-STUB: question callback catalog stub (modes/schemas/question-callback.schema.json v1.1). TODO-fill every question per the question-callback-contract skill, validate with modes/schemas/tools/validate_question_callback.py, then delete this comment."),
        "spec": "supergrok-tracn.question-callback.v1.1",
        "app": app,
        "catalog_version": "0.0.1",
        "root": [format!("{app}.q.root")],
        "deliverable_fields": [{"field": "/TODO-fill", "from": [format!("{app}.q.root")]}],
        "questions": [{
            "id": format!("{app}.q.root"),
            "parent": null,
            "intent": "TODO-fill: one sentence on what the answer unlocks in the deliverable.",
            "callback": {
                "token_format": "<app>:<qid>:<ctx16>:<nonce8>",
                "ctx16": "first 16 hex of sha256(canonical JSON of {context_in values, ccv})",
                "nonce8": "first 8 hex of sha256(room_id|qid|ccv|attempt)",
                "lifetime": "until the context version (ccv) changes or the room seals",
                "replay": {"same_key_same_body": "200 with the stored result, no second write", "same_key_other_body": "409 token_replayed", "moved_ccv": "409 stale_ccv"}
            },
            "context_in": [],
            "route": {
                "method": "POST", "path": format!("/api/{app}/rooms/:id/answer"), "operationId": "answerSave",
                "idempotency_key": {"required": true, "pattern": "^[A-Za-z0-9._~-]{8,128}$"},
                "expected_ccv": {"required": true, "mismatch_status": 409, "missing_status": 428}
            },
            "response": {"entity": "todo_fill", "schema": format!("schemas/answers/{app}.q.root.schema.json"), "writes": {"nodes": ["n.todo_fill"], "relations": [], "properties": []}},
            "source_class": "existing-memory",
            "who_answers": "system",
            "user_visible": false,
            "enrichment": {"allowed": true, "precedence": ["owner-lock", "certified", "existing-memory", "external-driver", "generated"]},
            "trust": {"states": ["Draft", "Needs evidence", "Saved"], "absence_code": "todo_fill", "transitions": [{"from": "Draft", "to": "Saved", "on": "evidence certified"}], "seal_blockers": ["TODO-fill: required and not Saved or a typed Absence"]},
            "spawns": [],
            "failure": [
                {"code": "stale_ccv", "status": 409, "copy": "TODO-fill: The record changed since you opened this. Reload, then answer again.", "retry": "after re-read"},
                {"code": "token_replayed", "status": 409, "copy": "TODO-fill: This answer was already saved with a different body. Reload to see it.", "retry": "never"}
            ],
            "tests": {"mode2_fixture": format!("inputs/fixtures/{app}-todo-fill.json"), "smoke": ["happy", "drift"]}
        }]
    })
}

pub fn pretty(v: &Value) -> Vec<u8> {
    (serde_json::to_string_pretty(v).unwrap() + "\n").into_bytes()
}

/// Generate every extra for the concept at `root` (its docs/ already written).
pub fn generate(
    repo: &Path,
    root: &Path,
    app: &str,
    concept: &str,
    like: &str,
    o: &Opts,
) -> Extras {
    let mut x = Extras::default();
    // (a) MAPPING
    let checker = match mapping(repo, root, o) {
        Ok(lines) => {
            x.written_by_tools.push("docs/pcvc/MAPPING.json".into());
            x.summary.push(format!(
                "MAPPING: docs/pcvc/MAPPING.json from tools/mapping_skeleton.py (v2 rules{}); check_mapping: {}",
                if o.carry.is_empty() {
                    ", no --carry".to_string()
                } else {
                    format!(
                        ", --carry {}",
                        o.carry.iter().map(|c| rel(c, repo)).collect::<Vec<_>>().join(", ")
                    )
                },
                lines.first().map(|l| l.split_whitespace().nth(1).unwrap_or("?")).unwrap_or("?")
            ));
            x.todo.push("Fill every TODO-judgment row of docs/pcvc/MAPPING.json (keep them with `tools/mapping_skeleton.py <concept> --merge docs/pcvc/MAPPING.json`) until `check_mapping.py` reports PASS 100% (G2).".into());
            lines
        }
        Err(why) => {
            x.todo.push(format!("TODO-fill: docs/pcvc/MAPPING.json was not generated: {why}. Run `python3 tools/mapping_skeleton.py concepts/{concept} --mapped-at YYYY-MM-DD --carry {UPDATE_MAPPING}`."));
            x.summary.push(format!("MAPPING: skipped ({why})"));
            Vec::new()
        }
    };
    let m: Option<Value> = std::fs::read(root.join("docs/pcvc/MAPPING.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    // (b) PIPE-FIT
    match std::fs::read_to_string(o.standards.join("PIPE-FIT.template.md")) {
        Ok(t) => {
            x.files.push((
                "docs/PIPE-FIT.md".into(),
                pipe_fit(&t, concept, app, m.as_ref(), &checker).into_bytes(),
            ));
            x.todo.push("Fill docs/PIPE-FIT.md (every hop Status, contracts, write map, failure map, §8 deltas; G5) and re-derive §3/§4/§7/§8 with `opgrok-mode-gate concept derive <concept> pipe-fit` after MAPPING changes.".into());
        }
        Err(_) => x.todo.push(format!(
            "TODO-fill: docs/PIPE-FIT.md not generated: {} missing.",
            o.standards.join("PIPE-FIT.template.md").display()
        )),
    }
    // (c) IMPLEMENTATION
    let ts = std::fs::read_to_string(repo.join(KERNEL_PIN)).ok();
    let k = ts.as_deref().map(|t| kernel_table(t, app));
    let ops = std::fs::read_to_string(root.join("docs/openapi.yaml"))
        .map(|y| openapi_ops(&y))
        .unwrap_or_default();
    x.files.push((
        "docs/IMPLEMENTATION.md".into(),
        implementation_md(concept, app, k.as_deref(), &ops).into_bytes(),
    ));
    x.todo.push(
        "Fill the Reuse table and every interface TODO-justify in docs/IMPLEMENTATION.md (G6)."
            .into(),
    );
    // (d) shelfBans proposal
    let bans = std::fs::read(root.join("docs/schemas/bans.json")).ok();
    let gs: Option<Value> = std::fs::read(root.join("docs/schemas/graph.schema.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok());
    x.files.push((
        "docs/pcvc/SHELF-BANS.proposal.json".into(),
        pretty(&shelf_bans(app, bans.as_deref(), gs.as_ref())),
    ));
    // (e) JUDGES + questions catalog stub
    match std::fs::read_to_string(repo.join("concepts/bin-concept-template/docs/JUDGES.md.tmpl")) {
        Ok(t) => x.files.push(("docs/JUDGES.md".into(), judges_md(&t, app, concept, like, o.mapped_at.as_deref()).into_bytes())),
        Err(_) => x.todo.push("TODO-fill: docs/JUDGES.md not generated: concepts/bin-concept-template/docs/JUDGES.md.tmpl missing.".into()),
    }
    x.files.push((
        "docs/schemas/questions.catalog.json".into(),
        pretty(&questions_stub(app)),
    ));
    x.todo.push("Write docs/schemas/questions.catalog.json under the question callback contract (schema v1.1) and run the judge panel into docs/JUDGES.md.".into());
    x.summary.push(format!(
        "PIPE-FIT, IMPLEMENTATION (Reuse 5 items; interfaceTable {} routes vs {} OpenAPI ops), SHELF-BANS proposal, JUDGES, questions.catalog stub",
        k.as_ref().map(|k| k.len()).unwrap_or(0),
        ops.len()
    ));
    x
}

/// `concept derive <dir> (pipe-fit|shelf-bans|interfaces)`: re-derive one generated piece
/// from the concept's current files, to stdout.
pub fn derive(repo: &Path, args: &[String]) -> Result<String, String> {
    let dir = PathBuf::from(
        args.first()
            .ok_or("usage: concept derive <concept-dir> pipe-fit|shelf-bans|interfaces")?,
    );
    let what = args.get(1).map(String::as_str).unwrap_or("");
    let meta: Value = serde_json::from_slice(
        &std::fs::read(dir.join("CONCEPT.json")).map_err(|e| format!("CONCEPT.json: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
    let app = meta["app"]
        .as_str()
        .ok_or("CONCEPT.json has no app")?
        .to_string();
    let concept = meta["concept"].as_str().unwrap_or("").to_string();
    match what {
        "pipe-fit" => {
            let m: Value = serde_json::from_slice(
                &std::fs::read(dir.join("docs/pcvc/MAPPING.json"))
                    .map_err(|e| format!("MAPPING.json: {e}"))?,
            )
            .map_err(|e| e.to_string())?;
            let (s3, s4, s7, s8) = pipe_fit_sections(&m);
            Ok(format!(
                "## 3. (boundary bullet)\n{s3}\n## 4.\n{s4}\n## 7.\n{s7}\n## 8.\n{s8}"
            ))
        }
        "shelf-bans" => {
            let bans = std::fs::read(dir.join("docs/schemas/bans.json")).ok();
            let gs: Option<Value> = std::fs::read(dir.join("docs/schemas/graph.schema.json"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok());
            Ok(String::from_utf8(pretty(&shelf_bans(&app, bans.as_deref(), gs.as_ref()))).unwrap())
        }
        "interfaces" => {
            let ts = std::fs::read_to_string(repo.join(KERNEL_PIN))
                .map_err(|e| format!("{KERNEL_PIN}: {e}"))?;
            let k = kernel_table(&ts, &app);
            let ops = std::fs::read_to_string(dir.join("docs/openapi.yaml"))
                .map(|y| openapi_ops(&y))
                .unwrap_or_default();
            Ok(implementation_md(&concept, &app, Some(&k), &ops))
        }
        _ => Err("usage: concept derive <concept-dir> pipe-fit|shelf-bans|interfaces".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_table_parses_the_pinned_file_29_rows() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let Ok(ts) = std::fs::read_to_string(repo.join(KERNEL_PIN)) else {
            return;
        };
        let k = kernel_table(&ts, "cap");
        assert_eq!(k.len(), 29);
        assert_eq!(
            k.iter().filter(|r| r.path.starts_with("/api/cap")).count(),
            27
        );
        assert!(k.contains(&Route {
            method: "POST".into(),
            path: "/api/cap/rooms/:id/answer".into(),
            operation_id: "answerSave".into(),
            moves: true
        }));
        assert!(k
            .iter()
            .any(|r| r.path == "/health" && r.operation_id == "health"));
        assert!(k
            .iter()
            .any(|r| r.path == "/mcp" && r.operation_id == "mcp"));
        assert!(k
            .iter()
            .any(|r| r.path == "/api/cap/rooms/:id/tools/:name" && r.operation_id == "toolRun"));
        assert!(k
            .iter()
            .any(|r| r.path == "/api/cap/rooms/:id/helper" && r.operation_id == "<helper>"));
    }

    #[test]
    fn route_keys_equate_apps_api_and_params() {
        assert_eq!(
            route_key("post", "/apps/cap/rooms/{id}/answer", "cap"),
            route_key("POST", "/api/cap/rooms/:id/answer", "cap")
        );
        assert_ne!(
            route_key("GET", "/api/cap/rooms/:id", "cap"),
            route_key("DELETE", "/api/cap/rooms/:id", "cap")
        );
        assert_eq!(route_key("GET", "/health", "cap"), "GET /health");
    }

    #[test]
    fn openapi_ops_reads_block_paths() {
        let y = "openapi: 3.1.0\npaths:\n  \"/apps/cap/rooms/{id}/answer\":\n    post:\n      operationId: cap.answer\n  /health:\n    get:\n      operationId: health\ncomponents:\n  x:\n    get:\n";
        let o = openapi_ops(y);
        assert_eq!(
            o,
            vec![
                (
                    "POST".into(),
                    "/apps/cap/rooms/{id}/answer".into(),
                    "cap.answer".into()
                ),
                ("GET".into(), "/health".into(), "health".into())
            ]
        );
        assert!(openapi_ops("paths: {}\n").is_empty());
    }

    #[test]
    fn shelf_bans_union_is_ordered_and_flags_stubs() {
        let b = br#"{"verbs": ["AVERAGE", "WRITE_PUBLIC", "CONVERT_SILENT"]}"#;
        let g = json!({"forbiddenRelations": ["WRITE_PUBLIC", "TYPE_FD"]});
        let v = shelf_bans("cap", Some(b), Some(&g));
        assert_eq!(
            v["verbs"],
            json!(["WRITE_PUBLIC", "AVERAGE", "CONVERT_SILENT", "TYPE_FD"])
        );
        assert_eq!(
            v["entry"],
            "  'tracn.cap': ['WRITE_PUBLIC', 'AVERAGE', 'CONVERT_SILENT', 'TYPE_FD'],"
        );
        assert!(v.get("review").is_none());
        let s = shelf_bans(
            "cap",
            Some(br#"{"$comment": "SCAFFOLD-STUB", "verbs": []}"#),
            None,
        );
        assert!(s["review"].as_str().unwrap().starts_with("TODO-fill"));
    }

    #[test]
    fn pipe_fit_sections_seed_new_rows_as_deltas_and_say_todo_when_none() {
        let m = json!({"concept": {"appId": "tracn.cap"}, "pcvc_impact": {"memory_schema": "none", "possible_memory_return_shape": "none", "expectations": "x", "dev_branch": "not-started"},
            "nodes": [{"kind": "pool", "entity_intelligence_definition": "new", "must_not_cross_boundary": {"value": true, "reason": "r"}, "notes": "hand: d1", "pcvc_impact": {"memory_schema": "none", "possible_memory_return_shape": "none"}}],
            "relations": [], "properties": [{"owner": "node:pool", "name": "reserved", "entity_intelligence_definition": "private-only", "must_not_cross_boundary": {"value": true, "reason": "why"}}]});
        let (s3, s4, s7, s8) = pipe_fit_sections(&m);
        assert!(s3.contains("`node:pool`: (the record itself), reserved"));
        assert!(s4.contains("| `node:pool` | `reserved` | why |"));
        assert!(s7.contains("| concept `tracn.cap`"));
        assert!(s8.starts_with("1. **Proposed tracn-api delta** for `node:pool`"));
        assert!(s8.contains("Owner: tracn-api"));
        let (_, _, _, none) =
            pipe_fit_sections(&json!({"nodes": [], "relations": [], "properties": []}));
        assert!(none.contains("TODO-fill"));
    }

    #[test]
    fn dates_are_checked_not_read() {
        assert!(valid_date("2026-10-04"));
        assert!(!valid_date("2026-1-04"));
        assert!(!valid_date("today"));
    }
}
