---
doc_id: UPD-211
title: "Probes and the helper (PCVC-tagged) — Update"
status: canonical
authority: probes.catalog.json and probe-routing.json are the rows; the resolution table is generated from out/probe-resolution.json
layer: runtime
tags: [probes, routing, pcvc, resolution]
summary: "The 41 typed probes, the routing ladder and its rules, where each probe resolved in this build, the five helper (PCVC-tagged) points and how each becomes deterministic."
references: [UPD-210, UPD-102, UPD-020]
---

# Probes and the helper (PCVC-tagged) — Update

This document lists the 41 typed probes behind the face's 28 questions, says where each one resolves, and says where the helper (PCVC-tagged) is still needed. The generated sources are:

- `schemas/probes.catalog.json`, the probe records, which validate against `question.schema.json`
- `schemas/probe-routing.json`, the order and the `pcvc` blocks
- `out/probe-resolution.json`, the rung that resolved each probe in this build

## Routing order

`core-memory > m1-certificate > m2-compute > external-source > owner-note > m3-generation`

| Rung | Meaning |
|---|---|
| core-memory | (a) memory: the last sealed update packet and the sealed VDR deal artifact (pinned feeds ferrow-sealed-update-q2, ferrow-vdr-packet) |
| m1-certificate | (b) Mode 1: a claim certificate from bin-concept-update over the owner's pinned exports (ferrow-ledger, ferrow-update-draft) |
| m2-compute | (b) Mode 2: a deterministic circuit of opgrok-concept-update-kpi, re-derived every build (update-kpi-derived) |
| external-source | (c) an external source through the room helper (PCVC-tagged lookup), coverage only, trust Draft |
| owner-note | (d) a typed answerable note by the owner or an MCP client acting for them (ferrow-room-notes): the owner locks or marks Absence |
| m3-generation | (e) Mode 3 generation, last resort: helper (PCVC-tagged) generative prose only, never a number, never saved, never on Linux |

Rules (from `probe-routing.json`):

- owner-origin probes are never searched or generated: memory, certificate, compute, then the owner note
- The helper (PCVC-tagged) may draft narrative prose (p.31.highlights, p.32.lowlights) and return public pointers (p.12.fx_reference, p.27.milestone_public, p.38.peer_benchmark); it never writes a number or a Saved value
- a resolved probe names the rung that resolved it in out/probe-resolution.json; a probe whose claims are refuted or inconclusive is Needs evidence, not resolved
- a CONTRADICTS edge is resolved only by an owner acknowledgement (p.25.ack); the packet prints both figures and the delta

## Where the 41 probes resolved (canonical scenario, generated from `out/probe-resolution.json`)

- owner-note: 18
- core-memory: 7
- m2-compute: 7
- m1-certificate: 3
- external-source: 3
- m3-generation: 2
- none: 1

By state:

- resolved: 35
- draft_external_or_absence: 3
- draft_generated: 2
- needs_evidence: 1

`p.16.stated_runway` resolves at Mode 2 (the `stated_check` circuit) and is marked contradicted. The draft says 18.0 months and the derived figure is 15.8. Claim c26 is refuted, and the packet prints both figures. `p.19.customers` is Needs evidence because claim c04 is inconclusive: the draft says 67, and the pinned ledger has no customers row for 2026-09-30. `p.39.ask_lifecycle` resolves at the owner note and is checked by `history::ask_lifecycle` (claims c57).

Route keys: core = core memory, m1 = Mode 1 certificate, m2 = Mode 2 compute, ext = external source (helper (PCVC-tagged) lookup), note = owner note, m3 = Mode 3 generation.

