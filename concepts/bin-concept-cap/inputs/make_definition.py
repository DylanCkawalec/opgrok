#!/usr/bin/env python3
"""Writes Cap's grammar from one table (deterministic, standard library only):
docs/schemas/graph.schema.json, entities.csv, relations.catalog.csv, bans.json.
Source: /workspace/bot/plans/research/cap/GRAPH-SKETCH.md (16 node kinds, 17 verbs, 7 bans)
and QUESTIONS.md (the properties each question reads or writes).
Run from anywhere: python3 concepts/bin-concept-cap/inputs/make_definition.py"""
import csv, io, json
from pathlib import Path

DOCS = Path(__file__).resolve().parent.parent / "docs" / "schemas"

# kind: (collapse, fam, share, properties, note)
NODES = {
    "company": ("issuerId", "fact", "workspace", ["issuerId", "entityId", "legalName", "workingName", "incorporation", "currency", "authorizedByClass", "asOf", "trust"],
                "The issuer at one as-of date. issuerId is the room slug; only the API-owned entityId identifies it outside the room, never the name. Class anchor."),
    "holder": ("holderId", "pointer", "workspace", ["holderId", "holderKind", "investedCapital", "trust"],
               "A stockholder or instrument holder: fund, angel, syndicate, founder or employee. Person holders (founder, employee) are private-only and never cross. Carried from Update's investor."),
    "security_class": ("classId", "classification", "workspace", ["classId", "votesPerShare", "protectiveVote", "liqPrefMultiple", "participation", "seniority", "originalIssuePrice", "conversionPrice", "trust"],
                       "Common, Series Seed Preferred, Series Seed-1 (SAFE shadow series). Terms come only from an owner-locked charter extract; a missing page is Needs evidence."),
    "holding": ("holdingId", "measurement", "workspace", ["holdingId", "shares", "ownershipFd", "fdBasis", "asOf", "class", "trust"],
                "One cap-table row: holder x class at as-of. shares is an integer from the owner-locked ledger export; ownershipFd is written only by cap.fd.compute (ban TYPE_FD) and always printed with fdBasis and asOf."),
    "instrument": ("instrumentId", "fact", "workspace", ["instrumentId", "kind", "purchaseAmount", "valuationCap", "capBasis", "discount", "interestRate", "dayCount", "maturity", "mfn", "trust"],
                   "An unconverted SAFE or convertible note. Listed unconverted unless an owner-locked scenario models it (ban CONVERT_SILENT). Terms are certified only against an owner-locked extract."),
    "round": ("roundId", "fact", "workspace", ["roundId", "closeDate", "pricePerShare", "newMoney", "trust"],
              "A financing close, e.g. the Seed on 2026-03-20."),
    "pool": ("poolId", "measurement", "workspace", ["poolId", "reserved", "outstanding", "exercised", "available", "trust"],
             "The equity incentive plan reserve. reserved = outstanding + exercised + available (cap.pool.balance)."),
    "grant": ("grantId", "fact", "workspace", ["grantId", "shares", "strike", "grantDate", "vestStart", "cliffMonths", "forfeited", "exercised", "trust"],
              "An option or RSA grant to a person. Employee compensation: private-only, never crosses."),
    "approval": ("approvalId", "fact", "workspace", ["approvalId", "approvalHash", "approvedOn", "covers", "trust"],
                 "A board or stockholder consent covering a grant, issuance, pool change or instrument, pinned by the consent's document hash, or a typed Absence (board_approval_absent)."),
    "valuation": ("valuationId", "measurement", "workspace", ["valuationId", "valuationDate", "fmvPerCommon", "appraiser", "trust"],
                       "A 409A report (the brief's valuation_409a; kinds take no digits in the MAPPING schema): valuation date and FMV per common share. Not the company valuation (organization.036 is rejected). Cap checks strike alignment and freshness; it gives no 409A or tax opinion."),
    "scenario": ("scenarioId", "classification", "profile-only", ["scenarioId", "kind", "assumptions", "lockedBy", "lockedAt", "trust"],
                 "An owner-locked hypothetical (conversion or financing). A scenario is never a fact; every value modeled in it prints under SCENARIO."),
    "evidence": ("sha256", "evidence", "workspace", ["filename", "sha256", "origin", "url", "page", "observedOn", "trust"],
                 "An uploaded document or export, pinned by sha256. origin owner, or tracn with a url."),
    "statement": ("statementId", "assertion", "workspace", ["statementId", "reported", "ledger", "delta", "acknowledged", "averaged", "trust"],
                  "A claim Cap compares against: the founder's spreadsheet, a deck FD %, a ledger row. Never written into FD; a mismatch is a CONTRADICTS edge."),
    "packet": ("packetId", "pointer", "pointer", ["packetId", "certificateId", "asOf", "trust"],
               "A sealed packet: this Cap packet, or a prior one Cap reconciles (VDR deal artifact, Update's carried holder values). Read-only memory."),
    "question": ("qid + ccv", "assertion", "workspace", ["qid", "ccv", "answer", "trust"],
                 "One instance of a question callback (questions.catalog.json)."),
    "gap": ("gapId", "gap", "workspace", ["gapId", "absenceCode", "items", "trust"],
            "A typed Absence or Needs-evidence item."),
}
# verb: (ends, properties, lock, note)
EDGES = {
    "HOLDS": ("holder to holding", "asOf", "owner-locked ledger export", "Holder of one cap-table row."),
    "OF_CLASS": ("holding to security_class", "", "owner-locked ledger export", "Share class of the holding."),
    "ISSUED_IN": ("holding or instrument to round", "closeDate", "closing schedule extract", "The financing a holding or instrument came from."),
    "GRANTED_FROM": ("grant to pool", "", "plan extract", "A grant draws on the pool."),
    "GRANTED_TO": ("grant to holder", "", "grant extract", "The person a grant was made to (private)."),
    "APPROVED_BY": ("grant or holding or instrument or pool or round to approval", "approvalHash", "consent extract", "The consent covering the item; absent means a typed Absence."),
    "PRICED_UNDER": ("grant to valuation", "valuationDate", "409A extract", "The 409A in effect on the grant date (latest valuationDate on or before grantDate)."),
    "RANKS_ABOVE": ("security_class or instrument to security_class", "seniority", "charter extract", "Preference stack order."),
    "CONVERTS_INTO": ("instrument to security_class", "scenarioId", "owner-locked scenario", "Only inside a locked scenario (ban CONVERT_SILENT)."),
    "MODELED_IN": ("instrument or holding to scenario", "", "owner-locked scenario", "What a scenario models."),
    "SOURCED_FROM": ("holding or instrument or grant or approval or valuation or security_class or round or pool or statement to evidence", "sha256, page", "evidence sha256", "Every certified value cites its document."),
    "RECONCILES": ("packet to statement or packet", "reported, ledger, delta", "cap.vdr.reconcile / cap.statement.diff", "Agreement within the stated tolerance."),
    "CONTRADICTS": ("statement or grant to holding or valuation", "reported, ledger, delta, averaged, acknowledged", "circuit finding", "Two records disagree. Never averaged (ban AVERAGE)."),
    "BLOCKED_BY": ("packet or holding or grant to gap", "absenceCode", "circuit finding", "What blocks the seal, or a typed Absence printed on the packet."),
    "SUPERSEDES": ("holding to packet", "asOf, certificateId", "owner answer (q7) or cap.vdr.reconcile", "Dated Cap value replaces a carried value; never silent (ban RESTATE_SILENT)."),
    "CONTAINS": ("packet to holding or instrument or grant or security_class or pool or gap", "", "seal", "Packet members."),
    "ANSWERS": ("evidence to question", "ccv", "owner answer", "The document or answer that resolved a question."),
}
BANS = ["AVERAGE", "WRITE_PUBLIC", "RESTATE_SILENT", "ESTIMATE", "CONVERT_SILENT", "TYPE_FD", "VALUE_OPINION"]
BAN_NOTES = {
    "AVERAGE": "Two records of one legal fact are never split or averaged (carried from Update).",
    "WRITE_PUBLIC": "Private memory never reaches Neo4j or any public store (carried from Update).",
    "RESTATE_SILENT": "A carried value is superseded with a dated value, never overwritten silently (carried from Update).",
    "ESTIMATE": "No estimated share count, price or percentage (carried from Update).",
    "CONVERT_SILENT": "An instrument counted in FD outside a locked scenario.",
    "TYPE_FD": "An FD % written by anything but cap.fd.compute.",
    "VALUE_OPINION": "Any statement that a price or FMV is fair or correct.",
}


