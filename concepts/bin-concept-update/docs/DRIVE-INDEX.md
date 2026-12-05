---
doc_id: UPD-001
title: "Update — Drive index"
status: supporting
authority: describes the Drive copy; CHECKSUMS.sha256 is the byte-level index
layer: navigation
tags: [drive, index, reading-order]
summary: "Read in this order, what is sealed, what else is in the folder, and what this folder is not."
references: [UPD-000, UPD-002, UPD-010, UPD-202]
---

# Update — Drive index

## Read in this order
1. `README.md` (UPD-000): what success looks like for each reader, the worked Q3 story (Ferrow closes Q3), then the golden path, navigate, run, verify.
2. `PRD.md` (UPD-102) §Product intention, §What success looks like and §Success measures: the intention, the end states and how each is measured today.
3. `MASTER.md` (UPD-100): the charter, twelve invariants with the outcome each serves, what tests hold.
4. `out/packet/update-packet.pdf`: the sealed Q3 packet (FACTS, TRENDS, HISTORY, CONTRADICTIONS).
5. `out/packet/views/`: what each reader sees.
6. The rest of `PRD.md` and `APP-MATRIX.md` (UPD-103): the product law and behavior contract.
7. `design/BEHAVIOR.md`, `design/state-machine.md`: states, actions, error copy, theorems.
8. `QUALITY-REVIEW.md` (UPD-030): how this compares with the VDR and the five rooms.

## What is sealed
```
CERTIFICATE.json            pack certificate (sha256 over the four members)
├── graph.json              the compiled graph with recomputed trust
├── graph-rag.json          sentences tied to node + origin
├── letter.pdf              = out/packet/update-packet.pdf, byte for byte
└── sources/source.json     every pinned feed and packet file with sha256
```

## What else is in the folder
| Path | What it is |
|---|---|
| `design/`, `design/frames/` | ERD (generated), UX wire, behavior, state machine, TLA, wireframe, six frames |
| `schemas/` | catalogs, 9 product schemas, binary docs |
| `out/packet/` | packet JSON/CSV/PDF, LP roll-up, `views/` |
| `out/onboarding/` | room seeds from the sealed VDR artifact |
| `out/mode2/`, `out/mode4/` | S0 suite, APPENDIX parity readiness (not PCVC Mode 4) |
| `out/*.tar.gz` | certificates, envelopes, predictions, runs, smoke, usefulness (deep trees) |
| `bin-concept-update-src.tar.gz` | source: crates, inputs, build.sh (without docs/) |
| `CHECKSUMS.sha256` | sha256 of every file in this folder |

## What this folder is not
Not a shipped app, not a server, not real company data, not an investment document. Nothing here was sent to anyone.
