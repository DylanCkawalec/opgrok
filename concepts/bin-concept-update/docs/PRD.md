# bin-concept-update — plan and PRD

## Problem
After a round closes, the founder owes investors an update every month or quarter, and the fund owes its LPs a portfolio report. Both are hand-written. The KPI table in the email cannot be checked: nobody can tell which figure came from the bank statement, which was typed from memory, which was quietly restated since the last update, or whether the ARR in this update is the same ARR the VDR packet showed at the close. The fund then retypes the same figures into an LP report, and the error travels.

## Solution
Update compiles the update as a **sealed packet**: a deterministic projection of the same Current Context the VDR used. One Mode 2 crate (`opgrok-concept-update-kpi`) computes every derived KPI from the owner's pinned exports: burn, runway, growth, the period roll-up, the cash roll-forward, and three reconciliations (the founder's stated figures, the last sealed update, the sealed VDR packet). One Mode 1 binary (`bin-concept-update`) certifies each checkable claim against those pinned files, projects trust onto the ERD, gates the face, and writes the packet (JSON, CSV, PDF), the LP roll-up, and a sealed pack. The browser app shows what the API returns; the API runs the logic these binaries prove.

## Who
The founder (types the scarce input: binding, locks, answers, asks, acknowledgements), the agent or MCP client acting for the founder (answers owner notes), the investor (reads the packet, asks in-room questions), and the fund (reads the LP roll-up). Seven roles in [schemas/roles.catalog.csv](schemas/roles.catalog.csv).

## Entity matrix
Fourteen kinds from `schemas/entities.csv`: company, process (the update room), period, kpi, statement (what the founder's draft says), evidence (a pinned export), packet (a prior sealed packet: the VDR deal artifact or the last update), question, ask, milestone, narrative, lp_report, investor, and the gap node. Collapse keys, fam and share are in [design/ERD.md](design/ERD.md) and [schemas/graph.schema.json](schemas/graph.schema.json). The instance graph for the fixture period has 53 nodes and 80 edges.

## Relations
REPORTS, GATES, HOLDS, COVERS, CONTAINS, MEASURED_IN, SOURCED_FROM, DERIVED_FROM, ROLLS_FORWARD, STATES, RECONCILES, CONTRADICTS, ANSWERS, RAISED_IN, ASKS, OCCURRED_IN, CITES, ROLLS_UP, REPORTS_TO, BLOCKED_BY. Forbidden: AVERAGE (two figures are never blended), WRITE_PUBLIC, RESTATE_SILENT (a sealed figure is never edited; a restatement is a CONTRADICTS edge), ESTIMATE (no helper-made figure enters the graph). Machine-readable in [schemas/bans.json](schemas/bans.json).

## KPI catalog
[schemas/kpi.catalog.json](schemas/kpi.catalog.json): MRR, ARR (12 x live MRR), revenue, MRR growth QoQ, bank cash, net burn (operating, trailing three-month mean), runway (floored to 0.1 month; burn <= 0 is default-alive), cash roll-forward, headcount, customers, NRR. Each row names its definition, formula, inputs, the Mode 2 circuit and constraint that computes it, its checks (stated vs computed, period over period, update vs VDR, roll-forward), its absence codes, and its Visible, Dealum and ILPA analogs.

## Questions
28 questions, 17 required ([schemas/slots.catalog.csv](schemas/slots.catalog.csv)); 40 probes. Every probe has one route ([schemas/probe-routing.json](schemas/probe-routing.json)):

| route set | probes |
|---|---|
| core memory, owner note | 10 |
| Mode 1, owner note | 7 |
| owner note only | 6 |
| Mode 1, Mode 2, owner note | 4 |
| core memory, Mode 2, owner note | 3 |
| Mode 2, owner note | 3 |
| core memory, external (pcvc lookup), owner note | 3 |
| core memory, Mode 1, owner note | 2 |
| owner note, Mode 3 (pcvc generative, prose only) | 2 |

Where each probe resolved on the fixture (first rung with a certified claim; `out/probe-resolution.json`): owner note 17, core memory 7, Mode 2 7, Mode 1 3, draft external 3 (coverage only), draft generated 2 (prose only), Needs evidence 1 (p.19 customers). Investor **Questions** (Type A, in-room) are different objects from the face's slots (Type B): see [design/Visible-and-Dealum-to-TRACN.md](design/Visible-and-Dealum-to-TRACN.md) section 7.

## PCVC in the loop
pcvc is the point where the app reaches for a non-core source. It returns coverage or Draft prose, never Saved, and never a number. Update has five pcvc points: three lookups (FX reference rate p.12, public milestone pointer p.27, peer benchmark p.38) and two generative (highlights p.31, lowlights p.32). The generative points may draft prose only; numerals.scan keeps a sentence only when every figure in it equals the display of a cited Saved node, and quote.in_bytes keeps answers verbatim. Each point is tagged with what could serve it deterministically instead: [schemas/PROBES-AND-PCVC.md](schemas/PROBES-AND-PCVC.md).

## Readiness
The packet seals when every required slot is Saved (every covering certificate certified) or a typed Absence, every CONTRADICTS edge is acknowledged by the owner, the graph_structure claim is certified, and the cut-off is set. Otherwise the binary writes `STOP.json` with the blockers. Nothing is averaged or guessed to get past the gate.

## Sealed artifact
Founder side: `out/packet/update-packet.json`, `update-packet.csv`, `update-packet.pdf` (also `letter.pdf`, byte for byte). Investor side: `out/packet/lp-rollup.json`, `lp-rollup.csv`. Pack: `graph.json`, `graph-rag.json`, `letter.pdf`, `sources/source.json` sealed by `CERTIFICATE.json`, with root copies. Same Current Context + same packet-schema hash -> same bytes.

## Target app shape
- **Browser:** a Vue app (screens: intake, rail, canvas, guide, conflicts, activity, build, LP), API-only: it holds no key and no authority and shows what the API returns.
- **Hidden logic:** probes, the KPI circuits (burn, runway, growth, roll-up, roll-forward, reconcile), numerals.scan, quote.in_bytes, the gate, compile and commit live behind the API in a shared package: the logic these binaries prove.
- **Light server:** private-memory assistance only: read and write the profile shelf (`memory.read`, `memory.write`), namespaced by app (`tracn.update`); recall the last sealed packet and the VDR packet by hash; remember answered Questions.
- **Never in the browser or on Linux:** an xAI call.

## Refuses
A figure that no certificate backs; an AVERAGE of two figures; editing a sealed figure (RESTATE_SILENT); a helper-made figure (ESTIMATE, a forecast node, origin pcvc or model); a narrative sentence whose figure is not the display of a cited Saved node; a hedge token in a letter line (approximately, roughly, estimated, guaranteed, projected); a source dated after the cut-off; a packet with an unacknowledged contradiction or a required slot still Needs evidence.

## Documentary state machine
Unbound -> Filling -> Proposal (helper Draft) -> Conflict (CONTRADICTS kept) -> Absence -> Ready -> Sealed, or Stopped. See [design/state-machine.md](design/state-machine.md).

28 questions, 17 required, 40 probes. Layout baseline: `APPENDIX/desk/docs` (read-only reference; nothing copied in or back).
