---
doc_id: UPD-100
title: "MASTER — the Update charter"
status: canonical
authority: the charter; on a conflict between docs, this file's invariants win, then the catalogs in schemas/, then the binary's behavior, then prose
layer: law
tags: [charter, invariants, precedence, tests-hold, private-context, readers, north-star]
summary: "What the Update room is for and what success looks like, who types and who reads, twelve numbered invariants each with the outcome it serves, the rule that holds it and what is still outside, what the tests hold, and the road from here."
references: [UPD-000, UPD-020, UPD-102, UPD-103, UPD-104, UPD-404]
---

# MASTER — bin-concept-update

One profile. One room per period. One cut-off. The chain is context, graph, view, artifact, and the binary is the fact.

## Precedence
1. **Inside this concept:** this charter → `schemas/*.csv|json` catalogs → the binary's behavior (`crate/`, `kpi/`) → design docs → prose. A doc that disagrees with a catalog is wrong; fix the doc.
2. **For production:** the TRACN platform's own law wins over this charter; everything here is a proposal with proof attached (see §5, "Still a production gate").

## 1. What this room is for
What did the company do this period, and which figures can an investor trust? An update the founder will stand behind, where every figure is either Saved (certified against a pinned export), a kept contradiction with its delta, or printed as a gap; and a view of it for every reader. The VDR got the round closed; Update keeps the same Current Context honest every period after.

**What success looks like.** The founder seals each period in minutes from figures that compute themselves, and can defend every one. Each investor trusts the figures without chasing them and meets every contradiction before it becomes a surprise. Each fund's LPs get a roll-up row nobody retyped. Over time the fund's private memory holds a chain of sealed periods that each one reconciles against. README (UPD-000) and PRD (UPD-102) §What success looks like tie each end state to the invariants below; PRD §Success measures says which are measured today and which are targets.

## 2. Who types, and who reads
The founder (`full_owner`) types the scarce part: the binding (period, cadence, cut-off, audience), the lock on the ledger export, the answers to investor questions, the asks and their lifecycle, the typed absences, an acknowledgement for each contradiction and each restatement, and a supersession when a sealed figure was wrong. In the binary concept those arrive as pinned feeds (`inputs/feeds.json`), an intake digest (`inputs/intake.json`), a room intake (`inputs/update-intake.json`), and room notes ([out/sources/owner-note.md](out/sources/owner-note.md)). The founder's typed **draft figures** are checked, never trusted.

Readers read **views**, never the room: an investor of record sees their own holding and their own open questions; an LP sees their fund's roll-up row; an observer sees the certified KPIs. The view rules are a catalog (`schemas/visibility.catalog.csv`), not a toggle.

The helper looks. A helper (PCVC-tagged) lookup may return an FX reference, a public milestone pointer, or a peer benchmark as Draft coverage; a helper (PCVC-tagged) generative draft may draft highlights and lowlights prose that numerals.scan filters. On Linux neither is called live.

## 3. Private context, and the two legal starts
The ledger export, the room notes and the founder's draft stay on the founder's profile. The last sealed update and the sealed VDR deal artifact are recalled from memory by content hash; they are read, never edited. A room has exactly **two legal starts**: (a) `onboard` from a sealed VDR artifact (Draft prefill of issuer, first period, holders) or (b) the next period of a sealed Update room (the prior packet recalled as `ferrow-sealed-update-<token>`). A correction is not a start: it is a superseding version of the same period.

## 4. Invariants
Each invariant names the outcome it serves (*So that*), what holds it here, and what is **still outside** this repository.

**4.1 No figure without a certificate.** *So that:* the founder can defend every printed number with one lookup. A KPI prints only if every certificate covering its node is certified. Held by: trust projection in `compile`, `m2.letter.subset`, c74/c75. *Still outside:* a signer identity on the certificate.

**4.2 The canvas equals the certificate.** *So that:* what an investor sees on the canvas is exactly what was checked, with no room for drift. Every node `p.value` equals the value its `lockId` claim certified, as exact integers. Held by: `crosscheck.rs`, `readiness.crossCheck`, `smoke drift`. *Still outside:* the same check inside the API on every write.

**4.3 No blend, no silent edit.** *So that:* a disagreement is visible and explained, never hidden inside a blended or edited figure. AVERAGE and RESTATE_SILENT are forbidden verbs; two figures that disagree print both with the delta. Held by: `bans.json`, `m2.ban.scan`, c77/c78. *Still outside:* a database CHECK.

**4.4 No helper-made figure.** *So that:* the helper can save the founder time on prose without ever supplying a number. The helper (PCVC-tagged) and Mode 3 never write a number or a Saved node (`pcvcSavedWrites` = 0, `generatedSavedWrites` = 0). Held by: numerals.scan, ESTIMATE ban, c79–c81. *Still outside:* a live helper behind the routing.

