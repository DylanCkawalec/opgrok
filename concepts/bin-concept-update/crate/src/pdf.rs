//! Minimal deterministic PDF writer for the update packet and letter. Base-14 fonts
//! (Helvetica, Helvetica-Bold, Courier), uncompressed content, no clock and no ids,
//! so the same lines always give the same bytes. Every text run is one `(...) Tj`
//! line, so a verifier (Mode 4 Q3) can read the FACTS section back.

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Title,
    Heading,
    Text,
    Small,
    Mono,
    Warn,
}

impl Style {
    /// (font resource, size, leading, wrap width in chars, rgb)
    fn spec(self) -> (&'static str, u32, u32, usize, &'static str) {
        match self {
            Style::Title => ("F2", 15, 22, 70, "0.08 0.12 0.2"),
            Style::Heading => ("F2", 10, 17, 95, "0.1 0.25 0.45"),
            Style::Text => ("F1", 9, 12, 108, "0 0 0"),
            Style::Small => ("F1", 8, 11, 122, "0.3 0.3 0.3"),
            Style::Mono => ("F3", 8, 11, 104, "0 0 0"),
            Style::Warn => ("F2", 8, 12, 120, "0.65 0.2 0.05"),
        }
    }
}

enum Item {
    Line(Style, String),
    Rule,
    Blank,
}

#[derive(Default)]
pub struct Doc {
    items: Vec<Item>,
}

/// Wrap at `width` characters; continuation lines keep the indent plus two spaces.
pub fn wrap(l: &str, width: usize) -> Vec<String> {
    let l = ascii(l);
    if l.len() <= width {
        return vec![l];
    }
    let indent = l.len() - l.trim_start().len();
    let mut out = Vec::new();
    let mut cur = " ".repeat(indent);
    for w in l.split_whitespace() {
        if !cur.trim().is_empty() && cur.len() + 1 + w.len() > width {
            out.push(cur);
            cur = " ".repeat(indent + 2);
        }
        if !cur.trim().is_empty() {
            cur.push(' ');
        }
        cur.push_str(w);
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

impl Doc {
    pub fn new() -> Self {
        Doc::default()
    }
    pub fn line(&mut self, st: Style, text: &str) {
        self.items.push(Item::Line(st, text.to_string()));
    }
    pub fn rule(&mut self) {
        self.items.push(Item::Rule);
    }
    pub fn blank(&mut self) {
        self.items.push(Item::Blank);
    }

    pub fn render(&self, title: &str) -> Vec<u8> {
        // lay out into pages
        let (top, bottom) = (752i32, 54i32);
        let mut pages: Vec<String> = vec![String::new()];
        let mut y = top;
        let push = |pages: &mut Vec<String>, y: &mut i32, lead: i32, body: String| {
            if *y - lead < bottom {
                pages.push(String::new());
                *y = top;
            }
            *y -= lead;
            let cur = pages.last_mut().unwrap();
            cur.push_str(&body.replace("{Y}", &y.to_string()));
        };
        for it in &self.items {
            match it {
                Item::Blank => push(&mut pages, &mut y, 6, String::new()),
                Item::Rule => push(
                    &mut pages,
                    &mut y,
                    8,
                    "0.75 0.78 0.82 RG 0.6 w 50 {Y} m 562 {Y} l S\n".to_string(),
                ),
                Item::Line(st, text) => {
                    let (f, size, lead, width, rgb) = st.spec();
                    for l in wrap(text, width) {
                        push(
                            &mut pages,
                            &mut y,
                            lead as i32,
                            format!(
                                "{rgb} rg\nBT /{f} {size} Tf 50 {{Y}} Td\n({}) Tj\nET\n",
                                esc(&l)
                            ),
                        );
                    }
                }
            }
        }
        let n = pages.len();
        let mut objs: Vec<String> = vec![
            "<< /Type /Catalog /Pages 2 0 R >>".into(),
            format!(
                "<< /Type /Pages /Kids [{}] /Count {n} >>",
                (0..n).map(|i| format!("{} 0 R", 7 + 2 * i)).collect::<Vec<_>>().join(" ")
            ),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".into(),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>".into(),
            format!("<< /Title ({}) /Producer (bin-concept-update) >>", esc(title)),
        ];
        for (i, body) in pages.iter().enumerate() {
            let mut c = body.clone();
            c.push_str(&format!(
                "0.4 0.4 0.4 rg\nBT /F1 7 Tf 50 30 Td\n({} - page {} of {n}) Tj\nET\n",
                esc(title),
                i + 1
            ));
            objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R >> >> /Contents {} 0 R >>", 8 + 2 * i));
            objs.push(format!("<< /Length {} >>\nstream\n{c}endstream", c.len()));
        }
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = Vec::new();
        for (i, o) in objs.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
        }
        let xref = out.len();
        out.extend_from_slice(
            format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes(),
        );
        for off in offsets {
            out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R /Info 6 0 R >>\nstartxref\n{xref}\n%%EOF\n",
                objs.len() + 1
            )
            .as_bytes(),
        );
        out
    }
}

/// Read back the `(...) Tj` strings (tests; Mode 4 reads the same way).
#[cfg_attr(not(test), allow(dead_code))]
pub fn text_lines(pdf: &[u8]) -> Vec<String> {
    let s = String::from_utf8_lossy(pdf);
    s.lines()
        .filter_map(|l| {
            l.strip_prefix('(').and_then(|r| {
                r.rfind(") Tj").map(|e| {
                    r[..e]
                        .replace("\\(", "(")
                        .replace("\\)", ")")
                        .replace("\\\\", "\\")
                })
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_paged_and_readable() {
        let mut d = Doc::new();
        d.line(Style::Title, "Title — x");
        d.line(Style::Heading, "FACTS - certified");
        for i in 0..120 {
            d.line(Style::Mono, &format!("  row {i} (a) \\ b"));
        }
        let a = d.render("t");
        assert_eq!(a, d.render("t"));
        assert!(a.starts_with(b"%PDF-1.4"));
        let t = text_lines(&a);
        assert_eq!(t[0], "Title - x");
        assert_eq!(t[2], "  row 0 (a) \\ b");
        assert!(String::from_utf8_lossy(&a).contains("/Count 2"));
    }
    #[test]
    fn wraps_with_indent() {
        let w = wrap(&format!("  {}", "word ".repeat(40)), 50);
        assert!(w.len() > 1);
        assert!(w[1].starts_with("    "));
    }
}
