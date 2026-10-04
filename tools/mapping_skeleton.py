#!/usr/bin/env python3
"""mapping_skeleton.py: emit a concept's docs/pcvc/MAPPING.json skeleton for check_mapping.py.

Reads the concept's grammar (docs/schemas/graph.schema.json + entities.csv, enumerated with
check_mapping.concept_types so coverage is computed exactly as the checker computes it), the
instance graph docs/out/graph.json (drift check only), docs/schemas/probes.catalog.json (hints
only) and the 167 Entity Intelligence definitions in the supervision standards folder. Writes
one row per node kind, allowed verb and property, in the shape pcvc-mapping.schema.json wants.

Pre-filled rows (notes start "generator:<rule>") are the ones a rule can decide from files:
  hash            sha256 / *Sha256 / *Hash property -> private-only, pg18 not-stored
                  (gateway memory.schema.json: "Hashes and internal ids are left out")
  source-record   a room-kernel SourceState field (types.ts) on an evidence-fam node ->
                  universal.024.sources-and-evidence, pg18 app.privacy_app_source column (shelf.sql)
  contract-field  a production contract field name (origin, origin_kind, trust, trust_state,
                  observedOn, absenceCode, firstPartyAttestation, extraction, agent, tool, model,
                  provider, privateInfluenced) -> the definition listed in CONTRACT_FIELDS
  match-key       normalized name == the only non-@ matchKey of one definition that applies to
                  every structural class -> that definition
  evidence-kind   node fam "evidence" -> the only universal definition whose
                  semanticObjectKind is evidence (universal.024)
  evidence-edge   verb whose ends land on an evidence-fam node -> universal.024
Every pre-filled row is fail-closed (must_not_cross_boundary=true, feeds ["none"]): the generator
never lets a value cross. Opening a boundary is always a hand decision.

Every other row is a judgment row: "status": "TODO-judgment", a schema-valid fail-closed
placeholder (private-only, feeds none) and hint notes. The schema permits the extra "status" key
(entries are not additionalProperties:false), so the skeleton stays valid. NOTE: check_mapping.py
does not read "status", so a skeleton with TODO rows can still PASS it; use --require-complete.

--merge <existing MAPPING.json> keeps every existing row (and the concept-level pcvc_impact and
notes) that is not TODO-judgment, verbatim; new types get fresh rows; types gone from the grammar
are dropped. That is how hand-filled judgments survive regeneration.

Deterministic: no clock, no randomness, no environment in the output; same inputs, same bytes.

Usage:
  mapping_skeleton.py <concept-dir> --mapped-at YYYY-MM-DD [--out PATH | --stdout]
                      [--merge PATH] [--types PATH] [--standards DIR] [--require-complete]
  (--mapped-at may be omitted with --merge; the merged file's date is kept)
Exit 0 = written; 1 = error or (--require-complete) TODO rows remain.
"""
from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

DEFAULT_STANDARDS = "/workspace/bot/supervision/standards"
P = "entity-intelligence."
TODO = "TODO-judgment"

# Target-field strings: the same wording the supervision worked examples use.
TF = {
    "source": "proposal-batch source records (URI + rights); future app.privacy_app_source origin,url,sha256",
    "none": "none (no production contract field; private memory only)",
    "trust": "app.canonical_entity_claims trust_state / app.context_map_facts trust_state (tracn-api baseline)",
    "obs": "measurement-candidate-v1 / fact-candidate-v1 observedOn",
    "gap": "product-research-v2 dispatch $.plan.requirements[].gapState (missing|stale|inaccessible|contradictory|unresolved)",
    "extraction": "proposal-batch extraction{extractor, capability, agent, tool, model|null, provider|null}",
    "origin_kind": "app.canonical_entity_claims origin_kind (map-fact | first-party-attestation)",
    "fpa": "entity-intelligence-configuration.v1.json definitions[].firstPartyAttestation.policy",
    "pi": "proposal-batch privateInfluenced (must be false for anything in the graph)",
}
IMPACT_NONE = {"memory_schema": "none", "possible_memory_return_shape": "none",
               "expectations": "none: private-only, must never reach pcvc.* tables, PCVCEligibleMemory or a dispatch",
               "dev_branch": "not-started"}
