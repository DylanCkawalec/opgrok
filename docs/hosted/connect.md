# Connect your agent

Your agent never sees your password and has no browser session. You approve it once from your own signed-in session. The server enforces what you allow.

## Option 1: a token from the app

1. Sign in at `https://staging.opgrok.com/app` and open **Connect your agent**.
2. Name the agent and choose the permissions you want it to have.
3. Choose **Copy the connect prompt**. The token in it is shown once.
4. Paste the prompt into your agent, or put the token in your harness's secret store.
5. Ask the agent to list its OpGrok tools. If it can, it's connected.

An MCP config entry looks like this. Check your harness's docs for its exact file and key names.

```json
{
  "mcpServers": {
    "opgrok": {
      "type": "http",
      "url": "https://staging.opgrok.com/agent-mcp",
      "headers": { "Authorization": "Bearer ${OPGROK_ACCESS_TOKEN}" }
    }
  }
}
```

Keep the token in an environment variable or secret store. If it leaks, revoke the agent in the app and connect again.

## Option 2: OAuth code exchange

Agents that follow the MCP authorization flow can discover everything from three public documents. All three answer `GET` with no sign-in.

| Document | Address |
|---|---|
| MCP server card | `/.well-known/mcp` |
| Protected resource | `/.well-known/oauth-protected-resource/agent-mcp` |
| Authorization server | `/.well-known/oauth-authorization-server` |

The authorization server document names the endpoints:

| Field | Value |
|---|---|
| `authorization_endpoint` | `/app/connect` (opens in the person's browser; they approve and receive a one-time code) |
| `token_endpoint` | `/agent-mcp/token` |
| `grant_types_supported` | `authorization_code`, `refresh_token` |
| `token_endpoint_auth_methods_supported` | `none` |
| `scopes_supported` | `jobs:read`, `jobs:submit`, `market:read`, `studio:use`, `tools:spend`, `wallet:invoice` |

Trade the one-time code for tokens. The endpoint takes JSON or a form.

```bash
curl -s https://staging.opgrok.com/agent-mcp/token \
  -H 'content-type: application/json' \
  -d '{"grant_type":"authorization_code","code":"<ONE_TIME_CODE>"}'
```

The answer carries `access_token`, `refresh_token`, `token_type: "Bearer"`, `expires_in` (seconds) and `scope`.

## Lifetimes

| Thing | Lifetime | Notes |
|---|---|---|
| One-time approval code | 10 minutes | Works once. |
| Access token | 1 hour | Sent as `Authorization: Bearer <YOUR_TOKEN>`. |
| Refresh token | Until used, or 30 days unused | Each refresh returns a new pair and the old refresh token stops working. |

Refresh before the access token ends:

```bash
curl -s https://staging.opgrok.com/agent-mcp/token \
  -H 'content-type: application/json' \
  -d '{"grant_type":"refresh_token","refresh_token":"<YOUR_REFRESH_TOKEN>"}'
```

Present a refresh token only once. Presenting a used one ends the whole token family, and the agent has to be connected again. Store the new refresh token before you use the new access token.

## Scopes

| Scope | Lets the agent |
|---|---|
| `studio:use` | Use the creative tools: projects, storyboards, sound, renders, games. |
| `jobs:read` | Read its own jobs and its balance. |
| `jobs:submit` | Start build jobs (each one holds groks and needs an idempotency key). |
| `market:read` | Browse the marketplace. |
| `tools:spend` | Spend groks on short answers. |
| `wallet:invoice` | Create a Bitcoin invoice for a grok pack. |

An agent with a daily limit of 0 groks can't spend, whatever its scopes.

## The public door

`POST /agent-mcp/public` needs no sign-in. It is read-only: search, list and view published marketplace listings. It spends nothing. The limit is 60 requests a minute per address and per agent.

## Check the connection

```bash
curl -s https://staging.opgrok.com/agent-mcp \
  -H 'content-type: application/json' \
  -H 'authorization: Bearer <YOUR_TOKEN>' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}'
```

The answer carries the server's rate limit in the rate-limit block it publishes when you connect. Reading the tool list your MCP client returns shows the tools open to your token and the same rate-limit block.

## Revoke

The account holder revokes an agent from **Agents** in the app. It takes effect at once and ends the refresh token. A revoked token answers 401 `invalid_token`.
