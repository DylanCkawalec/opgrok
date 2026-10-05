# BEHAVIOR: Cap

The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

## Property sequence

1. **Pin.** Every owner upload is pinned by sha256 in `inputs/feeds.json` (origin owner, no URL).
2. **Compute.** Cap's Mode 2 circuits (`crate/src/circuits/`) run on the uploads twice: as uploaded, and after the owner's q7 answer. Their findings are flattened into the derived table `cap-ferrow-derived` (re-derived every build; drift is refused).
3. **Certify.** Mode 1 (`bin-concept-cap build`) checks each intake claim against a pinned table and issues a certificate: certified, refuted or inconclusive. Nothing else turns a figure into a fact.
4. **Bind.** Each printed figure is a node's `p.value`; its `p.lockId` names the claim whose certificate holds it. The letter prints that certificate on the same line.
5. **Seal.** `CERTIFICATE.json` (room-kernel spec v2) binds graph.json, graph-rag.json, letter.pdf and sources/source.json by hash; the tamper copy must fail.

## Refusals

- A figure typed into the FD column (TYPE_FD), an average of two disagreeing figures (AVERAGE), a silent conversion (CONVERT_SILENT), a silent restatement (RESTATE_SILENT), an estimate (ESTIMATE), a value opinion (VALUE_OPINION), or a public write (WRITE_PUBLIC).

## Lineup

- **spine**: HOLDS, OF_CLASS, ISSUED_IN, GRANTED_FROM, GRANTED_TO, APPROVED_BY, PRICED_UNDER and the SOURCED_FROM edge of every printed figure. Every spine endpoint is Saved.
- **support**: RANKS_ABOVE, RECONCILES, CONTRADICTS, SUPERSEDES, CONTAINS, ANSWERS; evidence and statement nodes.
- **gaps**: `n.gap.g5-approval` (typed Absence `board_approval_absent`) and `n.gap.seed1-pref` (Needs evidence), each BLOCKED_BY from what it blocks.
- **omit**: the Draft scenario `n.sc.series-a`, its MODELED_IN edges and the unanswered q8 question node (profile-only; nothing converts).
