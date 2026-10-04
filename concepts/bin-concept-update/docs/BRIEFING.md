# Update — binary concept

## Problem
An investor update is the founder's word. The KPI table is typed by hand, restatements are silent, and the ARR in the update may not be the ARR the investor saw in the VDR at the close. The fund retypes it for its LPs. Nobody can check any of it.

## What this concept does
It proves the Update room's rules with one Mode 1 binary and one Mode 2 crate. Every KPI is computed from pinned owner exports by a deterministic circuit, certified against those bytes, refuted, or left inconclusive. A figure that disagrees with the last sealed update or the sealed VDR packet becomes a CONTRADICTS edge that prints both figures and the delta. The packet it seals (JSON, CSV, PDF) prints only Saved figures; helper prose is labelled GENERATED and may only quote Saved nodes. The same certified nodes roll up into an LP portfolio row.

## Who it is for
The founder who owes the update, the agent (or MCP client) acting for them, the investors who read it, and the fund that reports to its LPs. The binaries are also the evidence the shared package needs before a browser app can rely on it.

## How it is used
`concepts/bin-concept-update/build.sh` regenerates the synthetic inputs, re-derives the KPI table, replays the Mode 3 fixture, builds, runs the smoke paths and the S0 suite, and (with a read-only baseline) Mode 4. `bin-concept-update trace <id>` explains any fact. `bin-concept-update compile --scenario <dir>` emits a packet or a STOP record for any scenario.

## Beside the APPENDIX rooms
Same document set, same trust states, same pack members, same bans discipline. Update is new: no baseline room has its face, and nothing was copied from one. The baseline is read, never written.
