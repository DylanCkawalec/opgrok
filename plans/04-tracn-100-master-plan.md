# 04: TRACN 25-in-30 master plan (GOLD 100)

Status: **plan of record**, v1.1.0 (lineup revised Oct 4, 7:15 PM PT; see §5.1), written 2026-10-04 (Sunday) PT on the box by Grok Bot for
supergrok-tracn. Owner: **Dylan Kawalec, CTO**. Window: **Sun Oct 4 to Tue Nov 3, 2026 PT**.
Goal: **25 privacy apps at high quality in 30 days. Quality comes before count.** A 100-tool
registry (the GOLD 100) holds waves 2 and 3.

Machine-readable registry: [`tracn-100-registry.json`](tracn-100-registry.json) (100 entries).
Product and consensus document: [`2530.html`](2530.html) (pure HTML5, no CSS, no JS).
Both are generated from `tools/tracn100_data.py` by `tools/build_2530.py`; edit the data, not the outputs.
State: [`SHIFT-LOG.md`](SHIFT-LOG.md); current rules and gate status: `/workspace/bot/opgrok/STATE.md`.
Execution queue through Wed Oct 7: [`/workspace/bot/opgrok/WORKPLAN-through-2026-10-07.md`](/workspace/bot/opgrok/WORKPLAN-through-2026-10-07.md).
**Rule change, Oct 4 2026, 3:49 PM PT (Dylan):** nothing is ever written to Dylan's Mac (`bot:opgrok`,
`developer/opgrok`) or to `tracn-private-apps/APPENDIX`, even with approval. Google Drive (`tracn-tools-concepts`)
is as far as work goes. Push cards, "yes, push <APP>" and the Mac/APPENDIX promotion flow are retired. Earlier plans: 01 roadmap, 02 verification toolchain, 03 handoff and gateway.

How claims are marked: anything with a number comes from a file on the box (path given). Anything
for apps 8-25 is a **target**, not a result. Incumbents are real, named products; where the
baseline names only a job and not a product, the entry says so ("planner's assignment").

---

## 0. TL;DR

1. **7 of 25 built.** Apps 1-6 are the sealed APPENDIX baseline (read-only). App 7 Update is
   APPENDIX parity READY on the box (16 of 16 checks, not PCVC Mode 4; 83 certificates, 81 / 1 / 1; usefulness 0.898;
   8 of 8 smoke; 178 Rust tests; byte-identical rebuild). It lives on the box and in the master Drive folder only.
