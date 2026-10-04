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

TRACN is a profile with private rooms over a public map. A room has a face (the typed questions), a cut-off, an owner, and memory on the profile shelf. Mode 1 certifies a claim against pinned bytes. Mode 2 is pure local compute. Mode 3 is generation, which is always labeled GENERATED and is never a fact. Mode 4 checks that a room is ready. Update is the seventh room. It reads two earlier artifacts by hash:

- the last sealed update packet (Q2)
- the VDR deal artifact, the investor's sealed diligence packet

Its output is a sealed packet that the next period's room will read as memory.

## 3. Rename the slippery terms before they ship

| Incumbent term | TRACN term | Why |
|---|---|---|
| Update (an email) | Update packet (sealed, content-hashed JSON, CSV and PDF) | The bytes are the artifact. An email is only one rendering of it. |
| Metric / KPI field | kpi node (kpiRole + period + source) with `lockId` | The source is part of the identity. A ledger figure and a sealed figure are two nodes. |
| "Confirm or correct" pre-fill | Memory recall plus CONTRADICTS on restatement | Last period's figure is never overwritten. A correction is an edge with a delta. |
| Request / reminder | Room cadence plus cut-off | The cut-off is the only clock, and late evidence is refused. |
| AI-extracted KPI | Not allowed. KPIs come only from pinned exports through Mode 2 and Mode 1 | An extraction is a proposal. Here a helper has no number field. |
| Highlights / lowlights | Narrative node: Draft, GENERATED, filtered by `numerals.scan` | Prose may only quote certified displays. |
| Requests (asks) | Typed ask: intro, hire or help | It is never a figure. |
| Fair value / mark | `reportedValue` on the LP roll-up: typed by the GP, or Absence `not_marked` | The app never derives a mark. |

## 4. Separate systems (they merge; they do not become one blob)

1. **Owner exports.** Bank, billing, GL, HRIS and CRM files, pinned by sha256 (`inputs/feeds.json`).
2. **The founder's draft.** The figures the founder intends to send. They are Draft statements, checked and never trusted.
3. **Memory.** The sealed Q2 packet and the VDR deal artifact. They are read-only and recalled by content hash.
4. **Mode 2 KPI circuits.** Burn, roll-up, roll-forward, growth, runway, and the stated, prior and VDR checks (crate `opgrok-concept-update-kpi`).
5. **Owner notes.** Acknowledgements, asks, Question answers, milestones and typed Absences.
6. **Helper (pcvc).** Public pointers and prose drafts. Draft only.
7. **LP roll-up.** The investor-side projection of certified nodes.

They merge in the room graph (`out/graph.json`: 53 nodes, 80 edges). None of them can write into another.

## 5. Stages

### Stage 0: Open the room for one period
Company, period, cadence, cut-off and audience. Memory is recalled by hash. Compile is closed.

### Stage 1: Pin the owner's exports
Each file gets a sha256 and an `observedOn` date. A file dated after the cut-off is refused (claim c82, fixture `after-cutoff`).

### Stage 2: Re-derive every KPI (Mode 2)
The circuits compute MRR $163,400, ARR $1,960,800 (12 × MRR, one definition), revenue $479,400, growth 15.2% QoQ, cash $4,802,900, monthly burn $303,033 (T3M), runway 15.8 months and headcount 22. Each row names its envelope.

### Stage 3: Certify the founder's draft (Mode 1)
Each draft figure is a claim against the pinned bytes:

- 74 certified
- 1 refuted: the stated runway of 18.0 against the ledger's 15.8
- 1 inconclusive: customers, because the ledger has no row for it

### Stage 4: Restatement against memory
Two sealed Q2 figures disagree with the ledger:

- Q2 cash: sealed $5,762,000, ledger $5,712,000 (−$50,000)
- Q2 runway: 20.8 vs 20.6 months

Both become CONTRADICTS edges. The sealed packet is not edited (RESTATE_SILENT is forbidden).

### Stage 5: Update against the VDR deal artifact
The investor's diligence packet said ARR $1,560,000 for Q1. The ledger derives $1,488,000 (−$72,000). The room keeps the edge, so the investor sees the gap rather than a silent revision.

### Stage 6: Acknowledge, do not average
The owner acknowledges each kept contradiction. Both figures print. AVERAGE is a forbidden verb, and `averaged: false` is on every edge.

### Stage 7: Type the gaps
Customers is Needs evidence and blocks its slot. NRR is Absence `not_tracked`. These are complete answers, not zeros.

### Stage 8: In-room Questions
An investor asks about a node already on the canvas. The answer is given once and remembered with its quote and source hash. In this build 2 Questions are answered and 1 is open.

### Stage 9: Asks and milestones
Asks are typed (intro, hire, help), and milestones are dated inside the period. A public pointer for a milestone is a Draft.

### Stage 10: Narrative (helper, last)
The prose draft is a GENERATED prediction. `numerals.scan` keeps 7 sentences whose every numeral is a certified display and rejects 3.

### Stage 11: Compile or STOP
- 17 of 17 required slots resolved and every contradiction acknowledged: the packet is sealed.
- Otherwise `STOP.json` names the blockers. The smoke scenarios show both outcomes: *unacked* stops with 4 blockers, and *gap* stops with 3 (cash, runway, roll-forward).

### Stage 12: LP roll-up and the next period
The roll-up carries the following from VDR memory, all certified:

- invested capital $1,500,000
- FD ownership 8.5%
- the instrument

It also carries this period's certified KPIs. The GP mark, the plan assessment and TTM revenue are typed Absences. The sealed packet becomes the next room's "last sealed update".

## 6. Windows and exits

There are three windows on one Current Context:

- the **founder room**, which is the full graph
- the **investor view**, which is the packet, the in-room Questions and the LP roll-up
- the **profile shelf**, which is memory

There are two exits:

- **Commit.** A sealed pack with a certificate and `generatedSavedWrites` 0.
- **STOP.** A record of the blockers. The room stays open and nothing is sent.

Nothing exits to the public map.

## 7. Type A Questions vs Type B slots

- **Type B slots** are the 28 face questions (17 required), backed by 40 probes. They close the packet schema from the room's own evidence.
- **Type A Questions** are in-room investor Questions about a node already on the canvas. They are never public, and they are answered once and remembered. Asking again does not force data public.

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
- **Gateway methods** (`../openapi.yaml`, `update.*`). Open, intake, derive, route, answer, conflicts and acknowledge, question, ask, helper, compile, lp_rollup, commit, verify and trace.
- **Hidden logic.** The `opgrok-concept-update-kpi` circuits, `numerals.scan`, the gate and compile, served from the binary or a package.
- **Light server.** Private memory only (`memory.read`, `memory.write`).
- **pcvc.** Lookup for FX, public milestones and benchmarks, plus prose drafts. Each has `saved_writes` 0 and a planned deterministic replacement (`../schemas/PROBES-AND-PCVC.md`).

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
2. Replace the prose helper with a Mode 2 template (one sentence per Saved KPI and per CONTRADICTS edge).
3. Pin the FX reference and benchmark tables as datasets, so the three lookup pcvc points become deterministic.
4. A monthly-cadence scenario. Today only quarterly is exercised.
5. Map the final ILPA Portfolio Company Template (due January 2027) into `kpi.catalog.json` once it is published.
6. A compile cross-check that the ERD `p.value` equals the certified value.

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
- [ ] Live feeds (not built)
- [ ] Monthly cadence exercised (not built)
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
