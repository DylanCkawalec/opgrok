#!/usr/bin/env python3
"""bin-concept-update: generate the SYNTHETIC Current Context for every smoke scenario.

Fictional company: Ferrow Systems, Inc. (SYNTHETIC). Every figure below is invented.
Stdlib only, no network, no clock: the same script always writes the same bytes.

Writes, per scenario (contradiction = inputs/, the canonical Q3 2026 room;
happy / unacked / gap = inputs/scenarios/<name>/):
  datasets/*.csv, datasets/*.json   pinned owner exports and prior sealed packets
  feeds.json                        sha256 pins (the derived table pin is refreshed by
                                    `bin-concept-update derive --write`)
  erd.graph.json                    the room graph the claims are about
  intake.json                       claims; expected values for computed KPIs come from
                                    the independent reference arithmetic in this file
                                    (decimal, not the Rust circuits), so Mode 1 checks two
                                    implementations against each other
Usage: python3 inputs/make_inputs.py   (from concepts/bin-concept-update)
"""
import hashlib
import json
import os
from decimal import Decimal, ROUND_FLOOR, ROUND_HALF_UP

HERE = os.path.dirname(os.path.abspath(__file__))
CO = "ferrow-systems"
FUND = "larkspur-seed-fund-i"
SYN = "SYNTHETIC - fictional company Ferrow Systems Inc.; every figure is invented for bin-concept-update smoke paths."

MONTHS = ["2026-%02d" % m for m in range(1, 10)]
END = {"2025-12": "2025-12-31", "2026-01": "2026-01-31", "2026-02": "2026-02-28", "2026-03": "2026-03-31",
       "2026-04": "2026-04-30", "2026-05": "2026-05-31", "2026-06": "2026-06-30", "2026-07": "2026-07-31",
       "2026-08": "2026-08-31", "2026-09": "2026-09-30"}
MRR = [112000, 116500, 124000, 129800, 136200, 141900, 149300, 155100, 163400]
SERVICES = [4200, 0, 6500, 3100, 0, 8400, 2700, 5000, 3900]
COLL = [121000, 109500, 131200, 126400, 140800, 138100, 151900, 149700, 166300]
DISB = [310000, 318000, 342000, 395000, 412000, 428000, 436000, 489000, 452000]
FIN = [0, 0, 6000000, 0, 0, 0, 0, 0, 0]
HEAD = [12, 13, 14, 16, 17, 18, 19, 21, 22]
CUST = [41, 44, 46, 49, 52, 55, 58, 63, 67]
OPEN = 1150000


def sha(b):
    return "sha256:" + hashlib.sha256(b).hexdigest()


def D(x):
    return Decimal(str(x))


# ---------------- independent reference arithmetic (decimal) ----------------
def cash_series():
    c, out = D(OPEN), []
    for i in range(9):
        c = c + D(COLL[i]) - D(DISB[i]) + D(FIN[i])
        out.append(c)
    return out


CASH = cash_series()


def q_idx(q):
    return {"2026-Q1": [0, 1, 2], "2026-Q2": [3, 4, 5], "2026-Q3": [6, 7, 8]}[q]


def burn_t3m(q):
    b = [D(DISB[i]) - D(COLL[i]) for i in q_idx(q)]
    return (sum(b) / 3).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)


def runway(q, cash=None):
    c = CASH[q_idx(q)[2]] if cash is None else D(cash)
    return (c / burn_t3m(q)).quantize(Decimal("0.1"), rounding=ROUND_FLOOR)


def growth_qoq(q, pq):
    a, b = D(MRR[q_idx(pq)[2]]), D(MRR[q_idx(q)[2]])
    return ((b - a) / a * 100).quantize(Decimal("0.1"), rounding=ROUND_HALF_UP)


def revenue(q):
    return sum(D(MRR[i] + SERVICES[i]) for i in q_idx(q))


def num(d):
    """Decimal -> JSON number (int when whole)."""
    return int(d) if d == d.to_integral_value() else float(d)


def money(d):
    d = D(d)
    return str(int(d)) if d == d.to_integral_value() else "%.2f" % d


REF = {
    "q3.revenue": revenue("2026-Q3"),
    "q3.arr": D(MRR[8] * 12),
    "q1.arr": D(MRR[2] * 12),
    "q3.growth": growth_qoq("2026-Q3", "2026-Q2"),
    "q3.burn": burn_t3m("2026-Q3"),
    "q2.burn": burn_t3m("2026-Q2"),
    "q3.runway": runway("2026-Q3"),
    "q2.runway": runway("2026-Q2"),
}
SEALED_Q2_CASH_WRONG = D(5762000)  # the Q2 packet counted an uncleared deposit
VDR_ARR_CONTRACTED = D(1560000)     # VDR printed contracted ARR (signed-not-live included)


# ---------------- CSV helpers (no quoting; the Mode 1 loader reads the same subset) ----------------
HEADER = "subject,attribute,period,unit,value,as_of,source,note"


def csv(rows, comment):
    for r in rows:
        for c in r:
            assert "," not in str(c), c
    lines = ["# " + c for c in comment] + [HEADER] + [",".join(str(c) for c in r) for r in sorted(rows)]
    return ("\n".join(lines) + "\n").encode()


def ledger_rows(scn):
    rows = [(CO, "cash.end", "2025-12", "USD", OPEN, END["2025-12"], "bank-export-2025-12", "opening balance")]
    for i, m in enumerate(MONTHS):
        e = END[m]
        rows += [
            (CO, "mrr", m, "USD", MRR[i], e, "billing-export-" + m, "end-of-month recurring revenue; live contracts only"),
            (CO, "revenue", m, "USD", MRR[i] + SERVICES[i], e, "gl-close-" + m, "recognized revenue incl. services"),
            (CO, "cash.collections", m, "USD", COLL[i], e, "bank-export-" + m, ""),
            (CO, "cash.disbursements", m, "USD", DISB[i], e, "bank-export-" + m, ""),
            (CO, "cash.financing", m, "USD", FIN[i], e, "bank-export-" + m, "seed round wire" if FIN[i] else ""),
            (CO, "cash.end", m, "USD", money(CASH[i]), e, "bank-export-" + m, "bank statement closing balance"),
            (CO, "headcount", m, "count", HEAD[i], e, "hris-export-" + m, "FTE at month end"),
        ]
        if not (m == "2026-09" and scn in ("contradiction", "unacked")):
            rows.append((CO, "customers", m, "count", CUST[i], e, "crm-export-" + m, "paying logos at month end"))
    if scn == "gap":
        rows = [r for r in rows if not (r[1] == "cash.end" and r[2] == "2026-09")]
    return rows


