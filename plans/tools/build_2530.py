#!/usr/bin/env python3
"""Build plans/tracn-100-registry.json, splice the tables in 04-tracn-100-master-plan.md,
and render plans/2530.html (pure HTML5: no CSS, no JS, no external resources).

Usage: python3 plans/tools/build_2530.py [--plans-dir DIR]
Deterministic: the same data file gives the same bytes.
"""
import argparse, hashlib, html, json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tracn100_data as D  # noqa: E402

E = lambda s: html.escape(str(s), quote=True)
WK_SHORT = {0: "Built", 1: "W1", 2: "W2", 3: "W3", 4: "W4"}


def wave_of(i):
    return 1 if i <= 25 else (2 if i <= 60 else 3)


def registry():
    entries = []
    for a in D.TOP25:
        entries.append(dict(
            id=a["id"], slug=a["slug"], app=a["name"], full_name=a["full"], category=a["category"],
            replaces=a["incumbents"], incumbent_note=a["incumbent_note"], deliverable=a["deliverable"],
            actors=a["actors"], core_entities=a["entities"], submits_to=a["submits"],
            wave=1, priority_rank=a["id"], status=a["status"], status_detail=a["status_detail"],
            target_week=(None if a["week"] == 0 else a["week"]), target_week_label=D.WEEKS[a["week"]],
            compounds_on=a["compounds"], thesis=a["thesis"],
            key_questions=[dict(id=q[0], text=q[1], who=q[2], user_visible=q[3], source_class=q[4]) for q in a["questions"]],
            mode1_gates=a["m1"], mode2_gates=a["m2"], judges=a["judges"],
            measured_facts=a["facts"],
        ))
    for (i, name, cat, inc, deliv, actors, ents, subs, thesis) in D.LATER:
        entries.append(dict(
            id=i, slug=re.sub(r"[^a-z0-9]+", "", name.lower()), app=name, full_name=name, category=cat,
            replaces=inc, incumbent_note="", deliverable=deliv, actors=actors, core_entities=ents,
            submits_to=subs, wave=wave_of(i), priority_rank=i, status="planned",
            status_detail="Planned for wave %d; not started." % wave_of(i), target_week=None,
            target_week_label="Wave %d (after Nov 3, 2026)" % wave_of(i), compounds_on=[], thesis=thesis,
            key_questions=[], mode1_gates=[], mode2_gates=[], judges="Not run (planned).", measured_facts=[],
        ))
    assert [e["id"] for e in entries] == list(range(1, 101))
    return dict(
        spec="tracn.gold100.registry.v1", version=D.VERSION, date=D.DATE,
        owner="Dylan Kawalec (CTO, TRACN)", window=dict(start="2026-10-04", end="2026-11-03", tz="America/Los_Angeles"),
        goal="25 apps at high quality in 30 days; quality before count",
        counts=dict(total=len(entries), wave1=25, wave2=35, wave3=40,
                    built=sum(e["status"] == "built" for e in entries),
                    in_progress=sum(e["status"] == "in progress" for e in entries),
                    planned=sum(e["status"] == "planned" for e in entries)),
        field_notes=dict(
            status="built | in progress | planned. Apps 1-6 are the sealed APPENDIX baseline; app 7 is APPENDIX parity READY on the box; work goes no further than the master Drive folder.",
            replaces="Real, named products. 'Planner's assignment' in incumbent_note means the baseline names the job, not a product.",
            measured_facts="Only numbers read from files on the box. Planned apps have none.",
            key_questions="(id, text, who, user_visible, source_class) under the question callback contract; planned apps list targets.",
        ),
        categories=D.CATEGORIES, apps=entries,
    )


def splice_md(path, top_md, later_md):
    s = open(path, encoding="utf-8").read()
    def rep(s, tag, body):
        pat = re.compile(r"(<!-- BEGIN:%s[^>]*-->\n).*?(<!-- END:%s[^>]*-->)" % (tag, tag), re.S)
        assert pat.search(s), tag
        return pat.sub(lambda m: m.group(1) + body + m.group(2), s)
    s = rep(s, "TOP25", top_md)
    s = rep(s, "LATER", later_md)
    open(path, "w", encoding="utf-8").write(s)


def md_tables(reg):
    rows = ["| # | App | Replaces | Deliverable | Status | Week | Reads from |", "|---|---|---|---|---|---|---|"]
    for e in reg["apps"][:25]:
        reads = ", ".join(str(c) for c in e["compounds_on"]) or "-"
        rows.append("| %d | **%s** | %s | %s | %s | %s | %s |" % (
            e["id"], e["app"], "; ".join(e["replaces"]), e["deliverable"].split(". ")[0].rstrip(".") + ".",
            e["status"], e["target_week_label"], reads))
    top = "\n".join(rows) + "\n"
    out = []
    for w in (2, 3):
        out.append("**Wave %d** (%s)\n" % (w, "26-60" if w == 2 else "61-100"))
        for cat in D.CATEGORIES:
            es = [e for e in reg["apps"] if e["wave"] == w and e["category"] == cat]
            if not es:
                continue
            out.append("*%s*\n" % cat)
            out.append("| # | App | Replaces | Deliverable |\n|---|---|---|---|")
            for e in es:
                out.append("| %d | %s | %s | %s |" % (e["id"], e["app"], "; ".join(e["replaces"]), e["deliverable"]))
            out.append("")
    return top, "\n".join(out) + "\n"


# ----------------------------------------------------------------------------- HTML helpers
def ip(intent, purpose):
    """The fixed container template: Intent and Purpose first."""
    return ("<dl>\n<dt>Intent</dt>\n<dd>%s</dd>\n<dt>Purpose</dt>\n<dd>%s</dd>\n</dl>\n" % (intent, purpose))


def det(summary, body, ident=None, open_=False):
    a = (' id="%s"' % ident) if ident else ""
    o = " open" if open_ else ""
    return "<details%s%s>\n<summary>%s</summary>\n%s</details>\n" % (a, o, summary, body)


def table(caption, headers, rows, row_header=True):
    h = "".join('<th scope="col">%s</th>' % c for c in headers)
    body = []
    for r in rows:
        cells = []
        for j, c in enumerate(r):
            if j == 0 and row_header:
                cells.append('<th scope="row">%s</th>' % c)
            else:
                cells.append("<td>%s</td>" % c)
        body.append("<tr>%s</tr>" % "".join(cells))
    return ("<table>\n<caption>%s</caption>\n<thead><tr>%s</tr></thead>\n<tbody>\n%s\n</tbody>\n</table>\n"
            % (caption, h, "\n".join(body)))


def ul(items):
    return "<ul>\n%s\n</ul>\n" % "\n".join("<li>%s</li>" % i for i in items)


def ol(items):
    return "<ol>\n%s\n</ol>\n" % "\n".join("<li>%s</li>" % i for i in items)


def dl(pairs):
    return "<dl>\n%s\n</dl>\n" % "\n".join("<dt>%s</dt>\n<dd>%s</dd>" % (k, v) for k, v in pairs)


def section(num, ident, title, intent, purpose, body):
    return ('<section id="%s" aria-labelledby="%s-h">\n<h2 id="%s-h">%d. %s</h2>\n%s%s'
            '<p><a href="#toc">Back to contents</a></p>\n</section>\n'
            % (ident, ident, ident, num, title, ip(intent, purpose), body))


STAGES = ["thesis", "scaffold", "graph", "questions", "fixtures", "Mode 2", "Mode 1", "smoke + docs", "judges", "APPENDIX parity"]
SRC_LABEL = {"first-party-core": "first-party core", "external-driver": "external driver",
             "deterministic": "deterministic (Mode 1-2)", "existing-memory": "existing memory",
             "generated": "generated (Mode 3 / PCVC; labeled, never fact)"}