| Probe | Origin | Property | Order | Resolved at | State | helper (PCVC-tagged) |
|---|---|---|---|---|---|---|
| `p.01.legal_name` | either | legalName | core > note | core | resolved |  |
| `p.02.issuer_id` | either | issuerId | core > m1 > note | note | resolved |  |
| `p.03.period_id` | owner | periodId | core > m2 > note | note | resolved |  |
| `p.04.cadence` | owner | cadence | core > note | note | resolved |  |
| `p.05.cutoff` | owner | cutoff | note | note | resolved |  |
| `p.06.audience` | owner | audience | core > note | note | resolved |  |
| `p.07.mrr_end` | owner | value | core > m1 > note | m1 | resolved |  |
| `p.08.arr` | owner | value | m1 > m2 > note | m2 | resolved |  |
| `p.09.revenue` | owner | value | m1 > m2 > note | m2 | resolved |  |
| `p.10.growth_qoq` | owner | value | m2 > note | m2 | resolved |  |
| `p.11.cash_bank` | owner | value | m1 > note | m1 | resolved |  |
| `p.12.fx_reference` | public | fxRate | core > ext > note | ext | draft_external_or_absence | helper (PCVC-tagged) lookup |
| `p.13.net_burn` | owner | value | m1 > m2 > note | m2 | resolved |  |
| `p.14.burn_definition` | owner | definition | core > note | note | resolved |  |
| `p.15.runway` | owner | value | m2 > note | m2 | resolved |  |
| `p.16.stated_runway` | owner | statedValue | m1 > m2 > note | m2 | resolved (contradicted) |  |
| `p.17.rollforward` | owner | residual | m2 > note | m2 | resolved |  |
| `p.18.headcount` | owner | value | m1 > note | m1 | resolved |  |
| `p.19.customers` | owner | value | m1 > note | none | needs_evidence |  |
| `p.20.nrr` | owner | value | m1 > note | note | resolved |  |
| `p.21.prior_packet` | either | contentHash | core > note | core | resolved |  |
| `p.22.restatement` | owner | delta | core > m2 > note | core | resolved |  |
| `p.23.vdr_packet` | either | contentHash | core > note | core | resolved |  |
| `p.24.vdr_check` | owner | delta | core > m2 > note | core | resolved |  |
| `p.25.ack` | owner | acknowledged | note | note | resolved |  |
| `p.26.milestone_date` | owner | date | m1 > note | note | resolved |  |
| `p.27.milestone_public` | public | pointerUri | core > ext > note | ext | draft_external_or_absence | helper (PCVC-tagged) lookup |
| `p.28.ask_intro` | owner | text | note | note | resolved |  |
| `p.29.ask_hire` | owner | text | note | note | resolved |  |
| `p.30.ask_help` | owner | text | note | note | resolved |  |
| `p.31.highlights` | either | prose | note > m3 | m3 | draft_generated | helper (PCVC-tagged) generative |
| `p.32.lowlights` | either | prose | note > m3 | m3 | draft_generated | helper (PCVC-tagged) generative |
| `p.33.question_answer` | owner | answer | core > note | note | resolved |  |
| `p.34.question_open` | owner | status | core > note | note | resolved |  |
| `p.35.invested_capital` | either | investedCapital | core > note | core | resolved |  |
| `p.36.ownership_fd` | either | ownershipFd | core > note | core | resolved |  |
| `p.37.fair_value` | owner | reportedValue | note | note | resolved |  |
| `p.38.peer_benchmark` | public | benchmark | core > ext > note | ext | draft_external_or_absence | helper (PCVC-tagged) lookup |
| `p.39.ask_lifecycle` | owner | status | note | note | resolved |  |
| `p.40.source_register` | owner | sha256 | m1 > note | note | resolved |  |
| `p.41.ledger_lock` | owner | lockId | m1 > note | note | resolved |  |

## Helper (PCVC-tagged) points (5)

The helper (PCVC-tagged) is used only where nothing deterministic covers the probe yet. Every `pcvc` block has `saved_writes` 0, keeps trust at Draft, and has no number field.

| Probe | Kind | Helper | Could serve instead (deterministic) | Saved writes |
|---|---|---|---|---|
| `p.12.fx_reference` | lookup | lookupFxReference (a public central-bank reference rate; planned) | deterministic: a sha256-pinned reference-rate file as a Mode 1 dataset feed; the owner still locks which rate converts the balance | 0 |
| `p.27.milestone_public` | lookup | lookupPublicPointer (press release or registry page; planned) | deterministic: a sha256-pinned snapshot of the public page as a Mode 1 dataset; the owner still locks the milestone | 0 |
| `p.31.highlights` | generative | Mode 3 prose draft (replay fixture on Linux; xAI only on macOS) | deterministic: a template sentence per Saved KPI ("<label> was <display> [node]") rendered by Mode 2; prose stays optional | 0 |
| `p.32.lowlights` | generative | Mode 3 prose draft (replay fixture on Linux; xAI only on macOS) | deterministic: one sentence per CONTRADICTS edge and per Needs-evidence gap, from their typed fields | 0 |
| `p.38.peer_benchmark` | lookup | lookupBenchmark (published SaaS benchmark tables; planned) | deterministic: a sha256-pinned benchmark table as a Mode 1 dataset with its publication date; context only, never a KPI | 0 |

## How each helper (PCVC-tagged) point becomes deterministic

1. **p.12 FX reference.** Pin a reference-rate file (for example the ECB euro reference rates) by sha256 as a Mode 1 dataset feed. The owner still locks which rate converts the balance. The synthetic ledger is all USD, so today this probe is Absence `not_applicable`.
2. **p.27 public milestone.** Pin a snapshot of the press release or registry page by sha256. The milestone's date and text stay owner-typed, and the pointer is only a citation.
3. **p.38 benchmark.** Pin a published benchmark table with its publication date. It is context only. It never becomes a KPI and never appears in FACTS.
4. **p.31 / p.32 prose.** A Mode 2 template renders one sentence per Saved KPI and one per CONTRADICTS edge or gap from their typed fields. That would remove the generative helper entirely. Today the prose is a Mode 3 replay fixture, GENERATED, filtered by `numerals.scan`. Seven sentences are kept and three are rejected.

Owner-origin probes are never searched or generated. The KPI values, the cut-off, the acknowledgements, the asks and the GP mark come from memory, a certificate, a Mode 2 envelope, or the owner's note.
