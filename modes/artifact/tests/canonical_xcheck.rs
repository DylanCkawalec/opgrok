//! Canonical-JSON cross-check against room-kernel/src/hash.ts (TRACN production).
//!
//! `tests/fixtures/canonical/expected.json` is produced by running the real
//! room-kernel `canonical()` + `sha256()` (read-only copy, transpiled to a temp dir)
//! under node over `cases.json`; see `xcheck/run.sh`. This test is offline (Mode 2):
//! it only compares opgrok's Rust output against those committed reference bytes.
use opgrok_circuit_artifact::{canonical_json, sha256_hex};
use serde_json::Value;

fn load(name: &str) -> Value {
    let p = format!(
        "{}/tests/fixtures/canonical/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

#[test]
fn rust_canonical_json_is_byte_identical_to_room_kernel() {
    let cases = load("cases.json");
    let expected = load("expected.json");
    let cases = cases["cases"].as_array().unwrap();
    let results = expected["results"].as_array().unwrap();
    assert_eq!(
        cases.len(),
        results.len(),
        "cases.json and expected.json are out of step; rerun xcheck/run.sh"
    );
    let mut failures = Vec::new();
    for (c, r) in cases.iter().zip(results) {
        assert_eq!(c["id"], r["id"]);
        let v: Value = serde_json::from_str(c["json"].as_str().unwrap()).unwrap();
        let got = canonical_json(&v);
        let want = r["canonical"].as_str().unwrap();
        let sha = sha256_hex(got.as_bytes());
        if got != want || sha != r["sha256"].as_str().unwrap() {
            let at = got
                .bytes()
                .zip(want.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(got.len().min(want.len()));
            let lo = at.saturating_sub(30);
            failures.push(format!(
                "{}: first diff at byte {at}\n   rust: {}\n   ref : {}",
                c["id"].as_str().unwrap(),
                got.get(lo..(at + 40).min(got.len()))
                    .unwrap_or("<non-char boundary>"),
                want.get(lo..(at + 40).min(want.len()))
                    .unwrap_or("<non-char boundary>")
            ));
        }
    }
    println!(
        "canonical xcheck: {}/{} cases byte-identical",
        cases.len() - failures.len(),
        cases.len()
    );
    assert!(
        failures.is_empty(),
        "{} case(s) differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
