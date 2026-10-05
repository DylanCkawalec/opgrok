#!/usr/bin/env python3
"""SYNTHETIC Ferrow Systems Inc. cap-table fixture -> inputs/fixtures/cap-ferrow-q3.json. Deterministic.

Inputs are the brief's fixture (plans/research/cap/fixture_math.py, MODE2-CIRCUITS.md §2-§3; decisions D3/D4/D5).
This script re-derives every expected value with exact fractions (the same formulas as fixture_math.py, which
is not run here because it rewrites the brief's fixture-sketch.json) and asserts that the rounded values equal
plans/research/cap/fixture-sketch.json. Exact values are written as "num/den" strings; money as integer cents
where the brief states cents. Nothing here is a real company, holder, or valuation.
"""
import json, math, os, sys
from datetime import date
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
BRIEF = Path(os.environ.get("CAP_BRIEF", "/workspace/bot/plans/research/cap"))
OUT = HERE / "fixtures/cap-ferrow-q3.json"


def q(x):
    x = F(x)
    return f"{x.numerator}/{x.denominator}" if x.denominator != 1 else str(x.numerator)


def pct(n, d):
    return F(n) * 100 / F(d)


def cents(x):
    return int(F(x) * 100)  # only used where the brief's value is exact to the cent


def main():
    sk = json.loads((BRIEF / "fixture-sketch.json").read_text())
    founders = {"h.founder-a": 5_000_000, "h.founder-b": 3_000_000}
    grants = [  # id, holder, date, shares, strike, vest_start, cliff_months, consent
        ("g.1", "h.emp-1", "2026-02-01", 300_000, "0.12", "2026-02-01", 12, "bc.2026-02-01"),
        ("g.2", "h.emp-2", "2026-02-01", 240_000, "0.12", "2025-08-01", 12, "bc.2026-02-01"),
        ("g.3", "h.emp-3", "2026-05-12", 250_000, "0.12", "2026-05-12", 12, "bc.2026-05-12"),
        ("g.4", "h.emp-4", "2026-07-20", 150_000, "0.28", "2026-07-20", 12, "bc.2026-07-20"),
        ("g.5", "h.emp-5", "2026-08-15", 100_000, "0.31", "2026-08-15", 12, None),
    ]
    pre_safes = [("i.safe-juniper", "h.juniper-lane", 500_000), ("i.safe-calder", "h.calder-micro", 300_000)]
    seed = {"h.larkspur-seed-i": 1_500_000, "h.cobalt-ridge-ii": 3_000_000, "h.harbor-angels-2026": 400_000, "h.oriel-strategic": 1_100_000}
    # ---- exact math (same formulas as fixture_math.py)
    out_pre = sum(g[3] for g in grants if g[2] < "2026-03-20")
    base_cc = sum(founders.values()) + 1_500_000  # issued common + outstanding + unissued = common + reserved
    own = F(800_000) / F(8_000_000)
    S = own * base_cc / (1 - own)
    CC = base_cc + S
    safe_price = F(8_000_000) / CC
    seed1 = {h: math.floor(F(a) / safe_price) for _, h, a in pre_safes}
    seed1_total = sum(seed1.values())
    pool_reserved = 1_500_000 + 1_100_000
    post_fd = sum(founders.values()) + pool_reserved + seed1_total + sum(seed.values())
    outstanding = sum(g[3] for g in grants) - 300_000 - 60_000
    available = pool_reserved - outstanding - 60_000
    common_issued = sum(founders.values()) + 60_000
    issued = common_issued + sum(seed.values()) + seed1_total
    fd = issued + outstanding + available
    note_start = date(2026, 7, 15)
    def interest(to):
        d = (date.fromisoformat(to) - note_start).days
        return d, F(250_000) * F("0.06") * d / 365
    d_q3, i_q3 = interest("2026-09-30")
    naive = math.floor(F(fd, 29))
    sheet_fd = fd + naive
    A_new = int(F(10_000_000) / F("2.50"))
    d_A, i_A = interest("2027-01-31")
    note_cap_price = F(25_000_000) / fd
    note_price = min(note_cap_price, F("2.50") * (1 - F("0.20")))
    N = math.floor((F(250_000) + i_A) / note_price)
    CC_b = F(fd + N) * 30 / 29
    bridge_price = F(30_000_000) / CC_b
    S_b = max(math.floor(F(1_000_000) / bridge_price), math.floor(F(1_000_000) / F("2.50")))
    fd_A = fd + N + S_b + A_new
    pref_seed1 = seed1_total * safe_price
    # ---- cross-check against the brief's rounded sketch
    chk = [(round(float(safe_price), 6), sk["pre_seed"]["safe_price"]), (seed1, sk["pre_seed"]["seed1_shares"]),
           (post_fd, sk["seed_close"]["post_fd"]), (fd, sk["q3"]["fd"]), (outstanding, sk["q3"]["options_outstanding"]),
           (available, sk["q3"]["pool_available"]), (d_q3, sk["bridge"]["note_interest_q3"]["days"]),
           (round(float(i_q3), 2), sk["bridge"]["note_interest_q3"]["usd"]), (naive, sk["planted_sheet"]["naive_bridge_shares"]),
           (sheet_fd, sk["planted_sheet"]["sheet_fd"]), (round(float(pct(3_000_000 + naive, sheet_fd)), 2), sk["planted_sheet"]["sheet_cobalt_pct"]),
           (N, sk["scenario_series_a"]["note_shares"]), (S_b, sk["scenario_series_a"]["bridge_shares"]), (fd_A, sk["scenario_series_a"]["post_fd"]),
           (round(float(pref_seed1), 2), sk["pref_stack_q3"][2]["amount"]),
           (round(float(F(250_000) + i_q3 + 6_000_000 + pref_seed1 + 1_000_000), 2), sk["pref_total_q3"])]
    for a, b in chk:
        assert a == b, (a, b)
    for h, p in sk["seed_close"]["vdr_check"].items():
        assert round(float(abs(pct(seed[h], post_fd) - F(str(p["printed_pct"])))), 4) == p["abs_delta_pp"], h

    holders = [{"holderId": h, "holderKind": k} for h, k in (
        ("h.founder-a", "founder"), ("h.founder-b", "founder"), ("h.emp-1", "employee"), ("h.emp-2", "employee"), ("h.emp-3", "employee"),
        ("h.emp-4", "employee"), ("h.emp-5", "employee"), ("h.juniper-lane", "angel"), ("h.calder-micro", "fund"),
        ("h.larkspur-seed-i", "fund"), ("h.cobalt-ridge-ii", "fund"), ("h.harbor-angels-2026", "angel"), ("h.oriel-strategic", None))]
    ledger_rows = ([{"holdingId": f"hd.{h[2:]}.common", "holderId": h, "classId": "common", "shares": s, "evidence": f"ev.stock-cert-{h[2:]}"} for h, s in founders.items()]
                   + [{"holdingId": "hd.emp-2.common", "holderId": "h.emp-2", "classId": "common", "shares": 50_000, "evidence": "ev.exercise-notice-g2",
                       "planted": "P1: the exercise row typed as 50,000; the signed exercise notice says 60,000"}]
                   + [{"holdingId": f"hd.{h[2:]}.seed1", "holderId": h, "classId": "seed1", "shares": s, "evidence": f"ev.safe-{h[2:]}"} for h, s in seed1.items()]
                   + [{"holdingId": f"hd.{h[2:]}.seed", "holderId": h, "classId": "seed", "shares": s, "evidence": "ev.seed-closing-schedule"} for h, s in seed.items()])
    fx = {
        "synthetic": True,
        "label": "SYNTHETIC: Ferrow Systems Inc. is fictional. Nothing here is a real company, holder, or valuation.",
        "spec": "tracn.cap.fixture.v1",
        "source": "plans/research/cap/fixture_math.py + MODE2-CIRCUITS.md §2-§3 (accepted brief; decisions D3, D4, D5); built by inputs/make_fixture.py",
        "company": {"issuerId": "ferrow-systems", "legalName": "Ferrow Systems Inc. (SYNTHETIC)", "currency": "USD", "asOf": "2026-09-30",
                    "authorizedByClass": {"common": 25_000_000, "seed": 6_000_000, "seed1": seed1_total}},
        "holders": holders,
        "holders_note": "holderKind follows the brief's names (Juniper Lane Angels, Harbor Angels 2026 -> angel; ... Fund / Ventures -> fund); Oriel Strategic's kind is not stated in the brief, so it is null.",
        "classes": [
            {"classId": "common", "seniority": 3, "evidence": "ev.charter"},
            {"classId": "seed", "seniority": 2, "originalIssuePrice": "1", "liqPrefMultiple": "1", "participation": "non-participating", "evidence": "ev.charter", "page": 7},
            {"classId": "seed1", "seniority": 2, "originalIssuePrice": q(safe_price), "liqPrefMultiple": "1", "participation": "non-participating", "evidence": None, "page": None,
             "planted": "P5: the Series Seed-1 preference page of the charter is missing from the upload"},
        ],
        "ledger": {"export": "ev.ledger-export-2026-09-30", "totals": {"common": common_issued, "seed": sum(seed.values()), "seed1": seed1_total}, "rows": ledger_rows},
        "evidence": [
            {"evidenceId": "ev.exercise-notice-g2", "kind": "exercise notice", "grantId": "g.2", "holderId": "h.emp-2", "shares": 60_000, "date": "2026-08-01"},
            {"evidenceId": "ev.ledger-export-2026-09-30", "kind": "ledger export (owner-pinned, q2)"},
            {"evidenceId": "ev.charter", "kind": "charter extract", "missingPages": ["Series Seed-1 preference"]},
        ],
        "pool": {"poolId": "pool.2025-plan", "reserved": pool_reserved, "planReserved": 1_500_000, "increase": {"shares": 1_100_000, "date": "2026-03-20", "withFinancing": True},
                 "grants": [{"grantId": g[0], "holderId": g[1], "grantDate": g[2], "shares": g[3], "strike": g[4], "vestStart": g[5], "cliffMonths": g[6],
                             "vestMonths": 48, "approval": g[7]} for g in grants],
                 "forfeits": [{"grantId": "g.1", "shares": 300_000, "date": "2026-06-30"}],
                 "exercises": [{"grantId": "g.2", "shares": 60_000, "date": "2026-08-01", "evidence": "ev.exercise-notice-g2"}],
                 "stated": {"outstanding": outstanding, "exercised": 60_000, "available": available, "source": "MODE2-CIRCUITS.md §2.2 pool identity"}},
        "vesting_note": "vestMonths 48 is the fixture's assumption that makes g.2 25% vested at its 12-month cliff (fixture_math.py: g2_vested_at_exercise = shares // 4).",
        "valuations": [{"valuationId": "v.409a-1", "valuationDate": "2026-01-15", "fmvPerCommon": "0.12"},
                       {"valuationId": "v.409a-2", "valuationDate": "2026-06-30", "fmvPerCommon": "0.31"}],
        "material_events": [{"event": "seed-close", "date": "2026-03-20"}],
        "approvals": [{"approvalId": "bc.2026-02-01", "approvedOn": "2026-02-01", "covers": ["g.1", "g.2"], "approvalHash": "sha256:SYNTHETIC-bc-2026-02-01"},
                      {"approvalId": "bc.2026-05-12", "approvedOn": "2026-05-12", "covers": ["g.3"], "approvalHash": "sha256:SYNTHETIC-bc-2026-05-12"},
                      {"approvalId": "bc.2026-07-20", "approvedOn": "2026-07-20", "covers": ["g.4"], "approvalHash": "sha256:SYNTHETIC-bc-2026-07-20"}],
        "approvals_scope": "The brief's fixture records consents for grants only; issuance, pool-change and instrument approvals are not modelled, so cap.approval.cover runs over grants.",
        "rounds": [{"roundId": "r.seed", "closeDate": "2026-03-20", "pricePerShare": "1", "newMoney": 6_000_000, "shares": seed}],
        "instruments": [
            *[{"instrumentId": i, "holderId": h, "kind": "post-money SAFE", "purchaseAmount": a, "valuationCap": 8_000_000, "capBasis": "post-money",
               "issued": "2025", "convertedAt": "r.seed", "recordedShares": seed1[h], "classId": "seed1"} for i, h, a in pre_safes],
            {"instrumentId": "i.bridge-safe-cobalt", "holderId": "h.cobalt-ridge-ii", "kind": "post-money SAFE", "purchaseAmount": 1_000_000, "valuationCap": 30_000_000,
             "capBasis": "post-money", "date": "2026-08-05", "convertedAt": None},
            {"instrumentId": "i.note-harbor", "holderId": "h.harbor-angels-2026", "kind": "convertible note", "purchaseAmount": 250_000, "interestRate": "0.06",
             "interest": "simple", "dayCount": "actual/365", "discount": "0.20", "valuationCap": 25_000_000, "capDenominator": "FD immediately prior, excluding Notes and SAFEs",
             "date": "2026-07-15", "maturity": "2027-07-15", "convertedAt": None},
        ],
        "pre_seed_capitalization": {"issuedCommon": sum(founders.values()), "optionsOutstanding": out_pre, "unissuedPool": 1_500_000 - out_pre,
                                    "excludedPoolIncrease": 1_100_000, "standardPrice": "1"},
        "statements": [{"statementId": "st.cap-table-v7", "kind": "founder spreadsheet 'cap table v7.xlsx'", "reportedFd": sheet_fd,
                        "rows": {"h.cobalt-ridge-ii": 3_000_000 + naive}, "reportedPct": {"h.cobalt-ridge-ii": "19.76"},
                        "planted": "P6: silently converts the bridge SAFE as 608,812 shares (= 17,655,555 / 29)"}],
        "vdr_artifact": {"asOf": "2026-03-31", "printedPct": {"h.larkspur-seed-i": "8.5", "h.cobalt-ridge-ii": "17.0", "h.harbor-angels-2026": "2.3"},
                         "tolerancePp": "1/20", "control": "C1"},
        "scenario": {"scenarioId": "sc.series-a-2027-01-31", "label": "SCENARIO: hypothetical Series A, owner-locked (q8); not a fact", "date": "2027-01-31",
                     "price": "5/2", "newMoney": 10_000_000, "poolChange": 0},
        "plants": [
            {"id": "P1", "circuit": "cap.ledger.reconcile", "expect": "fail", "what": "common rows sum 8,050,000 vs ledger total and exercise notice 8,060,000 (delta 10,000)"},
            {"id": "P2", "circuit": "cap.strike.vs_409a", "expect": "fail", "what": "g.4 strike 0.28 < FMV 0.31 (v.409a-2)"},
            {"id": "P3", "circuit": "cap.409a.freshness", "expect": "flag", "what": "g.3 relies on v.409a-1, which predates the 2026-03-20 seed close"},
            {"id": "P4", "circuit": "cap.approval.cover", "expect": "fail", "what": "g.5 (100,000) has no board consent"},
            {"id": "P5", "circuit": "cap.pref.stack", "expect": "needs-evidence", "what": "Series Seed-1 preference page missing"},
            {"id": "P6", "circuit": "cap.statement.diff", "expect": "fail", "what": "sheet Cobalt 19.76% on FD 18,264,367 (CONVERT_SILENT)"},
            {"id": "C1", "circuit": "cap.vdr.reconcile", "expect": "pass", "what": "VDR 8.5 / 17.0 / 2.3 within 0.05pp"},
        ],
        "expected": {
            "pre_seed": {"companyCapitalization": q(CC), "safeShares": q(S), "safePrice": q(safe_price), "seed1Shares": seed1, "seed1Total": seed1_total},
            "seed_close": {"postFd": post_fd, "vdrDeltaPp": {h: q(abs(pct(seed[h], post_fd) - F(p["printed_pct"]).limit_denominator(10))) for h, p in sk["seed_close"]["vdr_check"].items()}},
            "q3": {"fd": fd, "issued": issued, "commonIssued": common_issued, "optionsOutstanding": outstanding, "exercised": 60_000, "poolAvailable": available,
                   "plantedCommonRowSum": common_issued - 10_000, "ledgerDelta": 10_000,
                   "fdPct": {h: q(pct(s, fd)) for h, s in {**founders, "h.emp-2": 60_000, **seed1, **seed}.items()}},
            "note_interest_q3": {"days": d_q3, "exact": q(i_q3), "usd": f"{float(i_q3):.2f}"},
            "planted_sheet": {"naiveBridgeShares": naive, "sheetFd": sheet_fd, "cobaltPct": q(pct(3_000_000 + naive, sheet_fd)), "computedCobaltPct": q(pct(3_000_000, fd))},
            "scenario": {"noteDays": d_A, "noteInterest": q(i_A), "noteCapPrice": q(note_cap_price), "notePrice": q(note_price), "noteShares": N,
                         "bridgeCompanyCapitalization": q(CC_b), "bridgeSafePrice": q(bridge_price), "bridgeShares": S_b, "newShares": A_new, "postFd": fd_A,
                         "pct": {"h.cobalt-ridge-ii": q(pct(3_000_000 + S_b, fd_A)), "h.harbor-angels-2026": q(pct(400_000 + N, fd_A)),
                                 "h.larkspur-seed-i": q(pct(1_500_000, fd_A)), "h.founder-a": q(pct(5_000_000, fd_A))}},
            "pref_stack_q3": {"note": q(F(250_000) + i_q3), "seed": "6000000", "seed1": q(pref_seed1), "bridgeSafe": "1000000",
                              "total": q(F(250_000) + i_q3 + 6_000_000 + pref_seed1 + 1_000_000), "totalUsd": f"{float(F(250_000) + i_q3 + 6_000_000 + pref_seed1 + 1_000_000):.2f}"},
        },
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(fx, indent=2, ensure_ascii=False) + "\n")
    print(f"fixture -> {OUT} (cross-checked {len(chk)} values + 3 VDR deltas against fixture-sketch.json)")


if __name__ == "__main__":
    sys.exit(main())
