# Cap: lineup-review addendum (2026-10-04 PT)

<!-- Copied from plans/research/cap/LINEUP-2026-10-04.md (research pack addendum, 2026-10-04 PT) so the concept docs and the judges carry it. -->

Source: `plans/research/LINEUP-REVIEW-2026-10-04.md`, Cap row (line 56), the "what's left to differentiate on" list (lines 21-24) and the Week 1 order (lines 146-164). Web facts there were checked on 2026-10-04; Cap facts reuse INCUMBENT.md. Context for the builder and the judge panel; it does not block counting.

## 1. Scope focus: investor-read scope

What investors (and Mark, app 9) read from a cap table is **ownership per holding** (fully diluted, dated) plus the **liquidation-preference stack**. Mark needs the stack under the 2025 IPEV Valuation Guidelines (quarters starting on or after 2026-04-01): with non-pari-passu preferences or unconverted SAFEs a mark must name a scenario, OPM or hybrid method, or print Absence. Cap is mainly founder-side; its value to paying customers is as Mark's ownership input. Week 1 order: Map → Cap in investor-read scope → Mark.

Consequence for Cap: both are first-class sections of the sealed packet (letter.pdf `OWNERSHIP PER HOLDING`, `PREFERENCE STACK`; `packet-schema.json` sections), ahead of the other facts.

## 2. Pitch: migration does not validate

Pulley shuts down on **2026-12-08** and has a Carta migration partnership (TechCrunch, 2026-09-16, https://techcrunch.com/2026/09/16/pulley-a-carta-rival-is-shutting-down/). Moving platforms copies the table; it **does not validate it**: rows still do not tie to signed documents or board approvals. Cap imports the Carta or Pulley export and reconciles each holder row to a signed document hash or a typed Absence, keeps SAFEs unconverted unless a scenario is locked, and emits the preference stack.

## 3. Differentiators (lead with these, not "human in the loop")

Incumbents now ship human checkpoints and change logs (Visible Metric Approval Workflows 2026-02-20, Affinity Ascend 2026-07-22, Standard Metrics valuation change log), so a human sign-off is not a differentiator. What is left:

- a **portable, independently verifiable sealed packet** that an auditor or LP can check outside the vendor;
- **typed Absence** (a missing document is a typed fact, never a blank);
- **cross-app reconciliation**: Cap ownership feeds **Mark** (9), **Waterfall** (32) and **Syndicate** (25, re-scoped to the Investor Syndicate view), so ownership in each equals Cap's dated, certified number.

Waterfall (32) is now in wave 1 and builds on Cap: Cap ships the stack, Waterfall computes the payouts (decision D1).
