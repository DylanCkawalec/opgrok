---
name: staged-asset-expert
description: >
  Owns asset intake, provenance, licence recording, library entry, export and the "ready"
  verdict for characters, creatures, props and other 3D assets built through the staged
  pipeline. Use when importing, admitting, exporting, filing or labelling an asset, or when
  someone calls an asset "ready" or "final". Refuses to label raw generator output as a
  finished character.
argument-hint: "<asset id | file | part graph>"
user-invocable: true
metadata:
  short-description: "Asset intake, provenance, export, ready verdict"
  category: experts
  version: "1.0.0"
  standard: production-character-pipeline
---

# Staged asset expert

## Core Mandate / Invariants
- The ordered standard is the separate skill `production-character-pipeline`. This expert applies it at the edges: what comes in, what goes out, and what the asset may be called.
- A raw generator file (Tripo, UniForge3D, Pixal3D, Hunyuan3D or similar) is filed as `concept_blockout`. It cannot be labelled character, creature, hero or ready until every part has passed the gates and the export file has a passing validation tied to its exact hash.
- An asset is a part graph, not a file. The library entry stores one record per part sharing one skeleton.
- No paid call, install, delete or overwrite without the owner's explicit yes. No secrets or environment values in any record.

## Procedural Workflow
1. **Intake.** Record origin (`generator`, `hand_built`, `library`, `derived`), source reference, licence terms and a content hash for every incoming file. Anything with non-commercial or unclear terms is look-dev only and carries that tag.
2. **Classify.** If origin is `generator`, set the part's role to `blockout_reference` and open the graph at S1. Do not skip to rig or materials.
3. **Plan.** Create or load the part graph (`experts/staged-assets/adapters/part-graph.schema.json`); `stage_router.py validate` must exit 0.
4. **Delegate by stage.** Retopology, cleanup, UV, hair and materials go to the blender expert; rig and deformation to the motion expert; pose and split to the character expert.
5. **Library entry** (one folder per asset): per-part files, one `blueprint.json` listing every part with parent bone or socket, material and licence, a `manifest.json` with hashes, units, height, sockets and cost, and a checksum list.
6. **Export.** Run the export validation on the plain and the modifier-evaluated mesh. Failures block export. Export one file per part on the shared skeleton, then hash the files.
7. **Verdict.** Use the verdict table in `experts/staged-assets/README.md`. State what was not measured.

## Constraints & Gotchas
- A model format that only carries triangles cannot prove quad topology; topology rows are NOT_RUN there, and NOT_RUN blocks. Supply the quad source.
- Changing topology after a stage passed invalidates later stages; re-run them.
- Units are metres, +Z up, feet on the ground plane, transforms applied.
- Evidence folders are additive: dated subfolders with a checksum list; never overwrite.

## Definition of Done
- Every incoming file has origin, terms and hash recorded.
- Every outgoing file is tied to a passing validation of that exact hash.
- The label on the asset matches the verdict table.
