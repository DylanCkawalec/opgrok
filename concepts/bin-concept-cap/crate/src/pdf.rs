//! Minimal deterministic PDF writer for the Cap letter (copied from bin-concept-update; Producer bin-concept-cap). Base-14 fonts
//! (Helvetica, Helvetica-Bold, Courier), uncompressed content, no clock and no ids,
//! so the same lines always give the same bytes. Every text run is one `(...) Tj`
//! line, so a verifier (parity check Q3) can read the FACTS section back. Bar charts are
//! vector rectangles (`re f`) with their labels as ordinary text runs, so a chart's
//! figures can be read back and checked like any other line.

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
    Bars(Bars),
}

/// A vertical bar chart: one bar per label, heights scaled to the largest value.
/// The last bar may be highlighted (the period-end figure a certificate holds).
#[derive(Debug, Clone)]
pub struct Bars {
    pub labels: Vec<String>,
    pub values: Vec<i64>,
    pub value_text: Vec<String>,
    pub highlight_last: bool,
}

/// Height in points a bar chart block takes on the page.
pub const BARS_HEIGHT: i32 = 112;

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
    pub fn bars(&mut self, b: Bars) {
        self.items.push(Item::Bars(b));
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
                Item::Bars(b) => {
                    if y - BARS_HEIGHT < bottom {
                        pages.push(String::new());
                        y = top;
                    }
                    y -= BARS_HEIGHT;
                    pages.last_mut().unwrap().push_str(&bars_ops(b, y));
                }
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
            format!("<< /Title ({}) /Producer (bin-concept-cap) >>", esc(title)),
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

/// Content-stream operators for one bar chart whose block bottom is at `y`.
fn bars_ops(b: &Bars, y: i32) -> String {
    let n = b.values.len().max(1) as i32;
    let (x0, width, h) = (70i32, 470i32, 76i32);
    let base = y + 16;
    let max = b.values.iter().copied().max().unwrap_or(1).max(1);
    let slot = width / n;
    let bw = slot * 3 / 5;
    let mut o = String::new();
    o.push_str(&format!(
        "0.75 0.78 0.82 RG 0.6 w {x0} {base} m {} {base} l S\n",
        x0 + width
    ));
    for (i, v) in b.values.iter().enumerate() {
        let i = i as i32;
        let bh = ((*v).max(0) as i128 * h as i128 / max as i128) as i32;
        let x = x0 + i * slot + (slot - bw) / 2;
        let last = i == n - 1;
        let rgb = if last && b.highlight_last {
            "0.1 0.25 0.45"
        } else {
            "0.55 0.68 0.82"
        };
        o.push_str(&format!("{rgb} rg {x} {base} {bw} {bh} re f\n"));
        if let Some(t) = b.value_text.get(i as usize) {
            o.push_str(&format!(
                "0.2 0.2 0.2 rg\nBT /F1 6 Tf {} {} Td\n({}) Tj\nET\n",
                x - 2,
                base + bh + 3,
                esc(t)
            ));
        }
        if let Some(l) = b.labels.get(i as usize) {
            o.push_str(&format!(
                "0.3 0.3 0.3 rg\nBT /F1 6 Tf {} {} Td\n({}) Tj\nET\n",
                x - 1,
                base - 9,
                esc(l)
            ));
        }
    }
    o
}

/// Read back the `(...) Tj` strings (tests; the parity check reads the same way).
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
    fn bars_are_vector_and_readable() {
        let mut d = Doc::new();
        d.line(Style::Heading, "TRENDS");
        d.bars(Bars {
            labels: vec!["2026-08".into(), "2026-09".into()],
            values: vec![50, 100],
            value_text: vec!["$50".into(), "$100".into()],
            highlight_last: true,
        });
        let a = d.render("t");
        assert_eq!(a, d.render("t"));
        let s = String::from_utf8_lossy(&a);
        assert_eq!(s.matches(" re f").count(), 2);
        assert!(s.contains("0.1 0.25 0.45 rg"), "period-end bar highlighted");
        let t = text_lines(&a);
        assert!(t.contains(&"$100".to_string()) && t.contains(&"2026-09".to_string()));
    }
    #[test]
    fn wraps_with_indent() {
        let w = wrap(&format!("  {}", "word ".repeat(40)), 50);
        assert!(w.len() > 1);
        assert!(w[1].starts_with("    "));
    }
}
