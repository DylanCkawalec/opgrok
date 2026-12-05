---
doc_id: UPD-400
title: "Visible and Dealum → TRACN"
status: memo
authority: product-shaping memo; PRD.md (UPD-102) rules where they differ
layer: design
tags: [incumbents, visible, dealum, ilpa, rename, stages, exits]
summary: "The incumbent update and portfolio-report shape, renamed into TRACN objects, with each system's ownership, sixteen stages (before, event, after, lesson, fence), exits, field mapping and the solidity checklist."
references: [UPD-102, UPD-103, UPD-404]
---

# Visible and Dealum → TRACN

This memo covers the investor update as a sealed, certified packet, and the LP roll-up as a projection of that packet. It is not a newsletter and not a dashboard.

**Status.** Product-shaping memo for Update (app 7). It is a working draft, not an accepted PRD amendment, and not OpenAPI (see `../openapi.yaml` for the proposed methods).
**Date.** 4 October 2026.
**Use.** Keep the founder's ledger, the founder's draft, last period's sealed packet, the VDR deal artifact, in-room investor Questions and the LP roll-up as *separate systems that merge*.
**Worked example.** `bin-concept-update` on the SYNTHETIC company Ferrow Systems Inc. (Q3 2026). Every figure below is from that build's `out/packet/`.

Visible and Dealum are inspiration. Neither is a customer, a product to clone, or the owner of the update's facts.

---

## Synopsis

Visible and Dealum have settled what an investor update *contains*. The main parts are:

- KPIs
- cash, burn and runway first
- highlights and lowlights
- asks
- a recurring request and a reminder
- a portfolio roll-up on the investor side

ILPA has settled what an LP report contains at the fund level. TRACN keeps that content and changes the contract. Every figure in the FACTS section is re-derived from the founder's own pinned exports and certified against them. Last period's sealed figure is memory, not an editable cell. A founder's draft figure that disagrees with the ledger is not corrected in place: it is kept as a CONTRADICTS edge with both figures and the delta. The packet compiles only when every required slot is resolved and every contradiction is acknowledged. Otherwise the room writes a STOP record that names the blockers. The LP roll-up is the same certified nodes projected for the holder. The GP mark stays a typed Absence until the GP types it. A helper may draft prose and fetch public pointers, but it writes no number and no Saved value.

---

## 1. What Visible and Dealum are (the useful inspiration)

**Visible** (visible.vc) is investor-relations software for founders and portfolio monitoring for investors.

- Its update guidance lists five components of a good update. It points founders to the YC template: KPIs, growth, highlights, lowlights and requests. It recommends a monthly cadence at seed and quarterly from Series A, with cash, burn and runway first.
- *Requests* is a recurring data request with automatic reminders. It can pre-fill the last answer for the founder to "confirm or correct". AI can turn a response into a draft update.
- On the LP side its guidance covers the usual fund-level vocabulary:
  - IRR, MOIC, DPI and TVPI
  - a schedule of investments with cost, fair value and ownership
  - partner capital account statements
  - delivery 30–45 days after quarter end

  It notes that a portfolio company needs an average of 3.75 reminders. It also says the definitions must be standardized, for example GAAP revenue versus contracted ARR.

**Dealum** (dealum.com) is deal and portfolio management for angel groups and early-stage funds. Its help pages describe:

- *company reporting data in portfolio*. The deal room selects the metrics. Companies are not forced to report. A lead investor can enter data on the company's behalf.
- monthly reports and investor updates from companies
- *import of company updates by upload and email*. AI extracts KPIs, which stay editable, and builds historical trends.
- a personal Investor Plus portfolio overview

**ILPA** publishes the Portfolio Company Metrics Template (2019), the Reporting Template (v2.0) and the Quarterly Reporting Standards (v1.1). A trade-press report (Nine-67, 24 September 2026) says ILPA posted a draft updated Portfolio Company Template on 22 July 2026, with comments open to 2 October and a final due in January 2027. According to that report:

- the draft's KPIs are EBITDA, revenue, net debt and EV
- cash was still under test
- GICS replaces NAICS
- 77% of LPs want portfolio-data transparency

This memo has not seen the draft template itself.

## 2. What TRACN is (do not collapse it into Visible or Dealum)

TRACN is a profile with private rooms over a public map. A room has a face (the typed questions), a cut-off, an owner, and memory on the profile shelf. Mode 1 certifies a claim against pinned bytes. Mode 2 is pure local compute. Mode 3 is generation, which is always labeled GENERATED and is never a fact. The APPENDIX parity check compares a room with the baseline apps (it is not PCVC Mode 4). Update is the seventh room. It reads two earlier artifacts by hash:

