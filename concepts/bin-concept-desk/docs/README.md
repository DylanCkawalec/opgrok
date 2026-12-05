# bin-concept-desk — Desk note as a binary concept

What is the view, and which figures are locked?

**What it does.** An analyst writes a desk note: a question, a view, and the figures behind it. Desk Note only lets a figure into the note when it is locked to a source (a pinned file, a filing, or the owner's model file), prints every missing figure as a typed gap instead of a guess, and refuses a price target unless a model file locks it. The result is a sealed note (PDF plus a signed data pack) that a reviewer can verify without trusting the app.

**What the analyst sees.** The note's face: 24 slots, 10 required. The analyst is asked only when nothing else can answer: each slot first tries the analyst's earlier locked work (core memory), then the deterministic checks, then the one public lookup (an EDGAR filing pointer, always Draft), and only then the analyst's own note.

Terms used below: *Mode 1* = the binary that certifies a claim against a pinned source; *Mode 2* = pure rule checks; *ERD* = the note's entity graph; *PCVC* = the research service a room may call for a public lookup (it never writes a Saved value here); *Absence* = a typed "not known" that is a complete answer.

## Identity

| Field | Value |
|---|---|
| Registry id | **3** (`plans/tracn-100-registry.json`, app Desk, status built) |
| Slug | `desk` (`tracn.desk`) |
| Display name | **Desk Note** |
| Source pack | Drive folder `Desk-note-concept` (id `16loKCAVI0Qa5lUVXpQg45hGhdmLp75dg`, Sept 30, read-only; never written) |
| Baseline | `APPENDIX/desk` (sealed, read-only) |
| Harness copy | Drive folder `1r5tjBXws4Q1m0G6kEK6pmE6qUGw0LE6-` |

This is a **parity rebuild of an existing app, not a new concept.** Desk Note already exists as registry app 3; `bin-concept-desk` re-expresses its design pack in the harness and is held to APPENDIX parity (G1). The same identity is in `CONCEPT.json` (`identity`), and `tools/agentkit/identity.py` refuses any other concept that reuses this slug, display name or pack name.

This folder is the desk room re-expressed as a **binary concept**: the same documents, folders and catalogs as `APPENDIX/desk/docs/` (the sealed, read-only baseline), plus the binary docs in `schemas/` that say how one Linux binary, `bin-concept-desk` (Mode 1), must behave. The binary turns an intake digest into claim certificates, scores the room's ERD, and seals a pack with the same members as an APPENDIX room pack. A missing fact is an absenceCode, or the step waits. It is not a default.

The target app is an in-browser Vue app that talks only to an API. The logic it relies on (probes, pure rules, the gate, the pack) is hidden behind that API, in a shared package proven by binaries like this one. A light server assists only with the profile's private memory. See [PRD.md](PRD.md) "Target app shape" and [schemas/BINARY.md](schemas/BINARY.md).

Nothing here is a shipped tab. The pack in `out/` is a fixture the binary built from synthetic data. No xAI call was made: on Linux Mode 3 is structure only.

## Foundation

| Layer | File | Count |
|---|---|---|
| Face | [schemas/slots.catalog.csv](schemas/slots.catalog.csv) | 24 questions, 10 required |
| Relations | [schemas/relations.catalog.csv](schemas/relations.catalog.csv) | 6 allowed, 2 forbidden (AVERAGE, WRITE_PUBLIC) |
| Roles | [schemas/roles.catalog.csv](schemas/roles.catalog.csv) | seven roles |
| Packet | [schemas/packet-schema.json](schemas/packet-schema.json) | the face a server would hash |
| Probes | [schemas/probes.catalog.json](schemas/probes.catalog.json) | 28 hidden checks |
| Guide | [schemas/guide.catalog.json](schemas/guide.catalog.json) | one card per face question |
| Entities | [schemas/entities.csv](schemas/entities.csv) | seven kinds (+ the gap node) |
| Certificate | [schemas/certificate.schema.json](schemas/certificate.schema.json) | the concept pack certificate (replaces the room schema; see PACK.md) |
| Graph | [schemas/graph.schema.json](schemas/graph.schema.json) | kinds, verbs, bans |
| Binary docs | [schemas/BINARY.md](schemas/BINARY.md), [probe-routing.json](schemas/probe-routing.json), [question.schema.json](schemas/question.schema.json), [intake.schema.json](schemas/intake.schema.json), [claim-certificate.schema.json](schemas/claim-certificate.schema.json), [prediction.schema.json](schemas/prediction.schema.json), [envelope.schema.json](schemas/envelope.schema.json) | how the binary behaves under its constraints |
| ERD, wire, behavior, state machine | `design/` | the room as the binary sees it |
| Frames | [design/frames/README.md](design/frames/README.md) | six states, captured from [out/preview/index.html](out/preview/index.html) |
| Wireframe | [design/wireframe.html](design/wireframe.html) | the same six, in one page |
| Pack | `out/` | built by `bin-concept-desk build`; tamper copy fails closed |

Read [PRD.md](PRD.md) for the product law, then [MASTER.md](MASTER.md), then [LOOP.md](LOOP.md), then [schemas/BINARY.md](schemas/BINARY.md).

## Documentation completion

| Layer | Present |
|---|---|
| Contract | 9 of 9 room catalogs (eight are byte copies of the baseline; `certificate.schema.json` is the concept pack schema) |
| Binary docs | 7 of 7 |
| Design | 6 of 6: ERD, UX wire, behavior, state machine, six frames, wireframe |
| Evidence | `out/` pack, certificates, envelopes, usefulness, `TRACE.txt`, `INDEX.json`, preview |
| Runtime | 1 Linux binary (Mode 1). No app, no server, no route that runs. |

Trust is Saved, Draft, Needs evidence, or Absence. Coverage is proposal, no-finding, limitation, truncation, or failure, and never paints Saved. The cut-off is the clock.