def draft_rows(scn):
    run = "18.0" if scn in ("contradiction", "unacked") else str(REF["q3.runway"])
    p, e = "2026-Q3", "2026-10-01"
    src = "founder-draft-2026-Q3"
    return [
        (CO, "stated.mrr", p, "USD", MRR[8], e, src, "typed by the founder"),
        (CO, "stated.arr", p, "USD", MRR[8] * 12, e, src, ""),
        (CO, "stated.revenue", p, "USD", money(REF["q3.revenue"]), e, src, ""),
        (CO, "stated.growth", p, "pct", str(REF["q3.growth"]), e, src, "MRR QoQ"),
        (CO, "stated.cash", p, "USD", money(CASH[8]), e, src, ""),
        (CO, "stated.burn", p, "USD", money(REF["q3.burn"].quantize(Decimal("1"), rounding=ROUND_HALF_UP)), e, src, "monthly net burn T3M"),
        (CO, "stated.runway", p, "months", run, e, src, "founder estimate" if run == "18.0" else ""),
        (CO, "stated.headcount", p, "count", HEAD[8], e, src, ""),
        (CO, "stated.customers", p, "count", CUST[8], e, src, ""),
    ]


def vdr_artifact(scn):
    arr = VDR_ARR_CONTRACTED if scn in ("contradiction", "unacked") else REF["q1.arr"]
    art = {
        "kind": "tracn.deal-artifact", "specVersion": 1, "synthetic": SYN,
        "roomId": "vdr.ferrow-seed-2026", "issuerId": CO, "asOf": "2026-03-31", "cutoff": "2026-03-31",
        "readiness": {"gate": "passed", "requiredResolved": 18, "required": 18},
        "slots": [
            {"id": "slot.05_traction.arr", "value": num(arr), "unit": "USD", "trustState": "Saved",
             "definition": "contracted ARR incl. signed-not-live" if arr == VDR_ARR_CONTRACTED else "12 x live MRR"},
            {"id": "slot.07_cash.cash", "value": num(CASH[2]), "unit": "USD", "trustState": "Saved"},
            {"id": "slot.08_team.headcount", "value": HEAD[2], "unit": "count", "trustState": "Saved"},
            {"id": "slot.12_round.terms", "value": "Seed; 6000000 USD; Series Seed Preferred", "trustState": "Saved"},
        ],
        "holdings": [{"holder": FUND, "invested": 1500000, "ownershipFd": 8.5, "instrument": "Series Seed Preferred"}],
        "conflicts": [],
    }
    return (json.dumps(art, indent=2, sort_keys=True) + "\n").encode(), arr


def q2_artifact(scn):
    cash = SEALED_Q2_CASH_WRONG if scn in ("contradiction", "unacked") else CASH[5]
    rw = runway("2026-Q2", cash)
    art = {
        "kind": "tracn.update-packet", "specVersion": 1, "synthetic": SYN, "appId": "tracn.update",
        "issuerId": CO, "period": "2026-Q2", "cutoff": "2026-07-02", "status": "sealed",
        "kpis": {"mrr": MRR[5], "arr": MRR[5] * 12, "revenue": num(revenue("2026-Q2")), "cash": num(cash),
                 "burn": num(REF["q2.burn"]), "runway": float(rw), "headcount": HEAD[5], "customers": CUST[5]},
        "note": "Compiled from a bank balance that included an uncleared deposit." if cash != CASH[5] else "",
    }
    return (json.dumps(art, indent=2, sort_keys=True) + "\n").encode(), cash, rw


def vdr_rows(scn, art_sha, arr):
    p, e, s = "2026-03-31", "2026-03-31", "vdr-deal-artifact"
    return [
        (CO, "vdr.arr", p, "USD", money(arr), e, s, "VDR slot.05 ARR as sealed"),
        (CO, "vdr.cash", p, "USD", money(CASH[2]), e, s, "VDR slot.07"),
        (CO, "vdr.headcount", p, "count", HEAD[2], e, s, "VDR slot.08"),
        (CO, "vdr.packet_sha256", p, "sha256", art_sha, e, s, "sha256 of the sealed deal artifact"),
        (CO, "vdr.holding.invested_capital", p, "USD", 1500000, e, s, FUND),
        (CO, "vdr.holding.ownership_fd", p, "pct", "8.5", e, s, FUND + " fully diluted"),
        (CO, "vdr.holding.instrument", p, "text", "Series Seed Preferred", e, s, FUND),
    ]


def prior_rows(scn, art_sha, cash, rw):
    p, e, s = "2026-Q2", "2026-07-02", "update-packet-2026-Q2"
    return [
        (CO, "sealed.mrr", p, "USD", MRR[5], e, s, ""),
        (CO, "sealed.arr", p, "USD", MRR[5] * 12, e, s, ""),
        (CO, "sealed.cash", p, "USD", money(cash), e, s, ""),
        (CO, "sealed.burn", p, "USD", money(REF["q2.burn"]), e, s, ""),
        (CO, "sealed.runway", p, "months", str(rw), e, s, ""),
        (CO, "sealed.headcount", p, "count", HEAD[5], e, s, ""),
        (CO, "sealed.customers", p, "count", CUST[5], e, s, ""),
        (CO, "sealed.packet_sha256", p, "sha256", art_sha, e, s, "sha256 of the sealed Q2 update packet"),
    ]


ACK_EDGES = ["e.c.st.runway", "e.c.q2.cash", "e.c.q2.runway", "e.c.vdr.arr"]


