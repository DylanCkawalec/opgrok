---
doc_id: UPD-202
title: "PACK — what Update seals and how a stranger verifies it"
status: canonical
authority: certificate.schema.json is the shape; verify-pack is the check
layer: evidence
tags: [pack, certificate, verify, tamper, history, import]
summary: "The member tree, every check verify-pack runs, how a superseding version chains to the old one, and what import does."
references: [UPD-100, UPD-201, UPD-001]
---

# PACK — bin-concept-update

## Member tree
```
out/CERTIFICATE.json                 the pack certificate (schemas/certificate.schema.json), self-hashed
├── graph.json                       compiled graph: 55 nodes, 82 edges, trust recomputed from certificates
├── graph-rag.json                   sentences tied to node + origin
├── letter.pdf                       = packet/update-packet.pdf, byte for byte
└── sources/source.json              every pinned feed and every packet file with its sha256
      ├── packet/update-packet.json  (contentHash over the canonical packet)
      ├── packet/update-packet.csv
      ├── packet/update-packet.pdf
      ├── packet/lp-rollup.json
      └── packet/lp-rollup.csv
claim certificates                   83 listed in the pack record (id, sha256, verdict)
```
The reader views (`packet/views/*.json`) are not pack members: each is derived from the sealed packet and carries the packet's `contentHash` and the visibility catalog's sha256, so a view proves which packet and which rules made it.

## What `verify-pack` checks
1. **Structure:** the certificate parses and has the pack kind; it names exactly four members (its JSON Schema, `certificate.schema.json`, is checked by `validate_schemas.py`).
2. **Member hashes:** each member's sha256 equals the recorded one; canonical `nodes`, `edges` and `lineup` hash to the recorded values.
3. **Self digest:** the certificate's own hash, computed with that field blank, matches.
4. **Claim certificates:** every listed certificate exists, verifies, and has the recorded verdict.
5. **Packet binding:** every packet file matches its sha256 in `sources/source.json`; `letter.pdf` = the packet PDF.
6. **No generated fact:** `generatedSavedWrites` = 0 (and the packet's `pcvcSavedWrites` = 0).
7. **Root copies:** `docs/graph.json`, `docs/letter.pdf`, `docs/CERTIFICATE.json` equal `out/`.
8. **Tamper:** `out/tamper/graph.json` (one generated element flipped to fact) fails closed with 2 reasons.

The S0 circuit `m2.pack.verify` checks the root pack independently; the APPENDIX parity check (I4) checks it again.

## History: how a version chains
A superseding packet (`version` n+1) carries `supersedes = {period, version, contentHash, reason, verified}` where `contentHash` is the sha256 of the old packet's bytes, and `history[]` lists `previous_period` and `superseded_by_this` entries. The compile verifies the hash against the pinned bytes before anything else. Nothing in the old pack changes; the old packet stays readable and verifiable.

## Frontier: what a stranger can do with this pack alone
| # | A stranger can… | How, here | Status |
|---|---|---|---|
| 1 | open the pack without the app | four plain files + `CERTIFICATE.json` | yes |
| 2 | verify every member | `verify-pack`, or sha256 by hand against `members` | yes |
| 3 | see which schemas made it | the packet carries `packetSchemaSha256` (in `currentContext`); each view carries the packet `contentHash` and the visibility catalog's `sha256` | partial: the pack certificate itself names no schema hash, and there is no graph-schema hash yet |
| 4 | see the origin of every source and finding | `sources/source.json` (`origin`, sha256); graph `origin` per node (owner, memory, tracn) | yes |
| 5 | reload `graph.json` and get the same collapse rows | `m2.graph.collapse` (S0) on the root pack | yes |
| 6 | reload `graph-rag.json` and get sentences tied to node + origin | `m2.letter.subset`, `m2.quote.in_bytes` | yes |

## Import
Importing a pack onto the shelf (`memory.write`) verifies it first and refuses it on any failure above. Importing never edits a room: the next period's room recalls the packet by content hash as its "last sealed update"; a room seeded from a VDR artifact gets fresh ids and Draft prefill only. Integrity is not signer authentication: a valid pack proves its bytes, not who sealed it.
