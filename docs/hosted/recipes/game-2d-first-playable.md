# Recipe: a 2D game, playtested and built for the browser

**Result:** a small 2D game project with one kept scene, a playtest verdict and a browser build. **Cost:** free. **Needs a person:** one press of Keep per proposal.

Follow [agent-operating-loop.md](agent-operating-loop.md) for every step.

## Calls

1. `gateway.search` for `create a game project from a template`, then `gateway.describe` on the one you choose. Call it with a 2d template and the name `first-game`. Keep `project_id`. An example-game template gives you a working loop to learn from.
2. `gravy.project.tree({project_id})`. Read what the project has. A fresh `2d` project is empty.
3. `gravy.skill.tree()`. Pick the stage you're at. Stages are advice, never forced.
4. `gateway.search({query: "propose scene entity camera"})`, then `gateway.describe` on the one you choose. Build one small proposal: a camera and one entity.
5. `gravy.project.action({project_id, kind: "propose", args: {ops: [...]}})`. The answer is `confirm_required` with a card. Tell the person what the card does and wait for **Keep**.
6. `gravy.project.tree({project_id})` again. Confirm the change landed.
7. Repeat 4 to 6 for the next small change: a player, then an obstacle, then a score.
8. `gravy.playtest.run.start({project_id, seeds: [1, 2, 3]})`. Keep `run_id`.
9. `gravy.playtest.run.status({project_id, run_id})` every 5 to 10 seconds until `report_ready`. Read the verdict and the tiles.
10. `gravy.export.status({project_id})`. Fix any blocker the report names (size, licence).
11. `gravy.project.build({project_id})`. Keep `job_id`.
12. `gravy.build.status({project_id, job_id})` until `done`.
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