- the last sealed update packet (Q2)
- the VDR deal artifact, the investor's sealed diligence packet

Its output is a sealed packet that the next period's room will read as memory.

## 3. Rename the slippery terms before they ship

| Spoken phrase (incumbent) | Product object (TRACN) | Must NOT be treated as | Why |
|---|---|---|---|
| Update (an email) | Update packet (sealed, content-hashed JSON, CSV and PDF) + one view per reader | a message body anyone may edit | The bytes are the artifact. An email is only one rendering of it. |
| Metric / KPI field | kpi node (kpiRole + period + source) with `lockId` | a cell a person types | The source is part of the identity. A ledger figure and a sealed figure are two nodes. |
| "Confirm or correct" pre-fill | memory recall + CONTRADICTS; a correction of this period is a superseding version | an overwrite of last period | Last period's figure is never overwritten. |
| Request / reminder | room cadence (monthly or quarterly) + cut-off | a success metric | The cut-off is the only clock, and late evidence is refused. |
| AI-extracted KPI | not allowed; KPIs come only from pinned exports through Mode 2 and Mode 1 | a proposal that becomes a figure on accept | Here a helper has no number field. |
| Highlights / lowlights | narrative node: Draft, GENERATED, filtered by `numerals.scan` | a source of figures | Prose may only quote certified displays. |
| Requests (asks) | typed ask with a lifecycle (open → in_progress → fulfilled / withdrawn, or carried) | a figure or a commitment | Carried asks name the period they came from. |
| Investor portal | reader view (`investor.<holder>`, `lp.<fund>`, observer) from `visibility.catalog.csv` | a shared folder or a share toggle | Visibility is derived from role × section, and each view is a proven subset. |
| Fair value / mark | `reportedValue` on the LP roll-up: typed by the GP, or Absence `not_marked` | something the app derives | The app never derives a mark. |

## 4. Separate systems (they merge; they do not become one blob)

| System | Owns | Does not own |
|---|---|---|
| Owner exports (bank, billing, GL, HRIS, CRM) | the figure of record, pinned by sha256 (`inputs/feeds.json`) | any interpretation (definitions are owner notes) |
| The founder's draft | the figures the founder intends to send (statement nodes, Draft) | trust: it is checked, never trusted |
| Memory (sealed prior update, VDR artifact) | what was sealed before, by content hash | the current period; it is read-only |
| Mode 2 KPI circuits (`opgrok-concept-update-kpi`) | derivation at either cadence; the stated, prior and VDR checks | any verdict (Mode 1 certifies) |
| Mode 1 (`bin-concept-update`) | certificates, trust projection, cross-check, gate, packet, views, supersession | figures (it never invents one) |
| Owner notes | acknowledgements, restatement acks, supersession, locks, asks, answers, milestones, Absences | KPI values |
| Helper (PCVC-tagged) | public pointers and prose drafts, Draft only | numbers, Saved, any owner-only write |
| Reader views and LP roll-up | the projection of the sealed packet for one reader | any value not in the packet |

They merge in the room graph (`out/graph.json`: 55 nodes, 82 edges). None of them can write into another.

## 5. Stages

Every figure is from the canonical build (`out/packet/`) unless the row names another scenario.