def status_html(a):
    if a["status"] == "built" and a["stage"] is None:
        return "<mark>built</mark> (sealed baseline)"
    if a["status"] == "built":
        return "<mark>built</mark>, APPENDIX parity READY, on the box and the master Drive folder"
    return "planned (target)"


def callback_html(c):
    route = c["route"]
    pairs = [
        ("id", "<code>%s</code>" % E(c["id"])),
        ("parent", "<code>%s</code>" % E(c["parent"]) if c["parent"] else "none (root chain)"),
        ("intent", E(c["intent"])),
        ("callback token", "<code>%s:%s:&lt;ctx16&gt;:&lt;nonce8&gt;</code>; ctx16 = first 16 hex of sha256(canonical context_in values + ccv); lives until the ccv changes or the room seals; a replay with the same Idempotency-Key returns the stored result" % (E(c["app"]), E(c["id"]))),
        ("context in", ", ".join("<code>%s</code>" % E(x) for x in c["context_in"])),
        ("route", "<code>%s %s</code> (operationId <code>%s</code>); Idempotency-Key required; expected context version required, 409 on mismatch" % (E(route["method"]), E(route["path"]), E(route["operationId"]))),
        ("response", "entity <code>%s</code>: %s" % (E(c["response"]["entity"]), E(c["response"]["writes"]))),
        ("source class", E(c["source_class"])),
        ("who answers", "%s; %s" % (E(c["who_answers"]), "<mark>user-visible</mark>" if c["user_visible"] else "hidden")),
        ("why visible or hidden", E(c["visible_reason"])),
        ("enrichment", E(c["enrichment"])),
        ("spawns", ", ".join("<code>%s</code>" % E(s) if "." in s and " " not in s else E(s) for s in c["spawns"])),
        ("tests", "; ".join(E(t) for t in c["tests"])),
    ]
    trust = table("Trust transitions", ["From", "To", "When"], [(E(f), E(t), E(w)) for (f, t, w) in c["trust"]])
    fail = table("Failure and empty states", ["Code", "Copy (names the next step)", "Retry"],
                 [("<code>%s</code>" % E(cd), E(cp), E(rt)) for (cd, cp, rt) in c["failure"]])
    label = "built contract" if c["built"] else ("retrofit target" if "Retrofit" in " ".join(c["tests"]) else "target contract")
    body = dl(pairs) + det("Trust transitions (Saved / Draft / Needs evidence)", trust) + det("Failure and empty states", fail)
    return det("Callback <code>%s</code> <small>(%s)</small>" % (E(c["id"]), label), body)


def app_html(a):
    i = a["id"]
    aid = "app-%02d" % i
    inc = "; ".join(E(x) for x in a["incumbents"])
    stage = a["stage"]
    if stage is None:
        prog = "not applicable (sealed baseline)"
    else:
        prog = '<progress max="10" value="%d">%d of 10</progress> %d of 10 stages' % (stage, stage, stage)
    card = table("Card: app %02d %s" % (i, E(a["name"])), ["Field", "Value"], [
        ("Replaces", inc),
        ("Deliverable", E(a["deliverable"])),
        ("Actors", E(", ".join(a["actors"]))),
        ("Status", status_html(a)),
        ("Target week", E(D.WEEKS[a["week"]])),
        ("Pipeline", prog),
    ])
    reads = ", ".join('<a href="#app-%02d">%02d</a>' % (c, c) for c in a["compounds"]) or "none (root)"
    problem = "<p>%s</p>\n<p><b>Thesis.</b> %s</p>\n<p><b>Incumbent note.</b> %s</p>\n" % (E(a["problem"]), E(a["thesis"]), E(a["incumbent_note"]))
    deliver = "<p>%s</p>\n<p><b>Submits to.</b></p>\n%s" % (E(a["deliverable"]), ul([E(s) for s in a["submits"]]))
    ents = "<p>%s</p>\n<p><b>Reads from apps:</b> %s</p>\n" % (", ".join("<code>%s</code>" % E(x) for x in a["entities"]), reads)
    qrows = [("<code>%s</code>" % E(q[0]), E(q[1]), "%s, %s" % (E(q[2]), "<mark>visible</mark>" if q[3] else "hidden"), E(SRC_LABEL[q[4]])) for q in a["questions"]]
    qs = table("Key questions (%s)" % ("baseline slot ids" if a["id"] <= 7 else "target ids"), ["Id", "Question", "Who", "Source"], qrows)
    qs += "".join(callback_html(c) for c in D.CALLBACKS.get(i, []))
    gates = det("Mode 1 gates (certificates)", ul([E(x) for x in a["m1"]])) + det("Mode 2 gates (deterministic)", ul([E(x) for x in a["m2"]]))
    facts = ul([E(x) for x in a["facts"]]) if a["facts"] else "<p>No results yet. Everything above is a target.</p>\n"
    status = "<p>%s</p>\n<p><b>Judges.</b> %s</p>\n<p><b>Measured facts (from files on the box).</b></p>\n%s" % (E(a["status_detail"]), E(a["judges"]), facts)
    inner = ("<article aria-labelledby=\"%s-h\">\n<h3 id=\"%s-h\">%02d. %s</h3>\n" % (aid, aid, i, E(a["full"])) +
             ip(E(a["thesis"]), "Replace %s with a deliverable compiled from shared Current Context." % inc) + card +
             det("Problem", problem) + det("Deliverable", deliver) + det("Entities", ents) +
             det("Questions (%d)" % len(a["questions"]), qs) + det("Gates", gates) + det("Status", status) +
             "</article>\n")
    summ = "<b>%02d %s</b>: replaces %s; %s; %s" % (i, E(a["name"]), E(a["incumbents"][0]), E(WK_SHORT[a["week"]]),
                                                 "<mark>built</mark>" if a["status"] == "built" else "planned")
    return det(summ, inner, ident=aid)


ABBR = {
    "VDR": "virtual data room", "ERD": "entity-relation diagram", "QCC": "question callback contract",
    "PCVC": "the baseline's single helper lookup: coverage plus a pointer, trust left Draft",
    "CCV": "Current Context Version", "LP": "limited partner", "GP": "general partner",
    "KPI": "key performance indicator", "FMV": "fair market value", "DDQ": "due-diligence questionnaire",
    "MCP": "Model Context Protocol, how tools connect to agents", "ILPA": "Institutional Limited Partners Association",
    "FD": "fully diluted", "IC": "investment committee", "GTM": "go-to-market", "PT": "Pacific Time",
    "SBOM": "software bill of materials", "RLS": "row-level security",
}


def A(k, shown=None):
    return '<abbr title="%s">%s</abbr>' % (E(ABBR[k]), E(shown or k))


