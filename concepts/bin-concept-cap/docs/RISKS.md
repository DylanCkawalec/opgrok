<!-- Source: plans/research/cap/RISKS.md (accepted research brief, 2026-10-04 PT), copied verbatim for bin-concept-cap. -->

# Cap: legal and accuracy risks, and what must never be claimed

Cap is software that **checks a company's own records against its own signed documents**. It is not counsel, an appraiser, a transfer agent or an auditor. Each risk below names the guard that enforces it.

## What success looks like

- No Cap output can be read as legal, tax or valuation advice, or as the official stock ledger.
- Every number in the PDF traces to a certified computation or an owner-locked extract (`m2.numerals.scan`).
- Nothing private leaves Postgres.

## 1. Never claim (ban list, enforced by `m2.ban.scan` and the copy review)

| Never say | Why | Say instead |
|---|---|---|
| "official stock ledger", "system of record", "transfer agent" | Under DGCL §219(c) the corporation's **stock ledger** is the only evidence of the stockholders entitled to vote. §224 lets the company keep records electronically or on a distributed ledger. Cap certifies a *copy* against documents and is not that ledger. Carta and Pulley are SEC-registered transfer agents (https://carta.com/pricing/ · https://help.pulley.com/en/articles/5407486-when-do-we-need-a-transfer-agent). Cap is not. | "reconciled against the documents you locked, as of <date>" |
| "valid", "compliant", "clean", "correct", "audit-ready", "legally accurate" | A software transfer doesn't validate a cap table; reconciliation against executed agreements and board approvals does (https://pulleyclients.com/). Even then, legal validity is counsel's call. | "every row matched its document" / "N findings, M acknowledged" |
| "409A compliant", "safe harbor", "fair market value" as Cap's opinion | Under 26 CFR 1.409A-1(b)(5) the exercise price may not be below FMV at grant. A valuation is presumed reasonable only under listed conditions (e.g. an independent appraisal within 12 months, not ignoring material later information). Whether those hold is a tax judgment (https://www.law.cornell.edu/cfr/text/26/1.409A-1). | "strike is below the FMV in the 409A dated <d>" / "409A predates a recorded priced round" (a flag) |
| A typed "fully diluted %" | FD depends on the denominator (pool in or out, conversions modeled or not). That's why the deck said 19.76% and the computed value is 16.99% (P6). | `ownershipFd` from `cap.fd.compute`, always printed with `fdBasis` and `asOf` |
| A SAFE or note "converted" outside a locked scenario | SAFEs are non-equity line items until they convert (https://carta.com/learn/startups/fundraising/convertible-securities/safes/). Conversion depends on the next round's terms. | Listed unconverted, with terms. Pro forma only under "SCENARIO: <assumptions>". |
| An exit payout or "what you'd get" | That's a scenario, not a price (registry app #26 Exit Ready). Payouts are app #32 Waterfall's job. | The preference stack with its sources |
| Generic SAFE or note math as if it applied to *this* instrument | Terms vary: pre vs post-money cap, discount, MFN, interest, day count, and the cap denominator definition (YC forms https://www.ycombinator.com/documents; the Carta pre/post explainer above) | Math only from the owner-locked extract of *this* document. Silent terms → typed Absence. |

## 2. Accuracy pitfalls (and the circuit that catches each)

1. **Option-pool shuffle.** The YC post-money cap excludes a pool increase made in connection with the financing. Counting it under-converts the SAFE. Guard: `cap.safe.convert` follows the extract's Company Capitalization definition.
2. **Pre- vs post-money cap confusion.** Guard: the `capBasis` term is required from the extract; Absence blocks the conversion.
3. **Rounding.** Documents may not state a rounding rule. Guard: recorded issuances are accepted as floor or ceil of the exact value. A scenario never invents a rule; it prints the exact value and the rule used.
4. **Note interest.** Day count and simple vs compound must come from the note. Guard: `cap.note.convert` blocks on Absence.
5. **Stale 409A after a material event** (Carta: FMV leaves safe harbor at the earlier of 12 months or a material event, https://carta.com/learn/startups/equity-management/409a-101/). Guard: `cap.409a.freshness` flags it and never concludes.
6. **Unapproved grants.** These are the NASPP red flags (https://www.naspp.com/blog/private-company-cap-table-due-diligence). Guard: `cap.approval.cover` → q6. A grant without approval prints Absence. Cap never removes the grant.
7. **Two versions of the cap table.** Guard: q2 requires the owner to pin one, and q7 never averages (`AVERAGE` ban).
8. **Ledger vs documents.** Guard: `cap.ledger.reconcile`. The document wins only when the owner supersedes it (q7).
9. **Migration artifacts** (Pulley → Carta or others, before 12/8/2026; https://pulley.com/). Exports can drop history or terms. Guard: every row must cite evidence, or it's a gap.
10. **Precision drift between apps.** The VDR prints 1 dp, Cap computes exactly. Guard: `cap.vdr.reconcile` checks a < 0.05pp tolerance. Update's carry is superseded with dated values, never overwritten silently (`RESTATE_SILENT` ban).

## 3. Data trust and privacy

- **"It is our customers' data, not ours."** That's Carta's CEO after the January 2024 secondaries incident (https://henrysward.medium.com/should-carta-facilitate-secondary-trading-c319e0c9f080 · https://techcrunch.com/2024/01/08/after-taking-credibility-hit-carta-announces-it-is-exiting-the-secondaries-business-we-have-decided-to-prioritize-trust/). Cap's architectural answer:
  - private memory lives only in Postgres, with contract fields `origin_kind`, `trust_state`, `firstPartyAttestation`, `extraction` and `privateInfluenced: true`;
  - nothing goes to Neo4j, which holds PCVC public feeds only, and Cap declares none;
  - no dispatch;
  - `pcvcSavedWrites` = 0.
- **PII.** Employee and founder holdings are compensation data. Person holders are private-only and never cross. The fixture uses ids (`h.emp-1` and so on), not names.
- **Entity identity.** The API owns `entityId`. A holder or company is never matched by name or domain, and a PCVC `candidateId` is not an entity id.
- **Readers see only their slice.** An investor of record sees their own row + totals. Fund analysts get `ownershipFd` per holding for Mark. LPs see only look-through through the fund's Update `lp_report`. *(This needs room-shell share modes: `workspace | profile-only | pointer`.)*
- **tracn-origin sources need a URL.** Owner uploads are `origin: owner` with a sha256. Any public reference (e.g. a YC form version) is `origin: tracn` with its URL.

## 4. Product and legal-adjacent risks

| Risk | Mitigation |
|---|---|
| A founder treats the packet as a legal opinion in diligence | Every page footer: "Reconciliation of company records against documents locked by the owner on <date>. Not legal, tax or valuation advice. Not the company's stock ledger." |
| Counsel disputes an extract | The extract is owner-locked with a quote (12–240 chars, verbatim, `m2.quote.in_bytes`). Disputes go through q7 supersede, never an edit. |
| Cap is mistaken for a Carta or Pulley replacement as a *platform* | Positioning: Cap replaces the **cap-table-of-record export** (summary + ledger + pro forma), not issuance or TA services. See INCUMBENT.md §3. |
| A naming collision on "Cap" in diligence documents | Always "Cap certificate packet <packetId>". |
| SYNTHETIC fixture names mistaken for real firms | Every fixture file carries `"synthetic": true`, and the PDF watermarks SYNTHETIC. |

## 5. Market context

- Pulley, a Carta rival, is shutting down (TechCrunch, 2026-09-16: https://techcrunch.com/2026/09/16/pulley-a-carta-rival-is-shutting-down/). Founders on Pulley are moving their cap tables before it closes (INCUMBENT.md; RISKS.md §2 item 9 dates the deadline 12/8/2026). Risk 9 above (migration artifacts) is why every Cap row must cite evidence or be a gap.