IMPACT_TODO = {"memory_schema": f"{TODO}: PCVC memory schema change, or none",
               "possible_memory_return_shape": f"{TODO}: candidate family / coverage outcome, or none",
               "expectations": f"{TODO}: gapState, no-finding, rights, caps, or none",
               "dev_branch": "not-started"}
FAIL_CLOSED = "fail-closed default: private memory never crosses unless a human opens this row"

# room-kernel SourceState (standards/_source/room-kernel-src/types.ts) -> shelf.app_source column.
SOURCE_FIELDS = {"filename": "filename", "sha256": "sha256", "origin": "origin", "url": "url",
                 "observedOn": "observed_on", "mime": None, "size": None, "page": None}
# Production contract field names (ARCHITECTURE-FOR-SUPERGROK.md Q1 A, Q5 A) -> (definition, target).
CONTRACT_FIELDS = {
    "origin": ("universal.024.sources-and-evidence", "source", "room-kernel SourceState.origin owner|tracn"),
    "origin_kind": ("universal.024.sources-and-evidence", "origin_kind", "canonical claim origin_kind"),
    "originKind": ("universal.024.sources-and-evidence", "origin_kind", "canonical claim origin_kind"),
    "trust": ("universal.026.trust-state-and-freshness", "trust", "room trust / production trust_state"),
    "trust_state": ("universal.026.trust-state-and-freshness", "trust", "production trust_state"),
    "trustState": ("universal.026.trust-state-and-freshness", "trust", "production trust_state"),
    "firstPartyAttestation": ("universal.026.trust-state-and-freshness", "fpa", "first-party-attestation => trust_state candidate (baseline CHECK)"),
    "observedOn": ("universal.025.observation-and-effective-dates", "obs", "room-kernel SourceState.observedOn"),
    "observed_on": ("universal.025.observation-and-effective-dates", "obs", "shelf.app_source observed_on"),
    "absenceCode": ("universal.028.limitations-and-applicable-gaps", "gap", "room-kernel SlotState.absenceCode (typed Absence)"),
    "extraction": ("universal.024.sources-and-evidence", "extraction", "proposal provenance DAG extraction node"),
    "extractor": ("universal.024.sources-and-evidence", "extraction", "proposal extraction.extractor"),
    "agent": ("universal.024.sources-and-evidence", "extraction", "proposal extraction.agent"),
    "tool": ("universal.024.sources-and-evidence", "extraction", "proposal extraction.tool"),
    "model": ("universal.024.sources-and-evidence", "extraction", "proposal extraction.model"),
    "provider": ("universal.024.sources-and-evidence", "extraction", "proposal extraction.provider"),
    "privateInfluenced": ("universal.026.trust-state-and-freshness", "pi", "proposal privateInfluenced flag"),
}
HASH_RE = re.compile(r"^(sha256|.*Sha256|.*Hash)$")


def snake(name: str) -> str:
    return re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", name).lower()


class Ctx:
    def __init__(self, standards: Path):
        sys.path.insert(0, str(standards))
        import check_mapping  # noqa: E402  (standards folder, standard library only)
        self.cm = check_mapping
        cat = json.loads(Path(check_mapping.CATALOGUE).read_text())["catalogue"]
        self.cat = cat
        self.defs = {d["id"]: d for d in cat["definitions"]}
        all_classes = set(cat["structuralClasses"])
        self.universal = {i for i, d in self.defs.items() if set(d["applicableStructuralClasses"]) == all_classes}
        keys: dict[str, set[str]] = {}
        for i, d in self.defs.items():
            for k in (d.get("matchKeys") or []) + (d.get("presentationMatchKeys") or []):
                if k.startswith("@") or "." in k or " " in k:
                    continue
                keys.setdefault(k, set()).add(i)
        self.match_keys = keys
        ev = sorted(i for i in self.universal if self.defs[i]["semanticObjectKind"] == "evidence")
        self.evidence_def = ev[0] if len(ev) == 1 else None

    def ref(self, did: str) -> dict:
        if did in ("new", "private-only"):
            return {"entity_intelligence_definition": did}
        full = did if did.startswith(P) else P + did
        d = self.defs[full]
        return {"entity_intelligence_definition": full, "definition_version": d["version"], "definition_body_hash": d["bodyHash"]}


