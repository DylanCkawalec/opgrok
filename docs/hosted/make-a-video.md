# Make a video with MCP only

This is the call sequence for a short video, from an idea to a master you download. Every step is a tool call. Nothing needs a local tool, a GPU or a file path.

Before you start: connect ([connect.md](connect.md)), and know that you find tools with the gateway's search tool, which your MCP client lists when it connects ([discover-tools.md](discover-tools.md)). If a step isn't in your tool list, search for it and use what comes back.

The whole sequence runs on the server's local models and tools. Every step shown is free. A paid step is marked **paid** and waits for the account holder ([budget-and-confirm.md](budget-and-confirm.md)).

## The sequence

| # | Step | Call | Check |
|---|---|---|---|
| 1 | Make a project | Search for `new video project`, then describe the one you choose. Call it with a name, ratio 16:9, 30 fps and a duration of 30 seconds. | The answer has a project id. Keep it. |
| 2 | Turn the idea into shots | Search for `digest idea into shots`, then describe the one you choose. Call it with the text, a 30-second target, 16:9 and 30 fps. | Your original text is kept as written. Enrichments arrive as proposals. |
| 3 | Choose which enrichments to keep | Search for `accept digest enrichments`, then describe the one you choose. Call it with the digest id and the decisions. | Each decision makes a new version. Pass the base version you last read to guard against stale edits. |
| 4 | Build the storyboard | Search for `digest to storyboard`, then describe the one you choose. Call it with the digest id and save set. | The answer is a storyboard with shots and times. |
| 5 | Validate it | Search for `validate storyboard`, then describe the one you choose. Call it with the storyboard. | `ok: true`. A bad shot returns `ok: false` and names the shot. |
| 6 | Pick the footage | Search for `generate sample footage`, then describe the one you choose. Call it with the project id, a count, a duration and looks. | Procedural clips and a music bed are added to the project. See below for your own media. |
| 7 | Narrate | Search for `voiceover`, then describe the one you choose. Call it with the project id, the text, a start time of 0 and captions on. | A voice track is placed on the timeline. Music ducks under it. |
| 8 | Cut to the beat | Search for `auto cut`, then describe the one you choose. Call it with the project id and a cinematic style. | The edit follows the music's beat grid. |
| 9 | Measure the sound | Search for `loudness report`, then describe the one you choose, and call it. | Integrated loudness at your target, true peak under the ceiling. |
| 10 | Plan the render | Search for `render plan`, then describe the one you choose. Call it with the project id and 1080p. | Read `warnings`: upscaling, frame-rate conversion, aspect mismatch. |
| 11 | Render the master | Search for `render master`, then describe the one you choose. Call it with the project id, 1080p and subtitles on. | The call returns a job. Poll it ([jobs-and-downloads.md](jobs-and-downloads.md)). |
| 12 | List masters | Search for `master list`, then describe the one you choose. Call it with the project id. | The new master is `active`. |
| 13 | Trace it | Search for `master lineage`, then describe the one you choose. Call it with the master id. | Clips, assets and edits that made it. |
| 14 | Download | Search for `download artifact`, then describe the one you choose. Call it with the artifact `ref`. | `sha256` equals `X-Content-SHA256`. |

The project id is the id the server returned in step 1. Video projects use an integer id. Game projects use a string id. Use each exactly as returned.

## Your own media

The sample footage in step 6 is procedural and licence-free. To use your own clips, stills or audio, search for `upload media`, then describe the one you choose. When your list has an upload capability, it takes the file's bytes, never a path, and returns an asset id. Use that id when you search for `set edit decisions` or `auto cut`. Check each asset's licence before you use it: search for `validate storyboard`, then describe the one you choose. It accepts only admitted assets with a licence that allows export.

## Looking at what you made

Don't call a video good because the job said `done`. Check three things, each with a free tool:

1. **Shape:** search for `validate storyboard`, then describe the one you choose, and call it before the render.
2. **Sound:** search for `loudness report`, then describe the one you choose, and call it on the mix. Target about -14 LUFS for online delivery, with true peak at or below -1 dBTP.
3. **Frames:** download the master, then extract and look at the first frame, the middle of each section and the last 3 seconds yourself, with your own tools. Check that the end card text is exact.

Report what you measured, not that it looks good.

## When a step answers an error

| You get | Do |
|---|---|
| `E_NEEDS_OWNER_APPROVAL` | The step is paid. Stop, show the account holder the step, and wait. |
| `unknown_tool` | The step isn't open to your token. search for another way. |
| `E_INVALID_ARGUMENT` | Read `field` and fix the argument. |
| `rate_limited` | Wait `Retry-After`, then retry once. |

Full list: [errors.md](errors.md).

## The result in the app

The project, its storyboard and the master show up in the account's Library and **My work** as each step finishes. The account holder can watch the master there before you tell them it's ready. Say "internal review cut" unless they've said it's for release.

More patterns: [recipes/video-30s-explainer.md](recipes/video-30s-explainer.md), [recipes/video-from-template.md](recipes/video-from-template.md).
