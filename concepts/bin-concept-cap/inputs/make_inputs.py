#!/usr/bin/env python3
"""Cap's build inputs from the SYNTHETIC Ferrow fixture. Deterministic, standard library only.

Reads   inputs/fixtures/cap-ferrow-q3.json (the owner-locked extracts; `expected` is the independent
        exact-fraction cross-check of inputs/make_fixture.py) and inputs/datasets/cap-ferrow-derived.v1.csv
        (written by `bin-concept-cap derive --write`: every finding of Cap's Rust circuits).
Writes  inputs/sources/*            the owner's uploads, rendered from the fixture (SYNTHETIC)
        inputs/feeds.json           every feed pinned by sha256
        inputs/intake.json          the claims; every expected value comes from the fixture's
                                    cross-check or the owner's documents, never from the derived table
        inputs/erd.graph.json       Cap's room graph (Current Context, as of 2026-09-30); printed
                                    figures (p.value) are read from the derived table, so an FD %
                                    is only ever written by cap.fd.compute (ban TYPE_FD)
        inputs/letter.lines.json    the pre-render letter lines; every figure names the node whose
                                    locked value it is, and that node's lockId names its claim
Run from anywhere: python3 concepts/bin-concept-cap/inputs/make_inputs.py
"""
import csv, hashlib, io, json
from decimal import Decimal, ROUND_HALF_UP
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
FX = json.loads((HERE / "fixtures/cap-ferrow-q3.json").read_text())
EXP = FX["expected"]
DERIVED = HERE / "datasets/cap-ferrow-derived.v1.csv"
ASOF = FX["company"]["asOf"]          # 2026-09-30
CUTOFF = "2026-10-02"                 # evidence cutoff: the owner's q7 answer arrived 2026-10-01
ROOM = "cap.ferrow.2026-09-30"
SYN = "SYNTHETIC: Ferrow Systems Inc. is fictional. Nothing here is a real company, holder, or valuation."

LABEL = {"h.founder-a": "Founder A", "h.founder-b": "Founder B", "h.emp-1": "Employee emp-1", "h.emp-2": "Employee emp-2",
         "h.emp-3": "Employee emp-3", "h.emp-4": "Employee emp-4", "h.emp-5": "Employee emp-5",
         "h.juniper-lane": "Juniper Lane Angels", "h.calder-micro": "Calder Micro Fund",
         "h.larkspur-seed-i": "Larkspur Seed Fund I", "h.cobalt-ridge-ii": "Cobalt Ridge Ventures II",
         "h.harbor-angels-2026": "Harbor Angels", "h.oriel-strategic": "Oriel Strategic"}
CLASS_LABEL = {"common": "Common", "seed": "Series Seed Preferred", "seed1": "Series Seed-1 Preferred"}


