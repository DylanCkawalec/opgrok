# APP-MATRIX: Cap

The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

## Utility

One sealed packet per as-of date that says who owns what, fully diluted, and which uploaded figure disagrees with a signed document. On Ferrow at 2026-09-30 the computed fully diluted count is 17,655,555 shares; the uploaded cap table v7 says 18,264,367 because it counts the bridge SAFE as converted.

## Graph lineup

See `design/ERD.md` and `PACK.md` (spine, support, gaps, omit).

## What the owner understands

Every figure names the certificate that holds it. A contradiction is shown with both sides, never averaged. A missing document is a typed Absence, not a zero.

## Golden path

Upload the ledger export, charter, equity plan, board consents, 409A reports and instruments -> Cap computes and certifies -> the owner answers the visible questions (supersede a ledger row by its notice, name a board consent, acknowledge a contradiction) -> seal.

## Functions

`bin-concept-cap derive | build | certify | circuits | trace | question-tokens | verify-pack` (see `schemas/BINARY.md`).

## Types

16 node kinds and 17 verbs (`design/ERD.md`); 7 bans (`schemas/bans.json`).

## Checksum events

Each upload's sha256 (feeds.json), each certificate's sha256 (INDEX.json), the derived table's sha256, and the pack certificate (CERTIFICATE.json).

## AI in the loop

None. Cap makes no model call and has no PCVC helper; no probe routes to external-source or m3-generation.

## Assumptions the system will not fill

A share count, a percentage, a price, a conversion, a preference term, or a board approval that no document shows.

## Guide: the 12 slots

1. **As-of date** (required): asOf on company, every Saved figure dated on or before it
2. **Evidence cutoff** (required): cutoff on the room; no locked element dated after it
3. **Ledger holdings** (required): every holding row SOURCED_FROM an owner document with sha256
4. **Exercise rows** (required): a row that disagrees with its signed notice is superseded by the owner, dated
5. **Equity plan pool** (required): reserved = outstanding + exercised + available (cap.pool.identity)
6. **Grants and approvals** (required): every grant APPROVED_BY a board consent, or a typed Absence
7. **409A in effect** (required): every grant PRICED_UNDER the 409A in effect on its grant date
8. **SAFEs and notes** (required): purchase amount, cap, discount and status from the instrument documents
9. **Preference stack** (required): each class's preference from the charter, or Needs evidence
10. **Fully diluted count** (required): FD = issued + outstanding options + unissued pool; only cap.fd.compute writes it
11. **Uploaded cap table** (optional): any uploaded FD that disagrees is shown as CONTRADICTS, never averaged
12. **Conversion scenario** (optional): Draft until the owner locks it; profile-only; nothing converts silently

## Final layer

The letter (`letter.pdf`) and the sealed pack in `docs/out/`.
