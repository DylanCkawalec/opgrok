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


# ---------------- reporting period context ----------------
class Per:
    """One room's reporting periods: current, prior sealed update, and the VDR as-of bucket.
    Quarterly (canonical): 2026-Q3 / 2026-Q2 / 2026-Q1. Monthly: 2026-09 / 2026-08 / 2026-03."""

    def __init__(self, cadence):
        self.cadence = cadence
        if cadence == "quarterly":
            self.cur, self.prior, self.vdr = "2026-Q3", "2026-Q2", "2026-Q1"
            self.t, self.pt, self.vt = "q3", "q2", "q1"
        else:
            self.cur, self.prior, self.vdr = "2026-09", "2026-08", "2026-03"
            self.t, self.pt, self.vt = "m09", "m08", "m03"
        self.monthly = cadence == "monthly"
        self.unit_word = "month" if self.monthly else "quarter"
        self.growth_word = "MoM" if self.monthly else "QoQ"
        self.growth_attr = "growth.mrr_mom" if self.monthly else "growth.mrr_qoq"
        self.room = "update.ferrow." + self.cur
        self.prior_feed = "ferrow-sealed-update-" + self.pt
        self.prior_cut = "2026-07-02" if not self.monthly else "2026-09-03"

    def idx(self, p):
        """Month indexes (into MONTHS) a period spans."""
        if "-Q" in p:
            return {"2026-Q1": [0, 1, 2], "2026-Q2": [3, 4, 5], "2026-Q3": [6, 7, 8]}[p]
        return [MONTHS.index(p)]

    def last(self, p):
        return self.idx(p)[-1]

    def window(self, p):
        """T3M burn window: a quarter's months, or a month and the two before it."""
        e = self.last(p)
        return [e - 2, e - 1, e]

    def end(self, p):
        return END[MONTHS[self.last(p)]]

    def start(self, p):
        return MONTHS[self.idx(p)[0]] + "-01"


QP = Per("quarterly")


# ---------------- independent reference arithmetic (decimal) ----------------
def cash_series():
    c, out = D(OPEN), []
    for i in range(9):
        c = c + D(COLL[i]) - D(DISB[i]) + D(FIN[i])
        out.append(c)
    return out


CASH = cash_series()


def q_idx(q):
    return QP.idx(q)


def burn_t3m(q, P=QP):
    b = [D(DISB[i]) - D(COLL[i]) for i in P.window(q)]
    return (sum(b) / 3).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)


def runway(q, cash=None, P=QP):
    c = CASH[P.last(q)] if cash is None else D(cash)
    return (c / burn_t3m(q, P)).quantize(Decimal("0.1"), rounding=ROUND_FLOOR)


def growth(q, pq, P=QP):
    a, b = D(MRR[P.last(pq)]), D(MRR[P.last(q)])
    return ((b - a) / a * 100).quantize(Decimal("0.1"), rounding=ROUND_HALF_UP)


def growth_qoq(q, pq):
    return growth(q, pq, QP)


def revenue(q, P=QP):
    return sum(D(MRR[i] + SERVICES[i]) for i in P.idx(q))


def num(d):
    """Decimal -> JSON number (int when whole)."""
    return int(d) if d == d.to_integral_value() else float(d)


def money(d):
    d = D(d)
    return str(int(d)) if d == d.to_integral_value() else "%.2f" % d


def ref(P):
    """The independent reference figures for one room (keys: cur.*, prior.*, vdr.*)."""
    return {
        "cur.revenue": revenue(P.cur, P), "cur.arr": D(MRR[P.last(P.cur)] * 12), "vdr.arr": D(MRR[P.last(P.vdr)] * 12),
        "cur.growth": growth(P.cur, P.prior, P), "cur.burn": burn_t3m(P.cur, P), "prior.burn": burn_t3m(P.prior, P),
        "cur.runway": runway(P.cur, None, P), "prior.runway": runway(P.prior, None, P),
        "cur.mrr": D(MRR[P.last(P.cur)]), "prior.mrr": D(MRR[P.last(P.prior)]), "cur.cash": CASH[P.last(P.cur)],
        "prior.cash": CASH[P.last(P.prior)], "vdr.cash": CASH[P.last(P.vdr)], "cur.head": HEAD[P.last(P.cur)],
        "vdr.head": HEAD[P.last(P.vdr)], "cur.cust": CUST[P.last(P.cur)], "prior.head": HEAD[P.last(P.prior)],
        "prior.cust": CUST[P.last(P.prior)], "prior.revenue": revenue(P.prior, P),
    }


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
MREF = ref(Per("monthly"))
SEALED_Q2_CASH_WRONG = D(5762000)  # the Q2 packet counted an uncleared deposit
VDR_ARR_CONTRACTED = D(1560000)     # VDR printed contracted ARR (signed-not-live included)
V1_CASH_DELTA = D(45000)            # restated scenario: the sealed Q3 v1 counted a deposit that bounced

# holders of record in the sealed VDR artifact (all SYNTHETIC)
HOLDERS = [
    {"holder": FUND, "name": "Larkspur Seed Fund I (SYNTHETIC)", "kind": "fund", "invested": 1500000, "ownershipFd": 8.5, "node": "n.investor"},
    {"holder": "cobalt-ridge-ventures-ii", "name": "Cobalt Ridge Ventures II (SYNTHETIC)", "kind": "fund", "invested": 3000000, "ownershipFd": 17.0, "node": "n.investor.cobalt"},
    {"holder": "harbor-angels-2026", "name": "Harbor Angels 2026 syndicate (SYNTHETIC)", "kind": "angel", "invested": 400000, "ownershipFd": 2.3, "node": "n.investor.harbor"},
]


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


def per(scn):
    return Per("monthly") if scn == "monthly" else QP


def contra_of(scn):
    return scn in ("contradiction", "unacked")


def draft_rows(scn):
    P = per(scn)
    R = ref(P)
    run = "18.0" if contra_of(scn) else str(R["cur.runway"])
    p, e = P.cur, "2026-10-01"
    src = "founder-draft-" + P.cur
    return [
        (CO, "stated.mrr", p, "USD", MRR[P.last(P.cur)], e, src, "typed by the founder"),
        (CO, "stated.arr", p, "USD", MRR[P.last(P.cur)] * 12, e, src, ""),
        (CO, "stated.revenue", p, "USD", money(R["cur.revenue"]), e, src, ""),
        (CO, "stated.growth", p, "pct", str(R["cur.growth"]), e, src, "MRR " + P.growth_word),
        (CO, "stated.cash", p, "USD", money(R["cur.cash"]), e, src, ""),
        (CO, "stated.burn", p, "USD", money(R["cur.burn"].quantize(Decimal("1"), rounding=ROUND_HALF_UP)), e, src, "monthly net burn T3M"),
        (CO, "stated.runway", p, "months", run, e, src, "founder estimate" if run == "18.0" else ""),
        (CO, "stated.headcount", p, "count", R["cur.head"], e, src, ""),
        (CO, "stated.customers", p, "count", R["cur.cust"], e, src, ""),
    ]


def vdr_artifact(scn):
    arr = VDR_ARR_CONTRACTED if contra_of(scn) else REF["q1.arr"]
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
        "holdings": [{"holder": h["holder"], "name": h["name"], "kind": h["kind"], "invested": h["invested"],
                      "ownershipFd": h["ownershipFd"], "instrument": "Series Seed Preferred"} for h in HOLDERS],
        "conflicts": [],
    }
    return (json.dumps(art, indent=2, sort_keys=True) + "\n").encode(), arr


def prior_artifact(scn):
    """The last sealed update packet (memory): sealed Q2 2026, or sealed August 2026 for the monthly room."""
    P = per(scn)
    R = ref(P)
    cash = SEALED_Q2_CASH_WRONG if contra_of(scn) else R["prior.cash"]
    rw = runway(P.prior, cash, P)
    art = {
        "kind": "tracn.update-packet", "specVersion": 1, "synthetic": SYN, "appId": "tracn.update",
        "issuerId": CO, "period": P.prior, "cutoff": P.prior_cut, "status": "sealed", "version": 1,
        "kpis": {"mrr": int(R["prior.mrr"]), "arr": int(R["prior.mrr"]) * 12, "revenue": num(R["prior.revenue"]), "cash": num(cash),
                 "burn": num(R["prior.burn"]), "runway": float(rw), "headcount": R["prior.head"], "customers": R["prior.cust"]},
        "asks": [{"id": "ask.intro", "type": "intro", "status": "open"}],
        "note": "Compiled from a bank balance that included an uncleared deposit." if cash != R["prior.cash"] else "",
    }
    return (json.dumps(art, indent=2, sort_keys=True) + "\n").encode(), cash, rw


