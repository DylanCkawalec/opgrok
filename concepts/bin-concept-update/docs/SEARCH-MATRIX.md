---
doc_id: UPD-020
title: "SEARCH-MATRIX — Update lookup"
status: canonical
authority: a lookup over the catalogs and the binary; when it disagrees with a catalog the catalog wins and this file is regenerated
layer: navigation
tags: [search, lookup, slots, relations, views, blockers, drift, north-star, success-measures]
summary: "Find any query's owner (including what success looks like and how it is measured), any slot's probes and claims, any relation's rule, any reader's visibility, any blocker's meaning, and every open drift item with the gate it needs."
references: [UPD-000, UPD-010, UPD-100, UPD-102, UPD-403]
---

# SEARCH-MATRIX — Update

> **Read before porting.** A local *room* is not a TRACN Workspace. A local *ccv* is not the API's ccv. *Saved* here means "every covering Mode 1 certificate is certified", not TRACN Trust. `pcvc` here is a routing tag with a replay fixture, not a live helper. A *view* here is a file, not an authorized response. The *source* column of a room note is trusted input, not authentication.

## 0. Query → owner
| Query | Canonical owner | Observed boundary |
|---|---|---|
| What does success look like for each reader? | README (UPD-000) §What success looks like; PRD (UPD-102) §What success looks like (N1–N7) | each end state names the behavior and doc ID that produce it |
| How is success measured, and what is still a target? | PRD (UPD-102) §Success measures (S1–S15) | each row is marked Measured or Target |
| What does the product do, in one story? | README (UPD-000) §The aha: Ferrow closes Q3 | every fact read from `inputs/` and `out/` |
| What stands between the concept and those end states? | PRD (UPD-102) §The road to success; §8 below | U01–U13 |
| What is a KPI's value? | the certified claim named by the node's `lockId` | `crosscheck` refuses a canvas that differs |
| Is the room ready? | `compile` gate (PRD "Readiness", 8 terms) | `readiness` in the packet / `STOP.json` |
| Who may acknowledge? | `roles.catalog.csv` `may_ack` | `permissions:` blocker |
| Who sees a section? | `visibility.catalog.csv` | `views::is_subset` |
| Which version is current? | the highest sealed `version` of the period | `history` chain |
| Where did a probe resolve? | `out/probe-resolution.json` | first rung with a certified claim |
| What does a term mean? | [MASTER-APPENDIX.md](MASTER-APPENDIX.md) §D | — |
| What does a symbol mean? | [SYMBOLS.md](SYMBOLS.md) | — |

## 1. Tag → where
| Tag | Docs | Owning authority |
|---|---|---|
| north-star | README §What success looks like, PRD §What success looks like (N1–N7), BRIEFING §What success looks like for you, MASTER §1 | PRD (UPD-102) |
| success-measures | PRD §Success measures (S1–S15) | the outputs each row names (`out/usefulness/`, `out/INDEX.json`, `out/smoke/`, `out/packet/`) |
| aha-story | README §The aha: Ferrow closes Q3, APP-MATRIX §Process, as a story | the fixtures in `inputs/` and outputs in `out/` |
| so-that | APP-MATRIX (frames, readers, golden path, stop paths, functions, checksum events), LOOP (tools, gate terms), MASTER 4.1–4.12 | the spec in the same row |
| road-to-success | PRD §The road to success, MASTER §7, §8 below | the drift register U01–U13 |
| cadence | PRD §Cadence, MODULES `kpi::derive`, SMOKE monthly | `kpi::derive` |
| cross-check | MASTER 4.2, BEHAVIOR §H, ERD last section | `crosscheck.rs` |
| supersession | PRD §History, state-machine, PACK §History | `history.rs` |
| asks | PRD §Asks lifecycle, APP-MATRIX types | `history::ask_lifecycle` |
| views | PRD §Who, UX-WIRE §Reader views, visibility catalog | `views.rs` |
| onboarding | PRD §Onboarding, MASTER §3 | `onboard.rs` |
| charts | PRD §Sealed artifact, MASTER 4.10 | `project::packet_pdf`, `pdf::Bars` |
| permissions | MASTER 4.7, roles catalog, SMOKE forged | `compile` permissions rule |
| grammar | ERD (generated), SYMBOLS NODE/EDGE | `graph.schema.json` |

