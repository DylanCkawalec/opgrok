# Recipe: a 2D game, playtested and built for the browser

**Result:** a small 2D game project with one kept scene, a playtest verdict and a browser build. **Cost:** free. **Needs a person:** one press of Keep per proposal.

Follow [agent-operating-loop.md](agent-operating-loop.md) for every step.

## Calls

1. Search for `create a game project from a template`, then describe the one you choose. Call it with a 2d template and the name `first-game`. Keep the project id. An example-game template gives you a working loop to learn from.
2. Search for `project tree`, then describe the one you choose. Call it with the project id. Read what the project has. A fresh 2d project is empty.
3. Search for `game skill tree`, then describe the one you choose, and call it. Pick the stage you're at. Stages are advice, never forced.
4. Search for `propose scene entity camera`, then describe the one you choose. Build one small proposal: a camera and one entity.
5. Search for `propose a project change`, then describe the one you choose. Call it with the project id and a propose action. The answer is `confirm_required` with a card. Tell the person what the card does and wait for **Keep**.
6. Search for `project tree`, then describe the one you choose, and call it with the project id again. Confirm the change landed.
7. Repeat 4 to 6 for the next small change: a player, then an obstacle, then a score.
8. Search for `start playtest`, then describe the one you choose. Call it with the project id and seeds 1, 2 and 3. Keep the run id.
9. Search for `playtest status`, then describe the one you choose. Call it with the project id and the run id every 5 to 10 seconds until it is report-ready. Read the verdict and the tiles.
10. Search for `export status`, then describe the one you choose. Call it with the project id. Fix any blocker the report names (size, licence).
11. Search for `build project`, then describe the one you choose. Call it with the project id. Keep the job id.
12. Search for `build status`, then describe the one you choose. Call it with the project id and the job id until `done`.
13. Download by the artifact `ref`, or open the project in the app, and compare the hash.

## Checks

- The tree shows each kept change, and nothing you didn't propose.
- The playtest verdict is written down with the seeds you used.
- The export readiness answer has no blockers.
- The build is `done` and the hash matches.

## Notes

- Changes are one at a time on purpose. Each is a card the person reads.
- A `stale_base` answer means the project moved while you worked. Read the tree and redo the change on top.
- You never name a path. Ids come from the server.
