# Cap certificate packet (TRACN app 8, alias "T03 Cap Certificate")

> The cap table every other app reads. Each row is locked to a signed document, and fully diluted is a computed scenario, never a typed number.

**What it does.** A founder drops in the Carta or Pulley export and the signed documents (charter, SAFEs and notes, option grants, 409A reports, board consents). Cap checks every row against them and seals one packet a founder can hand to any investor, auditor or new vendor. It leads with the two things investors read: **ownership per holding** (fully diluted, dated) and the **liquidation-preference stack**. The founder is asked at most 5 things on the fixture.

**Why it beats the incumbent.** Pulley shuts down on 2026-12-08 with a migration path to Carta, but moving platforms copies the table and does not validate it: in Carta's or Pulley's export (INCUMBENT.md) nothing proves a row matches a signed document or a board approval. Cap's packet does, and differs on three points: (1) a **sealed packet anyone can verify outside the vendor** (CERTIFICATE.json plus certificates, checked offline); (2) **typed Absence**: a missing consent or page is a typed fact, never a blank; (3) **cross-app reconciliation**: Cap's dated ownership feeds Mark (9), Waterfall (32, wave 1, which computes payouts on Cap's stack) and Syndicate (25), so all of them read the same number. Context: `docs/LINEUP-CONTEXT.md`.

**In plain words.** *Fully diluted* (FD) is the share count if every option and the unissued pool were exercised; Cap computes it and never accepts a typed one. A *SAFE* or *note* is a convertible investment that is not yet shares; Cap lists it unconverted with its terms. A *409A* is the independent valuation that sets the lowest legal option strike. An *Absence* is a typed "this document does not exist", which is different from a blank. A *certificate* is a machine-checkable proof that a printed number was recomputed from the pinned inputs. *VDR* is TRACN's data-room app (app 1); *Mark* and the *SOI* are the fund's valuation mark and schedule of investments.

Source: the accepted research brief `plans/research/cap/` (README, CONCEPT, INCUMBENT, GRAPH-SKETCH, QUESTIONS, MODE2-CIRCUITS, RISKS, SCAFFOLD, DECISIONS D1–D8). The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

## Foundation

Cap checks a company's own records against its own signed documents. It is not counsel, an appraiser, a transfer agent or an auditor, and it is not the company's stock ledger (RISKS.md §1).

| North star | For | End state |
|---|---|---|
| N1 | Founder (owner) | One sealed Cap packet per as-of date; every holder row shows its evidence or a typed Absence. |
| N2 | Founder (owner) | No cap table goes out with a silent error: off-by-one share sum, strike below FMV, unapproved grant, silent SAFE conversion. |
| N3 | Investor of record | Their own row matches what they signed, with a certificate they can check offline. |
| N4 | Fund / fund analyst | Ownership per holding and the preference stack drop into Mark (and Waterfall, Syndicate) and the SOI as dated, certified values. |
| N5 | LP (through the fund) | Look-through ownership uses the same certified, dated number (Update `lp_report`). |
| N6 | Company counsel | Uploads documents once; terms are certified only against owner-locked extracts. |
| N7 | TRACN | Cap reconciles the FD % the VDR deal artifact printed for three investors (Larkspur 8.5%, Cobalt 17.0%, Harbor 2.3%, as of 2026-03-31) and supersedes the copies Update carried with dated, certified values. |

Why now: Pulley, a Carta rival, is shutting down (https://techcrunch.com/2026/09/16/pulley-a-carta-rival-is-shutting-down/); founders on Pulley are moving their cap tables now. See INCUMBENT.md.

## The aha (Ferrow, SYNTHETIC)

- Common rows sum to **8,050,000**, but the ledger total and Employee 2's signed exercise notice say **8,060,000** (one row typed the 60,000-share exercise as 50,000).
- Grant g.4 was struck at **$0.28** when the 409A in effect said **$0.31**; grant g.5 (100,000 options) has no board consent in the room.
- The founder's sheet shows Cobalt Ridge at **19.76%** "fully diluted" because it silently converted the $1M bridge SAFE; Cap computes **16.99%** (3,000,000 of 17,655,555) and lists the SAFE unconverted with its $30M post-money cap.

## Where things are

| Path | What |
|---|---|
| `docs/PRD.md` | Plan, entity matrix, relations, questions, refusals |
| `docs/INCUMBENT.md`, `docs/RISKS.md` | Carta / Pulley, and what Cap must never claim |
| `docs/LINEUP-CONTEXT.md` | Lineup review (2026-10-04): investor-read scope, the migration pitch, the three differentiators |
| `docs/schemas/graph.schema.json`, `entities.csv`, `relations.catalog.csv`, `bans.json` | Graph grammar: 16 node kinds, 17 verbs, 7 bans (`inputs/make_definition.py`) |
| `docs/schemas/questions.catalog.json` | 8 questions under the question callback contract, schema v1.1 (`inputs/make_questions.py`) |
| `docs/pcvc/MAPPING.json` | 155 rows, 100%, every row feeds none (`inputs/fill_mapping.py`) |
| `docs/PIPE-FIT.md`, `docs/IMPLEMENTATION.md` | Pipe fit and the three proposed tracn-api deltas; Reuse table and interface diff |
| `inputs/fixtures/cap-ferrow-q3.json` | SYNTHETIC Ferrow fixture: six plants + one control |
| `crate/src/circuits/` | Mode 2 circuits (Rust, exact rationals) |

## What success looks like

Measured on the SYNTHETIC Ferrow fixture by `concepts/bin-concept-cap/build.sh` and the crate tests; Target rows are not measured yet. The full table, with the reader each measure serves, is PRD.md §Success measures.

| # | Measure | Result |
|---|---|---|
| S1 | Visible prompts the founder answers | Measured: 5 at most (ledger lock, 2 contradiction acks, 1 board approval, 1 optional scenario); 4 of 8 question types never prompt |
| S4 | Planted errors caught | Measured: 6 of 6 plants caught, 1 control passes (crate tests and `docs/out/circuits/`) |
| S5, S6 | Typed FD figures; silent conversions | Measured: 0 and 0 (bans `TYPE_FD`, `CONVERT_SILENT`; `m2.ban.scan`) |
| S8 | PDF numerals that trace to a computed or extracted value | Measured: 100% (`m2.numerals.scan`, S0 10/10) |
| S10 | VDR holder FD % within 0.05 pp | Measured: 3 of 3 |
| S9 | Upload to sealed packet | Measured on the box: 56 s for the whole rebuild (19:15 PT); with a real founder: Target |

Gate status (DoD G1–G8, judges, Drive) is in `docs/PASS-LOG.md` and `just gates cap`.
