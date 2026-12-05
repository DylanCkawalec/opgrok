# UX wire — bin-concept-desk

What the browser app would show, and which API method feeds it. Screens: intake, rail, canvas, guide, activity, build (baseline five-rooms plan, Web check). The browser shows status from the API; it never computes a verdict.

| Screen | Shows | API method |
|---|---|---|
| intake | the intake digest | `room.intake_block` |
| rail | 24 / 10 and each status | `room.face`, `room.probes` |
| canvas | the current question | `room.route` |
| guide | the card for the question | `room.face` |
| activity | certificates, traces, PCVC-tagged coverage (Draft) | `room.trace`, `room.helper` |
| build | letter, pack | `room.compile`, `room.commit`, `room.verify` |

## Property sequence

1. Bind: issuer, as-of, cut-off (owner note; clock rule Mode 2).
2. Claims arrive as an intake digest; each becomes one certificate.
3. The helper (PCVC-tagged lookup) may add a Draft pointer; it never saves.
4. Absence is typed (price_unlocked, no_model, not_seen).
5. Compile: FACTS only from certified certificates.
6. Commit: pack certificate; tamper fails closed.

## Lineup

Spine `e.states`; support `e.sourced`; gap `n.gap`; omit `n.model`, `n.person`.
