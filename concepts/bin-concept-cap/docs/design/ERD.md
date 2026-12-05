# ERD: Cap (generated from docs/schemas/graph.schema.json by inputs/make_docs.py)

The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

16 node kinds, 17 relation verbs, 7 forbidden relations. Every figure Cap prints is a node's `value` (a copy of one declared property) with `lockId` naming its certifying claim.

## Node kinds

| Kind | Collapses on | Fam | Share | Properties | Note |
|---|---|---|---|---|---|
| company | issuerId | fact | workspace | issuerId, entityId, legalName, workingName, incorporation, currency, authorizedByClass, asOf, trust | The issuer at one as-of date. issuerId is the room slug; only the API-owned entityId identifies it outside the room, never the name. Class anchor. |
| holder | holderId | pointer | workspace | holderId, holderKind, investedCapital, trust | A stockholder or instrument holder: fund, angel, syndicate, founder or employee. Person holders (founder, employee) are private-only and never cross. Carried from Update's investor. |
| security_class | classId | classification | workspace | classId, votesPerShare, protectiveVote, liqPrefMultiple, participation, seniority, originalIssuePrice, conversionPrice, trust | Common, Series Seed Preferred, Series Seed-1 (SAFE shadow series). Terms come only from an owner-locked charter extract; a missing page is Needs evidence. |
| holding | holdingId | measurement | workspace | holdingId, shares, ownershipFd, fdBasis, asOf, class, trust | One cap-table row: holder x class at as-of. shares is an integer from the owner-locked ledger export; ownershipFd is written only by cap.fd.compute (ban TYPE_FD) and always printed with fdBasis and asOf. |
| instrument | instrumentId | fact | workspace | instrumentId, kind, purchaseAmount, valuationCap, capBasis, discount, interestRate, dayCount, maturity, mfn, trust | An unconverted SAFE or convertible note. Listed unconverted unless an owner-locked scenario models it (ban CONVERT_SILENT). Terms are certified only against an owner-locked extract. |
| round | roundId | fact | workspace | roundId, closeDate, pricePerShare, newMoney, trust | A financing close, e.g. the Seed on 2026-03-20. |
| pool | poolId | measurement | workspace | poolId, reserved, outstanding, exercised, available, trust | The equity incentive plan reserve. reserved = outstanding + exercised + available (cap.pool.balance). |
| grant | grantId | fact | workspace | grantId, shares, strike, grantDate, vestStart, cliffMonths, forfeited, exercised, trust | An option or RSA grant to a person. Employee compensation: private-only, never crosses. |
| approval | approvalId | fact | workspace | approvalId, approvalHash, approvedOn, covers, trust | A board or stockholder consent covering a grant, issuance, pool change or instrument, pinned by the consent's document hash, or a typed Absence (board_approval_absent). |
| valuation | valuationId | measurement | workspace | valuationId, valuationDate, fmvPerCommon, appraiser, trust | A 409A report (the brief's valuation_409a; kinds take no digits in the MAPPING schema): valuation date and FMV per common share. Not the company valuation (organization.036 is rejected). Cap checks strike alignment and freshness; it gives no 409A or tax opinion. |
| scenario | scenarioId | classification | profile-only | scenarioId, kind, assumptions, lockedBy, lockedAt, trust | An owner-locked hypothetical (conversion or financing). A scenario is never a fact; every value modeled in it prints under SCENARIO. |
| evidence | sha256 | evidence | workspace | filename, sha256, origin, url, page, observedOn, trust | An uploaded document or export, pinned by sha256. origin owner, or tracn with a url. |
| statement | statementId | assertion | workspace | statementId, reported, ledger, delta, acknowledged, averaged, trust | A claim Cap compares against: the founder's spreadsheet, a deck FD %, a ledger row. Never written into FD; a mismatch is a CONTRADICTS edge. |
| packet | packetId | pointer | pointer | packetId, certificateId, asOf, trust | A sealed packet: this Cap packet, or a prior one Cap reconciles (VDR deal artifact, Update's carried holder values). Read-only memory. |
| question | qid + ccv | assertion | workspace | qid, ccv, answer, trust | One instance of a question callback (questions.catalog.json). |
| gap | gapId | gap | workspace | gapId, absenceCode, items, trust | A typed Absence or Needs-evidence item. |

## Relations

| Verb | Ends | Properties |
|---|---|---|
| HOLDS | holder to holding | asOf |
| OF_CLASS | holding to security_class |  |
| ISSUED_IN | holding or instrument to round | closeDate |
| GRANTED_FROM | grant to pool |  |
| GRANTED_TO | grant to holder |  |
| APPROVED_BY | grant or holding or instrument or pool or round to approval | approvalHash |
| PRICED_UNDER | grant to valuation | valuationDate |
| RANKS_ABOVE | security_class or instrument to security_class | seniority |
| CONVERTS_INTO | instrument to security_class | scenarioId |
| MODELED_IN | instrument or holding to scenario |  |
| SOURCED_FROM | holding or instrument or grant or approval or valuation or security_class or round or pool or statement to evidence | sha256, page |
| RECONCILES | packet to statement or packet | reported, ledger, delta |
| CONTRADICTS | statement or grant to holding or valuation | reported, ledger, delta, averaged, acknowledged |
| BLOCKED_BY | packet or holding or grant to gap | absenceCode |
| SUPERSEDES | holding to packet | asOf, certificateId |
| CONTAINS | packet to holding or instrument or grant or security_class or pool or gap |  |
| ANSWERS | evidence to question | ccv |
| AVERAGE | forbidden |  |
| WRITE_PUBLIC | forbidden |  |
| RESTATE_SILENT | forbidden |  |
| ESTIMATE | forbidden |  |
| CONVERT_SILENT | forbidden |  |
| TYPE_FD | forbidden |  |
| VALUE_OPINION | forbidden |  |

## PCVC dependencies

None. No Cap node or relation is filled by a PCVC helper (lookup or generative) in v1; `pcvcSavedWrites` is 0 and `originRejected` lists `pcvc`.

## Rules

- FD: ownershipFd = shares / FD, FD = issued + outstanding options + reserved-unissued pool (+ modeled conversions only under a locked scenario). Only cap.fd.compute writes it.
- Print: value is a node's one printed figure: a copy of one of its declared properties (holding shares, holder FD %, pool available, grant options outstanding, instrument amount, class preference, 409A FMV, statement reported), never a new datum. lockId names the intake claim whose Mode 1 certificate certifies it; the letter prints that certificate on the same line. value and lockId are shared spellings, so MAPPING covers the property they copy.
- Letter: The packet is a subset of the graph. Every printed numeral traces to a computed or extracted value (m2.numerals.scan).
- Memory: lineup ids whose share is workspace or pointer. Draft stays out. Scenario (profile-only) ids sit in omit.
