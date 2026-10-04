---
doc_id: UPD-101
title: "Update — owner briefing"
status: supporting
authority: explains MASTER.md (UPD-100) to the founder; no rule lives only here
layer: product
tags: [briefing, owner, investor, lp]
summary: "One page for the founder: the problem, what you do each period, what each reader gets, what happens when a figure was wrong."
references: [UPD-100, UPD-102, UPD-103]
---

# Update — owner briefing

## The problem
Your investor update is your word. The KPI table is typed by hand, a correction is invisible, and the ARR in the update may not be the ARR your investors saw in the VDR at the close. Each fund retypes it for its LPs. Nobody can check any of it, and every retyping is a chance to be wrong in public.

## What you do each period (about ten minutes)
1. **Lock your exports.** Drop the bank, billing, GL, HRIS and CRM export. The room pins its sha256; you lock it.
2. **Read what computed itself.** MRR, ARR, revenue, growth, cash, burn, runway and headcount are derived and certified. Anything missing says *Needs evidence*, with the file it needs.
3. **Acknowledge every difference.** If your draft, the last update, or the VDR packet disagrees with the ledger, both figures print with the delta. You acknowledge; nothing is averaged.
4. **Answer and ask.** Answer investor questions once (they are remembered). Move each ask: open, in progress, fulfilled, withdrawn, or carried to next period.
5. **Build and seal.** The gate says what is left. When it is green, seal.

## What each reader gets
| Reader | Sees |
|---|---|
| Each investor of record | the certified KPIs, the trends, every kept contradiction, your answers, your asks, and **only their own** stake and open questions |
| Each fund's LPs | the fund's roll-up row from the same certified figures, with counts of conflicts and gaps |
| An observer | the certified KPIs and the kept contradictions; no holdings, no asks |
| You | everything, including every blocker |

## When a sealed figure was wrong
You do not edit it. You seal **version 2** of the same period: it pins version 1, prints each restatement (was, now, delta), and asks you to acknowledge each. Your investors see both versions on the record.

## What the room refuses
A figure no certificate backs; a chart bar that is not the certified KPI; an average of two figures; a silent edit; a helper-made number; a hedge word in a figure line; anyone but you acknowledging, restating or locking.

## How this concept proves it
`concepts/bin-concept-update/build.sh` regenerates the synthetic inputs, re-derives the KPIs, certifies 83 claims, seals the packet and views, runs eight smoke paths (including a drifted canvas value and a forged acknowledgement, both of which must stop), the S0 suite and Mode 4. `bin-concept-update trace <id>` explains any fact. Beside the APPENDIX rooms: same trust states, same pack members, same bans discipline; the baseline is read, never written.
