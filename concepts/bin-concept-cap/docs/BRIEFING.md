# BRIEFING: Cap

The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

## Problem

Every reader retypes the cap table, and each copy drifts from the signed documents. "Fully diluted" changes with its denominator.

## What this concept does

`bin-concept-cap` computes the fully diluted count and every holder's share from the owner's uploads with deterministic circuits, certifies each printed figure against a pinned table, shows contradictions and absences, and seals the result.

## Who it is for

The founder (owner), the investor of record and the fund analyst (readers), and company counsel (evidence steward).

## How it is used

Run `concepts/bin-concept-cap/build.sh`. Read `docs/letter.pdf`; check `docs/CERTIFICATE.json` with `bin-concept-cap verify-pack`.

## Beside the APPENDIX room

Cap is a new app (no APPENDIX room). Its layout follows `APPENDIX/desk/docs` (read-only); the parity check is `opgrok-m4 verify`.
