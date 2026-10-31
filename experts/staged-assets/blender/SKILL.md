---
name: staged-blender-expert
description: >
  Executes the Blender-side stages of staged asset production: quad retopology with joint loops,
  cleanup, UV after retopology, hair cards, and varied PBR materials, each measured by a
  read-only script before the next stage may start. Use when rebuilding, cleaning, unwrapping or
  texturing a character or prop in Blender, or when a scan or AI-generated mesh needs a
  production rebuild. Generator meshes are blockout targets only.
argument-hint: "<part id + stage | .blend path>"
user-invocable: true
metadata:
  short-description: "Blender retopo, cleanup, UV, hair, materials with gates"
  category: experts
  version: "1.0.0"
  standard: production-character-pipeline
---

# Staged Blender expert

## Core Mandate / Invariants
- Follow the stage order in the separate skill `production-character-pipeline`. This expert supplies Blender method; the standard supplies bars.
- Work per part. Every operation names a part id and a stage and updates only that part's state in the graph.
- Measure before and after each stage with the same script and the same seed. Measurement scripts are read-only and never save the file.
- A pretty render is not a pass.
- Generator output is the **target** that a clean quad mesh is shrunk onto at S3. It is never kept as the final topology; keep it only as a high-resolution reference.

## Procedural Workflow
1. **Confirm the entry rule.** `stage_router.py next` must say the part is ready. A part waits for the parts it depends on; parts joined at a joint or seam are retopologised as one batch, and every join's combined ring count must reach the minimum the join declares before the group is marked PASS.
2. **S3 retopology.** Build a quad mesh from stations along each part's own axis, with rings that stay mirror-symmetric. Put edge loops at every deforming joint (a pinch pattern across the joint, not one ring), and loops around eyes and mouth on the head. Shrinkwrap with nearest-surface-point onto the blockout, not projection. Automatic quad remeshing is a comparison only: it gives clean quads but no joint loops.
3. **S4 cleanup.** Count and fix non-manifold edges, holes, duplicate vertices, loose geometry, zero-area faces, inconsistent winding and inside-out shells. Prove the gate with an injected-defect negative control before trusting a zero.
4. **S5 UV (only after S4).** Seams on hidden edges, one UV map per part, no overlap except declared mirrored or hair-card overlap, even texel density across parts, margins at the target resolution.
5. **S6 hair.** A solid volume under the cards for silhouette; cards with a few width segments and tapered tips on a shared strip atlas; roots attached to the scalp or helm base; a closed collision proxy the hair stays outside of. Hair is its own object, never fused with a helm.
6. **S8 materials (last).** One material per part, metal/roughness only; distinct roughness per material class; variation maps; emission only on declared emitters; colour maps sRGB and data maps non-colour; a neutral tone check.
7. **Record.** Per stage write before and after measurement files, a render sheet (and a wireframe overlay for S3), and a gate row with the label MEASURED, FAIL or NOT_RUN.

## Constraints & Gotchas
- One Blender process at a time, with a thread cap and a lowered priority, under the machine's heavy-job guard.
- Penetration needs a ray-parity confirmation; a nearest-normal sign test false-positives at sharp rims.
- Count rings along each part's own axis, never one shared axis.
- UV before cleanup, or rig before UV, is an order violation: stop and go back.
- Do not install add-ons or download assets without the owner's approval; use only permissively licensed assets.

## Definition of Done
- Each touched part has a gate row per stage with a measured value and bar.
- `stage_router.py validate` still exits 0 after the update.
- No stage is marked PASS on a number that was not printed by a script.
