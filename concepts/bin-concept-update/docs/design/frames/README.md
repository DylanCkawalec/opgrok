---
doc_id: UPD-410
title: "Frames — Update"
status: evidence
authority: captures of out/preview/index.html; UX-WIRE.md (UPD-402) is the contract
layer: design
tags: [frames, captures, preview]
summary: "Six founder-side states captured from the generated preview, and what each shows."
references: [UPD-402, UPD-406]
---

# Frames — Update

Six states for this room. Each one is a screenshot of `out/preview/index.html?frame=NN`, which `build.sh` renders with headless Chrome (1280×860) and saves as a JPEG through PIL. They are generated from the build's own `out/graph.json` and `out/packet/` and are not screenshots of a shipped tab. All data is SYNTHETIC (Ferrow Systems Inc., a fictional company), and no real person is named.

| Frame | State | What is specific to this room | Contract interpretation (UX-WIRE) |
|---|---|---|---|
| `01-empty.jpg` | Unbound | The room has a company and a cut-off, and no export is pinned. Every KPI row says "waits". | build bar disabled: "Next: bind …"; every chip grey |
| `02-filling.jpg` | Filling | The ledger is pinned. Burn, runway and growth show "computing" while Mode 2 derives them and Mode 1 certifies them. | chips turn green only with a certificate; no KPI input exists |
| `03-proposal.jpg` | Proposal (helper Draft) | The narrative helper's prose is GENERATED and a prediction, not a fact. It shows 7 sentences kept by `numerals.scan` and 3 rejected. | amber card; rejected sentences shown; no number field |
| `04-absence.jpg` | Contradiction and Absence | Four CONTRADICTS edges are kept with deltas, never averaged. Customers is Needs evidence and NRR is Absence. | red pairs with delta; no "use average" control; hollow Absence chip |
| `05-ready.jpg` | Ready | 17 / 17 required are resolved, all contradictions are acknowledged, and the usefulness line is shown. | build bar enabled; the preview does not yet print the canvas ratio (20/20) from the progress copy |
| `06-pack.jpg` | Sealed packet | The packet is SEALED with its content hash. JSON, CSV and PDF are in `out/packet/`, with the LP roll-up beside them. | "Sealed v1 · sha256"; reader views are JSON only (no frame) |

The rail count is 17 / 17 required out of 28 questions. A picture that shows a different count is wrong for this room.

Regenerate the frames with `concepts/bin-concept-update/build.sh --baseline <APPENDIX>`. `--no-frames` skips them.

The reader views (investor, LP, observer) are JSON in `out/packet/views/` and have no captured frame yet; the TRENDS charts are visible in `out/packet/update-packet.pdf`. A picture that says 17 of 17 required while a canvas value differs from its certificate is wrong: the build would have stopped.
