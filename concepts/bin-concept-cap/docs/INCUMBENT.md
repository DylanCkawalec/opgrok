<!-- Source: plans/research/cap/INCUMBENT.md (accepted research brief, 2026-10-04 PT), copied verbatim for bin-concept-cap. Citations are the brief's own. -->

# Cap: the incumbent it replaces (Carta / Pulley cap-table management)

Research brief for TRACN 25-in-30. The registry lists Cap as **app id 8** (slug `cap`, wave 1, Week 1, target Tue Oct 6).
It is concept **#3** on Dylan's tools-12 list ("T03 Cap Certificate", per the registry `incumbent_note`).
Every incumbent claim below links to a public page retrieved **2026-10-04**. Anything not sourced is labelled *our inference*.

## What success looks like (for this doc)

A founder moving off Pulley before it shuts down, or a fund analyst who has to trust a portfolio company's ownership number, can do three things:

- name the one job Cap does better than Carta or Pulley;
- see the artifact that proves it;
- see what Cap will never pretend to be.

---

## 1. What the incumbents actually do

### Carta (equity management)

| Area | What Carta sells | Source |
|---|---|---|
| Tiers | **Launch** (free, up to 25 stakeholders and $1M raised), **Build** (up to 50 stakeholders), **Grow**, **Scale**. Paid tiers are priced per stakeholder with a minimum annual fee, and larger plans go through "Contact sales". | https://carta.com/pricing/ |
| Core cap table | Cap table management, securities issuance, exercises and repurchases, 83(b) elections, ISO management, investor management, equity reporting, HRIS/payroll integrations, SAFE modeling and closings | https://carta.com/pricing/ |
| Build adds | Priced-round modeling, Deal Closings, Deal Pro Forma | https://carta.com/pricing/ |
| Grow adds | Board meetings, Form 3921, **409A valuations**, audit support | https://carta.com/pricing/ |
| Scale adds | ASC 718, Rule 701, IFRS, exit modeling, IPO advisory, SSO | https://carta.com/pricing/ |
| Around the table | Data rooms, board consents, investor updates. Add-ons: Total Comp, Equity Advisory, Liquidity (tenders), QSBS | https://carta.com/pricing/ |
| Legal posture | "Carta is a registered Transfer Agent with the SEC for U.S. companies" | https://carta.com/pricing/ |
| Report artifacts | Equity pool, securities ledger, exercised and settled, **cap table summary**, **cap table detailed**, securities ledgers by type and class (for audits) | https://carta.com/blog/carta-handbook-late-stage-private-companies/ |
| SAFEs on the table | SAFEs are shown as non-equity line items (investor, amount, terms) until they convert, not as outstanding shares | https://carta.com/learn/startups/fundraising/convertible-securities/safes/ |
| Conversion math | Post-money SAFE ownership = investment ÷ post-money cap (worked example). The SAFE and convertible note calculator is in Carta's help center. Carta's public plugin skill computes cap price = cap ÷ pre-money FD shares and converts notes on principal plus interest. Waterfall is a separate skill. | https://carta.com/learn/startups/fundraising/convertible-securities/pre-money-vs-post-money-safes/ · https://support.carta.com/kb/guide/en/how-to-use-the-safe-and-convertible-note-calculator-7puQPQ3bT3/Steps/3724995 · https://github.com/carta/plugins/blob/main/plugins/carta-cap-table/skills/carta-conversion-calculator/SKILL.md |
| Investor and fund side | Investor cap-table access (Basic or Advanced) · Investments Dashboard (holdings, cap table, documents, distributions; ML Cap Table Builder; SOI link for Fund Admin) · investor updates · Fund Forecasting syncs cap-table data | https://releasenotes.carta.com/investor-cap-table-access-experience-1xsJ56 · https://carta.com/product-updates/investments-dashboard-improvements/ · https://carta.com/product-updates/centralize-investor-updates/ · https://carta.com/product-updates/cap-table-integration/ |
| 409A framing | "Your FMV expires from Safe Harbor at the earlier of twelve months or upon a material event." A new preferred round is given as an example of a material event. | https://carta.com/learn/startups/equity-management/409a-101/ |
| Scale | 40,000 companies (Jan 2024) | https://www.businessinsider.com/carta-pulley-angellist-cap-table-management-software-comparison-2024-1 |

