---
doc_id: UPD-403
title: "BEHAVIOR — Update"
status: canonical
authority: the room's behavior; the binary's blocker strings are the source of the error copy (section H)
layer: design
tags: [behavior, goals, room-states, actions, scenarios, pcvc, errors]
summary: "The owner's five goals, every room state with its enabling fact, the action catalog U1–U22 with what the API writes and what PCVC may do, sample scenarios, what PCVC may not do, and error copy keyed to each blocker prefix, each with the next step that clears it."
references: [UPD-100, UPD-103, UPD-404, UPD-402, UPD-020]
---

# Behavior — Update

## A. Goals the owner has
1. **Send an update I will stand behind**, without retyping a figure.
2. **Show every change as a change**: against my draft, the last update, and the VDR packet.
3. **Give each reader only what is theirs**: each investor their own stake; each fund its own row.
4. **Fix a sealed mistake in public**, not in silence.
5. **Spend less time than the email took.**

If a control does not serve one of those five, it does not ship.

## B. Room-level states
| State | Enabling fact | Owner may |
|---|---|---|
| Unbound | room exists; period, cadence, cut-off or audience missing | bind |
| Filling | bound; some required slot unresolved | lock exports, answer, ask, mark Absence, ask the helper |
| Proposal | a helper Draft is open | keep as Draft, dismiss |
| Conflict | a CONTRADICTS edge or a restatement is unacknowledged | acknowledge |
| Absence | a required slot is Needs evidence | attach evidence, or type an Absence where allowed |
| Ready | the 8-term gate is true | build, seal |
| Stopped | Compile ran and the gate was false (`STOP.json`) | fix the named blockers, compile again |
| Sealed | the packet and pack are sealed | read views; open the next period; supersede |
| Superseded | a later version of the same period sealed | read only (both versions stay on the record) |

Any write in a non-sealed room returns it to Filling and invalidates the last compile. A sealed room is never written; a correction is U17 (supersede).

