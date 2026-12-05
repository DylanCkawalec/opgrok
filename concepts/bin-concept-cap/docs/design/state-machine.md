# State machine: Cap

The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

Trust states of an element: **Draft** -> **Saved** only on `evidence certified` or `owner confirmed` (or `owner lock` for a user question); **Needs evidence** and **Absence** are terminal until a document arrives; **Saved** moves only to Saved on `supersedes` (dated, SUPERSEDES edge).

| From | To | On |
|---|---|---|
| Draft | Saved | evidence certified (Mode 1 certificate) |
| Draft | Saved | owner confirmed / owner lock |
| Draft | Needs evidence | the document page is missing |
| Draft | Absence | the owner marks a typed Absence |
| Saved | Saved | supersedes (the owner's dated answer) |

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
