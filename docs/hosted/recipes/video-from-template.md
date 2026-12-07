# Recipe: a branded sting from a ready storyboard

**Result:** a short sting from a ready-made storyboard, with a master you download. **Cost:** free.

## Calls

1. `gravy.storyboard.template({name: "brand_signature", duration: 6, fps: 30})`. The other ready storyboard is `gravy_trailer`, a six-beat strip. Both are free and need no assets.
2. `gravy.storyboard.validate({storyboard})`. Expect `ok: true`.
3. `gravy.project.new_video({name: "sting", ratio: "16:9", fps: 30, duration: 6})`. Keep `project_id`.
4. `gravy.footage.generate_sample({project_id, count: 3, duration: 3})`.
5. `gravy.edit.auto_cut({project_id, style: "fast_paced"})`.
6. `gravy.render.plan({project_id, quality: "1080p"})`, then `gravy.render.master({project_id, quality: "1080p"})`. Poll the job.
7. `gravy.master.list({project_id})`, then download by the artifact `ref` and compare the hash.

## Checks

- Duration matches the storyboard within a frame.
- The last frame shows what the storyboard's last beat says.
- Hash match.

## Your own mark

To use your own logo or sound, search for `upload media`. Only admitted assets with an export-friendly licence pass `gravy.storyboard.validate`.
