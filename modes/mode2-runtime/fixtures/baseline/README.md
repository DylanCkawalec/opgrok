# Baseline fixture overlays (read-only conformance inputs)

The six APPENDIX apps are **conformance fixtures** for the S0 circuits, not port targets.
Their catalogs are read in place, read-only. A few bans exist in the baseline only as prose,
so they cannot be read mechanically; each overlay here restates one of those prose rules in
the `bans.json` shape that a new app's definition carries, and `cite` names the exact
baseline field it comes from (assumption A-BANS in `docs/S0_FOUNDATION.md`). Nothing here
is ever written into `APPENDIX/`.

| overlay | prose source |
|---|---|
| `desk.bans.json` | `desk/docs/schemas/graph.schema.json#originRule`, `relations.catalog.csv#AVERAGE` |
| `dispute.bans.json` | `dispute/docs/schemas/graph.schema.json#originRule`, `relations.catalog.csv#AVERAGE` |
| `preprint.bans.json` | plan 01 §1.6 D-12 (author declarations are owner-only by policy) |
| `prior.bans.json` | `prior/docs/schemas/graph.schema.json#novelRule` |

correction and vdr need no overlay: every correction ban is structured
(`forbiddenRelations`), and vdr states no ban fields.
