#!/usr/bin/env python3
"""Cap's MAPPING judgment rows (G2). Deterministic; standard library only.

1. tools/mapping_skeleton.py writes the v2 skeleton (rules + --carry from Update's MAPPING),
   merging any rows already decided in docs/pcvc/MAPPING.json.
2. This script fills every remaining undecided row from the HAND table below (sources:
   /workspace/bot/plans/research/cap/GRAPH-SKETCH.md §1-§5 and QUESTIONS.md), overrides two
   generator rows whose rule does not fit Cap (noted), sets the concept-level pcvc_impact,
   and writes docs/pcvc/MAPPING.json.
3. Run check_mapping.py on the result.

Run from the repo root:
  python3 concepts/bin-concept-cap/inputs/fill_mapping.py [--standards DIR]
"""
import json, os, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CONCEPT = HERE.parent
REPO = CONCEPT.parent.parent
STD = Path(os.environ.get("TRACN_STANDARDS", "/workspace/bot/supervision/standards"))
if "--standards" in sys.argv:
    STD = Path(sys.argv[sys.argv.index("--standards") + 1])
sys.path.insert(0, str(REPO / "tools"))
import mapping_skeleton as ms  # noqa: E402

OUT = CONCEPT / "docs/pcvc/MAPPING.json"
UPDATE = REPO / "concepts/bin-concept-update/docs/pcvc/MAPPING.json"
DATE = "2026-10-04"

# The five proposed definitions (GRAPH-SKETCH.md §4); all stay feeds none, must_not_cross true,
# dev_branch not-started, owner tracn-api (contracts/pcvc/**). Decision D6.
DELTA = {
    "D1": "Δ1 organization.0xx.equity-incentive-pool (pool reserved/outstanding/exercised/available; organization.009 is ownership, not the unissued reserve)",
    "D2": "Δ2 organization.0xx.convertible-instrument-terms (SAFE and note cap, discount, interest, day count, maturity, MFN, pre/post basis; organization.037 records the event, not the terms)",
    "D3": "Δ3 organization.0xx.liquidation-preference-stack (multiple, participation, seniority/RANKS_ABOVE, original issue price, conversion price, authorizedByClass; organization.012 is voting and control, not economic preference)",
    # Δ4 (409A FMV) and Δ5 (FD basis) were withdrawn on review 2026-10-04: organization.036 and
    # organization.009 already cover them (see the trim notes on those rows).
}
IMPACT_NEW = lambda d: {  # noqa: E731
    "memory_schema": "none (Cap adds no PCVC memory kind; the delta is an Entity Intelligence catalogue proposal, not a memory change)",
    "possible_memory_return_shape": "none (feeds none in v1; Cap dispatches no requirement)",
    "expectations": f"proposed {DELTA[d].split(' (')[0]}; the tracn-api owner decides (contracts/pcvc/**). Until then nothing crosses.",
    "dev_branch": "not-started (owner: tracn-api contracts/pcvc/**)",
}
IMPACT_NONE = dict(ms.IMPACT_NONE)
PRIV = "private-only"
NEVER = "private memory only; never crosses, feeds none"

