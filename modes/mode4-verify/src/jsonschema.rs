//! A small JSON Schema (draft 2020-12) validator for the subset the supergrok-tracn
//! schemas use. An unsupported keyword is an error, never a silent pass.

use regex::Regex;
use serde_json::Value;

const ANNOTATIONS: &[&str] = &[
    "$schema",
    "$id",
    "title",
    "description",
    "format",
    "default",
    "examples",
    "$comment",
    "deprecated",
    "readOnly",
];
const SUPPORTED: &[&str] = &[
    "type",
    "properties",
    "required",
    "additionalProperties",
    "items",
    "enum",
    "const",
    "oneOf",
    "anyOf",
    "allOf",
    "not",
    "minItems",
    "maxItems",
    "minimum",
    "maximum",
    "minLength",
    "pattern",
    "$ref",
    "$defs",
];

pub fn validate(schema: &Value, instance: &Value) -> Vec<String> {
    let mut errs = Vec::new();
    check(schema, schema, instance, "$", &mut errs);
    errs
}

fn type_ok(t: &str, v: &Value) -> bool {
    match t {
        "object" => v.is_object(),
        "array" => v.is_array(),
        "string" => v.is_string(),
        "boolean" => v.is_boolean(),
        "null" => v.is_null(),
        "number" => v.is_number(),
        "integer" => v.as_f64().is_some_and(|f| f.fract() == 0.0),
        _ => false,
    }
}

fn resolve<'a>(root: &'a Value, r: &str) -> Option<&'a Value> {
    let p = r.strip_prefix('#')?;
    root.pointer(p)
}

