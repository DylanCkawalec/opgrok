#!/usr/bin/env python3
"""Concept identity + collision guard (Python twin of `opgrok-mode-gate concept new`'s guard).

A concept must carry `identity.registry_id` in CONCEPT.json, and that id must be the
plans/tracn-100-registry.json entry whose slug is the concept's `app`. Its slug and
display name must not match (case and punctuation ignored):
  - any OTHER registry entry (slug, app name, or full_name before " ("),
  - any OTHER concepts/bin-concept-* folder (its slug or its identity.display_name),
  - any original pack folder name in plans/01-bin-concept-roadmap.md §7.2 that maps to
    another concept (Correction-plan-concept, Desk-note-concept, Dispute-plan-concept,
    Preprint-concept, Prior-art-plan-concept, VDR concept).

Usage: identity.py [app ...] [--json]     (no app = every concept folder)
Exit 1 when any checked concept has a conflict.
"""
import json, re, sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
REGISTRY = REPO / "plans/tracn-100-registry.json"
ROADMAPS = [REPO / "plans/01-bin-concept-roadmap.md", REPO.parent / "plans/01-bin-concept-roadmap.md"]
# Fallback when plan 01 is not on disk: the §7.2 table (folder name -> bin-concept slug).
PACKS_FALLBACK = {"Correction-plan-concept": "correction", "Desk-note-concept": "desk",
                  "Dispute-plan-concept": "dispute", "Preprint-concept": "preprint",
                  "Prior-art-plan-concept": "prior", "VDR concept": "vdr"}
SUFFIXES = ["-plan-concept", "-note-concept", "-concept", " concept"]


def norm(s: str) -> str:
    return re.sub(r"[^a-z0-9]", "", (s or "").lower())


def packs():
    """§7.2 rows: {folder name: slug}; source path or 'fallback'."""
    for p in ROADMAPS:
        if p.is_file():
            t = p.read_text(encoding="utf-8")
            m = re.search(r"^### 7\.2 .*?$(.*?)^### ", t, re.S | re.M)
            if m:
                rows = re.findall(r"^\| `([^`]+)` \(`[^`]+`\) \| `concepts/bin-concept-([a-z0-9-]+)`", m.group(1), re.M)
                if rows:
                    return dict(rows), str(p)
    return dict(PACKS_FALLBACK), "fallback (plan 01 §7.2 not on disk)"


def pack_keys(name: str):
    keys = {norm(name)}
    for suf in SUFFIXES:
        if name.lower().endswith(suf):
            keys.add(norm(name[: -len(suf)]))
    if name.lower().endswith("-note-concept"):
        keys.add(norm(name[: -len("-concept")]))  # "Desk-note"
    return keys - {""}


def registry():
    apps = json.loads(REGISTRY.read_text(encoding="utf-8"))["apps"]
    return {a["id"]: a for a in apps}


def entry_keys(a):
    return {norm(a["slug"]), norm(a["app"]), norm(a.get("full_name", "").split(" (")[0])} - {""}


def concept_dirs(root: Path):
    return sorted(d for d in root.glob("bin-concept-*") if d.is_dir() and d.name != "bin-concept-template")


def folder_keys(d: Path):
    keys = {norm(d.name[len("bin-concept-"):])}
    try:
        idn = json.loads((d / "CONCEPT.json").read_text(encoding="utf-8")).get("identity") or {}
        keys.add(norm(idn.get("display_name", "")))
    except (OSError, ValueError):
        pass
    return keys - {""}


def collisions(slug, display, registry_id, self_dir=None, concepts_root=None):
    """Conflicts for a (slug, display name, registry id) candidate. Empty list = clear."""
    out, reg = [], registry()
    cand = {("slug", slug, norm(slug)), ("display name", display, norm(display))}
    cand = {c for c in cand if c[2]}
    if registry_id is None:
        out.append("no registry id (CONCEPT.json identity.registry_id)")
    elif registry_id not in reg:
        out.append(f"registry id {registry_id} is not in {REGISTRY.relative_to(REPO)}")
    elif reg[registry_id]["slug"] != slug:
        out.append(f"registry id {registry_id} is `{reg[registry_id]['slug']}`, not `{slug}`")
    for rid, a in reg.items():
        if rid == registry_id:
            continue
        for what, val, k in cand:
            if k in entry_keys(a):
                out.append(f"{what} `{val}` matches registry {rid} `{a['slug']}` ({a['app']})")
    for d in concept_dirs(concepts_root or REPO / "concepts"):
        if self_dir is not None and d.resolve() == Path(self_dir).resolve():
            continue
        for what, val, k in cand:
            if k in folder_keys(d):
                out.append(f"{what} `{val}` matches existing folder concepts/{d.name}")
    pk, _ = packs()
    for name, owner in pk.items():
        if owner == slug:
            continue
        for what, val, k in cand:
            if k in pack_keys(name):
                out.append(f"{what} `{val}` matches original pack folder `{name}` (bin-concept-{owner})")
    return out


def check_concept(app: str):
    d = REPO / "concepts" / f"bin-concept-{app}"
    meta = json.loads((d / "CONCEPT.json").read_text(encoding="utf-8"))
    idn = meta.get("identity") or {}
    slug = idn.get("slug") or meta.get("app") or app
    display = idn.get("display_name", "")
    rid = idn.get("registry_id")
    conf = collisions(slug, display, rid, self_dir=d)
    if not display:
        conf.append("no display name (CONCEPT.json identity.display_name)")
    if idn.get("slug") and idn["slug"] != meta.get("app"):
        conf.append(f"identity.slug `{idn['slug']}` differs from app `{meta.get('app')}`")
    return {"app": app, "registry_id": rid, "slug": slug, "display_name": display,
            "kind": idn.get("kind"), "conflicts": conf, "ok": not conf}


def main(argv):
    as_json = "--json" in argv
    apps = [a for a in argv if not a.startswith("--")] or [d.name[len("bin-concept-"):] for d in concept_dirs(REPO / "concepts")]
    res = [check_concept(a) for a in apps]
    if as_json:
        print(json.dumps({"packs_source": packs()[1], "results": res}, indent=2))
    else:
        print(f"packs: {packs()[1]}")
        for r in res:
            head = f"{r['app']}: registry {r['registry_id']} · slug `{r['slug']}` · display `{r['display_name']}`"
            print(head + (" · OK" if r["ok"] else " · CONFLICT"))
            for c in r["conflicts"]:
                print(f"  - {c}")
    return 0 if all(r["ok"] for r in res) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