def row(ctx, did, targets, reason, pg, extra_notes, status=None, impact=None):
    e = {**ctx.ref(did), "target_fields": [TF.get(t, t) for t in targets],
         "must_not_cross_boundary": {"value": True, "reason": reason}, "feeds": ["none"], "pg18_target": pg}
    if impact is not None:
        e["pcvc_impact"] = dict(impact)
    if status:
        e["status"] = status
    e["notes"] = extra_notes
    return e


def pg_node(kind, collapse):
    key = "|".join(x.strip() for x in str(collapse).split("+")) if collapse else "collapse"
    return {"status": "future", "table": "app.privacy_memory_node", "key": f"(user_id, app, '{kind}', {key})"}


def pg_rel(verb):
    return {"status": "future", "table": "app.privacy_memory_relation", "key": f"(user_id, app, from_key, '{verb}' phrase, to_key)"}


def pg_prop(owner, name):
    return {"status": "future", "table": "app.privacy_memory_property", "key": f"({owner} key, '{name}')",
            "notes": "dev today: facts[name] on the node (gateway/schema/memory.schema.json)"}


PG_HASH = {"status": "future", "table": "not-stored",
           "notes": "gateway memory.schema.json: hashes and internal ids are left out of facts; sha256 lives on app.privacy_app_source"}


def load_concept(concept: Path, types: Path | None):
    types = types or concept / "docs/schemas/graph.schema.json"
    if not types.is_file():
        raise SystemExit(f"no grammar at {types} (pass --types <graph.schema.json>)")
    g = json.loads(types.read_text())
    meta = {}
    if (concept / "CONCEPT.json").is_file():
        meta = json.loads((concept / "CONCEPT.json").read_text())
    probes = {}
    pc = concept / "docs/schemas/probes.catalog.json"
    if pc.is_file():
        for p in json.loads(pc.read_text()).get("probes", []):
            probes.setdefault(p.get("property"), []).append(f"{p.get('id')}:{p.get('origin')}")
    inst = None
    gj = concept / "docs/out/graph.json"
    if gj.is_file():
        inst = json.loads(gj.read_text())
    return types, g, meta, probes, inst


def drift(kinds, verbs, rel_props, inst):
    """Instance types the grammar does not declare (reported, never mapped)."""
    if not inst:
        return []
    out = []
    for n in inst.get("nodes", []):
        k = n.get("kind")
        if k not in kinds:
            out.append(f"node kind {k}")
        else:
            out += [f"node:{k}.{p}" for p in (n.get("p") or {}) if p not in kinds[k]]
    for e in inst.get("edges", []):
        v = e.get("v")
        if v not in verbs:
            out.append(f"verb {v}")
        else:
            out += [f"relation:{v}.{p}" for p in (e.get("p") or {}) if p not in rel_props.get(v, [])]
    return sorted(set(out))


