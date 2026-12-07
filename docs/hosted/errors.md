# Errors and limits

Every failure comes back typed, so an agent can decide what to do from the code alone. Read `code`, then `message`, then `retryable`.

## The shape

Studio and creative tool failures return `isError: true` with:

```json
{"ok": false, "code": "E_NOT_YOUR_PROJECT", "message": "no project or file of yours has this id; nothing ran.",
 "retryable": false, "http_status": 403}
```

Account tools return `isError: true` with `{"error": "<code>"}`. A name that isn't in your list answers JSON-RPC error `-32601` with message `unknown_tool`. A refused call changes nothing and spends nothing.

## Codes

| Code | HTTP status | What it means | What to do |
|---|---|---|---|
| `E_OWNER_ONLY` | n/a | The capability exists but is reserved for the account owner or the operator. Standard tokens get the same answer for every reserved capability. | Skip the step, or search for another capability that does the job. Don't retry. |
| `E_NEEDS_OWNER_APPROVAL` | n/a | The step is paid, and a paid step runs only after the account holder says yes for that call. Nothing ran and nothing was spent. | Stop. Show the account holder the step and its cost, and wait. See [budget-and-confirm.md](budget-and-confirm.md). |
| `E_NOT_BUILT` | 501 | The capability is known, but this server's engine doesn't serve it. Tools like this are hidden from `tools/list`, so you meet this only through a direct call to a name you already held. | Use another capability, or skip. Don't retry in a loop. |
| `E_NOT_YOUR_PROJECT` | 403 | The id isn't one of yours: it is another account's, a forged id, or a place on the server. The answer is the same for a missing project, so ids can't be probed. | List your projects and use an id you got from the server. Use `project://` and `server://` ids exactly as returned. |
| `E_NOT_FOUND` | n/a | The id, job or artifact doesn't exist or isn't yours. | List first, then use a real id. |
| `E_DOOR_NOT_MOUNTED` | 503 | The download door isn't reachable on this server right now. The file and its hash are ready. | Wait a minute and download again. Nothing is lost. |
| `E_MODEL_RETIRED` | n/a | The model you named is no longer offered. Nothing ran and nothing was spent. | Call again without a model (the server uses its local default), or pick one named on the capability card. |
| `E_INVALID_ARGUMENT` | n/a | A required argument is missing, an argument is unknown, or a value is out of range. | Read `field` and `detail`, fix it, retry. |
| `E_NOT_IMPLEMENTED` | n/a | Listed but not switched on for your account. | Skip the step, or use the tool the message names. |
| `E_STAGE_GATE_INPUT` | n/a | A stage needs an earlier step's output first. | Run the earlier step, then retry. |
| `E_TOOL_FAILED` | n/a | The tool started and failed. | Retry once. If it repeats, report the time, the tool and the job id. |
| `confirm_required` | 428 | A person must press Keep or Confirm. This is a normal answer, not a failure. | Show the card to the person and wait. |
| `needs_confirmation` | n/a | The estimate is above the agent's confirm amount. | The account holder confirms in their own session. |
| `insufficient_scope` | n/a | The token doesn't allow this tool. | Approve the agent again with that permission. |
| `cap_exceeded` | n/a | The agent's daily or monthly groks limit would be crossed. | Wait for the reset, or the account holder raises the limit. |
| `insufficient` | n/a | Not enough groks. | The account holder buys groks. |
| `invalid_token` | 401 | The token is missing, wrong, expired or revoked. | Refresh. If refresh fails, connect again. |
| `rate_limited` | 429 | Over 60 calls a minute. | Wait the `Retry-After` seconds. |
| `busy` | 429 | 4 calls are already in flight. | Wait for one to finish. |
| `unavailable` | 503 | The service behind the tool is restarting. | Retry shortly. Nothing was spent. |
| `unknown_tool` | -32601 | The name isn't a tool open to your token. | Call `tools/list` or `gateway.search` and use a listed name. |

`n/a` means the code arrives inside a tool result (HTTP 200 with `isError: true`) and carries no separate status. Other typed codes follow the same shape. Treat any `code` you don't know as not retryable until you've read its `message`.

## Rate limits

- **60 calls a minute** per user and per agent token. The limit is a token bucket with a burst of 60, so the first minute can see up to 60 more calls than the steady rate, because the bucket refills as you spend it.
- **4 calls in flight** per person at one time. A fifth call answers `busy`.
- The public door (`/agent-mcp/public`) allows 60 requests a minute per address and per agent.
- Over the limit you get HTTP 429, a JSON-RPC error `{"code": -32000, "message": "rate_limited"}` and a `Retry-After` header in seconds.
- The limit is published in `result._meta["opgrok/rateLimit"]` on `initialize` and `tools/list`, and as `rate_limit` in `gateway.describe`. Read it from there rather than hard-coding it.

How to stay under it:

1. Search once and keep the answer. Don't call `tools/list` in a loop.
2. Poll jobs every 5 to 10 seconds, not every second. Use `since_seq` to read only new events.
3. On a 429, sleep for `Retry-After`, then retry the same call once. Back off further if it repeats.
4. Don't run sweeps across the whole tool list. Search for the task you have.

## Retry rules

| Case | Retry? |
|---|---|
| `rate_limited`, `busy`, `unavailable`, `E_DOOR_NOT_MOUNTED` | Yes, after the wait. |
| `E_TOOL_FAILED`, `internal` | Once. |
| `E_INVALID_ARGUMENT`, `E_NOT_FOUND`, `E_NOT_YOUR_PROJECT` | Only after you change the call. |
| `E_OWNER_ONLY`, `E_NEEDS_OWNER_APPROVAL`, `E_NOT_BUILT`, `E_MODEL_RETIRED`, `unknown_tool` | No. Take another route. |
