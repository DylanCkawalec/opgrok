//! Role views of one sealed packet. Share is derived, never toggled: a section's
//! visibility for a role comes from `schemas/visibility.catalog.csv` (section x role ->
//! full | own | pointer | count | hidden). A view only ever copies or narrows what the
//! packet already holds; `is_subset` proves it for every view the build writes.

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

pub const ROLES: [&str; 4] = ["founder", "investor", "lp", "observer"];
pub const LEVELS: [&str; 5] = ["full", "own", "pointer", "count", "hidden"];

/// section -> role -> level
pub type Catalog = BTreeMap<String, BTreeMap<String, String>>;

/// Parse the visibility catalog (`section,founder,investor,lp,observer,rule`).
pub fn parse_catalog(text: &str) -> Result<Catalog, String> {
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty());
    let header: Vec<&str> = lines
        .next()
        .ok_or("empty visibility catalog")?
        .split(',')
        .collect();
    if header.get(..5) != Some(&["section", "founder", "investor", "lp", "observer"][..]) {
        return Err(format!("visibility catalog header is {header:?}"));
    }
    let mut c = Catalog::new();
    for l in lines {
        let cells: Vec<&str> = l.splitn(6, ',').collect();
        if cells.len() < 5 {
            return Err(format!("short visibility row: {l}"));
        }
        let mut m = BTreeMap::new();
        for (i, role) in ROLES.iter().enumerate() {
            let lvl = cells[i + 1].trim();
            if !LEVELS.contains(&lvl) {
                return Err(format!(
                    "{}: level `{lvl}` for {role} is not one of {LEVELS:?}",
                    cells[0]
                ));
            }
            m.insert(role.to_string(), lvl.to_string());
        }
        c.insert(cells[0].trim().to_string(), m);
    }
    Ok(c)
}

fn section_value(p: &Value, section: &str) -> Value {
    match section {
        "questions.answered" | "questions.open" => {
            let want_open = section == "questions.open";
            Value::Array(
                p["questions"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|q| (q["status"] == "open") == want_open)
                    .cloned()
                    .collect(),
            )
        }
        s => p[s].clone(),
    }
}

fn pointer(section: &str, v: &Value) -> Value {
    let pick = |x: &Value, keys: &[&str]| {
        let mut m = Map::new();
        for k in keys {
            m.insert(k.to_string(), x[*k].clone());
        }
        Value::Object(m)
    };
    match section {
        "readiness" => pick(v, &["gate", "required", "requiredResolved", "ratio"]),
        "currentContext" => pick(v, &["erdSha256", "packetSchemaSha256", "ledgerSha256"]),
        "sourceRegister" => Value::Array(
            v.as_array()
                .into_iter()
                .flatten()
                .map(|x| pick(x, &["id", "sha256", "origin"]))
                .collect(),
        ),
        "slots" => Value::Array(
            v.as_array()
                .into_iter()
                .flatten()
                .map(|x| pick(x, &["id", "trustState"]))
                .collect(),
        ),
        "holders" => Value::Array(
            v.as_array()
                .into_iter()
                .flatten()
                .map(|x| pick(x, &["holderId", "kind"]))
                .collect(),
        ),
        _ => match v {
            Value::Array(a) => json!({"count": a.len()}),
            other => other.clone(),
        },
    }
}

fn own(section: &str, v: &Value, viewer: &str) -> Value {
    let mine = |x: &Value| match section {
        "holders" => x["holderId"] == viewer,
        "questions.open" | "questions.answered" => x["askedBy"] == format!("investor:{viewer}"),
        _ => false,
    };
    Value::Array(
        v.as_array()
            .into_iter()
            .flatten()
            .filter(|x| mine(x))
            .cloned()
            .collect(),
    )
}

/// Project the packet for `role` (and the holder id `viewer` for investor and LP views).
pub fn view(
    p: &Value,
    role: &str,
    viewer: Option<&str>,
    catalog: &Catalog,
    catalog_sha: &str,
) -> Value {
    let mut sections = Map::new();
    let mut levels = Map::new();
    let mut hidden = Vec::new();
    for (section, roles) in catalog {
        let lvl = roles.get(role).map(|s| s.as_str()).unwrap_or("hidden");
        levels.insert(section.clone(), json!(lvl));
        let v = section_value(p, section);
        let out = match lvl {
            "full" => v,
            "own" => own(section, &v, viewer.unwrap_or("")),
            "pointer" => pointer(section, &v),
            "count" => json!({"count": v.as_array().map(|a| a.len()).unwrap_or(0)}),
            _ => {
                hidden.push(section.clone());
                continue;
            }
        };
        sections.insert(section.clone(), out);
    }
    json!({
        "kind": "tracn.update-view", "specVersion": 1, "synthetic": p["synthetic"],
        "role": role, "viewer": viewer,
        "packet": {"contentHash": p["contentHash"], "version": p["version"], "status": p["status"], "period": p["period"]["id"], "roomId": p["roomId"]},
        "visibility": {"catalog": "schemas/visibility.catalog.csv", "sha256": catalog_sha, "levels": levels},
        "sections": sections, "hidden": hidden,
        "rule": "A view is the sealed packet narrowed by role x section (visibility.catalog.csv). It never adds a figure, never shows a Draft value, and has no share toggle.",
    })
}

