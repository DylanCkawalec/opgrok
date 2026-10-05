# Pass log — bin-concept-desk

| Date (PT) | Pass | Result |
|---|---|---|
| 2026-10-03 | First concept pass. Layout mirrored from `APPENDIX/desk/docs` (read-only). Binary `bin-concept-desk` builds the pack; Mode 4 report (old name for the APPENDIX parity report) in `out/mode4/` (not part of the proposed doc set). | see `out/mode4/READINESS.md` |
| 2026-10-03 | Policy: no xAI call on Linux; Mode 3 replay fixture only. pcvc points tagged in `schemas/probe-routing.json`. | applied |
| 2026-10-04 17:35–17:55 (PT) | Spec v2 reseal: `CERTIFICATE.json` sealed with `pack_v2::seal` (room-kernel port; production uses room-kernel TypeScript); binding header in graph/source/rag (`graphSha256`), graph `events`, `provenance` (sources owner 3 / tracn 0; findings none 28, no probe resolution), per-element `contract` fields, `claimCertificates` (12). Schema drift fixed: `graph.schema.json` evidence declares `origin`, `url`, `page`, `sourceId`; 4 MAPPING rows added (check_mapping PASS 8/8, 6/6, 50/50). Docs: `PACK.md`, `pcvc/PROVENANCE-REMAP.md`. Checks: APPENDIX parity READY 16/16; `verify_pack_port.py out out/tamper` ok / fails closed (member hash mismatch); `test_mapping_skeleton.py` OK; two rebuilds equal outside run telemetry (28 byte-identical, 13 telemetry-only, 3 telemetry-bearing: mode4 READINESS.json/.md, envelope.json). | see `out/mode4/READINESS.md` |
