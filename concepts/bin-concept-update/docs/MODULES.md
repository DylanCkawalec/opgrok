---
doc_id: UPD-206
title: "MODULES — the Update library API"
status: canonical
authority: the public API of the two Update crates; rustdoc in crate/src/lib.rs and kpi/src/lib.rs is the source of truth
layer: runtime
tags: [modules, api, library, reuse, purity]
summary: "What each module owns, its public functions, whether it is pure, and what another TRACN app can lift without the binary."
references: [UPD-103, UPD-210, UPD-205]
---

# MODULES — the Update library API

Update is two crates. Both are libraries; the binary is a thin CLI over them.

```
grammar (data)           docs/schemas/*.json|csv   ← inputs/make_catalogs.py, make_schemas.py
  │                      design/ERD.md             ← inputs/make_erd_md.py (--check)
  ▼
opgrok-concept-update-kpi   (Mode 2, pure)   derive · math · rows · scan
  │
  ▼
opgrok-concept-update       (Mode 1 lib)     crosscheck · history · views · onboard · probes   (pure)
                                             project · pdf · preview                          (pure projections)
                                             compile                                          (effect: store I/O)
  │
  ▼
bin-concept-update          (CLI)            build · derive · compile · smoke · certify · trace · onboard · verify-pack
```

The layering rule: **the record grammar is data, helpers are pure, compile is the only effect, projections read only a packet.** No projection reads the graph or the store; no helper writes a file.

## kpi crate (`opgrok-concept-update-kpi`, Mode 2)
| Module | Owns | Public API | Pure |
|---|---|---|---|
| `derive` | the seven KPI circuits and the period calendar | `derive(&Inputs) -> Derived`; `period_end`, `is_quarter`, `is_month`, `bucket_months`, `prev_period`, `burn_window`, `period_token`, `growth_attr`, `kpi_attr`, `period_of_date`, `parse_unit`, `fmt_unit`, `display`; `CIRCUITS`, `KPI_MAP` | yes |
| `math` | integer money and tenths | `parse_usd`, `fmt_usd`, `usd_display`, `net_burn`, `mean`, `runway`, `growth_tenths`, `arr`, `residual`, `reconcile`, `div_round`, `div_floor` | yes |
| `rows` | the 8-column row format every feed uses | `Row`, `parse`, `write`, `index`, `HEADER`, `FIELDS` | yes |
| `scan` | numerals.scan and quote.in_bytes | `numerals`, `refs`, `quote_in_bytes`, `scan_sentence`, `scan_draft` | yes |

## Update library (`opgrok-concept-update`)
| Module | Owns | Public API | Pure | Lift it for |
|---|---|---|---|---|
| `crosscheck` | canvas value vs certified value | `cross_check(&erd, &Certified) -> (checked, mismatches)` | yes | any app whose graph shows a locked figure (VDR, desk) |
| `history` | supersession and the ask lifecycle | `supersede(&Supersede, old, period, kpis, acked) -> Outcome`; `ask_lifecycle(..)`; `ASK_STATES` | yes | any sealed artifact that can be corrected (VDR re-seal, correction room) |
| `views` | reader views of a sealed packet | `parse_catalog`, `view(packet, role, viewer, &Catalog, sha)`, `is_subset`; `ROLES`, `LEVELS` | yes | any app with more than one reader (VDR data room, LP portal) |
| `onboard` | a room seed from a sealed VDR artifact | `seed(vdr_bytes, cadence)`, `first_period(as_of, cadence)`, `VDR_TARGETS` | yes | any app that starts from a VDR close |
| `probes` | probe resolution | `resolve(..)` | yes | any room with a probe routing ladder |
| `project` | packet projections | `packet_csv`, `packet_pdf`, `lp_rollup`, `lp_csv`, `compact_usd`, `csv_cell` | yes | any app that prints a packet |
| `pdf` | a dependency-free PDF writer | `Doc::{new,line,rule,blank,bars,render}`, `Bars`, `Style`, `text_lines`, `wrap`, `ascii` | yes | any app that needs a deterministic PDF with charts |
| `preview` | the static HTML preview | `render(..)` | yes | concept previews and frames |
| `compile` | the room compile (the one effect) | `compile(binary, room, store, schemas, now, pred) -> Compiled`; `load_feeds`, `Feeds::{get, prior_id, prior, note}`, `derive_dir`, `derive_write`, `read`, `write`, `read_json`, `write_json` | no | — (wrap it in the API) |

`crate/tests/library.rs` is a foreign app: it uses only this public API and committed inputs (no binary, no store, no `out/`) to seed from the VDR artifact, parse the visibility catalog and project every role, catch a drifted canvas value, and refuse a supersession whose hash does not pin the bytes.

## What another app lifts, concretely
1. **The grammar files** (`graph.schema.json`, `relations.catalog.csv`, `bans.json`) and the ERD generator: replace the rows, keep the generator and the `--check`.
2. **`crosscheck`** with its `Certified` map: any claim id → `(unit, value)`.
3. **`views`** with a new `visibility.catalog.csv`: sections × roles × levels.
4. **`history`** for any versioned sealed artifact.
5. **`pdf`** for deterministic, text-extractable PDFs with vector bars.