## 2. Authority
| Layer | Existing fact | Proposal / decision needed |
|---|---|---|
| Law | MASTER.md invariants 4.1–4.12 | production auth for 4.7, RLS for 4.9 |
| Contracts | `schemas/*` (catalogs, 9 product schemas) | DB tables generated from the grammar |
| Runtime | `crate/` + `kpi/` libraries, 178 tests | gateway wrapping (IMPLEMENTATION ML-1…6) |
| Evidence | `out/` (83 certificates, smoke, APPENDIX parity report) | signer identity on certificates |
| Design | `design/` (ERD generated; BEHAVIOR, UX-WIRE, state machine) | the Vue app |

## 3. Slot matrix
Probe ids are `p.NN`; claim ids are `update.cNN.*`.

| # | Slot | R | Probes | Claims | Module |
|---|---|---|---|---|---|
| 1 | `slot.01_company.issuer` | R | 01, 02 | c43, c51 | 01_company |
| 2 | `slot.02_period.period` | R | 03 | c51 | 02_period |
| 3 | `slot.03_cadence.cadence` | R | 04 | c62 | 03_cadence |
| 4 | `slot.04_cutoff.cutoff` | R | 05 | c50 | 04_cutoff |
| 5 | `slot.05_audience.audience` | R | 06 | c63 | 05_audience |
| 6 | `slot.06_mrr.mrr` | R | 07 | c01 | 06_kpi_core |
| 7 | `slot.07_arr.arr` | R | 08 | c11 | 06_kpi_core |
| 8 | `slot.08_revenue.revenue` | R | 09 | c10 | 06_kpi_core |
| 9 | `slot.09_growth.growth` |  | 10 | c12 | 06_kpi_core |
| 10 | `slot.10_cash.cash` | R | 11, 12 | c02 | 07_cash |
| 11 | `slot.11_burn.burn` | R | 13, 14 | c13, c64 | 07_cash |
| 12 | `slot.12_runway.runway` | R | 15, 16 | c14, c26, c30 | 07_cash |
| 13 | `slot.13_rollforward.rollforward` | R | 17 | c15 | 07_cash |
| 14 | `slot.14_headcount.headcount` | R | 18 | c03 | 08_team |
| 15 | `slot.15_customers.customers` |  | 19 | c04 | 08_team |
| 16 | `slot.16_nrr.nrr` |  | 20 | c59 | 08_team |
| 17 | `slot.17_prior.reconcile` | R | 21, 22 | c31, c45, c48 | 09_reconcile |
| 18 | `slot.18_vdr.reconcile` | R | 23, 24 | c33, c40, c43 | 09_reconcile |
| 19 | `slot.19_conflicts.acknowledged` | R | 25 | c61 | 09_reconcile |
| 20 | `slot.20_milestones.milestones` |  | 26, 27 | c57 | 10_story |
| 21 | `slot.21_asks.intro` |  | 28, 39 | c56, c57 | 11_asks |
| 22 | `slot.22_asks.hire` |  | 29 | c56 | 11_asks |
| 23 | `slot.23_asks.help` |  | 30 | c56 | 11_asks |
| 24 | `slot.24_narrative.highlights` |  | 31 | - | 10_story |
| 25 | `slot.25_narrative.lowlights` |  | 32 | - | 10_story |
| 26 | `slot.26_questions.questions` |  | 33, 34 | c53, c55 | 12_questions |
| 27 | `slot.27_lp.rollup` |  | 35, 36, 37, 38 | c44, c44b, c44c, c65, c65b, c65c, c66 | 13_lp |
| 28 | `slot.28_sources.register` | R | 40, 41 | c52 | 14_sources |

