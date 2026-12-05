---
doc_id: UPD-104
title: "Symbol card — Update"
status: canonical
authority: the notation every Update doc uses; the enums are generated into schemas/*.json and enforced by the binary
layer: law
tags: [symbols, notation, enums, trust, coverage, record]
summary: "One card of symbols: trust, coverage, clock, ratio, record shapes, views, versions, gates. Read once; every other doc uses them without redefining them."
references: [UPD-100, UPD-103, UPD-401]
---

# Symbol card — Update

| Symbol | Meaning here | Where it is enforced |
|---|---|---|
| **TRUST** | `Saved` ∣ `Draft` ∣ `Needs evidence` ∣ `Absence`. Saved ⇔ every covering certificate is certified. | `compile` trust projection |
| **RESOLVED** | Saved ∨ Absence (with a code). Needs evidence is unresolved. | gate |
| **COVERAGE** | `proposal` ∣ `no-finding` ∣ `limitation` ∣ `truncation` ∣ `failure`. Helper output only; never paints Saved. | probe routing |
| **VERDICT** | `certified` ∣ `refuted` ∣ `inconclusive` (a claim certificate's result) | Mode 1 |
| **CLOCK** | the cut-off date; nothing locked is dated or sourced after it | `m2.cutoff.gate`, c71, c82 |
| **PERIOD** | `YYYY-QN` ∣ `YYYY-MM`; **TOK** = `qN` ∣ `mMM` (node ids `n.kpi.TOK.*`, edges `e.c.TOK.*`) | `kd::period_token` |
| **RATIO** | `r/R required resolved` (17/17), `c/C canvas values matched` (20/20) | `readiness` |
| **NODE** | `{id, app, kind, fam, trust, share, key, name, p}`; `key` = collapse fields joined by `~` | `graph.schema.json`, `m2.graph.collapse` |
| **EDGE** | `{id, v, from, to, trust, p}`; `v` ∈ 21 allowed verbs | `m2.grammar.conform` |
| **LOCK** | `p.lockId` on a node: the claim that must certify `p.value` | `crosscheck` |
| **≠** | a CONTRADICTS edge: both figures print with `delta`; never averaged | slot 19 |
| **ACK** | an owner note `ack.<edge>` = `acknowledged`, source `full_owner` | slot 19, permissions |
| **VERSION** | `v1, v2, …` of one period; `v(n+1)` SUPERSEDES `v(n)` by pinned sha256 | `history::supersede` |
| **RESTATE** | `{kpiRole, was, now, delta, acknowledged}`; never silent | `history:` / `slot.17_prior.reconcile:` |
| **ASK** | `open → in_progress → fulfilled ∣ withdrawn`, or `carried` (needs `carriedFrom` = prior period) | `history::ask_lifecycle` |
| **VIEW** | `view(packet, role, viewer)`; role ∈ founder ∣ investor ∣ lp ∣ observer | `views`, `visibility.catalog.csv` |
| **LEVEL** | `full` ∣ `own` ∣ `pointer` ∣ `count` ∣ `hidden` per section × role | `views::view` |
| **SHARE** | derived from kind + role views; there is no share toggle | `graph.schema.json` share column |
| **PCVC** | a non-core source (lookup or generative): Draft coverage or Draft prose only; `pcvcSavedWrites = 0` | `m2.ban.scan`, numerals.scan |
| **GATE** | the conjunction in PRD "Readiness" (8 terms); false ⇒ `STOP.json` | `compile` |
| **PACK** | `{graph.json, graph-rag.json, letter.pdf, sources/source.json}` sealed by `CERTIFICATE.json` | `verify-pack` |
| **CERT** | `cert-<hash16>`: one claim's Mode 1 certificate | I2 |
| **FOUND ≠ STATED ≠ ACKNOWLEDGED** | what a circuit computed, what the draft typed, what the owner accepted: three separate records | statement nodes, ack notes |
