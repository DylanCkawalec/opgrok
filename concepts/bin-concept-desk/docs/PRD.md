# bin-concept-desk — plan and PRD

## Problem
A desk note mixes locked figures, unlocked numbers, and helper output. Without a binary that says which is which, a browser app has to trust its own state.

## Solution
One Mode 1 binary per app concept. It certifies each intake claim against a pinned source, scores the room ERD, and seals a pack whose facts are only certified elements. The browser app shows what the API returns; the API runs the logic this binary proves.

## Who
The owner (types the scarce input), the agent or MCP client acting for the owner (answers owner notes), and the reviewer (reads the pack).

## Entity matrix
Seven kinds from `schemas/entities.csv` (company, claim, measure, model, evidence, person, process) plus the gap node. Collapse keys and shares are in [design/ERD.md](design/ERD.md).

## Relations
STATES, GATES, SOURCED_FROM, CORRELATES_TO_PUBLIC, CONTRADICTS, LABELS_AS. Forbidden: AVERAGE, WRITE_PUBLIC.

## Questions
24 questions, 10 required ([schemas/slots.catalog.csv](schemas/slots.catalog.csv)); 28 probes. Every probe has one route ([schemas/probe-routing.json](schemas/probe-routing.json)):

| route set | probes |
|---|---|
| core memory, owner note | 15 |
| core memory, Mode 2, owner note | 7 |
| core memory, Mode 1, Mode 2, owner note | 3 |
| core memory, Mode 1, owner note | 1 |
| core memory, external (PCVC-tagged lookup), owner note | 1 |
| core memory, Mode 1, external (PCVC-tagged lookup), owner note | 1 |
| any route through Mode 3 | 0 |

## PCVC in the loop
PCVC is the point where an app reaches for a non-core source: an external helper (lookup) or AI generation (generative). It returns coverage, never Saved. Desk has two PCVC-tagged points: lookupFiling for p.09 / p.10 (lookup), and the Mode 3 not-seen hint (generative), which answers no probe. Each is tagged with what could serve it instead and what the Linux binary proves about it.

## Readiness
G3 opens when every required slot is Saved with a lock or Absence and the cut-off is set. The binary's equivalent is the build envelope `concept.desk.build` passing.

## Sealed artifact
`graph.json`, `graph-rag.json`, `letter.pdf`, `sources/source.json`, `CERTIFICATE.json` in `out/`, with root copies.

## Target app shape
- **Browser:** a Vue app (screens intake, rail, canvas, guide, activity, build), API-only: it holds no key and no authority, shows what the API returns.
- **Hidden logic:** probes, pure rules (scanNumerals, price gate, period gate, clock), the gate, compile and commit live behind the API in a shared package, the same logic this binary proves.
- **Light server:** private-memory assistance only: read and write the profile shelf (`memory_read`, `memory_write`), namespaced by app.
- **Never in the browser or on Linux:** an xAI call.

## Refuses
A numeral without a lock id; a price without a model file; an empty not-seen list; AVERAGE; WRITE_PUBLIC; a generated element marked as fact.

## Documentary state machine
Unbound -> Filling -> Proposal (helper Draft) -> Absence -> Ready -> Sealed. See [design/state-machine.md](design/state-machine.md).

24 questions, 10 required, 28 probes. Baseline: `APPENDIX/desk/docs` (read-only reference; nothing here was copied back).
