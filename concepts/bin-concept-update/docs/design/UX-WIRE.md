---
doc_id: UPD-402
title: "UX wire — Update"
status: canonical
authority: the screens; visibility.catalog.csv decides what a reader view shows; the frames are captures of the preview
layer: design
tags: [ux, panes, chips, build-bar, reader-views, refuse]
summary: "Three panes, comprehension rules, chip and progress copy, build-bar copy for every state, the four reader views, and what the screen refuses to show."
references: [UPD-403, UPD-410, UPD-102, UPD-020]
---

# UX wire — Update

Plain intuition: a **bank reconciliation with a cover letter**. The figures fill themselves from the statements; the founder only explains the differences and writes the letter.

## Panes
| Pane | What it is | Line style |
|---|---|---|
| Left: the face | 28 questions, 17 required, each with a trust chip; the progress line on top | one row per slot |
| Center: the canvas | the current question's KPI rows, conflict pairs, helper cards, the build bar | cards; conflict pairs in red outline |
| Right: private memory | the last sealed update and the VDR packet (pointers by hash), holders of record, answered questions | muted, read-only |

One sticky climax action at the bottom: the build bar.

## Comprehension rules
1. One verb is visible at a time (the build bar's verb).
2. The left list is a map of progress, not a form.
3. Color is trust and nothing else: grey Needs evidence, amber Draft, green Saved, hollow Absence, red conflict.
4. A conflict is always a pair: reported figure, ledger figure, signed delta. Never one number.
5. Every figure has a certificate chip; hovering shows the claim.
6. Helper output is labelled Draft and GENERATED, and its rejected sentences are shown.
7. A chart shows its period-end bar in the darker color and says whether it equals the certified KPI.
8. A reader view says whose view it is and what is hidden from it.

## Chips and the progress line
Rail row: `NN  Prompt ……… chip` where the chip is `Saved ✓ cert-…`, `Draft`, `Needs evidence: {export}`, `Absence: {code}`, or `≠ {delta}` (unacknowledged conflict).
Progress line: `Resolved {r}/28 · Required {q}/17 · Conflicts {open} open ({kept} kept) · Canvas {matched}/{checked} · v{n}`; on the canonical seal that reads `Required 17/17 · Conflicts 0 open (4 kept) · Canvas 20/20 · v1`.

## Build bar copy
| State | Copy |
|---|---|
| Disabled (Filling) | "Next: {first unresolved required slot} — attach {export} or mark it absent." |
| Disabled (Conflict) | "Next: acknowledge {edge} ({reported} vs {ledger})." |
| Enabled (Ready) | "Build: 17 of 17 required, 4 contradictions kept, canvas 20 of 20." |
| Running | "Building: deriving, certifying, cross-checking…" |
| Stopped | "Stopped: {n} blockers. First: {blocker copy from BEHAVIOR §H}." |
| Done (Sealed) | "Sealed v{n} · sha256:{12} · views ready for {k} investors and {m} funds." |

## Canvas states
| State | User sees | Primary verb |
|---|---|---|
| Filling | derived rows as they certify | Lock / Attach |
| Proposal | a helper card (Draft, GENERATED): kept and rejected sentences | Keep / Dismiss |
| Conflict | each CONTRADICTS pair with the delta | Acknowledge |
| Absence | the slot with its code chooser | Mark absent |
| Ready | the gate, all green | Build |
| Sealed | the hash, the packet files, the reader views | Seal / Open view |
| Superseded | both versions, the restatement table | Read |

## Reader views
Each view is a file the compile writes (`out/packet/views/*.json`), narrowed by `schemas/visibility.catalog.csv` and proven a subset of the packet.

| View | Header | Shows | Hidden |
|---|---|---|---|
| Investor (`investor.<holder>`) | "Ferrow Q3 · your view as {holder}" | KPIs, trends, contradictions (both figures), answered questions, **your** open questions, asks, milestones, narrative, **your** holding | other holders, founder blockers (readiness as a pointer), slot internals |
| LP (`lp.<fund>`) | "Ferrow Q3 · {fund} portfolio row" | KPIs, trends, the fund's roll-up row, counts of conflicts and gaps, history count | asks, questions, narrative, comparatives, other funds |
| Observer | "Ferrow Q3 · observer" | KPIs, trends, contradictions, answered questions, narrative | holdings, asks, open questions |
| Founder | everything | — |

## What we refuse to put on the screen
A "use average" control; an "edit sealed figure" control; a number field on any helper card; a KPI value input (values come only from pinned exports); a share toggle; a public-map write; a chart without its certified end value; another holder's stake in an investor view.

The six frames in `frames/` show the founder's states, rendered by headless Chrome from `out/preview/index.html?frame=01..06`, generated from `out/graph.json` and `out/packet/`. `wireframe.html` is the same layout as one static page. The reader views are JSON today; they have no captured frame (SEARCH-MATRIX U10). The frames show only SYNTHETIC data and name no real person.