def graph_schema():
    return {
        "kind": "tracn.cap.graph-schema",
        "record": {"node": ["id", "k", "fam", "trust", "share", "key", "p"], "edge": ["id", "v", "from", "to", "fam", "p"],
                   "lineup": ["spine", "support", "gaps", "bans", "omit"], "events": ["n", "h", "ref"]},
        "trust": ["Saved", "Draft", "Needs evidence", "Absence"],
        "famNode": ["fact", "measurement", "classification", "pointer", "evidence", "assertion", "gap", "ban"],
        "famEdge": ["spine", "support", "gate"],
        "shareValues": ["workspace", "profile-only", "pointer"],
        "sharedSpellings": ["sha256", "absenceCode", "share", "fam", "lineup", "asOf", "fdBasis", "ownershipFd", "value", "lockId"],
        "nodeKinds": list(NODES),
        "edgeVerbs": list(EDGES),
        "nodeProperties": {k: {"collapse": c, "fam": f, "properties": p, "share": s, "note": n} for k, (c, f, s, p, n) in NODES.items()},
        "edgeProperties": {**{v: {"ends": e, "properties": p} for v, (e, p, _, _) in EDGES.items()},
                           **{b: {"ends": "forbidden", "properties": ""} for b in BANS}},
        "forbiddenRelations": BANS,
        "forbiddenKinds": [],
        "originAllowed": ["owner", "tracn"],
        "originRejected": ["model", "pcvc"],
        "letterRule": "The packet is a subset of the graph. Every printed numeral traces to a computed or extracted value (m2.numerals.scan).",
        "printRule": "value is a node's one printed figure: a copy of one of its declared properties (holding shares, holder FD %, pool available, grant options outstanding, instrument amount, class preference, 409A FMV, statement reported), never a new datum. lockId names the intake claim whose Mode 1 certificate certifies it; the letter prints that certificate on the same line. value and lockId are shared spellings, so MAPPING covers the property they copy.",
        "project": "project(graph) walks lineup and fails when a printed id is missing from nodes or edges.",
        "memory": "lineup ids whose share is workspace or pointer. Draft stays out. Scenario (profile-only) ids sit in omit.",
        "helperRule": "A helper return is Draft. It is not an edge until the owner locks it.",
        "fdRule": "ownershipFd = shares / FD, FD = issued + outstanding options + reserved-unissued pool (+ modeled conversions only under a locked scenario). Only cap.fd.compute writes it.",
        "pcvcSavedWrites": 0,
    }