def notes_rows(scn, ledger_sha):
    e, s = "2026-10-02", "owner-note"
    rows = [
        ("room", "issuer_id", "", "text", CO, e, s, ""),
        ("room", "legal_name", "", "text", "Ferrow Systems Inc. (SYNTHETIC)", e, s, "fictional"),
        ("room", "period", "", "text", "2026-Q3", e, s, ""),
        ("room", "cadence", "", "text", "quarterly", e, s, "post-seed; monthly until the seed closed"),
        ("room", "cutoff", "", "date", "2026-10-02", e, s, ""),
        ("room", "audience", "", "text", "investors_of_record", e, s, "plus LP roll-up for " + FUND),
        ("room", "currency", "", "text", "USD", e, s, ""),
        ("room", "burn_definition", "", "text", "operating_net_burn", e, s, "disbursements minus collections; financing excluded"),
        ("room", "arr_definition", "", "text", "12x_live_mrr", e, s, "signed-not-live contracts excluded"),
        ("lock", "ledger", "", "sha256", ledger_sha, e, "full_owner", "owner locked the ledger export"),
        ("q.burn", "text", "", "text", "What drove the August burn step-up?", e, "investor:" + FUND, ""),
        ("q.burn", "status", "", "text", "answered", e, s, ""),
        ("q.burn", "answer", "", "text", "Two senior hires started in August and the annual insurance premium was prepaid [n.kpi.q3.burn].", e, s, ""),
        ("q.burn", "first_answered", "", "text", "2026-Q3", e, s, "remembered; not asked again"),
        ("q.restate", "text", "", "text", "Is the restated June cash balance final?", e, s, ""),
        ("q.restate", "status", "", "text", "answered", e, s, ""),
        ("q.restate", "answer", "", "text", "Yes. The June bank statement is the figure of record [n.kpi.q2.cash]; the sealed Q2 figure [n.pv.q2.cash] counted an uncleared deposit. Both stay on the record.", e, s, ""),
        ("q.restate", "first_answered", "", "text", "2026-Q3", e, s, ""),
        ("q.pipeline", "text", "", "text", "When does the fleet pilot convert to a paid annual contract?", e, "investor:" + FUND, ""),
        ("q.pipeline", "status", "", "text", "open", e, s, "owner has not answered"),
        ("ask.intro", "type", "", "text", "intro", e, s, ""),
        ("ask.intro", "text", "", "text", "Intros to heads of operations at regional grocery cold-chain fleets", e, s, ""),
        ("ask.intro", "status", "", "text", "open", e, s, ""),
        ("ask.hire", "type", "", "text", "hire", e, s, ""),
        ("ask.hire", "text", "", "text", "VP Sales with mid-market logistics experience", e, s, ""),
        ("ask.hire", "status", "", "text", "open", e, s, ""),
        ("ask.help", "type", "", "text", "help", e, s, ""),
        ("ask.help", "text", "", "text", "A reference for a SOC 2 Type II auditor", e, s, ""),
        ("ask.help", "status", "", "text", "open", e, s, ""),
        ("ms.soc2", "date", "", "date", "2026-08-14", e, s, ""),
        ("ms.soc2", "text", "", "text", "SOC 2 Type I report issued", e, s, ""),
        ("ms.pilot", "date", "", "date", "2026-09-22", e, s, ""),
        ("ms.pilot", "text", "", "text", "Paid pilot signed with a regional cold-chain fleet operator", e, s, ""),
        ("absence.nrr", "code", "2026-Q3", "text", "not_tracked", e, s, "cohort revenue not tracked yet"),
        ("lp", "fund", "", "text", "Larkspur Seed Fund I (SYNTHETIC)", e, s, ""),
        ("lp", "holder_id", "", "text", FUND, e, s, ""),
        ("lp", "assessment", "2026-Q3", "text", "not_assessed", e, s, "GP has not rated vs plan"),
        ("lp", "fair_value", "2026-Q3", "text", "not_marked", e, s, "the GP's mark; never derived by the app"),
    ]
    if scn in ("contradiction", "unacked"):
        rows.append(("gap.customers", "reason", "2026-Q3", "text", "September CRM export not attached", e, s, ""))
        rows.append(("gap.customers", "status", "2026-Q3", "text", "needs_evidence", e, s, ""))
    if scn == "gap":
        rows.append(("gap.cash", "reason", "2026-Q3", "text", "September bank statement not attached", e, s, ""))
        rows.append(("gap.cash", "status", "2026-Q3", "text", "needs_evidence", e, s, ""))
    if scn == "contradiction":
        for eid in ACK_EDGES:
            rows.append(("ack", eid, "2026-Q3", "text", "acknowledged", e, "full_owner", "both figures print; nothing averaged"))
    return rows


