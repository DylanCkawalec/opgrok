#!/usr/bin/env python3
"""mapping_skeleton.py: emit a concept's docs/pcvc/MAPPING.json skeleton for check_mapping.py.

Reads the concept's grammar (docs/schemas/graph.schema.json + entities.csv, enumerated with
check_mapping.concept_types so coverage is computed exactly as the checker computes it), the
instance graph docs/out/graph.json (drift check only), docs/schemas/probes.catalog.json (hints
only) and the 167 Entity Intelligence definitions in the supervision standards folder. Writes
one row per node kind, allowed verb and property, in the shape pcvc-mapping.schema.json wants.

Pre-filled rows (notes start "generator:<rule>") are the ones a rule can decide from files.
v1 rules (may name a real definition; unchanged):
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
v2 rules (always "private-only"; they never name a real definition), applied after v1:
  room-id         property ending in Id/Ids/Ref/Refs, or one the owner's grammar note calls a list
                  of ids: a room-local slug or id. API- and PCVC-owned id names (entityId, runId,
                  subjectId, candidateId, ... ARCHITECTURE Q7 rule 3) are excluded and stay TODO.
  ban-guard       property named after a forbidden verb (AVERAGE -> averaged): always false, no fact
  free-text       answer, quote, reason, prose, sentence(s), note(s): no free text on the wire
  draft-node      node whose grammar note says Draft or GENERATED: never Saved, never a fact
  profile-only    node whose grammar share is exactly "profile-only": omitted from the lineup
  self-edge       verb whose ends are "X to X" (lineage/derivation between records of one kind)
  private-ends    verb whose every end kind is a node already decided private-only (by a rule, a
                  carried row, or a --merge hand row)
  private-owner   any other property of a node/verb that a v2 rule above made private-only
  carry-forward   (--carry MAPPING.json, repeatable) a decision already made by hand in another
                  concept, only when it was private-only: exact owner+property, else every
                  property of an owner that was wholly private-only, else a property name whose
                  every row in the source is private-only; kinds and verbs by name. Copied with a
                  "carried from <appId>" note. A source row that names a real definition or "new"
                  is never carried.
Every pre-filled row is fail-closed (must_not_cross_boundary=true, feeds ["none"]): the generator
never lets a value cross. Opening a boundary is always a hand decision.

Every other row is a judgment row: "status": "TODO-judgment", a schema-valid fail-closed
placeholder (private-only, feeds none) and hint notes. The schema permits the extra "status" key
(entries are not additionalProperties:false), so the skeleton stays valid. NOTE: check_mapping.py
fails any row whose status starts with TODO, so a skeleton FAILS it until every row is filled.

--merge <existing MAPPING.json> keeps every existing row (and the concept-level pcvc_impact and
notes) that is not TODO-judgment, verbatim; new types get fresh rows; types gone from the grammar
are dropped. That is how hand-filled judgments survive regeneration.

Deterministic: no clock, no randomness, no environment in the output; same inputs, same bytes.

Usage:
  mapping_skeleton.py <concept-dir> --mapped-at YYYY-MM-DD [--out PATH | --stdout]
                      [--merge PATH] [--carry PATH ...] [--types PATH] [--standards DIR]
                      [--require-complete] [--compare REFERENCE_MAPPING.json]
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


# ---------------------------------------------------------------- v2 rules (private-only only)
ID_RE = re.compile(r"(?<=[a-z0-9])(Id|Ids|Ref|Refs)$")
# API-owned and PCVC-owned runtime ids (ARCHITECTURE-FOR-SUPERGROK.md Q7 rule 3, dispatch subjectIds,
# identity candidateEntityIds): not room-local, so room-id never decides them.
FOREIGN_IDS = {"entityId", "entityIds", "subjectId", "subjectIds", "runId", "definitionId", "requirementId",
               "workspaceId", "importId", "replayId", "candidateId", "candidateEntityIds", "sourceId", "evidenceId",
               "batchId", "failureId", "memoryId", "proposalId"}
FREE_TEXT = {"answer", "quote", "reason", "prose", "sentence", "sentences", "note", "notes"}
DRAFT_RE = re.compile(r"\b(GENERATED|Draft)\b")
NO_FACT = "private memory only; never crosses, feeds none"
PG_ID = {"status": "future", "table": "not-stored",
         "notes": "gateway memory.schema.json: internal ids are left out of facts; a collapse key lives in the node key"}


def parse_ends(ends: str, kinds) -> tuple[list, list] | None:
    """'a or b to c' -> (['a','b'], ['c']) when every token is a declared kind; else None."""
    if not isinstance(ends, str) or ends.count(" to ") != 1:
        return None
    left, right = ends.split(" to ")
    sides = [[t.strip() for t in re.split(r",| or ", x) if t.strip()] for x in (left, right)]
    if not all(sides) or any(t not in kinds for side in sides for t in side):
        return None
    return sides[0], sides[1]


def note_lists_ids(note: str, name: str) -> bool:
    return bool(note) and re.search(rf"\b{re.escape(name)}(\[\])?\s+(is a list of|is the list of|lists)\s+[\w ]*?\bids\b", note) is not None


class Carry:
    """Private-only hand decisions from other concepts' MAPPING.json, keyed by normalized names."""

    def __init__(self, paths):
        self.kinds, self.verbs, self.exact, self.owner_all, self.names = {}, {}, {}, {}, {}
        for path in paths:
            m = json.loads(Path(path).read_text())
            app = m.get("concept", {}).get("appId") or Path(path).stem
            hand = lambda r: str(r.get("notes", "")).startswith("hand:") and r.get("status") != TODO  # noqa: E731
            priv = lambda r: r.get("entity_intelligence_definition") == "private-only"  # noqa: E731
            owner_priv = {}
            for n in m.get("nodes", []):
                owner_priv[f"node:{snake(n['kind'])}"] = priv(n)
                if hand(n) and priv(n):
                    self.kinds.setdefault(snake(n["kind"]), (app, f"node {n['kind']}", n))
            for r in m.get("relations", []):
                owner_priv[f"relation:{r['verb'].upper()}"] = priv(r)
                if hand(r) and priv(r):
                    self.verbs.setdefault(r["verb"].upper(), (app, f"relation {r['verb']} ({r.get('ends', '')})", r))
            by_owner, by_name = {}, {}
            for r in m.get("properties", []):
                ok, on = r["owner"].split(":", 1)
                okey = f"{ok}:{snake(on) if ok == 'node' else on.upper()}"
                by_owner.setdefault(okey, []).append(r)
                by_name.setdefault(snake(r["name"]), []).append(r)
                if hand(r) and priv(r):
                    self.exact.setdefault((okey, snake(r["name"])), (app, f"{r['owner']}.{r['name']}", r))
            for okey, rows in by_owner.items():
                if owner_priv.get(okey) and all(priv(r) for r in rows):
                    first = next((r for r in rows if hand(r)), None)
                    if first:
                        self.owner_all.setdefault(okey, (app, f"{okey} (every property private-only)", first))
            for nm, rows in by_name.items():
                if all(priv(r) for r in rows) and any(hand(r) for r in rows):
                    first = next(r for r in rows if hand(r))
                    self.names.setdefault(nm, (app, f"{first['owner']}.{first['name']} (all {len(rows)} '{nm}' rows private-only)", first))

    def prop(self, owner_kind, owner, name):
        okey = f"{owner_kind}:{snake(owner) if owner_kind == 'node' else owner.upper()}"
        for how, hit in (("exact", self.exact.get((okey, snake(name)))), ("owner", self.owner_all.get(okey)),
                         ("name", self.names.get(snake(name)))):
            if hit:
                return how, hit
        return None


