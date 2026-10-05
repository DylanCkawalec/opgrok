# concepts/: one bin-concept per TRACN app

```text
concepts/
  bin-concept-template/   scaffold source (not a workspace member): LAYOUT.json, crate/*.tmpl, docs/schemas/*
  bin-concept-desk/       first concept, against APPENDIX/desk (read-only)
    CONCEPT.json          spec supergrok-tracn.concept.v1: app, binary, baseline pin (tree sha256, 49 paths), byte-copies
    docs/                 mirrors APPENDIX/desk/docs path for path, plus binary docs in docs/schemas/
    inputs/               feeds.json, datasets/, intake.json, erd.graph.json, Mode 3 request + replay fixture
    crate/                opgrok-concept-desk -> bin-concept-desk (mode1): build · certify · trace · verify-pack
```

**Why a top-level `concepts/` folder:** app concepts are not modes. `modes/` holds the shared mode crates
(artifact, m1, m2, m3, m4, gate). Each concept sits next to the others with the same shape. Each
concept crate is listed explicitly in the workspace `Cargo.toml`. The folder is `schemas/`, not
`schema/`, because the baseline uses `schemas/`.

A new concept:

```bash
opgrok-mode-gate concept new <app> --baseline <APPENDIX> [--like <app>]   # writes stubs + SCAFFOLD-TODO.md, never inside the baseline
opgrok-mode-gate concept pin concepts/bin-concept-<app> --baseline <APPENDIX>
opgrok-m4 verify concepts/bin-concept-<app> --baseline <APPENDIX>          # APPENDIX parity NOT READY until stubs are replaced
```

Rules: `docs/CANONICAL_APP_MODEL.md` and `docs/ARCHITECTURE_MODES.md` (R8, R11-R15).