# ---------------- ERD ----------------
def erd(scn):
    contra = scn in ("contradiction", "unacked")
    N, E = [], []

    def n(id, kind, fam, trust, key, name, share="workspace", collapse=None, **p):
        N.append({"id": id, "kind": kind, "fam": fam, "trust": trust, "share": share, "key": key,
                  "collapse": collapse or key, "name": name, "p": p})

    def e(id, v, a, b, fam, trust="Saved", **p):
        E.append({"id": id, "v": v, "from": a, "to": b, "fam": fam, "trust": trust, "p": p})

    n("n.company", "company", "fact", "Saved", "issuerId:" + CO, "Ferrow Systems Inc. (SYNTHETIC)", issuerId=CO)
    n("n.process", "process", "classification", "Saved", "room:update.ferrow.2026-Q3", "Q3 2026 update room",
      cadence="quarterly", cutoff="2026-10-02", audience="investors_of_record")
    n("n.investor", "investor", "pointer", "Saved", "holder:" + FUND, "Larkspur Seed Fund I (SYNTHETIC)", share="profile-only")
    for q in ("q1", "q2", "q3"):
        n("n.period." + q, "period", "classification", "Saved", "period:2026-" + q.upper(), "2026-" + q.upper())
    n("n.ev.ledger", "evidence", "evidence", "Saved", "file:ferrow-ledger.v1.csv", "Owner ledger export (bank, billing, GL, HRIS, CRM)")
    n("n.ev.notes", "evidence", "evidence", "Saved", "file:ferrow-room-notes.v1.csv", "Owner room notes (answers, asks, locks)")
    n("n.ev.draft", "evidence", "evidence", "Draft", "file:ferrow-update-draft-2026-Q3.v1.csv", "Founder's draft figures")
    n("n.pk.vdr", "packet", "pointer", "Saved", "packet:vdr.ferrow-seed-2026", "Sealed VDR deal artifact (2026-03-31)")
    n("n.pk.q2", "packet", "pointer", "Saved", "packet:update.ferrow.2026-Q2", "Sealed Q2 2026 update packet")
    kpis3 = [("mrr", "MRR at period end", "Saved"), ("arr", "ARR (12 x MRR)", "Saved"), ("revenue", "Revenue (quarter)", "Saved"),
             ("growth", "MRR growth QoQ", "Saved"), ("cash", "Bank cash at period end", "Saved"), ("burn", "Net burn (T3M mean)", "Saved"),
             ("runway", "Runway (months)", "Saved"), ("headcount", "Headcount", "Saved"),
             ("customers", "Customers", "Needs evidence" if contra else "Saved"), ("nrr", "Net revenue retention", "Absence")]
    for k, name, t in kpis3:
        n("n.kpi.q3." + k, "kpi", "measurement", t, "kpi:%s|2026-Q3|ledger" % k, name, kpiRole=k, period="2026-Q3")
    for k, name in [("mrr", "MRR at 2026-06-30"), ("cash", "Bank cash at 2026-06-30"), ("runway", "Runway at Q2 (restated)")]:
        n("n.kpi.q2." + k, "kpi", "measurement", "Saved", "kpi:%s|2026-Q2|ledger" % k, name, kpiRole=k, period="2026-Q2")
    for k, name in [("arr", "ARR at 2026-03-31 (live MRR x 12)"), ("cash", "Bank cash at 2026-03-31"), ("headcount", "Headcount at 2026-03-31")]:
        n("n.kpi.q1." + k, "kpi", "measurement", "Saved", "kpi:%s|2026-Q1|ledger" % k, name, kpiRole=k, period="2026-Q1")
    for pid, k, name in [("q2", "mrr", "Sealed Q2 MRR"), ("q2", "cash", "Sealed Q2 cash"), ("q2", "runway", "Sealed Q2 runway"),
                         ("vdr", "arr", "VDR ARR"), ("vdr", "cash", "VDR cash"), ("vdr", "headcount", "VDR headcount")]:
        n("n.pv.%s.%s" % (pid, k), "kpi", "measurement", "Saved", "kpi:%s|%s|sealed" % (k, pid), name, kpiRole=k, origin="sealed_packet")
    stated = ["mrr", "arr", "revenue", "growth", "cash", "burn", "runway", "headcount", "customers"]
    for k in stated:
        n("n.st." + k, "statement", "fact", "Draft", "statement:%s|2026-Q3|founder" % k, "Founder states " + k, kpiRole=k)
    n("n.q.burn", "question", "classification", "Saved", "question:q.burn", "What drove the August burn step-up?", status="answered")
    n("n.q.restate", "question", "classification", "Saved", "question:q.restate", "Is the restated June cash balance final?", status="answered")
    n("n.q.pipeline", "question", "classification", "Draft", "question:q.pipeline", "When does the fleet pilot convert?", status="open")
    for a, t in [("intro", "intro"), ("hire", "hire"), ("help", "help")]:
        n("n.ask." + a, "ask", "classification", "Saved", "ask:%s|%s" % (t, FUND), "Ask: " + a, askType=t)
    n("n.ms.soc2", "milestone", "fact", "Saved", "milestone:soc2-type1", "SOC 2 Type I report issued")
    n("n.ms.pilot", "milestone", "fact", "Saved", "milestone:pilot-signed", "Paid pilot signed")
    n("n.narrative", "narrative", "fact", "Draft", "narrative:2026-Q3", "Highlights and lowlights prose (helper Draft)", provenance="generated")
    n("n.lp.rollup", "lp_report", "pointer", "Saved", "lp:%s|2026-Q3" % FUND, "LP portfolio roll-up row")
    if contra:
        n("n.gap.customers", "gap", "gap", "Needs evidence", "gap:customers|2026-Q3", "September customers not evidenced", absenceCode="needs_evidence")
    if scn == "gap":
        n("n.gap.cash", "gap", "gap", "Needs evidence", "gap:cash|2026-Q3", "September bank statement not attached", absenceCode="needs_evidence")

    for q in ("q1", "q2", "q3"):
        e("e.rep." + q, "REPORTS", "n.company", "n.period." + q, "support")
    e("e.gates", "GATES", "n.period.q3", "n.process", "gate")
    e("e.holds", "HOLDS", "n.investor", "n.company", "support")
    e("e.cov.vdr", "COVERS", "n.pk.vdr", "n.period.q1", "support")
    e("e.cov.q2", "COVERS", "n.pk.q2", "n.period.q2", "support")
    for k, _, t in kpis3:
        e("e.mi.q3." + k, "MEASURED_IN", "n.kpi.q3." + k, "n.period.q3", "support", "Absence" if k == "nrr" else ("Needs evidence" if t == "Needs evidence" else "Saved"))
    for k in ("mrr", "revenue", "cash", "burn", "headcount", "customers"):
        e("e.src.q3." + k, "SOURCED_FROM", "n.kpi.q3." + k, "n.ev.ledger", "spine", "Needs evidence" if (k == "customers" and contra) else "Saved")
    for nid in ("n.kpi.q2.mrr", "n.kpi.q2.cash", "n.kpi.q1.arr", "n.kpi.q1.cash", "n.kpi.q1.headcount"):
        e("e.src." + nid[6:], "SOURCED_FROM", nid, "n.ev.ledger", "spine")
    for a, b in [("q3.arr", "q3.mrr"), ("q3.growth", "q3.mrr"), ("q3.growth", "q2.mrr"), ("q3.runway", "q3.cash"),
                 ("q3.runway", "q3.burn"), ("q2.runway", "q2.cash")]:
        e("e.der.%s.%s" % (a, b.replace("q", "", 0)), "DERIVED_FROM", "n.kpi." + a, "n.kpi." + b, "spine")
    e("e.rf.q3", "ROLLS_FORWARD", "n.kpi.q3.cash", "n.kpi.q2.cash", "spine")
    for k in stated:
        e("e.st." + k, "STATES", "n.st." + k, "n.kpi.q3." + k, "support", "Draft")
    pairs = [("e.c.st.runway" if contra else "e.r.st.runway", "n.st.runway", "n.kpi.q3.runway"),
             ("e.c.q2.cash" if contra else "e.r.q2.cash", "n.pv.q2.cash", "n.kpi.q2.cash"),
             ("e.c.q2.runway" if contra else "e.r.q2.runway", "n.pv.q2.runway", "n.kpi.q2.runway"),
             ("e.c.vdr.arr" if contra else "e.r.vdr.arr", "n.pv.vdr.arr", "n.kpi.q1.arr")]
    for eid, a, b in pairs:
        e(eid, "CONTRADICTS" if eid.startswith("e.c.") else "RECONCILES", a, b, "spine", averaged=False)
    for eid, a, b in [("e.r.q2.mrr", "n.pv.q2.mrr", "n.kpi.q2.mrr"), ("e.r.vdr.cash", "n.pv.vdr.cash", "n.kpi.q1.cash"),
                      ("e.r.vdr.headcount", "n.pv.vdr.headcount", "n.kpi.q1.headcount")]:
        e(eid, "RECONCILES", a, b, "spine")
    for pid, ks in [("q2", ("mrr", "cash", "runway")), ("vdr", ("arr", "cash", "headcount"))]:
        for k in ks:
            e("e.in.%s.%s" % (pid, k), "CONTAINS", "n.pk." + pid, "n.pv.%s.%s" % (pid, k), "support")
    e("e.ans.burn", "ANSWERS", "n.q.burn", "n.kpi.q3.burn", "support")
    e("e.ans.restate", "ANSWERS", "n.q.restate", "n.kpi.q2.cash", "support")
    for q in ("burn", "restate", "pipeline"):
        e("e.raised." + q, "RAISED_IN", "n.q." + q, "n.process", "support", "Draft" if q == "pipeline" else "Saved")
    for a in ("intro", "hire", "help"):
        e("e.ask." + a, "ASKS", "n.ask." + a, "n.investor", "support")
    for m in ("soc2", "pilot"):
        e("e.occ." + m, "OCCURRED_IN", "n.ms." + m, "n.period.q3", "support")
    for k in ("mrr", "arr", "growth", "cash", "runway"):
        e("e.cite." + k, "CITES", "n.narrative", "n.kpi.q3." + k, "support", "Draft")
    for k in ("revenue", "arr", "cash", "burn", "runway", "headcount"):
        e("e.up." + k, "ROLLS_UP", "n.kpi.q3." + k, "n.lp.rollup", "support")
    e("e.lp.to", "REPORTS_TO", "n.lp.rollup", "n.investor", "support")
    if contra:
        e("e.blk.customers", "BLOCKED_BY", "n.kpi.q3.customers", "n.gap.customers", "gate", "Needs evidence")
    if scn == "gap":
        e("e.blk.cash", "BLOCKED_BY", "n.kpi.q3.cash", "n.gap.cash", "gate", "Needs evidence")

    spine = [x["id"] for x in E if x["fam"] == "spine" and x["trust"] == "Saved"]
    support = [x["id"] for x in E if x["fam"] == "support" and x["trust"] == "Saved"]
    gaps = [x["id"] for x in N if x["kind"] == "gap"]
    omit = sorted([x["id"] for x in N + E if x["trust"] == "Draft"])
    return {
        "kind": "tracn.room-graph", "specVersion": 2, "appId": "tracn.update", "roomId": "update.ferrow.2026-Q3",
        "synthetic": SYN, "scenario": scn, "cutoff": "2026-10-02",
        "completion": "projection of Current Context; trust is recomputed from certificates at compile",
        "pcvc": {"savedWrites": 0, "may": "draft narrative prose only", "mayNot": "write a number or a Saved value"},
        "provenance": "inputs/make_inputs.py (synthetic generator; deterministic)",
        "nodes": N, "edges": E,
        "events": [{"n": 1, "h": "cutoff 2026-10-02", "ref": "n.process"}],
        "lineup": {"spine": spine, "support": support, "gaps": gaps, "bans": [], "omit": omit},
        "forbidden": "AVERAGE,WRITE_PUBLIC,RESTATE_SILENT,ESTIMATE",
        "app": "update",
    }