fn check(root: &Value, s: &Value, v: &Value, at: &str, errs: &mut Vec<String>) {
    let Some(obj) = s.as_object() else {
        if s == &Value::Bool(false) {
            errs.push(format!("{at}: schema `false` rejects every value"));
        }
        return;
    };
    for k in obj.keys() {
        if !ANNOTATIONS.contains(&k.as_str())
            && !SUPPORTED.contains(&k.as_str())
            && !k.starts_with("x-")
        {
            errs.push(format!(
                "{at}: unsupported schema keyword `{k}` (Mode 4 refuses to guess)"
            ));
        }
    }
    if let Some(r) = obj.get("$ref").and_then(|r| r.as_str()) {
        match resolve(root, r) {
            Some(t) => check(root, t, v, at, errs),
            None => errs.push(format!("{at}: unresolvable $ref {r}")),
        }
    }
    if let Some(t) = obj.get("type") {
        let ok = match t {
            Value::String(t) => type_ok(t, v),
            Value::Array(ts) => ts.iter().filter_map(|t| t.as_str()).any(|t| type_ok(t, v)),
            _ => false,
        };
        if !ok {
            errs.push(format!("{at}: expected type {t}, got {}", short(v)));
            return;
        }
    }
    if let Some(e) = obj.get("enum").and_then(|e| e.as_array()) {
        if !e.contains(v) {
            errs.push(format!(
                "{at}: {} not in enum {}",
                short(v),
                Value::Array(e.clone())
            ));
        }
    }
    if let Some(c) = obj.get("const") {
        if c != v {
            errs.push(format!("{at}: expected const {c}, got {}", short(v)));
        }
    }
    if let (Some(p), Some(s)) = (obj.get("pattern").and_then(|p| p.as_str()), v.as_str()) {
        match Regex::new(p) {
            Ok(re) if re.is_match(s) => {}
            Ok(_) => errs.push(format!("{at}: \"{s}\" does not match /{p}/")),
            Err(e) => errs.push(format!("{at}: bad pattern {p}: {e}")),
        }
    }
    if let (Some(n), Some(s)) = (obj.get("minLength").and_then(|n| n.as_u64()), v.as_str()) {
        if (s.chars().count() as u64) < n {
            errs.push(format!("{at}: shorter than {n}"));
        }
    }
    if let Some(x) = v.as_f64() {
        if let Some(m) = obj.get("minimum").and_then(|m| m.as_f64()) {
            if x < m {
                errs.push(format!("{at}: {x} < minimum {m}"));
            }
        }
        if let Some(m) = obj.get("maximum").and_then(|m| m.as_f64()) {
            if x > m {
                errs.push(format!("{at}: {x} > maximum {m}"));
            }
        }
    }
    if let Some(a) = v.as_array() {
        if let Some(n) = obj.get("minItems").and_then(|n| n.as_u64()) {
            if (a.len() as u64) < n {
                errs.push(format!("{at}: fewer than {n} items"));
            }
        }
        if let Some(n) = obj.get("maxItems").and_then(|n| n.as_u64()) {
            if (a.len() as u64) > n {
                errs.push(format!("{at}: more than {n} items"));
            }
        }
        if let Some(is) = obj.get("items") {
            for (i, x) in a.iter().enumerate() {
                check(root, is, x, &format!("{at}[{i}]"), errs);
            }
        }
    }
    if let Some(o) = v.as_object() {
        if let Some(req) = obj.get("required").and_then(|r| r.as_array()) {
            for r in req.iter().filter_map(|r| r.as_str()) {
                if !o.contains_key(r) {
                    errs.push(format!("{at}: missing required `{r}`"));
                }
            }
        }
        let props = obj.get("properties").and_then(|p| p.as_object());
        for (k, x) in o {
            match props.and_then(|p| p.get(k)) {
                Some(ps) => check(root, ps, x, &format!("{at}.{k}"), errs),
                None => match obj.get("additionalProperties") {
                    Some(Value::Bool(false)) => {
                        errs.push(format!("{at}: unexpected property `{k}`"))
                    }
                    Some(ap @ Value::Object(_)) => check(root, ap, x, &format!("{at}.{k}"), errs),
                    _ => {}
                },
            }
        }
    }
    for (kw, need) in [("oneOf", 1usize), ("anyOf", 0)] {
        if let Some(subs) = obj.get(kw).and_then(|x| x.as_array()) {
            let ok = subs
                .iter()
                .filter(|sub| validate_from(root, sub, v).is_empty())
                .count();
            if (kw == "oneOf" && ok != need) || (kw == "anyOf" && ok == 0) {
                errs.push(format!(
                    "{at}: {kw} matched {ok} of {} branches",
                    subs.len()
                ));
            }
        }
    }
    if let Some(subs) = obj.get("allOf").and_then(|x| x.as_array()) {
        for sub in subs {
            check(root, sub, v, at, errs);
        }
    }
    if let Some(n) = obj.get("not") {
        if validate_from(root, n, v).is_empty() {
            errs.push(format!("{at}: matched a `not` schema"));
        }
    }
}

fn validate_from(root: &Value, s: &Value, v: &Value) -> Vec<String> {
    let mut e = Vec::new();
    check(root, s, v, "$", &mut e);
    e
}

fn short(v: &Value) -> String {
    let s = v.to_string();
    if s.len() > 60 {
        format!("{}…", &s[..60])
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn subset_works_and_unknown_keywords_fail() {
        let s = json!({"type": "object", "required": ["a"], "additionalProperties": false,
            "properties": {"a": {"type": "string", "pattern": "^cert-[0-9a-f]{4}$"}, "b": {"$ref": "#/$defs/n"}},
            "$defs": {"n": {"enum": [1, 2]}}});
        assert!(validate(&s, &json!({"a": "cert-00ff", "b": 2})).is_empty());
        assert_eq!(
            validate(&s, &json!({"a": "cert-zz", "c": 1, "b": 3})).len(),
            3
        );
        assert!(!validate(&json!({"uniqueItems": true}), &json!([1])).is_empty());
        let one = json!({"oneOf": [{"type": "null"}, {"type": "object", "required": ["x"]}]});
        assert!(validate(&one, &Value::Null).is_empty());
        assert!(!validate(&one, &json!({})).is_empty());
    }
}