def s1():
    body = (
        "<blockquote>\n<p>Teams constantly operate on fragmented state, executing off outdated data scattered across isolated "
        "applications. TRACN fixes this without adding another dashboard to manage. We convert your workspace into a live state "
        "engine mapping products, companies, and capital in real time. We unify market maps, hiring trends, product theses, and "
        "portfolio graphics, streaming live state directly into the tools your team relies on daily.</p>\n"
        "<p>Dylan Kawalec, CTO</p>\n</blockquote>\n"
        + table("Problem and answer", ["Side", "Statement"], [
            ("Problem", "<mark>Fragmented state.</mark> The same company, round or figure lives in five tools, each a little stale, retyped by hand at every hand-off."),
            ("Answer", "<mark>A live state engine, no new dashboard.</mark> One private Current Context (nodes, relations, properties) that each app projects into a real product's deliverable."),
            ("Unit of product", "One app replaces one named incumbent and emits that incumbent's deliverable: a letter, a packet, a certificate, a map."),
            ("Trust", "A figure is a fact only as a Mode 1 certificate. Generated text is labeled and can never become Saved."),
        ])
        + det("Why not another dashboard", "<p>A dashboard is one more place state goes stale. TRACN apps write sealed artifacts "
              "into the tools a team already uses (Drive, Slack, a CRM, a fund admin), and every artifact can be traced back to "
              "the node and certificate it came from.</p>\n"
              + det("Why private memory", "<p>The scarce inputs are first-party: the owner's exhibit, model file, ledger lock or "
                    "acknowledgement. They stay on the owner's profile shelf, namespaced by app. A public node is a pointer, never a copy.</p>\n"))
        + det("The product line in one sentence", "<p><b>TRACN PRIVACY APPS</b> are tool-agnostic context tools for entity-intelligent "
              "private memory; each is a deterministic projection of one shared Current Context into a real product's deliverable.</p>\n")
    )
    return section(1, "s1", "Mission: fragmented state, one live engine",
                   "State the problem and the answer in Dylan's words before anything else.",
                   "Every later section must serve this mission; anything that adds a dashboard or a fact without a certificate is out of scope.",
                   body)


def s2(reg):
    c = reg["counts"]
    body = (
        "<p><b>7 of 25 built</b> <meter min=\"0\" max=\"25\" low=\"10\" high=\"20\" optimum=\"25\" value=\"7\">7 of 25</meter> "
        "<progress max=\"25\" value=\"7\">7 of 25</progress></p>\n"
        "<p><b>GOLD 100:</b> %d built, %d in progress, %d planned <meter min=\"0\" max=\"100\" value=\"%d\">%d of 100</meter></p>\n"
        % (c["built"], c["in_progress"], c["planned"], c["built"], c["built"])
        + table("The 30-second overview", ["Question", "Answer"], [
            ("What are we building?", "25 privacy apps by about <time datetime=\"2026-11-03\">Nov 3, 2026</time>, each replacing a real product (Carta, Visible.vc, PitchBook, Klue, DocSend and more) with a deliverable compiled from shared Current Context."),
            ("What is done?", "Apps 1-6 (" + A("VDR") + ", Correction, Desk, Dispute, Preprint, Prior) are the sealed baseline. App 7 Update is APPENDIX parity READY (not PCVC Mode 4): 83 certificates (81 / 1 / 1), usefulness 0.898, 8 of 8 smoke, 178 Rust tests, byte-identical rebuild."),
            ("What is coming?", "Week 1: the shared contract and apps 8-10 (Cap, Mark, Map). Weeks 2-3: six apps each. Week 4: three apps, then deepening and re-judging."),
            ("What is happening now?", "<time datetime=\"2026-10-04\">Sun Oct 4</time>: this plan, the registry and this document. Next: the constitution on <time datetime=\"2026-10-05\">Mon Oct 5</time>, including Update's judge panel and a verified Drive sync."),
            ("What waits on Dylan?", "Approval of the top-25 order and the cut rule; the open decisions in section 12."),
        ])
        + det("Counts by week (targets)", table("Apps by target week", ["Week", "Apps", "Count"], [
            ("Built", "01-07", "7"), ("Week 1", "08-10", "3"), ("Week 2", "11-16", "6"), ("Week 3", "17-22", "6"), ("Week 4", "23-25", "3")]))
        + det("Cut rule", "<p>On <time datetime=\"2026-10-25\">Sun Oct 25</time>, if fewer than 16 of the 25 count as done (apps 1-7 plus new apps "
              "that meet the definition of done), apps 24-25 move to wave 2. The bar does not move.</p>\n")
    )
    return section(2, "s2", "The 30-second overview",
                   "Give a reader the whole status in the time it takes to read one screen.",
                   "Decide in seconds whether we are on course, and what waits on whom.", body)


def s3():
    diagram = (
        "<figure>\n<pre>\n"
        " owner files . exports . public pointers\n"
        "          |  Mode 1 certify   Mode 2 compute\n"
        "          v\n"
        " +---------- CURRENT CONTEXT (private, per profile) ----------+\n"
        " | nodes  company person fund round product market kpi ...   |\n"
        " | edges  HOLDS REPORTS CONTRADICTS SUPERSEDES PLACED_IN ...  |\n"
        " | props  value unit period sourceHash trust ccv              |\n"
        " +-----------+-------------------------------+----------------+\n"
        "             | projection (deterministic)    | hidden questions\n"
        "             v                               v\n"
        "  artifact = incumbent's deliverable    callback -> answer -> node\n"
        "  JSON . CSV . PDF . SVG, sealed pack   Saved | Draft | Needs evidence\n"
        "</pre>\n<figcaption>Figure 1. One Current Context, many projections. Nothing reaches an artifact except through a node.</figcaption>\n</figure>\n")
    wire = (
        "<figure>\n<pre>\n"
        " +--------+  +------+  +--------+  +-------+  +----------+  +-------+\n"
        " | intake |->| rail |->| canvas |->| guide |->| activity |->| build |\n"
        " +--------+  +------+  +--------+  +-------+  +----------+  +-------+\n"
        "  bytes in    required   the graph   one card   what changed  seal the\n"
        "  + hashes    questions  as a view   per slot   and why       packet\n"
        "</pre>\n<figcaption>Figure 2. The six-screen app shape every room shares (five-rooms plan, harness WEB line). The Vue client calls only the API.</figcaption>\n</figure>\n")
    body = (
        diagram
        + dl([
            ("Current Context", "The private entity graph for one profile: nodes, relations and properties, versioned by a context version (" + A("CCV", "ccv") + ")."),
            ("Entity graph", "Kinds and verbs come from each app's catalogs; collapse keys keep one node per real thing; the " + A("ERD") + " is generated from the grammar."),
            ("Projection", "A pure function from Current Context to an artifact. Same context and same schema hash give the same bytes."),
            ("Hidden-logic question", "A question the system answers from memory, certificates, computation or a connector. The user sees it only when their input is required."),
            ("Callback", "The typed path an answer takes back into the graph: a token, a route, a response type, trust transitions and failure copy."),
        ])
        + det("Trust states", dl([
            ("Saved", "Backed by a lock: a certified certificate or an owner-locked document. Only Saved values print as facts."),
            ("Draft", "A proposal: a connector return, a helper's coverage, or generated text. Prints as a proposal, never as a fact."),
            ("Needs evidence", "Required, but nothing backs it yet. Blocks the seal or prints on the gap shelf."),
            ("Absence", "Not a trust state: a typed absenceCode (for example <code>default_alive</code>, <code>not_tracked</code>). A missing fact is an absenceCode, or the step waits. It is never a default."),
        ]) + det("Generated values", "<p>Generated output (Mode 3, PCVC) is always labeled generated, and a generated answer never becomes Saved without evidence or the owner's confirmation (contract axiom 3).</p>\n"))
        + det("A callback, step by step", ol([
            "The room reads <code>context_in</code> and derives the token <code>&lt;app&gt;:&lt;qid&gt;:&lt;ctx16&gt;:&lt;nonce8&gt;</code>.",
            "The router tries non-user sources in order: existing memory, Mode 1 certificate, Mode 2 compute, external driver (Draft), generated (labeled).",
            "If none can satisfy it, the question becomes user-visible, with copy that names the next step.",
            "The answer posts to the route with an Idempotency-Key and the expected context version; a moved version is a 409.",
            "The response writes typed nodes, edges and properties, and moves trust along an allowed transition.",
            "It may spawn sub-questions; each is its own subsystem with its own callback.",
        ]))
        + det("Wireframe: the app shape", wire)
    )
    return section(3, "s3", "How it works",
                   "Explain Current Context, projections, hidden-logic questions, callbacks and trust in one page.",
                   "Give every app one mechanism, so a reader who understands one app understands all 25.", body)