## C. Slot-level states
`Needs evidence → Draft → Saved`, or `→ Absence` (typed code), or `Conflicted` (a CONTRADICTS edge on the slot's node until acknowledged). Resolved ≜ Saved ∨ Absence. See [state-machine.md](state-machine.md) for the axioms and theorems.

## D. Action catalog
| # | Owner does | Screen shows next | API writes | PCVC |
|---|---|---|---|---|
| U1 | Onboards from a sealed VDR artifact | Draft prefill: issuer, first period, cadence, holders | room seed | none |
| U2 | Binds period, cadence, cut-off, audience | slots 01–05 Saved | room binding | none |
| U3 | Drops an export | the file with its sha256; Needs evidence rows that it can resolve | pinned feed | none |
| U4 | Locks the ledger export (full owner) | KPIs derive and certify | lock note | none |
| U5 | — (Derive runs) | each KPI Saved with its certificate, or Needs evidence | derived rows + envelopes | none |
| U6 | Types draft figures | each agrees, or a CONTRADICTS pair with the delta | statement nodes | none |
| U7 | Acknowledges a contradiction (full owner) | the pair stays, marked acknowledged | ack note | none |
| U8 | Marks an Absence | the slot shows the code; resolved | absence note | none |
| U9 | Answers an investor question | answered; remembered for next period | answer note (quoted verbatim) | none |
| U10 | Opens an ask | ask card `open` | ask notes | none |
| U11 | Moves an ask | `in_progress`, `fulfilled` / `withdrawn` (closedIn), or `carried` (carriedFrom) | ask status notes | none |
| U12 | Asks for an FX reference | a Draft pointer with coverage | coverage record | lookup (p.12) |
| U13 | Asks for a public milestone pointer | a Draft pointer | coverage record | lookup (p.27) |
| U14 | Asks for a benchmark | context only, Draft | coverage record | lookup (p.38) |
| U15 | Asks for highlights / lowlights prose | kept and rejected sentences | narrative draft | generative (p.31, p.32) |
| U16 | Builds | the gate with every blocker, or Ready | compile run | none |
| U17 | Supersedes a sealed packet (full owner) | version n+1 in Filling; the restatements list | supersede notes | none |
| U18 | Acknowledges a restatement (full owner) | restatement marked acknowledged | restate note | none |
| U19 | Seals | the packet hash; the views per reader | packet, views, pack | none |
| U20 | Opens a reader view | exactly what that reader will see | — (read) | none |
| U21 | Opens the next period | a new room; the sealed packet recalled by hash | room binding | none |
| U22 | Traces a figure | which binary, which claim, which bytes | — (read) | none |

## E. Sample scenarios
- **Happy (`scenarios/happy`).** U2 → U4 → U5 → U16 → U19: sealed, no contradictions.
- **The helper helps (canonical).** U15 returns ten sentences; numerals.scan keeps seven; the three rejected are listed with the figure that cited nothing.
- **Conflict (canonical).** U6 runway 18.0 vs 15.8; prior and VDR checks add three more; U7 ×4; U16 Ready.
- **Correction (`scenarios/restated`).** A deposit counted on 2026-09-30 bounced; U17 pins v1, the compile lists cash −$45,000 and runway −0.1; U18 ×2; U19 seals v2.
- **Forged acknowledgement (`smoke forged`).** `investor_relations` writes `restate.cash`; U16 stops with `permissions:`.
- **Offline helper (designed, not exercised here).** No PCVC is reachable: U12–U15 return `failure` coverage. Every PCVC probe has an owner-note rung (p.12 on the required cash slot falls back to the owner note), so the gate never depends on the helper; on Linux the helper is never called live in any scenario.

## F. PCVC may not
- write a number, a Saved value, or a `p.value`;
- create a kpi, statement, or forecast node (ESTIMATE is forbidden);
- acknowledge, restate, supersede or lock anything;
- see the ledger rows or a holder's stake (it gets the Saved displays it may cite, nothing else);
- reach an owner-origin probe;
- keep a sentence whose figure is not the display of a cited Saved node.

## G. Outputs vs governed output
Outputs are what the compile writes: the packet, its CSV and PDF, the views, the LP roll-up, the STOP record. The **governed output** is only the sealed packet and the pack; views and the PDF are projections of it and carry its `contentHash`. Proposed junk rule (not enforced by a check today): a file in `out/` that no check reads should be deleted or listed in `INDEX.json`.

## H. Error copy
Each line is keyed to the binary's blocker prefix (SEARCH-MATRIX §7), so the screen and the STOP record say the same thing. Every message says what happened and the next step that clears it, so a blocker reads as the last thing between the founder and a defensible packet.

| Condition (blocker prefix) | Screen |
|---|---|
| `slot.NN…: … is Needs evidence` | "{Slot} needs evidence. Attach {export} and it will certify, or, if the slot allows it, mark it absent with a code." |
| `slot.19_conflicts.acknowledged: … is not acknowledged` | "{Edge}: {reported} vs {ledger} ({delta}). Acknowledge it and both figures print side by side, so your investors see the difference with your word on it." |
| `slot.19_conflicts.acknowledged: … has no CONTRADICTS edge` | "A mismatch has no conflict record yet. Rebuild the graph and it will appear here for you to acknowledge; nothing is averaged in the meantime." |
| `slot.17_prior.reconcile: restatement of … is not acknowledged` | "{KPI} changed from {was} to {now} since version {n}. Acknowledge the restatement and both versions stay on the record with the reason." |
| `slot.21_asks:` | "Ask {id}: {lifecycle rule}. Fix the status, carriedFrom or closedIn and build again." (e.g. "carried asks name the period they came from") |
| `slot.26_questions.questions: … uncited figure` | "Your answer to {question} has a figure that cites nothing. Cite the KPI it comes from, or remove the figure, and the answer will be kept." |
| `crosscheck:` | "{Node} shows {value} but its certificate says {certified}. The certificate is the figure of record: correct the canvas value and build again." |
| `permissions:` | "{Note} was written by {role}. Only the full owner can acknowledge, restate, supersede or lock; ask the full owner to write it, and the room will accept it." |
| `history: … hash` | "The pinned hash does not match version {n}'s bytes. Pin the sealed bytes of version {n} and try again; version {n} is untouched." |
| `history: … same period` | "A version supersedes only the same period ({old} vs {current}). For a new period, open the next room instead." |
| `history: only a sealed packet` | "Only a sealed packet can be superseded. Seal this version first, or keep editing it while it is still open." |
| `chart:` | "The {KPI} chart does not end at the certified figure. Regenerate it from the locked ledger and it will match." |
| `graph:` | "The graph is not sound (dangling edge or duplicate id). Fix the named edge or id and build again; nothing seals until then." |
| derive drift (`VERIFY FAIL: derived table drift`) | "The KPI table changed since it was pinned. Re-derive from the locked exports to refresh it; nothing is patched by hand." |
| late export (cut-off) | "This file is dated after the cut-off {date}, so it belongs to the next period. Attach it in the next period's room; this period stays as of its cut-off." |

## Lineup
`out/graph.json` carries `lineup`; every entry is an id: spine 23 (the FACTS and CONTRADICTS lines of the letter), support 39, gaps 1, omit 27, bans 0. Draft stays out of the spine. The parity check notes that `lineup.support` holds edge ids as well as node ids (D-6, informational only), as desk does.
