# PACK — bin-concept-desk

`out/CERTIFICATE.json` seals four members: `graph.json`, `graph-rag.json`, `letter.pdf`, `sources/source.json`. It hashes canonical `nodes`, `edges` and `lineup`, lists the claim certificates the pack relies on (id, sha256, verdict), and carries a self hash. Schema: [schemas/certificate.schema.json](schemas/certificate.schema.json).

This differs from the room certificate in the baseline on purpose: the room certificate names `pcvcSavedWrites`; the concept pack names `generatedSavedWrites`, which must be 0, and adds the claim certificates. Mode 4 lists `schemas/certificate.schema.json` as "differs (would replace)".

Import fails when a hash moves, when a member is swapped (see `out/tamper/graph.json`: one generated node flipped to fact), or when `generatedSavedWrites` is not 0. `bin-concept-desk verify-pack` checks all three and that the root copies (`graph.json`, `letter.pdf`, `CERTIFICATE.json`) equal `out/`.

## Lineup
Spine `e.states`; support `e.sourced`; gaps `n.gap`; omit `n.model`, `n.person`.