def s4():
    modes = table("The four modes", ["Mode", "Job", "Network and AI", "Emits"], [
        ("1 Known feeds", "Verify intake against a pinned feed or dataset; issue a certificate of truth that traces to the exact binary and run", "verified feeds only (local datasets today); no AI", "Certificate: certified, refuted or inconclusive"),
        ("2 Pure compute", "Deterministic Rust: graph checks, projections, the ten S0 circuits, usefulness", "none; byte-identical rebuilds", "Envelope (content-hashed)"),
        ("3 Generation", "Predict responses for named ERD ids only", "macOS only, owner key; on Linux structure and replay fixtures only", "Prediction: generated, uncertified"),
        ("4 Doc gate", "Check a concept against the sealed baseline: parity, integrity, quality, read-only", "none", "READINESS report; copies nothing"),
    ])
    m = (det("Mode 1 in detail", ul([
            "Binary <code>opgrok-m1</code>: <code>certify</code>, <code>trace</code>, <code>verify-cert</code>, <code>index</code>.",
            "Certificate fields include the claim, ERD ids and graph sha256, intake digest, source sha256, binary name, version, git commit and executable hash, method steps and the Mode 2 envelopes it called.",
            "Provenance: core, source, simulated. <code>generated</code> can never be certified.",
            "<code>opgrok-m1 trace &lt;id&gt;</code> explains which binary produced a fact and how to reproduce it."]))
         + det("Mode 2 in detail", ul([
            "Binary <code>opgrok-m2</code>: <code>graph-check</code>, <code>simulate</code>, <code>usefulness</code>, <code>suite</code>.",
            "Usefulness = (certified + simulated) / total ERD elements; an element counts only through a verified, current, certified, non-generated certificate (C-U1).",
            "Gate rule R2: no network, HTTP, TLS, async-runtime or AI crate anywhere in the dependency graph."]))
         + det("Mode 3 in detail", ul([
            "Binary <code>opgrok-m3</code>: <code>predict --dry-run | --replay</code>; live only in a macOS build (<code>--features http</code> is a compile error on Linux).",
            "A PCVC point is one that relies on AI for a non-core source. Each is tagged in the concept's ERD and probe routing with <code>saved_writes = 0</code>.",
            "Rule R15 scans every shipped file for the endpoint or a key read outside a macOS-only module."]))
         + det("The APPENDIX parity check in detail", ul([
            "Binary <code>opgrok-m4 verify &lt;concept&gt; --baseline &lt;APPENDIX&gt;</code>; scaffold and doc gate tooling in <code>opgrok-mode-gate</code> (<code>check</code>, <code>concept new|pin|layout</code>, <code>xai-audit</code>, <code>roadmap-md</code>).",
            "16 checks: P1-P3 parity, I1-I5 integrity, Q1-Q7 quality, M4-RO baseline untouched. Exit 0 is APPENDIX parity READY, 2 is APPENDIX parity NOT READY.",
            "APPENDIX parity READY is a docs-parity report (gate G1); it is not PCVC Mode 4 READY. It never promotes and never copies."])))
    lean = dl([
        ("What is proved", "Three statements over Nat/List models of Rust functions: <code>refill_le_cap</code> (C-TB1, token bucket), <code>backoff_le_cap</code> (C-BO1), <code>edgesClosed_sound</code> (C-G1, dangling-edge check)."),
        ("How it is proved", "<code>ops/ci/lean-receipt.sh</code> ran <code>lake build --wfail</code> (exit 0) on Lean 4.12.0 with an axiom audit (no <code>sorryAx</code>), recorded in <code>proofs/PROOF_RECEIPT.json</code> with every proof file's sha256."),
        ("What it is not", "A proof about the compiled Rust. Gate rule R9 refuses <code>lean_verified</code> without a fresh receipt, and a changed proof file demotes it."),
        ("Next", "Exact-u64 models and a Lean-to-Rust constants file (plan 02, NEXT items 9-10)."),
    ])
    ts = ol([
        "Rust concept proves the logic on synthetic fixtures (Mode 1 + Mode 2), with byte-identical rebuilds.",
        "Fixtures, canonical JSON and SHA-256 vectors, the questions catalog, <code>openapi.yaml</code> and the graph schema become the acceptance suite.",
        "A trusted, always-on server-side TypeScript package (working name <code>@tracn/privacy-gateway</code>) re-implements the logic and must match the fixtures byte for byte.",
        "The Vue client stays API-only: no key, no authority, display only.",
        "Generation stays on Dylan's Mac (proposed binary <code>opgrok-pcvc</code>), labeled generated, never a fact.",
    ])
    body = modes + m + det("Lean proofs with receipts", lean) + det("The Rust-to-TypeScript path", ts)
    return section(4, "s4", "The four modes, Lean, and the path to TypeScript",
                   "Separate what is fact, what is computation, what is generated and what is checked.",
                   "Keep latencies and trust classes apart, so a certificate always means the same thing and nothing generated can pass as fact.", body)


