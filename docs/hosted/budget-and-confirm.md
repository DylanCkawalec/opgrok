# Budget and confirm rules

The default is free. The server's own local models and tools make the video, the voice, the music bed and the game build. A paid step is something the account holder chooses.

## Local first

- Search results show a cost line. `free` means the step runs on the server's local models and tools and costs nothing.
- When a free step and a paid step do the same job, use the free one. Move to a paid one only when the free result isn't good enough and the account holder has said so.
- The server picks the local model when you don't name one. Don't name a model unless the capability card lists it.

## Paid steps

A paid step is any capability whose card shows a cost in groks, and any account job that holds groks (`job_submit`).

1. **Read the cost first.** `gateway.describe` returns the cost line. Account jobs return an `estimate_groks`. Show it to the account holder before asking.
2. **Wait for an explicit pick.** The account holder names the paid step they want. An agent never chooses one on its own.
3. **The agent can't confirm itself.** Without the account holder's yes, a paid call is refused with `E_NEEDS_OWNER_APPROVAL`. Nothing runs, nothing is spent, and no provider is called. An agent token has no tool that confirms, pays out or refunds.
4. **A spend above the agent's confirm amount waits.** `job_submit` answers `needs_confirmation` with a `pending_id` and `estimate_groks`. The account holder confirms it in their own signed-in session.
5. **Every spend carries an `idempotency_key`.** A retry with the same key never spends twice. A new action gets a new key.

## Limits the account holder sets

| Limit | Effect |
|---|---|
| Daily limit, in groks | Spending stops for the day when it's reached. A limit of 0 means the agent can't spend. |
| Monthly limit, optional | The same, per month. |
| Confirm amount, optional | A single call above it waits for the account holder. |

Crossing a limit answers `cap_exceeded`. Running out of groks answers `insufficient`.

## `confirm: true`

`gateway.call` has a `confirm` argument. It means "I mean to make this final output". It confirms a free step that produces a final file. It does not authorise spending. Send it only when you want the file and have checked the plan. Leave it off for every paid step, because the server refuses it for an agent token.

## Free checks to run before any expensive step

- `gravy.storyboard.validate` checks a storyboard's shape and licences.
- `gravy.render.plan` returns the plan and warnings before a render.
- `gravy.motion.plan` lints motion before a render.
- `gateway.describe` shows cost, arguments and limits.

## Proposals are not spend

Changes to a project (a scene, a file, a component) are proposals. They cost nothing and change nothing until the account holder presses **Keep** in the app. `confirm_required` is the normal answer: show the card, wait.
