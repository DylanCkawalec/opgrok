# Make a game with MCP only

This is the call sequence for a small playable game, from a template to a browser build. Every step is a tool call. You never name a path on the server.

Before you start: connect ([connect.md](connect.md)) and learn to search ([discover-tools.md](discover-tools.md)). The names below are names `tools/list` returns to a standard token. If a name isn't in your list, search for the step.

## How changes work in a game

A game project changes by proposal. Your agent proposes a change (a scene, an entity, a file). Nothing in the project changes until the account holder presses **Keep** in the app. A proposal answers `confirm_required`. That is the normal answer, not a failure: show the card to the person and wait. Use **Let go** to drop it.

Read steps are free and change nothing. Builds and playtests are free local jobs.

## The sequence

| # | Step | Call | Check |
|---|---|---|---|
| 1 | Start from a template | `gateway.search` for `create a game project from a template`, then `gateway.describe` on the one you choose. Call it with a 2d template and a name. | The answer has a project id. Other templates are listed on the card. |
| 2 | Look at it | `gateway.search` for `project tree`, then `gateway.describe` on the one you choose. Call it with the project id. | Scenes, entities, scripts, assets. A blank project is empty. |
| 3 | Learn the stages | `gateway.search` for `game skill tree`, then `gateway.describe` on the one you choose, and call it. | The 20 stages of making a game, in any order, never forced. |
| 4 | Propose the first scene | `gateway.search` for `propose a project change`, then `gateway.describe` on the one you choose. Call it with the project id and a propose action. | `confirm_required` with a card. The person presses Keep. |
| 5 | Check the proposal landed | `gateway.search` for `project tree`, then `gateway.describe` on the one you choose. Call it with the project id. | The scene is there after Keep. |
| 6 | Aim the camera | `gateway.search` for `set camera` and `orbit camera`, then `gateway.describe` on each one you choose, and call them. | The view moves. This is presentation only. |
| 7 | Playtest | `gateway.search` for `start playtest`, then `gateway.describe` on the one you choose. Call it with the project id and seeds. | The call returns a `run_id`. |
| 8 | Poll the playtest | `gateway.search` for `playtest status`, then `gateway.describe` on the one you choose. Call it with the project id and the run id. | State moves to `report_ready`. Read the verdict and the tile statuses. |
| 9 | Check export readiness | `gateway.search` for `export status`, then `gateway.describe` on the one you choose. Call it with the project id. | Size against the cap, licence gate, blockers. |
| 10 | Build for the browser | `gateway.search` for `build project`, then `gateway.describe` on the one you choose. Call it with the project id. | The call returns a `job_id`. |
| 11 | Poll the build | `gateway.search` for `build status`, then `gateway.describe` on the one you choose. Call it with the project id and the job id. | State `done`. |
| 12 | Download or play | the download capability, or open the project in the app | `sha256` equals `X-Content-SHA256`. |

Step 4's operations come from `gateway.describe` for the capability you choose. Describe first, then build the proposal. Proposals are validated before they stage, and a bad one answers `E_INVALID_ARGUMENT`.

## Loop for building a feature

1. `gateway.search` for `project tree`, then `gateway.describe` on the one you choose, and call it to read the current state.
2. Propose one small change.
3. Wait for Keep. Read the tree again.
4. Playtest. Read the verdict.
5. Fix what the report names. Repeat.

Make one change per loop. The person sees one card at a time, and each result is checked before the next.

## Assets and licences

A file in the project must be admitted, with a licence that allows export. Propose an asset with `gateway.search` for `admit an asset` (a licence and a source are required), then `gateway.describe` on the one you choose. Read its state with `gateway.search` for `admit status`, then `gateway.describe` on the one you choose, and call it. An admit is always a person's press. Don't build on an asset that is still `pending`.

## When a step answers an error

| You get | Do |
|---|---|
| `confirm_required` | Normal. Show the card, wait for Keep. |
| `E_NOT_YOUR_PROJECT` | Use the project id the server gave you. |
| `unknown_tool` | The step isn't open to your token. Search for another way. |
| `E_NEEDS_OWNER_APPROVAL` | The step is paid. Stop and ask the account holder. |

Full list: [errors.md](errors.md).

More patterns: [recipes/game-2d-first-playable.md](recipes/game-2d-first-playable.md).