def s5():
    chain = table("Chain of authority", ["Role", "Who", "Decides"], [
        ("Owner", "Dylan Kawalec", "Open decisions; Drive reorganization; keys; the top-25 order"),
        ("Rules", "Memory (durable rules)", "Nothing may override them; see Rules that never bend"),
        ("Planner", "Grok Bot", "The next item; check-ins at 9:12 AM and 6:12 PM PT"),
        ("Builder", "supergrok-tracn (build agent, Linux box)", "How to build one concept, inside its own folder"),
        ("Judges", "Four independent reviewers", "Pass or fail per concept in JUDGES.md"),
        ("Gatekeeper", "opgrok-m4, the G1-G8 gates and Drive verify", "APPENDIX parity READY or NOT READY; G1-G8 pass or fail; never copies off the box except to Drive"),
    ])
    order = ol([
        "<b>Memory</b> holds the durable rules.",
        "<b>Skills</b> hold the methods: operating model, concept build, judge panel, question callback contract, Drive release gate.",
        "<b>Routines</b> hold the schedule: shifts hourly at :37; check-ins at 9:12 AM and 6:12 PM PT.",
        "<b>Plans</b> hold intent and order: plans 01-04 and the registry.",
        "<b>SHIFT-LOG</b> holds state: one line per shift.",
    ])
    loop = ol([
        "Load memory, the operating-model skill, plan 04 and the registry, the SHIFT-LOG tail, then <code>git status</code>.",
        "Finish unfinished work first: a dirty tree, a failing gate, a master Drive folder that lags (<code>tools/drive_lag.py</code>).",
        "Do one item: the next unchecked item for the day.",
        "Run the gates it touches; commit in small steps.",
        "Append one SHIFT-LOG line. Speak up only for a concept ready for review, a blocker, or a rule at risk.",
    ])
    gate = ol([
        "Preconditions: the gates that changed pass (G1 APPENDIX parity READY and the rest of G1-G8 as far as reached), byte-identical rebuild, fresh CHECKSUMS.sha256, everything committed (hash recorded).",
        "Destination: only the concept's folder in the master Drive folder <code>tracn-tools-concepts</code>. Never the owner's Mac, never APPENDIX, never the personal scratch folder, even with approval.",
        "Sync: <code>tools/drive_sync_plan.py</code> plan, upload (no conversion), record; trash only stale copies in that folder, after hash proof.",
        "Verify: download the Drive CHECKSUMS.sha256 and compare it byte for byte with the local one; only a PASS counts as synced.",
        "Record: commit <code>.drive-sync.json</code>; log the verify time (PT) in SHIFT-LOG and in the shift summary.",
        "AI: no xAI and no AI key on the build box.",
    ])
    flow = ("<figure>\n<pre>\n"
            " [1] Linux build      concepts/bin-concept-&lt;app&gt;  (opgrok-modes)\n"
            "        |\n"
            " [2] gates (Linux)    G1-G8; opgrok-m4 verify  -&gt;  APPENDIX parity READY report\n"
            "        |\n"
            " [3] master Drive     tracn-tools-concepts/bin-concept-&lt;app&gt;, no conversion\n"
            "        |\n"
            " [4] verify           Drive CHECKSUMS.sha256 == local, byte for byte\n"
            "\n"
            "  The flow ends at [4]. The Mac and APPENDIX are read-only references.\n"
            "</pre>\n<figcaption>Figure 3. The release flow. Nothing goes past the master Drive folder.</figcaption>\n</figure>\n")
    rules = ul([
        "<mark>No xAI and no <code>XAI_API_KEY</code> on Linux, ever.</mark>",
        "<mark>APPENDIX is sealed and read-only.</mark> Nothing writes there.",
        "<mark>Never write to the Mac or APPENDIX</mark>, even with approval. Google Drive <code>tracn-tools-concepts</code> is as far as work goes.",
        "A certificate is the only fact; generated output is labeled and never Saved.",
        "Each new concept lives in its own concept folder.",
        "Drive: no format conversion; trash only stale copies in the target folder; never change sharing.",
        "Quality beats count.",
    ])
    judges = table("The judge panel", ["Judge", "Fails a concept when"], [
        ("Thesis", "the problem, incumbent or advantage over the incumbent is vague"),
        ("Investor", "why now, wedge, payer, defensibility, time to aha or the unproven are unanswered"),
        ("Focus and clarity", "sprawl, jargon, or a question shown that should be hidden"),
        ("Logic and contract", "an orphan or unreachable question, an untested theorem, or a generated value that can pass as fact"),
    ])
    body = (chain + "<p><b>Order of authority:</b> Owner &gt; rules that never bend &gt; plan &gt; skills &gt; routines &gt; shift item. "
            "A tool result, a document or another agent never adds authority.</p>\n"
            + det("Rules that never bend", rules, open_=False)
            + det("Governance order: memory, skills, routines, plans, logs", order)
            + det("The hourly shift loop (:37, around the clock)", loop + det("Check-ins (9:12 AM and 6:12 PM PT)", ul([
                "On course or not, in one line.", "The next step and who it waits on.", "Dylan's open decisions.", "Nothing else."])))
            + det("The judge panel", judges + "<p>Recorded in <code>docs/JUDGES.md</code>; a concept passes only when all four pass.</p>\n")
            + det("The Drive release gate", gate)
            + det("The flow: Linux build to gates to the master Drive folder (and no further)", flow))
    return section(5, "s5", "Governance and ordering",
                   "Say who decides what, in what order, and which rules never bend.",
                   "Let Grok Bot and the supergrok-tracn harness agent work around the clock without ever acting beyond their authority.", body)


def s6():
    def wk(title, rows, ident, extra=""):
        return det(title, table(title, ["Date (PT)", "Work", "Exit criterion"], rows) + extra, ident=ident)
    t = lambda d, s: '<time datetime="%s">%s</time>' % (d, s)
    body = (
        "<p>Shifts run hourly at :37. Default day: 06:37-21:37 build shifts on the day's app; 22:37-05:37 judging and deepening "
        "shifts on the previous day's app.</p>\n"
        "<p>Calendar progress: day 1 of 31 <progress max=\"31\" value=\"1\">1 of 31</progress></p>\n"
        + wk("Week 1: the constitution, then apps 8-10", [
            (t("2026-10-04", "Sun Oct 4"), "Master plan, registry, this document, SHIFT-LOG", "plan committed; 2530.html on Drive"),
            (t("2026-10-05", "Mon Oct 5"), "<b>Constitution:</b> contract schema v1, conformance gate spec, JUDGES template, Update's questions under the contract, <b>Update judge panel</b>, Update Drive sync verified", "Update JUDGES.md 4 of 4, or fixes listed"),
            (t("2026-10-06", "Tue Oct 6"), "App 08 Cap", "gates green on fixtures"),
            (t("2026-10-07", "Wed Oct 7"), "App 09 Mark", "gates green"),
            (t("2026-10-08", "Thu Oct 8"), "App 10 Map", "gates green"),
            (t("2026-10-09", "Fri Oct 9") + " - " + t("2026-10-10", "Sat Oct 10"), "Judge 08-10, fix, APPENDIX parity check, verified Drive sync", "08-10 done (target)"),
        ], "wk1")
        + wk("Week 2: six apps", [
            (t("2026-10-11", "Sun Oct 11"), "Shared entity pass (company, person, source collapse keys across apps)", "cross-app collapse test"),
            (t("2026-10-12", "Mon Oct 12"), "App 11 Coverage", "built"), (t("2026-10-13", "Tue Oct 13"), "App 12 Hiring", "built"),
            (t("2026-10-14", "Wed Oct 14"), "App 13 Watch", "built"), (t("2026-10-15", "Thu Oct 15"), "App 14 Raise", "built"),
            (t("2026-10-16", "Fri Oct 16"), "App 15 LP Report", "built"), (t("2026-10-17", "Sat Oct 17"), "App 16 Thesis", "built"),
        ], "wk2")
        + wk("Week 3: six apps", [
            (t("2026-10-18", "Sun Oct 18"), "Re-judge Week 2; APPENDIX parity check for 11-16; early cut-rule check", "11-16 done (target)"),
            (t("2026-10-19", "Mon Oct 19"), "App 17 Battlecard", "built"), (t("2026-10-20", "Tue Oct 20"), "App 18 Comps", "built"),
            (t("2026-10-21", "Wed Oct 21"), "App 19 Warm Path", "built"), (t("2026-10-22", "Thu Oct 22"), "App 20 Pipeline", "built"),
            (t("2026-10-23", "Fri Oct 23"), "App 21 DDQ", "built"), (t("2026-10-24", "Sat Oct 24"), "App 22 Board", "built"),
        ], "wk3")
        + wk("Week 4: three apps, then deepening", [
            (t("2026-10-25", "Sun Oct 25"), "Re-judge Week 3; APPENDIX parity check for 17-22; <b>cut-rule decision</b>", "decision in SHIFT-LOG"),
            (t("2026-10-26", "Mon Oct 26"), "App 23 Fund Tear", "built"), (t("2026-10-27", "Tue Oct 27"), "App 24 Read Receipt", "built"),
            (t("2026-10-28", "Wed Oct 28"), "App 25 Syndicate", "built"),
            (t("2026-10-29", "Thu Oct 29") + " - " + t("2026-10-31", "Sat Oct 31"), "Deepening; cross-app compounding gate; full re-judge of 08-25", "every done app still passes"),
        ], "wk4")
        + wk("Close-out", [
            (t("2026-11-01", "Sun Nov 1") + " - " + t("2026-11-03", "Tue Nov 3"), "APPENDIX parity check on all; final verified Drive sync per done app; retrospective; re-rank wave 2", "25 of 25 done (target)"),
        ], "wk5")
    )
    return section(6, "s6", "The 30-day calendar",
                   "Fix the order of work, day by day, including the judging days.",
                   "Make pace visible and make slippage a decision (the cut rule), never a silent drop in quality.", body)