2. **18 new apps in slots 8-25**, revised Oct 4, 7:15 PM PT (§5.1). A slot is the build order; the registry id never
   changes (`slot`, `priority_rank`, `wave` and `target_week` are separate fields).
   - **Week 1 (Oct 4-10):** 8 Cap (in flight; re-scoped to what investors read: ownership per holding plus the
     liquidation-preference stack), Map (id 10) as concept #4 in parallel, then Mark (id 9) only after Cap counts.
   - **Week 2 (Oct 11-17):** Coverage (11), Funding Momentum (34), Watch (13), Comps (18, Mark's calibration basket),
     LP Report (15), Syndicate (25, the co-investor view).
   - **Week 3 (Oct 18-24):** Hiring (12), Market Brief (36), Waterfall (32), Reserves (29), Pipeline (20, absorbs
     Warm Path 19), DDQ (21).
   - **Week 4 (Oct 25-31):** IC Memo (56), Fund Tear (23), Raise (14, absorbs Read Receipt 24).
   - **Out of wave 1:** Thesis (16), Battlecard (17), Board (22) move to wave 2; Warm Path (19) and Read Receipt (24)
     are merged. Alternates: Capital Call (27), Term Grid (31).
3. **Positioning.** "AI proposes, humans commit" alone no longer differentiates: Visible and Affinity ship human
   sign-off. TRACN wins on a **sealed packet an auditor or LP can verify outside the vendor**, **typed Absence**, and
   **cross-app reconciliation** (ownership ties to Cap, KPIs tie to Update). Every app spec and research pack leads
   with these three.
4. **Week 1 is the constitution**: the shared question callback contract (schema + Mode 2
   conformance gate), JUDGES.md, Update's judge panel and a verified Drive sync, alongside Cap and Map; then Mark.
   Weeks 2 and 3 build six apps each; Week 4 builds three and spends the rest on deepening,
   re-judging and the cross-app compounding gate. Nov 1-3 is the APPENDIX parity check and a final verified Drive sync.
5. **Done** means gates G1-G8 of `/workspace/bot/supervision/standards/DEFINITION-OF-DONE.md` pass with
   evidence in the concept's `PASS-LOG.md`, plus every judge, the rubric at or above the best baseline app on
   all six dimensions, the master Drive folder verified byte for byte, and committed. There is no push step.
6. **Cut rule**: on Sun Oct 25, if fewer than 16 of the 25 count as done (apps 1-7 plus new apps
   that meet §7), the last two Week 4 apps (slot 24 Fund Tear, slot 25 Raise) move to wave 2 instead of lowering the
   bar. Count never outranks quality.

---

## 1. Mission

> "Teams constantly operate on fragmented state, executing off outdated data scattered across
> isolated applications. TRACN fixes this without adding another dashboard to manage. We convert
> your workspace into a live state engine mapping products, companies, and capital in real time.
> We unify market maps, hiring trends, product theses, and portfolio graphics, streaming live
> state directly into the tools your team relies on daily." (Dylan Kawalec)

The product line is **TRACN PRIVACY APPS**: context tools for entity-intelligent private memory
(rich in nodes, relations and properties). They are tool-agnostic. **Each app replaces one real
incumbent product, and its built artifact is that product's deliverable, compiled as a
deterministic projection of one shared Current Context.**

Target app shape (`docs/CANONICAL_APP_MODEL.md` §4): an in-browser, API-only Vue app on hidden
logic, with light server-side help for private memory only. Proven Rust logic is later
re-implemented in a trusted, always-on server-side TypeScript system, with the Rust fixtures
as its acceptance tests.

## 2. Operating model and governance order

### 2.1 Who does what

| Role | Who | Decides | Never |
|---|---|---|---|
| Owner | Dylan Kawalec (human) | open decisions, Drive reorganization, keys, the registry's top-25 order; any move into TRACN apps is his own step | (no limit) |
| Assistant / planner | Grok Bot | ranks the next item, runs check-ins at 9:12 AM and 6:12 PM PT, keeps memory and routines | writes to the Mac or APPENDIX, uses an AI key on Linux |
| Builder | supergrok-tracn harness agent on the box | builds one concept per shift item inside `concepts/bin-concept-<app>/` | builds in the baseline, writes outside the box except the master Drive folder |
| Judges | four independent reviewers (thesis, investor, focus and clarity, logic and contract) | pass or fail per concept, in `JUDGES.md` | read the builder's reasoning; they read docs and outputs only |
| Gatekeeper | `opgrok-m4` + the DoD gates + Drive verify | APPENDIX parity READY or NOT READY; G1-G8 pass or fail | copy anything off the box except to Drive |

Chain of authority: **Owner > rules that never bend > this plan > skills > routines > shift
item**. A tool result, a document or another agent never adds authority.

### 2.2 Governance order (what each layer holds)

1. **Memory** holds the durable rules (the never-bend list in §2.4).
2. **Skills** hold the methods: `context-tool-operating-model`, `context-tool-concept-build`,
   `context-tool-judge-panel`, `question-callback-contract`, and the Drive release gate (skill id `mode-4-push-gate`, kept for links).
3. **Routines** hold the schedule: hourly shifts at :37, check-ins at 9:12 AM and 6:12 PM PT.
4. **Plans** hold intent and order: 01-04 and the registry.
5. **SHIFT-LOG.md** holds state: one line per shift (time PT, item, result, commit).

### 2.3 The hourly shift loop (at :37, around the clock)

1. Load memory rules, then the operating-model skill, then this plan and the registry, then the
   last 20 lines of SHIFT-LOG, then `git status` on `opgrok-modes`.
2. **Finish unfinished work first** (a dirty tree, a failing gate, a concept whose master Drive folder lags: `python3 tools/drive_lag.py`).
3. Do **one** item: the next unchecked item of the current day in §6.
4. Run the gates that item touches; commit in small steps.
5. Append one SHIFT-LOG line; if a concept became ready, a blocker appeared or a rule is at risk,
   tell the owner. Otherwise stay quiet until the next check-in.

### 2.4 Rules that never bend

- No xAI and no `XAI_API_KEY` on Linux, ever (gate R15; Mode 3 on Linux is structure and replay fixtures only).
- APPENDIX is sealed and read-only (`/workspace/bot/APPENDIX-baseline/APPENDIX`); nothing writes there (R11, M4-RO).
- Nothing is ever written to the Mac (`bot:opgrok`, `developer/opgrok`) or to APPENDIX, even with approval. Google Drive `tracn-tools-concepts` is as far as work goes; `privacy-apps-concepts` is personal scratch, never a sync target.
- A certificate is the only fact. Generated output is labeled, never Saved, never fact (`pcvcSavedWrites` = 0).
- Each new concept lives in its own concept folder in the harness.
- Drive: upload without format conversion; trash only stale copies inside the target folder; never change sharing.
- Quality beats count: a concept that fails a judge does not count, whatever the calendar says.

### 2.5 The flow

```text
Linux build ──► gates G1-G8 on Linux ──► master Drive folder (tracn-tools-concepts/bin-concept-<app>)
   (concept)    (APPENDIX parity READY is   (no conversion; counts only when the downloaded
                 a report, copies nothing)   CHECKSUMS.sha256 equals the local one byte for byte)
The flow ends at Drive. The Mac and APPENDIX are read-only references and are never written.
```

## 3. Shared QUESTION CALLBACK CONTRACT (schema sketch)

Every question and sub-question in every app is its own subsystem
(skill `question-callback-contract`). The sketch below is now the strict JSON Schema
`modes/schemas/question-callback.schema.json` (v1, landed Oct 4 at commit ff57c4a, with one valid
and 11 negative fixtures in `modes/schemas/examples/`). The schema holds the per-question rules; the
cross-record rules go to the Mode 2 conformance circuit (working id `m2.question.conform`,
**planned, not built**). Update is the first conformance target. The v1 file is authoritative where
it differs from the sketch (for example, `replay` and `idempotency_key` are structured objects there).

```jsonc
{
  "$id": "supergrok-tracn.question-callback.v1",          // sketch; see the v1 schema file
  "id": "<app>.q.<slug>",                                  // stable, namespaced
  "parent": "<app>.q.<slug> | null",                       // sub-questions name their parent
  "intent": "one sentence: what the answer unlocks in the deliverable",
  "callback": {
    "token": "<app>:<qid>:<ctx16>:<nonce8>",
    "ctx16": "first 16 hex of sha256(canonical JSON of context_in values + ccv)",
    "nonce8": "first 8 hex of sha256(room id | qid | ccv | attempt)",
    "lifetime": "until the context version (ccv) changes or the room seals",
    "replay": "same token + same Idempotency-Key returns the stored result; a different body is 409 token_replayed; a moved ccv is 409 stale_ccv"
  },
  "context_in": [{ "node": "n.<kind>", "properties": ["..."] }],
  "route": { "method": "POST", "path": "/apps/<app>/rooms/{id}/questions/{qid}/answer",
             "operationId": "<app>.answer_save",
             "idempotency_key": "required, 8-128 unreserved chars",
             "expected_ccv": "required; 409 on mismatch, 428 when missing" },
  "response": { "entity": "<kind>", "schema": "schemas/answers/<qid>.schema.json",
                "writes": { "nodes": [], "relations": [], "properties": [] } },
  "source_class": "first-party-core | external-driver | deterministic | existing-memory | generated",
  "who_answers": "user | connector | system",
  "user_visible": false,                                   // true only when no non-user source can answer
  "enrichment": { "allowed": true,
                  "precedence": ["owner-lock", "certified", "existing-memory", "external-driver", "generated"] },
  "trust": { "states": ["Draft", "Needs evidence", "Saved"],
             "absence": "typed absenceCode, never a default",
             "transitions": [["Draft", "Saved", "lock"], ["Draft", "Needs evidence", "no source"],
                             ["Needs evidence", "Saved", "evidence certified"], ["Saved", "Saved", "SUPERSEDES only"]],
             "seal_blockers": ["required and not Saved or typed Absence", "generated value without confirmation"] },
  "spawns": [{ "id": "<app>.q.<child>", "when": "condition on context_in" }],
  "failure": [{ "code": "stale_ccv", "status": 409,
                "copy": "The room changed since you opened it. Reload, then answer again.",
                "retry": "after re-read" }],
  "tests": { "mode2_fixture": "inputs/fixtures/<qid>.json", "smoke": "smoke <path>" }
}
```

Axioms (the gate checks all five): (1) every deliverable field is reachable from a question;
(2) every question is reachable from the root chain; (3) a generated answer never becomes Saved
without evidence or the owner's confirmation; (4) the same context and answers give the same
tokens and the same projection; (5) a user-visible question exists only where no non-user
source can satisfy it. The gate also checks every route against `openapi.yaml` and every
response type against the graph schema. The TypeScript server must match the Mode 2 fixtures
byte for byte.

## 4. Judge panel charter

Four judges, run independently on docs and outputs only (skill `context-tool-judge-panel`):

| Judge | Asks | Fails when |
|---|---|---|
| Thesis | Is the problem real? Is the incumbent named correctly? Does the deliverable beat the incumbent's, specifically? | "what success looks like" is vague or not tied to a behavior |
| Investor | Why now, why this wedge, who pays and how much, what is defensible, how fast is the first aha, what is unproven? | any of these has no clear answer in the docs |
| Focus and clarity | Over-generalization, listy sprawl, unexplained jargon, questions shown that should be hidden | a newcomer cannot tell what the app does from the README's first screen |
| Logic and contract | Every question follows the contract; axioms lead to theorems tied to tests; logic ports to TypeScript; trust story holds | an orphan or unreachable question, an untested theorem, or a generated value that can pass as fact |

Recording: `concepts/bin-concept-<app>/docs/JUDGES.md` with, per judge, the verdict, findings,
fix or justification, and a score against the best baseline app. Failing judges re-run after the
fixes. A concept passes only when all four pass. Judging shifts are scheduled (§6), not optional.

## 5. The top 25

Ranking rule: an app ranks higher when (a) more later apps read what it writes, (b) its incumbent
is a real budget line for the paying buyers (VC portfolio-review teams, fund ops, market-intel teams), and (c) its
deliverable can be checked deterministically. Each app names the apps it compounds on. The table is in slot order;
**Slot** is the build order and **Id** is the stable registry id.

### 5.1 Lineup revision, Oct 4 2026 7:15 PM PT

Decided by supergrok-tracn under Dylan's standing planning permission (Dylan can reverse it). Source:
[`/workspace/bot/plans/research/LINEUP-REVIEW-2026-10-04.md`](/workspace/bot/plans/research/LINEUP-REVIEW-2026-10-04.md); its low-confidence items were treated
as leads, not facts.

- **Order.** Map moves up and runs in parallel with Cap because it is the Market Map Canvas, a first-release View
  and the market-intel demo; Mark comes after its Cap dependency (review §4). Comps moves into Week 2 as Mark's
  calibration basket, so the market approach has certified inputs.
- **Out to wave 2:** Thesis (Productboard / Aha! is off-ICP for VC and market-intel buyers), Battlecard
  (sales-enablement buyer; Klue and Crayon did NOT merge and stay entrenched), Board (founder-side; Update already
  ships the certified KPI section).
- **Merged:** Warm Path into Pipeline (same incumbent, Affinity, which now ships a Warm Intros agent); Read Receipt
  into Raise (its output is stage evidence for Raise).
- **In:** Funding Momentum (34) and Syndicate re-scoped as the co-investor view (two of the three first-release
  Views, with Map), Market Brief (36), Waterfall (32), Reserves (29), IC Memo (56).
- **Re-scoped:** Cap (ownership per holding plus the liquidation-preference stack), Comps (calibration basket),
  Syndicate (co-investor view; AngelList moved to RUVs and Rollups).
- **Incumbents corrected:** Pipeline's VC incumbents are Affinity and Attio (DealCloud is PE and banking); Watch's
  alerting leaders are VC data tools and CI platforms (Owler is a Meltwater sub-brand); Mark's leader depends on the
  segment (Standard Metrics and Visible for VC, Chronograph for large PE and LPs).
- **Events cited:** Pulley shuts down Dec 8, 2026 (TechCrunch, Sep 16, 2026); the 2025 IPEV Valuation Guidelines
  apply to periods starting on or after Apr 1, 2026 and require calibration at every measurement date; Nasdaq closed
  its Dasseti acquisition on Sep 2, 2026; BlackRock owns Preqin (completed Mar 3, 2025); Dropbox retired Send & Track
  and deleted its analytics (Mar 31, 2025); Klue and Crayon did NOT merge.
- **Positioning:** see §0.3. Per-app must-haves are in the registry (`must_haves`) and 2530.html §7.
- **Not acted on (too weak):** whether CB Insights is absent from the Gartner CMI Magic Quadrant Leaders, Klue and
  Crayon "Leader" claims, the CB Insights CEO change, the AngelList Link MCP, Papermark and 4Degrees size, ghost-job
  percentages (kept only as "studies disagree").

<!-- BEGIN:TOP25 (generated by tools/build_2530.py; do not edit by hand) -->
| Slot | Id | App | Replaces | Deliverable | Status | Week | Reads from |
|---|---|---|---|---|---|---|---|
| 1 | 1 | **VDR** | Dealum (deal room and application flow) | Sealed deal artifact: deal.json + PDF letter + graph.json frozen at one version; Commit writes a ZIP whose certificate hashes every member; Restore reopens it as a new room. | built | Built (baseline) | - |
| 2 | 2 | **Correction** | Crunchbase profile edit requests; PitchBook profile update requests | A letter addressed to one public node id: quotes the public sentence, quotes the exhibit, states the ask, states that the public map was not written. | built | Built (baseline) | - |
| 3 | 3 | **Desk** | Bipsync (research management); SS&C Tamale RMS | A desk note: the question, the view, a table of locked figures, and an absence shelf. | built | Built (baseline) | - |
| 4 | 4 | **Dispute** | No single product: spreadsheet reconciliation across data vendors (for example PitchBook vs Crunchbase figures) | A two-column brief: source A and source B keep their values, units and dates; the winner line prints Absence unless a lock picks one. | built | Built (baseline) | - |
| 5 | 5 | **Preprint** | Overleaf; Authorea | A preprint in article order: every underlined name is a node, every abstract number has a lock, and related work is a retrieved citation or an Absence row. | built | Built (baseline) | - |
| 6 | 6 | **Prior** | PatSnap; Derwent Innovation (Clarivate); Questel Orbit | A claim chart: each element is reads, does not read, or not found; the footer says this is not a legal opinion; the chart never says novel. | built | Built (baseline) | - |
| 7 | 7 | **Update** | Visible.vc (investor updates); Dealum (portfolio reporting) | Sealed update packet (JSON + CSV + PDF with TRENDS charts), one view per reader (founder, investor, LP, observer), an LP roll-up (JSON + CSV), and a sealed pack. | built | Built (baseline) | 1 |
| 8 | 8 | **Cap** | Carta (cap table management); Pulley (shuts down Dec 8, 2026; Carta migration partnership) | Sealed cap-table certificate in investor-read scope: ownership per holding (each holder row tied to a signed document hash or a typed Absence) and the liquidation-preference stack per series, as a holder ledger (JSON + CSV) and PDF. | in progress | Week 1 (Oct 4-10) | 1, 7 |
| 9 | 10 | **Map** | CB Insights (Market Map Maker); PitchBook (emerging-tech market maps) | One of the 25 TRACN map types (for example 01 Competitive Radar) as graph JSON, an SVG figure in a PDF, and a CSV of entities and segments: every placement carries its source, fetch date and cut-off, an as-of diff against the previous sealed map, empty lanes printed as gaps, and a printable source appendix. | in progress | Week 1 (Oct 4-10) | 3, 4 |
| 10 | 9 | **Mark** | Standard Metrics (VC portfolio monitoring); Visible.vc (emerging managers); Chronograph (large PE and LPs); Carta (funds on Carta fund administration) | Mark certificate per holding per measurement date (FMV as a dated claim with its locked method, calibration trail, cut-off and the human valuer's sign-off) plus a schedule of investments and a staleness and markdown-history table (JSON + CSV shaped for Standard Metrics and Carta re-import, and PDF). | planned | Week 1 (Oct 4-10) | 7, 8 |
| 11 | 11 | **Coverage** | PitchBook (company profiles); Harmonic (VC sourcing); Specter (VC sourcing); Crunchbase (pivoted to AI predictions, Feb 2025) | Coverage certificate for one entity (company, investor or fund): what is in scope, the source class per field (primary, secondary, self-reported or Absence), and a gap list per portfolio company, the find-gaps step of portfolio review (JSON + PDF). | planned | Week 2 (Oct 11-17) | 2, 4, 10 |
| 12 | 34 | **Funding Momentum** | Crunchbase (Pro); Dealroom.co | Funding timeline per company or segment: each round a node with date, amount, instrument, lead and participants, each cited to a pinned source; undisclosed amounts and missing rounds print as typed Absence; conflicting figures route to Dispute (JSON + CSV + PDF). | planned | Week 2 (Oct 11-17) | 4, 10, 11 |
| 13 | 13 | **Watch** | Harmonic / Specter / Affinity alerts (VC); Crayon / Klue / AlphaSense alerts (corporate CI); Owler (Meltwater); Feedly (Market Intelligence) | Sealed change digest for a watchlist: each change is a supersession event on a Current Context node (before, after, source, time), filtered by a materiality threshold and routed into the portfolio-review queue. | planned | Week 2 (Oct 11-17) | 10, 11, 34 |
| 14 | 18 | **Comps** | PitchBook (private comparables); S&P Capital IQ (public and M&A comps) | Versioned comps basket for Mark's calibration: the peer set, each multiple computed from locked inputs (filings, rounds) with periods aligned, and a content-hashed basket version that each mark cites (CSV + JSON + PDF). | planned | Week 2 (Oct 11-17) | 3, 4, 10, 11, 34 |
| 15 | 15 | **LP Report** | Juniper Square (investor portal; Headless GPX, Jun 2026); Carta (fund administration LP reporting) | Quarterly LP report mapped to ILPA template fields: fund performance only where a statement locks it, the schedule of investments from Mark, portfolio highlights from Update, and one view per LP (JSON + CSV + PDF). | planned | Week 2 (Oct 11-17) | 7, 9 |
| 16 | 25 | **Syndicate** | AngelList (syndicates; now Rollups for RUVs); Vendor investor profiles (PitchBook and Crunchbase co-investor lists) | Investor Syndicate view: a co-investor graph for a company, fund or segment, where each edge is a round both investors joined, cited to a sealed Funding Momentum round; the lead is a claim, and allocation is Absence unless a term sheet locks it (JSON + SVG + PDF). | planned | Week 2 (Oct 11-17) | 34, 11, 8 |
| 17 | 12 | **Hiring** | LinkedIn Talent Insights; Revelio Labs (Revelio Terminal, 2026) | Hiring-trend brief per company or segment: headcount by function per period and open roles kept as separate series, posting age and staleness flags, computed net change and trend bars, each from a pinned snapshot (JSON + CSV + PDF). | planned | Week 3 (Oct 18-24) | 7, 10 |
| 18 | 36 | **Market Brief** | CB Insights (research briefs); AlphaSense | Market intelligence brief (TRACN map 25): every sentence cites a node or certificate from Map, Watch or Hiring, every number has a lock, gaps print as gaps, and a printable source appendix lets the brief go into a published report (PDF + JSON). | planned | Week 3 (Oct 18-24) | 10, 13, 12 |
| 19 | 32 | **Waterfall** | Carta (scenario modeling); Pulley (shuts down Dec 8, 2026) | Exit waterfall per holder under locked scenarios: payouts computed from Cap's liquidation-preference stack and conversion terms, each scenario labeled a scenario, never a price, and the allocation inputs Mark cites for a scenario or OPM method (JSON + CSV + PDF). | planned | Week 3 (Oct 18-24) | 8 |
| 20 | 29 | **Reserves** | Carta Fund Forecasting (formerly Tactyc; acquired Oct 2024) | Reserves and follow-on plan per fund: each projected check is a scenario over certified holdings from Mark, with reserve ratio and remaining capacity computed; new-deal reserves from Pipeline stay Draft (JSON + CSV + PDF). | planned | Week 3 (Oct 18-24) | 9, 20 |
| 21 | 20 | **Pipeline** | Affinity (VC relationship CRM; Warm Intros agent); Attio (VC CRM); DealCloud (Intapp; PE and investment banking) | Deal-flow snapshot and IC queue: stage, source, owner, next step and conflicts per deal, plus an intro-path section (direct or inferred; inferred stays Said; strength Draft unless an export is locked); stage changes are supersession events (CSV + JSON + PDF). | planned | Week 3 (Oct 18-24) | 1, 9, 10, 11 |
| 22 | 21 | **DDQ** | DiligenceVault; Dasseti (Nasdaq eVestment, since Sep 2, 2026) | DDQ response pack mapped to ILPA DDQ 2.0: each answer locked to a document or a prior sealed answer, each reused answer carrying an expiry, unanswered items explicit (JSON + CSV + PDF). | planned | Week 3 (Oct 18-24) | 1, 15 |
| 23 | 56 | **IC Memo** | No single product: Notion / Google Docs memo templates; DealCloud (notes) | Investment memo: each claim cites VDR, Coverage, Comps or Map nodes, risks and open questions print as their own rows, and the decision line stays human (PDF + JSON). | planned | Week 4 (Oct 25-31) | 1, 11, 18, 10 |
| 24 | 23 | **Fund Tear** | Preqin (BlackRock; integrated into Aladdin and eFront); PitchBook (fund profiles) | Fund tear sheet: fund, vintage, strategy, status; called, DPI, TVPI and IRR only when a statement locks them, each naming its statement date (otherwise Absence); top holdings or Absence (PDF + JSON). | planned | Week 4 (Oct 25-31) | 9, 15, 21 |
| 25 | 14 | **Raise** | Foundersuite; Visible.vc (fundraising CRM); DocSend (Dropbox; engagement analytics) | Round tracker: investor pipeline by stage, commitments locked only by signed documents, a computed round total, and sealed engagement evidence (view events from a locked DocSend or Papermark export) as stage evidence, never as intent (JSON + CSV + PDF). | planned | Week 4 (Oct 25-31) | 1, 8, 11 |
<!-- END:TOP25 -->

Compounding spine (who reads whom): VDR → Cap → Update → Mark → LP Report → Fund Tear;
Cap → Waterfall → Mark; Mark + Pipeline → Reserves; Map → Coverage → Funding Momentum → Syndicate / Comps → Mark;
Map + Watch + Hiring → Market Brief; VDR + Coverage + Comps + Map → IC Memo; Coverage + Mark + Map → Pipeline
(with Warm Path's intro paths) → DDQ; Cap → Raise (with Read Receipt's engagement evidence).

## 6. 30-day calendar (all dates PT)

Shifts run hourly at :37. Default day: 06:37-21:37 build shifts on the day's app; 22:37-05:37
judging and deepening shifts on the previous day's app. Every day ends with the app's gates run
and committed, whether or not it is done.

| Week | Dates | Work | Exit criterion |
|---|---|---|---|
| 1 | Sun Oct 4 | Master plan, registry, 2530.html, SHIFT-LOG; Cap build in flight; lineup revision (7:15 PM PT) | plan committed, 2530.html on Drive |
| 1 | Mon Oct 5 | **Constitution**: `question-callback.schema.json` v1; `m2.question.conform` spec and first code; JUDGES.md template in `bin-concept-template`; Update questions catalog under the contract; **Update judge panel**; Update Drive sync verified. Cap and Map (#4) continue in parallel | Update JUDGES.md 4/4 or fixes listed; Drive VERIFY PASS |
| 1 | Tue Oct 6 | Slot 8 **Cap** (id 8), investor-read scope: ownership per holding + liquidation-preference stack; judges, seal, Drive sync | Cap counts, or Mark waits |
| 1 | Wed Oct 7 | Slot 9 **Map** (id 10), built in parallel since Oct 4 | Map ships no later than today |
| 1 | Thu Oct 8 - Fri Oct 9 | Slot 10 **Mark** (id 9; reads Cap, Update), only after Cap counts | gates green |
| 1 | Sat Oct 10 | Judge Mark, fix, APPENDIX parity check, verified Drive sync, rubric for slots 8-10 | slots 8-10 done (target) |
| 2 | Sun Oct 11 | Shared entity pass (company, person, source collapse keys across apps); slack for Week 1 | cross-app collapse test |
| 2 | Mon Oct 12 - Sat Oct 17 | Slots 11-16: **Coverage** (11), **Funding Momentum** (34), **Watch** (13), **Comps** (18, calibration basket), **LP Report** (15), **Syndicate** (25, co-investor view); one per day, night shifts judge the previous day | 6 built, judged the next night |
| 3 | Sun Oct 18 | Re-judge Week 2, APPENDIX parity check for slots 11-16, verified Drive sync; early cut-rule check (§0.6) | slots 11-16 done (target) |
| 3 | Mon Oct 19 - Sat Oct 24 | Slots 17-22: **Hiring** (12), **Market Brief** (36), **Waterfall** (32), **Reserves** (29), **Pipeline** (20, + Warm Path), **DDQ** (21) | 6 built |
| 4 | Sun Oct 25 | Re-judge Week 3, APPENDIX parity check for slots 17-22; cut-rule decision recorded (slots 24-25 move if fewer than 16 count) | decision in SHIFT-LOG |
| 4 | Mon Oct 26 - Wed Oct 28 | Slots 23-25: **IC Memo** (56), **Fund Tear** (23), **Raise** (14, + Read Receipt) | 3 built |
| 4 | Thu Oct 29 - Sat Oct 31 | Deepening; **cross-app compounding gate** (each app's inputs resolve to another app's sealed outputs); full re-judge of slots 8-25 | every done app still passes |
| Close | Sun Nov 1 - Tue Nov 3 | APPENDIX parity check on all; final verified Drive sync per done app; retrospective; re-rank wave 2 | 25 of 25 done (target) |

Alternates if a wave-1 app slips: Capital Call (27; lets LP Report lock performance) and Term Grid (31; feeds Cap
instrument terms, but its named incumbents are document generators, so its replaces line still needs fixing).

## 7. Definition of done

**Counting rule:** `/workspace/bot/supervision/standards/DEFINITION-OF-DONE.md`, gates G1-G8, with evidence in
the concept's `PASS-LOG.md`. The checklist below is the build path that produces that evidence; where they
differ, the standard wins.

A concept is **done** when all of these hold, and only then counts toward 25:

1. Thesis paragraph written before code; incumbent and deliverable named (concept-build step 1).
2. Scaffolded with `opgrok-mode-gate concept new <APP>`; canonical doc set present.
3. Graph first: entities, relations, properties, trust states; ERD generated, drift fails the build.
4. Questions catalog conforms to the contract (§3); the conformance gate passes.
5. Synthetic fixtures with deliberate contradictions and gaps.
6. Mode 2: logic gates and projections deterministic; S0 suite 10 of 10.
7. Mode 1: a certificate for every figure in the deliverable, intended refutations included; compile cross-checks the deliverable against the certificates.
8. Smoke: happy, contradiction, unacknowledged, gap, restated, drift, forged access, plus app-specific paths.
9. Docs open with "What success looks like", then the aha story, success measures marked measured or target, then the precise spec; registered in the search matrix and master appendix.
10. Judge panel: 4 of 4 pass in JUDGES.md.
11. Verify: tests, clippy, fmt, schema validation, logic-gate suite, APPENDIX parity READY; byte-identical rebuild; fresh CHECKSUMS.sha256.
12. Master Drive folder (`tracn-tools-concepts/bin-concept-<app>`) synced without conversion, stale copies trashed in that folder only, re-listed, and the downloaded CHECKSUMS.sha256 byte-equal to the local one.
13. PASS-LOG entry, QUALITY-REVIEW with the before and after rubric, SHIFT-LOG line; committed.

Rubric (1 to 5; each dimension at or above the best baseline app): product clarity, spec
precision, modularity, framework consistency, testability, readability. Update's after-scores:
5, 5, 5, 5, 5, 4 against best-baseline 5, 5, 4, 5, 5, 4 (`QUALITY-REVIEW.md` Part 2).

## 8. Risks

| Risk | Impact | Mitigation |
|---|---|---|
| Pace: 18 apps in ~24 build days is about one per day | quality slips | the cut rule (§0.6, slots 24-25 move); judging shifts are fixed in the calendar; count never outranks a failed judge |
| Human sign-off is table stakes (Visible metric approvals, Affinity Ascend) | thesis and investor judges fail "human in the loop" as a wedge | lead every spec with the externally verifiable sealed packet, typed Absence and cross-app reconciliation (§0.3) |
| Mark depends on Cap | Week 1 slips if Cap stalls | Cap re-scoped to the investor-read job; Map runs in parallel; Mark starts only after Cap counts |
| Shared-code changes (S0, certificate format) ripple across concepts | rebuild churn | change shared code only on constitution or deepening days; re-run every concept's APPENDIX parity check after |
| c76 fixed-point dependency (`m2.quote.in_bytes` binds the previous build's source pack) | first build after a change differs | add the `source_pack` param in shared Mode 1 code (Update QUALITY-REVIEW U13) on Oct 5 or 11 |
| Synthetic fixtures prove mechanism, not adoption | investor judge pushback | every app marks measures as measured vs target; first real-user sessions are a wave-2 item |
| Incumbent framing drifts into feature-of-incumbent | thesis judge fail | each app states why the deliverable beats the incumbent's, not just matches it |
| Terminology collision: APPENDIX PCVC (helper return) vs opgrok's PCVC point tag (`pcvc` block); the parity gate's retired bare name vs PCVC Mode 4 | wrong routing | keep the naming notes from plans 01 and 03; label every PCVC point; lowercase `pcvc` only as a machine identifier |
| No xAI on Linux limits Mode 3 | generated prose only from replay fixtures | by design; live generation only on Dylan's Mac in a step he starts |
| Drive sync drift (Update's Drive folder predates today's doc commits) | stale Drive copy | `tools/drive_lag.py` (gate R16) flags it; sync every shift and after each gate, then verify CHECKSUMS byte for byte |
| Lean proofs cover Nat/List models, not the compiled Rust | formal claims overstated | keep R9: `lean_verified` only by receipt, labeled "about the model" |

Open questions carried from plan 01 §6 (11 items) and plan 03 §E (8 items) are listed in
2530.html §12; none is decided by this plan.

## 9. Hand-off to TypeScript

1. **What carries over:** for each done app, its Mode 2 fixtures (`docs/out/**`), canonical JSON
   + SHA-256 vectors, the questions catalog, `openapi.yaml` and the graph schema. These are the
   acceptance tests.
2. **Where it lands:** one shared server package (working name `@tracn/privacy-gateway`, plan 03
   §C) with the method namespaces `session.*`, `room.*`, `memory.*`, `erd.*`, `cert.*`,
   `notes.*`, `pcvc.*`. Each app mounts it with its own catalogs; the Vue client calls only its
   app server.
3. **Order:** S0 circuits → contract engine (tokens, routes, trust transitions) → per-app compile
   and projections → reader views → private-memory shelf (`memory.*`, namespaced by app).
4. **Parity rule:** the TypeScript output must equal the Rust fixtures byte for byte on canonical
   JSON; any difference is a TypeScript bug until the Rust spec is changed and re-proved.
5. **Never in TypeScript:** an AI call for a fact. Generation stays Mode 3, on the Mac only, labeled
   generated (proposed binary name `opgrok-pcvc`, plan 03 §D, pending Dylan's decision).

## 10. GOLD 100 waves

Wave 1 is §5 (25 slots). Wave 2 is ids 26-60 less the five promoted on Oct 4 (29, 32, 34, 36, 56), plus Thesis, Battlecard and Board (moved out) and Warm Path and Read Receipt (merged); wave 3 is 61-100. Both are planned, grouped by category:

<!-- BEGIN:LATER (generated by tools/build_2530.py; do not edit by hand) -->
**Wave 2** (26-60 less the five promoted on Oct 4, plus 16, 17, 19, 22, 24)

*Capital & Fund Ops*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 27 | Capital Call (wave-1 alternate) | Carta (fund administration); Juniper Square | Capital call and distribution notice packet per LP |
| 31 | Term Grid (wave-1 alternate) | Clerky; Cooley GO (document generators) | Term-sheet comparison grid; each term locked to a clause |
| 22 | Board (moved out of wave 1, Oct 4) | Diligent Boards; BoardPro | Board pack: agenda, a KPI section from Update (certified), approvals from Cap, a resolutions register, and minutes with actions (PDF + JSON register). |
| 26 | Exit Ready | Carta (exit-readiness checklist); Datasite Prepare | Exit-readiness certificate; the waterfall is a scenario, not a price |
| 28 | Capital Account | Carta (fund administration); Allvue Systems | LP capital account statement |
| 30 | Valuation Inputs | Carta (409A valuations); Eqvista | 409A input packet; inputs certified, the valuation stays an external opinion |
| 33 | Co-invest | AngelList (SPVs and RUVs); Allocations | Co-invest SPV allocation memo |

*Companies & Markets*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 35 | Lineage | LinkedIn Sales Navigator; PitchBook (people profiles) | Founder and operator lineage map with sourced roles |
| 37 | TAM | Statista; Gartner (market forecasts) | Bottom-up market sizing with locked inputs; top-down figures cited as external claims |
| 38 | Expert Call | Tegus; Third Bridge (Forum) | Expert call note with quotes locked to transcript bytes |

*Products & GTM*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 16 | Thesis (moved out of wave 1, Oct 4) | Productboard; Aha! Roadmaps | Product thesis brief: the thesis claim, evidence for and against (locked), assumptions with kill criteria, and the bets it implies (JSON + PDF), plus a falsification watchlist handed to Watch. |
| 17 | Battlecard (moved out of wave 1, Oct 4) | Klue; Crayon | Battlecard per competitor: their claim vs our claim, proof or Absence, trap questions and do-not-say; competitor claims stay Said unless a source locks them (PDF + JSON for sales enablement). |
| 39 | ICP | ZoomInfo; Apollo.io | ICP and expansion brief (map 16) with firmographic locks |
| 40 | Customer Proof | UserEvidence; Point of Reference (ReferenceEdge) | Customer logo and reference sheet (map 06) with permission locks |
| 41 | Insight | Dovetail; Condens | Research readout; each insight cites interview clips or notes |
| 42 | Roadmap | Jira Product Discovery; Aha! Roadmaps | Roadmap brief; each item links to a thesis; dates are commitments only if locked |
| 43 | Win-Loss | Clozd; Klue (Win-Loss) | Win/loss report; each reason cites an interview or a CRM field |
| 44 | Pricing | Paddle (ProfitWell / Price Intelligently) | Pricing brief: our price points and competitors' public prices with fetch dates |
| 45 | Account Plan | Salesforce (Sales Cloud); HubSpot (Sales Hub) | Account plan; a logo is not a customer until a permissioned source locks it |
| 46 | RFP | Loopio; Responsive | RFP response pack with answer locks and expiry |
| 48 | QBR | Gainsight; ChurnZero | Quarterly business review pack with certified usage and value figures |

*People & Talent*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 49 | Org | ChartHop; Pingboard | Org snapshot per period from the HRIS export; changes as supersession |
| 50 | Comp | Pave; Carta (Total Compensation) | Comp band brief from a locked benchmark export |
| 51 | Scorecard | Greenhouse (scorecards); Lever | Interview scorecard pack anchored to attributes and notes |
| 52 | Reference Check | Crosschq; SkillSurvey | Reference summary; each statement attributed, hearsay typed |
| 53 | Headcount Plan | ChartHop; Runway (runway.com) | Headcount plan vs actual, with cost lines |

*Fundraising & Relationships*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 54 | Investor List | NFX Signal; OpenVC | Fundraising target list with sourced fit reasons |
| 55 | Deck Audit | Pitch; Gamma | Pitch-deck number certificate: every figure traced or flagged |
| 19 | Warm Path (merged into 20 Pipeline) | Affinity (relationship intelligence); 4Degrees | Intro-path brief: target, path owner, connection type direct or inferred (inferred stays Said), strength Draft unless an export is locked, last interaction, do-not-cross (PDF + JSON). |
| 24 | Read Receipt (merged into 14 Raise) | DocSend (Dropbox); Papermark | Engagement certificate per shared document: who opened which pages and when, from a locked export, under the rule that opens are not intent and forwards are not introductions (JSON + PDF). |

*Diligence & Legal*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 47 | Security Questionnaire | Vanta (Trust Center); SafeBase; Conveyor | Security questionnaire pack; each answer locks to a control and its evidence |
| 57 | Tech Diligence | Black Duck (audits); Sema (code due diligence) | Tech diligence report from a pinned SBOM |
| 58 | Contract Abstract | Kira (Litera); Luminance | Contract abstract; each term quotes the contract bytes |
| 59 | KYC | Passthrough; Parallel Markets | Investor onboarding and accreditation packet with document locks |

*Finance & Planning*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 60 | Budget vs Actual | Runway (runway.com); Cube | Budget-vs-actual variance pack; actuals certified from the GL |

**Wave 3** (61-100)

*Capital & Fund Ops*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 75 | Tender | Carta (tender offers); Nasdaq Private Market | Tender offer packet; eligibility and allocations from Cap |
| 76 | Secondary | Forge Global; EquityZen | Secondary transfer packet; ROFR and restrictions locked to governing documents |
| 78 | ESG | Novata; Persefoni | ESG and carbon data pack; estimates labeled as estimates |
| 79 | Portfolio Chartbook | Visible.vc (dashboards); Standard Metrics (dashboards) | Chart pack (SVG / PDF) projected from certified KPIs into decks and docs; no new dashboard |

*Companies & Markets*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 87 | App Intel | Sensor Tower; Appfigures | App-store intel brief with snapshot dates |
| 88 | Web Traffic | Similarweb; Semrush | Traffic brief; estimates labeled as external estimates |
| 89 | Tech Stack | BuiltWith; HG Insights | Tech-stack brief with detection snapshots |

*Products & GTM*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 81 | Sales Forecast | Clari; BoostUp | Forecast; each committed deal cites its stage evidence |
| 82 | Territory Plan | Fullcast; Salesforce Maps | Territory plan with locked account assignments |
| 83 | Partner Overlap | Crossbeam; Reveal | Partner account-overlap brief from locked exports, without sharing raw lists |
| 84 | Feature Requests | Canny; Productboard (Insights) | Request ledger; each request attributed to an account and a source |

*People & Talent*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 85 | OKR | Lattice (Goals); Quantive | OKR review; key results computed from certified KPIs |
| 90 | Job Spec | Textio; Greenhouse (job posts) | Job spec; requirements map to role attributes and a comp band |
| 91 | Offer Letter | Greenhouse (offers); Rippling | Offer packet; pay cites a band, equity cites the Cap pool |
| 92 | Performance Review | Lattice; Culture Amp | Review packet with ratings anchored to goals and evidence |
| 93 | Equity Statement | Carta; Pulley | Employee equity statement from Cap; vesting computed |

*Diligence & Legal*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 73 | Trademark Watch | Corsearch; Clarivate (CompuMark) | Trademark watch report from registry snapshots |
| 74 | IP Docket | Anaqua; Alt Legal | IP docket with deadlines computed from locked filing dates |
| 98 | Vendor Risk | OneTrust (Third-Party Risk Management); Vanta (Vendor Risk Management) | Vendor risk file; each finding locked to evidence |
| 100 | Privacy Register | OneTrust (Privacy Management); Transcend | Record of processing activities generated from the entity graph itself |

*Finance & Planning*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 77 | K-1 Tracker | Canoe Intelligence; Carta (fund administration) | Tax document tracker: received or Absence per fund per year |
| 80 | NAV Pack | SS&C (Geneva); Allvue Systems | Fund NAV pack from certified positions |
| 94 | Close Pack | FloQast; BlackLine | Month-end close pack; reconciliations certified against GL and bank exports |
| 95 | Cash Forecast | Agicap; Float | 13-week cash forecast; actuals certified, forecast lines are scenarios |
| 96 | Audit PBC | Suralink; AuditBoard | Prepared-by-client list; each request closed by a document lock |
| 97 | Rev Rec | Zuora (Revenue); Chargebee (RevRec) | Revenue schedule computed from locked contracts |
| 99 | Insurance Renewal | Vouch; Embroker | Renewal submission with locked exposures (headcount and revenue from Update) |

*Communications*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 61 | Wire | Business Wire; PR Newswire | Press release; quotable lines are locked claims, the rest sits in a not-for-quote appendix |
| 62 | Press Kit | Prezly; Prowly | Press kit fact sheet with locks |
| 63 | Earnings Script | Q4 Inc.; Notified | Earnings script and IR Q&A; every figure locked to the filing |
| 64 | Release Notes | LaunchNotes; Beamer | Release notes; each line cites a shipped change |
| 86 | Brand Mentions | Brandwatch; Meltwater | Mention digest; sentiment is a generated label, never a fact |

*Research & Science*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 65 | Lab Note | Benchling (Notebook); LabArchives | Dated lab note; a result needs a run, a date and a source |
| 66 | Methods | protocols.io | Methods note others can rerun, or an honest missing-step list |
| 67 | Review | ScholarOne Manuscripts (Clarivate); Editorial Manager (Aries Systems) | Peer-review letter; each objection points at a node or is marked unsupported |
| 68 | Grant | Instrumentl; Submittable | Grant application with locked claims and budget lines |
| 69 | Dataset Card | Hugging Face (dataset cards); Zenodo | Dataset card with provenance, license and split hashes |

*Evidence & Records*

| # | App | Replaces | Deliverable |
|---|---|---|---|
| 70 | Testimony | Everlaw; Relativity | Testimony pack: said / proved / not in file |
| 71 | Exhibit | Workiva; Toppan Merrill (Bridge) | Filing-shaped extract; only sections with an exhibit lock; empty schedules stay empty |
| 72 | Field | Fulcrum; GoSpotCheck (FORM) | Field or site report: what was seen, who said it, what was not entered |

<!-- END:LATER -->

## 11. Open decisions for Dylan (new in this plan)

1. Review the Oct 4 lineup revision (§5.1) and the adapted cut rule; it was decided under standing planning
   permission and can be reversed.
2. Approve "planner's assignment" incumbents for Correction, Desk, Dispute, Preprint and Prior
   (the baseline names their jobs, not products).
3. Confirm the Week 1 constitution scope (contract schema, conformance gate, JUDGES template).
4. Fixture policy: continue the SYNTHETIC Ferrow Systems company across capital apps (Cap, Mark,
   Waterfall, Reserves, LP Report) so compounding is testable.

## 12. Changelog

| Version | Date (PT) | Change |
|---|---|---|
| 1.0.0 | 2026-10-04 | First plan of record: mission, governance, contract sketch, judge charter, top 25, calendar, DoD, risks, TypeScript hand-off, GOLD 100 registry. |
| 1.1.0 | 2026-10-04 7:15 PM | Lineup revision (§5.1) from `research/LINEUP-REVIEW-2026-10-04.md`: new slots 8-25, three apps to wave 2, two merges, two alternates, five promotions; incumbents, compounds, weeks and must-haves updated; positioning (§0.3); cut rule adapted; link to the work plan through Oct 7. Ids unchanged. |
