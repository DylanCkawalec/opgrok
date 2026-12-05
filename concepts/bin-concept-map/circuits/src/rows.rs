//! The row shape shared by the placements, the previous sealed map, the vendor imports,
//! the cross-app rows, the room notes, the private overlay and the derived table. Comma separated, header row, `#` comment lines, no
//! quoting (the Mode 1 dataset loader reads the same subset), so a cell never holds a
//! comma.

use std::collections::BTreeMap;

pub const HEADER: &str = "subject,attribute,period,unit,value,as_of,source,note";
pub const FIELDS: [&str; 8] = [
    "subject",
    "attribute",
    "period",
    "unit",
    "value",
    "as_of",
    "source",
    "note",
];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Row {
    pub subject: String,
    pub attribute: String,
    pub period: String,
    pub unit: String,
    pub value: String,
    pub as_of: String,
    pub source: String,
    pub note: String,
}

impl Row {
    pub fn new(subject: &str, attribute: &str, period: &str, unit: &str, value: &str) -> Row {
        Row {
            subject: subject.into(),
            attribute: attribute.into(),
            period: period.into(),
            unit: unit.into(),
            value: value.into(),
            ..Default::default()
        }
    }
    fn cells(&self) -> [&str; 8] {
        [
            &self.subject,
            &self.attribute,
            &self.period,
            &self.unit,
            &self.value,
            &self.as_of,
            &self.source,
            &self.note,
        ]
    }
}

/// Parse rows. Unknown columns are an error (the record schema is closed); missing
/// optional columns are empty.
pub fn parse(bytes: &[u8]) -> Result<Vec<Row>, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("csv utf8: {e}"))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'));
    let header: Vec<&str> = lines
        .next()
        .ok_or("empty csv")?
        .split(',')
        .map(str::trim)
        .collect();
    for h in &header {
        if !FIELDS.contains(h) {
            return Err(format!("unknown column `{h}`"));
        }
    }
    let mut out = Vec::new();
    for (i, l) in lines.enumerate() {
        let cells: Vec<&str> = l.split(',').map(str::trim).collect();
        if cells.len() != header.len() {
            return Err(format!(
                "row {}: {} cells, header has {}",
                i + 1,
                cells.len(),
                header.len()
            ));
        }
        let m: BTreeMap<&str, &str> = header.iter().copied().zip(cells).collect();
        let g = |k: &str| m.get(k).copied().unwrap_or("").to_string();
        out.push(Row {
            subject: g("subject"),
            attribute: g("attribute"),
            period: g("period"),
            unit: g("unit"),
            value: g("value"),
            as_of: g("as_of"),
            source: g("source"),
            note: g("note"),
        });
    }
    Ok(out)
}

/// Write rows in the canonical order (sorted), with an optional comment preamble.
pub fn write(comment: &[&str], rows: &[Row]) -> Result<String, String> {
    let mut rows = rows.to_vec();
    rows.sort();
    let mut s = String::new();
    for c in comment {
        s.push_str("# ");
        s.push_str(c);
        s.push('\n');
    }
    s.push_str(HEADER);
    s.push('\n');
    for r in &rows {
        for c in r.cells() {
            if c.contains(',') || c.contains('\n') {
                return Err(format!("cell `{c}` holds a comma or newline"));
            }
        }
        s.push_str(&r.cells().join(","));
        s.push('\n');
    }
    Ok(s)
}

/// (attribute, period) -> row. Two rows on one key is an error: the circuit refuses to
/// pick one (the Mode 1 verifier calls the same case `ambiguous`).
pub fn index<'a>(
    rows: &'a [Row],
    subject: &str,
) -> Result<BTreeMap<(String, String), &'a Row>, String> {
    let mut m = BTreeMap::new();
    for r in rows.iter().filter(|r| r.subject == subject) {
        if m.insert((r.attribute.clone(), r.period.clone()), r)
            .is_some()
        {
            return Err(format!(
                "ambiguous: two rows for {} {} {}",
                subject, r.attribute, r.period
            ));
        }
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_sorted() {
        let rows = vec![
            Row::new("s", "b", "2026-02", "USD", "2"),
            Row::new("s", "a", "2026-01", "USD", "1"),
        ];
        let csv = write(&["synthetic"], &rows).unwrap();
        assert!(csv.starts_with("# synthetic\nsubject,"));
        let back = parse(csv.as_bytes()).unwrap();
        assert_eq!(back[0].attribute, "a");
        assert_eq!(back.len(), 2);
    }
    #[test]
    fn refuses_commas_and_duplicates() {
        let mut r = Row::new("s", "a", "p", "text", "x,y");
        assert!(write(&[], &[r.clone()]).is_err());
        r.value = "x".into();
        assert!(index(&[r.clone(), r], "s").is_err());
        assert!(parse(b"subject,extra\ns,1\n").is_err());
    }
}