def v1_artifact():
    """restated scenario: the sealed Q3 v1 packet, compiled before a deposit bounced (SYNTHETIC)."""
    cash = CASH[8] + V1_CASH_DELTA
    art = {
        "kind": "tracn.update-packet", "specVersion": 1, "synthetic": SYN, "appId": "tracn.update",
        "issuerId": CO, "period": "2026-Q3", "cutoff": "2026-10-02", "status": "sealed", "version": 1,
        "kpis": {"mrr": MRR[8], "arr": MRR[8] * 12, "revenue": num(REF["q3.revenue"]), "cash": num(cash), "burn": num(REF["q3.burn"]),
                 "runway": float(runway("2026-Q3", cash)), "headcount": HEAD[8], "customers": CUST[8]},
        "note": "Version 1. A customer deposit of 45000 USD recorded on 2026-09-30 was returned unpaid on 2026-10-03.",
    }
    return (json.dumps(art, indent=2, sort_keys=True) + "\n").encode()


def vdr_rows(scn, art_sha, arr):
    p, e, s = "2026-03-31", "2026-03-31", "vdr-deal-artifact"
    rows = [
        (CO, "vdr.arr", p, "USD", money(arr), e, s, "VDR slot.05 ARR as sealed"),
        (CO, "vdr.cash", p, "USD", money(CASH[2]), e, s, "VDR slot.07"),
        (CO, "vdr.headcount", p, "count", HEAD[2], e, s, "VDR slot.08"),
        (CO, "vdr.packet_sha256", p, "sha256", art_sha, e, s, "sha256 of the sealed deal artifact"),
    ]
    for h in HOLDERS:
        k = "vdr.holding.%s." % h["holder"]
        rows += [
            (CO, k + "name", p, "text", h["name"], e, s, "holder of record"),
            (CO, k + "kind", p, "text", h["kind"], e, s, "fund or angel"),
            (CO, k + "invested_capital", p, "USD", h["invested"], e, s, "seed round"),
            (CO, k + "ownership_fd", p, "pct", str(h["ownershipFd"]), e, s, "fully diluted"),
            (CO, k + "instrument", p, "text", "Series Seed Preferred", e, s, ""),
        ]
    return rows


def prior_rows(scn, art_sha, cash, rw):
    P = per(scn)
    R = ref(P)
    p, e, s = P.prior, P.prior_cut, "update-packet-" + P.prior
    return [
        (CO, "sealed.mrr", p, "USD", int(R["prior.mrr"]), e, s, ""),
        (CO, "sealed.arr", p, "USD", int(R["prior.mrr"]) * 12, e, s, ""),
        (CO, "sealed.cash", p, "USD", money(cash), e, s, ""),
        (CO, "sealed.burn", p, "USD", money(R["prior.burn"]), e, s, ""),
        (CO, "sealed.runway", p, "months", str(rw), e, s, ""),
        (CO, "sealed.headcount", p, "count", R["prior.head"], e, s, ""),
        (CO, "sealed.customers", p, "count", R["prior.cust"], e, s, ""),
        (CO, "sealed.packet_sha256", p, "sha256", art_sha, e, s, "sha256 of the sealed %s update packet" % P.prior),
    ]


ACK_EDGES = ["e.c.st.runway", "e.c.q2.cash", "e.c.q2.runway", "e.c.vdr.arr"]


def notes_rows(scn, ledger_sha, v1_sha=None):
    P = per(scn)
    e, s = "2026-10-02", "owner-note"
    rows = [
        ("room", "issuer_id", "", "text", CO, e, s, ""),
        ("room", "legal_name", "", "text", "Ferrow Systems Inc. (SYNTHETIC)", e, s, "fictional"),
        ("room", "period", "", "text", P.cur, e, s, ""),
        ("room", "cadence", "", "text", P.cadence, e, s, "monthly while the seed is fresh" if P.monthly else "post-seed; monthly until the seed closed"),
        ("room", "cutoff", "", "date", "2026-10-02", e, s, ""),
        ("room", "audience", "", "text", "investors_of_record", e, s, "plus LP roll-up for " + FUND),
        ("room", "currency", "", "text", "USD", e, s, ""),
        ("room", "burn_definition", "", "text", "operating_net_burn", e, s, "disbursements minus collections; financing excluded"),
        ("room", "arr_definition", "", "text", "12x_live_mrr", e, s, "signed-not-live contracts excluded"),
        ("lock", "ledger", "", "sha256", ledger_sha, e, "full_owner", "owner locked the ledger export"),
        ("q.burn", "text", "", "text", "What drove the August burn step-up?", e, "investor:" + FUND, ""),
        ("q.burn", "status", "", "text", "answered", e, s, ""),
        ("q.burn", "answer", "", "text", "Two senior hires started in August and the annual insurance premium was prepaid [n.kpi.%s.burn]." % P.t, e, s, ""),
        ("q.burn", "first_answered", "", "text", P.cur, e, s, "remembered; not asked again"),
        ("q.restate", "text", "", "text", "Is the restated June cash balance final?" if not P.monthly else "Is the August cash balance final?", e, "investor:cobalt-ridge-ventures-ii", ""),
        ("q.restate", "status", "", "text", "answered", e, s, ""),
        ("q.restate", "answer", "", "text",
         ("Yes. The June bank statement is the figure of record [n.kpi.q2.cash]; the sealed Q2 figure [n.pv.q2.cash] counted an uncleared deposit. Both stay on the record."
          if not P.monthly else
          "Yes. The August bank statement is the figure of record [n.kpi.m08.cash] and it matches the sealed August update [n.pv.m08.cash]."), e, s, ""),
        ("q.restate", "first_answered", "", "text", P.cur, e, s, ""),
        ("q.pipeline", "text", "", "text", "When does the fleet pilot convert to a paid annual contract?", e, "investor:" + FUND, ""),
        ("q.pipeline", "status", "", "text", "open", e, s, "owner has not answered"),
        ("ask.intro", "type", "", "text", "intro", e, s, ""),
        ("ask.intro", "text", "", "text", "Intros to heads of operations at regional grocery cold-chain fleets", e, s, ""),
        ("ask.intro", "status", "", "text", "carried", e, s, "still open from the last sealed update"),
        ("ask.intro", "opened_in", "", "text", P.prior, e, s, ""),
        ("ask.intro", "carried_from", "", "text", P.prior, e, s, ""),
        ("ask.hire", "type", "", "text", "hire", e, s, ""),
        ("ask.hire", "text", "", "text", "VP Sales with mid-market logistics experience", e, s, ""),
        ("ask.hire", "status", "", "text", "open", e, s, ""),
        ("ask.hire", "opened_in", "", "text", P.cur, e, s, ""),
        ("ask.help", "type", "", "text", "help", e, s, ""),
        ("ask.help", "text", "", "text", "A reference for a SOC 2 Type II auditor", e, s, ""),
        ("ask.help", "status", "", "text", "in_progress", e, s, "two names received; first call booked"),
        ("ask.help", "opened_in", "", "text", P.cur, e, s, ""),
        ("ms.soc2", "date", "", "date", "2026-08-14", e, s, ""),
        ("ms.soc2", "text", "", "text", "SOC 2 Type I report issued", e, s, ""),
        ("ms.pilot", "date", "", "date", "2026-09-22", e, s, ""),
        ("ms.pilot", "text", "", "text", "Paid pilot signed with a regional cold-chain fleet operator", e, s, ""),
        ("absence.nrr", "code", P.cur, "text", "not_tracked", e, s, "cohort revenue not tracked yet"),
        ("lp", "fund", "", "text", "Larkspur Seed Fund I (SYNTHETIC)", e, s, ""),
        ("lp", "holder_id", "", "text", FUND, e, s, ""),
        ("lp", "assessment", P.cur, "text", "not_assessed", e, s, "GP has not rated vs plan"),
        ("lp", "fair_value", P.cur, "text", "not_marked", e, s, "the GP's mark; never derived by the app"),
    ]
    if contra_of(scn):
        rows.append(("gap.customers", "reason", P.cur, "text", "September CRM export not attached", e, s, ""))
        rows.append(("gap.customers", "status", P.cur, "text", "needs_evidence", e, s, ""))
    if scn == "gap":
        rows.append(("gap.cash", "reason", P.cur, "text", "September bank statement not attached", e, s, ""))
        rows.append(("gap.cash", "status", P.cur, "text", "needs_evidence", e, s, ""))
    if scn == "contradiction":
        for eid in ACK_EDGES:
            rows.append(("ack", eid, P.cur, "text", "acknowledged", e, "full_owner", "both figures print; nothing averaged"))
    if scn == "restated":
        rows += [
            ("supersede", "packet_file", "", "text", "datasets/ferrow-update-packet-2026-Q3.v1.json", e, "full_owner", "the sealed version 1 of this period"),
            ("supersede", "content_hash", "", "sha256", v1_sha, e, "full_owner", "pinned bytes of version 1"),
            ("supersede", "reason", "", "text", "A 45000 USD customer deposit counted at 2026-09-30 was returned unpaid on 2026-10-03", e, "full_owner", ""),
            ("restate", "cash", P.cur, "text", "acknowledged", e, "full_owner", "both versions stay on the record"),
            ("restate", "runway", P.cur, "text", "acknowledged", e, "full_owner", "follows the cash restatement"),
        ]
    return rows