/// Every value a view carries is in the packet: `full` sections equal the packet's,
/// `own` sections are sub-lists, `pointer` objects copy only packet keys.
pub fn is_subset(v: &Value, p: &Value) -> Result<(), String> {
    let levels = v["visibility"]["levels"]
        .as_object()
        .ok_or("view has no levels")?;
    for (section, val) in v["sections"].as_object().into_iter().flatten() {
        let src = section_value(p, section);
        match levels.get(section).and_then(|l| l.as_str()).unwrap_or("") {
            "full" if *val != src => {
                return Err(format!("{section}: full view differs from the packet"))
            }
            "own" => {
                for x in val.as_array().into_iter().flatten() {
                    if !src.as_array().map(|a| a.contains(x)).unwrap_or(false) {
                        return Err(format!(
                            "{section}: own view carries an entry the packet does not"
                        ));
                    }
                }
            }
            "pointer" => {
                let check = |x: &Value, s: &Value| {
                    x.as_object()
                        .into_iter()
                        .flatten()
                        .all(|(k, y)| k == "count" || s[k] == *y)
                };
                let ok = match (val, &src) {
                    (Value::Array(a), Value::Array(b)) => a.iter().zip(b).all(|(x, s)| check(x, s)),
                    (x, s) => check(x, s),
                };
                if !ok {
                    return Err(format!(
                        "{section}: pointer view carries a value the packet does not"
                    ));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn packet() -> Value {
        json!({"contentHash": "sha256:x", "version": 1, "status": "sealed", "period": {"id": "2026-Q3"}, "roomId": "r",
               "kpis": [{"kpiRole": "cash", "display": "$1"}],
               "holders": [{"holderId": "a", "kind": "fund", "fields": {"investedCapital": {"value": "1"}}},
                           {"holderId": "b", "kind": "angel", "fields": {"investedCapital": {"value": "2"}}}],
               "questions": [{"id": "q.1", "status": "open", "askedBy": "investor:a"}, {"id": "q.2", "status": "open", "askedBy": "investor:b"},
                             {"id": "q.3", "status": "answered", "askedBy": "investor:b"}],
               "readiness": {"gate": "passed", "blockers": ["secret"], "required": 1, "requiredResolved": 1, "ratio": 1.0},
               "narrative": {"status": "Draft"}})
    }
    const CAT: &str = "section,founder,investor,lp,observer,rule\nkpis,full,full,full,full,x\nholders,full,own,own,hidden,x\nquestions.open,full,own,hidden,hidden,x\nquestions.answered,full,full,hidden,full,x\nreadiness,full,pointer,pointer,pointer,x\nnarrative,full,full,hidden,full,x\n";

    #[test]
    fn investor_sees_only_own_holding_and_questions() {
        let c = parse_catalog(CAT).unwrap();
        let p = packet();
        let v = view(&p, "investor", Some("a"), &c, "sha256:c");
        assert_eq!(v["sections"]["holders"].as_array().unwrap().len(), 1);
        assert_eq!(v["sections"]["holders"][0]["holderId"], "a");
        assert_eq!(v["sections"]["questions.open"].as_array().unwrap().len(), 1);
        assert!(
            v["sections"]["readiness"].get("blockers").is_none(),
            "blockers are founder-only"
        );
        is_subset(&v, &p).unwrap();
    }

    #[test]
    fn hidden_sections_are_absent_and_listed() {
        let c = parse_catalog(CAT).unwrap();
        let p = packet();
        let v = view(&p, "observer", None, &c, "sha256:c");
        assert!(v["sections"].get("holders").is_none());
        assert!(v["hidden"].as_array().unwrap().contains(&json!("holders")));
        is_subset(&v, &p).unwrap();
        let f = view(&p, "founder", None, &c, "sha256:c");
        assert_eq!(f["sections"]["holders"], p["holders"]);
    }

    #[test]
    fn tampered_view_fails_subset() {
        let c = parse_catalog(CAT).unwrap();
        let p = packet();
        let mut v = view(&p, "investor", Some("a"), &c, "sha256:c");
        v["sections"]["kpis"][0]["display"] = json!("$2");
        assert!(is_subset(&v, &p).is_err());
        let mut w = view(&p, "investor", Some("a"), &c, "sha256:c");
        w["sections"]["holders"] = p["holders"].clone();
        w["sections"]["holders"][1]["fields"]["investedCapital"]["value"] = json!("9");
        assert!(is_subset(&w, &p).is_err());
    }

    #[test]
    fn bad_level_is_refused() {
        assert!(parse_catalog(
            "section,founder,investor,lp,observer,rule\nkpis,full,toggle,full,full,x\n"
        )
        .is_err());
    }
}
