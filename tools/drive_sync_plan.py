#!/usr/bin/env python3
"""drive_sync_plan.py: plan and record a Google Drive sync of one bin-concept folder.

A shell or Python script cannot call the Drive MCP tools, so this script does the
local half of a sync and an agent with Drive access does the uploads:

    stage   -> build the Drive layout in a staging dir and write CHECKSUMS.sha256
    plan    -> stage, then diff against the last synced state and print the
               MKDIR / CREATE / UPDATE / UNCHANGED / ORPHAN lists and the counts
    record  -> after the agent uploaded, store the new Drive ids, sizes, hashes,
               sync time (PT), file count and the CHECKSUMS hash in the record
    verify  -> compare a CHECKSUMS.sha256 downloaded back from Drive (Drive MCP
               download_file / DownloadFile to a temp path) with the staged one,
               byte for byte, and optionally a Drive listing TSV against it (no
               missing paths, no duplicates, sizes equal). Exits 1 on any mismatch.
               Only a PASS marks the record's last_sync complete (time in PT).
    bootstrap -> seed the record from an earlier sync (a CHECKSUMS.sha256 that
               was on Drive plus a listing TSV of Drive ids)

Drive layout (the convention the earlier Update syncs used, see DRIVE-INDEX.md):
    <concept>/docs/**                       -> /**            (relative paths kept)
    <concept>/docs/out/<d>/  for d in TAR_DIRS -> /out/out-<d>.tar.gz (deep trees)
    <concept>/*.md, <concept>/*.json         -> /             (CONCEPT.json, REVIEW.md)
    <concept>/ minus docs/                   -> /<concept>-src.tar.gz (crate, inputs, build.sh ...)
    CHECKSUMS.sha256                         -> /              (sha256sum format, every
                                                 other synced file, paths sorted bytewise)
Skipped everywhere: target/, .git/, macOS ._* AppleDouble files, .DS_Store,
__pycache__/, *.pyc, and the record file itself (.drive-sync.json).
Tarballs are deterministic (sorted members, uid/gid 0, fixed mtime, gzip mtime 0),
so an unchanged tree gives byte-identical tarballs and no re-upload.

Record: concepts/<concept>/.drive-sync.json
    {"concept", "root_folder_id", "folders": {relpath: id},
     "files": {relpath: {"sha256", "size", "id"}}, "last_sync": {...}}

Usage (from the repo root, /workspace/bot/opgrok):
    python3 tools/drive_sync_plan.py plan bin-concept-update
        # writes /workspace/drive-sync/<concept>/stage/ and .../plan.json, prints the plan
    # agent: for each MKDIR create_folder(parent) ; for each CREATE UploadFile(stage file,
    #   parent folder); for each UPDATE UploadFile then trash the old id (or
    #   update_file_content in place for a text file); CHECKSUMS.sha256 last.
    #   Write results.tsv lines:  <relpath>\t<drive id>   (folders as  <dir>/\t<id>)
    python3 tools/drive_sync_plan.py record bin-concept-update --results results.tsv
    # agent: download the Drive CHECKSUMS.sha256 by its new id to a temp path, then
    python3 tools/drive_sync_plan.py verify bin-concept-update --drive-checksums /tmp/CHECKSUMS.drive \
        [--drive-listing listing.tsv]      # listing.tsv: <relpath>\t<id>\t<size>
    # Order is always: plan -> upload -> record -> verify. `record` leaves complete=false.
    python3 tools/drive_sync_plan.py bootstrap bin-concept-update --root-folder <id> \
        --listing listing.tsv --checksums old-CHECKSUMS.sha256
New concept: `record ... --root-folder <id>` on the first run (or bootstrap with an
empty listing). Options: --stage-dir DIR (default /workspace/drive-sync/<concept>),
--repo DIR (default: parent of tools/). Exit code 0; `plan --check` exits 1 if anything
needs uploading. Standard library only. Never touches Drive, the APPENDIX baseline or xAI.
"""
from __future__ import annotations

