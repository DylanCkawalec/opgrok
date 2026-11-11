//! A stored (uncompressed) zip writer with fixed metadata, so the same entries in the
//! same order always give the same bytes: no clock, no compression level, no host
//! attributes. DOS time 00:00:00 and date 1980-01-01 on every entry.

const DOS_TIME: u16 = 0;
/// ((1980 - 1980) << 9) | (1 << 5) | 1 = 1980-01-01.
const DOS_DATE: u16 = 0x0021;

fn crc_table() -> [u32; 256] {
    let mut t = [0u32; 256];
    for (i, slot) in t.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *slot = c;
    }
    t
}

pub fn crc32(bytes: &[u8]) -> u32 {
    let t = crc_table();
    let mut c = 0xFFFF_FFFFu32;
    for b in bytes {
        c = t[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

fn u16le(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn u32le(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}

/// Write entries in the given order. Names must be unique and ASCII.
pub fn write(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (name, data) in entries {
        if !name.is_ascii() || !seen.insert(name.clone()) {
            return Err(format!("zip entry `{name}` is not ASCII or is repeated"));
        }
        let offset = u32::try_from(out.len()).map_err(|_| "zip too large")?;
        let size = u32::try_from(data.len()).map_err(|_| "entry too large")?;
        let crc = crc32(data);
        let n = name.as_bytes();
        // local file header
        u32le(&mut out, 0x0403_4b50);
        u16le(&mut out, 20);
        u16le(&mut out, 0);
        u16le(&mut out, 0);
        u16le(&mut out, DOS_TIME);
        u16le(&mut out, DOS_DATE);
        u32le(&mut out, crc);
        u32le(&mut out, size);
        u32le(&mut out, size);
        u16le(&mut out, n.len() as u16);
        u16le(&mut out, 0);
        out.extend_from_slice(n);
        out.extend_from_slice(data);
        // central directory record
        u32le(&mut central, 0x0201_4b50);
        u16le(&mut central, 20);
        u16le(&mut central, 20);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, DOS_TIME);
        u16le(&mut central, DOS_DATE);
        u32le(&mut central, crc);
        u32le(&mut central, size);
        u32le(&mut central, size);
        u16le(&mut central, n.len() as u16);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u32le(&mut central, 0);
        u32le(&mut central, offset);
        central.extend_from_slice(n);
    }
    let cd_offset = u32::try_from(out.len()).map_err(|_| "zip too large")?;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);
    u32le(&mut out, 0x0605_4b50);
    u16le(&mut out, 0);
    u16le(&mut out, 0);
    u16le(&mut out, entries.len() as u16);
    u16le(&mut out, entries.len() as u16);
    u32le(&mut out, cd_size);
    u32le(&mut out, cd_offset);
    u16le(&mut out, 0);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crc_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
    #[test]
    fn same_entries_same_bytes_and_no_repeats() {
        let e = vec![("a.txt".to_string(), b"x".to_vec()), ("b/c.xml".to_string(), b"<y/>".to_vec())];
        assert_eq!(write(&e).unwrap(), write(&e).unwrap());
        let mut d = e.clone();
        d.push(("a.txt".into(), vec![]));
        assert!(write(&d).is_err());
    }
}
