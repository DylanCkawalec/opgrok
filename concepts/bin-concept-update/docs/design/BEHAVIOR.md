# Behavior — Update

| Act | Who | Result |
|---|---|---|
| Open | owner | A room for one company and one period on the profile. The cadence, cut-off and audience are typed. The last sealed update and the sealed VDR packet are recalled from memory by content hash. Compile stays closed. |
| Pin an export | owner or finance steward | A bank, billing, GL, HRIS or CRM export is pinned by sha256. A file dated after the cut-off is refused. |
| Derive | server | The Mode 2 circuits re-derive burn, MRR/ARR/revenue, growth, the cash roll-forward and runway from the pinned rows. The derivation is the same on every build, and every row names its envelope. |
| Certify | server | Mode 1 checks each claim against the pinned bytes. The result is certified, refuted or inconclusive, and the certificate says which. |
| State | owner (draft) | The founder's draft figures are Draft statements. A figure that the ledger agrees with is reconciled. A figure that it disagrees with becomes a CONTRADICTS edge that carries both figures and the delta. |
| Acknowledge | owner | A kept contradiction is acknowledged. Both figures still print. Nothing is averaged and nothing is edited. |
| Answer | owner, or investor relations | An answerable note. An investor Question is answered once, and the answer is remembered with its quote and source hash. |
| Ask the helper | owner, explicit | A **Lookup** (FX reference p.12, public milestone p.27, benchmark p.38) returns coverage and a pointer as Draft. A **Draft prose** request (highlights p.31, lowlights p.32) returns sentences that `numerals.scan` filters. The helper has no number field, and pcvc never writes Saved. |
| Dismiss | owner | The Draft is gone. Nothing is Saved. |
| Mark Absence | owner | A typed code such as `not_tracked` (NRR), `not_marked` (GP mark), `no_ask` or `first_update`. It is a complete answer where the face allows one, and it is not zero. |
| Compile | server | The gate opens when 17 of 17 required slots are resolved and every CONTRADICTS edge is acknowledged. It writes the packet JSON, CSV and PDF and the LP roll-up. Otherwise it writes `STOP.json` and names the blockers. |
| Commit | owner | A pack certificate is written with `generatedSavedWrites` 0. The pack goes onto the profile shelf, not the public map. |
| Import | next period's room | The pack is recalled by hash as the "last sealed update". A tampered pack fails closed. |

The helper never paints Saved. The cut-off rejects a late file. Two conflicting figures stay two figures. A restatement of a sealed figure is a CONTRADICTS edge, never a silent edit.

## Property sequence (frames)

1. **Open.** Compile is closed and nothing is pinned. Frame 01.
2. **Pin and derive.** The ledger is pinned. Mode 2 derives burn, runway and growth, and Mode 1 certifies each claim. Frame 02.
3. **Helper.** The narrative helper returns GENERATED prose. Kept sentences cite Saved nodes, and the sentences that `numerals.scan` refused are listed. Frame 03.
4. **Contradiction and Absence.**
   - Four CONTRADICTS edges are kept, each with its delta:
     - Q2 cash restated by −$50,000
     - Q2 runway 20.8 vs 20.6
     - stated runway 18.0 vs ledger 15.8
     - VDR ARR 1,560,000 vs ledger 1,488,000
   - Customers is Needs evidence. NRR is Absence.

   Frame 04.
5. **Ready.** 17/17 are resolved, the 4 contradictions are acknowledged, and usefulness is shown. Frame 05.
6. **Sealed.** The packet is sealed with its content hash. JSON, CSV and PDF are in `out/packet/`, with the LP roll-up beside them. Frame 06.

## Lineup

`out/graph.json` carries `lineup`, and every entry is an id:

- spine: 23 ids. The FACTS and the CONTRADICTS lines of the letter.
- support: 37 ids.
- gaps: 1 id.
- omit: 27 ids.
- bans: 0 ids.

Draft stays out of the spine. The pack certificate members are `graph.json`, `graph-rag.json`, `letter.pdf` and `sources/source.json`. The packet files are bound through `sources/source.json`.

Mode 4 notes that `lineup.support` holds edge ids as well as node ids (D-6, informational only). Desk does the same.
