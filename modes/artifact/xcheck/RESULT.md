# Canonical-JSON cross-check: opgrok Rust vs room-kernel/src/hash.ts

Run 2026-10-04, 15:42-16:20 PT, hourly shift #2 (priority 1 agreed with TRACN SUPERVISOR at 15:23 PT).
Reference: the supervisor's read-only copy `/workspace/bot/supervision/standards/_source/room-kernel-src/hash.ts`
(sha256 `9ee213f7311d976ccf5a2ae9883b0859c7bfa7d205fad11fc19890f71703e484`), transpiled to a temp dir with bun and run under node v20 (V8) and bun (JSC); both agree.
The copy was never written.

## Verdict

**Before this shift: not byte-identical.** 20 of 53 fixture cases differed. **After the fix: 53 of 53 byte-identical**,
plus two throwaway fuzz runs (369,937 numbers and 20,000 random-key objects) with zero differences.

## What differed, and the Rust fix (`modes/artifact/src/lib.rs`, `canonical_json`)

| # | Divergence | room-kernel (JS) | old Rust | Fix |
|---|---|---|---|---|
| 1 | Integer-like keys | array-index keys ("0".."4294967294", no leading zero) first, in numeric order, because JS objects enumerate them first | plain byte sort ("10" before "9") | array-index keys first numerically, then the rest |
| 2 | Non-ASCII key order | `Array.prototype.sort`: UTF-16 code units (astral before U+E000-U+FFFF) | UTF-8 bytes | compare `encode_utf16()` |
| 3 | Integral floats | `1.0` prints `1`, `-0` prints `0` | `1.0`, `-0.0` | ECMA-262 Number::toString |
| 4 | Exponent range | `1e+21`, `100000000000000000000`, `0.000001`, `1e-7` | `1e+20`, `1e-6` | same |
| 5 | Halfway ties | closest digits, ties to even (`1315490761899226.2`) | shortest mode rounded half up (`.3`) | re-round with exact mode (half-even) and keep it if it round-trips |
| 6 | Integers beyond 2^53 | `JSON.parse` rounds to the nearest double (`18446744073709552000`) | exact u64/i64 | round to f64 first, then format |
| 7 | `__proto__` keys | silently dropped (`out["__proto__"] = v` sets the prototype) | kept | dropped, to stay byte-identical |

Strings already matched (`JSON.stringify` and serde_json escape the same set; U+2028/U+2029 and DEL stay raw).

## Impact on seals

Every Desk and Update certificate, envelope and pack was resealed with the new bytes (commit df63177); Mode 4 docs check
still passes for both and the workspace tests pass 180/180. A second rebuild differs only in the recorded git commit
stamp, which is by design.

## Proposals for tracn-api / room-kernel (not adopted here; the API owns contracts)

1. **`__proto__` collision.** Two different documents can share a hash. Proposal: `sortValue` builds with
   `Object.create(null)`, or `canonical()` throws on a `__proto__` key. opgrok concepts never emit that key.
2. **Numbers beyond 2^53 and `-0`** are silently normalized by `JSON.parse`. Proposal: contracts keep money and counts
   as integers within 2^53 or as decimal strings; ids stay strings (they already are).

## Re-run

`modes/artifact/xcheck/run.sh` regenerates `tests/fixtures/canonical/{cases,expected}.json` from the reference and runs
`cargo test -p opgrok-circuit-artifact --test canonical_xcheck`. The Rust test alone is offline (Mode 2).
