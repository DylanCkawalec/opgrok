# Cap certificate packet (TRACN app 8, alias "T03 Cap Certificate")

> The cap table every other app reads. Each row is locked to a signed document, and fully diluted is a computed scenario, never a typed number.

Source: the accepted research brief `plans/research/cap/` (README, CONCEPT, INCUMBENT, GRAPH-SKETCH, QUESTIONS, MODE2-CIRCUITS, RISKS, SCAFFOLD, DECISIONS D1–D8). The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

## Foundation

Cap checks a company's own records against its own signed documents. It is not counsel, an appraiser, a transfer agent or an auditor, and it is not the company's stock ledger (RISKS.md §1).

| North star | For | End state |
|---|---|---|
| N1 | Founder (owner) | One sealed Cap packet per as-of date; every holder row shows its evidence or a typed Absence. |
| N2 | Founder (owner) | No cap table goes out with a silent error: off-by-one share sum, strike below FMV, unapproved grant, silent SAFE conversion. |
| N3 | Investor of record | Their own row matches what they signed, with a certificate they can check offline. |
| N4 | Fund / fund analyst | Ownership per holding drops into Mark and the SOI as a dated, certified number. |
| N5 | LP (through the fund) | Look-through ownership uses the same certified, dated number (Update `lp_report`). |
| N6 | Company counsel | Uploads documents once; terms are certified only against owner-locked extracts. |
| N7 | TRACN | Cap reconciles the VDR holder FD % and supersedes Update's carried 8.5 / 17.0 / 2.3 with dated values. |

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
| `docs/schemas/graph.schema.json`, `entities.csv`, `relations.catalog.csv`, `bans.json` | Graph grammar: 16 node kinds, 17 verbs, 7 bans (`inputs/make_definition.py`) |
| `docs/schemas/questions.catalog.json` | 8 questions under the question callback contract, schema v1.1 (`inputs/make_questions.py`) |
| `docs/pcvc/MAPPING.json` | 155 rows, 100%, every row feeds none (`inputs/fill_mapping.py`) |
| `docs/PIPE-FIT.md`, `docs/IMPLEMENTATION.md` | Pipe fit and the three proposed tracn-api deltas; Reuse table and interface diff |
| `inputs/fixtures/cap-ferrow-q3.json` | SYNTHETIC Ferrow fixture: six plants + one control |
| `crate/src/circuits/` | Mode 2 circuits (Rust, exact rationals) |

## Documentation completion

Status per DoD gate is kept in `docs/PASS-LOG.md`. The scaffold's remaining stubs are listed in `SCAFFOLD-TODO.md`; APPENDIX parity stays NOT READY until they are written and the concept binary builds its pack.