# ---------------- intake ----------------
def claims(scn, shas):
    contra = scn in ("contradiction", "unacked")
    C = []

    def de(cid, text, feed, match, expected, ents, rels=(), tol=0):
        p = {"match": match, "field": "value", "expected": expected}
        if isinstance(expected, (int, float)):
            p["tolerance"] = tol
        C.append({"claim_id": "update." + cid, "text": text, "kind": "dataset_equals", "entity_ids": list(ents),
                  "relation_ids": list(rels), "feed": feed, "params": p})

    L, DV, DR, VD, PR, NT = ("ferrow-ledger", "update-kpi-derived", "ferrow-update-draft", "ferrow-vdr-packet",
                             "ferrow-sealed-update-q2", "ferrow-room-notes")
    m = lambda a, p, unit=None: {k: v for k, v in {"subject": CO, "attribute": a, "period": p, "unit": unit}.items() if v is not None}
    # ledger (owner exports)
    de("c01.mrr-q3", "MRR at 2026-09-30 is 163,400 USD (billing export)", L, m("mrr", "2026-09"), MRR[8], ["n.kpi.q3.mrr"], ["e.mi.q3.mrr", "e.src.q3.mrr"])
    de("c02.cash-q3", "Bank cash at 2026-09-30 is %s USD (bank statement)" % money(CASH[8]), L, m("cash.end", "2026-09"), num(CASH[8]),
       ["n.kpi.q3.cash"] + (["n.gap.cash"] if scn == "gap" else []), ["e.mi.q3.cash", "e.src.q3.cash"] + (["e.blk.cash"] if scn == "gap" else []))
    de("c03.headcount-q3", "Headcount at 2026-09-30 is %d" % HEAD[8], L, m("headcount", "2026-09"), HEAD[8], ["n.kpi.q3.headcount"], ["e.mi.q3.headcount", "e.src.q3.headcount"])
    de("c04.customers-q3", "Customers at 2026-09-30: the draft says %d" % CUST[8], L, m("customers", "2026-09"), CUST[8],
       ["n.kpi.q3.customers", "n.st.customers"], ["e.mi.q3.customers", "e.src.q3.customers", "e.st.customers"] + (["e.blk.customers"] if contra else []))
    de("c05.mrr-q2", "MRR at 2026-06-30 is %d USD" % MRR[5], L, m("mrr", "2026-06"), MRR[5], ["n.kpi.q2.mrr"], ["e.src.q2.mrr"])
    de("c06.cash-q2", "Bank cash at 2026-06-30 is %s USD (June statement)" % money(CASH[5]), L, m("cash.end", "2026-06"), num(CASH[5]), ["n.kpi.q2.cash"], ["e.src.q2.cash"])
    de("c07.cash-q1", "Bank cash at 2026-03-31 is %s USD" % money(CASH[2]), L, m("cash.end", "2026-03"), num(CASH[2]), ["n.kpi.q1.cash"], ["e.src.q1.cash"])
    de("c08.headcount-q1", "Headcount at 2026-03-31 is %d" % HEAD[2], L, m("headcount", "2026-03"), HEAD[2], ["n.kpi.q1.headcount"], ["e.src.q1.headcount"])
    # derived (Mode 2 table) vs the independent decimal reference in this file
    de("c10.revenue-q3", "Q3 2026 revenue is %s USD (sum of monthly GL revenue)" % money(REF["q3.revenue"]), DV, m("revenue.total", "2026-Q3"), num(REF["q3.revenue"]),
       ["n.kpi.q3.revenue"], ["e.mi.q3.revenue", "e.src.q3.revenue"])
    de("c11.arr-q3", "ARR at Q3 2026 is %s USD (12 x live MRR)" % money(REF["q3.arr"]), DV, m("arr.end", "2026-Q3"), num(REF["q3.arr"]), ["n.kpi.q3.arr"], ["e.mi.q3.arr", "e.der.q3.arr.q3.mrr"])
    de("c12.growth-q3", "MRR grew %s%% QoQ in Q3 2026" % REF["q3.growth"], DV, m("growth.mrr_qoq", "2026-Q3"), num(REF["q3.growth"]), ["n.kpi.q3.growth"],
       ["e.mi.q3.growth", "e.der.q3.growth.q3.mrr", "e.der.q3.growth.q2.mrr"])
    de("c13.burn-q3", "Q3 2026 operating net burn (T3M mean) is %s USD per month" % money(REF["q3.burn"]), DV, m("burn.t3m", "2026-Q3"), num(REF["q3.burn"]),
       ["n.kpi.q3.burn"], ["e.mi.q3.burn", "e.src.q3.burn"])
    de("c14.runway-q3", "Runway at Q3 2026 is %s months (bank cash / T3M burn, floored)" % REF["q3.runway"], DV, m("runway.months", "2026-Q3"), num(REF["q3.runway"]),
       ["n.kpi.q3.runway"], ["e.mi.q3.runway", "e.der.q3.runway.q3.cash", "e.der.q3.runway.q3.burn"])
    de("c15.rollforward-q3", "Q3 2026 bank cash rolls forward from Q2 with zero residual", DV, m("rollforward.status", "2026-Q3"), "ties", [], ["e.rf.q3"])
    de("c16.arr-q1", "ARR at 2026-03-31 is %s USD (12 x live MRR)" % money(REF["q1.arr"]), DV, m("arr.end", "2026-Q1"), num(REF["q1.arr"]), ["n.kpi.q1.arr"], ["e.src.q1.arr"])
    de("c17.runway-q2", "Restated Q2 2026 runway is %s months" % REF["q2.runway"], DV, m("runway.months", "2026-Q2"), num(REF["q2.runway"]), ["n.kpi.q2.runway"], ["e.der.q2.runway.q2.cash"])
    # the founder's draft, checked against the computed figure
    st = {r[1][7:]: r for r in draft_rows(scn)}
    for k, cid in [("mrr", "c20"), ("arr", "c21"), ("revenue", "c22"), ("growth", "c23"), ("cash", "c24"), ("burn", "c25"), ("runway", "c26"), ("headcount", "c27")]:
        unit = st[k][3]
        v = st[k][4]
        exp = float(v) if unit in ("pct", "months") else int(D(v))
        target = {"mrr": ("mrr.end", MRR[8]), "arr": ("arr.end", None), "revenue": ("revenue.total", None), "growth": ("growth.mrr_qoq", None),
                  "cash": ("cash.end", None), "burn": ("burn.t3m", None), "runway": ("runway.months", None), "headcount": ("headcount.end", None)}[k][0]
        tol = 0.5 if k == "burn" else 0
        de("%s.stated-%s" % (cid, k), "The draft states Q3 %s as %s %s" % (k, v, unit), DV, m(target, "2026-Q3"), exp,
           ["n.st." + k] + (["n.ev.draft"] if k == "mrr" else []), ["e.st." + k], tol)
    # reconciliation findings (mismatch is a certified fact; match is a certified fact)
    pre = "e.c." if contra else "e.r."
    want = "mismatch" if contra else "match"
    de("c30.check-stated-runway", "The draft's Q3 runway vs the computed runway: %s" % want, DV, m("check.stated.runway", "2026-Q3"), want, [], [pre + "st.runway"])
    de("c31.check-prior-cash", "Sealed Q2 cash vs the June bank statement: %s" % want, DV, m("check.prior.cash", "2026-Q2"), want, [], [pre + "q2.cash"])
    de("c32.check-prior-runway", "Sealed Q2 runway vs restated Q2 runway: %s" % want, DV, m("check.prior.runway", "2026-Q2"), want, [], [pre + "q2.runway"])
    de("c33.check-vdr-arr", "VDR ARR vs ledger ARR at 2026-03-31: %s" % want, DV, m("check.vdr.arr", "2026-Q1"), want, [], [pre + "vdr.arr"])
    de("c34.check-prior-mrr", "Sealed Q2 MRR vs ledger MRR: match", DV, m("check.prior.mrr", "2026-Q2"), "match", [], ["e.r.q2.mrr"])
    de("c35.check-vdr-cash", "VDR cash vs ledger cash at 2026-03-31: match", DV, m("check.vdr.cash", "2026-Q1"), "match", [], ["e.r.vdr.cash"])
    de("c36.check-vdr-headcount", "VDR headcount vs ledger headcount at 2026-03-31: match", DV, m("check.vdr.headcount", "2026-Q1"), "match", [], ["e.r.vdr.headcount"])
    # memory: the prior sealed packets as they were sealed
    vd = {r[1]: r for r in vdr_rows(scn, shas["vdr_art"], VDR_ARR_CONTRACTED if contra else REF["q1.arr"])}
    pr_cash = SEALED_Q2_CASH_WRONG if contra else CASH[5]
    de("c40.vdr-arr", "The sealed VDR packet printed ARR %s USD" % vd["vdr.arr"][4], VD, m("vdr.arr", "2026-03-31"), int(D(vd["vdr.arr"][4])), ["n.pv.vdr.arr"], ["e.in.vdr.arr"])
    de("c41.vdr-cash", "The sealed VDR packet printed cash %s USD" % money(CASH[2]), VD, m("vdr.cash", "2026-03-31"), num(CASH[2]), ["n.pv.vdr.cash"], ["e.in.vdr.cash"])
    de("c42.vdr-headcount", "The sealed VDR packet printed headcount %d" % HEAD[2], VD, m("vdr.headcount", "2026-03-31"), HEAD[2], ["n.pv.vdr.headcount"], ["e.in.vdr.headcount"])
    de("c43.vdr-hash", "The VDR deal artifact on file hashes to the pinned packet sha256", VD, m("vdr.packet_sha256", "2026-03-31"), shas["vdr_art"], ["n.pk.vdr"], ["e.cov.vdr"])
    de("c44.vdr-holding", "Larkspur Seed Fund I invested 1,500,000 USD at the seed (VDR holding)", VD, m("vdr.holding.invested_capital", "2026-03-31"), 1500000, ["n.investor"], ["e.holds"])
    de("c45.sealed-q2-cash", "The sealed Q2 packet printed cash %s USD" % money(pr_cash), PR, m("sealed.cash", "2026-Q2"), num(pr_cash), ["n.pv.q2.cash"], ["e.in.q2.cash"])
    de("c46.sealed-q2-mrr", "The sealed Q2 packet printed MRR %d USD" % MRR[5], PR, m("sealed.mrr", "2026-Q2"), MRR[5], ["n.pv.q2.mrr"], ["e.in.q2.mrr"])
    de("c47.sealed-q2-runway", "The sealed Q2 packet printed runway %s months" % runway("2026-Q2", pr_cash), PR, m("sealed.runway", "2026-Q2"), float(runway("2026-Q2", pr_cash)), ["n.pv.q2.runway"], ["e.in.q2.runway"])
    de("c48.sealed-q2-hash", "The sealed Q2 packet on file hashes to the pinned sha256", PR, m("sealed.packet_sha256", "2026-Q2"), shas["q2_art"], ["n.pk.q2"], ["e.cov.q2"])
    # owner notes (answerable notes, typed)
    nm = lambda s, a, p=None: {k: v for k, v in {"subject": s, "attribute": a, "period": p}.items() if v is not None}
    de("c50.cutoff", "The room cut-off is 2026-10-02", NT, nm("room", "cutoff"), "2026-10-02", ["n.process", "n.period.q3"], ["e.gates"])
    de("c51.issuer", "The issuer is ferrow-systems", NT, nm("room", "issuer_id"), CO, ["n.company", "n.period.q1", "n.period.q2"], ["e.rep.q1", "e.rep.q2", "e.rep.q3"])
    de("c52.ledger-lock", "The owner locked the ledger export by its sha256", NT, nm("lock", "ledger"), shas["ledger"], ["n.ev.ledger", "n.ev.notes"])
    de("c53.q-burn", "Investor question q.burn is answered", NT, nm("q.burn", "status"), "answered", ["n.q.burn"], ["e.ans.burn", "e.raised.burn"])
    de("c54.q-restate", "Investor question q.restate is answered", NT, nm("q.restate", "status"), "answered", ["n.q.restate"], ["e.ans.restate", "e.raised.restate"])
    de("c55.q-pipeline", "Investor question q.pipeline is open", NT, nm("q.pipeline", "status"), "open", ["n.q.pipeline"], ["e.raised.pipeline"])
    for a in ("intro", "hire", "help"):
        de("c56.ask-" + a, "Ask ask.%s is typed %s" % (a, a), NT, nm("ask." + a, "type"), a, ["n.ask." + a], ["e.ask." + a])
    de("c57.ms-soc2", "SOC 2 Type I report issued 2026-08-14", NT, nm("ms.soc2", "date"), "2026-08-14", ["n.ms.soc2"], ["e.occ.soc2"])
    de("c58.ms-pilot", "Paid pilot signed 2026-09-22", NT, nm("ms.pilot", "date"), "2026-09-22", ["n.ms.pilot"], ["e.occ.pilot"])
    de("c59.nrr-absence", "NRR is a typed Absence: not_tracked", NT, nm("absence.nrr", "code", "2026-Q3"), "not_tracked", ["n.kpi.q3.nrr"], ["e.mi.q3.nrr"])
    if contra:
        de("c60.gap-customers", "The owner recorded the customers gap: September CRM export not attached", NT, nm("gap.customers", "reason", "2026-Q3"),
           "September CRM export not attached", ["n.gap.customers"])
    if scn == "gap":
        de("c60.gap-cash", "The owner recorded the cash gap: September bank statement not attached", NT, nm("gap.cash", "reason", "2026-Q3"),
           "September bank statement not attached", ["n.gap.cash"])
    if contra:
        for eid in ACK_EDGES:
            de("c61.ack-" + eid[4:].replace(".", "-"), "The owner acknowledged contradiction %s (both figures print)" % eid, NT, nm("ack", eid, "2026-Q3"), "acknowledged", [], [eid])
    de("c62.cadence", "The update cadence is quarterly", NT, nm("room", "cadence"), "quarterly", ["n.process"])
    de("c63.audience", "The audience is the investors of record", NT, nm("room", "audience"), "investors_of_record", ["n.process"])
    de("c64.burn-definition", "Burn is operating net burn (financing excluded)", NT, nm("room", "burn_definition"), "operating_net_burn", ["n.kpi.q3.burn"])
    de("c65.vdr-ownership", "Larkspur Seed Fund I owns 8.5% fully diluted (VDR holding)", VD, m("vdr.holding.ownership_fd", "2026-03-31"), 8.5, ["n.investor"], ["e.holds"])
    de("c66.fair-value-absence", "The GP mark is a typed Absence: not_marked", NT, nm("lp", "fair_value", "2026-Q3"), "not_marked", ["n.lp.rollup"], ["e.lp.to"])
    C.append({"claim_id": "update.c70.graph-sound", "kind": "graph_structure",
              "text": "The update room graph is structurally sound: edges resolve, ids unique, no AVERAGE/WRITE_PUBLIC/RESTATE_SILENT/ESTIMATE, lineup resolves, spine is edges, no Draft in the lineup",
              "entity_ids": ["n.lp.rollup"], "relation_ids": ["e.up.revenue", "e.up.arr", "e.up.cash", "e.up.burn", "e.up.runway", "e.up.headcount", "e.lp.to"],
              "params": {"require": []}})
    return C


