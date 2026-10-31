# Staged asset experts

Four expert skills and one adapter contract that make an agent build a 3D character or creature **in pieces, in order, with a measured gate between every step**, instead of accepting whatever an AI generator returns.

| Expert | Owns | File |
|---|---|---|
| character | planning the part graph, the clean base pose, part split, who attaches to whom | `character/SKILL.md` |
| blender | retopology, cleanup, UV, hair cards and materials as scripted, read-only-measured Blender work | `blender/SKILL.md` |
| asset | intake, licence and provenance, library entry, export, the "ready" verdict | `asset/SKILL.md` |
| motion | rig, deformation test, poses and animation, only after the rig stage passes | `motion/SKILL.md` |
| adapters | the tool-neutral MCP adapter contract plus a stdlib part-graph planner | `adapters/` |

The detailed, measured standard is kept in a separate skill named `production-character-pipeline`. These files point at it by name and do not repeat it. Read it before generating, importing, rebuilding or presenting any character.

## The eight stages (generic)

```
S1 pose -> S2 split -> S3 retopology -> S4 cleanup -> S5 UV -> S6 hair -> S7 rig + deformation test -> S8 materials
```

Each stage has a measured gate. A stage may start only when the previous stage's gate says PASS. A gate with no measured number is NOT_RUN, and NOT_RUN blocks. A good-looking render is never a pass.

## Generator output is an S1 blockout, only

Output from an image-to-3D or text-to-3D generator (for example Tripo, UniForge3D, Pixal3D, Hunyuan3D) is a **concept blockout and a shape reference**. It is never the final mesh and never skips a stage. Typical signatures, each a reason to rebuild rather than patch:

- dense triangle soup, no edge loops, no loops at joints
- non-manifold edges, holes, internal faces, duplicate vertices, zero-area faces
- limbs, armour, cloak and props fused into one shell
- a melted face with no eye sockets, eyes not separate
- an action pose baked into the geometry
- hair as one blob or as floating slivers
- no skeleton, or weights that candy-wrap
- one uniform material
- missing or overlapping UVs
- feet floating or sunk

Treat the generator's mesh as input to S2 (split) and as the target that S3 (retopology) shrinks a clean quad mesh onto. Licence terms differ between generators: record the terms next to the file and keep anything non-commercial as look-dev only. Paid generator calls need the owner's explicit yes each time.

## Plan the asset as a dependency graph of parts

Do not treat a character as one mesh. List parts, say what each depends on, and keep one stage state per part. Order of dependency:

1. the body: one `body_base`, or a base split into a `body_base` root plus `body_segment` pieces (limbs, neck, head), exactly one of them without a body dependency (the skeleton owner)
2. `face` pieces (eyes, lids, teeth), attached to the head
3. `armor` pieces: one rigid shell per piece, fitted to the body base after its topology is frozen
4. `cloth` pieces: one object per garment, skinned from the body base
5. `hair`: a volume under cards or strands, fitted to the head or helm
6. `prop` and `accessory`: stand-alone assets with their own attach socket

Schema and planner: `adapters/part-graph.schema.json`, `adapters/stage_router.py`, `adapters/example-part-graph.json`. Run `python3 adapters/stage_router.py next adapters/example-part-graph.json` to see which part may run which stage next. Tests: `python3 -m unittest discover -s experts/staged-assets/adapters -p 'test_*.py'`.

Rules the planner enforces:

- a part may only mark a stage PASS if every earlier stage is PASS or marked NA with a reason
- a part may enter retopology only after every part it depends on has passed split (the parts it is fitted against exist)
- a part may enter rig only after the parts it depends on have passed rig (the skeleton owner first)
- cleanup, UV, hair and materials are per part: no neighbour rule, only the part's own earlier stages
- parts that meet at a joint or seam are linked by a shared edge (`joins`). Ring counts at a joint are a mutual constraint, not a one-way dependency, so joined parts are retopologised and rigged as one batch: the group passes together, and only when each join reaches the minimum combined ring count it declares (`min_summed`, required on every join; a shared ring counts once). The check is a minimum, not an equality
- no cycles; at most one `body_base`; exactly one body root
- every recorded stage status except NOT_RUN and NA (so PASS and FAIL) needs every earlier stage PASS or NA
- an asset-level stage passes only when every part has passed it (or marked it NA)
- an asset that still contains raw generator output with no passed cleanup is reported as a blockout

## Verdict wording

| Verdict | Needs |
|---|---|
| blockout (concept only) | anything less than cleanup passed on every part |
| cleanup passed | S4 on every part |
| UV passed | S5 |
| rig-ready | S6 |
| animation-ready | S7 including the extreme-pose deformation test |
| showcase candidate | S8 and a beauty render under a neutral lighting rig |

Say "not measured" for anything not measured. Report weaknesses beside every pass.

## Safety

- No paid call, install, delete or overwrite without the owner's explicit approval.
- No secrets, keys or environment values in any report or evidence file.
- Heavy Blender work runs one process at a time.