**4.5 The cut-off is the clock.** *So that:* every reader knows the exact moment the figures describe, and a late file cannot change a period after the fact. No locked element is dated or sourced after the cut-off. Held by: `m2.cutoff.gate`, c71, c82. *Still outside:* a trusted time source.

**4.6 Every contradiction is acknowledged by the full owner.** *So that:* the investor meets every contradiction with the founder's acknowledgement beside it, before it can become a surprise. Held by: slot 19 gate, `smoke unacked`. *Still outside:* the acknowledgement UI.

**4.7 Owner-only writes are owner-only.** *So that:* only the person accountable for the figures can accept a difference or correct the record. ack, restate, supersede and lock notes must carry source `full_owner`. Held by: the `permissions:` blocker, `smoke forged`, `roles.catalog.csv`. *Still outside:* authentication; here the source column is trusted input.

**4.8 A sealed packet is superseded, never edited.** *So that:* corrections build trust instead of costing it: the old figure, the new figure and the reason stay on the record. A new version pins the old bytes, prints every restatement, and each is acknowledged. Held by: `history::supersede`, `history:` blockers, `smoke restated`. *Still outside:* notification of readers that a version was superseded.

**4.9 A view is a subset.** *So that:* each reader can be sent their view with confidence that it shows nothing the catalog keeps from them. Every reader view carries only values that are in the sealed packet, narrowed by the catalog. Held by: `views::is_subset` at build, `update-view.schema.json`. *Still outside:* row-level security in a database.

**4.10 The chart is the KPI.** *So that:* the picture tells the same story as the numbers. The period-end bar of each chart equals the certified KPI. Held by: the `chart:` blocker, `series.*.endMatchesCertified`. *Still outside:* nothing; this is complete for the PDF.

**4.11 Same context, same bytes.** *So that:* anyone can rebuild the packet and get the same bytes, which is what makes a seal worth checking. Same inputs and packet-schema hash give the same packet bytes. Held by: smoke `deterministic true` for all six scenarios, I1 manifest. *Still outside:* cross-platform PDF rendering checks.

**4.12 The grammar is one place.** *So that:* the data model, the docs and the checks cannot quietly disagree as the product grows. Kinds, verbs, ends, collapse keys and bans live in `graph.schema.json` + catalogs; the ERD doc is generated from them and drift fails the build. Held by: `make_erd_md.py --check`, `m2.grammar.conform`, c83. *Still outside:* generating SQL from the same grammar.

## 5. What the tests hold, and what they do not
| Joint | Held by this concept | Still a production gate |
|---|---|---|
| KPI arithmetic | `kpi/tests/*`, 7 circuits, pinned derived table | — |
| Trust from certificates | 83 claims, `verify-pack`, I2 | signer identity |
| Canvas vs certificate | `crosscheck` unit tests, `smoke drift`, `tests/library.rs` | API-side check on write |
| Gate and STOP | `smoke unacked`, `smoke gap` | — |
| Monthly cadence | `kpi/tests/monthly.rs`, `smoke monthly` | calendar edge cases beyond 2026 fixtures |
| Supersession | `history` tests, `smoke restated` | reader notification |
| Permissions | `smoke forged`, permissions blocker | authentication, RLS |
| Reader views | `views` tests, `is_subset` per view, schema validation | per-user auth |
| Onboarding | `onboard` tests, `tests/library.rs`, `out/onboarding/` | the live VDR API |
| Charts | `pdf::bars_are_vector_and_readable`, `chart:` check | — |
| ERD doc | `make_erd_md.py --check` in build.sh | — |
| APPENDIX parity check | APPENDIX parity READY, 16 of 16 checks against the read-only baseline (not PCVC Mode 4) | the user's promotion decision |

## 6. The face
28 questions, 17 required; 41 hidden probes. Each probe has one route in [schemas/probe-routing.json](schemas/probe-routing.json): core memory, then Mode 1 certificate, then Mode 2 circuit, then the external helper (coverage only), then the owner's note. Mode 3 is last and reaches only the two prose slots.

## 7. What is not here
No server, no database, no Vue tab, no email send, no auth. The binaries, their synthetic inputs, and the packet, views and pack they built.

Each of these is a step on the road to the end states in §1, not a hidden limit. PRD (UPD-102) §The road to success lists them with what each makes possible, and SEARCH-MATRIX (UPD-020) §8 keeps the gate each needs (U01–U13): real auth and a server, a live helper instead of the Mode 3 replay, live feeds, signed artifacts, reader notification, a TLC run on the TLA+ model, and a one-pass fixed point for certificate c76.