## 4. Relation matrix
| Verb | Status | Ends | Rule |
|---|---|---|---|
| REPORTS | allowed | company to period | Both ends must exist. |
| GATES | allowed | period to process | Cut-off gates the room. |
| HOLDS | allowed | investor to company | Carried from the VDR packet; never re-typed. |
| COVERS | allowed | packet to period | A sealed packet covers one period. |
| CONTAINS | allowed | packet to kpi | A sealed figure as it was sealed. |
| MEASURED_IN | allowed | kpi to period | Both ends must exist. |
| SOURCED_FROM | allowed | kpi to evidence | The export is pinned by sha256. |
| DERIVED_FROM | allowed | kpi to kpi | The circuit is named on the row. |
| ROLLS_FORWARD | allowed | kpi to kpi | Zero residual or the residual prints. |
| STATES | allowed | statement to kpi | Draft until a certificate agrees. |
| RECONCILES | allowed | kpi or statement to kpi | Reported and ledger figures agree (delta 0). |
| CONTRADICTS | allowed | kpi or statement to kpi | Both figures print with the delta. averaged false. Never silently edited. |
| ANSWERS | allowed | question to kpi | Answered once; remembered. |
| RAISED_IN | allowed | question to process | Both ends must exist. |
| ASKS | allowed | ask to investor | Typed ask. |
| OCCURRED_IN | allowed | milestone to period | Dated inside the period. |
| CITES | allowed | narrative to kpi | Draft prose cites Saved nodes only. |
| ROLLS_UP | allowed | kpi to lp_report | Certified kpis only. |
| REPORTS_TO | allowed | lp_report to investor | Both ends must exist. |
| BLOCKED_BY | allowed | kpi to gap | A gap blocks a slot until evidence lands. |
| SUPERSEDES | allowed | process to packet | A new version of the same period supersedes a sealed packet; both stay on the record; every restatement prints with the delta and needs an acknowledgement. |
| AVERAGE | forbidden |  | Two figures are never blended. |
| WRITE_PUBLIC | forbidden |  | The room never writes to a public source. |
| RESTATE_SILENT | forbidden |  | A sealed figure is never edited; a restatement is a CONTRADICTS edge. |
| ESTIMATE | forbidden |  | No helper-made figure enters the graph. |

Production caution: CONTRADICTS and SUPERSEDES are the two verbs that carry history; a database must never cascade-delete through them.

