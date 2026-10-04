# Frames — Update

Six states for this room. Each one is a screenshot of `out/preview/index.html?frame=NN`, which `build.sh` renders with headless Chrome (1280×860) and saves as a JPEG through PIL. They are generated from the build's own `out/graph.json` and `out/packet/` and are not screenshots of a shipped tab. All data is SYNTHETIC (Ferrow Systems Inc., a fictional company), and no real person is named.

| Frame | State | What is specific to this room |
|---|---|---|
| `01-empty.jpg` | Unbound | The room has a company and a cut-off, and no export is pinned. Every KPI row says "waits". |
| `02-filling.jpg` | Filling | The ledger is pinned. Burn, runway and growth show "computing" while Mode 2 derives them and Mode 1 certifies them. |
| `03-proposal.jpg` | Proposal (helper Draft) | The narrative helper's prose is GENERATED and a prediction, not a fact. It shows 7 sentences kept by `numerals.scan` and 3 rejected. |
| `04-absence.jpg` | Contradiction and Absence | Four CONTRADICTS edges are kept with deltas, never averaged. Customers is Needs evidence and NRR is Absence. |
| `05-ready.jpg` | Ready | 17 / 17 required are resolved, all contradictions are acknowledged, and the usefulness line is shown. |
| `06-pack.jpg` | Sealed packet | The packet is SEALED with its content hash. JSON, CSV and PDF are in `out/packet/`, with the LP roll-up beside them. |

The rail count is 17 / 17 required out of 28 questions. A picture that shows a different count is wrong for this room.

Regenerate the frames with `concepts/bin-concept-update/build.sh --baseline <APPENDIX>`. `--no-frames` skips them.
