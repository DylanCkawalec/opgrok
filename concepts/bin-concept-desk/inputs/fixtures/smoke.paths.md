# Desk smoke paths (inputs/fixtures/smoke.paths.json)

- `after-cutoff`: inputs/fixtures/after-cutoff.graph.json; desk.c11 refuses a filing dated after the cutoff
- `average-edge`: inputs/fixtures/average-edge.graph.json; desk.c10 refuses an AVERAGE edge
- `bare-numeral`: inputs/fixtures/bare-numeral.graph.json; desk.c9 refuses a numeral no locked measure backs
- `happy`: bin-concept-desk build over inputs/intake.json; verify-pack passes, tamper fails closed
