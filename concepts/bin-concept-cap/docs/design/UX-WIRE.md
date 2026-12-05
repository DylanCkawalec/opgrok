# UX-WIRE: Cap

The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

Six frames, rendered from the sealed pack by `inputs/make_preview.py` (`docs/out/preview/index.html?frame=01..06`, also `design/wireframe.html`) and captured with headless Chrome into `design/frames/`.

| Frame | Shows |
|---|---|
| 01 Empty | the face's 12 slots and the room id; nothing filled by default |
| 02 Filling | the owner uploads, each pinned by sha256 |
| 03 Proposal | Ownership per holding, the preference stack and the other facts with their certificates, and the certified / refuted / inconclusive counts |
| 04 Absence | contradictions with both sides, typed Absence and Needs evidence |
| 05 Ready | the owner's q7 supersede; the scenario stays Draft |
| 06 Pack | CERTIFICATE.json hash and members; tamper fails closed |

## Property sequence

1. **Pin.** Every owner upload is pinned by sha256 in `inputs/feeds.json` (origin owner, no URL).
2. **Compute.** Cap's Mode 2 circuits (`crate/src/circuits/`) run on the uploads twice: as uploaded, and after the owner's q7 answer. Their findings are flattened into the derived table `cap-ferrow-derived` (re-derived every build; drift is refused).
3. **Certify.** Mode 1 (`bin-concept-cap build`) checks each intake claim against a pinned table and issues a certificate: certified, refuted or inconclusive. Nothing else turns a figure into a fact.
4. **Bind.** Each printed figure is a node's `p.value`; its `p.lockId` names the claim whose certificate holds it. The letter prints that certificate on the same line.
5. **Seal.** `CERTIFICATE.json` (room-kernel spec v2) binds graph.json, graph-rag.json, letter.pdf and sources/source.json by hash; the tamper copy must fail.

## Lineup

- **spine**: HOLDS, OF_CLASS, ISSUED_IN, GRANTED_FROM, GRANTED_TO, APPROVED_BY, PRICED_UNDER and the SOURCED_FROM edge of every printed figure. Every spine endpoint is Saved.
- **support**: RANKS_ABOVE, RECONCILES, CONTRADICTS, SUPERSEDES, CONTAINS, ANSWERS; evidence and statement nodes.
- **gaps**: `n.gap.g5-approval` (typed Absence `board_approval_absent`) and `n.gap.seed1-pref` (Needs evidence), each BLOCKED_BY from what it blocks.
- **omit**: the Draft scenario `n.sc.series-a`, its MODELED_IN edges and the unanswered q8 question node (profile-only; nothing converts).
