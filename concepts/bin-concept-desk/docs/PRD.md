# bin-concept-desk — plan and PRD

## Problem
A desk note mixes locked figures, unlocked numbers, and helper output. Without a binary that says which is which, a browser app has to trust its own state.

## Solution
One Mode 1 binary per app concept. It certifies each intake claim against a pinned source, scores the room ERD, and seals a pack whose facts are only certified elements. The browser app shows what the API returns; the API runs the logic this binary proves.

## Incumbent and deliverable
- **Incumbent (planner's assignment, registry app 3):** research management systems, Bipsync and SS&C Tamale RMS. The baseline names the artifact (an analyst desk note), not a product, so the incumbent's feature set is not verified in this folder.
- **Their deliverable:** a stored research note with its attachments, inside the vendor.
- **Desk's deliverable:** the same note, sealed. Every figure in it is locked to a source or printed as a typed gap; the price row prints Absence unless a model file locks it; the pack verifies outside the app (`bin-concept-desk verify-pack`; tamper fails closed).
- **Where it beats the incumbent, specifically:** (1) a numeral without a lock fails compile instead of reading as fact; (2) a view that contradicts the filing keeps both ends (CONTRADICTS kept) instead of overwriting; (3) a reviewer checks the pack's hashes without access to the vendor.

## What success looks like (on the synthetic fixture)
- The locked metric is certified: `desk.c1` (1,250,000 USD, pinned dataset sha256 in `inputs/feeds.json`).
- The view's unlocked 1,500,000 is refused: `desk.c3` is refuted and the numeral law (`desk.c9`) drops it from the FACTS section.
- No model file is locked, so the price row is Absence `price_unlocked` (APP-MATRIX golden path).
- A filing dated after the cut-off is refused (`desk.c11`), an AVERAGE edge is refused (`desk.c10`).
- The sealed pack verifies; the tamper copy fails closed (`out/mode4/READINESS.json`, I4).

## Investor questions
| Question | Answer | Status |
|---|---|---|
| Why now? | The sealed-pack format (room-kernel certificate spec v2) lets a note travel with its own proof; the research systems store notes, they do not seal them. | argument, not market data |
| Why this wedge? | The price row: no price target without a locked model file is a rule a reviewer can check on every note. | design choice |
| Who pays, how much? | Buy-side research teams (analyst, thesis steward, reviewer). No price is stated. | unproven |
| What is defensible? | The certificates and the cross-app reuse: locked measures feed Comps and the view feeds Thesis (registry `submits_to`). | partly proven (certificates on the fixture) |
| First aha, how fast? | The first compile that refuses an unlocked numeral, on the first note. | fixture only |
| What must be true? | Analysts accept being refused; a reviewer actually checks packs. Neither is tested with a user. | unproven |

## Who answers
The analyst answers only when memory, the circuits and the lookup cannot. Every Desk probe tries core memory first, so under the question contract no question is owner-only and the catalog (`schemas/questions.catalog.json`, 24 questions) marks none as a callback question to the analyst; the face still shows every slot. Three face slots (recommendation, contradiction with the filing, what would falsify) have no probe in the baseline catalog: the owner's text arrives in the intake and compile checks it (numeral law, view number, CONTRADICTS kept).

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