## 5. Enums that are not interchangeable
| Enum | Values | Not to be confused with |
|---|---|---|
| trust | Saved, Draft, Needs evidence, Absence | verdict (a certificate's result) |
| verdict | certified, refuted, inconclusive | trust (a node's state, derived from all its verdicts) |
| coverage | proposal, no-finding, limitation, truncation, failure | trust: coverage never paints Saved |
| packet status | sealed, stopped | room state (nine states, BEHAVIOR §B) |
| ask status | open, in_progress, fulfilled, withdrawn, carried | question state (answered, open) |
| visibility level | full, own, pointer, count, hidden | share (derived per kind) |
| reader role | founder, investor, lp, observer | writer role (9 roles in roles.catalog.csv) |

## 6. Reader visibility (section × role)
| Section | Founder | Investor | LP | Observer |
|---|---|---|---|---|
| company | full | full | full | full |
| period | full | full | full | full |
| cadence | full | full | full | full |
| status | full | full | full | full |
| version | full | full | full | full |
| supersedes | full | full | full | full |
| restatements | full | full | full | full |
| history | full | full | pointer | full |
| readiness | full | pointer | pointer | pointer |
| currentContext | full | pointer | pointer | pointer |
| slots | full | pointer | hidden | pointer |
| kpis | full | full | full | full |
| comparatives | full | full | hidden | full |
| series | full | full | full | full |
| conflicts | full | full | count | full |
| questions.answered | full | full | hidden | full |
| questions.open | full | own | hidden | hidden |
| asks | full | full | hidden | hidden |
| milestones | full | full | full | full |
| narrative | full | full | hidden | full |
| gaps | full | full | count | full |
| sourceRegister | full | pointer | pointer | pointer |
| holders | full | own | own | hidden |
| definitions | full | full | full | full |

## 7. Blocker prefix → meaning
| Prefix | Meaning | Fix |
|---|---|---|
| `slot.NN_<name>.<el>: … is Needs evidence (…)` | a required element's certificate is not certified | attach the export, or type an Absence where allowed |
| `slot.19_conflicts.acknowledged:` | a CONTRADICTS edge is not acknowledged, or a mismatch has no edge | acknowledge (full owner) |
| `slot.17_prior.reconcile: restatement of …` | a superseding version's restatement is unacknowledged | acknowledge `restate.<kpi>` |
| `slot.21_asks:` | an ask is outside its lifecycle | fix status / carriedFrom / closedIn |
| `slot.26_questions.questions:` | an answer carries an uncited figure | cite the node or remove the figure |
| `crosscheck:` | a canvas value differs from its certified value | fix the graph; never the certificate |
| `permissions:` | an owner-only note was written by another role | the full owner writes it |
| `history:` | supersession hash, period or status is wrong | pin the sealed bytes of the same period |
| `chart:` | a period-end bar is not the certified KPI | regenerate from the locked ledger |
| `graph:` | the graph_structure claim is not certified | fix dangling edges / duplicate ids |

## 8. Drift and compatibility register
None of these is solved by a fixture or by prose. Each is a step on the road to the end states in PRD §What success looks like; PRD §The road to success says what closing each one makes possible.

| ID | Issue | Required gate before any production claim |
|---|---|---|
| U01 | note `source` is trusted as the author | session-derived author; 403 on mismatch |
| U02 | views are files, not authorized responses | per-session view endpoint + RLS |
| U03 | the VDR artifact is trusted by hash only | signer verification |
| U04 | Mode 3 is a replay fixture | live helper behind the same numerals.scan |
| U05 | in the monthly room 7 of 10 replay sentences are rejected (they cite q3 ids) | a period-aware prose fixture or live helper |
| U06 | cross-check runs at compile, not on write | API-side check on every locked write |
| U07 | supersession does not notify readers | notification on seal of v(n+1) |
| U08 | ERD is generated; SQL is not | SQL generated from the same grammar with `--check` |
| U09 | TLA model not checked by TLC (`ToolDoc.tla.md`) | TLC run in CI |
| U10 | frames are rendered from the static preview, not the Vue app | frames from the real app |
| U11 | USD only | FX lock + multi-currency KPI rows |
| U12 | PDF fonts are the base-14 set; no embedded fonts | an accessibility pass on the PDF |
| U13 | Certificate c76 (`m2.quote.in_bytes`) binds the previous build's `out/sources/source.json` (the shared S0 default), so the outputs settle on the second build after a change | a `source_pack` param on Mode 1 `rule_holds` and a pinned pack in the intake |

## 9. Quick answers
| If you need… | Go to… |
|---|---|
| what success looks like | README (UPD-000), PRD (UPD-102) §What success looks like |
| how success is measured | PRD (UPD-102) §Success measures |
| the worked Q3 story | README (UPD-000) §The aha |
| the golden path | README (UPD-000) |
| every invariant | MASTER (UPD-100) |
| a slot's completion rule | PRD §Questions or `slots.catalog.csv` `complete_when` |
| a function's purity | APP-MATRIX §Functions, MODULES (UPD-206) |
| an operation's statuses | IMPLEMENTATION (UPD-205) |
| the request path into production, PCVC impact, open deltas | PIPE-FIT (UPD-208) §2, §7, §8 |
| an error's screen copy | BEHAVIOR §H |
| what a reader sees | §6 above, UX-WIRE §Reader views |

Corpus layers: **LAW** UPD-100…104 · **NAV** UPD-000…030 · **RUNTIME** UPD-205…211 · **API** UPD-300 · **DESIGN** UPD-400…410 · **EVIDENCE** `out/` · **LINEAGE** REVIEW, QUALITY-REVIEW, PASS-LOG.
