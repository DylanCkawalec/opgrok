# Make a video with MCP only

This is the call sequence for a short video, from an idea to a master you download. Every step is a tool call. Nothing needs a local tool, a GPU or a file path.

Before you start: connect ([connect.md](connect.md)), and know that you find tools with `gateway.search` ([discover-tools.md](discover-tools.md)). The names below are names `tools/list` returns to a standard token. If a name isn't in your list, search for the step and use what comes back.

The whole sequence runs on the server's local models and tools. Every step shown is `free`. A paid step is marked **paid** and waits for the account holder ([budget-and-confirm.md](budget-and-confirm.md)).

## The sequence

| # | Step | Call | Check |
|---|---|---|---|
| 1 | Make a project | `gravy.project.new_video({name, ratio: "16:9", fps: 30, duration: 30})` | The answer has a project id. Keep it. |
| 2 | Turn the idea into shots | `gravy.digest.run({text, target_seconds: 30, aspect_ratio: "16:9", fps: 30})` | Your original text is kept as written. Enrichments arrive as proposals. |
| 3 | Choose which enrichments to keep | `gravy.digest.decide({digest_id, decisions: {"all": "accept"}})` | Each decision makes a new version. Pass `base_version` to guard against stale edits. |
| 4 | Build the storyboard | `gravy.digest.to_storyboard({digest_id, save: true})` | The answer is a storyboard with shots and times. |
| 5 | Validate it | `gravy.storyboard.validate({storyboard})` | `ok: true`. A bad shot returns `ok: false` and names the shot. |
| 6 | Pick the footage | `gravy.footage.generate_sample({project_id, count, duration, looks})` | Procedural clips and a music bed are added to the project. See below for your own media. |
| 7 | Narrate | `gravy.sound.voiceover({project_id, text, at: 0, captions: true})` | A voice track is placed on the timeline. Music ducks under it. |
| 8 | Cut to the beat | `gravy.edit.auto_cut({project_id, style: "cinematic"})` | The edit follows the music's beat grid. |
| 9 | Measure the sound | `gravy.sound.loudness_report({...})` | Integrated loudness at your target, true peak under the ceiling. |
| 10 | Plan the render | `gravy.render.plan({project_id, quality: "1080p"})` | Read `warnings`: upscaling, frame-rate conversion, aspect mismatch. |
| 11 | Render the master | `gravy.render.master({project_id, quality: "1080p", subtitles: true})` | The call returns a job. Poll it ([jobs-and-downloads.md](jobs-and-downloads.md)). |
| 12 | List masters | `gravy.master.list({project_id})` | The new master is `active`. |
| 13 | Trace it | `gravy.master.lineage({master_id})` | Clips, assets and edits that made it. |
| 14 | Download | the download capability, with the artifact `ref` | `sha256` equals `X-Content-SHA256`. |

`project_id` is the id the server returned in step 1. Video projects use an integer id. Game projects use a string id. Use each exactly as returned.

## Your own media

The sample footage in step 6 is procedural and licence-free. To use your own clips, stills or audio, search for `upload media`. When your list has an upload capability, it takes the file's bytes, never a path, and returns an asset id that `gravy.edit.set_decisions` and `gravy.edit.auto_cut` accept. Check each asset's licence before you use it: `gravy.storyboard.validate` accepts only admitted assets with a licence that allows export.

## Looking at what you made

Don't call a video good because the job said `done`. Check three things, each with a free tool:

1. **Shape:** `gravy.storyboard.validate` before the render.
2. **Sound:** `gravy.sound.loudness_report` on the mix. Target about -14 LUFS for online delivery, with true peak at or below -1 dBTP.
3. **Frames:** download the master, then extract and look at the first frame, the middle of each section and the last 3 seconds yourself, with your own tools. Check that the end card text is exact.

Report what you measured, not that it looks good.

## When a step answers an error

| You get | Do |
|---|---|
| `E_NEEDS_OWNER_APPROVAL` | The step is paid. Stop, show the account holder the cost, wait. |
| `unknown_tool` | The step isn't open to your token. `gateway.search` for another way. |
| `E_INVALID_ARGUMENT` | Read `field` and fix the argument. |
| `rate_limited` | Wait `Retry-After`, then retry once. |
| `E_DOOR_NOT_MOUNTED` | Wait a minute, then download again. |

Full list: [errors.md](errors.md).

## The result in the app

The project, its storyboard and the master show up in the account's Library and **My work** as each step finishes. The account holder can watch the master there before you tell them it's ready. Say "internal review cut" unless they've said it's for release.

More patterns: [recipes/video-30s-explainer.md](recipes/video-30s-explainer.md), [recipes/video-from-template.md](recipes/video-from-template.md).
