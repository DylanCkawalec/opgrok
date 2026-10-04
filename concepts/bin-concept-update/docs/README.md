# bin-concept-update — Update (app 7) as a binary concept

What did the company do this period, and which figures can an investor trust?

This folder is **Update**, the seventh TRACN app, written as a **binary concept**: the same documents, folders and catalogs as an APPENDIX room (layout mirrored read-only from `APPENDIX/desk/docs/`), plus the binary docs in `schemas/` that say how one Linux binary, `bin-concept-update` (Mode 1), and one Mode 2 crate, `opgrok-concept-update-kpi`, must behave. Update replaces the hand-written investor update and the portfolio report (the Visible.vc category, and the portfolio-reporting side of Dealum). After the VDR closes a round, the founder owes investors a monthly or quarterly update and the fund owes its LPs a portfolio report. Today both are an email with a KPI table nobody can check. Update compiles a **sealed update packet** (JSON + CSV + PDF) as a deterministic projection of the same Current Context the VDR used, and projects the same certified nodes into an **LP roll-up** row for the investor side.

Every KPI (MRR, ARR, revenue, growth, cash, burn, runway, headcount, customers, NRR) is a node with a trust state: Saved, Draft, Needs evidence, or Absence. A figure that disagrees with the last sealed update or with the sealed VDR packet is a **CONTRADICTS** edge: both figures print with the delta, nothing is averaged, nothing is silently edited. Investor questions are in-room Questions, answered once and remembered. Asks are typed nodes. pcvc may draft narrative prose only, and every sentence that carries a figure must quote a Saved node (numerals.scan). A missing fact is Needs evidence or a typed Absence, or the packet does not seal. It is not a default.

The target app is an in-browser Vue app that talks only to an API. The logic it relies on (probes, the KPI circuits, the gate, the compiler, the pack) is hidden behind that API, in a shared package proven by binaries like these. A light server assists only with the profile's private memory. See [PRD.md](PRD.md) "Target app shape", [openapi.yaml](openapi.yaml) and [schemas/BINARY.md](schemas/BINARY.md).

Nothing here is a shipped tab. Every figure is **SYNTHETIC**: a fictional company, Ferrow Systems Inc., and a fictional fund, Larkspur Seed Fund I. No xAI call was made: on Linux Mode 3 is structure only (a labeled, hand-written replay fixture).

## Foundation

| Layer | File | Count |
|---|---|---|
| Face | [schemas/slots.catalog.csv](schemas/slots.catalog.csv) | 28 questions, 17 required |
| KPI catalog | [schemas/kpi.catalog.json](schemas/kpi.catalog.json) | 11 rows (10 KPIs + the cash roll-forward); 5 typed node kinds |
| Relations | [schemas/relations.catalog.csv](schemas/relations.catalog.csv) | 20 allowed, 4 forbidden (AVERAGE, WRITE_PUBLIC, RESTATE_SILENT, ESTIMATE) |
| Bans | [schemas/bans.json](schemas/bans.json) | 4 verbs, 2 kinds, 4 properties, 2 origins, 5 letter tokens |
| Roles | [schemas/roles.catalog.csv](schemas/roles.catalog.csv) | seven roles |
| Packet | [schemas/packet-schema.json](schemas/packet-schema.json) | the face the gate hashes (28 slots with their elements) |
| Probes | [schemas/probes.catalog.json](schemas/probes.catalog.json) | 40 hidden checks |
| Routing | [schemas/probe-routing.json](schemas/probe-routing.json) | one route per probe; 5 pcvc points |
| Guide | [schemas/guide.catalog.json](schemas/guide.catalog.json) | one card per face question |
| Entities | [schemas/entities.csv](schemas/entities.csv) | 14 kinds (13 + the gap node) |
| Graph | [schemas/graph.schema.json](schemas/graph.schema.json) | kinds, properties, collapse keys, verbs, ends, bans, record shapes |
| Product schemas | [update-intake](schemas/update-intake.schema.json), [update-packet](schemas/update-packet.schema.json), [update-stop](schemas/update-stop.schema.json), [investor-question](schemas/investor-question.schema.json), [ask](schemas/ask.schema.json), [narrative-draft](schemas/narrative-draft.schema.json), [lp-rollup](schemas/lp-rollup.schema.json), [kpi-catalog](schemas/kpi-catalog.schema.json) | JSON Schema 2020-12; every instance validates |
| Certificate | [schemas/certificate.schema.json](schemas/certificate.schema.json) | the concept pack certificate (see PACK.md) |
| Binary docs | [schemas/BINARY.md](schemas/BINARY.md), [schemas/PROBES-AND-PCVC.md](schemas/PROBES-AND-PCVC.md), [intake.schema.json](schemas/intake.schema.json), [question.schema.json](schemas/question.schema.json), [claim-certificate.schema.json](schemas/claim-certificate.schema.json), [prediction.schema.json](schemas/prediction.schema.json), [envelope.schema.json](schemas/envelope.schema.json) | how the binaries behave under their constraints |
| Product shape | [design/Visible-and-Dealum-to-TRACN.md](design/Visible-and-Dealum-to-TRACN.md) | the incumbent shape, renamed into TRACN objects; sources cited |
| ERD, wire, behavior, state machine | `design/` | the room as the binary sees it |
| Frames | [design/frames/README.md](design/frames/README.md) | six states, captured from [out/preview/index.html](out/preview/index.html) |
| Wireframe | [design/wireframe.html](design/wireframe.html) | the same six, in one page |
| Packet | `out/packet/` | `update-packet.json`, `.csv`, `.pdf`, `lp-rollup.json`, `.csv` |
| Pack | `out/` | built by `bin-concept-update build`; tamper copy fails closed |
| S0 suite | `out/mode2/SUITE.json` | the ten generic Mode 2 circuits on Update's own definition: 10 of 10 PASS |
| Smoke | `out/smoke/SMOKE-RESULTS.json` | happy, contradiction, unacked, gap |

Read [PRD.md](PRD.md) for the product law, then [design/Visible-and-Dealum-to-TRACN.md](design/Visible-and-Dealum-to-TRACN.md), then [MASTER.md](MASTER.md), then [LOOP.md](LOOP.md), then [schemas/BINARY.md](schemas/BINARY.md).

## Documentation completion

| Layer | Present |
|---|---|
| Contract | 9 of 9 room catalogs, written for Update (nothing copied from a baseline room) + `bans.json` |
| Product schemas | 8 of 8 (intake, packet, stop, question, ask, narrative, LP roll-up, KPI catalog) |
| Binary docs | 8 (the 7 Mode 4 requires + PROBES-AND-PCVC.md) |
| Design | 7: ERD, UX wire, behavior, state machine, tool actions, six frames, wireframe, + the product-shape memo |
| Evidence | `out/` packet, LP roll-up, pack, certificates, envelopes, S0 suite, usefulness, smoke, `TRACE.txt`, `INDEX.json`, preview |
| Runtime | 1 Linux binary (Mode 1) + 1 Mode 2 crate. No app, no server, no route that runs. |

Trust is Saved, Draft, Needs evidence, or Absence. Coverage is proposal, no-finding, limitation, truncation, or failure, and never paints Saved. The cut-off is the clock. The ledger export is the figure of record; a sealed figure is never edited.
