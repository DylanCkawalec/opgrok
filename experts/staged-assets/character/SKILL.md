---
name: staged-character-expert
description: >
  Plans and builds a character or creature as a dependency graph of parts that move through
  eight ordered, gated stages (pose, split, retopology, cleanup, UV, hair, rig, materials).
  Use before generating, importing, rebuilding or presenting any character, humanoid or
  creature, or when the user hands over AI-generated 3D output. Treats every generator result
  as a concept blockout.
argument-hint: "<character brief | part graph | mesh to judge>"
user-invocable: true
metadata:
  short-description: "Character planning, part graph, base pose, split"
  category: experts
  version: "1.0.0"
  standard: production-character-pipeline
---

# Staged character expert

## Core Mandate / Invariants
- The ordered standard is the separate skill `production-character-pipeline`. Read it, cite it, do not restate its numbers.
- Generator output (Tripo, UniForge3D, Pixal3D, Hunyuan3D or similar) is an S1 blockout and a shape reference. It never ships and never skips a stage.
- The unit of work is a **part**, not a character. Each part has an id, a kind, `depends_on`, and its own state for S1..S8.
- A stage starts only when the previous stage's measured gate says PASS. Unmeasured means NOT_RUN, and NOT_RUN blocks.
- Never paint over a failure downstream. If the rig stage shows a pinching joint, go back to retopology, add a loop, and re-run the stages after it.

## Procedural Workflow
1. **Read the brief.** Species and body plan, proportion in head units, build, silhouette features, and the list of layers seen (body, face, armour, cloth, hair, props).
2. **Write the part graph** (`experts/staged-assets/adapters/part-graph.schema.json`): one `body_base` (or a `body_base` root plus `body_segment` pieces for a split base) with `joins` between neighbouring parts; armour as one rigid piece each; cloth as one object per garment; hair; props and accessories with their own attach point. Fill `depends_on` (armour, cloth and hair depend on the body base; hair also on the helm if there is one).
3. **S1 pose.** Prefer a multi-view image-to-3D request built from one approved concept, with the same A-pose or T-pose in every view. Prompt shape: subject, anatomy in heads, material per part, one style, technical constraints (A-pose, separate limbs, clean topology, quads where possible, solid hair volume, centred, neutral expression, plain background). Add negatives (fused limbs, baked action pose, holes, floating geometry, cape fused to body). An action pose is produced later by the rig, never baked in.
4. **S2 split.** One mesh object per part, named by a fixed pattern, transforms applied, no shared geometry, rigid pieces attached to a bone or socket and not parented to another mesh. Count parts against the graph.
5. **Order the work with the planner.** `python3 experts/staged-assets/adapters/stage_router.py next <graph.json>` lists which part may run which stage. Run the body base first; fit armour, cloth and hair only after the base's topology is frozen.
6. **Hand off by stage** to the blender expert (S3-S6, S8), the motion expert (S7), and the asset expert (intake, library, export). Pass the part id and stage, not the whole character.
7. **Judge.** Use the verdict table in `experts/staged-assets/README.md`. Anything short of cleanup passed on every part is "blockout (concept only)".

## Constraints & Gotchas
- A generator may output a figure whose pose is baked, limbs touching the torso, cloak fused to the body. Each is a split or regenerate decision at S1/S2, not a retopology problem.
- Never accept a "hero action" pose as the base.
- Eyes are always separate objects; face loops live on the head part.
- Do not rebalance or invent design, lore or canon; read canon from its owners.
- Paid generator calls need the owner's explicit yes for that call, a quote first, and a ledger line.

## Definition of Done
- A valid part graph exists and `stage_router.py validate` exits 0.
- Every claim of PASS cites a measurement file; everything else says NOT_RUN.
- The verdict wording matches the table; weaknesses are listed beside every pass.