def build(ctx, concept: Path, types: Path, g, meta, probes, mapped_at):
    kinds, verbs, rel_props, bans = ctx.cm.concept_types(types)
    nprops = g.get("nodeProperties") or {}
    eprops = g.get("edgeProperties") or {}
    fam = {k: (nprops.get(k) or {}).get("fam") if isinstance(nprops.get(k), dict) else None for k in kinds}
    nodes, rels, props = [], [], []
    for k in kinds:
        spec = nprops.get(k) if isinstance(nprops.get(k), dict) else {}
        collapse = spec.get("collapse", "")
        sc = k if k in ctx.cat["structuralClasses"] else None
        head = {"kind": k, "collapse": collapse, "structural_class": sc}
        if fam[k] == "evidence" and ctx.evidence_def:
            e = row(ctx, ctx.evidence_def, ["source"], f"Evidence-fam node: source records of a private room. {FAIL_CLOSED}.",
                    pg_node(k, collapse), "generator:evidence-kind: fam evidence -> the only universal evidence definition", impact=IMPACT_NONE)
        else:
            hint = [f"fam={fam[k]}", f"share={spec.get('share')}"]
            if sc:
                hint.append(f"structural_class={sc} from the kind name")
            if spec.get("note"):
                hint.append(f"grammar note: {spec['note']}")
            e = row(ctx, "private-only", ["none"], f"{TODO}: {FAIL_CLOSED}.", pg_node(k, collapse),
                    "hints: " + "; ".join(hint), status=TODO, impact=IMPACT_NONE)
        nodes.append({**head, **e})
    for v in verbs:
        ends = (eprops.get(v) or {}).get("ends", "")
        to = ends.split(" to ")[-1].strip() if " to " in ends else ""
        if to in fam and fam[to] == "evidence" and ctx.evidence_def:
            e = row(ctx, ctx.evidence_def, ["source"], f"Edge to an evidence-fam node ({ends}). {FAIL_CLOSED}.", pg_rel(v),
                    "generator:evidence-edge: ends on an evidence-fam node -> universal evidence definition", impact=IMPACT_NONE)
        else:
            e = row(ctx, "private-only", ["none"], f"{TODO}: {FAIL_CLOSED}.", pg_rel(v),
                    f"hints: ends={ends}", status=TODO, impact=IMPACT_NONE)
        rels.append({"verb": v, "ends": ends, **e})

    def prop(owner_kind, owner, name):
        evidence_owner = owner_kind == "node" and fam.get(owner) == "evidence"
        if evidence_owner and name in SOURCE_FIELDS and ctx.evidence_def:
            col = SOURCE_FIELDS[name]
            pg = ({"status": "future", "table": "app.privacy_app_source", "column": col,
                   "notes": "shelf.sql shelf.app_source column; future app.privacy_app_source"} if col else pg_prop(owner, name))
            return row(ctx, ctx.evidence_def, ["source"], f"room-kernel SourceState.{name} of a private room source. {FAIL_CLOSED}.", pg,
                       f"generator:source-record: room-kernel SourceState field on an evidence-fam node")
        if HASH_RE.match(name):
            return row(ctx, "private-only", ["none"], f"Hash of {owner_kind} {owner}: a pin, never a fact; hashes are left out of memory facts.",
                       PG_HASH, "generator:hash: hash-named property")
        if name in CONTRACT_FIELDS:
            did, t, why = CONTRACT_FIELDS[name]
            return row(ctx, did, [t], f"Production contract field ({why}). {FAIL_CLOSED}.", pg_prop(owner, name),
                       f"generator:contract-field: {name}")
        cands = sorted(ctx.match_keys.get(snake(name), set()) | ctx.match_keys.get(name, set()))
        uni = [c for c in cands if c in ctx.universal]
        if len(cands) == 1 and len(uni) == 1:
            return row(ctx, uni[0], ["none"], f"Exact matchKey '{snake(name)}' of {uni[0]}. {FAIL_CLOSED}.", pg_prop(owner, name),
                       f"generator:match-key: {snake(name)}")
        hint = []
        if cands:
            hint.append("matchKey candidates (ambiguous or class-specific): " + ", ".join(c.replace(P, "") for c in cands))
        if owner_kind == "node" and probes.get(name):
            hint.append("probes: " + ", ".join(probes[name]))
        return row(ctx, "private-only", ["none"], f"{TODO}: {FAIL_CLOSED}.", pg_prop(owner, name),
                   "hints: " + ("; ".join(hint) if hint else "none"), status=TODO)

    for k, ps in kinds.items():
        for p in ps:
            props.append({"owner": f"node:{k}", "name": p, **prop("node", k, p)})
    for v, ps in rel_props.items():
        for p in ps:
            props.append({"owner": f"relation:{v}", "name": p, **prop("relation", v, p)})
    cat = ctx.cat
    return {"schemaVersion": "tracn.supervision.pcvc-mapping.v1",
            "concept": {"appId": meta.get("app_id") or f"tracn.{concept.name.removeprefix('bin-concept-')}",
                        "conceptId": concept.name, "typeSource": str(types), "mappedAt": mapped_at,
                        "notes": f"{TODO}: concept notes. Skeleton by tools/mapping_skeleton.py from {types.name} + entities.csv."},
            "catalogue": {"source": "tracn-api/contracts/pcvc/entity-intelligence-configuration.v1.json", "catalogueId": cat["id"],
                          "version": cat["version"], "definitionCount": cat["definitionCount"], "catalogueHash": cat["catalogueHash"]},
            "pcvc_impact": dict(IMPACT_TODO), "nodes": nodes, "relations": rels, "properties": props, "bans": bans}


