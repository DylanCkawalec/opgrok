# Desk: provenance remapped to the production contract fields

Spec v2 reseal, 2026-10-04 PT. Same rules as `concepts/bin-concept-update/docs/pcvc/PROVENANCE-REMAP.md`; this file lists what differs for Desk. Every mapping is a **proposal**: tracn-api owns the contract shapes (ARCHITECTURE-FOR-SUPERGROK.md Q1, Q7 rule 1).

## 1. The `contract` block (one per node and edge of `out/graph.json`)

| Pack status (Mode 1) | Room trust (`trustState`) | `origin_kind` | `trust_state` | `firstPartyAttestation` | `extraction` | `privateInfluenced` |
|---|---|---|---|---|---|---|
| certified / simulated | Saved | `first-party-attestation` | `supported` | true | `{agent: bin-concept-desk, tool: mode1.certify, model: null}` | true |
| certified | Draft / Absence | `first-party-attestation` | `open` | true | same | true |
| refuted | any | `first-party-attestation` | `disputed` | true | same | true |
| inconclusive | any | `first-party-attestation` | `open` | true | same | true |
| any Mode 1 verdict | Needs evidence | `first-party-attestation` | `disputed` | true | same | true |
| generated (Mode 3 replay) | any | `null` | `open` | false | `{agent: opgrok-m3, tool: mode3.predict.replay, model: null}` | true |
| none | any | `null` | `open` | false | `null` | true |

Difference from Update: Desk does not recompile, so `trustState` is the fixture room's compiled trust, copied from `inputs/erd.graph.json`. A Mode 1 verdict that disagrees with it wins: refuted becomes `disputed` and inconclusive stays `open`, even when the room trust says Saved. `trust_state` is never `accepted`, because only TRACN accepts.

## 2. Sources

Every item in `out/sources/source.json` is origin `owner` with `url: null`: the fixture dataset CSV, the owner note and the ERD copy. The pack holds no TRACN-fetched bytes, so no URL is required. `derived` is empty because the build computes no shipped file from the items. `graph.json` `provenance.sources` equals `originCounts`.

Findings: `provenance.findings` is `{owner: 0, tracn: 0, none: 28}`. room-kernel `provenanceCounts` counts each probe by who found it. bin-concept-desk has no probe-resolution step, so all 28 catalog probes count as none and nothing is claimed as found. (The fixture room's own counts, sources owner 1 / tracn 1 and findings tracn 24 / none 4, describe the APPENDIX room, not this pack, and are not copied.)

## 3. Evidence record fields (schema drift fixed)

The fixture evidence pointer `n.evidence` carries `origin`, `url`, `page` and `sourceId` in `p`. These are the room-kernel `SourceState` fields (`_source/room-kernel-src/types.ts:75–77`, `pack.ts` `SourceInput`), and `docs/schemas/graph.schema.json` `nodeProperties.evidence` did not declare them until now. They are now declared, and `docs/pcvc/MAPPING.json` has a hand row for each: `origin` and `url` map to universal.024 / future `app.privacy_app_source`, `page` is private-only, and `sourceId` is a room-local id that is not stored. check_mapping reports 50/50 properties.

## 4. Binding

`roomId` 915dfae7-6e7c-53ca-a65d-4dcf0893db8b, `profileId` p-owner, `ccv` 1 and `cutoff` 2026-09-30 come from the fixture graph header. `packetSchemaHash`, `probesCatalogHash` and `graphSchemaHash` are recomputed with `sha256(canonical(...))` over this concept's own `docs/schemas/` files, so they differ from the APPENDIX fixture's hashes.