def entities_csv():
    b = io.StringIO()
    w = csv.writer(b, lineterminator="\n")
    w.writerow(["kind", "collapses_on", "properties", "note"])
    for k, (c, f, s, p, n) in NODES.items():
        w.writerow([k, c, ", ".join(p), n])
    return b.getvalue()


def relations_csv():
    b = io.StringIO()
    w = csv.writer(b, lineterminator="\n")
    w.writerow(["rel", "status", "lock", "note", "properties", "ends"])
    for v, (e, p, lock, n) in EDGES.items():
        w.writerow([v, "allowed", lock, n, p, e])
    for x in BANS:
        w.writerow([x, "forbidden", "never", BAN_NOTES[x], "", "forbidden"])
    return b.getvalue()


def bans_json():
    return {
        "note": "Machine-readable bans for Cap (A-BANS). m2.ban.scan enforces them; the prose source is docs/RISKS.md section 1 and docs/PRD.md 'Refuses'.",
        "verbs": BANS,
        "kinds": [],
        "properties": ["average", "blended", "estimate", "fdTyped"],
        "origins": ["model", "pcvc"],
        "tokens": ["approximately", "roughly", "estimated", "official stock ledger", "system of record", "audit-ready", "legally accurate", "409A compliant"],
        "ownerOnly": [],
        "numberRefs": "numberRefs",
        "textProperties": ["answer", "assumptions"],
    }


def main():
    DOCS.mkdir(parents=True, exist_ok=True)
    (DOCS / "graph.schema.json").write_text(json.dumps(graph_schema(), indent=2) + "\n")
    (DOCS / "entities.csv").write_text(entities_csv())
    (DOCS / "relations.catalog.csv").write_text(relations_csv())
    (DOCS / "bans.json").write_text(json.dumps(bans_json(), indent=2) + "\n")
    print(f"{len(NODES)} node kinds, {len(EDGES)} verbs, {len(BANS)} bans -> {DOCS}")


if __name__ == "__main__":
    main()