def is_todo(x) -> bool:
    if isinstance(x, dict):
        return x.get("status") == TODO or any(isinstance(v, str) and v.startswith(TODO) for v in x.values())
    return isinstance(x, str) and x.startswith(TODO)


def merge(new, old):
    def keyed(rows, f):
        return {f(r): r for r in rows}
    for part, f in (("nodes", lambda r: r["kind"]), ("relations", lambda r: r["verb"]),
                    ("properties", lambda r: f"{r['owner']}.{r['name']}")):
        prev = keyed(old.get(part, []), f)
        new[part] = [prev[f(r)] if f(r) in prev and prev[f(r)].get("status") != TODO else r for r in new[part]]
    if not is_todo(old.get("pcvc_impact", {})):
        new["pcvc_impact"] = old["pcvc_impact"]
    if old.get("concept", {}).get("notes") and not is_todo(old["concept"]["notes"]):
        new["concept"]["notes"] = old["concept"]["notes"]
    return new


def tally(m):
    rows = m["nodes"] + m["relations"] + m["properties"]
    c = {"rows": len(rows), "generator": 0, "hand": 0, "todo": 0, "other": 0}
    for r in rows:
        n = r.get("notes", "")
        if r.get("status") == TODO:
            c["todo"] += 1
        elif n.startswith("generator:"):
            c["generator"] += 1
        elif n.startswith("hand:"):
            c["hand"] += 1
        else:
            c["other"] += 1
    c["conceptImpactTodo"] = is_todo(m["pcvc_impact"])
    return c


def main(argv):
    if not argv or argv[0] in ("-h", "--help"):
        print(__doc__)
        return 2

    def opt(k):
        return argv[argv.index(k) + 1] if k in argv else None
    concept = Path(argv[0]).resolve()
    standards = Path(opt("--standards") or os.environ.get("TRACN_STANDARDS") or DEFAULT_STANDARDS)
    ctx = Ctx(standards)
    types = Path(opt("--types")).resolve() if opt("--types") else None
    types, g, meta, probes, inst = load_concept(concept, types)
    old = json.loads(Path(opt("--merge")).read_text()) if opt("--merge") and Path(opt("--merge")).is_file() else None
    mapped_at = opt("--mapped-at") or (old or {}).get("concept", {}).get("mappedAt")
    if not mapped_at or not re.match(r"^\d{4}-\d{2}-\d{2}$", mapped_at):
        print("--mapped-at YYYY-MM-DD is required (no clock is read, so the output is deterministic)", file=sys.stderr)
        return 1
    m = build(ctx, concept, types, g, meta, probes, mapped_at)
    if old:
        m = merge(m, old)
    text = json.dumps(m, indent=2, ensure_ascii=False) + "\n"
    kinds, verbs, rel_props, _ = ctx.cm.concept_types(types)
    d = drift(kinds, verbs, rel_props, inst)
    c = tally(m)
    if "--stdout" in argv:
        sys.stdout.write(text)
    else:
        out = Path(opt("--out") or concept / "docs/pcvc/MAPPING.json")
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(text)
        print(f"wrote {out}")
    print(f"rows {c['rows']}: generator {c['generator']}, hand {c['hand']}, TODO-judgment {c['todo']}, other {c['other']}; "
          f"concept pcvc_impact {'TODO' if c['conceptImpactTodo'] else 'filled'}", file=sys.stderr)
    for x in d:
        print(f"drift: out/graph.json uses {x}, not declared in {types.name}", file=sys.stderr)
    if "--require-complete" in argv and (c["todo"] or c["conceptImpactTodo"]):
        print("incomplete: TODO-judgment rows remain", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
