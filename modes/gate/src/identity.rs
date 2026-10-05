//! Concept identity + collision guard for `concept new` (twin of `tools/agentkit/identity.py`,
//! which `just gates` runs on existing concepts).
//!
//! A concept carries `identity.registry_id` (the `plans/tracn-100-registry.json` entry whose
//! slug is the concept's app). Its slug and display name must not match, case and punctuation
//! ignored: any OTHER registry entry (slug, app name, full_name before " ("), any OTHER
//! `bin-concept-*` folder under the target concepts root (its slug or identity.display_name),
//! or any original pack folder in plan 01 §7.2 that maps to another concept.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// §7.2 fallback when plan 01 is not on disk (folder name, bin-concept slug).
const PACKS_FALLBACK: &[(&str, &str)] = &[
    ("Correction-plan-concept", "correction"),
    ("Desk-note-concept", "desk"),
    ("Dispute-plan-concept", "dispute"),
    ("Preprint-concept", "preprint"),
    ("Prior-art-plan-concept", "prior"),
    ("VDR concept", "vdr"),
];
const SUFFIXES: &[&str] = &["-plan-concept", "-note-concept", "-concept", " concept"];

pub fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub id: i64,
    pub slug: String,
    pub app: String,
    pub full_name: String,
}

impl Entry {
    fn keys(&self) -> Vec<String> {
        let short = self.full_name.split(" (").next().unwrap_or("");
        [norm(&self.slug), norm(&self.app), norm(short)]
            .into_iter()
            .filter(|k| !k.is_empty())
            .collect()
    }
}

pub fn load_registry(path: &Path) -> Result<Vec<Entry>, String> {
    let v: Value = serde_json::from_slice(
        &std::fs::read(path).map_err(|e| format!("registry {}: {e}", path.display()))?,
    )
    .map_err(|e| format!("registry {}: {e}", path.display()))?;
    let apps = v["apps"].as_array().ok_or("registry: no `apps` array")?;
    Ok(apps
        .iter()
        .filter_map(|a| {
            Some(Entry {
                id: a["id"].as_i64()?,
                slug: a["slug"].as_str()?.to_string(),
                app: a["app"].as_str().unwrap_or("").to_string(),
                full_name: a["full_name"].as_str().unwrap_or("").to_string(),
            })
        })
        .collect())
}

/// Plan 01 §7.2 rows (folder name, slug) from the first roadmap that has the table.
pub fn load_packs(roadmaps: &[PathBuf]) -> (Vec<(String, String)>, String) {
    for p in roadmaps {
        let Ok(t) = std::fs::read_to_string(p) else { continue };
        let Some(start) = t.find("### 7.2 ") else { continue };
        let body = &t[start + 8..];
        let body = &body[..body.find("\n### ").unwrap_or(body.len())];
        let mut rows = Vec::new();
        for line in body.lines() {
            let Some(rest) = line.strip_prefix("| `") else { continue };
            let Some(end) = rest.find('`') else { continue };
            let Some(i) = rest.find("`concepts/bin-concept-") else { continue };
            let tail = &rest[i + "`concepts/bin-concept-".len()..];
            let Some(j) = tail.find('`') else { continue };
            rows.push((rest[..end].to_string(), tail[..j].to_string()));
        }
        if !rows.is_empty() {
            return (rows, p.display().to_string());
        }
    }
    (
        PACKS_FALLBACK
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect(),
        "fallback (plan 01 §7.2 not on disk)".into(),
    )
}

fn pack_keys(name: &str) -> Vec<String> {
    let low = name.to_ascii_lowercase();
    let mut k = vec![norm(name)];
    for s in SUFFIXES {
        if low.ends_with(s) {
            k.push(norm(&name[..name.len() - s.len()]));
        }
    }
    if low.ends_with("-note-concept") {
        k.push(norm(&name[..name.len() - "-concept".len()]));
    }
    k.retain(|x| !x.is_empty());
    k
}

