//! Minimal, deterministic PDF writer (Helvetica, uncompressed text). The same input
//! always gives the same bytes, so the pack hash is reproducible. Text is kept to
//! printable ASCII so `(...) Tj` strings can be read back by a verifier.

pub fn ascii(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '—' | '–' => '-',
            '·' | '•' => '*',
            '’' | '‘' => '\'',
            '“' | '”' => '"',
            '→' => '>',
            c if (' '..='~').contains(&c) => c,
            _ => '?',
        })
        .collect()
}

fn esc(s: &str) -> String {
    ascii(s)
        .replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}

/// Wrap long lines at `width` characters.
pub fn wrap(lines: &[String], width: usize) -> Vec<String> {
    let mut out = Vec::new();
    for l in lines {
        let l = ascii(l);
        if l.len() <= width {
            out.push(l);
            continue;
        }
        let indent = l.len() - l.trim_start().len();
        let mut cur = String::new();
        for w in l.split_whitespace() {
            if !cur.is_empty() && cur.len() + 1 + w.len() > width {
                out.push(cur);
                cur = " ".repeat(indent + 2);
            }
            if !cur.trim().is_empty() {
                cur.push(' ');
            } else if cur.is_empty() {
                cur.push_str(&" ".repeat(indent));
            }
            cur.push_str(w);
        }
        if !cur.trim().is_empty() {
            out.push(cur);
        }
    }
    out
}

/// Render text lines into a letter-size PDF, 56 lines per page.
pub fn render(title: &str, lines: &[String]) -> Vec<u8> {
    let lines = wrap(lines, 95);
    let pages: Vec<&[String]> = if lines.is_empty() {
        vec![&[][..]]
    } else {
        lines.chunks(56).collect()
    };
    let n = pages.len();
    // objects: 1 catalog, 2 pages, 3 font, 4 info, then per page: page obj, content obj
    let mut objs: Vec<String> = Vec::new();
    objs.push("<< /Type /Catalog /Pages 2 0 R >>".into());
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 5 + 2 * i)).collect();
    objs.push(format!(
        "<< /Type /Pages /Kids [{}] /Count {n} >>",
        kids.join(" ")
    ));
    objs.push(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
    );
    objs.push(format!(
        "<< /Title ({}) /Producer (bin-concept-desk) >>",
        esc(title)
    ));
    for (i, page) in pages.iter().enumerate() {
        let mut c = String::from("BT /F1 10 Tf 13 TL 50 750 Td\n");
        for l in page.iter() {
            c.push_str(&format!("({}) Tj T*\n", esc(l)));
        }
        c.push_str(&format!(
            "ET\nBT /F1 8 Tf 50 30 Td (page {} of {n}) Tj ET\n",
            i + 1
        ));
        objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>", 6 + 2 * i));
        objs.push(format!("<< /Length {} >>\nstream\n{c}endstream", c.len()));
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for off in offsets {
        out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /Info 4 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objs.len() + 1
        )
        .as_bytes(),
    );
    out
}

/// Read back the `(...) Tj` strings (used by tests and by the APPENDIX parity check's fact check).
#[cfg_attr(not(test), allow(dead_code))]
pub fn text_lines(pdf: &[u8]) -> Vec<String> {
    let s = String::from_utf8_lossy(pdf);
    let mut out = Vec::new();
    for l in s.lines() {
        if let Some(rest) = l.strip_prefix('(') {
            if let Some(end) = rest.rfind(") Tj") {
                out.push(
                    rest[..end]
                        .replace("\\(", "(")
                        .replace("\\)", ")")
                        .replace("\\\\", "\\"),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_and_readable() {
        let lines = vec!["FACTS — certified".to_string(), "x (y) \\ z".to_string()];
        let a = render("t", &lines);
        assert_eq!(a, render("t", &lines));
        assert!(a.starts_with(b"%PDF-1.4"));
        let t = text_lines(&a);
        assert_eq!(t[0], "FACTS - certified");
        assert_eq!(t[1], "x (y) \\ z");
    }
}