# key -> (definition | "new:Dn" | private-only, targets, reason, note)
HAND = {
    # ---- nodes
    "node company": ("universal.001.official-or-legal-name", ["product-research-v2 dispatch $.plan.requirements[].subjectIds (API-owned entityId, never a name)", "entity-identity-candidate-v1 entityClass, displayName, externalIdentifiers, candidateEntityIds"],
                     "OPEN:Only the API-owned entityId of the company may ever cross (subjectIds); never its name or the room slug. Cap dispatches nothing in v1.",
                     "hand: carried from tracn.update node company (same definition, same boundary): the issuer is the class anchor; universal.001 is the identity definition (GRAPH-SKETCH §1). Feeds none."),
    "node holder": ("fund-investment-vehicle.001.legal-name-vehicle-type-domicile-registration-vintage-and-status", ["none"],
                    "Holders are cap-table parties; person holders (founder, employee) are compensation data and private-only. Fail-closed.",
                    "hand: carried from tracn.update node investor, renamed holder and widened (GRAPH-SKETCH §1): fund identity typing when holderKind=fund; person holders never cross."),
    "node security_class": ("organization.012.voting-and-control-rights", ["none"], "Share-class terms of a private company come from its charter; fail-closed.",
                            "hand: votes and protective rights are organization.012 (GRAPH-SKETCH §1); preference terms are proposed delta Δ3 on the property rows."),
    "node holding": ("organization.009.shareholders-and-ownership-percentages", ["connection-candidate-v1 predicate, fromSubjectId, toSubjectId"],
                     "A private cap-table row; organization.009 is verification-required, so an owner-locked row stays proposed until certified. Fail-closed.",
                     "hand: one cap-table row = shareholders and ownership (GRAPH-SKETCH §1; carried from Update's ownershipFd/instrument rows)."),
    "node instrument": ("organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits", ["none"],
                        "An unconverted SAFE or note of a private company; its existence is a financing activity, its terms are delta Δ2. Fail-closed.",
                        "hand: GRAPH-SKETCH §1: organization.037 for the instrument's existence; terms on the property rows are new (Δ2)."),
    "node round": ("organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits", ["none"],
                   "A private financing close; fail-closed.", "hand: GRAPH-SKETCH §1: organization.037 (fund-investment-vehicle.018 covers the participation side)."),
    "node pool": ("new:D1", ["none"], "Equity plan reserve of a private company; no definition today. Fail-closed until the tracn-api owner decides.", "hand: proposed delta " + DELTA["D1"]),
    "node grant": (PRIV, ["none"], f"Option or RSA grant to a person: employee compensation; {NEVER}.", "hand: GRAPH-SKETCH §1: private-only (employee compensation never crosses)."),
    "node approval": (PRIV, ["none"], f"Board or stockholder consent: a corporate record; its presence or Absence is a gap (universal.028 on the gap row); {NEVER}.",
                      "hand: GRAPH-SKETCH §1: private-only. Overrides the generator: approval is a record pinned by a document hash, not the evidence node itself."),
    "node valuation": ("organization.036.valuation-and-valuation-date", ["none"], "A 409A report: a private valuation of the company's common stock with its valuation date. Fail-closed.", "hand: trim 2026-10-04 (MAPPING 'new' review against the 167 definitions): organization.036 'Valuation and valuation date' covers a 409A valuation (was proposed Δ4, withdrawn)."),
    "node gap": ("universal.028.limitations-and-applicable-gaps", ["gap"], "Typed Absence / Needs evidence of a private room; fail-closed (owner-origin gaps are never searched).",
                 "hand: carried from tracn.update node gap (same definition): a typed gap is a limitation."),
    # ---- relations
    "relation HOLDS": ("organization.009.shareholders-and-ownership-percentages", ["connection-candidate-v1 predicate, fromSubjectId, toSubjectId"], "Holder-to-row connection of a private cap table; fail-closed.",
                       "hand: carried from tracn.update relation HOLDS (same definition); Cap's ends are holder to holding."),
    "relation OF_CLASS": ("organization.009.shareholders-and-ownership-percentages", ["none"], "Share class of a private holding; fail-closed.", "hand: GRAPH-SKETCH §2: the share class of the holding (organization.009)."),
    "relation ISSUED_IN": ("organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits", ["none"], "Which private financing a holding or instrument came from; fail-closed.", "hand: GRAPH-SKETCH §2: organization.037."),
    "relation GRANTED_FROM": (PRIV, ["none"], f"Grant to pool: employee compensation structure; {NEVER}.", "hand: GRAPH-SKETCH §2: private-only."),
    "relation GRANTED_TO": (PRIV, ["none"], f"Grant to a person holder: compensation; {NEVER}.", "hand: GRAPH-SKETCH §2: private-only."),
    "relation APPROVED_BY": (PRIV, ["none"], f"Item to its consent: a corporate record; {NEVER}.", "hand: GRAPH-SKETCH §2: private-only."),
    "relation PRICED_UNDER": (PRIV, ["none"], f"Grant to the 409A in effect: compensation and tax record; {NEVER}.", "hand: GRAPH-SKETCH §2: private-only."),
    "relation RANKS_ABOVE": ("new:D3", ["none"], "Preference order of a private company's classes; no definition today. Fail-closed.", "hand: proposed delta " + DELTA["D3"]),
    "relation CONVERTS_INTO": (PRIV, ["none"], f"A modeled conversion inside an owner-locked scenario: a scenario is never a fact; {NEVER}.", "hand: GRAPH-SKETCH §2: private-only, scenario only (ban CONVERT_SILENT)."),
    "relation MODELED_IN": (PRIV, ["none"], f"Membership in an owner-locked scenario; {NEVER}.", "hand: GRAPH-SKETCH §2: private-only."),
    "relation CONTRADICTS": ("universal.027.contradictions-and-ambiguity", ["none"], "A contradiction between two private records; fail-closed. averaged is private-only (ban guard).",
                             "hand: carried from tracn.update relation CONTRADICTS (same definition): a CONTRADICTS edge is a contradiction in the catalogue's sense."),
    "relation BLOCKED_BY": ("universal.028.limitations-and-applicable-gaps", ["gap"], "Edge to a private gap node; same boundary as node gap.", "hand: carried from tracn.update relation BLOCKED_BY (same definition)."),
}
D = lambda d, why, note: (d, ["none"], why, note)  # noqa: E731
P = lambda why, note: (PRIV, ["none"], f"{why}; {NEVER}.", note)  # noqa: E731
FC = "Fail-closed"
HAND.update({
    "node:company.entityId": P("API-owned entity id: it would cross only as subjectIds in a dispatch, and Cap v1 dispatches none; an id is not a fact", "hand: the API owns entityId (ARCHITECTURE Q7 rule 3); q1 cap.q.issuer writes it; never derived from a name."),
    "node:company.legalName": D("organization.001.legal-name-and-legal-form", f"Legal name of the issuer; never the identity key. {FC}.", "hand: carried from tracn.update node:company.legalName (same definition)."),
    "node:company.workingName": D("universal.002.trading-names-former-names-aliases-and-abbreviations", f"Working name of the issuer. {FC}.", "hand: carried from tracn.update node:company.workingName (same definition)."),
    "node:company.incorporation": D("organization.003.incorporation-date-and-jurisdiction", f"Incorporation date and jurisdiction from the charter extract. {FC}.", "hand: GRAPH-SKETCH §3."),
    "node:company.currency": D("organization.029.reporting-currency-and-fiscal-year", f"Currency of every money amount in the packet. {FC}.", "hand: GRAPH-SKETCH §3."),
    "node:company.authorizedByClass": ("new:D3", ["none"], f"Authorized shares per class from the charter extract; no definition today. {FC}.", "hand: proposed delta " + DELTA["D3"]),
    "node:company.asOf": D("universal.025.observation-and-effective-dates", f"The cap table's as-of date (an input; never read from a clock). {FC}.", "hand: GRAPH-SKETCH §3 (universal.025)."),
    "node:holder.holderKind": D("universal.007.entity-type-and-current-roles", f"fund, angel, syndicate, founder or employee. {FC}.", "hand: carried from tracn.update node:investor.holderKind (same definition)."),
    "node:holder.investedCapital": D("fund-investment-vehicle.012.committed-called-and-invested-capital", f"Capital a holder invested, from closing documents. {FC}.", "hand: carried from tracn.update node:investor.investedCapital (same definition)."),
    "node:security_class.votesPerShare": D("organization.012.voting-and-control-rights", f"Votes per share from the charter extract. {FC}.", "hand: GRAPH-SKETCH §3."),
    "node:security_class.protectiveVote": D("organization.012.voting-and-control-rights", f"Protective provisions from the charter extract. {FC}.", "hand: GRAPH-SKETCH §3."),
    "node:holding.shares": D("organization.009.shareholders-and-ownership-percentages", f"Integer share count from the owner-locked ledger export (first-party-attestation, verification-required: stays proposed until certified). {FC}.", "hand: GRAPH-SKETCH §3."),
    "node:holding.ownershipFd": D("organization.009.shareholders-and-ownership-percentages", f"Computed by cap.fd.compute only (ban TYPE_FD); privateInfluenced true, never PCVCEligibleMemory. {FC}.", "hand: carried from tracn.update node:investor.ownershipFd (same definition); Cap computes it."),
    "node:holding.fdBasis": D("organization.009.shareholders-and-ownership-percentages", f"What the FD denominator counts: the basis of the ownership percentage, which organization.009 carries; a percentage without its basis is not a value. {FC}.", "hand: trim 2026-10-04 (MAPPING 'new' review against the 167 definitions): the basis is a qualifier of the organization.009 percentage, not a separate datum (was proposed Δ5, withdrawn)."),
    "node:holding.asOf": D("universal.025.observation-and-effective-dates", f"As-of date of the row. {FC}.", "hand: GRAPH-SKETCH §3 (universal.025)."),
    "node:holding.class": D("organization.009.shareholders-and-ownership-percentages", f"Share class of the holding. {FC}.", "hand: carried from tracn.update node:investor.instrument -> holding.class (same definition)."),
    "node:round.closeDate": D("organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits", f"Close date of a private financing. {FC}.", "hand: GRAPH-SKETCH §3."),
    "node:round.pricePerShare": D("organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits", f"Price per share of a private round. {FC}.", "hand: GRAPH-SKETCH §3."),
    "node:round.newMoney": D("organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits", f"New money of a private round. {FC}.", "hand: GRAPH-SKETCH §3."),
    "node:valuation.valuationDate": D("universal.025.observation-and-effective-dates", f"Valuation date of a 409A report. {FC}.", "hand: GRAPH-SKETCH §3 (valuationDate -> universal.025)."),
    "node:valuation.fmvPerCommon": D("organization.036.valuation-and-valuation-date", f"409A FMV per common share: a valuation of the company's common stock at a valuation date. {FC}.", "hand: trim 2026-10-04 (MAPPING 'new' review against the 167 definitions): organization.036 'Valuation and valuation date' covers it; the per-common-share measure and the safe-harbor freshness are qualifiers Cap applies (was proposed Δ4, withdrawn)."),
    "node:valuation.appraiser": P("Name of the 409A appraiser firm (the brief's 'provider'; renamed so the contract-field rule for extraction.provider does not apply)", "hand: private-only: Cap gives no 409A opinion and needs the appraiser only as a printed reference."),
    "node:gap.items": P("Room-local ids of the items a gap blocks", "hand: a list of room ids (internal ids are left out of facts)."),
    "node:instrument.kind": D("organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits", f"SAFE or convertible note: the type of the financing, which organization.037 records (rounds, debt). {FC}.", "hand: trim 2026-10-04 (MAPPING 'new' review against the 167 definitions): the instrument type is part of the financing event organization.037 records; overrides the generator carry from Update's period.kind (a different meaning)."),
    "node:instrument.purchaseAmount": D("organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits", f"Amount invested through the SAFE or note, like round.newMoney. {FC}.", "hand: trim 2026-10-04 (MAPPING 'new' review against the 167 definitions): the amount of a financing is organization.037 (same as round.newMoney); the conversion terms stay Δ2."),
    "relation:HOLDS.asOf": D("universal.025.observation-and-effective-dates", f"As-of date of the holder-row link. {FC}.", "hand: universal.025."),
    "relation:ISSUED_IN.closeDate": D("organization.037.financing-stage-rounds-investors-debt-grants-acquisitions-listings-and-exits", f"Close date of the financing. {FC}.", "hand: GRAPH-SKETCH §2 (organization.037)."),
    "relation:PRICED_UNDER.valuationDate": P("Valuation date on a private grant-to-409A link", "hand: the edge is private-only (GRAPH-SKETCH §2)."),
    "relation:RANKS_ABOVE.seniority": ("new:D3", ["none"], f"Seniority rank in the preference stack. {FC}.", "hand: proposed delta " + DELTA["D3"]),
    "relation:SOURCED_FROM.page": D("universal.024.sources-and-evidence", f"Page of the source document a value was extracted from. {FC}.", "hand: room-kernel SourceState.page; universal.024."),
})
for p in ("liqPrefMultiple", "participation", "seniority", "originalIssuePrice", "conversionPrice"):
    HAND[f"node:security_class.{p}"] = ("new:D3", ["none"], f"Preference term ({p}) from the charter extract; Needs evidence when the page is missing. {FC}.", "hand: proposed delta " + DELTA["D3"])