FEED_DOC = {
    "ferrow-ledger": ("datasets/ferrow-ledger.v1.csv", "Owner ledger export: bank flows and balances, billing MRR, GL revenue, HRIS headcount, CRM customers (monthly)."),
    "ferrow-update-draft": ("datasets/ferrow-update-draft-2026-Q3.v1.csv", "The founder's typed draft figures for the Q3 2026 update (owner Draft; checked, never trusted)."),
    "ferrow-sealed-update-q2": ("datasets/ferrow-sealed-update-2026-Q2.v1.csv", "Memory: the KPI table of the sealed Q2 2026 update packet as sealed."),
    "ferrow-vdr-packet": ("datasets/ferrow-vdr-packet-2026-03-31.v1.csv", "Memory: the slots of the sealed VDR deal artifact (round close 2026-03-31) as sealed."),
    "ferrow-room-notes": ("datasets/ferrow-room-notes.v1.csv", "Owner answerable notes: room binding, locks, investor questions and answers, asks, milestones, absences, acknowledgements."),
    "update-kpi-derived": ("datasets/update-kpi-derived.v1.csv", "Mode 2 derived KPI table (opgrok-concept-update-kpi). Re-derived on every build; drift is refused."),
}


def record_schema(fid):
    doc = {"subject": "issuer id or note subject", "attribute": "attribute path", "period": "month YYYY-MM / quarter YYYY-QN / date",
           "unit": "USD | count | pct | months | status | sha256 | text | date", "value": "typed by unit; numeric compare parses it",
           "as_of": "date the row was true", "source": "export id / author role / producing envelope", "note": "free text without commas"}
    req = {"subject", "attribute", "unit", "value", "as_of"}
    return {"id": fid + ".row", "version": 1, "closed": True,
            "fields": [{"name": k, "type": "string", "required": k in req, "doc": doc[k]} for k in
                       ["subject", "attribute", "period", "unit", "value", "as_of", "source", "note"]]}


