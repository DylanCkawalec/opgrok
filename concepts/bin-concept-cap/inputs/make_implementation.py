#!/usr/bin/env python3
"""Cap's docs/IMPLEMENTATION.md (G6). Deterministic.

Reuse table: the five baseline items with Cap's justification (sources: tools/_source/room-kernel/PROVENANCE.md
anchors @3863cca; plans/research/cap/CONCEPT.md "road to success"). Interface section: derived by
`opgrok-mode-gate concept derive <concept> interfaces` (interfaceTable('cap') vs docs/openapi.yaml).
Run from the repo root after `cargo build --release -p opgrok-mode-gate` and inputs/make_openapi.py.
"""
import re, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CONCEPT = HERE.parent
REPO = CONCEPT.parent.parent
OUT = CONCEPT / "docs/IMPLEMENTATION.md"

REUSE = """## Reuse (DoD G6)

Cap re-implements nothing from the baseline. Today Cap is a concept crate on the box (graph grammar, MAPPING, question catalog, SYNTHETIC fixture, Mode 2 circuits); **no Cap runtime exists in tracn-private-apps yet**, so every item below is *planned reuse* with the issue that registers it. Anchors: tracn-private-apps @3863cca, read read-only (`tools/_source/room-kernel/PROVENANCE.md`).

| # | Baseline item | Anchor | Reused? | Justification (what is missing, why, issue to raise in tracn-private-apps) |
|---|---|---|---|---|
| R1 | room-kernel `createRoomApp` + pack/verify | `packages/room-kernel/src/app.ts:247` `createRoomApp`; `pack.ts:501` `sealCertificate`, `:609` `verifyPackZip`, `:621` `verifyMembers` | planned (not yet) | Cap's room is `createRoomApp` for slug `cap` with no route of its own: `docs/openapi.yaml` is exactly `interfaceTable('cap')` (29/29 matched below). The pack is sealed with `sealCertificate` and checked with `verifyPackZip`; Cap's circuits run as room tools (`toolRun`), never as new routes. Missing: no `cap` room package and no Cap `build` command yet (G1/G3 open). Issue to raise: "Add the `cap` room on room-kernel createRoomApp (slug cap, 8 questions from docs/schemas/questions.catalog.json, no helper)". Also note there: room-kernel has no Idempotency-Key handling and no 428 (VALIDATION-v1.1.md). |
| R2 | room-shell `RoomWorkspace.vue` | `packages/room-shell/RoomWorkspace.vue` | planned (not yet) | Cap's screen is `RoomWorkspace.vue` unchanged: 4 visible prompts (q2, q6, q7, q8), the rest hidden. Missing: reader slices (an investor sees only their row + totals; fund analysts per-holding `ownershipFd`), which need share modes `workspace / profile-only / pointer` (RISKS.md §3). Issue to raise: "room-shell share modes for reader slices". |
| R3 | gateway `catalog.ts` registration | `gateway/src/catalog.ts:49` `apps: PrivacyApp[]` (vdr + `roomApp(correction|desk|dispute|preprint|prior)`) | planned (not yet) | `cap` is not in `apps`; it is registered with `roomApp('cap')` like the five room apps. The brief (CONCEPT.md, road to success) lists the other gateway lists that must name `cap`: the slug regex, `mcp-hub.ts`, `memory.ts` privateApps, `maps.ts`, `agency.ts` banTokensFor (not re-read here). Issue to raise: "Register cap in the gateway catalog and app lists". |
| R4 | gateway `memory.ts` `shelfBans` | `gateway/src/memory.ts:117-124` `shelfBans`; unlisted apps default to `['WRITE_PUBLIC']` (`assertShelf`, `:127`) | planned (proposal) | Unlisted, Cap would get only `['WRITE_PUBLIC']` and miss `CONVERT_SILENT`, `TYPE_FD` and `VALUE_OPINION`. The entry is `docs/pcvc/SHELF-BANS.proposal.json` (7 verbs, from `docs/schemas/bans.json`): `'tracn.cap': ['WRITE_PUBLIC', 'AVERAGE', 'RESTATE_SILENT', 'ESTIMATE', 'CONVERT_SILENT', 'TYPE_FD', 'VALUE_OPINION']`. Issue to raise: "Add the cap shelfBans entry". |
| R5 | room-kernel `market-maps.ts` `requires` | `packages/room-kernel/src/market-maps.ts:24` `requires: MapNeed[]`; app helpers exist only for vdr, correction, desk, dispute, preprint, prior | not used (v1) | Cap has no public helper lookup and no market map in v1: no MAPPING row feeds `research_search`, `enrichment_gap` or `goal_research`, and holders are never identified by name. A `requires` entry would declare a need Cap does not have. Revisit if a public reference (e.g. a YC form version, `origin: tracn` with URL) becomes a probe. No issue to raise. |

The shelfBans proposal is `docs/pcvc/SHELF-BANS.proposal.json` (built from `docs/schemas/bans.json`).

"""


def main():
    derived = subprocess.run([str(REPO / "target/release/opgrok-mode-gate"), "concept", "derive", str(CONCEPT.relative_to(REPO)), "interfaces"],
                             check=True, capture_output=True, text=True, cwd=REPO).stdout
    m = re.search(r"^## Interface.*", derived, re.S | re.M)
    iface = m.group(0).rstrip() + "\n"
    doc = "# IMPLEMENTATION — bin-concept-cap (`tracn.cap`)\n\n" + REUSE + iface
    doc += "\n## Mode 2 circuits\n\nRust, exact rationals (i128) and integer cents, in `crate/src/circuits/`. See `docs/PASS-LOG.md` for which circuits are done and tested on the SYNTHETIC Ferrow fixture (`inputs/fixtures/cap-ferrow-q3.json`).\n"
    left = [k for k in ("TODO-justify", "TODO-fill", "SCAFFOLD-STUB") if k in doc]
    OUT.write_text(doc)
    print(f"IMPLEMENTATION -> {OUT}; markers left: {left}")
    return 1 if left else 0


if __name__ == "__main__":
    sys.exit(main())
