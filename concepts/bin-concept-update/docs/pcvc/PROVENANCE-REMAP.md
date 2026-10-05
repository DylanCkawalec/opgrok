# Update: provenance remapped to the production contract fields

Spec v2 reseal, 2026-10-04 PT. This file explains three things in the sealed pack (`docs/out/`): the `contract` block on every node and edge of `graph.json`, the split of `sources/source.json` into `items` and `derived`, and the room binding. It answers TRACN SUPERVISOR's "owner vs derived sources" question.

Production keeps private memory in Postgres and the contract fields, not in Neo4j (`/workspace/bot/supervision/ARCHITECTURE-FOR-SUPERGROK.md` Q1). So each element carries those fields directly. Neo4j stays a later projection of these same fields and is never the authority. Every mapping below is a **proposal**: tracn-api owns the contract shapes, and it would have to adopt the mapping in a dev branch first.

## 1. The `contract` block (one per node and edge)

| Pack status (Mode 1/3) | Room trust | `origin_kind` | `trust_state` | `firstPartyAttestation` | `extraction` | `privateInfluenced` |
|---|---|---|---|---|---|---|
| certified / simulated | Saved | `first-party-attestation` | `supported` | true | `{agent: bin-concept-update, tool: mode1.certify, model: null}` | true |
| certified | Draft / Absence | `first-party-attestation` | `open` | true | same | true |
| any Mode 1 verdict | Needs evidence | `first-party-attestation` | `disputed` | true | same | true |
| refuted / inconclusive | Draft | `first-party-attestation` | `open` | true | same | true |
| generated (Mode 3 replay) | Draft | `null` | `open` | false | `{agent: opgrok-m3, tool: mode3.predict.replay, model: null}` | true |
| none | Draft | `null` | `open` | false | `null` | true |

Why each column maps the way it does:
- **`origin_kind`** uses `app.canonical_entity_claims.origin_kind` ∈ {`map-fact`, `first-party-attestation`}. Every Update value comes from the owner's own records, so it is `first-party-attestation`. That kind's CHECK ties the claim row to `trust_state='candidate'` until TRACN accepts it. `map-fact` is never used: nothing here is TRACN Context Map state. A generated value is not a claim, so it gets `null`.
- **`trust_state`** uses the `app.context_map_facts` vocabulary {open, candidate, supported, accepted, disputed, stale}. Saved becomes `supported` (backed by a verified certificate over the owner's bytes), never `accepted` (only TRACN accepts). Needs evidence becomes `disputed`, and everything else is `open`.
- **`firstPartyAttestation`** is true exactly when the owner's bytes back the value.
- **`extraction`** follows the wire shape `{agent, tool, model}`. `model` is `null` for deterministic Mode 1. It is also `null` for the Linux Mode 3 replay, because no model is called on Linux.
- **`privateInfluenced`** is true everywhere: this is a private room. Nothing here may project to `PCVCEligibleMemory`, which requires `privateInfluenced=false`.

Counts in the sealed pack: 123 certified (103 Saved), 6 generated, 6 inconclusive, 2 refuted. Parity check Q3 holds: no generated element is a fact, and the pack's `pcvcSavedWrites` is 0.

## 2. Sources: owner, tracn, or derived

room-kernel's `assertSourceProvenance` allows only two origins:
- **owner:** the owner's bytes, with no URL.
- **tracn:** TRACN fetched the bytes, so a URL is required.

The v1 pack listed 13 files it had *computed* as `tracn` with no URL. That broke the rule 13 times. They were never fetched, so they aren't TRACN sources. They are outputs.

- `items` (9 files): the owner's datasets, the two sealed memory artifacts, `owner-note.md`, and the ERD. All are `origin: owner, url: null`. `originCounts` is `{owner: 9, tracn: 0}`.
- `derived` (13 files): `update-kpi-derived.v1.csv` (Mode 2, derived from `ferrow-ledger`), plus the packet JSON, CSV and PDF, the LP roll-up and the per-audience views (from the compile). Each one is bound by sha256 and `derivedFrom`, and none is counted as a source. `bin-concept-update verify-pack` re-hashes every `packet/*` file against its `derived` row.
- When a later Update room really fetches something, for example a public benchmark for `lp_report.benchmark`, that row is `origin: tracn` with its URL. room-kernel's `recordSource` refuses it otherwise.

## 3. Binding, events and findings

| Field | Value | Note |
|---|---|---|
| `roomId` | `update.ferrow.2026-Q3` | dev binding id from the packet. The API owns real ids |
| `profileId` | `local-dev-owner` | room-kernel's dev label, not a TRACN Profile id |
| `ccv` | 1 | first sealed Current Context version of this fixture room |
| `cutoff` | `2026-10-02` | the packet cutoff |
| `packetSchemaId` / hash | `tracn.update.face` / sha256(canonical(`docs/schemas/packet-schema.json`)) | |
| `graphSchemaHash` | sha256(canonical(`docs/schemas/graph.schema.json`)) | room-kernel `grammarHash` |
| `probesCatalogHash` | sha256(canonical(`docs/schemas/probes.catalog.json`)) | |
| `events` | `CutoffSet, Compiled, Committed` | room-kernel event names. `Committed` appears only when the packet sealed, which needs every conflict acknowledged by an owner role (the unacked and forged smoke paths prove it) |
| `provenance.findings` | owner 17, tracn 0, none 24 | 41 hidden probes. A probe settled by core memory, a Mode 1 certificate or Mode 2 compute was found in an owner source. An owner note is a statement, which room-kernel never counts as a finding, so it counts as none, as do drafts, absences and needs-evidence |

## 4. Checks (2026-10-04 PT)

- `python3 /workspace/bot/supervision/standards/verify_pack_port.py docs/out docs/out/tamper` gives `ok: true` ("member hashes match") and `ok: false` ("member hash mismatch").
- The baseline `APPENDIX/desk/docs/out` still gives `ok: true` with the same port.
- The Rust port `opgrok_circuit_artifact::pack_v2` gives the same reasons in the same order (unit tests cover the self-hash, `pcvcSavedWrites`, a URL-less tracn source, unbound members and tamper).
- The real room-kernel verifier (Node ≥ 22.6, Mac) has **not run**. VALIDATORS.md §1 has the command; it is Dylan's call.
