# PACK: Cap

The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

`docs/out/` holds the sealed concept pack, the same members as an APPENDIX room pack:

| Member | What |
|---|---|
| graph.json | the room graph with each element's certificates, status, fact flag and contract fields |
| graph-rag.json | one chunk per certificate on each element |
| letter.pdf | OWNERSHIP PER HOLDING and PREFERENCE STACK (the two things an investor reads first), OTHER FACTS (each figure with its certified certificate), CONTRADICTIONS, NEEDS EVIDENCE / ABSENCE, RECONCILIATION, OTHER CERTIFIED CHECKS, FLAGS, SCENARIO |
| sources/source.json | owner items (sha256, no URL) and the derived files bin-concept-cap computed |
| CERTIFICATE.json | room-kernel spec v2 pack certificate over the four members above |
| tamper/graph.json | one uncertified node presented as fact; verification must fail |

Root copies `docs/graph.json`, `docs/letter.pdf` and `docs/CERTIFICATE.json` equal the `out/` files.

## Lineup

- **spine**: HOLDS, OF_CLASS, ISSUED_IN, GRANTED_FROM, GRANTED_TO, APPROVED_BY, PRICED_UNDER and the SOURCED_FROM edge of every printed figure. Every spine endpoint is Saved.
- **support**: RANKS_ABOVE, RECONCILES, CONTRADICTS, SUPERSEDES, CONTAINS, ANSWERS; evidence and statement nodes.
- **gaps**: `n.gap.g5-approval` (typed Absence `board_approval_absent`) and `n.gap.seed1-pref` (Needs evidence), each BLOCKED_BY from what it blocks.
- **omit**: the Draft scenario `n.sc.series-a`, its MODELED_IN edges and the unanswered q8 question node (profile-only; nothing converts).
