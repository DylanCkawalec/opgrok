# Find tools by task

Your agent doesn't need a list of tool names from a document. It asks the server what it may call for the task in front of it. This keeps the agent correct as tools open to your account.

**What your agent can see is exactly what `tools/list` returns.** If a tool isn't in the list, it isn't open to you, and calling it answers `unknown_tool`.

## The four gateway tools

| Tool | Use it to |
|---|---|
| `gateway.search` | Find capabilities for a task phrase. Lists only tools open to your token. |
| `gateway.get` | Read one capability card by exact id. |
| `gateway.describe` | Read the card plus the full definition: arguments, limits, cost line, rate limit. |
| `gateway.call` | Run one capability by id. Every check of a direct call applies. |

`gateway.search` takes `query` (required), `limit`, and optional `effect` and `domain` filters. Each result is a capability card with its domain, effect, cost and status.

## The loop

1. **Search** for the step in plain words.

   ```json
   {"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"gateway.search","arguments":{"query":"render a video master","limit":8}}}
   ```

2. **Read the card.** Check `cost`, `effect` and `status`. A capability whose cost is `free` runs on the server's local models and tools. A cost other than `free` is a paid step (see [budget-and-confirm.md](budget-and-confirm.md)).
3. **Describe** the one you chose to get its exact arguments.

   ```json
   {"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"gateway.describe","arguments":{"id":"gravy.render.master"}}}
   ```

4. **Call it** directly, or through `gateway.call`.
5. **Read the answer.** A typed error tells you what to change (see [errors.md](errors.md)).

## Search phrases that work

| You want to | Search for |
|---|---|
| Start a video project | `new video project` |
| Turn an idea into shots | `digest idea into shots`, `plan a shot list` |
| Check a storyboard | `validate storyboard` |
| Voice and music | `voiceover`, `music`, `loudness report` |
| Cut and render | `auto cut`, `render master` |
| Start a game from a template | `create project template` |
| Check or test a game | `playtest`, `build project` |
| Poll work | `job status` |
| Fetch a result | `download artifact`, `master list` |

## Rules for tool names

- Use canonical dotted names such as `gravy.project.new_video`. Short legacy names are not part of the list and answer `unknown_tool`.
- A tool that appears in `tools/list` runs on this server. If a tool's engine isn't served here, it doesn't appear, and a direct call answers `unknown_tool`.
- Arguments that name a place on the server (`path`, `folder`, `file`, `root`, `blend_path`, `out_path` and similar) are refused for every standard token. Use the ids the server gives you back. See [what-never-happens.md](what-never-happens.md).
- Unknown arguments are refused with `E_INVALID_ARGUMENT`, so a typo never passes silently.

## Batch and dry checks

- Free read-only steps can run in a batch of up to 32. Any step that proposes or spends is refused inside a batch.
- Most validators are free and read-only. Run them before a step that takes time: `gravy.storyboard.validate`, `gravy.render.plan`, `gravy.motion.plan`.

## Rate limit

Your token has a budget of 60 calls a minute. `gateway.describe` returns it as `rate_limit`. See [errors.md](errors.md#rate-limits) for what to do when you reach it.
