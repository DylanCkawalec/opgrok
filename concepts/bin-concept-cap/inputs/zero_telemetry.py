#!/usr/bin/env python3
"""Make docs/out reproducible: zero the wall-clock fields of envelope telemetry.

Envelope telemetry (`wall_time_us`, transition `at_us`) is the run's own stopwatch. It is declared
"not part of the content hash" (modes/artifact/src/lib.rs `Telemetry`), so zeroing it changes no
content_hash, certificate or pack member, but without it two identical builds differ in every
envelope and `just ship cap` never reaches a fixed point. Only those two integer fields are
rewritten, in place, byte for byte otherwise. Usage: zero_telemetry.py <docs/out dir>
"""
import re
import sys
from pathlib import Path

RX = re.compile(rb'("(?:wall_time_us|at_us)":\s*)\d+')
out = Path(sys.argv[1])
n = 0
for p in sorted(out.rglob("*.json")):
    b = p.read_bytes()
    nb = RX.sub(rb"\g<1>0", b)
    if nb != b:
        p.write_bytes(nb)
        n += 1
print(f"zero_telemetry: {n} file(s) in {out} (wall_time_us, at_us -> 0; not hashed)")