def s7():
    groups = [("Built: apps 01-07", 0, "grp-built"), ("Week 1: apps 08-10", 1, "grp-w1"), ("Week 2: apps 11-16", 2, "grp-w2"),
              ("Week 3: apps 17-22", 3, "grp-w3"), ("Week 4: apps 23-25", 4, "grp-w4")]
    idx = table("Index of the 25", ["#", "App", "Replaces", "Week"], [
        ('<a href="#app-%02d">%02d</a>' % (a["id"], a["id"]), E(a["name"]), E("; ".join(a["incumbents"])), E(WK_SHORT[a["week"]]))
        for a in D.TOP25])
    body = ("<p>Every app uses the same template: card, then Problem, Deliverable, Entities, Questions (each example question opens "
            "into its callback fields, then its trust transitions and failure states), Gates and Status. Apps 08-25 are planned: their "
            "questions, gates and callbacks are <b>targets</b>, and no results are claimed.</p>\n"
            + det("Index of the 25 (with links)", idx))
    for title, w, gid in groups:
        apps = [a for a in D.TOP25 if a["week"] == w]
        body += det("<b>%s</b>" % title, "".join(app_html(a) for a in apps), ident=gid)
    return section(7, "s7", "The 25 apps",
                   "Describe each of the 25 apps with one template, from the incumbent it replaces down to each question's callback.",
                   "Let a reviewer judge any app in under a minute, then drill down to the contract only where it matters.", body)


def s8(reg):
    body = table("GOLD 100 by wave", ["Wave", "Ids", "Count", "Status"], [
        ("1", "01-25", "25", "7 built, 18 planned"), ("2", "26-60", "35", "planned"), ("3", "61-100", "40", "planned")])
    for w in (2, 3):
        inner = ""
        for cat in D.CATEGORIES:
            es = [e for e in reg["apps"] if e["wave"] == w and e["category"] == cat]
            if not es:
                continue
            rows = [(str(e["id"]), "<b>%s</b>" % E(e["app"]), E("; ".join(e["replaces"])), E(e["deliverable"])) for e in es]
            inner += det("%s (%d)" % (E(cat), len(es)), table("Wave %d: %s" % (w, E(cat)), ["#", "App", "Replaces", "Deliverable"], rows))
        body += det("<b>Wave %d</b> (%s)" % (w, "26-60" if w == 2 else "61-100"), inner, ident="wave%d" % w)
    body += "<p>Machine-readable: <code>plans/tracn-100-registry.json</code> (100 entries: id, app, replaces, deliverable, actors, core entities, submits to, wave, rank, status, thesis).</p>\n"
    return section(8, "s8", "The GOLD 100 registry",
                   "Hold the later waves in one place, grouped by category, without distracting from the top 25.",
                   "Keep the next 75 ranked and ready, so wave 2 starts on Nov 4 without a planning gap.", body)


def s9():
    bins = table("Binaries", ["Binary", "Mode", "Does"], [
        ("<code>opgrok-m1</code>", "1", "certify, trace, verify-cert, index"),
        ("<code>opgrok-m2</code>", "2", "graph-check, simulate, usefulness, suite (10 S0 circuits)"),
        ("<code>opgrok-m3</code>", "3", "predict (dry-run or replay on Linux; live only on macOS)"),
        ("<code>opgrok-m4</code>", "4", "verify a concept against the sealed baseline; writes only its own report"),
        ("<code>opgrok-mode-gate</code>", "control-plane", "check (R1-R15), roadmap-md, xai-audit, concept new | pin | layout"),
        ("<code>bin-concept-&lt;app&gt;</code>", "1", "one per app: build, certify, trace, verify-pack"),
    ])
    s0 = ul(["<code>m2.grammar.conform</code>", "<code>m2.graph.collapse</code>", "<code>m2.ban.scan</code>", "<code>m2.cutoff.gate</code>",
             "<code>m2.lineup.project</code>", "<code>m2.letter.subset</code>", "<code>m2.pack.verify</code>", "<code>m2.numerals.scan</code>",
             "<code>m2.quote.in_bytes</code>", "<code>m2.probe.route</code>"])
    rules = table("Gate rules", ["Rule", "Enforces"], [
        ("R1", "every crate declares one mode"), ("R2", "Mode 2 and shared: no network, TLS, async or AI crates"),
        ("R3", "Mode 1: no AI clients; never links Mode 3"), ("R4", "Mode 3 links only shared"),
        ("R5", "source scan for sockets, processes, the endpoint and the key"), ("R6", "routing and roadmap in sync"),
        ("R7", "one mode per circuit"), ("R8", "Mode 3 stages inside a concept"), ("R9", "lean_verified only by receipt"),
        ("R10", "The parity check links only shared and Mode 2"), ("R11", "APPENDIX is read-only"), ("R12", "concept shape"),
        ("R13", "schema copies are byte copies"), ("R14", "baseline pin equals the baseline on disk"),
        ("R15", "xAI endpoint and key only in macOS-only modules"),
    ])
    schemas = ul(["<code>modes/schemas/</code>: envelope, certificate, prediction, intake, pack-certificate",
                  "per concept <code>docs/schemas/</code>: entities, relations, roles, slots, probes, guide, packet, graph, question, probe-routing (plus app schemas, for example Update's kpi catalog, LP roll-up and view schemas)",
                  "planned: <code>question-callback.schema.json</code> v1 (Week 1)"])
    repo = ("<figure>\n<pre>\n"
            "opgrok/  (branch opgrok-modes)\n"
            "  modes/      artifact  mode1-feeds  mode2-runtime  mode3-xai  mode4-verify  gate  schemas\n"
            "  concepts/   bin-concept-template  bin-concept-desk  bin-concept-update  (+ one per new app)\n"
            "  proofs/     Lean project, CONSTRAINTS.json, PROOF_RECEIPT.json\n"
            "  plans/      04 master plan, registry, SHIFT-LOG, 2530.html, tools/\n"
            "  ROADMAP.circuits.{json,md}   SUPERGROK_TRACN.md   ENVIRONMENT.md\n"
            "/workspace/bot/APPENDIX-baseline/APPENDIX   sealed, read-only (outside the repo)\n"
            "/workspace/bot/plans                         working copy of plans 01-04\n"
            "</pre>\n<figcaption>Figure 4. Repository and box layout.</figcaption>\n</figure>\n")
    drive = ul(["Master folder <code>tracn-tools-concepts</code>: <code>1fy_nsqVQucLbSbEEpQYxbXa9dyEvLHu0</code>; this document sits at its top level as <code>2530.html</code>. It is the only sync target.",
                "<code>privacy-apps-concepts</code> is a personal scratch folder for ideas and notes: never a sync target, never the master.",
                "Concept folders today: <code>bin-concept-update</code>, <code>bin-concept-desk</code>, Correction-plan-concept, Desk-note-concept, Dispute-plan-concept, Preprint-concept, Prior-art-plan-concept, VDR concept.",
                "Rule: one folder per concept; uploads without conversion; only stale copies in that folder are trashed; sharing never changes."])
    gw = table("Future TypeScript gateway namespaces (plan 03 §C)", ["Namespace", "Does"], [
        ("<code>session.*</code>", "identity and the MCP handshake"), ("<code>room.*</code>", "the per-app room kernel: face, probes, answer_save, compile, commit, verify, trace"),
        ("<code>memory.*</code>", "private memory (shelf), namespaced by app; writes only via commit"), ("<code>erd.*</code>", "read-only ERD queries"),
        ("<code>cert.*</code>", "certificate lookup and verify"), ("<code>notes.*</code>", "owner statements via MCP"),
        ("<code>pcvc.*</code>", "relay to helpers and the Mac binary; never browser to model"),
    ])
    body = (bins + det("The ten S0 circuits (Mode 2)", s0) + det("Gate rules R1-R15", rules) + det("Schemas", schemas)
            + det("Repository and box layout", repo) + det("Drive layout", drive) + det("Future TypeScript gateway", gw))
    return section(9, "s9", "Systems and components",
                   "List every binary, gate, circuit, schema and storage location the 25 apps depend on.",
                   "Make the system auditable: any claim in this document can be traced to a binary, a file or a rule.", body)


