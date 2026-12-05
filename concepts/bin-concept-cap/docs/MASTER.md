# MASTER: Cap

The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

## What this room is for

Answering "who owns what, fully diluted, as of the cutoff, and which uploaded figures disagree?" with figures a reader can trace to a certificate.

## Who types, and who looks

The owner uploads and answers the four visible questions (cap.q.ledger_lock, cap.q.board_approval, cap.q.contradiction_ack, cap.q.conversion_scenario). Readers look; nobody else writes.

## Private context

Holders, grants, approvals and the scenario are private (profile-only or workspace). Nothing is written public (ban WRITE_PUBLIC).

## The face

`schemas/packet-schema.json` (`tracn.cap.face`): 12 slots, 10 required.

## Invariant

FD = issued + outstanding options + unissued pool, computed only by `cap.fd.compute`. SAFEs and the note stay unconverted unless the owner locks a scenario.

## What is not here

Payout waterfalls (app #32), legal or valuation opinions, and a stock ledger of record.
