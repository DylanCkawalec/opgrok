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

1. `gravy.project.new_video({name: "token-explainer", ratio: "16:9", fps: 30, duration: 30})`. Keep `project_id`.
2. `gravy.digest.run({text: <idea or beat list>, target_seconds: 30, aspect_ratio: "16:9", fps: 30})`. Keep `digest_id`.
3. Read the proposed enrichments with `gravy.digest.get({digest_id})`. Accept the ones that fit with `gravy.digest.decide({digest_id, decisions: {...}, base_version})`.
4. `gravy.digest.to_storyboard({digest_id, save: true})`, then `gravy.storyboard.validate({storyboard})`. Fix and re-run until `ok: true`.
5. `gravy.footage.generate_sample({project_id, count: 5, duration: 6})` for licence-free clips and a music bed.
6. `gravy.sound.voiceover({project_id, text: <narration>, at: 0, captions: true})`.
7. `gravy.edit.auto_cut({project_id, style: "cinematic"})`.
8. `gravy.sound.loudness_report({...})` on the mix. Aim for about -14 LUFS integrated and true peak at or below -1 dBTP. If it's off, ask `gateway.search` for `master loudness` and re-master.
9. `gravy.render.plan({project_id, quality: "1080p"})`. Read the warnings.
10. `gravy.render.master({project_id, quality: "1080p", subtitles: true})`. Poll the job.
11. `gravy.master.list({project_id})`. Take the active master's artifact `ref`.
12. Download with the download capability. Compare `sha256` with the artifact.

## Checks (write the numbers down)

- Storyboard `ok: true`, total duration within one second of 30.
- Loudness and true peak, from the report.
- Master duration, from the file you downloaded.
- First frame, middle of each section and the last 3 seconds, looked at yourself.
- Hash match.

## Revise surgically

Change one thing at a time: the narration text, one decision in the edit (`gravy.edit.set_decisions`), or one section. Re-run from the step you changed. Don't start over.
