# PACK — bin-concept-desk

`out/CERTIFICATE.json` is the room-kernel certificate, **spec v2** (`modes/artifact/src/pack_v2.rs`, a proof port of room-kernel `sealCertificate` / `verifyMembers`, `_source/room-kernel-src/pack.ts`; production uses room-kernel's TypeScript). It seals four members: `graph.json`, `graph-rag.json`, `letter.pdf`, `sources/source.json`. It records the room binding (`appId` tracn.desk, `appSlug` desk, `roomId`, `profileId`, `ccv`, `packetSchemaId` / `packetSchemaHash`, `graphSchemaHash`), the canonical record hashes, the graph `provenance` counts, and `pcvcSavedWrites`, which must be 0. Schema: [schemas/certificate.schema.json](schemas/certificate.schema.json) (oneOf v2 | v1).

Binding: `sources/source.json` and `graph-rag.json` carry `graphSha256`, the sha256 of the exact `graph.json` bytes, so no member can be swapped alone. The claim certificates the pack relies on (id, sha256, verdict) are listed in `graph.json` `claimCertificates`. `graph.json` also carries `events` (CutoffSet, Compiled, Committed, from the fixture room), `provenance` (sources by origin; probe findings, all `none` because this concept resolves no probe), and a `contract` block per node and edge; see [pcvc/PROVENANCE-REMAP.md](pcvc/PROVENANCE-REMAP.md).

Import fails when a hash moves, when a member is swapped or not bound to the graph (see `out/tamper/graph.json`: one non-certified element flipped to a Saved fact), when `provenance` differs, or when `pcvcSavedWrites` is not 0. `bin-concept-desk verify-pack` checks these, verifies every claim certificate, and checks that the root copies (`graph.json`, `letter.pdf`, `CERTIFICATE.json`) equal `out/`. The box stand-in `python3 /workspace/bot/supervision/standards/verify_pack_port.py docs/out docs/out/tamper` must report ok for `out` and fail for `tamper`; the real room-kernel verifier runs on the Mac (VALIDATORS.md §1).

## Lineup
Spine `e.states`; support `e.sourced`; gaps `n.gap`; omit `n.model`, `n.person`.