def carried(ctx, hit, targets, pg, impact=None):
    app, key, src = hit
    reason = f"Carried from {app} {key}: {src['must_not_cross_boundary']['reason']}"
    note = f"generator:carry-forward: carried from {app} {key}; source note: {src.get('notes', '')}"
    return row(ctx, "private-only", targets, reason, pg, note, impact=impact)


def build(ctx, concept: Path, types: Path, g, meta, probes, mapped_at, carry: Carry | None = None, known=None):
    """known: an existing MAPPING (from --merge); its non-TODO node rows count as decided for private-ends."""
    carry = carry or Carry([])
    kinds, verbs, rel_props, bans = ctx.cm.concept_types(types)
    nprops = g.get("nodeProperties") or {}
    eprops = g.get("edgeProperties") or {}
    spec_of = {k: (nprops.get(k) if isinstance(nprops.get(k), dict) else {}) for k in kinds}
    fam = {k: spec_of[k].get("fam") for k in kinds}
    ban_guard = {b.lower() + suf: b for b in bans for suf in ("d", "ed")}
    known_nodes = {n["kind"]: n for n in (known or {}).get("nodes", []) if n.get("status") != TODO}
    nodes, rels, props = [], [], []
    private_owner = {}  # "node:k" / "relation:V" -> rule name, for v2-decided private-only owners
    private_node = set()
    for k in kinds:
        spec = spec_of[k]
        collapse = spec.get("collapse", "")
        sc = k if k in ctx.cat["structuralClasses"] else None
        head = {"kind": k, "collapse": collapse, "structural_class": sc}
        note = spec.get("note") or ""
        if fam[k] == "evidence" and ctx.evidence_def:
            e = row(ctx, ctx.evidence_def, ["source"], f"Evidence-fam node: source records of a private room. {FAIL_CLOSED}.",
                    pg_node(k, collapse), "generator:evidence-kind: fam evidence -> the only universal evidence definition", impact=IMPACT_NONE)
        elif DRAFT_RE.search(note):
            e = row(ctx, "private-only", ["none"], f"Draft/GENERATED record (grammar note: {note[:120]}): a helper or draft return is never Saved and never a fact; {NO_FACT}.",
                    pg_node(k, collapse), "generator:draft-node: grammar note says Draft or GENERATED", impact=IMPACT_NONE)
            private_owner[f"node:{k}"] = "draft-node"
        elif spec.get("share") == "profile-only":
            e = row(ctx, "private-only", ["none"], f"share profile-only (graph.schema.json): kept in the owner's profile and omitted from the lineup; {NO_FACT}.",
                    pg_node(k, collapse), "generator:profile-only: grammar share is exactly profile-only", impact=IMPACT_NONE)
            private_owner[f"node:{k}"] = "profile-only"
        elif carry.kinds.get(snake(k)):
            e = carried(ctx, carry.kinds[snake(k)], ["none"], pg_node(k, collapse), impact=IMPACT_NONE)
        else:
            hint = [f"fam={fam[k]}", f"share={spec.get('share')}"]
            if sc:
                hint.append(f"structural_class={sc} from the kind name")
            if note:
                hint.append(f"grammar note: {note}")
            e = row(ctx, "private-only", ["none"], f"{TODO}: {FAIL_CLOSED}.", pg_node(k, collapse),
                    "hints: " + "; ".join(hint), status=TODO, impact=IMPACT_NONE)
        decided = known_nodes.get(k) or (e if e.get("status") != TODO else None)
        if decided and decided["entity_intelligence_definition"] == "private-only":
            private_node.add(k)
        nodes.append({**head, **e})
    for v in verbs:
        ends = (eprops.get(v) or {}).get("ends", "")
        to = ends.split(" to ")[-1].strip() if " to " in ends else ""
        sides = parse_ends(ends, kinds)
        if to in fam and fam[to] == "evidence" and ctx.evidence_def:
            e = row(ctx, ctx.evidence_def, ["source"], f"Edge to an evidence-fam node ({ends}). {FAIL_CLOSED}.", pg_rel(v),
                    "generator:evidence-edge: ends on an evidence-fam node -> universal evidence definition", impact=IMPACT_NONE)
        elif sides and len(set(sides[0])) == 1 and set(sides[0]) == set(sides[1]):
            e = row(ctx, "private-only", ["none"], f"Lineage between two records of one kind ({ends}): derived or computed, no fact of its own; {NO_FACT}.",
                    pg_rel(v), f"generator:self-edge: ends {ends}", impact=IMPACT_NONE)
            private_owner[f"relation:{v}"] = "self-edge"
        elif sides and all(t in private_node for t in sides[0] + sides[1]):
            e = row(ctx, "private-only", ["none"], f"Both ends ({ends}) are private-only nodes, so the edge between them is private room structure; {NO_FACT}.",
                    pg_rel(v), f"generator:private-ends: every end kind of {ends} is private-only", impact=IMPACT_NONE)
            private_owner[f"relation:{v}"] = "private-ends"
        elif carry.verbs.get(v.upper()):
            e = carried(ctx, carry.verbs[v.upper()], ["none"], pg_rel(v), impact=IMPACT_NONE)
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
        # ---- v2: private-only only
        onote = (spec_of.get(owner) or {}).get("note", "") if owner_kind == "node" else ""
        if name not in FOREIGN_IDS and (ID_RE.search(name) or note_lists_ids(onote, name)):
            why = "the grammar note calls it a list of ids" if not ID_RE.search(name) else f"'{ID_RE.search(name).group(1)}' suffix"
            return row(ctx, "private-only", ["none"], f"Room-local slug or id of {owner_kind} {owner} ({why}), not an API-owned id: "
                       f"the API owns entityId/runId/definitionId and internal ids are left out of facts; {NO_FACT}.",
                       PG_ID, f"generator:room-id: {name} ({why})")
        if name.lower() in ban_guard:
            b = ban_guard[name.lower()]
            return row(ctx, "private-only", ["none"], f"Ban guard for the forbidden verb {b}: always false, never a fact; {NO_FACT}.",
                       pg_prop(owner, name), f"generator:ban-guard: {name} guards forbidden {b}")
        if name in FREE_TEXT:
            return row(ctx, "private-only", ["none"], f"Free text ({name}) of {owner_kind} {owner}: no free text on the Product Research wire "
                       f"(ARCHITECTURE Q7 rule 6; PCVC-AHEAD §5); {NO_FACT}.", pg_prop(owner, name), f"generator:free-text: {name}")
        okey = f"{owner_kind}:{owner}"
        if okey in private_owner:
            return row(ctx, "private-only", ["none"], f"Property of {owner_kind} {owner}, which rule {private_owner[okey]} made private-only; {NO_FACT}.",
                       pg_prop(owner, name), f"generator:private-owner: owner {owner} is {private_owner[okey]}")
        hit = carry.prop(owner_kind, owner, name)
        if hit:
            how, h = hit
            r = carried(ctx, h, ["none"], pg_prop(owner, name))
            r["notes"] = r["notes"].replace("generator:carry-forward:", f"generator:carry-forward ({how}):", 1)
            return r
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


