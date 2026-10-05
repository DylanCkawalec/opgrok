#!/usr/bin/env python3
"""Cap's docs/PIPE-FIT.md (G5). Deterministic.

Input: inputs/PIPE-FIT.scaffold.md (what `opgrok-mode-gate concept new` wrote from the standards
template), the derived §3 bullet / §4 / §7 / §8 from `opgrok-mode-gate concept derive <concept> pipe-fit`
(regenerated from docs/pcvc/MAPPING.json), the check_mapping.py result, and the hand text below
(sources: plans/research/cap/ GRAPH-SKETCH §4-§5, DECISIONS D6, RISKS §3; handoffs already in the template).
Run from the repo root after `cargo build --release -p opgrok-mode-gate`.
"""
import re, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CONCEPT = HERE.parent
REPO = CONCEPT.parent.parent
GATE = REPO / "target/release/opgrok-mode-gate"
OUT = CONCEPT / "docs/PIPE-FIT.md"


def run(*a):
    return subprocess.run(list(a), check=True, capture_output=True, text=True, cwd=REPO).stdout


def section(md, head):
    """Body of '## <head>' from the derived output (up to the next '## ')."""
    m = re.search(rf"^## {re.escape(head)}\n(.*?)(?=^## |\Z)", md, re.S | re.M)
    return m.group(1).rstrip() + "\n"


def replace_section(doc, head_prefix, body):
    m = re.search(rf"^(## {re.escape(head_prefix)}[^\n]*\n)(.*?)(?=^## |\Z)", doc, re.S | re.M)
    assert m, head_prefix
    return doc[: m.start()] + m.group(1) + body + "\n" + doc[m.end():]


DELTAS = """Three proposed Entity Intelligence definitions (GRAPH-SKETCH.md §4; decision D6; trimmed from five on 2026-10-04 PT). Each is a **tracn-api proposal**: owner tracn-api (`contracts/pcvc/**`), dev_branch **not-started**, status **not-started**. TRACN SUPERVISOR carries them into the API dev note; the tracn-api owner decides. Until then every row below stays `feeds: ["none"]` and `must_not_cross_boundary: true`.

| Δ | Proposed definition | Why no existing definition fits | MAPPING rows naming `new` | Owner | Status |
|---|---|---|---|---|---|
| Δ1 | `organization.0xx.equity-incentive-pool` | organization.009 is ownership, not the unissued reserve | node pool; pool.reserved, .outstanding, .exercised, .available | tracn-api | not-started |
| Δ2 | `organization.0xx.convertible-instrument-terms` | organization.037 records the financing event, not the SAFE / note terms | instrument.valuationCap, .capBasis, .discount, .interestRate, .dayCount, .maturity, .mfn | tracn-api | not-started |
| Δ3 | `organization.0xx.liquidation-preference-stack` | organization.012 is voting and control, not economic preference | relation RANKS_ABOVE (+ .seniority); security_class.liqPrefMultiple, .participation, .seniority, .originalIssuePrice, .conversionPrice; company.authorizedByClass | tracn-api | not-started |

Withdrawn on review (2026-10-04 PT; the rows now map to an existing definition):

| Was | Rows | Now maps to | Why |
|---|---|---|---|
| Δ4 `organization.0xx.common-stock-fmv-409a` | node valuation; valuation.fmvPerCommon | `organization.036.valuation-and-valuation-date` | a 409A report is a valuation with a valuation date; 036 is a measurement-set, so FMV per common share is its own labelled measurement there and is never read as the company (post-money) valuation |
| Δ5 `organization.0xx.fully-diluted-basis` | holding.fdBasis | `organization.009.shareholders-and-ownership-percentages` | the basis is a qualifier of the 009 percentage, not a separate datum |
| part of Δ2 | instrument.kind, instrument.purchaseAmount | `organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits` | the instrument type and amount are the financing event 037 records (like round.newMoney); only the conversion terms stay Δ2 |

Per-row list (generated from MAPPING by `opgrok-mode-gate concept derive concepts/bin-concept-cap pipe-fit`):

"""