| # | Stage | Before | Event | After | Incumbent lesson | TRACN fence |
|---|---|---|---|---|---|---|
| 0 | Open (or onboard) | a sealed VDR artifact, or last period's sealed packet | bind company, period, cadence, cut-off, audience; or `onboard --vdr` | Unbound → Filling; memory recalled by hash; holders as Draft prefill | Visible pre-fills from last period | prefill is Draft until certified; only two legal starts |
| 1 | Pin exports | files on the founder's disk | each file gets a sha256 and an `observedOn` date | pinned feeds | Visible imports spreadsheets | a file dated after the cut-off is refused (c82) |
| 2 | Re-derive KPIs (Mode 2) | pinned rows | 7 circuits: MRR $163,400, ARR $1,960,800, revenue $479,400, growth 15.2% QoQ, cash $4,802,900, burn $303,033 (T3M), runway 15.8 months, headcount 22 | derived rows naming their envelope | Visible's KPI library | integer math; a missing month is `missing`, never interpolated |
| 3 | Certify (Mode 1) | 83 claims | each checked against pinned bytes | 81 certified; 1 refuted (stated runway 18.0 vs 15.8); 1 inconclusive (customers) | "confirm" is a click | a refuted figure is a CONTRADICTS pair, not a correction |
| 4 | Cross-check | graph with `p.value` on 20 nodes | each compared with its lock claim's certified value | 20 of 20 match | dashboards cache values | a mismatch stops the room (`smoke drift`) |
| 5 | Restatement against memory | sealed Q2 packet | Q2 cash $5,762,000 vs ledger $5,712,000 (−$50,000); Q2 runway 20.8 vs 20.6 | two CONTRADICTS edges | "correct" overwrites | RESTATE_SILENT is forbidden |
| 6 | Against the VDR | sealed VDR artifact | VDR ARR $1,560,000 vs ledger $1,488,000 (−$72,000) | one CONTRADICTS edge | Dealum keeps the round separate | the investor sees the gap, not a silent revision |
| 7 | Acknowledge | 4 open contradictions | the full owner acknowledges each | 4 kept, `averaged: false` | — | AVERAGE is forbidden; only `full_owner` (`smoke forged`) |
| 8 | Type the gaps | unresolved slots | customers Needs evidence; NRR Absence `not_tracked` | complete answers, not zeros | blanks look like zeros | an Absence has a code |
| 9 | Questions | an investor's question about a node in their view | answered once, quoted, remembered | 2 answered, 1 open (visible only to its asker) | Q&A in email threads | never public |
| 10 | Asks and milestones | asks from last period | intro carried from Q2; hire open; help in progress | lifecycle checked (c57) | asks repeat without history | `carriedFrom` must be the last sealed period |
| 11 | Narrative (helper, last) | Saved displays | 10 sentences drafted (replay) | 7 kept, 3 rejected by numerals.scan | AI-written highlights | the helper has no number field |
| 12 | Compile or STOP | the 8-term gate | compile | sealed (17/17), or `STOP.json` (`unacked` 4 blockers, `gap` 3) | send anyway | nothing is sent from a stopped room |
| 13 | Views and LP roll-up | the sealed packet | 7 views; the fund's roll-up row: invested $1,500,000, 8.5% FD, instrument, all certified; GP mark Absence | each reader gets theirs | one PDF for everyone | each view is a subset; other holders hidden |
| 14 | Correction (`scenarios/restated`) | sealed v1 overstating cash by $45,000 | supersede: pin v1 sha256, reason; restatements cash −$45,000, runway −0.1; ack ×2 | sealed v2; v1 superseded, still readable | silent edit | both versions stay on the record |
| 15 | Next period | sealed packet | recalled as "last sealed update" by hash | a new room | — | memory is read-only |

## 6. Windows and exits

Windows on one Current Context: the **founder room** (the full graph), the **reader views** (investor per holder, LP per fund, observer), and the **profile shelf** (memory).

| Exit | Command | Writes | Does not write |
|---|---|---|---|
| Seal | `compile` (gate true) + commit | packet JSON/CSV/PDF, views, LP roll-up, pack + certificate (`generatedSavedWrites` 0) | the public map; any earlier packet |
| STOP | `compile` (gate false) | `STOP.json` with every blocker | any packet, view or pack; nothing is sent |
| Supersede | `supersede` (full owner) | a new version room pinning the old bytes | the old packet (it stays sealed and readable) |

Nothing exits to the public map.

## 7. Type A Questions vs Type B slots

- **Type B slots** are the 28 face questions (17 required), backed by 41 probes. They close the packet schema from the room's own evidence.
- **Type A Questions** are in-room investor Questions about a node already on the canvas. They are never public, and they are answered once and remembered. Asking again does not force data public.

**Overlay.** A Type B slot can be *promoted* into a Type A question when an investor asks about it: slot → promote → Type A question (names the node and the asker) → owner answer (quoted verbatim, c76) → remembered for later periods. A promoted question never changes the slot's trust; it only adds an answer.

| Module (slot family) | Slots | Count | FAQ class | Default helper (PCVC-tagged) |
|---|---|---|---|---|
| 01_company | 01_company | 1 (1 required) | identity (who) | never |
| 02_period | 02_period | 1 (1 required) | binding (when) | never |
| 03_cadence | 03_cadence | 1 (1 required) | binding (how often) | never |
| 04_cutoff | 04_cutoff | 1 (1 required) | binding (clock) | never |
| 05_audience | 05_audience | 1 (1 required) | binding (to whom) | never |
| 06_kpi_core | 06_mrr, 07_arr, 08_revenue, 09_growth | 4 (3 required) | figure (how much) | never |
| 07_cash | 10_cash, 11_burn, 12_runway, 13_rollforward | 4 (4 required) | figure (how long) | never |
| 08_team | 14_headcount, 15_customers, 16_nrr | 3 (1 required) | figure (how many) | never |
| 09_reconcile | 17_prior, 18_vdr, 19_conflicts | 3 (3 required) | change (what moved since) | never |
| 10_story | 20_milestones, 24_narrative, 25_narrative | 3 (0 required) | narrative (why) | never, pcvc_generative |
| 11_asks | 21_asks, 22_asks, 23_asks | 3 (0 required) | request (what you need) | never |
| 12_questions | 26_questions | 1 (0 required) | investor question (asked) | never |
| 13_lp | 27_lp | 1 (0 required) | portfolio row (for the fund) | never |
| 14_sources | 28_sources | 1 (1 required) | provenance (from where) | never |