def sha(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


def frac(s) -> Fraction:
    return Fraction(str(s))


def pct2(f: Fraction) -> str:
    """f is already a percentage (the fixture's fdPct): 2 dp, half up, with a % sign."""
    return str((Decimal(f.numerator) / Decimal(f.denominator)).quantize(Decimal("0.01"), ROUND_HALF_UP)) + "%"


def usd2(f: Fraction) -> str:
    return str((Decimal(f.numerator) / Decimal(f.denominator)).quantize(Decimal("0.01"), ROUND_HALF_UP))


def grp(n) -> str:
    return f"{n:,}"


def money(s: str) -> str:
    whole, _, cents = s.partition(".")
    return "$" + grp(int(whole)) + ("." + cents if cents else "")


def write_csv(path: Path, header, rows):
    buf = io.StringIO()
    w = csv.writer(buf, lineterminator="\n")
    w.writerow(header)
    for r in rows:
        assert all("," not in str(x) for x in r), r  # the Mode 1 CSV reader has no quoting
        w.writerow(r)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(buf.getvalue())
    return path.read_bytes()


# ------------------------------------------------------------------ derived table (Rust output)
def derived():
    rows = {}
    with DERIVED.open() as fh:
        for r in csv.DictReader(fh):
            rows[(r["run"], r["subject"], r["circuit"], r["attribute"])] = r["value"]
    return rows


D = derived()


def dv(subject, circuit, attribute, run="after-q7"):
    return D[(run, subject, circuit, attribute)]


# ------------------------------------------------------------------ owner sources (SYNTHETIC uploads)
def sources():
    s = HERE / "sources"
    out = {}
    rows = [(r["holdingId"], r["holderId"], r["classId"], r["shares"], r.get("evidence") or "") for r in FX["ledger"]["rows"]]
    out["ferrow-ledger-export"] = ("ferrow-ledger-export-2026-09-30.csv", write_csv(s / "ferrow-ledger-export-2026-09-30.csv",
        ["holdingId", "holderId", "classId", "shares", "evidence"], rows),
        "Ledger export as uploaded (owner-pinned, q2). The hd.emp-2.common row is typed 50,000 (plant P1).", ASOF)
    ev = next(e for e in FX["evidence"] if e["evidenceId"] == "ev.exercise-notice-g2")
    out["ferrow-exercise-notice-g2"] = ("ferrow-exercise-notice-g2.csv", write_csv(s / "ferrow-exercise-notice-g2.csv",
        ["grantId", "holderId", "shares", "date"], [(ev["grantId"], ev["holderId"], ev["shares"], ev["date"])]),
        "Signed exercise notice for g.2 (the owner's q7 answer cites it).", ev["date"])
    ch = []
    for k, v in sorted(FX["company"]["authorizedByClass"].items()):
        ch.append((k, "authorized", v, 2))
    for c in FX["classes"]:
        if c.get("evidence") != "ev.charter":
            continue  # P5: the Series Seed-1 preference page is missing from the upload
        ch.append((c["classId"], "seniority", c["seniority"], c.get("page") or 2))
        for t in ("originalIssuePrice", "liqPrefMultiple", "participation"):
            if c.get(t) is not None:
                ch.append((c["classId"], t, c[t], c.get("page") or 2))
    out["ferrow-charter-extract"] = ("ferrow-charter-extract.csv", write_csv(s / "ferrow-charter-extract.csv",
        ["classId", "term", "value", "page"], ch),
        "Charter extract (owner-locked). The Series Seed-1 preference page is missing (plant P5).", "2026-03-20")
    ins = []
    for i in FX["instruments"]:
        for t in ("kind", "purchaseAmount", "valuationCap", "capBasis", "interestRate", "interest", "dayCount", "discount", "date", "maturity", "convertedAt", "recordedShares"):
            if i.get(t) is not None:
                ins.append((i["instrumentId"], i["holderId"], t, i[t]))
    out["ferrow-instrument-extracts"] = ("ferrow-instrument-extracts.csv", write_csv(s / "ferrow-instrument-extracts.csv",
        ["instrumentId", "holderId", "term", "value"], ins), "SAFE and convertible note term extracts (owner-locked, q3).", "2026-08-05")
    out["ferrow-409a-extract"] = ("ferrow-409a-extract.csv", write_csv(s / "ferrow-409a-extract.csv",
        ["valuationId", "valuationDate", "fmvPerCommon"], [(v["valuationId"], v["valuationDate"], v["fmvPerCommon"]) for v in FX["valuations"]]),
        "409A report extracts: valuation date and FMV per common share (q5). Cap gives no 409A opinion.", "2026-06-30")
    bc = [(a["approvalId"], a["approvedOn"], g, a["approvalHash"]) for a in FX["approvals"] for g in a["covers"]]
    out["ferrow-board-consents"] = ("ferrow-board-consents.csv", write_csv(s / "ferrow-board-consents.csv",
        ["approvalId", "approvedOn", "covers", "approvalHash"], bc),
        "Board consents for grants (q6). No consent names g.5 (plant P4).", "2026-07-20")
    pl = FX["pool"]
    pr = [("pool", pl["poolId"], "reserved", pl["reserved"]), ("pool", pl["poolId"], "planReserved", pl["planReserved"]),
          ("pool", pl["poolId"], "increase", pl["increase"]["shares"])]
    for g in pl["grants"]:
        for t in ("holderId", "grantDate", "shares", "strike", "vestStart", "cliffMonths", "vestMonths"):
            pr.append(("grant", g["grantId"], t, g[t]))
    for m in pl["forfeits"]:
        pr.append(("forfeit", m["grantId"], "shares", m["shares"]))
    for m in pl["exercises"]:
        pr.append(("exercise", m["grantId"], "shares", m["shares"]))
    out["ferrow-equity-plan"] = ("ferrow-equity-plan-extract.csv", write_csv(s / "ferrow-equity-plan-extract.csv",
        ["record", "id", "term", "value"], pr), "2025 equity incentive plan extract: reserve, grants, forfeits, exercises (q4).", "2026-08-15")
    rd = FX["rounds"][0]
    out["ferrow-seed-closing"] = ("ferrow-seed-closing-schedule.csv", write_csv(s / "ferrow-seed-closing-schedule.csv",
        ["roundId", "holderId", "shares", "pricePerShare", "closeDate"],
        [(rd["roundId"], h, n, rd["pricePerShare"], rd["closeDate"]) for h, n in sorted(rd["shares"].items())]),
        "Seed closing schedule (2026-03-20).", rd["closeDate"])
    st = FX["statements"][0]
    rows = [("fd", "", st["reportedFd"], "")] + [("holder", h, n, st["reportedPct"].get(h, "")) for h, n in sorted(st["rows"].items())]
    out["ferrow-cap-table-v7"] = ("ferrow-cap-table-v7.csv", write_csv(s / "ferrow-cap-table-v7.csv",
        ["row", "holderId", "shares", "pct"], rows),
        "The founder's spreadsheet 'cap table v7' (a statement Cap compares against; plant P6).", ASOF)
    vd = FX["vdr_artifact"]
    out["ferrow-vdr-deal-artifact"] = ("ferrow-vdr-deal-artifact-2026-03-31.csv", write_csv(s / "ferrow-vdr-deal-artifact-2026-03-31.csv",
        ["holderId", "printedPct", "asOf"], [(h, p, vd["asOf"]) for h, p in sorted(vd["printedPct"].items())]),
        "Sealed VDR deal artifact, printed FD % (as of 2026-03-31; the control case C1).", vd["asOf"])
    return out


SRC = sources()
NOTE = HERE / "sources/owner-note.md"
NOTE.write_text("""# Owner note (SYNTHETIC)

Ferrow Systems Inc. is fictional. These are the owner's typed answers in the Cap room, as of 2026-10-01.

- q2 ledger lock: the ledger export of 2026-09-30 is the one to reconcile against.
- q7 contradiction (exercise row): the signed exercise notice for g.2 is right; the typed row is a data-entry slip. The row supersedes with the notice, dated, never silently.
- q7 contradiction (strike vs 409A for g.4): acknowledged for counsel. Cap states no view on the price.
- q7 contradiction (cap table v7): the spreadsheet counted the bridge SAFE as converted. The sheet is not the ledger.
- q6 board approval for g.5: the consent is not in the room yet. Leave it as a typed Absence.
- q8 conversion scenario: not locked. Print the SAFE and the note unconverted.
""")
NOTE_SHA = sha(NOTE.read_bytes())

DERIVED_SHA = sha(DERIVED.read_bytes())


def schema_for(header, ints=()):
    return {"id": None, "version": 1, "closed": True,
            "fields": [{"name": h, "type": "integer" if h in ints else "string", "required": h in header[:1], "doc": ""} for h in header]}


HEADERS = {}
for fid, (fn, b, _, _) in SRC.items():
    HEADERS[fid] = next(csv.reader(io.StringIO(b.decode())))
feeds = [{"id": "cap-ferrow-derived", "kind": "dataset", "uri": "datasets/cap-ferrow-derived.v1.csv", "version": "1",
          "sha256": f"sha256:{DERIVED_SHA}", "as_of": ASOF,
          "description": "Every finding of Cap's Mode 2 circuits on the Ferrow fixture, runs as-uploaded and after-q7 (bin-concept-cap derive --write). Derived, re-pinned each build; drift is refused.",
          "record_schema": dict(schema_for(["run", "subject", "circuit", "attribute", "value", "code", "verdict"]), id="cap-ferrow-derived.row")}]
for fid, (fn, b, desc, as_of) in sorted(SRC.items()):
    feeds.append({"id": fid, "kind": "dataset", "uri": f"sources/{fn}", "version": "1", "sha256": f"sha256:{sha(b)}", "as_of": as_of,
                  "description": f"SYNTHETIC owner upload. {desc} Local bytes, no URL: origin owner.",
                  "record_schema": dict(schema_for(HEADERS[fid]), id=f"{fid}.row")})
(HERE / "feeds.json").write_text(json.dumps({"spec": "supergrok-tracn.feeds.v1", "feeds": feeds}, indent=2) + "\n")

# ------------------------------------------------------------------ claims
claims = []


def claim(cid, text, ents, rels=(), feed="cap-ferrow-derived", match=None, field="value", expected=None, tol=None):
    p = {"match": match, "field": field, "expected": expected}
    if tol is not None:
        p["tolerance"] = tol
    claims.append({"claim_id": cid, "text": text, "kind": "dataset_equals", "entity_ids": list(ents), "relation_ids": list(rels),
                   "feed": feed, "params": p})
    return cid


def der(subject, circuit, attribute, run="after-q7"):
    return {"run": run, "subject": subject, "circuit": circuit, "attribute": attribute}


q3 = EXP["q3"]
LOCK = {}  # node id -> claim id that certifies its printed value
LOCK["n.company"] = claim("cap.c01.fd", f"Fully diluted shares at {ASOF} are {grp(q3['fd'])} (issued + outstanding options + unissued pool; SAFEs and the note unconverted)",
                          ["n.company"], feed="cap-ferrow-derived", match=der("company:ferrow-systems", "cap.fd.compute", "fd"), expected=q3["fd"], tol=0)
claim("cap.c02.issued", f"Issued capital stock at {ASOF} is {grp(q3['issued'])} shares", ["n.company"],
      match=der("company:ferrow-systems", "cap.fd.compute", "issued"), expected=q3["issued"], tol=0)
holdings = {r["holderId"]: r for r in FX["ledger"]["rows"]}
shares_after = {h: (60000 if r["holdingId"] == "hd.emp-2.common" else r["shares"]) for h, r in holdings.items()}
n = 3
for h in sorted(holdings):
    r = holdings[h]
    hd = "n." + r["holdingId"].replace("hd.", "hd.")
    LOCK[hd] = claim(f"cap.c{n:02d}.shares-{h[2:]}", f"{LABEL[h]} holds {grp(shares_after[h])} {CLASS_LABEL[r['classId']]} shares at {ASOF}",
                     [hd, "n." + h], [f"e.holds.{h[2:]}"], match=der(h, "cap.fd.compute", "shares"), expected=shares_after[h], tol=0)
    n += 1
    f = frac(q3["fdPct"][h])
    LOCK["n." + h] = claim(f"cap.c{n:02d}.fd-{h[2:]}", f"{LABEL[h]} owns {pct2(f)} of Ferrow fully diluted at {ASOF} (exact {f.numerator}/{f.denominator} percent)",
                           ["n." + h, hd], match=der(h, "cap.fd.compute", "display"), expected=pct2(f))
    n += 1
    claim(f"cap.c{n:02d}.fdx-{h[2:]}", f"{LABEL[h]}'s exact FD fraction is {f.numerator}/{f.denominator}", [hd],
          match=der(h, "cap.fd.compute", "ownershipFd"), expected=f"{f.numerator}/{f.denominator}")
    n += 1
# pool
pool = "pool:" + FX["pool"]["poolId"]
LOCK["n.pool"] = claim("cap.c40.pool-available", f"The unissued pool available at {ASOF} is {grp(q3['poolAvailable'])} shares", ["n.pool"],
                       match=der(pool, "cap.pool.balance", "available"), expected=q3["poolAvailable"], tol=0)
claim("cap.c41.pool-outstanding", f"Options outstanding at {ASOF} are {grp(q3['optionsOutstanding'])}", ["n.pool"],
      match=der(pool, "cap.pool.balance", "outstanding"), expected=q3["optionsOutstanding"], tol=0)
claim("cap.c42.pool-exercised", f"Options exercised to {ASOF} are {grp(q3['exercised'])}", ["n.pool"],
      match=der(pool, "cap.pool.balance", "exercised"), expected=q3["exercised"], tol=0)
claim("cap.c43.pool-reserved", f"The plan reserve is {grp(FX['pool']['reserved'])} shares (plan extract)", ["n.pool"], ["e.src.pool"],
      feed="ferrow-equity-plan", match={"record": "pool", "id": FX["pool"]["poolId"], "term": "reserved"}, expected=FX["pool"]["reserved"], tol=0)
# grants outstanding (shares - forfeited - exercised), from the plan extract (owner) and the pool identity
forf = {m["grantId"]: m["shares"] for m in FX["pool"]["forfeits"]}
exer = {m["grantId"]: m["shares"] for m in FX["pool"]["exercises"]}
n = 44
for g in FX["pool"]["grants"]:
    out = g["shares"] - forf.get(g["grantId"], 0) - exer.get(g["grantId"], 0)
    if out == 0:
        continue
    gid = "n." + g["grantId"]
    LOCK[gid] = claim(f"cap.c{n:02d}.grant-{g['grantId'][2:]}", f"Grant {g['grantId']} has {grp(g['shares'])} options granted (plan extract); {grp(out)} remain outstanding",
                      [gid], ["e.src." + g["grantId"]], feed="ferrow-equity-plan", match={"record": "grant", "id": g["grantId"], "term": "shares"},
                      expected=g["shares"], tol=0)
    n += 1
# valuations (409A extract)
for v in FX["valuations"]:
    vid = "n." + v["valuationId"]
    LOCK[vid] = claim(f"cap.c{n:02d}.fmv-{v['valuationId'][2:]}", f"409A report {v['valuationId']} ({v['valuationDate']}) states FMV per common share ${v['fmvPerCommon']}",
                      [vid], ["e.src." + v["valuationId"]], feed="ferrow-409a-extract", match={"valuationId": v["valuationId"], "valuationDate": v["valuationDate"]},
                      field="fmvPerCommon", expected=v["fmvPerCommon"])
    n += 1
# instruments
inst = {i["instrumentId"]: i for i in FX["instruments"]}
for iid in ("i.safe-juniper", "i.safe-calder", "i.bridge-safe-cobalt"):
    i = inst[iid]
    LOCK["n." + iid] = claim(f"cap.c{n:02d}.{iid[2:]}", f"{LABEL[i['holderId']]}'s {i['kind']} ({iid}) has a purchase amount of {money(str(i['purchaseAmount']))} (term extract)",
                             ["n." + iid], ["e.src." + iid], feed="ferrow-instrument-extracts", match={"instrumentId": iid, "term": "purchaseAmount"},
                             expected=str(i["purchaseAmount"]))
    n += 1
ps = EXP["pref_stack_q3"]
LOCK["n.i.note-harbor"] = claim("cap.c60.note-amount", f"The Harbor convertible note stands at {money(usd2(frac(ps['note'])))} at {ASOF}: principal plus {money(EXP['note_interest_q3']['usd'])} simple interest over {EXP['note_interest_q3']['days']} days (exact {ps['note']})",
                                ["n.i.note-harbor"], ["e.rank.note"], match=der("i.note-harbor", "cap.pref.stack", "usd"), expected=usd2(frac(ps["note"])))
claim("cap.c61.note-amount-exact", f"The note amount is exactly {ps['note']} dollars", ["n.i.note-harbor"], match=der("i.note-harbor", "cap.pref.stack", "amount"), expected=ps["note"])
# preference stack (v1 deliverable, decision D1)
LOCK["n.class.seed"] = claim("cap.c62.pref-seed", f"Series Seed Preferred's 1x non-participating preference is {money(usd2(frac(ps['seed'])))} (charter extract)",
                             ["n.class.seed"], ["e.rank.seed"], match=der("class:seed", "cap.pref.stack", "usd"), expected=usd2(frac(ps["seed"])))
claim("cap.c63.pref-bridge", f"The bridge SAFE's Cash-Out Amount ranks on par with preferred at {money(usd2(frac(ps['bridgeSafe'])))}",
      ["n.i.bridge-safe-cobalt"], ["e.rank.bridge"], match=der("i.bridge-safe-cobalt", "cap.pref.stack", "usd"), expected=usd2(frac(ps["bridgeSafe"])))
claim("cap.c64.pref-total", f"The preference stack totals {money(ps['totalUsd'])} at {ASOF} (exact {ps['total']}), printed with the Series Seed-1 row as Needs evidence",
      ["n.pk.cap"], match=der("company:ferrow-systems", "cap.pref.stack", "usd"), expected=ps["totalUsd"])
claim("cap.c65.pref-seed1-term", "The charter extract states Series Seed-1 Preferred's liquidation preference multiple", ["n.class.seed1", "n.gap.seed1-pref"],
      feed="ferrow-charter-extract", match={"classId": "seed1", "term": "liqPrefMultiple"}, expected="1")
# SAFE conversions at the seed close (seed1 shares)
pre = EXP["pre_seed"]
for h, k in (("h.juniper-lane", "i.safe-juniper"), ("h.calder-micro", "i.safe-calder")):
    claim(f"cap.c{66 if 'juniper' in h else 67}.convert-{k[7:]}", f"{LABEL[h]}'s SAFE converted at the seed close into {grp(pre['seed1Shares'][h])} Series Seed-1 shares at the Safe Price {pre['safePrice']}",
          ["n." + k, "n.hd." + h[2:] + ".seed1"], ["e.issued.hd." + h[2:] + ".seed1"], match=der(k, "cap.safe.convert", "recorded"), expected=str(pre["seed1Shares"][h]))
# authorized cover (cap.authorized.cover)
claim("cap.c68.authorized-common", f"Authorized common ({grp(FX['company']['authorizedByClass']['common'])}) covers issued common, the unissued pool and as-converted preferred with {grp(7344445)} shares of headroom",
      ["n.company", "n.class.common"], match=der("class:common", "cap.authorized.cover", "headroom"), expected=7344445, tol=0)
claim("cap.c69.authorized-seed", "Authorized Series Seed Preferred covers every issued Seed share", ["n.class.seed"],
      match=der("class:seed", "cap.authorized.cover", "verdict"), expected="pass")
claim("cap.c70.authorized-seed1", "Authorized Series Seed-1 Preferred covers every issued Seed-1 share", ["n.class.seed1"],
      match=der("class:seed1", "cap.authorized.cover", "verdict"), expected="pass")
# VDR reconcile (control C1)
for i, h in enumerate(("h.larkspur-seed-i", "h.cobalt-ridge-ii", "h.harbor-angels-2026")):
    d = frac(EXP["seed_close"]["vdrDeltaPp"][h])
    claim(f"cap.c{71 + i}.vdr-{h[2:]}", f"{LABEL[h]}'s FD % reconciles with the sealed VDR artifact of 2026-03-31 (printed {FX['vdr_artifact']['printedPct'][h]}%, delta {d.numerator}/{d.denominator} pp, under the {FX['vdr_artifact']['tolerancePp']} pp tolerance)",
          ["n.pk.vdr", "n." + h], ["e.reconciles.vdr"], match=der(h, "cap.vdr.reconcile", "deltaPp"), expected=f"{d.numerator}/{d.denominator}")
# statements and owner documents (sources of the contradictions)
st = FX["statements"][0]
LOCK["n.st.cap-table-v7"] = claim("cap.c74.sheet-fd", f"The founder spreadsheet 'cap table v7' reports FD of {grp(st['reportedFd'])} shares", ["n.st.cap-table-v7"], ["e.src.st.cap-table-v7"],
                                  feed="ferrow-cap-table-v7", match={"row": "fd"}, field="shares", expected=str(st["reportedFd"]))
claim("cap.c75.sheet-convert-silent", f"The spreadsheet's FD exceeds Cap's by exactly {grp(EXP['planted_sheet']['naiveBridgeShares'])} shares: the bridge SAFE counted as converted without a locked scenario (CONVERT_SILENT)",
      ["n.st.cap-table-v7"], ["e.contradicts.sheet"], match=der("st.cap-table-v7", "cap.statement.diff", "delta"), expected=str(EXP["planted_sheet"]["naiveBridgeShares"]))
LOCK["n.st.ledger-row-emp2"] = claim("cap.c76.ledger-row-as-typed", "The uploaded ledger export types the hd.emp-2.common row as 50,000 shares", ["n.st.ledger-row-emp2"], ["e.src.st.ledger-row-emp2"],
                                     feed="ferrow-ledger-export", match={"holdingId": "hd.emp-2.common"}, field="shares", expected="50000")
claim("cap.c77.exercise-notice", "The signed exercise notice for g.2 is for 60,000 shares", ["n.hd.emp-2.common", "n.ev.exercise-notice-g2"], ["e.src.hd.emp-2.common"],
      feed="ferrow-exercise-notice-g2", match={"grantId": "g.2"}, field="shares", expected="60000")
claim("cap.c78.pool-identity", "The pool identity holds: reserved = outstanding + exercised + available", ["n.pool"],
      match=der(pool, "cap.pool.balance", "verdict"), expected="pass")
claim("cap.c79.ledger-after-q7", "After the owner's q7 answer the common rows sum to the ledger total", ["n.class.common", "n.st.ledger-row-emp2"], ["e.supersedes.emp2"],
      match=der("class:common", "cap.ledger.reconcile", "verdict"), expected="pass")
# refuted: what the uploads assert and Cap's records contradict
claim("cap.c80.row-equals-notice", "The uploaded ledger row hd.emp-2.common equals the signed exercise notice (60,000 shares)", ["n.st.ledger-row-emp2", "n.hd.emp-2.common"], ["e.contradicts.emp2"],
      feed="ferrow-ledger-export", match={"holdingId": "hd.emp-2.common"}, field="shares", expected="60000")
claim("cap.c81.sheet-fd-equals", f"The spreadsheet's FD equals Cap's fully diluted count ({grp(q3['fd'])})", ["n.st.cap-table-v7", "n.company"], ["e.contradicts.sheet"],
      feed="ferrow-cap-table-v7", match={"row": "fd"}, field="shares", expected=str(q3["fd"]))
claim("cap.c82.sheet-cobalt", "Cobalt Ridge Ventures II owns 19.76% fully diluted, as the spreadsheet says", ["n.h.cobalt-ridge-ii", "n.st.cap-table-v7"], ["e.contradicts.sheet"],
      match=der("h.cobalt-ridge-ii", "cap.fd.compute", "display"), expected=st["reportedPct"]["h.cobalt-ridge-ii"] + "%")
claim("cap.c83.g4-strike", "Grant g.4's strike is at or above the FMV of the 409A in effect on its grant date", ["n.g.4", "n.v.409a-2"], ["e.contradicts.g4"],
      match=der("g.4", "cap.strike.vs_409a", "verdict"), expected="pass")
# inconclusive: typed Absence (the document is not in the room)
claim("cap.c84.g5-consent", "A board consent names grant g.5", ["n.g.5", "n.gap.g5-approval"], ["e.blocked.g5"],
      feed="ferrow-board-consents", match={"covers": "g.5"}, field="approvalId", expected="present")
# S0 rules on Cap's own definition, ERD and letter lines (Mode 2, provenance core)
for cid, circ, cons, text in (("cap.c90.numerals", "m2.numerals.scan", ["C-NU1", "C-NU2", "C-NU3"], "Every figure in Cap's letter lines binds to a locked node value"),
                              ("cap.c91.bans", "m2.ban.scan", [], "No Cap ban (AVERAGE, WRITE_PUBLIC, RESTATE_SILENT, ESTIMATE, CONVERT_SILENT, TYPE_FD, VALUE_OPINION) appears in the graph or the letter lines"),
                              ("cap.c92.cutoff", "m2.cutoff.gate", ["C-CU1", "C-CU2", "C-CU3"], f"No locked Cap element is dated after the {CUTOFF} evidence cutoff")):
    claims.append({"claim_id": cid, "text": text, "kind": "rule_holds", "entity_ids": ["n.pk.cap"], "relation_ids": [],
                   "params": {"circuit": circ, "docs": "../docs", "app": "cap", "letter": "letter.lines.json", "sources": "sources", "expect": "PASS", "constraints": cons}})

(HERE / "intake.json").write_text(json.dumps({"spec": "supergrok-tracn.intake.v1", "intake_id": "cap-intake-ferrow-2026-09-30",
                                               "observed_at": "2026-10-03T20:00:00Z", "graph": "erd.graph.json", "claims": claims}, indent=2) + "\n")

# ------------------------------------------------------------------ ERD
nodes, edges = [], []
EVID = {}  # source feed id / note -> evidence node id


def node(id_, k, fam, p, key, trust="Saved", share="workspace"):
    if id_ in LOCK:
        p = dict(p, lockId=LOCK[id_])
    nodes.append({"id": id_, "k": k, "fam": fam, "trust": trust, "share": share, "key": str(key), "p": p})


def edge(id_, v, f, t, fam="support", p=None):
    edges.append({"id": id_, "v": v, "from": f, "to": t, "fam": fam, "p": p or {}})


EVNODE = {"ferrow-ledger-export": "n.ev.ledger-export", "ferrow-exercise-notice-g2": "n.ev.exercise-notice-g2", "ferrow-charter-extract": "n.ev.charter",
          "ferrow-instrument-extracts": "n.ev.instruments", "ferrow-409a-extract": "n.ev.409a", "ferrow-board-consents": "n.ev.consents",
          "ferrow-equity-plan": "n.ev.plan", "ferrow-seed-closing": "n.ev.seed-closing", "ferrow-cap-table-v7": "n.ev.cap-table-v7",
          "ferrow-vdr-deal-artifact": "n.ev.vdr-artifact"}
for fid, (fn, b, desc, as_of) in sorted(SRC.items()):
    h = sha(b)
    EVID[fid] = (EVNODE[fid], h)
    node(EVNODE[fid], "evidence", "evidence", {"filename": fn, "sha256": h, "origin": "owner", "observedOn": as_of}, h, share="pointer")
EVID["owner-note"] = ("n.ev.owner-note", NOTE_SHA)
node("n.ev.owner-note", "evidence", "evidence", {"filename": "owner-note.md", "sha256": NOTE_SHA, "origin": "owner", "observedOn": "2026-10-01"}, NOTE_SHA, share="pointer")


def src(eid, frm, fid, page=None):
    nid, h = EVID[fid]
    p = {"sha256": h}
    if page:
        p["page"] = page
    edge(eid, "SOURCED_FROM", frm, nid, p=p)


co = FX["company"]
node("n.company", "company", "fact", {"issuerId": co["issuerId"], "legalName": co["legalName"], "currency": co["currency"], "asOf": ASOF,
     "authorizedByClass": co["authorizedByClass"], "value": int(dv("company:ferrow-systems", "cap.fd.compute", "fd"))}, co["issuerId"])
for c in FX["classes"]:
    cid = c["classId"]
    p = {"classId": cid, "seniority": c["seniority"]}
    for t in ("originalIssuePrice", "liqPrefMultiple", "participation"):
        if c.get(t) is not None:
            p[t] = c[t]
    trust = "Saved"
    if cid == "seed":
        p["value"] = dv("class:seed", "cap.pref.stack", "usd")
    if cid == "seed1":
        p["value"] = dv("class:seed1", "cap.pref.stack", "usd")
        trust = "Needs evidence"  # P5: no charter page; printed as Needs evidence, never as a fact
    node(f"n.class.{cid}", "security_class", "classification", p, cid, trust=trust)
    if c.get("evidence") == "ev.charter":
        src(f"e.src.class.{cid}", f"n.class.{cid}", "ferrow-charter-extract", page=c.get("page") or 2)
kinds = {h["holderId"]: h["holderKind"] for h in FX["holders"]}
for h, kind in sorted(kinds.items()):
    p = {"holderId": h}
    if kind:
        p["holderKind"] = kind
    if h in holdings:
        p["value"] = dv(h, "cap.fd.compute", "display")
    node("n." + h, "holder", "pointer", p, h)
fd_basis = dv("company:ferrow-systems", "cap.fd.compute", "fdBasis").replace(";", ",")
for h in sorted(holdings):
    r = holdings[h]
    hid = "n." + r["holdingId"]
    node(hid, "holding", "measurement", {"holdingId": r["holdingId"], "shares": shares_after[h], "ownershipFd": dv(h, "cap.fd.compute", "ownershipFd"),
         "fdBasis": fd_basis, "asOf": ASOF, "class": r["classId"], "value": int(dv(h, "cap.fd.compute", "shares"))}, r["holdingId"])
    edge(f"e.holds.{h[2:]}", "HOLDS", "n." + h, hid, fam="spine", p={"asOf": ASOF})
    edge(f"e.class.{r['holdingId']}", "OF_CLASS", hid, f"n.class.{r['classId']}", fam="spine")
    if r["classId"] == "common":
        fid = "ferrow-exercise-notice-g2" if r["holdingId"] == "hd.emp-2.common" else "ferrow-ledger-export"
    elif r["classId"] == "seed":
        fid = "ferrow-seed-closing"
        edge(f"e.issued.{r['holdingId']}", "ISSUED_IN", hid, "n.r.seed", p={"closeDate": FX["rounds"][0]["closeDate"]})
    else:
        fid = "ferrow-instrument-extracts"
        edge(f"e.issued.{r['holdingId']}", "ISSUED_IN", hid, "n.r.seed", p={"closeDate": FX["rounds"][0]["closeDate"]})
    src(f"e.src.{r['holdingId']}", hid, fid)
rd = FX["rounds"][0]
node("n.r.seed", "round", "fact", {"roundId": rd["roundId"], "closeDate": rd["closeDate"], "pricePerShare": rd["pricePerShare"], "newMoney": rd["newMoney"]}, rd["roundId"])
src("e.src.r.seed", "n.r.seed", "ferrow-seed-closing")
for iid, i in sorted(inst.items()):
    p = {"instrumentId": iid, "kind": i["kind"], "purchaseAmount": i["purchaseAmount"]}
    for t in ("valuationCap", "capBasis", "discount", "interestRate", "dayCount"):
        if i.get(t) is not None:
            p[t] = i[t]
    if iid == "i.note-harbor":
        p["value"] = dv(iid, "cap.pref.stack", "usd")
    else:
        p["value"] = i["purchaseAmount"]
    node("n." + iid, "instrument", "fact", p, iid)
    src(f"e.src.{iid}", "n." + iid, "ferrow-instrument-extracts")
    if i.get("convertedAt"):
        edge(f"e.issued.{iid}", "ISSUED_IN", "n." + iid, "n.r.seed", p={"closeDate": rd["closeDate"]})
# preference stack order (RANKS_ABOVE): note (debt) > preferred and the bridge SAFE Cash-Out (pari passu) > common
edge("e.rank.note", "RANKS_ABOVE", "n.i.note-harbor", "n.class.seed", fam="spine", p={"seniority": 1})
edge("e.rank.seed", "RANKS_ABOVE", "n.class.seed", "n.class.common", fam="spine", p={"seniority": 2})
edge("e.rank.seed1", "RANKS_ABOVE", "n.class.seed1", "n.class.common", p={"seniority": 2})
edge("e.rank.bridge", "RANKS_ABOVE", "n.i.bridge-safe-cobalt", "n.class.common", fam="spine", p={"seniority": 2})
pl = FX["pool"]
node("n.pool", "pool", "measurement", {"poolId": pl["poolId"], "reserved": pl["reserved"], "outstanding": int(dv(pool, "cap.pool.balance", "outstanding")),
     "exercised": int(dv(pool, "cap.pool.balance", "exercised")), "available": int(dv(pool, "cap.pool.balance", "available")),
     "value": int(dv(pool, "cap.pool.balance", "available"))}, pl["poolId"])
edge("e.src.pool", "SOURCED_FROM", "n.pool", EVID["ferrow-equity-plan"][0], p={"sha256": EVID["ferrow-equity-plan"][1]})
val_for = {}
for g in pl["grants"]:
    gd = g["grantDate"]
    v = max((x for x in FX["valuations"] if x["valuationDate"] <= gd), key=lambda x: x["valuationDate"])
    val_for[g["grantId"]] = v["valuationId"]
for g in pl["grants"]:
    gid = g["grantId"]
    out = g["shares"] - forf.get(gid, 0) - exer.get(gid, 0)
    p = {"grantId": gid, "shares": g["shares"], "strike": g["strike"], "grantDate": g["grantDate"], "vestStart": g["vestStart"], "cliffMonths": g["cliffMonths"]}
    if gid in forf:
        p["forfeited"] = forf[gid]
    if gid in exer:
        p["exercised"] = exer[gid]
    if out:
        p["value"] = out
    node("n." + gid, "grant", "fact", p, gid)
    edge(f"e.from.{gid}", "GRANTED_FROM", "n." + gid, "n.pool")
    edge(f"e.to.{gid}", "GRANTED_TO", "n." + gid, "n." + g["holderId"])
    edge(f"e.priced.{gid}", "PRICED_UNDER", "n." + gid, "n." + val_for[gid], p={"valuationDate": next(x["valuationDate"] for x in FX["valuations"] if x["valuationId"] == val_for[gid])})
    src(f"e.src.{gid}", "n." + gid, "ferrow-equity-plan")
    if g.get("approval"):
        a = next(x for x in FX["approvals"] if x["approvalId"] == g["approval"])
        edge(f"e.approved.{gid}", "APPROVED_BY", "n." + gid, "n." + a["approvalId"], p={"approvalHash": a["approvalHash"]})
for a in FX["approvals"]:
    node("n." + a["approvalId"], "approval", "fact", {"approvalId": a["approvalId"], "approvalHash": a["approvalHash"], "approvedOn": a["approvedOn"], "covers": a["covers"]}, a["approvalId"])
    src(f"e.src.{a['approvalId']}", "n." + a["approvalId"], "ferrow-board-consents")
for v in FX["valuations"]:
    node("n." + v["valuationId"], "valuation", "fact", {"valuationId": v["valuationId"], "valuationDate": v["valuationDate"], "fmvPerCommon": v["fmvPerCommon"],
         "value": v["fmvPerCommon"]}, v["valuationId"])
    src(f"e.src.{v['valuationId']}", "n." + v["valuationId"], "ferrow-409a-extract")
sc = FX["scenario"]
node("n.sc.series-a", "scenario", "assertion", {"scenarioId": sc["scenarioId"], "kind": "financing",
     "assumptions": "hypothetical priced Series A; not locked by the owner (q8), so nothing converts"}, sc["scenarioId"], trust="Draft", share="profile-only")
edge("e.modeled.bridge", "MODELED_IN", "n.i.bridge-safe-cobalt", "n.sc.series-a")
edge("e.modeled.note", "MODELED_IN", "n.i.note-harbor", "n.sc.series-a")
# statements Cap compares against
node("n.st.cap-table-v7", "statement", "assertion", {"statementId": st["statementId"], "reported": st["reportedFd"], "ledger": int(dv("st.cap-table-v7", "cap.statement.diff", "ledger")),
     "delta": int(dv("st.cap-table-v7", "cap.statement.diff", "delta")), "acknowledged": True, "value": st["reportedFd"]}, st["statementId"])
src("e.src.st.cap-table-v7", "n.st.cap-table-v7", "ferrow-cap-table-v7")
edge("e.contradicts.sheet", "CONTRADICTS", "n.st.cap-table-v7", "n.hd.cobalt-ridge-ii.seed", fam="spine",
     p={"reported": st["reportedFd"], "ledger": int(dv("st.cap-table-v7", "cap.statement.diff", "ledger")), "delta": int(dv("st.cap-table-v7", "cap.statement.diff", "delta")), "acknowledged": True})
node("n.st.ledger-row-emp2", "statement", "assertion", {"statementId": "st.ledger-row.hd.emp-2.common", "reported": int(dv("hd.emp-2.common", "cap.ledger.reconcile", "reported", "as-uploaded")),
     "ledger": int(dv("hd.emp-2.common", "cap.ledger.reconcile", "document", "as-uploaded")), "delta": int(dv("hd.emp-2.common", "cap.ledger.reconcile", "delta", "as-uploaded")),
     "acknowledged": True, "value": int(dv("hd.emp-2.common", "cap.ledger.reconcile", "reported", "as-uploaded"))}, "st.ledger-row.hd.emp-2.common")
src("e.src.st.ledger-row-emp2", "n.st.ledger-row-emp2", "ferrow-ledger-export")
edge("e.contradicts.emp2", "CONTRADICTS", "n.st.ledger-row-emp2", "n.hd.emp-2.common", fam="spine", p={"reported": 50000, "ledger": 60000, "delta": 10000, "acknowledged": True})
g4 = next(g for g in pl["grants"] if g["grantId"] == "g.4")
edge("e.contradicts.g4", "CONTRADICTS", "n.g.4", "n.v.409a-2", fam="spine",
     p={"reported": dv("g.4", "cap.strike.vs_409a", "strike"), "ledger": dv("g.4", "cap.strike.vs_409a", "fmvPerCommon"), "delta": dv("g.4", "cap.strike.vs_409a", "delta"), "acknowledged": True})
# packets: this Cap packet, and the sealed VDR deal artifact Cap reconciles and supersedes
node("n.pk.cap", "packet", "fact", {"packetId": ROOM, "asOf": ASOF}, ROOM)
node("n.pk.vdr", "packet", "pointer", {"packetId": "vdr.ferrow.2026-03-31", "asOf": FX["vdr_artifact"]["asOf"]}, "vdr.ferrow.2026-03-31", share="pointer")
edge("e.reconciles.vdr", "RECONCILES", "n.pk.cap", "n.pk.vdr", fam="spine")
for h in ("larkspur-seed-i", "cobalt-ridge-ii", "harbor-angels-2026"):
    edge(f"e.supersedes.{h}", "SUPERSEDES", f"n.hd.{h}.seed", "n.pk.vdr", p={"asOf": ASOF})
edge("e.supersedes.emp2", "SUPERSEDES", "n.hd.emp-2.common", "n.pk.cap", p={"asOf": ASOF})
# gaps (typed Absence / Needs evidence) printed on the packet
node("n.gap.g5-approval", "gap", "gap", {"gapId": "gap.g5-approval", "absenceCode": "board_approval_absent", "items": ["g.5"]},
     "gap.g5-approval", trust="Absence")
node("n.gap.seed1-pref", "gap", "gap", {"gapId": "gap.seed1-pref", "absenceCode": "preference_page_missing", "items": ["class:seed1"]}, "gap.seed1-pref", trust="Needs evidence")
edge("e.blocked.g5", "BLOCKED_BY", "n.g.5", "n.gap.g5-approval", fam="spine", p={"absenceCode": "board_approval_absent"})
edge("e.blocked.seed1", "BLOCKED_BY", "n.pk.cap", "n.gap.seed1-pref", fam="spine", p={"absenceCode": "preference_page_missing"})
for x in [n_["id"] for n_ in nodes if n_["k"] in ("holding", "instrument", "grant", "security_class", "pool", "gap")]:
    edge(f"e.contains.{x[2:]}", "CONTAINS", "n.pk.cap", x)
# questions (one instance each, ccv 1)
QS = json.loads((HERE.parent / "docs/schemas/questions.catalog.json").read_text())["questions"]
ANS = {"cap.q.ledger_lock": "ferrow-ledger-export", "cap.q.instrument_terms": "ferrow-instrument-extracts", "cap.q.pool": "ferrow-equity-plan",
       "cap.q.valuation_409a": "ferrow-409a-extract", "cap.q.contradiction_ack": "owner-note", "cap.q.board_approval": "ferrow-board-consents"}
TXT = {"cap.q.issuer": "issuer pinned from room memory", "cap.q.ledger_lock": "ledger export of the as-of date locked",
       "cap.q.instrument_terms": "SAFE and note term extracts locked", "cap.q.pool": "plan extract locked",
       "cap.q.valuation_409a": "both 409A extracts locked", "cap.q.board_approval": "consents locked; the consent for g.5 is absent",
       "cap.q.contradiction_ack": "exercise row superseded with the notice; strike and sheet contradictions acknowledged",
       "cap.q.conversion_scenario": "not locked"}
for q in QS:
    qid = q["id"]
    trust = {"cap.q.conversion_scenario": "Draft", "cap.q.board_approval": "Needs evidence"}.get(qid, "Saved")
    nid = "n.q." + qid.split(".")[-1]
    node(nid, "question", "assertion", {"qid": qid, "ccv": 1, "answer": TXT[qid]}, f"{qid}~1", trust=trust)
    if qid in ANS:
        edge(f"e.answers.{qid.split('.')[-1]}", "ANSWERS", EVID[ANS[qid]][0], nid, p={"ccv": 1})

spine = [e["id"] for e in edges if e["fam"] == "spine"]
omit = ["n.sc.series-a", "n.q.conversion_scenario", "e.modeled.bridge", "e.modeled.note"]
support = [e["id"] for e in edges if e["fam"] == "support" and e["id"] not in omit] + \
          [x["id"] for x in nodes if x["trust"] in ("Saved", "Needs evidence") and x["k"] != "gap" and x["id"] not in omit]
gaps = [x["id"] for x in nodes if x["k"] == "gap"]
events = [{"n": 1, "h": "ledger export pinned by the owner (q2)", "ref": "n.ev.ledger-export"},
          {"n": 2, "h": "cap.ledger.reconcile: the exercise row differs from the signed notice (P1)", "ref": "n.st.ledger-row-emp2"},
          {"n": 3, "h": "owner answer q7: the notice supersedes the typed row, dated", "ref": "n.ev.owner-note"},
          {"n": 4, "h": "cap.fd.compute: FD table written (the only writer of ownershipFd)", "ref": "n.company"},
          {"n": 5, "h": "cap.statement.diff: the spreadsheet silently converts the bridge SAFE (P6)", "ref": "n.st.cap-table-v7"},
          {"n": 6, "h": "cap.vdr.reconcile: the VDR artifact reconciles within tolerance (C1)", "ref": "n.pk.vdr"}]
erd = {"kind": "tracn.room-graph", "specVersion": 2, "appId": "tracn.cap", "roomId": ROOM, "profileId": "p-owner", "ccv": 1, "cutoff": CUTOFF,
       "synthetic": SYN, "asOf": ASOF,
       "completion": "projection of Current Context after the owner's q7 answer; figures (p.value) come from the derived table; lockId names the claim that certifies each",
       "pcvc": {"savedWrites": 0, "may": "nothing: Cap has no helper lookup in v1", "mayNot": "write a number or a Saved value"},
       "provenance": "inputs/make_inputs.py (deterministic) over inputs/fixtures/cap-ferrow-q3.json and inputs/datasets/cap-ferrow-derived.v1.csv",
       "events": events, "lineup": {"spine": spine, "support": support, "gaps": gaps, "bans": [], "omit": omit},
       "forbidden": "AVERAGE,WRITE_PUBLIC,RESTATE_SILENT,ESTIMATE,CONVERT_SILENT,TYPE_FD,VALUE_OPINION",
       "nodes": nodes, "edges": edges}
(HERE / "erd.graph.json").write_text(json.dumps(erd, indent=2) + "\n")

# ------------------------------------------------------------------ letter lines (pre-render)
L = []


def line(section, text, names=(), rels=()):
    L.append({"section": section, "text": text, "names": list(names), "relations": list(rels)})


nv = {x["id"]: x["p"].get("value") for x in nodes}
line("head", f"Ferrow Systems Inc. (SYNTHETIC) - cap table as of {ASOF}. SYNTHETIC DATA.", ["n.company"])
line("ownership", f"Fully diluted shares: {grp(nv['n.company'])} [[n.company]]")
line("ownership", "FD basis: issued capital stock + outstanding options + unissued pool; SAFEs and the note unconverted (no locked scenario).", ["n.company"])
for h in sorted(holdings, key=lambda h: (-shares_after[h], h)):
    r = holdings[h]
    line("ownership", f"{LABEL[h]}: {grp(nv['n.' + r['holdingId']])} {CLASS_LABEL[r['classId']]} shares [[n.{r['holdingId']}]], {nv['n.' + h]} fully diluted [[n.{h}]]",
         rels=[f"e.holds.{h[2:]}"])
line("facts", f"Unissued pool available: {grp(nv['n.pool'])} shares [[n.pool]]")
for g in pl["grants"]:
    if nv.get("n." + g["grantId"]):
        line("facts", f"Grant {g['grantId']} outstanding: {grp(nv['n.' + g['grantId']])} options [[n.{g['grantId']}]]", rels=[f"e.from.{g['grantId']}"])
for v in FX["valuations"]:
    line("facts", f"409A {v['valuationId']} ({v['valuationDate']}): FMV per common share ${nv['n.' + v['valuationId']]} [[n.{v['valuationId']}]]")
line("facts", f"Unconverted: Cobalt Ridge bridge post-money SAFE, purchase amount {money(str(nv['n.i.bridge-safe-cobalt']))} [[n.i.bridge-safe-cobalt]]")
line("facts", f"Unconverted: Harbor convertible note, principal plus accrued interest {money(nv['n.i.note-harbor'])} [[n.i.note-harbor]]")
line("prefstack", f"Preference stack, senior rank (debt): Harbor note {money(nv['n.i.note-harbor'])} [[n.i.note-harbor]]", rels=["e.rank.note"])
line("prefstack", f"Preference stack, second rank: Series Seed Preferred 1x non-participating {money(nv['n.class.seed'])} [[n.class.seed]]", rels=["e.rank.seed"])
line("prefstack", f"Preference stack, second rank (on par): bridge SAFE Cash-Out Amount {money(str(nv['n.i.bridge-safe-cobalt']))} [[n.i.bridge-safe-cobalt]]", rels=["e.rank.bridge"])
line("facts", f"Pre-seed SAFEs converted at the seed close: Juniper Lane {money(str(nv['n.i.safe-juniper']))} [[n.i.safe-juniper]], Calder Micro {money(str(nv['n.i.safe-calder']))} [[n.i.safe-calder]]")
line("contradictions", f"CONTRADICTS: the uploaded ledger row read {grp(nv['n.st.ledger-row-emp2'])} [[n.st.ledger-row-emp2]]; the signed notice gives {grp(nv['n.hd.emp-2.common'])} [[n.hd.emp-2.common]]. Superseded by the owner (q7), dated.",
     rels=["e.contradicts.emp2", "e.supersedes.emp2"])
line("contradictions", f"CONTRADICTS: cap table v7 reports FD {grp(nv['n.st.cap-table-v7'])} [[n.st.cap-table-v7]] against {grp(nv['n.company'])} [[n.company]]: it counts the bridge SAFE as converted (CONVERT_SILENT).",
     rels=["e.contradicts.sheet"])
line("contradictions", f"CONTRADICTS: grant g.4 [[n.g.4]] has a strike below the FMV in effect, ${nv['n.v.409a-2']} [[n.v.409a-2]]. Acknowledged for counsel; Cap gives no view on the price.",
     rels=["e.contradicts.g4"])
line("absence", "Typed Absence: no board consent names grant g.5 [[n.gap.g5-approval]].", rels=["e.blocked.g5"])
line("absence", "Needs evidence: the Series Seed-1 preference page is missing from the charter upload [[n.gap.seed1-pref]].", rels=["e.blocked.seed1"])
line("reconcile", "The sealed VDR deal artifact reconciles within its stated tolerance for Larkspur, Cobalt Ridge and Harbor [[n.pk.vdr]]; Cap's dated values supersede it.",
     rels=["e.reconciles.vdr", "e.supersedes.larkspur-seed-i", "e.supersedes.cobalt-ridge-ii", "e.supersedes.harbor-angels-2026"])
(HERE / "letter.lines.json").write_text(json.dumps({"note": "SYNTHETIC. Cap letter lines (pre-render). Every figure names the node whose locked value it is; the node's lockId names the claim that certifies it, and the PDF prints that certificate on the same line.",
                                                    "lines": L}, indent=2) + "\n")
print(f"make_inputs: {len(SRC)} owner sources + owner note, {len(feeds)} feeds, {len(claims)} claims, {len(nodes)} nodes, {len(edges)} edges, {len(L)} letter lines")