FILL = [
    ("- Call types this concept would create: (export | sync read | async research via gap | research search | PCVC callback)",
     "- Call types this concept would create: **export** (private-memory import of the sealed Cap pack) [FUTURE]. No sync read, no async research via gap, no research search and no PCVC callback: the MAPPING has 0 rows feeding `enrichment_gap`, `goal_research` or `research_search`. Cap has no room helper (pcvc-tagged) lookups in v1."),
    ("- room-kernel verify result (VALIDATORS.md §1): TODO-fill",
     "- room-kernel verify result (VALIDATORS.md §1): **NOT RUN**. Cap has no `build` command yet, so there is no pack to verify (G3 open; PASS-LOG.md)."),
    ("- Hop count: Complete _ · Partial _ · Unknown _", "- Hop count: Complete 2 (H1, H2) · Partial 2 (H3, H4) · Unknown 0 · Not used 2 (H5, H6)"),
    ("| Gap → enrichment | TODO-fill | TODO-fill | TODO-fill | TODO-fill | no | proposals only | Product Research v2 caps | TODO-fill | FUTURE |",
     "| Gap → enrichment | not used | — | — | — | no | no | — | — | not used: 0 MAPPING rows feed `enrichment_gap` / `goal_research` |"),
    ("| Research search | manifest `POST /api/entity-search` | TODO-fill | tracn-api | owner | yes (`query`) | no | TODO-fill | TODO-fill | PROD route, FUTURE use |",
     "| Research search | manifest `POST /api/entity-search` exists | not used | tracn-api | — | yes (`query`) | no | — | — | PROD route, not used: holders and companies are never identified by name (RISKS.md §3) |"),
]
H3 = [("- Status: TODO-fill\n- Owner: TODO-fill", "- Status: Partial (proposal only; no route, contract or code exists in tracn-api)\n- Owner: tracn-api (it owns OpenAPI, DDL and `contracts/pcvc/**`; ARCHITECTURE Q7 rule 1)"),
      ("- Forbidden on this hop: TODO-fill\n", "- Forbidden on this hop:\n"),
      ("  - another user's id (`gateway/schema/memory.erd.md:126`)\n", "  - another user's id (`gateway/schema/memory.erd.md:126`)\n  - for Cap: `CONVERT_SILENT`, `TYPE_FD`, `VALUE_OPINION` (not in room-kernel today; `docs/pcvc/SHELF-BANS.proposal.json` proposes them for `shelfBans`); unlisted apps default to `['WRITE_PUBLIC']` (`gateway/src/memory.ts:127` @3863cca)\n"),
      ("- Notes: TODO-fill\n", "- Notes: Cap's room-side equivalents (Idempotency-Key, `expectedCcv`) are contract requirements; room-kernel does not enforce Idempotency-Key or 428 today (`modes/schemas/VALIDATION-v1.1.md`).\n")]
H4 = [("### H4 — Persistence: private memory graph (PG18)  [FUTURE]\n- Status: TODO-fill", "### H4 — Persistence: private memory graph (PG18)  [FUTURE]\n- Status: Partial (proposal; the `pg18_target` of every MAPPING row is `future`)")]
H5 = [("- Status: TODO-fill\n- Only for MAPPING", "- Status: Not used. No MAPPING row feeds `enrichment_gap` or `goal_research` (check_mapping feeds: 0 / 0). The `gap` node maps to `universal.028` for typing only: Cap gaps are owner evidence not yet attached.\n- Only for MAPPING"),
      ("- Input (contract fields): TODO-fill\n", "- Input (contract fields): none from Cap. For reference:\n")]
H6 = [("- What a PCVC callback would return for this concept: TODO-fill\n", "- Status: Not used. Cap dispatches no requirement (MAPPING `possible_memory_return_shape`), so no batch is expected. For reference, the shapes are:\n")]
CONTRACTS = [("- Accepted payload: TODO-fill", "- Accepted payload: Cap pack zip (members + `CERTIFICATE.json` spec v2) or `tracn.privacy-apps.memory` v1 [FUTURE, H3]; no Cap pack exists yet"),
             ("- Receipt / ack: TODO-fill", "- Receipt / ack: preview `{ importId, appId, certificateSha256, nodes, relations, properties, conflicts[], refused[] }`; confirmation `{ importId, status: 'stored' }` [FUTURE, H3]"),
             ("- Return payload: TODO-fill", "- Return payload: none (Cap dispatches no requirement; no PCVC proposal is expected)"),
             ("- Field names: TODO-fill", "- Field names: the 122 property names in `docs/pcvc/MAPPING.json` (`properties[].owner` + `.name`), enumerated from `graph.schema.json` + `entities.csv` by `check_mapping.concept_types`")]