for p in ("valuationCap", "capBasis", "discount", "interestRate", "dayCount", "maturity", "mfn"):
    HAND[f"node:instrument.{p}"] = ("new:D2", ["none"], f"Convertible term ({p}), certified only against an owner-locked extract. {FC}.", "hand: proposed delta " + DELTA["D2"])
for p in ("reserved", "outstanding", "exercised", "available"):
    HAND[f"node:pool.{p}"] = ("new:D1", ["none"], f"Pool {p} (computed identity, cap.pool.balance). {FC}.", "hand: proposed delta " + DELTA["D1"])
for p in ("shares", "strike", "grantDate", "vestStart", "cliffMonths", "forfeited", "exercised"):
    HAND[f"node:grant.{p}"] = P(f"Grant {p}: employee compensation", "hand: GRAPH-SKETCH §3: every grant property is private-only.")
for p in ("approvedOn", "covers"):
    HAND[f"node:approval.{p}"] = P(f"Approval {p}: a corporate record", "hand: GRAPH-SKETCH §3: approval properties are private-only.")
for p in ("reported", "ledger", "delta", "acknowledged"):
    HAND[f"relation:CONTRADICTS.{p}"] = D("universal.027.contradictions-and-ambiguity", f"Part of the contradiction record (both figures, the delta, the acknowledgement). {FC}.", f"hand: carried from tracn.update relation:CONTRADICTS.{p} (same definition).")