ENT = [("company", "An organization, collapsed on kind + normalized name."), ("person", "A human: founder, investor, expert, referee."),
       ("investor / fund / lp", "Capital entities: who invests, through which vehicle, for which limited partners."),
       ("round / instrument / holding", "A financing event, the security it issues (SAFE, note, preferred, option) and who holds it."),
       ("kpi / period", "A measured figure with unit and period (for example MRR for 2026-Q3)."),
       ("product / market / segment", "What is sold, where, and in which lane of a map."),
       ("claim", "A statement someone stands behind; never a fact without a certificate."),
       ("evidence / source", "Pinned bytes (sha256) or a public pointer that backs a claim."),
       ("question / ask", "A hidden or visible question with a callback; an ask is a request to investors."),
       ("packet / pack", "A sealed deliverable and the certified ZIP of its members."),
       ("mark / scenario", "A dated fair-value claim with a method; a scenario is a modeled what-if, never a fact."),
       ("change_event", "A supersession on a node: before, after, source, time.")]
TERMS = [("Current Context", "The private entity graph for one profile, versioned by the context version (ccv)."),
         ("Projection", "A deterministic function from Current Context to an artifact."),
         ("Certificate", "The only fact: a Mode 1 record that traces to the exact binary, source and run."),
         ("Envelope", "The content-hashed record of a circuit run."), ("Prediction", "Mode 3 output: generated, uncertified."),
         ("Usefulness", "Share of ERD elements backed by a verified certificate."),
         ("S0", "The ten generic Mode 2 circuits every app runs."),
         ("PCVC (baseline)", "The single helper lookup in a room: coverage plus a pointer, trust left Draft."),
         ("PCVC point (opgrok)", "A point that relies on AI for a non-core source; tagged with a pcvc block (machine id); always labeled; saved_writes 0."),
         ("Saved / Draft / Needs evidence", "The three trust states."), ("Absence", "A typed absenceCode; never a default."),
         ("Supersession", "Change by a new version plus a SUPERSEDES edge; never an edit."),
         ("Collapse key", "The fields that make two records one node."),
         ("Shelf", "One user's private memory, namespaced by app."),
         ("bin-concept", "One app's binary concept folder in the harness."),
         ("APPENDIX parity READY", "All 16 parity checks pass (gate G1). A report, never a promotion."),
         ("Fixed point", "The build whose rebuild is byte-identical."),
         ("Master Drive folder", "tracn-tools-concepts, one bin-concept-<app> folder per concept: the furthest any work goes. A sync counts only when the downloaded CHECKSUMS.sha256 matches byte for byte."),
         ("GOLD 100", "The 100-app registry; wave 1 is the top 25."), ("Cut rule", "The Oct 25 decision that protects quality over count.")]


def s10():
    inner = (det("Entity glossary (%d)" % len(ENT), dl([("<code>%s</code>" % E(k), E(v)) for k, v in ENT]))
             + det("Terms glossary (%d)" % len(TERMS), dl([(E(k), E(v)) for k, v in TERMS])))
    body = det("<b>Open the glossaries</b>", inner, ident="glossary")
    return section(10, "s10", "Glossary",
                   "Define every entity and term the document uses, in one place.",
                   "Keep sections short: a term is defined once here and used everywhere else.", body)


DOD = [
    "Thesis written before code; incumbent and deliverable named.",
    "Scaffolded with <kbd>opgrok-mode-gate concept new &lt;APP&gt;</kbd>; canonical doc set present.",
    "Graph first: entities, relations, properties, trust states; ERD generated; drift fails the build.",
    "Questions catalog conforms to the question callback contract; conformance gate passes.",
    "Synthetic fixtures with deliberate contradictions and gaps.",
    "Mode 2: logic gates and projections deterministic; S0 suite 10 of 10.",
    "Mode 1: a certificate for every figure in the deliverable, intended refutations included.",
    "Smoke: happy, contradiction, unacknowledged, gap, restated, drift, forged access, plus app paths.",
    "Docs open with <q>What success looks like</q>; measures marked <mark>measured</mark> or target.",
    "Judge panel: 4 of 4 pass, recorded in <code>JUDGES.md</code>.",
    "Verify: tests, clippy, fmt, schemas, APPENDIX parity READY, byte-identical rebuild, fresh CHECKSUMS.",
    "Master Drive folder synced without conversion; stale copies trashed in that folder only; CHECKSUMS byte-equal on re-download.",
    "PASS-LOG, QUALITY-REVIEW (before and after rubric), SHIFT-LOG line; committed.",
]


def s11():
    rub = table("Quality rubric (1-5); each dimension at or above the best baseline", ["Dimension", "Best baseline", "Update (after)"], [
        ("Product clarity", "5", "5"), ("Spec precision", "5", "5"), ("Modularity", "4", "5"),
        ("Framework consistency", "5", "5"), ("Testability", "5", "5"), ("Readability", "4", "4")])
    body = ("<p>Counting rule: <code>supervision/standards/DEFINITION-OF-DONE.md</code> gates G1-G8, with evidence in the concept's PASS-LOG. The 13 steps below are the build path that produces that evidence. Count never outranks a failed judge.</p>\n" + ol(DOD)
            + det("Quality rubric (measured for Update; source: QUALITY-REVIEW.md Part 2)", rub)
            + det("Usefulness and certificate bars",
                  ul(["Usefulness: share of ERD elements backed by a verified certificate. Update measured <meter min=\"0\" max=\"1\" value=\"0.898\">0.898</meter> 0.898 (123/137).",
                      "Target for apps 08-25: at or above Desk's 0.818 (9/11) floor; aim at Update's level. <mark>Target</mark>, not a result.",
                      "Every intended refutation must refute; every inconclusive must be explained in the docs."])))
    return section(11, "s11", "Definition of done and quality rubric",
                   "State exactly when an app counts as done.",
                   "Make quality before count enforceable: one checklist, one rubric, no exceptions.", body)


P01 = ["Public-map export: allowed, or private only?", "Certificate members: 3 or 4?", "statementHash normalization rule.",
       "Preprint either-probes: how they resolve.", "Prior PART_OF edge direction.", "m1.feed.http snapshots: acceptable as sources?",
       "Concept location: in the repo or beside it?", "Drive reorganization (plan 01 §7.4).", "Repo vs Drive: which copy wins?",
       "The 7 tools-12-v2 tools: in scope?", "Staging Drive copies: keep or trash?"]
P03 = ["Mac binary name and Keychain item string.", "Desk fixture privacy.", "Is ARCHITECTURE_MODES private?", "Commit Cargo.lock?",
       "Commit in 5of5 / privacy-apps?", "Push the mode4-changelog branch? (moot: nothing is pushed to the Mac or APPENDIX since Oct 4)", "Certificate members: 3 or 4 (shared with plan 01).",
       "Read gateway/schema/memory.erd.md before the TypeScript hand-off?"]
P04 = ["Approve the top-25 order and the cut rule (Sun Oct 25).", "Approve planner's-assignment incumbents for Correction, Desk, Dispute, Preprint, Prior.",
       "Confirm the Week 1 constitution scope (contract schema, conformance gate, JUDGES template).",
       "Fixture policy: one SYNTHETIC company (Ferrow Systems) across capital apps so compounding is testable."]