WRITE = [("| H3 | TODO-fill | FUTURE |", "| H3 | preview row only | FUTURE |"),
         ("| H4 | TODO-fill | FUTURE |", "| H4 | `app.privacy_memory_node` / `_relation` / `_property` / `app.privacy_app_source` per MAPPING `pg18_target` | FUTURE |"),
         ("| H5 | TODO-fill | PROD pipe |", "| H5 | nothing (not used) | PROD pipe |"),
         ("| H6 | TODO-fill | PROD |", "| H6 | nothing (not used) | PROD |")]
FAIL = [("| Rejected before accept | H1/H2 | TODO-fill |", "| Rejected before accept | H1/H2 | 404 not in manifest, 413 body > 1 MiB, 415 non-JSON (H1); 403 `request_denied`, 401 `authentication_required` (H2) |"),
        ("| Pack fails verify | H3 | TODO-fill |", "| Pack fails verify | H3 | 422 with the `verifyMembers` reason; 400 bad pack; 409 changed replay or conflict |"),
        ("| Fail inside backend | H4 | TODO-fill |", "| Fail inside backend | H4 | 409 / 422 via the H3 translate |"),
        ("| Empty / partial research | H5/H6 | TODO-fill |", "| Empty / partial research | H5/H6 | not applicable: Cap starts no research |"),
        ("| Timeout | H1 (10 s) / H5 intake (3 s) | TODO-fill |", "| Timeout | H1 (10 s) / H5 intake (3 s) | 504 from the Worker after 10 s (H1); H5 not used |")]


def main():
    doc = (HERE / "PIPE-FIT.scaffold.md").read_text()
    doc = re.sub(r"^<!-- SCAFFOLD-STUB.*?-->\n", "", doc, flags=re.M)
    derived = run(str(GATE), "concept", "derive", str(CONCEPT.relative_to(REPO)), "pipe-fit")
    check = run(sys.executable, "/workspace/bot/supervision/standards/check_mapping.py", str((CONCEPT / "docs/pcvc/MAPPING.json").relative_to(REPO)))
    summary = " · ".join(f"`{l.strip()}`" for l in check.splitlines()[:6])
    doc = re.sub(r"^- MAPPING file \+ checker result:.*$",
                 lambda _: f"- MAPPING file + checker result: `python3 /workspace/bot/supervision/standards/check_mapping.py concepts/bin-concept-cap/docs/pcvc/MAPPING.json` → **PASS** {summary}. Warnings: the 20 `new` rows (Δ1–Δ3, §8).",
                 doc, flags=re.M)
    for a, b in FILL + H3 + H4 + H5 + H6 + CONTRACTS + WRITE + FAIL:
        assert a in doc, a[:80]
        doc = doc.replace(a, b, 1)
    # §3 boundary bullet, §4, §7, §8 from the derivation
    bullet = section(derived, "3. (boundary bullet)").strip()
    doc = re.sub(r"^- Fields that must not cross a boundary.*?(?=^## 4)", lambda _: bullet + "\n  - The one entry that may cross is `node company` (only the API-owned entityId, as `subjectIds`; never its name or the room slug), and it still feeds `none`.\n\n", doc, flags=re.S | re.M)
    doc = replace_section(doc, "4.", section(derived, "4."))
    doc = replace_section(doc, "7.", section(derived, "7."))
    doc = replace_section(doc, "8.", DELTAS + section(derived, "8."))
    doc = replace_section(doc, "Parking", "- §3/§4/§7/§8 are generated from MAPPING.json by `inputs/make_pipe_fit.py`; regenerate after any MAPPING change.\n- room-kernel has no Idempotency-Key handling and no 428 (app.ts @3863cca); the export hop H3 must add both or the contract must say why not.\n")
    left = [m for m in ("TODO-fill", "TODO-judgment", "SCAFFOLD-STUB") if m in doc]
    OUT.write_text(doc)
    print(f"PIPE-FIT -> {OUT}; markers left: {left}")
    return 1 if left else 0


if __name__ == "__main__":
    sys.exit(main())
