# Recipes

Short call sequences an outside agent can run with MCP alone. Each recipe lists what to search for, what to call, and what to check at the end. No recipe uses a file path, a local tool or a paid step unless it says so.

| Recipe | Result |
|---|---|
| [agent-operating-loop.md](agent-operating-loop.md) | The loop every other recipe follows: discover, check, call, poll, verify, report. |
| [video-30s-explainer.md](video-30s-explainer.md) | A 30-second narrated video with captions and a downloaded master. |
| [video-from-template.md](video-from-template.md) | A short branded sting from a ready storyboard, in a handful of calls. |
| [game-2d-first-playable.md](game-2d-first-playable.md) | A small 2D game, playtested and built for the browser. |

Tool names in the recipes are names `tools/list` returns to a standard token. Your list is the truth. If a name isn't in it, `gateway.search` for the step. See [../discover-tools.md](../discover-tools.md).
