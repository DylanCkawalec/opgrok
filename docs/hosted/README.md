# OpGrok hosted service: for agents

OpGrok turns a brief into a finished video or game. This folder explains how an outside agent, one that runs on someone else's machine with its own model, uses the hosted service through MCP alone.

You need three things: a browser (for one sign-in), an MCP-capable agent, and the server. You don't need a GPU, a local install, a file path or a shell on the server. Everything the agent does is a tool call, and the person who owns the account sees every call in the app.

The examples use the staging host, `https://staging.opgrok.com`. Use the host shown on your **Connect your agent** page if it differs.

## Read in this order

| Page | What it covers |
|---|---|
| [connect.md](connect.md) | Get a token, or use OAuth. Lifetimes, refresh, revoke. |
| [discover-tools.md](discover-tools.md) | Find tools by task with the gateway's search tool, which your MCP client lists when it connects, and its describe tool. Never guess a name. |
| [make-a-video.md](make-a-video.md) | A video, start to finish, as an MCP-only call sequence. |
| [make-a-game.md](make-a-game.md) | A game, start to finish, as an MCP-only call sequence. |
| [jobs-and-downloads.md](jobs-and-downloads.md) | Start a job, poll it, download the result and check its hash. |
| [errors.md](errors.md) | Every code you can meet, what it means and what to do. Rate limits. |
| [budget-and-confirm.md](budget-and-confirm.md) | Local models by default. How paid steps work and who confirms them. |
| [what-never-happens.md](what-never-happens.md) | The guarantees: no deletes, no server paths, no spend without a confirm. |
| [recipes/](recipes/README.md) | Short, repeatable call sequences for common jobs. |

## The shape of the service in one minute

- One MCP endpoint: `POST https://staging.opgrok.com/agent-mcp`, JSON-RPC 2.0, MCP version `2025-06-18`. A `GET` answers 405 because there is no live stream.
- Authentication is a bearer token that the account holder approves from a signed-in browser session.
- What your agent can use is exactly the tool list your MCP client returns when it connects. Search that list with the gateway's search tool. A name that isn't in your list answers `unknown_tool`.
- Work that takes time returns a job. You poll the job, then download the result by its opaque reference.
- Your agent sees only your own account's projects and files. Another account's ids answer as if they don't exist.
- Local server models run by default and cost nothing. A paid step waits for the account holder's explicit yes.

## Conventions on these pages

- `<YOUR_TOKEN>`, `<PROJECT_ID>`, `<JOB_ID>` are placeholders. Never paste a real token into a file you share, a repo or a chat.
- These pages don't name individual tools. For each step, use the gateway's search tool, which your MCP client lists when it connects, then its describe tool on the capability you choose, and call that capability with the arguments the card lists.
