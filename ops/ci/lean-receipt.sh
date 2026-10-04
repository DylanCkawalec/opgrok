#!/usr/bin/env bash
# ops/ci/lean-receipt.sh: build proofs/ and write proofs/PROOF_RECEIPT.json, the only thing
# gate rule R9 accepts for `lean_verified`. Linux-safe: no network beyond what lake itself
# needs for an empty package set, and it never reads any API key.
#
#   1. lake build --wfail          (any warning, including `sorry`, fails the build)
#   2. #print axioms per theorem   (from proofs/CONSTRAINTS.json; sorryAx must not appear)
#   3. sha256 of every .lean file and every build input
#
# The receipt has no timestamp or host, so rebuilding the same tree gives the same bytes:
#   ops/ci/lean-receipt.sh && git diff --exit-code proofs/PROOF_RECEIPT.json
# Then `opgrok-mode-gate proofs status --write --promote` computes the statuses.
set -uo pipefail
ROOT="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
cd "$ROOT/proofs" || exit 1
command -v lake >/dev/null && command -v lean >/dev/null || { echo "lean-receipt: lean/lake not on PATH (install elan); no receipt written" >&2; exit 3; }
mkdir -p .lake/audit
lake build --wfail >.lake/lake-build.log 2>&1; BUILD=$?
python3 - "$BUILD" <<'PY'
import hashlib, json, pathlib, re, subprocess, sys
build_rc = int(sys.argv[1])
P = pathlib.Path('.')
sha = lambda p: "sha256:" + hashlib.sha256(p.read_bytes()).hexdigest()
cons = json.load(open('CONSTRAINTS.json'))['constraints']
lean_cons = [c for c in cons if c.get('lean')]
audit = P / '.lake/audit/Axioms.lean'
audit.write_text("import SupergrokTracn\n" + "".join(f"#print axioms {c['lean']['theorem']}\n" for c in lean_cons))
if build_rc == 0:
    a = subprocess.run(['lake', 'env', 'lean', str(audit)], capture_output=True, text=True)
    audit_rc, out = a.returncode, a.stdout + a.stderr
else:
    audit_rc, out = None, "skipped: build failed"
(P / '.lake/axioms.txt').write_text(out)
ax = {}
for line in out.splitlines():
    m = re.match(r"'?([^' ]+)'? (?:depends on axioms: \[(.*)\]|does not depend on any axioms)", line.strip())
    if m:
        ax[m.group(1)] = [x.strip() for x in (m.group(2) or '').split(',') if x.strip()]
thms = []
for c in lean_cons:
    t = c['lean']['theorem']
    used = ax.get(t)
    allowed = {'propext', 'Quot.sound', 'Classical.choice', *c['lean'].get('permitted_axioms', [])}
    thms.append({"constraint": c['id'], "theorem": t, "kernel_checked": used is not None and audit_rc == 0,
                 "axioms": used, "axioms_ok": used is not None and 'sorryAx' not in used and set(used) <= allowed})
files = sorted(str(p) for p in P.rglob('*.lean') if '.lake' not in p.parts)
files += [f for f in ['lean-toolchain', 'lakefile.lean', 'lakefile.toml', 'lake-manifest.json'] if (P / f).exists()]
ver = subprocess.run(['lean', '--version'], capture_output=True, text=True).stdout.strip()
r = {"spec": "supergrok-tracn.proof-receipt.v1", "lean": ver,
     "build": {"command": "lake build --wfail", "exit_code": build_rc},  # no log hash: the log depends on lake cache state
     "axiom_audit": {"command": "lake env lean .lake/audit/Axioms.lean (#print axioms per CONSTRAINTS.json theorem)",
                     "exit_code": audit_rc, "output_sha256": "sha256:" + hashlib.sha256(out.encode()).hexdigest()},
     "files": {f"proofs/{f}": sha(P / f) for f in sorted(set(files))},
     "theorems": thms}
open('PROOF_RECEIPT.json', 'w').write(json.dumps(r, indent=2, sort_keys=True) + "\n")
ok = build_rc == 0 and audit_rc == 0 and all(t['kernel_checked'] and t['axioms_ok'] for t in thms)
for t in thms:
    print(f"{t['constraint']:<8} {t['theorem']:<40} kernel_checked={t['kernel_checked']} axioms={t['axioms']}")
print(f"build exit {build_rc}, axiom audit exit {audit_rc}; receipt {'OK' if ok else 'records a FAILURE'} -> proofs/PROOF_RECEIPT.json")
sys.exit(0 if ok else 2)
PY