### Pulley

| Area | What Pulley sells | Source |
|---|---|---|
| Tiers | **Startup** $1,200/yr (25 stakeholders) · **Growth** $3,500/yr (40 stakeholders; adds 409A, Rule 701, Form 3921, board approvals) · **Enterprise** contact sales (ASC 718) · Valuations from $10,000 · angels at or under $50k count as half a stakeholder | https://pulley.com/pricing |
| Cap table | Cap-table management product page | https://pulley.com/cap-table-management |
| Modeling | Fundraising modeling: pre- and post-money SAFEs and notes, pool refresh, pro forma exported to Excel, waterfall reports | https://pulley.com/products/fundraising/fundraising-modeling · https://help.pulley.com/en/articles/4781672-how-do-i-model-fundraising-on-pulley |
| Exits | Waterfall for exit scenarios | https://pulley.com/products/capital-transactions |
| Transfer agent | Registered transfer agent since Q4 2021. Pulley's own help page says a private company with fewer than 2,000 stakeholders doesn't need one. | https://help.pulley.com/en/articles/5407486-when-do-we-need-a-transfer-agent |
| **Status** | Pulley "will cease all operations and services on 12/8/26". It has an exclusive partnership with Carta and an assisted migration. | https://pulley.com/ |

## 2. Pain points (sourced)

1. **The trust incident.** In January 2024 a customer said Carta used its cap-table position to try to broker the customer's shares without consent. Carta then exited secondaries "to prioritize trust". The CEO wrote "It is our customers' data, not ours" and sized the cap-table business at about $250M/yr against about $3M for secondaries.
   - https://techcrunch.com/2024/01/07/carta-the-cap-table-management-outfit-is-accused-of-unethical-tactics-by-a-customer-after-it-tries-broker-a-deal-for-a-startups-shares-without-consent/
   - https://techcrunch.com/2024/01/08/after-taking-credibility-hit-carta-announces-it-is-exiting-the-secondaries-business-we-have-decided-to-prioritize-trust/
   - https://henrysward.medium.com/should-carta-facilitate-secondary-trading-c319e0c9f080
   - https://www.axios.com/2024/01/09/carta-exits-liquidity-business-startups
2. **Cost scales with headcount and investors.** Founders churned over cost as stakeholder counts rose, and investors count as stakeholders in Carta's pricing. Switching is "a hassle", with "too much cruft". Lawyers prefer Carta. Source: https://www.businessinsider.com/carta-pulley-angellist-cap-table-management-software-comparison-2024-1
3. **Forced migration now.** Pulley is shutting down (12/8/2026). Carta keeps Pulley pricing for the first year and credits unused subscription. Pulley had raised over $50M. A former employee speculated that Pulley's competitor was the spreadsheet, and that AI now maintains spreadsheets.
   - https://techcrunch.com/2026/09/16/pulley-a-carta-rival-is-shutting-down/
   - https://www.businessinsider.com/pulley-shuts-down-carta-helps-transition-customers-2026-9
4. **Migration doesn't validate the cap table.**
   - Colonial Stock Transfer offers Pulley customers limited data access through 2027-01-31 and writes: "Changing cap table providers is an important records-management decision". https://www.accessnewswire.com/newsroom/en/banking-and-financial-services/colonial-stock-transfer-offers-cap-table-management-support-to-pulle-1228305
   - KoreInside: "Does moving platforms validate our cap table? No. A software transfer should be accompanied by a reconciliation of the cap table against executed agreements, board approvals and other source documents." https://pulleyclients.com/
