//! Verified feeds: a manifest pins every feed's bytes by sha256 and declares the
//! record schema. A feed whose bytes do not match the pin is refused (fail closed).

use opgrok_circuit_artifact::{sha256_tag, FieldType, SchemaRef};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fmt;
use std::path::{Path, PathBuf};

pub const MANIFEST_SPEC: &str = "supergrok-tracn.feeds.v1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerifiedFeed {
    pub id: String,
    /// `dataset` (local, versioned file) or `feed` (external; not implemented yet).
    pub kind: String,
    /// Path relative to the manifest directory.
    pub uri: String,
    pub version: String,
    /// Pin: `sha256:<hex>` of the exact bytes.
    pub sha256: String,
    pub as_of: String,
    pub record_schema: SchemaRef,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeedManifest {
    pub spec: String,
    pub feeds: Vec<VerifiedFeed>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FeedError {
    Io(String),
    UnknownFeed(String),
    PinMismatch {
        feed: String,
        pinned: String,
        actual: String,
    },
    Unsupported(String),
    Parse(String),
    Schema(String),
}

impl fmt::Display for FeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FeedError::Io(s) => write!(f, "io: {s}"),
            FeedError::UnknownFeed(s) => write!(f, "feed `{s}` is not in the verified manifest"),
            FeedError::PinMismatch {
                feed,
                pinned,
                actual,
            } => {
                write!(f, "feed `{feed}` bytes {actual} do not match pin {pinned}")
            }
            FeedError::Unsupported(s) => write!(f, "unsupported feed kind: {s}"),
            FeedError::Parse(s) => write!(f, "parse: {s}"),
            FeedError::Schema(s) => write!(f, "schema: {s}"),
        }
    }
}

impl std::error::Error for FeedError {}

/// Bytes fetched from a feed, already checked against the pin.
#[derive(Debug, Clone)]
pub struct FeedBytes {
    pub bytes: Vec<u8>,
    pub sha256: String,
}

/// Any feed: a local dataset today, an HTTP feed later. `fetch` must return bytes
/// that match the manifest pin or an error.
pub trait Feed {
    fn descriptor(&self) -> &VerifiedFeed;
    fn fetch(&self) -> Result<FeedBytes, FeedError>;
}

pub struct LocalFileFeed {
    pub desc: VerifiedFeed,
    pub base_dir: PathBuf,
}

impl Feed for LocalFileFeed {
    fn descriptor(&self) -> &VerifiedFeed {
        &self.desc
    }
    fn fetch(&self) -> Result<FeedBytes, FeedError> {
        let path = self.base_dir.join(&self.desc.uri);
        let bytes =
            std::fs::read(&path).map_err(|e| FeedError::Io(format!("{}: {e}", path.display())))?;
        let actual = sha256_tag(&bytes);
        if actual != self.desc.sha256 {
            return Err(FeedError::PinMismatch {
                feed: self.desc.id.clone(),
                pinned: self.desc.sha256.clone(),
                actual,
            });
        }
        Ok(FeedBytes {
            bytes,
            sha256: actual,
        })
    }
}

impl FeedManifest {
    pub fn load(path: &Path) -> Result<(FeedManifest, PathBuf), FeedError> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| FeedError::Io(format!("{}: {e}", path.display())))?;
        let m: FeedManifest =
            serde_json::from_str(&raw).map_err(|e| FeedError::Parse(e.to_string()))?;
        if m.spec != MANIFEST_SPEC {
            return Err(FeedError::Parse(format!(
                "manifest spec {} != {MANIFEST_SPEC}",
                m.spec
            )));
        }
        let base = path.parent().map(Path::to_path_buf).unwrap_or_default();
        Ok((m, base))
    }

    pub fn open(&self, id: &str, base_dir: &Path) -> Result<Box<dyn Feed>, FeedError> {
        let d = self
            .feeds
            .iter()
            .find(|f| f.id == id)
            .ok_or_else(|| FeedError::UnknownFeed(id.into()))?;
        match d.kind.as_str() {
            "dataset" => Ok(Box::new(LocalFileFeed {
                desc: d.clone(),
                base_dir: base_dir.to_path_buf(),
            })),
            other => Err(FeedError::Unsupported(other.into())),
        }
    }
}