# Generator rows Cap overrides (the rule fires, but the meaning differs).
OVERRIDE = {"node approval", "relation APPROVED_BY", "node:instrument.kind",
            # the 2026-10-04 trim of 'new' rows that map to an existing definition
            "node valuation", "node:valuation.fmvPerCommon", "node:holding.fdBasis", "node:instrument.purchaseAmount"}


def key(part, r):
    return {"nodes": f"node {r.get('kind')}", "relations": f"relation {r.get('verb')}"}.get(part) or f"{r['owner']}.{r['name']}"


def main():
    cmd = [sys.executable, str(REPO / "tools/mapping_skeleton.py"), str(CONCEPT), "--mapped-at", DATE, "--standards", str(STD),
           "--carry", str(UPDATE), "--stdout"]
    if OUT.is_file():
        cmd += ["--merge", str(OUT)]
    m = json.loads(subprocess.run(cmd, check=True, capture_output=True, text=True).stdout)
    ctx = ms.Ctx(STD)
    filled, left = 0, []
    for part in ("nodes", "relations", "properties"):
        for i, r in enumerate(m[part]):
            k = key(part, r)
            if k not in HAND or (r.get("status") != ms.TODO and k not in OVERRIDE and str(r.get("notes", "")).startswith("hand:")):
                if r.get("status") == ms.TODO:
                    left.append(k)
                continue
            if r.get("status") != ms.TODO and k not in OVERRIDE:
                continue
            did, targets, reason, note = HAND[k]
            delta = did.split(":")[1] if did.startswith("new:") else None
            did = "new" if delta else did
            open_ = reason.startswith("OPEN:")
            e = ms.row(ctx, did, targets, reason.removeprefix("OPEN:"), r["pg18_target"], note,
                       impact=(IMPACT_NEW(delta) if delta else IMPACT_NONE) if part != "properties" else None)
            if open_:
                e["must_not_cross_boundary"]["value"] = False
                e["pcvc_impact"] = {"memory_schema": "none (organization entity already in the catalogue)",
                                    "possible_memory_return_shape": "none (Cap dispatches no requirement)",
                                    "expectations": "identity only via the API entityId; a PCVC candidateId is not an Entity id; never matched by name or domain",
                                    "dev_branch": "not-started"}
            head = {x: r[x] for x in ("kind", "collapse", "structural_class", "verb", "ends", "owner", "name") if x in r}
            m[part][i] = {**head, **e}
            filled += 1
    m["concept"]["notes"] = ("Authored for bin-concept-cap: tools/mapping_skeleton.py pre-filled the 'generator:' rows (v2 rules + --carry from "
                             "tracn.update); 'hand:' rows are judgments from plans/research/cap/GRAPH-SKETCH.md and QUESTIONS.md "
                             "(inputs/fill_mapping.py). Every row feeds none. Person holders, grants, approvals, scenarios, statements, "
                             "packets, questions and every room id or hash are private-only. 'new' rows are the three proposed tracn-api "
                             "deltas Δ1-Δ3 (pool, convertible terms, preference stack), dev_branch not-started; Δ4 and Δ5 were withdrawn on review (organization.036, organization.009).")
    m["pcvc_impact"] = {
        "memory_schema": "none: Cap adds no PCVC memory kind; every row is private memory (future app.privacy_memory_node / app.privacy_memory_relation). Owner-attested holdings may later land in app.canonical_entity_claims with origin_kind first-party-attestation, never in pcvc.* or PCVCEligibleMemory (privateInfluenced true).",
        "possible_memory_return_shape": "none: Cap dispatches no research requirement.",
        "expectations": "No holder, share count, %, term, FMV or approval in any dispatch or in Neo4j; pcvcSavedWrites 0 (graph.schema.json). The 20 'new' rows are Entity Intelligence catalogue proposals (Δ1-Δ3) for the tracn-api owner, not memory changes.",
        "dev_branch": "not-started (owner: tracn-api contracts/pcvc/** decides Δ1-Δ3; decision D6)",
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(m, indent=2, ensure_ascii=False) + "\n")
    t = ms.tally(m)
    print(f"filled {filled}; rows {t['rows']}: generator {t['generator']}, hand {t['hand']}, TODO {t['todo']}; left: {left}")
    return 1 if left or t["todo"] else 0


if __name__ == "__main__":
    sys.exit(main())