import argparse
import datetime as dt
import gzip
import hashlib
import io
import json
import os
import shutil
import sys
import tarfile
from pathlib import Path
from zoneinfo import ZoneInfo

PT = ZoneInfo("America/Los_Angeles")
TAR_DIRS = ("certificates", "envelopes", "predictions", "runs", "smoke", "usefulness")
ROOT_FILE_SUFFIXES = (".md", ".json")
SKIP_DIRS = {"target", ".git", "__pycache__", "node_modules"}
SKIP_FILES = {".DS_Store", ".drive-sync.json"}
RECORD_NAME = ".drive-sync.json"
CHECKSUMS = "CHECKSUMS.sha256"
TAR_MTIME = int(dt.datetime(2026, 10, 4, 0, 0, tzinfo=dt.timezone.utc).timestamp())


def skip(name: str) -> bool:
    return name.startswith("._") or name in SKIP_FILES or name.endswith(".pyc")


def walk(base: Path):
    """Yield files under base (sorted, junk skipped), as Paths."""
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS and not d.startswith("._"))
        for f in sorted(filenames):
            if not skip(f):
                p = Path(dirpath) / f
                if p.is_file():
                    yield p


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with open(p, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def det_tar(src: Path, arc_root: str, out: Path, exclude_top: set[str] = frozenset()) -> int:
    """Deterministic .tar.gz of src with members under arc_root/. Returns member file count."""
    buf = io.BytesIO()
    n = 0
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.GNU_FORMAT) as tf:
        def add(path: Path, arc: str):
            ti = tf.gettarinfo(str(path), arcname=arc)
            ti.uid = ti.gid = 0
            ti.uname = ti.gname = ""
            ti.mtime = TAR_MTIME
            if ti.isdir():
                ti.mode = 0o755
                tf.addfile(ti)
            else:
                ti.mode = 0o755 if os.access(path, os.X_OK) else 0o644
                with open(path, "rb") as fh:
                    tf.addfile(ti, fh)
        add(src, arc_root)
        for dirpath, dirnames, filenames in os.walk(src):
            rel = Path(dirpath).relative_to(src)
            keep = []
            for d in sorted(dirnames):
                if d in SKIP_DIRS or d.startswith("._") or (rel == Path(".") and d in exclude_top):
                    continue
                keep.append(d)
            dirnames[:] = keep
            entries = [(d, True) for d in keep] + [
                (f, False) for f in filenames
                if not skip(f) and not (rel == Path(".") and f in exclude_top)]
            for name, _isdir in sorted(entries):
                p = Path(dirpath) / name
                if not _isdir and not p.is_file():
                    continue
                add(p, f"{arc_root}/{(rel / name).as_posix()}".replace("/./", "/"))
                n += 0 if _isdir else 1
    out.parent.mkdir(parents=True, exist_ok=True)
    with open(out, "wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, compresslevel=9, mtime=0) as gz:
            gz.write(buf.getvalue())
    return n


def stage(repo: Path, concept: str, stage_root: Path) -> tuple[Path, dict]:
    cdir = repo / "concepts" / concept
    docs = cdir / "docs"
    if not docs.is_dir():
        sys.exit(f"no docs/ in {cdir}")
    st = stage_root / "stage"
    if st.exists():
        shutil.rmtree(st)
    st.mkdir(parents=True)
    out = docs / "out"
    tar_dirs = [d for d in TAR_DIRS if (out / d).is_dir()]
    tar_set = {(out / d).resolve() for d in tar_dirs}
    for p in walk(docs):
        if any(parent.resolve() in tar_set for parent in p.parents):
            continue
        rel = p.relative_to(docs)
        dst = st / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(p, dst)
    for d in tar_dirs:
        det_tar(out / d, d, st / "out" / f"out-{d}.tar.gz")
    for p in sorted(cdir.iterdir()):
        if p.is_file() and not skip(p.name) and p.suffix in ROOT_FILE_SUFFIXES:
            if (st / p.name).exists():
                sys.exit(f"name clash at the top level: {p.name} is in docs/ and the concept root")
            shutil.copyfile(p, st / p.name)
    det_tar(cdir, concept, st / f"{concept}-src.tar.gz", exclude_top={"docs"})
    files = {}
    for p in walk(st):
        rel = p.relative_to(st).as_posix()
        if rel == CHECKSUMS:
            continue
        files[rel] = {"sha256": sha256_file(p), "size": p.stat().st_size}
    lines = "".join(f"{files[k]['sha256']}  {k}\n" for k in sorted(files, key=lambda s: s.encode()))
    (st / CHECKSUMS).write_text(lines, encoding="utf-8")
    files[CHECKSUMS] = {"sha256": sha256_file(st / CHECKSUMS), "size": (st / CHECKSUMS).stat().st_size}
    return st, files


def load_record(repo: Path, concept: str) -> dict:
    p = repo / "concepts" / concept / RECORD_NAME
    if p.exists():
        return json.loads(p.read_text())
    return {"concept": concept, "root_folder_id": None, "folders": {}, "files": {}, "last_sync": None}


def save_record(repo: Path, concept: str, rec: dict) -> Path:
    p = repo / "concepts" / concept / RECORD_NAME
    p.write_text(json.dumps(rec, indent=2, sort_keys=True) + "\n")
    return p


def parent_dir(rel: str) -> str:
    return rel.rsplit("/", 1)[0] if "/" in rel else ""


def make_plan(rec: dict, files: dict, st: Path) -> dict:
    known = rec.get("files", {})
    folders = dict(rec.get("folders", {}))
    if rec.get("root_folder_id"):
        folders[""] = rec["root_folder_id"]
    need_dirs = set()
    for rel in files:
        d = parent_dir(rel)
        while d:
            need_dirs.add(d)
            d = parent_dir(d)
    mkdir = sorted((d for d in need_dirs if d not in folders), key=lambda s: (s.count("/"), s))
    create, update, unchanged = [], [], []
    for rel in sorted(files, key=lambda s: (s == CHECKSUMS, s.encode())):
        f = files[rel]
        item = {"path": rel, "local": str(st / rel), "sha256": f["sha256"], "size": f["size"],
                "parent": parent_dir(rel), "parent_id": folders.get(parent_dir(rel))}
        old = known.get(rel)
        if not old or not old.get("id"):
            create.append(item)
        elif old.get("sha256") != f["sha256"]:
            item["old_id"] = old["id"]
            item["old_sha256"] = old.get("sha256")
            item["old_size"] = old.get("size")
            update.append(item)
        else:
            unchanged.append(rel)
    orphan = [{"path": r, "id": known[r].get("id")} for r in sorted(known) if r not in files]
    return {"concept": rec["concept"], "root_folder_id": rec.get("root_folder_id"),
            "generated_pt": dt.datetime.now(PT).strftime("%Y-%m-%d %H:%M:%S %Z"),
            "stage": str(st), "mkdir": mkdir, "create": create, "update": update,
            "unchanged": unchanged, "orphan": orphan,
            "counts": {"files_total": len(files), "checksums_lines": len(files) - 1,
                       "mkdir": len(mkdir), "create": len(create), "update": len(update),
                       "unchanged": len(unchanged), "orphan": len(orphan)},
            "checksums_sha256": files[CHECKSUMS]["sha256"]}


def cmd_plan(a):
    stage_root = Path(a.stage_dir or f"/workspace/drive-sync/{a.concept}")
    st, files = stage(a.repo, a.concept, stage_root)
    rec = load_record(a.repo, a.concept)
    plan = make_plan(rec, files, st)
    (stage_root / "plan.json").write_text(json.dumps(plan, indent=2) + "\n")
    print(f"# Drive sync plan: {a.concept}  ({plan['generated_pt']})")
    print(f"# stage: {st}   root folder: {plan['root_folder_id'] or '(none yet: create it, then record --root-folder)'}")
    for d in plan["mkdir"]:
        print(f"MKDIR   {d}/")
    for it in plan["create"]:
        print(f"CREATE  {it['path']}  ({it['size']} B)")
    for it in plan["update"]:
        print(f"UPDATE  {it['path']}  ({it['size']} B)  replaces {it['old_id']}")
    for it in plan["orphan"]:
        print(f"ORPHAN  {it['path']}  {it['id']}  (on Drive per record, gone locally: review, do not auto-trash)")
    if a.verbose:
        for r in plan["unchanged"]:
            print(f"SAME    {r}")
    c = plan["counts"]
    print(f"# counts: files={c['files_total']} (CHECKSUMS lines {c['checksums_lines']} + CHECKSUMS.sha256) "
          f"mkdir={c['mkdir']} create={c['create']} update={c['update']} unchanged={c['unchanged']} orphan={c['orphan']}")
    print(f"# CHECKSUMS.sha256 sha256: {plan['checksums_sha256']}")
    print(f"# plan written to {stage_root / 'plan.json'}")
    if a.check and (c["mkdir"] or c["create"] or c["update"]):
        sys.exit(1)


def read_tsv(path: str) -> list[list[str]]:
    rows = []
    for line in Path(path).read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            rows.append(line.split("\t"))
    return rows


def cmd_record(a):
    stage_root = Path(a.stage_dir or f"/workspace/drive-sync/{a.concept}")
    plan = json.loads((stage_root / "plan.json").read_text())
    rec = load_record(a.repo, a.concept)
    if a.root_folder:
        rec["root_folder_id"] = a.root_folder
    results = {r[0]: r[1] for r in read_tsv(a.results)} if a.results else {}
    for rel, fid in results.items():
        if rel.endswith("/"):
            rec.setdefault("folders", {})[rel.rstrip("/")] = fid
    missing = []
    for it in plan["create"] + plan["update"]:
        fid = results.get(it["path"])
        if not fid:
            missing.append(it["path"])
            continue
        rec["files"][it["path"]] = {"sha256": it["sha256"], "size": it["size"], "id": fid}
    for it in plan["orphan"]:
        if it["path"] in results and results[it["path"]] == "-":
            rec["files"].pop(it["path"], None)
    if missing:
        print("not recorded (no Drive id in results): " + ", ".join(missing), file=sys.stderr)
    now = dt.datetime.now(PT)
    synced = len(plan["create"]) + len(plan["update"]) - len(missing)
    rec["last_sync"] = {
        "time_pt": a.time_pt or now.strftime("%Y-%m-%d %H:%M %Z"),
        "files_on_drive": plan["counts"]["files_total"],
        "checksums_lines": plan["counts"]["checksums_lines"],
        "checksums_sha256": plan["checksums_sha256"],
        "uploaded_this_sync": synced,
        "unchanged": plan["counts"]["unchanged"],
        "uploads_recorded": not missing,
        # A sync only counts as done after `verify` passes (byte-equal CHECKSUMS
        # downloaded back from Drive); verify flips these two fields.
        "verified": False,
        "complete": False,
    }
    p = save_record(a.repo, a.concept, rec)
    print(f"recorded {synced} uploads; record {p}; NOT complete until `verify` passes")
    print(json.dumps(rec["last_sync"], indent=2))
    sys.exit(1 if missing else 0)


def cmd_verify(a):
    stage_root = Path(a.stage_dir or f"/workspace/drive-sync/{a.concept}")
    local = (stage_root / "stage" / CHECKSUMS).read_bytes()
    ok = True
    if a.drive_checksums:
        remote = Path(a.drive_checksums).read_bytes()
        same = remote == local
        ok &= same
        print(f"CHECKSUMS byte-equal: {same}  local sha256 {hashlib.sha256(local).hexdigest()}  "
              f"drive sha256 {hashlib.sha256(remote).hexdigest()}")
    if a.drive_listing:
        rows = read_tsv(a.drive_listing)
        paths = [r[0] for r in rows]
        dups = sorted({p for p in paths if paths.count(p) > 1})
        expected = {line.split("  ", 1)[1] for line in local.decode().splitlines()} | {CHECKSUMS}
        missing = sorted(expected - set(paths))
        extra = sorted(set(paths) - expected)
        sizes = {r[0]: int(r[2]) for r in rows if len(r) > 2 and r[2].isdigit()}
        badsize = sorted(p for p in expected & set(sizes)
                         if (stage_root / "stage" / p).stat().st_size != sizes[p])
        print(f"listing: {len(paths)} files; duplicates {dups or 'none'}; missing {missing or 'none'}; "
              f"extra {extra or 'none'}; size mismatches {badsize or 'none'}")
        ok &= not dups and not missing and not badsize
    if not a.drive_checksums:
        print("verify needs --drive-checksums (a copy downloaded from Drive)")
        ok = False
    rec = load_record(a.repo, a.concept)
    ls = rec.get("last_sync") or {}
    local_sha = hashlib.sha256(local).hexdigest()
    if ls.get("checksums_sha256") != local_sha:
        print(f"record last_sync.checksums_sha256 {ls.get('checksums_sha256')} != staged {local_sha}: "
              "run `record` for this plan first")
        ok = False
    elif not ls.get("uploads_recorded", True):
        print("record says some uploads have no Drive id: not complete")
        ok = False
    if ok and not a.no_record:
        now = dt.datetime.now(PT)
        ls.update({"verified": True, "complete": True,
                   "verified_pt": now.strftime("%Y-%m-%d %H:%M:%S %Z"),
                   "time_pt": now.strftime("%Y-%m-%d %H:%M %Z")})
        rec["last_sync"] = ls
        save_record(a.repo, a.concept, rec)
        print(f"record marked complete at {ls['verified_pt']}")
    print("VERIFY " + ("PASS" if ok else "FAIL"))
    sys.exit(0 if ok else 1)


def cmd_bootstrap(a):
    rec = load_record(a.repo, a.concept)
    rec["root_folder_id"] = a.root_folder
    sums = {}
    if a.checksums:
        for line in Path(a.checksums).read_text().splitlines():
            if line.strip():
                h, rel = line.split("  ", 1)
                sums[rel] = h
    if a.checksums_self:
        sums[CHECKSUMS] = a.checksums_self
    for r in (read_tsv(a.listing) if a.listing else []):
        rel, fid = r[0], r[1]
        if rel.endswith("/"):
            rec["folders"][rel.rstrip("/")] = fid
            continue
        size = int(r[2]) if len(r) > 2 and r[2].isdigit() else None
        rec["files"][rel] = {"sha256": sums.get(rel), "size": size, "id": fid}
    p = save_record(a.repo, a.concept, rec)
    print(f"bootstrapped {len(rec['files'])} files, {len(rec['folders'])} folders -> {p}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--repo", type=Path, default=Path(__file__).resolve().parent.parent)
    ap.add_argument("--stage-dir")
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("plan"); p.add_argument("concept"); p.add_argument("-v", "--verbose", action="store_true")
    p.add_argument("--check", action="store_true"); p.set_defaults(fn=cmd_plan)
    p = sub.add_parser("stage"); p.add_argument("concept")
    p.set_defaults(fn=lambda a: print(stage(a.repo, a.concept, Path(a.stage_dir or f"/workspace/drive-sync/{a.concept}"))[0]))
    p = sub.add_parser("record"); p.add_argument("concept"); p.add_argument("--results")
    p.add_argument("--root-folder"); p.add_argument("--time-pt"); p.set_defaults(fn=cmd_record)
    p = sub.add_parser("verify"); p.add_argument("concept"); p.add_argument("--drive-checksums")
    p.add_argument("--drive-listing"); p.add_argument("--no-record", action="store_true")
    p.set_defaults(fn=cmd_verify)
    p = sub.add_parser("bootstrap"); p.add_argument("concept"); p.add_argument("--root-folder", required=True)
    p.add_argument("--listing"); p.add_argument("--checksums"); p.add_argument("--checksums-self")
    p.set_defaults(fn=cmd_bootstrap)
    a = ap.parse_args()
    a.repo = a.repo.resolve()
    a.fn(a)


if __name__ == "__main__":
    main()