def write(path, b):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(b)


def scenario(scn, root):
    ds = os.path.join(root, "datasets")
    led = csv(ledger_rows(scn), [SYN, "Owner ledger export (monthly). Bank statement balances are the cash of record."])
    write(os.path.join(ds, "ferrow-ledger.v1.csv"), led)
    vdr_b, arr = vdr_artifact(scn)
    q2_b, pcash, prw = q2_artifact(scn)
    write(os.path.join(ds, "ferrow-vdr-deal-artifact.json"), vdr_b)
    write(os.path.join(ds, "ferrow-update-packet-2026-Q2.json"), q2_b)
    shas = {"ledger": sha(led), "vdr_art": sha(vdr_b), "q2_art": sha(q2_b)}
    files = {
        "ferrow-update-draft": csv(draft_rows(scn), [SYN, "Founder draft for the Q3 2026 update. Draft until a certificate says otherwise."]),
        "ferrow-sealed-update-q2": csv(prior_rows(scn, shas["q2_art"], pcash, prw), [SYN, "KPI table of the sealed Q2 2026 update packet (memory)."]),
        "ferrow-vdr-packet": csv(vdr_rows(scn, shas["vdr_art"], arr), [SYN, "Slots of the sealed VDR deal artifact at round close (memory)."]),
        "ferrow-room-notes": csv(notes_rows(scn, shas["ledger"]), [SYN, "Owner answerable notes (typed by a person or an MCP client acting for them)."]),
    }
    for fid, b in files.items():
        write(os.path.join(root, FEED_DOC[fid][0]), b)
    feeds = []
    for fid, (uri, desc) in FEED_DOC.items():
        p = os.path.join(root, uri)
        b = led if fid == "ferrow-ledger" else (open(p, "rb").read() if os.path.exists(p) else b"")
        feeds.append({"id": fid, "kind": "dataset", "uri": uri, "version": "1", "sha256": sha(b) if b else "sha256:pending-derive",
                      "as_of": "2026-10-02", "description": "SYNTHETIC. " + desc, "record_schema": record_schema(fid)})
    write(os.path.join(root, "feeds.json"), (json.dumps({"spec": "supergrok-tracn.feeds.v1", "feeds": feeds}, indent=2) + "\n").encode())
    write(os.path.join(root, "erd.graph.json"), (json.dumps(erd(scn), indent=2) + "\n").encode())
    intake = {"spec": "supergrok-tracn.intake.v1", "intake_id": "update-intake-%s-2026-Q3" % scn, "observed_at": "2026-10-03T03:00:00Z",
              "graph": "erd.graph.json", "claims": claims(scn, shas)}
    write(os.path.join(root, "intake.json"), (json.dumps(intake, indent=2) + "\n").encode())
    return len(intake["claims"])


def main():
    out = {}
    out["contradiction"] = scenario("contradiction", HERE)
    for s in ("happy", "unacked", "gap"):
        out[s] = scenario(s, os.path.join(HERE, "scenarios", s))
    ref = {k: str(v) for k, v in REF.items()}
    write(os.path.join(HERE, "reference.json"), (json.dumps({"note": "Independent decimal reference (make_inputs.py). Mode 2 must agree; Mode 1 checks it.",
                                                            "synthetic": SYN, "reference": ref,
                                                            "cash_end": {m: money(CASH[i]) for i, m in enumerate(MONTHS)}}, indent=2, sort_keys=True) + "\n").encode())
    print("scenarios:", out)


if __name__ == "__main__":
    main()
