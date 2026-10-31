---
name: staged-motion-expert
description: >
  Builds the skeleton, weights, deformation test and animation for a character, and only after
  retopology, cleanup, UV and hair have passed. Use when rigging, posing or animating a
  character, checking joint limits, or judging whether a character is "animation-ready".
  Refuses to rig raw generator output or to hide bad topology with weight painting.
argument-hint: "<part graph | rig file | pose set>"
user-invocable: true
metadata:
  short-description: "Rig, deformation test, poses and animation after the topology gates"
  category: experts
  version: "1.0.0"
  standard: production-character-pipeline
---

# Staged motion expert

## Core Mandate / Invariants
- Rigging is stage S7. It is blocked until S1 to S6 have passed for every part that deforms. The ordered standard is the separate skill `production-character-pipeline`.
- A rig on raw generator output (Tripo, UniForge3D, Pixal3D, Hunyuan3D or similar) is refused: that mesh is a blockout with no joint loops.
- Animation is blocked until the S7 extreme-pose deformation test has passed. A walk cycle on a rig that has not been deformation-tested proves nothing.
- Motion order follows the part graph: the body base is rigged first and owns the skeleton; rigid armour is bound to one bone or socket each; cloth takes weights from the body base and then gets corrective shapes or simulation; hair attaches to the head with a short chain if long; props follow a grip socket.

## Procedural Workflow
1. **Entry check.** `stage_router.py next` must show the part's S7 as ready (its dependencies have passed S7 and its own S1 to S6 are PASS or NA).
2. **Skeleton.** Joints at centres of rotation, not mesh centres. One root, deform bones named by a fixed pattern, left and right mirrored exactly, planar hinges with a consistent roll, sockets for attachments. Keep a game skeleton of deform bones only, one root, at most four influences per vertex, normalised weights.
3. **Weights.** Automatic weights are a start, never the result. Limit to the joint zones the loops cover. Rigid pieces bind 1.0 to one bone.
4. **Joint limits.** Per-axis clinical ranges, enforced on controls and measured on the deform bones.
5. **Extreme-pose deformation test (S7 gate).** Measure, per pose: arms raised, arms forward, deep squat, torso twist, head turn and nod, maximum flex at wrist, elbow and knee, a lunge, an action strike. Gate on joint-limit violations, weight sums and influences, limb volume against rest (candy-wrapper and pinch), edge stretch, inter-part penetration (armour, cloth, hair, props), planted-foot contact and balance for held poses.
6. **On failure go back, do not patch.** A pinching elbow means add a loop at retopology and re-run cleanup, UV and hair, then rig again.
7. **Animate** pose to pose, check every key, then the in-betweens. Root motion lives on the root bone, never on the mesh.
8. **Record** the pose set, the measurements and the label MEASURED, FAIL or NOT_RUN per pose.

## Constraints & Gotchas
- Anatomical range of motion is not collision-free range of motion; the sweep shows which extremes clip. Fix with correctives or pose choice, not by narrowing anatomy.
- Never let one deform bone carry a full forearm twist; split twist over several bones.
- Motion data and rigs derived from point clouds are look-dev unless they pass the same measured gates.

## Definition of Done
- The deformation test table is filled with measured values for every pose.
- `stage_router.py status` reports animation-ready only when S7 is PASS for every deforming part.
- Weaknesses are written beside every pass.
