#!/usr/bin/env python3
"""Generate the canonical-JSON cross-check cases (deterministic, seed 20261004).

Each case is raw JSON text. The reference side (room-kernel hash.ts) does
JSON.parse -> canonical -> sha256; the Rust side does serde_json::from_str ->
canonical_json -> sha256_hex. Both must be byte-identical.
"""
import json, random, struct, os, sys

cases = []
def add(cid, text):
    cases.append({"id": cid, "json": text})

# key ordering
add("keys.basic", '{"b":1,"a":{"d":[1,2],"c":null}}')
add("keys.case", '{"b":1,"B":2,"a":3,"A":4,"_":5,"~":6,"":7}')
add("keys.array_index", '{"b":1,"10":2,"9":3,"0":4,"a":5,"2":6}')
add("keys.not_index", '{"01":1,"1":2,"-1":3,"1.5":4,"4294967294":5,"4294967295":6,"4294967296":7," 1":8,"1e3":9}')
add("keys.years", '{"2026":{"q":1},"2024":{"q":2},"total":3,"2025":{"q":4}}')
add("keys.unicode_bmp_vs_astral", '{"\\uff61":1,"\\ud83d\\ude00":2,"\\u00e9":3,"e":4,"\\ue000":5,"z":6}')
add("keys.proto_dropped", '{"__proto__":1,"a":2,"n":{"__proto__":{"x":1},"k":"__proto__"}}')
add("keys.nested_mix", '{"z":[{"b":1,"a":2},{"3":0,"1":0}],"a":{"y":{"x":{}}}}')
# numbers
for i, t in enumerate(["0","-0","-0.0","1.0","1.5","-1.5","100","1e21","1e20","123456789012345680000",
          "1e-6","1e-7","0.000001234","0.1","0.30000000000000004","5e-324","1.7976931348623157e308",
          "9007199254740991","9007199254740992","9007199254740993","-9007199254740993",
          "18446744073709551615","-9223372036854775808","1E2","2.5e-3","12345678901234567890.5","1e100","-1e-100","4.35","0.5e1"]):
    add(f"num.{i:02d}", f'{{"n":{t}}}')
rng = random.Random(20261004)
floats = []
for i in range(400):
    bits = rng.getrandbits(64)
    f = struct.unpack("<d", struct.pack("<Q", bits))[0]
    if f != f or f in (float("inf"), float("-inf")):
        continue
    floats.append(repr(f).replace("inf", "0"))
for i in range(200):
    floats.append(repr(rng.uniform(-1e6, 1e6)))
    floats.append(repr(round(rng.uniform(0, 1), rng.randint(1, 6))))
add("num.random", "[" + ",".join(floats) + "]")
# strings
ctrl = "".join(chr(c) for c in range(0x20)) + "\x7f"
add("str.controls", json.dumps({"s": ctrl}))
add("str.specials", json.dumps({"s": "quote\" back\\ slash/ tab\t nl\n ls\u2028 ps\u2029 bom\ufeff"}))
add("str.unicode", json.dumps({"s": "caf\u00e9 \u4e2d\u6587 \U0001F600 \U0010FFFF"}, ensure_ascii=False))
add("str.escaped_input", '{"s":"\\u0041\\u00e9\\ud83d\\ude00\\/"}')
# scalars and shapes
add("shape.scalars", '[null,true,false,"",0,[],{}]')
add("shape.top_string", '"hello"')
add("shape.top_number", '1.0')
add("shape.deep", '{"a":[[[[{"z":1,"y":[{"b":2,"a":1}]}]]]]}')
add("shape.whitespace", ' { "b" : [ 1 , 2 ] ,\n "a" : true } ')
# realistic contract-shaped payloads
add("contract.answer", json.dumps({"roomId": "rm_01J", "questionId": "q.update.metric", "expectedCcv": 7,
     "idempotencyKey": "ik_3f2a", "value": {"amount": 1250000.0, "currency": "USD", "asOf": "2026-09-30"},
     "provenance": {"origin_kind": "first_party", "trust_state": "owner_attested", "firstPartyAttestation": True,
                    "extraction": {"agent": None, "tool": "manual", "model": None}, "privateInfluenced": True}}))
# real packets from the repo, if present
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
for rel in sys.argv[1:]:
    p = os.path.join(root, rel)
    with open(p, encoding="utf-8") as fh:
        add("repo." + rel.replace("/", ":"), fh.read())

out = os.path.join(os.path.dirname(__file__), "..", "tests", "fixtures", "canonical", "cases.json")
with open(out, "w", encoding="utf-8") as fh:
    json.dump({"generator": "modes/artifact/xcheck/make_cases.py", "seed": 20261004, "cases": cases}, fh, ensure_ascii=False, indent=1)
    fh.write("\n")
print(f"{len(cases)} cases -> {os.path.normpath(out)}")
