# tools/_source/room-kernel: pinned read-only copies

| File | From | Commit | sha256 | Copied |
|---|---|---|---|---|
| `interfaces.ts` | `tracn-private-apps/packages/room-kernel/src/interfaces.ts` on Dylan's Mac (read only, CopyToBox; nothing was written to the Mac) | `3863cca97e0f63d8090e488737d9639eb17693fd` (2026-10-01 05:37 PT) | `297692143adcc49ce66ba19b224b17edf9108fbfb8ce73c0ceafa6e33e05f4cb` | 2026-10-04 PT |

Why: `/workspace/bot/APPENDIX-baseline` holds only the six apps' `docs/` trees, not
`packages/room-kernel/src`, so the route table has no box copy. `opgrok-mode-gate concept new`
reads `interfaceTable(slug)` from this file (lines 33-64) to diff a concept's OpenAPI.

Other anchors read on the same commit (read only, line numbers as of 3863cca):
- `packages/room-kernel/src/app.ts` (sha256 `499bfb35…a8e03d`): `createRoomApp` :247, `onRoute` hook :281, `POST /api/${rules.slug}/rooms/:id/answer` :423, `POST /api/${rules.slug}/rooms/:id/enrich` :616 (body with `all|slotIds|questions|probes` -> 400 at :619-621; `expectedCcv` not a number or not equal -> 409 at :623). No `Idempotency-Key` handling and no 428 appear in app.ts.
- `packages/room-kernel/src/pack.ts`: `sealCertificate` :501, `verifyPackZip` :609, `verifyMembers` :621.
- `packages/room-kernel/src/market-maps.ts` (sha256 `04c701d8…5f4cb`): `MapNeed`/`requires` :24; the per-app helpers name only tracn.vdr, correction, desk, dispute, preprint, prior.
- `gateway/src/memory.ts` (sha256 `6bcb3e42…b37`): `shelfBans` :117-124, default `['WRITE_PUBLIC']` in `assertShelf` :127.
- `gateway/src/catalog.ts` (sha256 `772d9894…8225`): `apps: PrivacyApp[]` :49 (vdr + roomApp(correction|desk|dispute|preprint|prior)).
- `packages/room-shell/RoomWorkspace.vue` (sha256 `b1280a2e…a19afa63`).

Note on the count: `interfaceTable` returns **29 rows in total**: 27 under `/api/<slug>` plus
`GET /health` and `POST /mcp`. DEFINITION-OF-DONE G6 words it as "29 routes + /health + /mcp";
the table itself has 29 including those two.
