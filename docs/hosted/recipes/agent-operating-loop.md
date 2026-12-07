# The agent operating loop

Use this loop for any job. It keeps a session recoverable, honest and cheap.

## Before you start

1. Connect, then read the tool list your MCP client returns. Note the published rate limit (60 calls a minute) and which tools you have.
2. Read the brief once. Write the goal in one sentence, and the stop condition: what file or state counts as done.
3. Ask for what you don't know now: whether the result is for release, any brand rules, the length, the voice. Don't decide those silently.

## For every step

1. **Search.** Use the gateway's search tool for the step in plain words.
2. **Read the card.** Cost `free`? Effect read or write? Status ready?
3. **Check for free.** Use a validator or plan tool when there is one: search for "validate storyboard", "render plan" or "motion plan", then describe the one you choose, and call it.
4. **Call.** One step at a time. Keep every id the server returns.
5. **Poll** a job every 5 to 10 seconds until it is `done`, `failed` or `cancelled`.
6. **Verify** with a measurement or a file you looked at yourself. A job saying `done` isn't a result.
7. **Write down** what you did: the step, the ids, the outcome, the error code if there was one.

## Stop and ask when

- A call answers `E_NEEDS_OWNER_APPROVAL`. The step is paid. Show the account holder the step and wait.
- A call answers `confirm_required`. Show the card and wait for the person's Keep.
- Two attempts at the same step fail the same way. Report the code and the ids. Don't loop.
- You would have to guess a name, an id or a path. Search, or ask.

## When something changes between steps

A `stale_base` answer means the project moved since you read it. Read again and redo the change on top. Never overwrite blind.

## Finish

Tell the person:

- what you made, with the project id and the master's name and size;
- what you measured (loudness, hashes, playtest verdict);
- what is waiting for their Keep;
- the next three steps, with paid steps marked "ask first".

Say "internal review cut" unless they've told you it's for release.

## Session state

The server keeps your project, its trace and its files. Your agent keeps nothing between sessions. At the start of the next session, read the project tree and the job list, then continue from there.
