//! Canonical JSON + sha256. Canonical form: object keys sorted bytewise, no whitespace,
//! serde_json number/string encoding. Independent of serde_json's `preserve_order` feature.
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn write_canonical(v: &Value, out: &mut String) {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).expect("string"));
                out.push(':');
                write_canonical(&m[*k], out);
            }
            out.push('}');
        }
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(x, out);
            }
            out.push(']');
        }
        other => out.push_str(&serde_json::to_string(other).expect("scalar")),
    }
}

/// Canonical JSON string of any serializable value.
pub fn canonical_json<T: Serialize>(t: &T) -> String {
    let v = serde_json::to_value(t).expect("serializable");
    let mut s = String::new();
    write_canonical(&v, &mut s);
    s
}

pub fn sha256_canonical<T: Serialize>(t: &T) -> String {
    sha256_hex(canonical_json(t).as_bytes())
}

/// Seal = sha256(canonical JSON of the bundle with `seal` removed).
pub fn compute_seal(bundle: &crate::StoryBundle) -> String {
    let mut v = serde_json::to_value(bundle).expect("bundle");
    v.as_object_mut().expect("object").remove("seal");
    sha256_canonical(&v)
}

/// Re-verify a bundle's seal (e.g. after reading a folder back).
pub fn verify_seal(bundle: &crate::StoryBundle) -> bool {
    compute_seal(bundle) == bundle.seal
}