/// Parse a simple CSV (header row, comma separated, no quoting) into typed rows and
/// validate each row against `schema`. Number / Integer fields are converted.
pub fn parse_csv(bytes: &[u8], schema: &SchemaRef) -> Result<Vec<Map<String, Value>>, FeedError> {
    let text = std::str::from_utf8(bytes).map_err(|e| FeedError::Parse(e.to_string()))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'));
    let header: Vec<&str> = lines
        .next()
        .ok_or_else(|| FeedError::Parse("empty csv".into()))?
        .split(',')
        .map(str::trim)
        .collect();
    let mut rows = Vec::new();
    for (i, line) in lines.enumerate() {
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        if cells.len() != header.len() {
            return Err(FeedError::Parse(format!(
                "row {}: {} cells, header has {}",
                i + 1,
                cells.len(),
                header.len()
            )));
        }
        let mut row = Map::new();
        for (h, c) in header.iter().zip(cells) {
            let ty = schema
                .fields
                .iter()
                .find(|f| f.name == *h)
                .map(|f| f.ty)
                .unwrap_or(FieldType::String);
            let v = match ty {
                _ if c.is_empty() => Value::Null,
                FieldType::Number => c
                    .parse::<f64>()
                    .map(Value::from)
                    .map_err(|e| FeedError::Parse(format!("row {} `{h}`: {e}", i + 1)))?,
                FieldType::Integer => c
                    .parse::<i64>()
                    .map(Value::from)
                    .map_err(|e| FeedError::Parse(format!("row {} `{h}`: {e}", i + 1)))?,
                FieldType::Bool => Value::Bool(c == "true"),
                _ => Value::String(c.to_string()),
            };
            row.insert(h.to_string(), v);
        }
        let as_val = Value::Object(row);
        schema.validate(&as_val).map_err(|v| {
            FeedError::Schema(format!(
                "row {}: {}",
                i + 1,
                v.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("; ")
            ))
        })?;
        let Value::Object(row) = as_val else {
            unreachable!()
        };
        rows.push(row);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use opgrok_circuit_artifact::FieldSpec;

    fn schema() -> SchemaRef {
        SchemaRef::new(
            "t.row",
            1,
            vec![
                FieldSpec::req("subject", FieldType::String, ""),
                FieldSpec::req("value", FieldType::String, ""),
                FieldSpec::opt("n", FieldType::Number, ""),
            ],
        )
    }

    #[test]
    fn csv_typed_rows() {
        let rows = parse_csv(b"subject,value,n\n# comment\na,1,2.5\nb,x,\n", &schema()).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["n"], Value::from(2.5));
        assert!(rows[1]["n"].is_null());
    }

    #[test]
    fn csv_schema_violation() {
        assert!(matches!(
            parse_csv(b"subject,value,extra\na,1,z\n", &schema()),
            Err(FeedError::Schema(_))
        ));
        assert!(matches!(
            parse_csv(b"subject,value,n\na,1,notnum\n", &schema()),
            Err(FeedError::Parse(_))
        ));
    }

    #[test]
    fn pin_mismatch_fails_closed() {
        let dir = std::env::temp_dir().join(format!("sg-m1-feed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("d.csv"), "subject,value\na,1\n").unwrap();
        let desc = VerifiedFeed {
            id: "d".into(),
            kind: "dataset".into(),
            uri: "d.csv".into(),
            version: "1".into(),
            sha256: "sha256:deadbeef".into(),
            as_of: "".into(),
            record_schema: schema(),
            description: "".into(),
        };
        let f = LocalFileFeed {
            desc: desc.clone(),
            base_dir: dir.clone(),
        };
        assert!(matches!(f.fetch(), Err(FeedError::PinMismatch { .. })));
        let good = LocalFileFeed {
            desc: VerifiedFeed {
                sha256: sha256_tag(b"subject,value\na,1\n"),
                ..desc
            },
            base_dir: dir.clone(),
        };
        assert!(good.fetch().is_ok());
        let _ = std::fs::remove_dir_all(dir);
    }
}
