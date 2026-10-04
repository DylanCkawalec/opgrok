# UX wire — Update

Three panes. The chrome is the same as the other profile rooms; the center is different.

**Left: this room's face.** There are 28 questions, 17 of them required, and 40 probes behind them. The rail shows that pair (`17 / 17 required` when ready). Every KPI row shows a trust pill:

- Saved shows the certified display.
- Draft shows "computing" or "stated".
- Needs evidence shows the gap.
- Absence shows the typed code.

**Center: the canvas.** The question on the face is "What happened this period, and which figures are certified?"

- The **filling** state shows derived rows as they certify.
- The **proposal** state shows a helper card marked Draft and GENERATED, with the sentences that `numerals.scan` kept and the ones it rejected.
- The **conflict** state shows each CONTRADICTS edge as two figures and a signed delta, with an Acknowledge control. There is no "use average" control and no "edit the sealed figure" control.
- The **ready** state opens Compile.
- The **sealed** state shows the content hash and the packet files.

**Right: private memory for this room.**

- The last sealed update (Q2) and the sealed VDR packet. Both are pointers and are recalled by hash.
- The investor of record. Invested capital and ownership are carried from the VDR memory, never re-typed.
- Answered Questions, with their first-answered date.

The LP roll-up is the investor-side projection of the same certified nodes. In it, the GP mark and the plan assessment stay Absence unless the GP types them.

There is no control that writes the public map. There is no control that types a KPI value; values come only from pinned exports through Mode 2 and Mode 1. A helper has no number field.

The six frames in `frames/` show those states. They are rendered by headless Chrome from `out/preview/index.html?frame=01..06`, which is generated from `out/graph.json` and `out/packet/`. `wireframe.html` is the same layout as one static page. The frames show only SYNTHETIC data and name no real person.
