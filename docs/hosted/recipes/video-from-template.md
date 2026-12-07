# Recipe: a branded sting from a ready storyboard

**Result:** a short sting from a ready-made storyboard, with a master you download. **Cost:** free.

## Calls

1. `gateway.search` for `storyboard template`, then `gateway.describe` on the one you choose. Call it with a brand-signature template, a duration of 6 seconds and 30 fps. The card also lists a six-beat trailer strip. Both are free and need no assets.
2. `gateway.search` for `validate storyboard`, then `gateway.describe` on the one you choose, and call it. Expect `ok: true`.
3. `gateway.search` for `new video project`, then `gateway.describe` on the one you choose. Call it with the name `sting`, ratio 16:9, 30 fps and a duration of 6 seconds. Keep `project_id`.
4. `gateway.search` for `generate sample footage`, then `gateway.describe` on the one you choose. Call it with the project id, a count of 3 and a duration of 3 seconds.
5. `gateway.search` for `auto cut`, then `gateway.describe` on the one you choose. Call it with the project id and a fast-paced style.
6. `gateway.search` for `render plan`, then `gateway.describe` on the one you choose, and call it with the project id and 1080p. Then `gateway.search` for `render master`, then `gateway.describe` on the one you choose, and call it the same way. Poll the job.
7. `gateway.search` for `master list`, then `gateway.describe` on the one you choose, and call it with the project id. Download by the artifact `ref` and compare the hash.

## Checks

- Duration matches the storyboard within a frame.
- The last frame shows what the storyboard's last beat says.
- Hash match.

## Your own mark

To use your own logo or sound, `gateway.search` for `upload media`, then `gateway.describe` on the one you choose. Only admitted assets with an export-friendly licence pass the storyboard validation step.