# ---------------- ERD ----------------
COLLAPSE = {"company": ["issuerId"], "process": ["roomId"], "period": ["periodId"], "kpi": ["kpiRole", "period", "source"],
            "statement": ["kpiRole", "period", "author"], "evidence": ["sha256"], "packet": ["contentHash"],
            "question": ["questionId"], "ask": ["askType", "target"], "milestone": ["milestoneId"], "narrative": ["period"],
            "lp_report": ["holderId", "period"], "investor": ["holderId"], "gap": ["slot", "period"]}


def erd(scn, shas):
    P = per(scn)
    R = ref(P)
    T, PT, VT = P.t, P.pt, P.vt
    contra = contra_of(scn)
    N, E = [], []

    def n(id, k_, fam, trust, name, share="workspace", **p):
        key = "~".join(str(p[f]) for f in COLLAPSE[k_])
        N.append({"id": id, "kind": k_, "fam": fam, "trust": trust, "share": share, "key": key, "name": name, "p": p})

    def e(id, v, a, b, fam, trust="Saved", **p):
        E.append({"id": id, "v": v, "from": a, "to": b, "fam": fam, "trust": trust, "p": p})

    n("n.company", "company", "fact", "Saved", "Ferrow Systems Inc. (SYNTHETIC)", issuerId=CO, legalName="Ferrow Systems Inc. (SYNTHETIC)")
    n("n.process", "process", "classification", "Saved", ("%s update room" % P.cur) if P.monthly else "Q3 2026 update room", roomId=P.room,
      cadence=P.cadence, cutoff="2026-10-02", audience="investors_of_record", period=P.cur)
    for h in HOLDERS:
        n(h["node"], "investor", "pointer", "Saved", h["name"], share="pointer", holderId=h["holder"],
          fundName=h["name"], instrument="series_seed_preferred")
    for tok_, per_ in ((VT, P.vdr), (PT, P.prior), (T, P.cur)):
        n("n.period." + tok_, "period", "classification", "Saved", per_, periodId=per_,
          start=P.start(per_), end=P.end(per_), kind="month" if P.monthly else "quarter")
    n("n.ev.ledger", "evidence", "evidence", "Saved", "Owner ledger export (bank, billing, GL, HRIS, CRM)",
      filename="ferrow-ledger.v1.csv", sha256=shas["ledger"], origin="owner", asOf="2026-10-02")
    n("n.ev.notes", "evidence", "evidence", "Saved", "Owner room notes (answers, asks, locks)",
      filename="ferrow-room-notes.v1.csv", sha256=shas["notes"], origin="owner", asOf="2026-10-02")
    n("n.ev.draft", "evidence", "evidence", "Draft", "Founder's draft figures",
      filename="ferrow-update-draft-%s.v1.csv" % P.cur, sha256=shas["draft"], origin="owner", asOf="2026-10-01")
    n("n.pk.vdr", "packet", "pointer", "Saved", "Sealed VDR deal artifact (2026-03-31)", share="pointer", packetKind="vdr_deal_artifact",
      roomId="vdr.ferrow-seed-2026", asOf="2026-03-31", contentHash=shas["vdr_art"])
    n("n.pk." + PT, "packet", "pointer", "Saved", "Sealed %s update packet" % P.prior if P.monthly else "Sealed Q2 2026 update packet", share="pointer",
      packetKind="update_packet", roomId="update.ferrow." + P.prior, asOf=P.prior_cut, contentHash=shas["prior_art"])
    if scn == "restated":
        n("n.pk.q3v1", "packet", "pointer", "Saved", "Sealed Q3 2026 update packet, version 1 (superseded)", share="pointer",
          packetKind="update_packet", roomId=P.room, asOf="2026-10-02", contentHash=shas["v1_art"])
    kpis3 = [("mrr", "MRR at period end", "Saved"), ("arr", "ARR (12 x MRR)", "Saved"), ("revenue", "Revenue (%s)" % P.unit_word, "Saved"),
             ("growth", "MRR growth " + P.growth_word, "Saved"), ("cash", "Bank cash at period end", "Saved"), ("burn", "Net burn (T3M mean)", "Saved"),
             ("runway", "Runway (months)", "Saved"), ("headcount", "Headcount", "Saved"),
             ("customers", "Customers", "Needs evidence" if contra else "Saved"), ("nrr", "Net revenue retention", "Absence")]
    for k, name, t in kpis3:
        extra = {"absenceCode": "not_tracked"} if k == "nrr" else {}
        n("n.kpi.%s.%s" % (T, k), "kpi", "measurement", t, name, kpiRole=k, period=P.cur, source="ledger", **extra)
    pe, ve = P.end(P.prior), P.end(P.vdr)
    for k, name in [("mrr", "MRR at " + pe), ("cash", "Bank cash at " + pe), ("runway", "Runway at %s (restated)" % P.prior)]:
        n("n.kpi.%s.%s" % (PT, k), "kpi", "measurement", "Saved", name, kpiRole=k, period=P.prior, source="ledger")
    for k, name in [("arr", "ARR at %s (live MRR x 12)" % ve), ("cash", "Bank cash at " + ve), ("headcount", "Headcount at " + ve)]:
        n("n.kpi.%s.%s" % (VT, k), "kpi", "measurement", "Saved", name, kpiRole=k, period=P.vdr, source="ledger")
    sealed_word = ("Sealed %s" % P.prior) if P.monthly else "Sealed Q2"
    for pid, k, name in [(PT, "mrr", sealed_word + " MRR"), (PT, "cash", sealed_word + " cash"), (PT, "runway", sealed_word + " runway"),
                         ("vdr", "arr", "VDR ARR"), ("vdr", "cash", "VDR cash"), ("vdr", "headcount", "VDR headcount")]:
        n("n.pv.%s.%s" % (pid, k), "kpi", "measurement", "Saved", name, kpiRole=k,
          period=P.prior if pid == PT else P.vdr, source="sealed_" + pid)
    stated = ["mrr", "arr", "revenue", "growth", "cash", "burn", "runway", "headcount", "customers"]
    for k in stated:
        n("n.st." + k, "statement", "assertion", "Draft", "Founder states " + k, kpiRole=k, period=P.cur, author="founder")
    n("n.q.burn", "question", "assertion", "Saved", "What drove the August burn step-up?", questionId="q.burn", status="answered", askedBy="investor")
    n("n.q.restate", "question", "assertion", "Saved", "Is the restated June cash balance final?" if not P.monthly else "Is the August cash balance final?",
      questionId="q.restate", status="answered", askedBy="investor")
    n("n.q.pipeline", "question", "assertion", "Draft", "When does the fleet pilot convert?", questionId="q.pipeline", status="open", askedBy="investor")
    for a, tgt, st in [("intro", "heads-of-ops-regional-grocery-fleets", "carried"), ("hire", "vp-sales-mid-market-logistics", "open"),
                       ("help", "soc2-type2-auditor-reference", "in_progress")]:
        n("n.ask." + a, "ask", "classification", "Saved", "Ask: " + a, askType=a, target=tgt, status=st)
    n("n.ms.soc2", "milestone", "assertion", "Saved", "SOC 2 Type I report issued", milestoneId="ms.soc2", date="2026-08-14")
    n("n.ms.pilot", "milestone", "assertion", "Saved", "Paid pilot signed", milestoneId="ms.pilot", date="2026-09-22")
    n("n.narrative", "narrative", "assertion", "Draft", "Highlights and lowlights prose (helper Draft)", period=P.cur, scan="numerals.scan")
    n("n.lp.rollup", "lp_report", "pointer", "Saved", "LP portfolio roll-up row", share="pointer", holderId=FUND, period=P.cur)
    if contra:
        n("n.gap.customers", "gap", "gap", "Needs evidence", "September customers not evidenced", slot="09_customers", period=P.cur,
          reason="September CRM export not attached", absenceCode="needs_evidence")
    if scn == "gap":
        n("n.gap.cash", "gap", "gap", "Needs evidence", "September bank statement not attached", slot="10_cash", period=P.cur,
          reason="September bank statement not attached", absenceCode="needs_evidence")

    # the value each Saved ledger kpi asserts, with the claim that must certify it (lockId)
    pr_cash = SEALED_Q2_CASH_WRONG if contra else R["prior.cash"]
    vdr_arr = VDR_ARR_CONTRACTED if contra else R["vdr.arr"]
    K = lambda tok_, k: "n.kpi.%s.%s" % (tok_, k)
    VAL = {K(T, "mrr"): (R["cur.mrr"], "USD", "c01.mrr-" + T), K(T, "arr"): (R["cur.arr"], "USD", "c11.arr-" + T),
           K(T, "revenue"): (R["cur.revenue"], "USD", "c10.revenue-" + T), K(T, "growth"): (R["cur.growth"], "pct", "c12.growth-" + T),
           K(T, "cash"): (R["cur.cash"], "USD", "c02.cash-" + T), K(T, "burn"): (R["cur.burn"], "USD", "c13.burn-" + T),
           K(T, "runway"): (R["cur.runway"], "months", "c14.runway-" + T), K(T, "headcount"): (R["cur.head"], "count", "c03.headcount-" + T),
           K(PT, "mrr"): (R["prior.mrr"], "USD", "c05.mrr-" + PT), K(PT, "cash"): (R["prior.cash"], "USD", "c06.cash-" + PT),
           K(PT, "runway"): (R["prior.runway"], "months", "c17.runway-" + PT), K(VT, "arr"): (R["vdr.arr"], "USD", "c16.arr-" + VT),
           K(VT, "cash"): (R["vdr.cash"], "USD", "c07.cash-" + VT), K(VT, "headcount"): (R["vdr.head"], "count", "c08.headcount-" + VT),
           "n.pv.%s.mrr" % PT: (R["prior.mrr"], "USD", "c46.sealed-%s-mrr" % PT), "n.pv.%s.cash" % PT: (pr_cash, "USD", "c45.sealed-%s-cash" % PT),
           "n.pv.%s.runway" % PT: (runway(P.prior, pr_cash, P), "months", "c47.sealed-%s-runway" % PT), "n.pv.vdr.arr": (vdr_arr, "USD", "c40.vdr-arr"),
           "n.pv.vdr.cash": (R["vdr.cash"], "USD", "c41.vdr-cash"), "n.pv.vdr.headcount": (R["vdr.head"], "count", "c42.vdr-headcount")}
    for x in N:
        if x["id"] in VAL and x["trust"] == "Saved" and not (scn == "gap" and x["id"] in (K(T, "cash"), K(T, "runway"))):
            v, unit, lock = VAL[x["id"]]
            x["p"].update({"value": num(D(v)), "unit": unit, "lockId": "update." + lock})
    # Type A questions carry the answer as a quote of the pinned room-notes bytes (m2.quote.in_bytes)
    ans = {r[0]: r[4] for r in notes_rows(scn, shas["ledger"], shas.get("v1_art")) if r[1] == "answer"}
    for x in N:
        q = x["id"][2:] if x["kind"] == "question" else None
        if q in ans:
            x["p"].update({"answer": ans[q], "quote": ans[q], "sourceSha256": shas["notes"], "firstAnswered": P.cur})

    for tok_ in (VT, PT, T):
        e("e.rep." + tok_, "REPORTS", "n.company", "n.period." + tok_, "support")
    e("e.gates", "GATES", "n.period." + T, "n.process", "gate")
    e("e.holds", "HOLDS", "n.investor", "n.company", "support")
    for h in HOLDERS[1:]:
        e("e.holds." + h["node"].split(".")[-1], "HOLDS", h["node"], "n.company", "support")
    e("e.cov.vdr", "COVERS", "n.pk.vdr", "n.period." + VT, "support")
    e("e.cov." + PT, "COVERS", "n.pk." + PT, "n.period." + PT, "support")
    if scn == "restated":
        e("e.sup.q3v1", "SUPERSEDES", "n.process", "n.pk.q3v1", "support")
        e("e.cov.q3v1", "COVERS", "n.pk.q3v1", "n.period." + T, "support")
    for k, _, t in kpis3:
        e("e.mi.%s.%s" % (T, k), "MEASURED_IN", K(T, k), "n.period." + T, "support", "Absence" if k == "nrr" else ("Needs evidence" if t == "Needs evidence" else "Saved"))
    for k in ("mrr", "revenue", "cash", "burn", "headcount", "customers"):
        e("e.src.%s.%s" % (T, k), "SOURCED_FROM", K(T, k), "n.ev.ledger", "spine", "Needs evidence" if (k == "customers" and contra) else "Saved")
    for nid in (K(PT, "mrr"), K(PT, "cash"), K(VT, "arr"), K(VT, "cash"), K(VT, "headcount")):
        e("e.src." + nid[6:], "SOURCED_FROM", nid, "n.ev.ledger", "spine")
    for a, b in [((T, "arr"), (T, "mrr")), ((T, "growth"), (T, "mrr")), ((T, "growth"), (PT, "mrr")), ((T, "runway"), (T, "cash")),
                 ((T, "runway"), (T, "burn")), ((PT, "runway"), (PT, "cash"))]:
        e("e.der.%s.%s.%s.%s" % (a[0], a[1], b[0], b[1]), "DERIVED_FROM", K(*a), K(*b), "spine")
    e("e.rf." + T, "ROLLS_FORWARD", K(T, "cash"), K(PT, "cash"), "spine")
    for k in stated:
        e("e.st." + k, "STATES", "n.st." + k, K(T, k), "support", "Draft")
    pre = "e.c." if contra else "e.r."
    pairs = [(pre + "st.runway", "n.st.runway", K(T, "runway")),
             (pre + PT + ".cash", "n.pv.%s.cash" % PT, K(PT, "cash")),
             (pre + PT + ".runway", "n.pv.%s.runway" % PT, K(PT, "runway")),
             (pre + "vdr.arr", "n.pv.vdr.arr", K(VT, "arr"))]
    for eid, a, b in pairs:
        fam = "support" if a.startswith("n.st.") else "spine"
        e(eid, "CONTRADICTS" if eid.startswith("e.c.") else "RECONCILES", a, b, fam, averaged=False)
    for eid, a, b in [("e.r.%s.mrr" % PT, "n.pv.%s.mrr" % PT, K(PT, "mrr")), ("e.r.vdr.cash", "n.pv.vdr.cash", K(VT, "cash")),
                      ("e.r.vdr.headcount", "n.pv.vdr.headcount", K(VT, "headcount"))]:
        e(eid, "RECONCILES", a, b, "spine")
    for pid, ks in [(PT, ("mrr", "cash", "runway")), ("vdr", ("arr", "cash", "headcount"))]:
        for k in ks:
            e("e.in.%s.%s" % (pid, k), "CONTAINS", "n.pk." + pid, "n.pv.%s.%s" % (pid, k), "support")
    e("e.ans.burn", "ANSWERS", "n.q.burn", K(T, "burn"), "support")
    e("e.ans.restate", "ANSWERS", "n.q.restate", K(PT, "cash"), "support")
    for q in ("burn", "restate", "pipeline"):
        e("e.raised." + q, "RAISED_IN", "n.q." + q, "n.process", "support", "Draft" if q == "pipeline" else "Saved")
    for a in ("intro", "hire", "help"):
        e("e.ask." + a, "ASKS", "n.ask." + a, "n.investor", "support")
    for m in ("soc2", "pilot"):
        e("e.occ." + m, "OCCURRED_IN", "n.ms." + m, "n.period." + T, "support")
    for k in ("mrr", "arr", "growth", "cash", "runway"):
        e("e.cite." + k, "CITES", "n.narrative", K(T, k), "support", "Draft")
    for k in ("revenue", "arr", "cash", "burn", "runway", "headcount"):
        e("e.up." + k, "ROLLS_UP", K(T, k), "n.lp.rollup", "support")
    e("e.lp.to", "REPORTS_TO", "n.lp.rollup", "n.investor", "support")
    if contra:
        e("e.blk.customers", "BLOCKED_BY", K(T, "customers"), "n.gap.customers", "gate", "Needs evidence")
    if scn == "gap":
        e("e.blk.cash", "BLOCKED_BY", K(T, "cash"), "n.gap.cash", "gate", "Needs evidence")

    spine = [x["id"] for x in E if x["fam"] == "spine" and x["trust"] == "Saved"]
    support = [x["id"] for x in E if x["fam"] == "support" and x["trust"] == "Saved"]
    gaps = [x["id"] for x in N if x["kind"] == "gap"]
    omit = sorted([x["id"] for x in N + E if x["trust"] == "Draft"])
    return {
        "kind": "tracn.room-graph", "specVersion": 2, "appId": "tracn.update", "roomId": P.room,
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
    P = per(scn)
    R = ref(P)
    T, PT, VT = P.t, P.pt, P.vt
    contra = contra_of(scn)
    C = []
    me = lambda per_: MONTHS[P.last(per_)]          # the month a period ends in (ledger rows are monthly)
    pend = lambda per_: P.end(per_)
    QW = (P.cur + " ") if P.monthly else "Q3 2026 "
    PW = P.prior if P.monthly else "Q2 2026"

    def de(cid, text, feed, match, expected, ents, rels=(), tol=0):
        p = {"match": match, "field": "value", "expected": expected}
        if isinstance(expected, (int, float)):
            p["tolerance"] = tol
        C.append({"claim_id": "update." + cid, "text": text, "kind": "dataset_equals", "entity_ids": list(ents),
                  "relation_ids": list(rels), "feed": feed, "params": p})

    L, DV, DR, VD, PR, NT = ("ferrow-ledger", "update-kpi-derived", "ferrow-update-draft", "ferrow-vdr-packet",
                             P.prior_feed, "ferrow-room-notes")
    K = lambda tok_, k: "n.kpi.%s.%s" % (tok_, k)
    m = lambda a, p, unit=None: {k: v for k, v in {"subject": CO, "attribute": a, "period": p, "unit": unit}.items() if v is not None}
    # ledger (owner exports)
    de("c01.mrr-" + T, "MRR at %s is %s USD (billing export)" % (pend(P.cur), "{:,}".format(int(R["cur.mrr"]))), L, m("mrr", me(P.cur)), int(R["cur.mrr"]), [K(T, "mrr")], ["e.mi.%s.mrr" % T, "e.src.%s.mrr" % T])
    de("c02.cash-" + T, "Bank cash at %s is %s USD (bank statement)" % (pend(P.cur), money(R["cur.cash"])), L, m("cash.end", me(P.cur)), num(R["cur.cash"]),
       [K(T, "cash")] + (["n.gap.cash"] if scn == "gap" else []), ["e.mi.%s.cash" % T, "e.src.%s.cash" % T] + (["e.blk.cash"] if scn == "gap" else []))
    de("c03.headcount-" + T, "Headcount at %s is %d" % (pend(P.cur), R["cur.head"]), L, m("headcount", me(P.cur)), R["cur.head"], [K(T, "headcount")], ["e.mi.%s.headcount" % T, "e.src.%s.headcount" % T])
    de("c04.customers-" + T, "Customers at %s: the draft says %d" % (pend(P.cur), R["cur.cust"]), L, m("customers", me(P.cur)), R["cur.cust"],
       [K(T, "customers"), "n.st.customers"], ["e.mi.%s.customers" % T, "e.src.%s.customers" % T, "e.st.customers"] + (["e.blk.customers"] if contra else []))
    de("c05.mrr-" + PT, "MRR at %s is %d USD" % (pend(P.prior), R["prior.mrr"]), L, m("mrr", me(P.prior)), int(R["prior.mrr"]), [K(PT, "mrr")], ["e.src.%s.mrr" % PT])
    de("c06.cash-" + PT, "Bank cash at %s is %s USD (%s statement)" % (pend(P.prior), money(R["prior.cash"]), "August" if P.monthly else "June"), L,
       m("cash.end", me(P.prior)), num(R["prior.cash"]), [K(PT, "cash")], ["e.src.%s.cash" % PT])
    de("c07.cash-" + VT, "Bank cash at 2026-03-31 is %s USD" % money(R["vdr.cash"]), L, m("cash.end", "2026-03"), num(R["vdr.cash"]), [K(VT, "cash")], ["e.src.%s.cash" % VT])
    de("c08.headcount-" + VT, "Headcount at 2026-03-31 is %d" % R["vdr.head"], L, m("headcount", "2026-03"), R["vdr.head"], [K(VT, "headcount")], ["e.src.%s.headcount" % VT])
    # derived (Mode 2 table) vs the independent decimal reference in this file
    de("c10.revenue-" + T, "%srevenue is %s USD (sum of monthly GL revenue)" % (QW, money(R["cur.revenue"])), DV, m("revenue.total", P.cur), num(R["cur.revenue"]),
       [K(T, "revenue")], ["e.mi.%s.revenue" % T, "e.src.%s.revenue" % T])
    de("c11.arr-" + T, "ARR at %s is %s USD (12 x live MRR)" % (QW.strip(), money(R["cur.arr"])), DV, m("arr.end", P.cur), num(R["cur.arr"]), [K(T, "arr")], ["e.mi.%s.arr" % T, "e.der.%s.arr.%s.mrr" % (T, T)])
    de("c12.growth-" + T, "MRR grew %s%% %s in %s" % (R["cur.growth"], P.growth_word, QW.strip()), DV, m(P.growth_attr, P.cur), num(R["cur.growth"]), [K(T, "growth")],
       ["e.mi.%s.growth" % T, "e.der.%s.growth.%s.mrr" % (T, T), "e.der.%s.growth.%s.mrr" % (T, PT)])
    de("c13.burn-" + T, "%soperating net burn (T3M mean) is %s USD per month" % (QW, money(R["cur.burn"])), DV, m("burn.t3m", P.cur), num(R["cur.burn"]),
       [K(T, "burn")], ["e.mi.%s.burn" % T, "e.src.%s.burn" % T])
    de("c14.runway-" + T, "Runway at %s is %s months (bank cash / T3M burn, floored)" % (QW.strip(), R["cur.runway"]), DV, m("runway.months", P.cur), num(R["cur.runway"]),
       [K(T, "runway")], ["e.mi.%s.runway" % T, "e.der.%s.runway.%s.cash" % (T, T), "e.der.%s.runway.%s.burn" % (T, T)])
    de("c15.rollforward-" + T, "%sbank cash rolls forward from %s with zero residual" % (QW, PW), DV, m("rollforward.status", P.cur), "ties", [], ["e.rf." + T])
    de("c16.arr-" + VT, "ARR at 2026-03-31 is %s USD (12 x live MRR)" % money(R["vdr.arr"]), DV, m("arr.end", P.vdr), num(R["vdr.arr"]), [K(VT, "arr")], ["e.src.%s.arr" % VT])
    de("c17.runway-" + PT, "Restated %s runway is %s months" % (PW, R["prior.runway"]), DV, m("runway.months", P.prior), num(R["prior.runway"]), [K(PT, "runway")], ["e.der.%s.runway.%s.cash" % (PT, PT)])
    # the founder's draft, checked against the computed figure
    st = {r[1][7:]: r for r in draft_rows(scn)}
    for k, cid in [("mrr", "c20"), ("arr", "c21"), ("revenue", "c22"), ("growth", "c23"), ("cash", "c24"), ("burn", "c25"), ("runway", "c26"), ("headcount", "c27")]:
        unit = st[k][3]
        v = st[k][4]
        exp = float(v) if unit in ("pct", "months") else int(D(v))
        target = {"mrr": "mrr.end", "arr": "arr.end", "revenue": "revenue.total", "growth": P.growth_attr,
                  "cash": "cash.end", "burn": "burn.t3m", "runway": "runway.months", "headcount": "headcount.end"}[k]
        tol = 0.5 if k == "burn" else 0
        de("%s.stated-%s" % (cid, k), "The draft states %s %s as %s %s" % ("Q3" if not P.monthly else P.cur, k, v, unit), DV, m(target, P.cur), exp,
           ["n.st." + k] + (["n.ev.draft"] if k == "mrr" else []), ["e.st." + k], tol)
    # reconciliation findings (mismatch is a certified fact; match is a certified fact)
    pre = "e.c." if contra else "e.r."
    want = "mismatch" if contra else "match"
    de("c30.check-stated-runway", "The draft's %s runway vs the computed runway: %s" % ("Q3" if not P.monthly else P.cur, want), DV, m("check.stated.runway", P.cur), want, [], [pre + "st.runway"])
    de("c31.check-prior-cash", "Sealed %s cash vs the %s bank statement: %s" % (PW, "August" if P.monthly else "June", want), DV, m("check.prior.cash", P.prior), want, [], [pre + PT + ".cash"])
    de("c32.check-prior-runway", "Sealed %s runway vs restated %s runway: %s" % (PW, PW, want), DV, m("check.prior.runway", P.prior), want, [], [pre + PT + ".runway"])
    de("c33.check-vdr-arr", "VDR ARR vs ledger ARR at 2026-03-31: %s" % want, DV, m("check.vdr.arr", P.vdr), want, [], [pre + "vdr.arr"])
    de("c34.check-prior-mrr", "Sealed %s MRR vs ledger MRR: match" % PW, DV, m("check.prior.mrr", P.prior), "match", [], ["e.r.%s.mrr" % PT])
    de("c35.check-vdr-cash", "VDR cash vs ledger cash at 2026-03-31: match", DV, m("check.vdr.cash", P.vdr), "match", [], ["e.r.vdr.cash"])
    de("c36.check-vdr-headcount", "VDR headcount vs ledger headcount at 2026-03-31: match", DV, m("check.vdr.headcount", P.vdr), "match", [], ["e.r.vdr.headcount"])
    # memory: the prior sealed packets as they were sealed
    vd = {r[1]: r for r in vdr_rows(scn, shas["vdr_art"], VDR_ARR_CONTRACTED if contra else REF["q1.arr"])}
    pr_cash = SEALED_Q2_CASH_WRONG if contra else R["prior.cash"]
    de("c40.vdr-arr", "The sealed VDR packet printed ARR %s USD" % vd["vdr.arr"][4], VD, m("vdr.arr", "2026-03-31"), int(D(vd["vdr.arr"][4])), ["n.pv.vdr.arr"], ["e.in.vdr.arr"])
    de("c41.vdr-cash", "The sealed VDR packet printed cash %s USD" % money(CASH[2]), VD, m("vdr.cash", "2026-03-31"), num(CASH[2]), ["n.pv.vdr.cash"], ["e.in.vdr.cash"])
    de("c42.vdr-headcount", "The sealed VDR packet printed headcount %d" % HEAD[2], VD, m("vdr.headcount", "2026-03-31"), HEAD[2], ["n.pv.vdr.headcount"], ["e.in.vdr.headcount"])
    de("c43.vdr-hash", "The VDR deal artifact on file hashes to the pinned packet sha256", VD, m("vdr.packet_sha256", "2026-03-31"), shas["vdr_art"], ["n.pk.vdr"], ["e.cov.vdr"])
    for h, sfx in zip(HOLDERS, ("", "b", "c")):
        rel = "e.holds" + ("" if not sfx else "." + h["node"].split(".")[-1])
        de("c44%s.holding-%s" % (sfx, h["holder"]), "%s invested %s USD at the seed (VDR holding)" % (h["name"].replace(" (SYNTHETIC)", ""), "{:,}".format(h["invested"])),
           VD, m("vdr.holding.%s.invested_capital" % h["holder"], "2026-03-31"), h["invested"], [h["node"]], [rel])
        de("c65%s.ownership-%s" % (sfx, h["holder"]), "%s owns %s%% fully diluted (VDR holding)" % (h["name"].replace(" (SYNTHETIC)", ""), h["ownershipFd"]),
           VD, m("vdr.holding.%s.ownership_fd" % h["holder"], "2026-03-31"), h["ownershipFd"], [h["node"]], [rel])
    sw = ("sealed %s" % P.prior) if P.monthly else "sealed Q2"
    de("c45.sealed-%s-cash" % PT, "The %s packet printed cash %s USD" % (sw, money(pr_cash)), PR, m("sealed.cash", P.prior), num(pr_cash), ["n.pv.%s.cash" % PT], ["e.in.%s.cash" % PT])
    de("c46.sealed-%s-mrr" % PT, "The %s packet printed MRR %d USD" % (sw, R["prior.mrr"]), PR, m("sealed.mrr", P.prior), int(R["prior.mrr"]), ["n.pv.%s.mrr" % PT], ["e.in.%s.mrr" % PT])
    de("c47.sealed-%s-runway" % PT, "The %s packet printed runway %s months" % (sw, runway(P.prior, pr_cash, P)), PR, m("sealed.runway", P.prior), float(runway(P.prior, pr_cash, P)),
       ["n.pv.%s.runway" % PT], ["e.in.%s.runway" % PT])
    de("c48.sealed-%s-hash" % PT, "The %s packet on file hashes to the pinned sha256" % sw, PR, m("sealed.packet_sha256", P.prior), shas["prior_art"], ["n.pk." + PT], ["e.cov." + PT])
    # owner notes (answerable notes, typed)
    nm = lambda s, a, p=None: {k: v for k, v in {"subject": s, "attribute": a, "period": p}.items() if v is not None}
    if scn == "restated":
        de("c49.superseded-q3v1", "The owner pinned the sealed Q3 version 1 packet this version supersedes", NT, nm("supersede", "content_hash"), shas["v1_art"],
           ["n.pk.q3v1"], ["e.sup.q3v1", "e.cov.q3v1"])
        for k in ("cash", "runway"):
            de("c49.restate-" + k, "The owner acknowledged the %s restatement against version 1 (both versions stay on the record)" % k, NT, nm("restate", k, P.cur), "acknowledged", [], ["e.sup.q3v1"])
    de("c50.cutoff", "The room cut-off is 2026-10-02", NT, nm("room", "cutoff"), "2026-10-02", ["n.process", "n.period." + T], ["e.gates"])
    de("c51.issuer", "The issuer is ferrow-systems", NT, nm("room", "issuer_id"), CO, ["n.company", "n.period." + VT, "n.period." + PT], ["e.rep." + VT, "e.rep." + PT, "e.rep." + T])
    de("c52.ledger-lock", "The owner locked the ledger export by its sha256", NT, nm("lock", "ledger"), shas["ledger"], ["n.ev.ledger", "n.ev.notes"])
    de("c53.q-burn", "Investor question q.burn is answered", NT, nm("q.burn", "status"), "answered", ["n.q.burn"], ["e.ans.burn", "e.raised.burn"])
    de("c54.q-restate", "Investor question q.restate is answered", NT, nm("q.restate", "status"), "answered", ["n.q.restate"], ["e.ans.restate", "e.raised.restate"])
    de("c55.q-pipeline", "Investor question q.pipeline is open", NT, nm("q.pipeline", "status"), "open", ["n.q.pipeline"], ["e.raised.pipeline"])
    for a, stt in (("intro", "carried"), ("hire", "open"), ("help", "in_progress")):
        de("c56.ask-" + a, "Ask ask.%s is typed %s" % (a, a), NT, nm("ask." + a, "type"), a, ["n.ask." + a], ["e.ask." + a])
        de("c57.ask-%s-status" % a, "Ask ask.%s is %s in its lifecycle" % (a, stt), NT, nm("ask." + a, "status"), stt, ["n.ask." + a])
    de("c57.ms-soc2", "SOC 2 Type I report issued 2026-08-14", NT, nm("ms.soc2", "date"), "2026-08-14", ["n.ms.soc2"], ["e.occ.soc2"])
    de("c58.ms-pilot", "Paid pilot signed 2026-09-22", NT, nm("ms.pilot", "date"), "2026-09-22", ["n.ms.pilot"], ["e.occ.pilot"])
    de("c59.nrr-absence", "NRR is a typed Absence: not_tracked", NT, nm("absence.nrr", "code", P.cur), "not_tracked", [K(T, "nrr")], ["e.mi.%s.nrr" % T])
    if contra:
        de("c60.gap-customers", "The owner recorded the customers gap: September CRM export not attached", NT, nm("gap.customers", "reason", P.cur),
           "September CRM export not attached", ["n.gap.customers"])
    if scn == "gap":
        de("c60.gap-cash", "The owner recorded the cash gap: September bank statement not attached", NT, nm("gap.cash", "reason", P.cur),
           "September bank statement not attached", ["n.gap.cash"])
    if contra:
        for eid in ACK_EDGES:
            de("c61.ack-" + eid[4:].replace(".", "-"), "The owner acknowledged contradiction %s (both figures print)" % eid, NT, nm("ack", eid, P.cur), "acknowledged", [], [eid])
    de("c62.cadence", "The update cadence is " + P.cadence, NT, nm("room", "cadence"), P.cadence, ["n.process"])
    de("c63.audience", "The audience is the investors of record", NT, nm("room", "audience"), "investors_of_record", ["n.process"])
    de("c64.burn-definition", "Burn is operating net burn (financing excluded)", NT, nm("room", "burn_definition"), "operating_net_burn", [K(T, "burn")])
    de("c66.fair-value-absence", "The GP mark is a typed Absence: not_marked", NT, nm("lp", "fair_value", P.cur), "not_marked", ["n.lp.rollup"], ["e.lp.to"])
    # S0 Mode 2 rules over the app definition (docs/schemas), certified by Mode 1 (rule_holds / grammar_conforms)
    DOCS = "../docs" if scn == "contradiction" else "../../../docs"

    def s0(cid, text, circuit, expect, cons, ents=(), rels=(), **extra):
        p = {"circuit": circuit, "docs": DOCS, "app": "update", "expect": expect, "constraints": list(cons)}
        p.update(extra)
        C.append({"claim_id": "update." + cid, "text": text, "kind": "rule_holds", "entity_ids": list(ents), "relation_ids": list(rels), "params": p})
    s0("c71.cutoff-holds", "No locked Update element is dated or sourced after the 2026-10-02 cut-off", "m2.cutoff.gate", "PASS", ["C-CU1", "C-CU2", "C-CU3"], ["n.ev.ledger"])
    s0("c72.collapse-holds", "Every Update node carries its collapse key and no two nodes share one (sealed prior cash and VDR cash stay two nodes)", "m2.graph.collapse", "PASS",
       ["C-CO1", "C-CO2", "C-CO3"], ["n.pv.%s.cash" % PT, "n.pv.vdr.cash"])
    s0("c73.lineup-projects", "The Update lineup projects: no Draft id prints, the spine is edges with Saved endpoints, printed nodes are shared", "m2.lineup.project", "PASS", [], ["n.period." + T])
    s0("c74.letter-subset", "Every packet letter line names only printed nodes and edges", "m2.letter.subset", "PASS", ["C-LS1", "C-LS2", "C-LS3"], ["n.process"], [], letter="letter.lines.json")
    s0("c75.letter-numerals-bound", "Every figure in the packet letter lines is the value of a Saved node the line names", "m2.numerals.scan", "PASS", ["C-NU1", "C-NU2", "C-NU3"], [K(T, "mrr")], [], letter="letter.lines.json")
    s0("c76.answers-quote-notes", "Each remembered investor answer is a verbatim quote of the pinned room-notes bytes", "m2.quote.in_bytes", "PASS", ["C-QB1", "C-QB2"], ["n.q.burn", "n.q.restate"], [], sources="sources")
    s0("c77.average-refused", "The Update ban scan refuses an AVERAGE edge that blends the sealed and the ledger prior cash", "m2.ban.scan", "FAIL", ["C-BN1"], ["n.pv.%s.cash" % PT], [], graph="fixtures/average-edge.graph.json")
    s0("c78.restate-refused", "The Update ban scan refuses a RESTATE_SILENT edge (a sealed figure is never edited)", "m2.ban.scan", "FAIL", ["C-BN1"], ["n.pv.%s.cash" % PT], [], graph="fixtures/restate-silent.graph.json")
    s0("c79.forecast-refused", "The Update ban scan refuses a helper-made forecast node and a pcvc-origin figure", "m2.ban.scan", "FAIL", ["C-BN2", "C-BN4", "C-BN5"], ["n.process"], [], graph="fixtures/pcvc-forecast.graph.json")
    s0("c80.roughly-refused", "A letter line that says runway is roughly 18 months is refused twice: an unbound numeral and a banned hedge token", "m2.numerals.scan", "FAIL", ["C-NU3"], ["n.process"], [],
       letter="fixtures/roughly.letter.json")
    s0("c81.hedge-token-refused", "The Update ban scan refuses the hedge token in that letter line", "m2.ban.scan", "FAIL", ["C-BN6"], ["n.process"], [], letter="fixtures/roughly.letter.json")
    s0("c82.after-cutoff-refused", "The cutoff gate refuses a ledger export observed after the cut-off", "m2.cutoff.gate", "FAIL", ["C-CU2"], ["n.ev.ledger"], [], graph="fixtures/after-cutoff.graph.json")
    C.append({"claim_id": "update.c83.grammar-full", "kind": "grammar_conforms", "text": "The Update ERD conforms to the full Update grammar (kinds, verbs, endpoints, record shapes, property names, vocabularies)",
              "entity_ids": [], "relation_ids": ["e.src.%s.mrr" % T], "params": {"docs": DOCS, "app": "update", "require": []}})
    C.append({"claim_id": "update.c70.graph-sound", "kind": "graph_structure",
              "text": "The update room graph is structurally sound: edges resolve, ids unique, no AVERAGE/WRITE_PUBLIC/RESTATE_SILENT/ESTIMATE, lineup resolves, spine is edges, no Draft in the lineup",
              "entity_ids": ["n.lp.rollup"], "relation_ids": ["e.up.revenue", "e.up.arr", "e.up.cash", "e.up.burn", "e.up.runway", "e.up.headcount", "e.lp.to"],
              "params": {"require": []}})
    return C


def letter_lines(g, P=QP):
    """The packet's pre-render line list (FACTS and CONTRADICTIONS), for m2.letter.subset and m2.numerals.scan."""
    N = {x["id"]: x for x in g["nodes"]}
    E = {x["id"]: x for x in g["edges"]}

    def fig(nid):
        p = N[nid]["p"]
        v, u = D(str(p["value"])), p["unit"]
        if u == "USD":
            q = "{:,.2f}".format(v) if v != v.to_integral_value() else "{:,}".format(int(v))
            return "$" + q
        if u == "pct":
            return "%s%%" % v
        if u == "months":
            return "%s months" % v
        return str(v)
    LABEL = {"mrr": "MRR at period end", "arr": "ARR (MRR x twelve)", "revenue": "Revenue (%s)" % P.unit_word, "growth": "MRR growth " + P.growth_word,
             "cash": "Bank cash at period end", "burn": "Net burn (trailing three-month mean)", "runway": "Runway", "headcount": "Headcount"}
    L = [{"names": [], "relations": [], "text": "Ferrow Systems Inc. (SYNTHETIC) - investor update %s. SYNTHETIC DATA." % P.cur}]
    for k in ("mrr", "arr", "revenue", "growth", "cash", "burn", "runway", "headcount"):
        nid = "n.kpi.%s.%s" % (P.t, k)
        if N[nid]["trust"] == "Saved" and "value" in N[nid]["p"]:
            L.append({"names": [nid], "relations": [], "text": "%s: %s [[%s]] (Saved)" % (LABEL[k], fig(nid), nid)})
    for eid in sorted(E):
        x = E[eid]
        if x["v"] == "CONTRADICTS" and x["fam"] == "spine" and "value" in N[x["from"]]["p"] and "value" in N[x["to"]]["p"]:
            L.append({"names": [x["from"], x["to"]], "relations": [eid],
                      "text": "Kept, never averaged: reported %s [[%s]] vs ledger %s [[%s]]." % (fig(x["from"]), x["from"], fig(x["to"]), x["to"])})
    return {"note": "SYNTHETIC. Pre-render letter lines of the Update packet (FACTS, kept CONTRADICTS). Every figure names the Saved node whose value it is.",
            "lines": L}


def room_intake(scn, shas, feeds):
    """The founder-side room intake as the API would receive it (docs/schemas/update-intake.schema.json)."""
    P = per(scn)
    notes = notes_rows(scn, shas["ledger"], shas.get("v1_art"))
    get = lambda subj, attr: next((r[4] for r in notes if r[0] == subj and r[1] == attr), None)
    draft = [{"kpiRole": r[1][7:], "unit": r[3], "statedValue": str(r[4])} for r in draft_rows(scn)]
    out = {
        "kind": "tracn.update-room-intake", "synthetic": SYN,
        "room": {"roomId": P.room, "issuerId": CO, "period": P.cur, "cadence": P.cadence, "cutoff": "2026-10-02",
                 "audience": "investors_of_record", "currency": "USD"},
        "definitions": {"burn": "operating_net_burn", "arr": "12x_live_mrr"},
        "exports": [{"feed": f["id"], "uri": f["uri"], "sha256": f["sha256"], "origin": "memory" if (f["id"].startswith("ferrow-sealed-update") or f["id"] == "ferrow-vdr-packet") else "owner",
                     "asOf": f["as_of"]} for f in feeds if f["id"] != "update-kpi-derived"],
        "memory": {"lastSealedUpdate": shas["prior_art"], "vdrPacket": shas["vdr_art"]},
        "draft": draft,
        "answers": [{"questionId": q, "answer": get(q, "answer")} for q in ("q.burn", "q.restate") if get(q, "answer")],
        "asks": [{"id": "ask." + a, "type": a, "text": get("ask." + a, "text"), "status": get("ask." + a, "status"),
                  **({"carriedFrom": get("ask." + a, "carried_from")} if get("ask." + a, "carried_from") else {})} for a in ("intro", "hire", "help")],
        "acknowledgements": sorted(r[1] for r in notes if r[0] == "ack"),
        "absences": [{"slot": "slot.16_nrr.nrr", "absenceCode": "not_tracked", "reason": "cohort revenue not tracked yet"}]
                    + ([{"slot": "slot.15_customers.customers", "absenceCode": "needs_evidence", "reason": "September CRM export not attached"}] if contra_of(scn) else [])
                    + ([{"slot": "slot.10_cash.cash", "absenceCode": "needs_evidence", "reason": "September bank statement not attached"}] if scn == "gap" else []),
    }
    if scn == "restated":
        out["supersedes"] = {"contentHash": shas["v1_art"], "reason": get("supersede", "reason"), "acknowledgedRestatements": ["cash", "runway"]}
    return out


def refusal_fixtures(g, P=QP):
    """Labeled refusal fixtures: the room graph with one forbidden change each (SYNTHETIC)."""
    import copy

    def variant(note, f):
        x = copy.deepcopy(g)
        x["$comment"] = "SYNTHETIC refusal fixture: " + note
        f(x)
        return x
    def avg(x):
        x["edges"].append({"id": "e.avg.%s.cash" % P.pt, "v": "AVERAGE", "from": "n.pv.%s.cash" % P.pt, "to": "n.kpi.%s.cash" % P.pt, "fam": "support", "trust": "Saved", "p": {}})
    def restate(x):
        x["edges"].append({"id": "e.restate.%s.cash" % P.pt, "v": "RESTATE_SILENT", "from": "n.kpi.%s.cash" % P.pt, "to": "n.pv.%s.cash" % P.pt, "fam": "support", "trust": "Saved", "p": {}})
    def forecast(x):
        x["nodes"].append({"id": "n.fc.arr", "kind": "forecast", "fam": "measurement", "trust": "Draft", "share": "workspace", "key": "arr~2027-H1",
                           "name": "Helper ARR forecast", "p": {"kpiRole": "arr", "period": "2027-H1", "origin": "pcvc", "value": 3000000}})
    def late(x):
        for n in x["nodes"]:
            if n["id"] == "n.ev.ledger":
                n["p"]["asOf"] = "2026-10-15"
    return {"average-edge.graph.json": variant("an AVERAGE edge blends the sealed and the ledger Q2 cash", avg),
            "restate-silent.graph.json": variant("a RESTATE_SILENT edge edits the sealed Q2 cash", restate),
            "pcvc-forecast.graph.json": variant("a helper-made forecast node with origin pcvc", forecast),
            "after-cutoff.graph.json": variant("the ledger export is observed after the cut-off", late),
            "roughly.letter.json": {"note": "SYNTHETIC refusal fixture: a hedged, unbound figure in a letter line",
                                    "lines": [{"names": ["n.kpi.%s.runway" % P.t], "relations": [], "text": "Runway is roughly 18 months [[n.kpi.%s.runway]]." % P.t}]}}


def feed_doc(P):
    return {
        "ferrow-ledger": ("datasets/ferrow-ledger.v1.csv", "Owner ledger export: bank flows and balances, billing MRR, GL revenue, HRIS headcount, CRM customers (monthly)."),
        "ferrow-update-draft": ("datasets/ferrow-update-draft-%s.v1.csv" % P.cur, "The founder's typed draft figures for the %s update (owner Draft; checked, never trusted)." % P.cur),
        P.prior_feed: ("datasets/ferrow-sealed-update-%s.v1.csv" % P.prior, "Memory: the KPI table of the sealed %s update packet as sealed." % P.prior),
        "ferrow-vdr-packet": ("datasets/ferrow-vdr-packet-2026-03-31.v1.csv", "Memory: the slots and holders of record of the sealed VDR deal artifact (round close 2026-03-31) as sealed."),
        "ferrow-room-notes": ("datasets/ferrow-room-notes.v1.csv", "Owner answerable notes: room binding, locks, investor questions and answers, asks and their lifecycle, milestones, absences, acknowledgements, supersession."),
        "update-kpi-derived": ("datasets/update-kpi-derived.v1.csv", "Mode 2 derived KPI table (opgrok-concept-update-kpi). Re-derived on every build; drift is refused."),
    }


FEED_DOC = feed_doc(QP)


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
    P = per(scn)
    FD = feed_doc(P)
    ds = os.path.join(root, "datasets")
    led = csv(ledger_rows(scn), [SYN, "Owner ledger export (monthly). Bank statement balances are the cash of record."])
    write(os.path.join(ds, "ferrow-ledger.v1.csv"), led)
    vdr_b, arr = vdr_artifact(scn)
    pr_b, pcash, prw = prior_artifact(scn)
    write(os.path.join(ds, "ferrow-vdr-deal-artifact.json"), vdr_b)
    write(os.path.join(ds, "ferrow-update-packet-%s.json" % P.prior), pr_b)
    shas = {"ledger": sha(led), "vdr_art": sha(vdr_b), "prior_art": sha(pr_b)}
    if scn == "restated":
        v1 = v1_artifact()
        write(os.path.join(ds, "ferrow-update-packet-2026-Q3.v1.json"), v1)
        shas["v1_art"] = sha(v1)
    dcom = [SYN, "Founder draft for the %s update. Draft until a certificate says otherwise." % P.cur]
    ncom = [SYN, "Owner answerable notes (typed by a person or an MCP client acting for them)."]
    shas["draft"] = sha(csv(draft_rows(scn), dcom))
    notes_b = csv(notes_rows(scn, shas["ledger"], shas.get("v1_art")), ncom)
    shas["notes"] = sha(notes_b)
    files = {
        "ferrow-update-draft": csv(draft_rows(scn), dcom),
        P.prior_feed: csv(prior_rows(scn, shas["prior_art"], pcash, prw), [SYN, "KPI table of the sealed %s update packet (memory)." % P.prior]),
        "ferrow-vdr-packet": csv(vdr_rows(scn, shas["vdr_art"], arr), [SYN, "Slots and holders of record of the sealed VDR deal artifact at round close (memory)."]),
        "ferrow-room-notes": notes_b,
    }
    for fid, b in files.items():
        write(os.path.join(root, FD[fid][0]), b)
    feeds = []
    for fid, (uri, desc) in FD.items():
        p = os.path.join(root, uri)
        b = led if fid == "ferrow-ledger" else (open(p, "rb").read() if os.path.exists(p) else b"")
        feeds.append({"id": fid, "kind": "dataset", "uri": uri, "version": "1", "sha256": sha(b) if b else "sha256:pending-derive",
                      "as_of": "2026-10-02", "description": "SYNTHETIC. " + desc, "record_schema": record_schema(fid)})
    write(os.path.join(root, "update-intake.json"), (json.dumps(room_intake(scn, shas, feeds), indent=2) + "\n").encode())
    write(os.path.join(root, "feeds.json"), (json.dumps({"spec": "supergrok-tracn.feeds.v1", "feeds": feeds}, indent=2) + "\n").encode())
    g = erd(scn, shas)
    write(os.path.join(root, "erd.graph.json"), (json.dumps(g, indent=2) + "\n").encode())
    write(os.path.join(root, "sources", "ferrow-room-notes.v1.csv"), open(os.path.join(root, FD["ferrow-room-notes"][0]), "rb").read())
    write(os.path.join(root, "letter.lines.json"), (json.dumps(letter_lines(g, P), indent=2) + "\n").encode())
    for name, fx in refusal_fixtures(g, P).items():
        write(os.path.join(root, "fixtures", name), (json.dumps(fx, indent=2) + "\n").encode())
    intake = {"spec": "supergrok-tracn.intake.v1", "intake_id": "update-intake-%s-%s" % (scn, P.cur), "observed_at": "2026-10-03T03:00:00Z",
              "graph": "erd.graph.json", "claims": claims(scn, shas)}
    write(os.path.join(root, "intake.json"), (json.dumps(intake, indent=2) + "\n").encode())
    return len(intake["claims"])


SCENARIOS = ("happy", "unacked", "gap", "monthly", "restated")


def main():
    out = {}
    out["contradiction"] = scenario("contradiction", HERE)
    for s in SCENARIOS:
        out[s] = scenario(s, os.path.join(HERE, "scenarios", s))
    ref_ = {k: str(v) for k, v in REF.items()}
    write(os.path.join(HERE, "reference.json"), (json.dumps({"note": "Independent decimal reference (make_inputs.py). Mode 2 must agree; Mode 1 checks it.",
                                                            "synthetic": SYN, "reference": ref_,
                                                            "monthly": {k: str(v) for k, v in MREF.items()},
                                                            "cash_end": {m: money(CASH[i]) for i, m in enumerate(MONTHS)}}, indent=2, sort_keys=True) + "\n").encode())
    print("scenarios:", out)


if __name__ == "__main__":
    main()