5. **Diligence red flags are about evidence, not software.** NASPP's private-company cap-table diligence checklist (2026-05-21) lists:
   - missing board approval for grants;
   - no or outdated 409A;
   - SAFEs not tracked or modeled;
   - figures that don't match signed documents;
   - founder shares not properly vested or issued;
   - unauthorized issuances;
   - multiple conflicting versions.

   Its eight review areas: summary issued and FD; security-by-security; legal backing per line; board approvals; option plan and 409A strike alignment; share reconciliation (authorized vs issued; FD ties across documents); convertible modeling with interest; investor rights and preferences. https://www.naspp.com/blog/private-company-cap-table-due-diligence

## 3. The single job Cap replaces

> **Produce the reconciled cap table of record that investors, counsel and funds rely on.** This is the "cap table summary / securities ledger / pro forma" export, but every row is tied to a signed document. It is portable (JSON + CSV + PDF) and sealed with certificates of truth.

**Built artifact (one):** the **sealed Cap certificate packet** for one company at one as-of date. It contains:

- the **holder ledger**: one row per holder × security class, each row with SOURCED_FROM evidence (filename, sha256, page) or a typed Absence. Exported as JSON and CSV for spreadsheet import;
- a **reconciled issued-and-fully-diluted table**. Fully diluted is *computed* from issued shares + outstanding options + the reserved unissued pool, and never typed;
- **SAFEs and notes listed unconverted** with their extracted terms. Pro forma conversion appears only inside an owner-locked `scenario`, labelled as a scenario;
- the **preference stack** (rank, class, liquidation amount, basis), taken only from charter, SAFE and note extracts;
- **409A and board approval per grant**, each one a document hash or a typed Absence;
- the PDF rendering plus the room-kernel spec-v2 pack (4 members; `verifyPackZip`) and Mode 1 certificates (`dataset_equals`, `rule_holds`).

**Why this job, and not issuance, 409A, compliance or waterfall:**

- *It is the one artifact every reader consumes.*
  - Carta's own audit handbook lists the cap table summary and detailed table and the securities ledgers as the reports auditors want (carta.com handbook above).
  - Investors and funds pull the cap table into dashboards and fund admin (Investments Dashboard, Fund Forecasting sync above).
  - Inside TRACN, Cap feeds Update, Mark, Board and VDR (registry `submits_to`).
- *It is where the incumbents are weakest on trust.* The software holds the table, but nothing in the export proves a row matches a signed document. KoreInside and NASPP both say reconciliation against executed agreements and board approvals is a separate step.
- *It is urgent.* Pulley customers have to move their records before 12/8/2026. A packet that reconciles the exported table against the signed documents is something they need whichever vendor they land on. That is the wedge.
- *It fits the engine.* The task is deterministic arithmetic (share sums, the FD identity, SAFE and note conversion math) plus document-bound facts (hash or Absence). Mode 2 can prove it and Mode 1 can certify it. It needs no judgment call that Cap would have to fake.

**What Cap v1 does NOT replace (on purpose):**

| Not in v1 | Why | Who owns it |
|---|---|---|
| Issuing securities, e-signing, exercise processing | That changes the legal record. Cap reads the record, it doesn't write it. | Counsel or the incumbent. Cap ingests the signed output. |
| Transfer-agent or official stock-ledger service | Carta and Pulley are SEC-registered transfer agents. Cap is not, and doesn't claim to be (see RISKS.md). | Company or registered TA |
| The 409A opinion | It's a valuation opinion that needs an independent appraiser. Cap only checks freshness and strike alignment. | Appraiser |
| ASC 718, Rule 701, Form 3921 | Compliance outputs, out of scope for a focused v1 | Incumbent or accountant |
| Per-holder exit payouts | A scenario, not a fact | Registry app #32 **Waterfall** (see open decision D1) |
| Tenders and secondaries | | Registry app #75 Tender |

*Our inference:* a simple certified CSV plus PDF is enough. A founder keeps whichever system of record they like, and Cap certifies what it says.