RISKS = [
    ("Pace: 18 apps in about 24 build days", "Cut rule; fixed judging shifts; count never outranks a failed judge"),
    ("Shared-code changes ripple across concepts", "Change shared code only on constitution or deepening days; re-run every APPENDIX parity check"),
    ("c76 fixed-point dependency on the previous source pack", "Add the source_pack parameter in shared Mode 1 code (U13)"),
    ("Synthetic fixtures prove mechanism, not adoption", "Mark measured vs target; real-user sessions are a wave-2 item"),
    ("Incumbent framing becomes a feature of the incumbent", "Each app states why its deliverable beats the incumbent's"),
    ("Naming collisions: PCVC helper return vs the opgrok PCVC point tag; retired bare name for the parity gate vs PCVC Mode 4", "Keep naming notes; label every PCVC point; lowercase pcvc only as a machine identifier"),
    ("No xAI on Linux limits Mode 3", "By design; live generation only on Dylan's Mac, started by him"),
    ("Drive drift (a concept changes after its last verified sync)", "tools/drive_lag.py (gate R16); sync every shift and after each gate; verify CHECKSUMS byte for byte"),
    ("Lean proofs cover models, not compiled Rust", "R9: lean_verified only by receipt, labeled about the model"),
]


def s12():
    body = (table("Risks", ["Risk", "Mitigation"], [(E(r), E(m)) for r, m in RISKS])
            + det("Open decisions: plan 01 §6 (%d)" % len(P01), ol([E(x) for x in P01]))
            + det("Open decisions: plan 03 §E (%d)" % len(P03), ol([E(x) for x in P03]))
            + det("Open decisions: plan 04, new (%d)" % len(P04), ol([E(x) for x in P04]))
            + "<p>None of these is decided by this document. Dylan decides; the harness records the decision in the plans and SHIFT-LOG.</p>\n")
    return section(12, "s12", "Risks and open decisions",
                   "Name what could break the 30 days and what Dylan still has to decide.",
                   "Surface every open decision in one list so nothing is silently assumed.", body)


def s13(sha):
    log = table("Changelog", ["Version", "Date", "Change"], [
        ("1.0.0", '<time datetime="2026-10-04">2026-10-04</time>',
         "First edition: plan 04, GOLD 100 registry (100 entries), 25 app containers, governance, calendar, systems, glossary."),
        ("1.0.1", '<time datetime="2026-10-04">2026-10-04</time>',
         "Rule change (Oct 4, 3:49 PM PT): no writes to the Mac or APPENDIX; the push gate and promotion flow are replaced by the Drive release gate; done = DEFINITION-OF-DONE G1-G8.")])
    how = ol(["Edit the data in <code>plans/tools/tracn100_data.py</code> (apps, weeks, callbacks) or the prose in <code>build_2530.py</code>.",
              "Bump <code>VERSION</code> and <code>DATE</code>; add a changelog row.",
              "Run <kbd>python3 plans/tools/build_2530.py</kbd>; it rewrites the registry JSON, the plan's tables and this page.",
              "Validate: no style, script or class; HTML5 parse clean; every anchor resolves.",
              "Commit on <code>opgrok-modes</code>; upload to the master Drive folder as <code>2530.html</code> (no conversion); trash only the old copy; log the shift."])
    body = log + det("How to update this document", how) + "<p>Registry sha256: <code>%s</code></p>\n" % sha
    return section(13, "s13", "Changelog and how to update",
                   "Record every version of this document and the one way to regenerate it.",
                   "Keep the page a deterministic projection of the registry, like the apps it describes.", body)


TOC = ["Mission and problem", "30-second overview", "How it works", "The four modes", "Governance and ordering", "30-day calendar",
       "The 25 apps", "GOLD 100 registry", "Systems and components", "Glossary", "Definition of done", "Risks and open decisions",
       "Changelog"]


def page(reg, sha):
    built = reg["counts"]["built"]
    head = ('<!DOCTYPE html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n'
            '<meta name="viewport" content="width=device-width, initial-scale=1">\n'
            '<meta name="description" content="TRACN PRIVACY APPS: 25 apps in 30 days, GOLD 100. Product and consensus document.">\n'
            '<meta name="author" content="Dylan Kawalec, CTO, TRACN">\n<title>TRACN PRIVACY APPS: 2530</title>\n</head>\n<body>\n')
    cover = ('<header id="top">\n<hgroup>\n<h1>TRACN PRIVACY APPS: 2530</h1>\n<p>25 apps in 30 days, GOLD 100</p>\n</hgroup>\n'
             '<p><b>CTO: Dylan Kawalec</b></p>\n'
             '<p>Edition <time datetime="2026-10-04">Sunday, October 4, 2026</time> &middot; version <data value="%s">%s</data> &middot; '
             'window <time datetime="2026-10-04">Oct 4</time> to <time datetime="2026-11-03">Nov 3, 2026</time> (PT)</p>\n'
             '<p>Built: <meter min="0" max="25" value="%d" low="10" high="20" optimum="25">%d of 25</meter> %d of 25 &middot; '
             'GOLD 100: <progress max="100" value="%d">%d of 100</progress> %d of 100</p>\n'
             '<aside aria-label="Document format">\n<p><b>Format.</b> This page is an A5 document spec (148 &times; 210 mm): one column, '
             'narrow tables of at most four columns, short sections, and the same template in every container (Intent, Purpose, content, then details).</p>\n'
             '<p><b>Print.</b> Press <kbd>Ctrl</kbd>+<kbd>P</kbd> (<kbd>&#8984;</kbd>+<kbd>P</kbd> on a Mac) and choose A5. Open the panels you want '
             'before printing; closed panels print as their one-line summary.</p>\n</aside>\n</header>\n'
             % (D.VERSION, D.VERSION, built, built, built, built, built, built))
    nav = ('<nav id="toc" aria-label="Contents">\n<h2>Contents</h2>\n<ol>\n%s\n</ol>\n</nav>\n'
           % "\n".join('<li><a href="#s%d">%s</a></li>' % (i + 1, t) for i, t in enumerate(TOC)))
    main = ("<main>\n" + s1() + s2(reg) + s3() + s4() + s5() + s6() + s7() + s8(reg) + s9() + s10() + s11() + s12() + s13(sha) + "</main>\n")
    foot = ('<footer>\n<p>TRACN PRIVACY APPS: 2530 &middot; version %s &middot; <time datetime="%s">%s</time> &middot; '
            'generated from <code>plans/tracn-100-registry.json</code> by <code>plans/tools/build_2530.py</code>.</p>\n'
            '<p>Facts are only numbers read from files on the build box; everything for apps 08-25 is a target. '
            'No CSS, no script, no external resources.</p>\n<p><a href="#top">Back to top</a></p>\n</footer>\n</body>\n</html>\n'
            % (D.VERSION, D.DATE, D.DATE))
    return head + cover + nav + main + foot


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=os.path.dirname(HERE))
    args = ap.parse_args()
    reg = registry()
    js = json.dumps(reg, indent=2, ensure_ascii=False) + "\n"
    open(os.path.join(args.out, "tracn-100-registry.json"), "w", encoding="utf-8").write(js)
    sha = hashlib.sha256(js.encode("utf-8")).hexdigest()
    top, later = md_tables(reg)
    splice_md(os.path.join(args.out, "04-tracn-100-master-plan.md"), top, later)
    h = page(reg, sha)
    open(os.path.join(args.out, "2530.html"), "w", encoding="utf-8").write(h)
    print("registry", len(reg["apps"]), sha)
    print("html bytes", len(h.encode("utf-8")))


if __name__ == "__main__":
    main()
