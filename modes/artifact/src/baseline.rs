//! Read-only view of the sealed APPENDIX baseline (or any folder laid out like it).
//!
//! Nothing in this module writes. It lists a tree, hashes it, and ranks which baseline
//! app a bin-concept is nearest to. macOS AppleDouble (`._*`) and `.DS_Store` files are
//! ignored; symlinks are reported and never followed.

use crate::sha256_tag;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TreeEntry {
    /// Relative path with `/` separators. Directories end without a slash.
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    /// `sha256:<hex>` of the bytes (empty for directories).
    pub sha256: String,
}

pub fn ignored(name: &str) -> bool {
    name.starts_with("._") || name == ".DS_Store"
}

/// List every file and directory under `root` (sorted, `root` itself excluded).
pub fn list_tree(root: &Path) -> std::io::Result<Vec<TreeEntry>> {
    let mut out = Vec::new();
    walk(root, root, &mut out)?;
    out.sort();
    Ok(out)
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<TreeEntry>) -> std::io::Result<()> {
    let mut names: Vec<_> = std::fs::read_dir(dir)?.filter_map(|e| e.ok()).collect();
    names.sort_by_key(|e| e.file_name());
    for e in names {
        let name = e.file_name().to_string_lossy().to_string();
        if ignored(&name) {
            continue;
        }
        let p = e.path();
        let md = std::fs::symlink_metadata(&p)?;
        let rel = p
            .strip_prefix(root)
            .unwrap_or(&p)
            .to_string_lossy()
            .replace('\\', "/");
        if md.file_type().is_symlink() {
            out.push(TreeEntry {
                path: rel,
                is_dir: false,
                size: 0,
                sha256: "symlink-not-followed".into(),
            });
        } else if md.is_dir() {
            out.push(TreeEntry {
                path: rel,
                is_dir: true,
                size: 0,
                sha256: String::new(),
            });
            walk(root, &p, out)?;
        } else {
            let bytes = std::fs::read(&p)?;
            out.push(TreeEntry {
                path: rel,
                is_dir: false,
                size: bytes.len() as u64,
                sha256: sha256_tag(&bytes),
            });
        }
    }
    Ok(())
}

/// One hash for a whole tree: sha256 over `path\tsha256\n` (files) and `path/\n` (dirs).
pub fn tree_sha256(entries: &[TreeEntry]) -> String {
    let mut h = Sha256::new();
    for e in entries {
        if e.is_dir {
            h.update(format!("{}/\n", e.path));
        } else {
            h.update(format!("{}\t{}\n", e.path, e.sha256));
        }
    }
    format!("sha256:{}", hex(&h.finalize()))
}

fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    b.iter()
        .fold(String::with_capacity(b.len() * 2), |mut s, x| {
            let _ = write!(s, "{x:02x}");
            s
        })
}

/// Apps in a baseline: every direct child folder that has a `docs/` folder.
pub fn list_apps(baseline: &Path) -> std::io::Result<Vec<String>> {
    let mut apps = Vec::new();
    for e in std::fs::read_dir(baseline)? {
        let e = e?;
        let name = e.file_name().to_string_lossy().to_string();
        if ignored(&name) {
            continue;
        }
        if e.path().join("docs").is_dir() {
            apps.push(name);
        }
    }
    apps.sort();
    Ok(apps)
}

/// Relative paths (files and dirs) of `APPENDIX/<app>/docs/`.
pub fn app_paths(baseline: &Path, app: &str) -> std::io::Result<BTreeSet<String>> {
    Ok(list_tree(&baseline.join(app).join("docs"))?
        .into_iter()
        .map(|e| e.path)
        .collect())
}

/// Rank baseline apps by Jaccard similarity of their docs path set to `paths`.
pub fn nearest_apps(
    baseline: &Path,
    paths: &BTreeSet<String>,
) -> std::io::Result<Vec<(String, f64)>> {
    let mut out = Vec::new();
    for app in list_apps(baseline)? {
        let b = app_paths(baseline, &app)?;
        let inter = b.intersection(paths).count() as f64;
        let union = b.union(paths).count() as f64;
        out.push((app, if union == 0.0 { 0.0 } else { inter / union }));
    }
    out.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.0.cmp(&b.0))
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_hashes_and_ranks_without_writing() {
        let d = std::env::temp_dir().join(format!("sg-baseline-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for (app, files) in [
            ("a", vec!["README.md", "design/ERD.md"]),
            ("b", vec!["README.md", "x/y.md", "z.md"]),
        ] {
            for f in files {
                let p = d.join(app).join("docs").join(f);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(&p, f).unwrap();
            }
        }
        std::fs::write(d.join("a/docs/._README.md"), "appledouble").unwrap();
        let t = list_tree(&d.join("a/docs")).unwrap();
        assert_eq!(
            t.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(),
            vec!["README.md", "design", "design/ERD.md"]
        );
        let h1 = tree_sha256(&t);
        assert_eq!(h1, tree_sha256(&list_tree(&d.join("a/docs")).unwrap()));
        assert_eq!(list_apps(&d).unwrap(), vec!["a", "b"]);
        let want: BTreeSet<String> = ["README.md", "design", "design/ERD.md"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let r = nearest_apps(&d, &want).unwrap();
        assert_eq!(r[0].0, "a");
        assert!((r[0].1 - 1.0).abs() < 1e-9);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
