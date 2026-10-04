# modes/: supergrok-tracn Mode 1 / 2 / 3 / 4 routing

| dir | crate | binary | mode | may link |
|---|---|---|---|---|
| `artifact/` | `opgrok-circuit-artifact` | — | shared | (no workspace crate) |
| `mode1-feeds/` | `opgrok-mode1-feeds` | `opgrok-m1` | mode1 | shared, mode2, mode1 |
| `mode2-runtime/` | `opgrok-mode2-runtime` | `opgrok-m2` | mode2 | shared |
| `mode3-xai/` | `opgrok-mode3-xai` | `opgrok-m3` | mode3 | shared (live HTTP only on macOS) |
| `mode4-verify/` | `opgrok-mode4-verify` | `opgrok-m4` | mode4 | shared, mode2 |
| `gate/` | `opgrok-mode-gate` | `opgrok-mode-gate` | tooling | — |
| `../concepts/bin-concept-desk/crate` | `opgrok-concept-desk` | `bin-concept-desk` | mode1 | shared, mode2, mode1 |

`ROUTING.json` maps each circuit id to its mode and crate/binary, and (for Mode 3) to the bin-concept
it is staged in. `opgrok-mode-gate check` enforces it. Rules: `../docs/ARCHITECTURE_MODES.md` §4 (R1-R15).

```bash
C=concepts/bin-concept-desk B=/workspace/bot/APPENDIX-baseline/APPENDIX      # run from the repo root
opgrok-m1 certify --intake $C/inputs/intake.json --manifest $C/inputs/feeds.json --store /tmp/store
opgrok-m2 graph-check --graph $C/inputs/erd.graph.json
opgrok-m2 simulate --k 4 --c 0.4 --dt 0.001 --steps 10000
opgrok-m3 predict --request $C/inputs/m3-request.json --store $C/docs/out --dry-run    # Linux: dry-run / replay only
bin-concept-desk build --concept $C --now 2026-10-03T20:00:00-07:00
opgrok-m4 verify $C --baseline $B
```

`concepts/bin-concept-desk/inputs/erd.graph.json` is a byte copy of `APPENDIX/desk/docs/graph.json`
(sha256 `937774d8…6c20`). `inputs/datasets/desk-fixture-facts.v1.csv` is synthetic fixture data,
not real financials. `inputs/m3-reply.replay.json` is a hand-written replay fixture, not an xAI output.
