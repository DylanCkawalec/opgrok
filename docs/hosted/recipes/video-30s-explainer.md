# Recipe: a 30-second narrated video

**Result:** a 1080p, 30-second, 16:9 video with a voice track, a music bed, captions and a downloaded master. **Cost:** free. **Time:** a few minutes of calls plus the render job.

Follow [agent-operating-loop.md](agent-operating-loop.md) for every step.

## Inputs to settle first

| Input | Example |
|---|---|
| Idea, in your own words | "A calm 30-second explainer: what a design token is, for new designers." |
| Narration text, about 70 words | Written to fit 30 seconds at a normal pace. |
| Ratio and frame rate | 16:9 and 30 fps |
| Release status | internal review cut |

## Calls

1. `gateway.search` for `new video project`, then `gateway.describe` on the one you choose. Call it with the name `token-explainer`, ratio 16:9, 30 fps and a duration of 30 seconds. Keep `project_id`.
2. `gateway.search` for `digest idea into shots`, then `gateway.describe` on the one you choose. Call it with the idea or beat list, a 30-second target, 16:9 and 30 fps. Keep `digest_id`.
3. `gateway.search` for `get digest`, then `gateway.describe` on the one you choose, and call it with the digest id. Accept the enrichments that fit: `gateway.search` for `accept digest enrichments`, then `gateway.describe` on the one you choose, and call it with the digest id, the decisions and `base_version`.
4. `gateway.search` for `digest to storyboard`, then `gateway.describe` on the one you choose, and call it with the digest id and save set. Then `gateway.search` for `validate storyboard`, then `gateway.describe` on the one you choose, and call it. Fix and re-run until `ok: true`.
5. `gateway.search` for `generate sample footage`, then `gateway.describe` on the one you choose. Call it with the project id, a count of 5 and a duration of 6 seconds, for licence-free clips and a music bed.
6. `gateway.search` for `voiceover`, then `gateway.describe` on the one you choose. Call it with the project id, the narration, a start time of 0 and captions on.
7. `gateway.search` for `auto cut`, then `gateway.describe` on the one you choose. Call it with the project id and a cinematic style.
8. `gateway.search` for `loudness report`, then `gateway.describe` on the one you choose, and call it on the mix. Aim for about -14 LUFS integrated and true peak at or below -1 dBTP. If it's off, `gateway.search` for `master loudness`, then `gateway.describe` on the one you choose, and re-master.
9. `gateway.search` for `render plan`, then `gateway.describe` on the one you choose. Call it with the project id and 1080p. Read the warnings.
10. `gateway.search` for `render master`, then `gateway.describe` on the one you choose. Call it with the project id, 1080p and subtitles on. Poll the job.
11. `gateway.search` for `master list`, then `gateway.describe` on the one you choose. Call it with the project id. Take the active master's artifact `ref`.
12. Download with the download capability. Compare `sha256` with the artifact.

## Checks (write the numbers down)

- Storyboard `ok: true`, total duration within one second of 30.
- Loudness and true peak, from the report.
- Master duration, from the file you downloaded.
- First frame, middle of each section and the last 3 seconds, looked at yourself.
- Hash match.

## Revise surgically

Change one thing at a time: the narration text, one decision in the edit (`gateway.search` for `set edit decisions`, then `gateway.describe` on the one you choose), or one section. Re-run from the step you changed. Don't start over.