fn folder_keys(d: &Path, slug: &str) -> Vec<String> {
    let mut k = vec![norm(slug)];
    if let Ok(b) = std::fs::read(d.join("CONCEPT.json")) {
        if let Ok(v) = serde_json::from_slice::<Value>(&b) {
            if let Some(n) = v["identity"]["display_name"].as_str() {
                k.push(norm(n));
            }
        }
    }
    k.retain(|x| !x.is_empty());
    k
}

/// Every conflict for (slug, display name, registry id); empty = clear.
pub fn collisions(
    slug: &str,
    display: &str,
    registry_id: Option<i64>,
    registry: &[Entry],
    concept_roots: &[PathBuf],
    packs: &[(String, String)],
) -> Vec<String> {
    let mut out = Vec::new();
    let cand: Vec<(&str, &str, String)> = [("slug", slug), ("display name", display)]
        .into_iter()
        .map(|(w, v)| (w, v, norm(v)))
        .filter(|c| !c.2.is_empty())
        .collect();
    match registry_id {
        None => out.push("no registry id (pass --registry-id N; CONCEPT.json identity.registry_id)".into()),
        Some(id) => match registry.iter().find(|e| e.id == id) {
            None => out.push(format!("registry id {id} is not in the registry")),
            Some(e) if e.slug != slug => {
                out.push(format!("registry id {id} is `{}`, not `{slug}`", e.slug))
            }
            _ => {}
        },
    }
    for e in registry.iter().filter(|e| Some(e.id) != registry_id) {
        let keys = e.keys();
        for (w, v, k) in &cand {
            if keys.contains(k) {
                out.push(format!("{w} `{v}` matches registry {} `{}` ({})", e.id, e.slug, e.app));
            }
        }
    }
    for root in concept_roots {
        let Ok(rd) = std::fs::read_dir(root) else { continue };
        let mut dirs: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
        dirs.sort();
        for d in dirs {
            let name = d.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            let Some(s) = name.strip_prefix("bin-concept-") else { continue };
            if s == "template" || !d.is_dir() {
                continue;
            }
            let keys = folder_keys(&d, s);
            for (w, v, k) in &cand {
                if keys.contains(k) {
                    out.push(format!("{w} `{v}` matches existing folder {}", d.display()));
                }
            }
        }
    }
    for (name, owner) in packs.iter().filter(|(_, o)| o != slug) {
        let keys = pack_keys(name);
        for (w, v, k) in &cand {
            if keys.contains(k) {
                out.push(format!(
                    "{w} `{v}` matches original pack folder `{name}` (bin-concept-{owner})"
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg() -> Vec<Entry> {
        vec![
            Entry { id: 3, slug: "desk".into(), app: "Desk".into(), full_name: "Desk note (analyst note)".into() },
            Entry { id: 6, slug: "prior".into(), app: "Prior".into(), full_name: "Prior (prior art)".into() },
        ]
    }
    fn packs() -> Vec<(String, String)> {
        load_packs(&[]).0
    }

    #[test]
    fn own_entry_and_own_pack_are_clear() {
        assert!(collisions("desk", "Desk Note", Some(3), &reg(), &[], &packs()).is_empty());
    }

    #[test]
    fn other_entry_display_and_pack_collide() {
        let c = collisions("desknote", "Desk Note", None, &reg(), &[], &packs());
        assert!(c.iter().any(|x| x.starts_with("no registry id")), "{c:?}");
        assert!(c.iter().any(|x| x.contains("registry 3 `desk`")), "{c:?}");
        assert!(c.iter().any(|x| x.contains("`Desk-note-concept`")), "{c:?}");
        let p = collisions("prior-art", "Prior Art", Some(6), &reg(), &[], &packs());
        assert!(p.iter().any(|x| x.contains("registry id 6 is `prior`")), "{p:?}");
        let v = collisions("vdr-two", "VDR concept", None, &reg(), &[], &packs());
        assert!(v.iter().any(|x| x.contains("`VDR concept`")), "{v:?}");
    }
}