Generated from `schemas/slots.catalog.csv` (`module`, `default_pcvc`). Only the story family (highlights, lowlights) defaults to the generative helper; every figure family is `never`.

## 8. Incumbent fields → packet schema

| Visible / Dealum / ILPA field | Packet field (`update-packet.schema.json`) | Source in this room |
|---|---|---|
| MRR / ARR (Visible), ARR (ILPA company-reported) | `kpis[mrr]`, `kpis[arr]` | Mode 2 roll-up over billing; ARR = 12 × MRR |
| Revenue (Visible; ILPA quarterly revenue) | `kpis[revenue]` | GL, summed for the quarter |
| Growth | `kpis[growth]` | Mode 2, in tenths of a percent; Absence `no_prior_period` when there is no prior period |
| Cash balance (Visible; ILPA balance sheet) | `kpis[cash]` | Bank closing balance, with the roll-forward residual printed |
| Burn | `kpis[burn]` with `definitions.burn` | Net outflow, T3M mean |
| Runway | `kpis[runway]` | Cash ÷ burn, floored to a tenth; DefaultAlive is typed |
| Headcount / customers | `kpis[headcount]`, `kpis[customers]` | HRIS / CRM; customers is Needs evidence here |
| NRR | `kpis[nrr]` | Absence `not_tracked` |
| Highlights / lowlights | `narrative` | Draft, GENERATED, `numerals.scan` |
| Requests / asks | `asks[]` | Typed |
| "Confirm or correct" | `comparatives[]`, `conflicts[]` | Memory plus CONTRADICTS |
| SOI cost / ownership (ILPA) | `lp-rollup.fields[investedCapital, ownershipFd, instrument]` | The VDR deal artifact |
| Fair value (ILPA) | `lp-rollup.fields[reportedValue]` | GP-typed, or Absence `not_marked` |
| On / above / below plan | `lp-rollup.fields[companyAssessment]` | Absence `not_assessed` |

`schemas/kpi.catalog.json` holds the full row-by-row mapping, with formula, circuit, constraint, checks, absence codes and analogs.

## 9. Technical path by system

- **Browser (Vue, API-only).** It renders the face, the canvas and memory. It holds no key and no authority and computes no KPI.
- **Gateway methods** (`../openapi.yaml`, `update.*`, 26 operations with idempotency and expectedCcv). Onboard, open, intake, lock, derive, route, answer, conflicts and acknowledge, questions, asks, helper, compile, supersede, history, views, lp_rollup, commit, verify and trace.
- **Hidden logic.** The `opgrok-concept-update-kpi` circuits, `numerals.scan`, the gate and compile, served from the binary or a package.
- **Light server.** Private memory only (`memory.read`, `memory.write`).
- **Helper (PCVC-tagged).** Lookup for FX, public milestones and benchmarks, plus prose drafts. Each has `saved_writes` 0 and a planned deterministic replacement (`../schemas/PROBES-AND-PCVC.md`).

## 10. Canonical packet JSON (logical shape)

```json
{
  "kind": "tracn.update.packet",
  "appId": "tracn.update",
  "roomId": "update.ferrow.2026-Q3",
  "period": "2026-Q3",
  "cadence": "quarterly",
  "cutoff": "2026-10-02",
  "audience": "investors_of_record",
  "status": "sealed | stopped",
  "contentHash": "sha256:...",
  "kpis": [{"kpiRole": "runway", "value": "15.8", "unit": "months", "display": "15.8 months",
            "trustState": "Saved", "certificates": ["cert-..."], "derivedFrom": "...", "absenceCode": null}],
  "conflicts": [{"edge": "e.c.st.runway", "kind": "stated_vs_computed",
                 "reported": {"display": "18.0 months"}, "ledger": {"display": "15.8 months"},
                 "deltaDisplay": "-2.2 months", "averaged": false, "acknowledged": true}],
  "comparatives": [], "gaps": [], "asks": [], "questions": [], "milestones": [],
  "narrative": {"sentences": [], "rejected": []},
  "readiness": {"required": 17, "requiredResolved": 17, "gate": "passed", "blockers": []},
  "pcvcSavedWrites": 0
}
```

