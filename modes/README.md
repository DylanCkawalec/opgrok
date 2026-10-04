# modes/ — supergrok-tracn Mode 1 / 2 / 3 routing

| dir | crate | binary | mode | may link |
|---|---|---|---|---|
| `artifact/` | `opgrok-circuit-artifact` | — | shared | (no workspace crate) |
| `mode1-feeds/` | `opgrok-mode1-feeds` | `opgrok-m1` | mode1 | shared, mode2 |
| `mode2-runtime/` | `opgrok-mode2-runtime` | `opgrok-m2` | mode2 | shared |
| `mode3-xai/` | `opgrok-mode3-xai` | `opgrok-m3` | mode3 | shared |
| `gate/` | `opgrok-mode-gate` | `opgrok-mode-gate` | tooling | — |

`ROUTING.json` maps each circuit id to its mode, crate, binary and (Mode 3) APPENDIX
folder. `opgrok-mode-gate check` enforces it. Rules: `../docs/ARCHITECTURE_MODES.md` §4.

```bash
opgrok-m1 certify --intake examples/desk/intake.json --manifest mode1-feeds/feeds.json --store examples/store
opgrok-m1 trace <cert-id | pred-id | erd-id> --store examples/store
opgrok-m2 graph-check --graph examples/desk/graph.json
opgrok-m2 simulate --k 4 --c 0.4 --dt 0.001 --steps 10000
opgrok-m2 usefulness --graph examples/desk/graph.json --store examples/store
opgrok-m3 predict --request examples/desk/m3-request.json --store examples/store --dry-run
```

`examples/desk/graph.json` is a byte-identical copy of `APPENDIX/desk/docs/graph.json`
(sha256 `937774d8…6c20`). `mode1-feeds/datasets/desk-fixture-facts.v1.csv` is synthetic
fixture data for that fixture room, not real financials.
`examples/desk/m3-reply.replay.json` is a hand-written replay fixture, not an xAI output.
