# PACK — bin-concept-update

`out/CERTIFICATE.json` seals four members: `graph.json`, `graph-rag.json`, `letter.pdf`, `sources/source.json`. It hashes canonical `nodes`, `edges` and `lineup`, lists the claim certificates the pack relies on (id, sha256, verdict; 76 on the fixture), and carries a self hash. Schema: [schemas/certificate.schema.json](schemas/certificate.schema.json).

The packet files are bound to the pack through `sources/source.json`: each of `packet/update-packet.json`, `.csv`, `.pdf`, `lp-rollup.json`, `.csv` is listed there with its sha256, and `letter.pdf` is the packet PDF byte for byte. A packet that moves after sealing no longer matches the pack.

Like the desk worked example, the concept pack names `generatedSavedWrites`, which must be 0, and adds the claim certificates; the room certificate shape names `pcvcSavedWrites`. The update packet itself also carries `pcvcSavedWrites: 0`.

Import fails when a hash moves, when a member is swapped (see `out/tamper/graph.json`: one generated element flipped to fact), or when `generatedSavedWrites` is not 0. `bin-concept-update verify-pack` checks all three, that every claim certificate verifies and matches the pack record, that the packet files match `sources/source.json`, and that the root copies (`graph.json`, `letter.pdf`, `CERTIFICATE.json`) equal `out/`. The S0 circuit `m2.pack.verify` checks the root pack independently.

## Lineup
Spine: Saved SOURCED_FROM, DERIVED_FROM, ROLLS_FORWARD, RECONCILES, CONTRADICTS edges; support: Saved reporting, containment, answer, ask, milestone and roll-up edges; gaps `n.gap.customers`; omit every Draft id.