This shape is illustrative. The normative schema is `../schemas/update-packet.schema.json`, and `out/packet/update-packet.json` validates against it.

## 11. What to implement next

1. Live Mode 1 feeds for bank, billing and accounting exports. Each one is a pin, not a new trust path.
2. Replace the prose helper with a Mode 2 template (one sentence per Saved KPI and per CONTRADICTS edge), which also makes monthly prose cite the right period (SEARCH-MATRIX U05).
3. Pin the FX reference and benchmark tables as datasets, so the three lookup helper (PCVC-tagged) points become deterministic.
4. Serve the reader views per authenticated session (U01, U02) and notify readers when a version is superseded (U07).
5. Map the final ILPA Portfolio Company Template (due January 2027) into `kpi.catalog.json` once it is published.

Done since the first draft of this memo: the monthly cadence (`smoke monthly`), the compile cross-check (`smoke drift`), charts in the PDF, supersession with restatements (`smoke restated`), reader views and three holders, the ask lifecycle, onboarding from the VDR artifact, and owner-only permissions (`smoke forged`).

## 12. What TRACN should not copy

- **AI extraction straight into editable KPI cells.** Extraction is a proposal, and the figure comes from the pinned export.
- **"Confirm or correct" that overwrites last period.** Restatement is an edge.
- **A lead investor entering figures on the company's behalf as if they were the company's.** In TRACN that would be a statement with its own author, not the company's figure.
- **Averaging or "blending" two sources** of the same KPI.
- **A reminder count as a success metric.** The cut-off and the STOP record make the missing piece explicit.
- **Benchmarks in the FACTS section.**
- **Deriving a fair value from the KPIs.**

## 13. Solidity checklist

- [x] Every FACTS line names a certified claim (`out/letter.pdf`, `out/graph.json` lineup)
- [x] Both figures print on every CONTRADICTS edge, `averaged: false`
- [x] Sealed memory never edited; RESTATE_SILENT refused (fixture `restate-silent`)
- [x] A helper writes no number; `pcvcSavedWrites` 0; `generatedSavedWrites` 0
- [x] Late evidence refused at the cut-off (fixture `after-cutoff`)
- [x] STOP names the blockers (smoke: `unacked`, `gap`)
- [x] Same inputs give the same bytes (smoke: `deterministic: true`)
- [x] The ten S0 circuits PASS on Update's own definition
- [x] Monthly cadence exercised (`smoke monthly`)
- [x] Every canvas value equals its certificate (`smoke drift` stops)
- [x] A correction is a superseding version with printed restatements (`smoke restated`)
- [x] Each reader sees only their own holding (`views::is_subset`, `views` tests)
- [x] Only the full owner acknowledges, restates, supersedes or locks (`smoke forged`)
- [x] The PDF charts end at the certified KPI (`chart:` check)
- [ ] Live feeds (not built)
- [ ] Authenticated views (views are files here)
- [ ] Final ILPA template mapping (template not final)

## 14. One-sentence product claim (internal)

An Update packet is the founder's own ledger, re-derived and certified, set beside last period's sealed figures and the investor's diligence packet, with every disagreement kept and acknowledged rather than averaged or edited, and sealed only when nothing required is missing.

## Sources

Read on 3–4 October 2026. Descriptions are paraphrased.

- Visible, "Investor Updates FAQ": https://visible.vc/blog/investor-updates-faq/
- Visible, Requests: https://visible.vc/requests/
- Visible, "LP reporting": https://visible.vc/blog/lp-reporting/
- Visible, "Sending your first update using Visible": https://visible.vc/blog/sending-first-update-using-visible/
- Visible, Investor Updates: https://visible.vc/investor-updates/
- Visible, "Portfolio data collection tips": https://visible.vc/blog/portfolio-data-collection-tips-from-visible-vc/
- Visible, Monitor and Reporting: https://visible.vc/monitor/ and https://visible.vc/reporting/
- Dealum Help Center: company reporting data in portfolio; monthly reports and investor updates from companies; import company updates by upload and email; portfolio overview (Investor Plus); investor updates in portfolio (help.dealum.com)
- ILPA, Portfolio Company Metrics Template: https://ilpa.org/resources-tools/resource-library/portfolio-company-metrics-template/
- ILPA, Reporting Template v2.0 and Quarterly Reporting Standards v1.1 (ilpa.org)
- Nine-67, report on the ILPA draft updated Portfolio Company Template (24 September 2026)