def row_key(part, r):
    return {"nodes": lambda: f"node {r['kind']}", "relations": lambda: f"relation {r['verb']}",
            "properties": lambda: f"{r['owner']}.{r['name']}"}[part]()


def compare(m, ref):
    """Pre-filled (generator:) rows of m against the same rows of a reference MAPPING (e.g. the hand-written one).
    Agreement = same entity_intelligence_definition, must_not_cross_boundary.value and feeds."""
    out = {"prefilled": 0, "agree": 0, "disagree": [], "missing": [], "byRule": {}}
    for part in ("nodes", "relations", "properties"):
        refs = {row_key(part, r): r for r in ref.get(part, [])}
        for r in m[part]:
            n = r.get("notes", "")
            if r.get("status") == TODO or not n.startswith("generator:"):
                continue
            rule = re.match(r"generator:([a-z0-9-]+)", n).group(1)
            out["prefilled"] += 1
            out["byRule"][rule] = out["byRule"].get(rule, 0) + 1
            k = row_key(part, r)
            x = refs.get(k)
            if x is None:
                out["missing"].append(k)
                continue
            mine = (r["entity_intelligence_definition"], r["must_not_cross_boundary"]["value"], r["feeds"])
            theirs = (x["entity_intelligence_definition"], x["must_not_cross_boundary"]["value"], x["feeds"])
            if mine == theirs:
                out["agree"] += 1
            else:
                out["disagree"].append(f"{k} [{rule}]: generated {mine[0].replace(P, '')} must_not_cross={mine[1]} feeds={mine[2]}; "
                                       f"reference {theirs[0].replace(P, '')} must_not_cross={theirs[1]} feeds={theirs[2]}")
    return out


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
    carry_paths = [argv[i + 1] for i, x in enumerate(argv) if x == "--carry" and i + 1 < len(argv)]
    for cp in carry_paths:
        if not Path(cp).is_file():
            print(f"--carry {cp}: not a file", file=sys.stderr)
            return 1
    m = build(ctx, concept, types, g, meta, probes, mapped_at, Carry(carry_paths), old)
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
    if opt("--compare"):
        cmp_ = compare(m, json.loads(Path(opt("--compare")).read_text()))
        print(f"compare vs {opt('--compare')}: pre-filled {cmp_['prefilled']}, agree {cmp_['agree']}, "
              f"disagree {len(cmp_['disagree'])}, not in reference {len(cmp_['missing'])}; by rule "
              + ", ".join(f"{k} {v}" for k, v in sorted(cmp_["byRule"].items())), file=sys.stderr)
        for x in cmp_["disagree"]:
            print(f"disagree: {x}", file=sys.stderr)
    for x in d:
        print(f"drift: out/graph.json uses {x}, not declared in {types.name}", file=sys.stderr)
    if "--require-complete" in argv and (c["todo"] or c["conceptImpactTodo"]):
        print("incomplete: TODO-judgment rows remain", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
