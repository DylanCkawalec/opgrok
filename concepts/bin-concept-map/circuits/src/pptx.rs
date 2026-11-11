//! A deterministic PPTX writer for the sealed map: one slide per lane, then a gaps
//! slide. Saved placements are solid cards; Draft placements are hollow cards with a
//! dashed outline and their draft reason. Every slide carries a footer with the map
//! id, the cut-off and the map content hash.
//!
//! Determinism: the parts are a fixed list in a fixed order, the zip is stored with
//! DOS date 1980-01-01 (see `zip.rs`), the core properties carry the map cut-off (not
//! a clock), and shape ids come from the card position. The same `Deck` always gives
//! the same bytes; `map.export.pptx` renders twice and compares.

use crate::zip;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub name: String,
    pub saved: bool,
    /// Draft reason (`no_source`, `fetched_after_cutoff`); empty when Saved.
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lane {
    pub id: String,
    pub label: String,
    pub cards: Vec<Card>,
    /// Typed absence code when the lane has no Saved placement.
    pub absence: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deck {
    pub market: String,
    pub map_id: String,
    pub cutoff: String,
    pub content_hash: String,
    pub lanes: Vec<Lane>,
}

const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const HDR: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const REL_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const R_DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SLIDE_W: i64 = 12_192_000;
const SLIDE_H: i64 = 6_858_000;
const SAVED_FILL: &str = "1F4E79";
const DRAFT_LINE: &str = "7F7F7F";

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            _ => o.push(c),
        }
    }
    o
}

fn rels(items: &[(&str, &str, &str)]) -> String {
    let mut s = format!("{HDR}<Relationships xmlns=\"{REL_NS}\">");
    for (id, ty, target) in items {
        s.push_str(&format!("<Relationship Id=\"{id}\" Type=\"{ty}\" Target=\"{target}\"/>"));
    }
    s.push_str("</Relationships>");
    s
}

fn grp() -> &'static str {
    r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>"#
}

/// One run of text per paragraph.
#[allow(clippy::too_many_arguments)]
fn text_box(id: u32, name: &str, x: i64, y: i64, cx: i64, cy: i64, paras: &[(&str, u32, bool, &str)], geom: &str, fill_line: &str) -> String {
    let mut body = String::new();
    for (t, sz, bold, color) in paras {
        body.push_str(&format!(
            "<a:p><a:r><a:rPr lang=\"en-US\" sz=\"{sz}\" b=\"{}\" dirty=\"0\"><a:solidFill><a:srgbClr val=\"{color}\"/></a:solidFill></a:rPr><a:t>{}</a:t></a:r></a:p>",
            if *bold { 1 } else { 0 },
            esc(t)
        ));
    }
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"{geom}\"><a:avLst/></a:prstGeom>{fill_line}</p:spPr><p:txBody><a:bodyPr wrap=\"square\" lIns=\"91440\" rIns=\"91440\" anchor=\"ctr\"/><a:lstStyle/>{body}</p:txBody></p:sp>",
        esc(name)
    )
}

fn card_shape(id: u32, i: usize, c: &Card) -> String {
    let (col, row) = ((i % 3) as i64, (i / 3) as i64);
    let (x, y) = (457_200 + col * 3_840_000, 1_600_000 + row * 1_500_000);
    if c.saved {
        text_box(id, &format!("Saved card {}", i + 1), x, y, 3_600_000, 1_200_000,
            &[(&c.name, 2000, true, "FFFFFF"), ("Saved: sourced before the cut-off", 1200, false, "FFFFFF")],
            "roundRect", &format!("<a:solidFill><a:srgbClr val=\"{SAVED_FILL}\"/></a:solidFill><a:ln w=\"12700\"><a:solidFill><a:srgbClr val=\"{SAVED_FILL}\"/></a:solidFill></a:ln>"))
    } else {
        text_box(id, &format!("Draft card {}", i + 1), x, y, 3_600_000, 1_200_000,
            &[(&c.name, 2000, true, DRAFT_LINE), (&format!("Draft (hollow): {}", c.reason), 1200, false, DRAFT_LINE)],
            "roundRect", &format!("<a:noFill/><a:ln w=\"19050\"><a:solidFill><a:srgbClr val=\"{DRAFT_LINE}\"/></a:solidFill><a:prstDash val=\"dash\"/></a:ln>"))
    }
}

fn plain(id: u32, name: &str, x: i64, y: i64, cx: i64, cy: i64, paras: &[(&str, u32, bool, &str)]) -> String {
    text_box(id, name, x, y, cx, cy, paras, "rect", "<a:noFill/>")
}

fn footer(d: &Deck, id: u32) -> String {
    let t = format!("{} | cut-off {} | content hash {}", d.map_id, d.cutoff, d.content_hash);
    plain(id, "Footer", 457_200, SLIDE_H - 640_000, SLIDE_W - 914_400, 400_000, &[(&t, 1000, false, "595959")])
}

fn slide(shapes: &str) -> String {
    format!("{HDR}<p:sld {NS}><p:cSld><p:spTree>{}{shapes}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>", grp())
}

pub fn lane_slide(d: &Deck, lane: &Lane) -> String {
    let saved = lane.cards.iter().filter(|c| c.saved).count();
    let sub = format!("{} | {} Saved, {} Draft", d.market, saved, lane.cards.len() - saved);
    let mut s = plain(2, "Title", 457_200, 300_000, SLIDE_W - 914_400, 700_000, &[(&lane.label, 3200, true, "1F1F1F")]);
    s.push_str(&plain(3, "Subtitle", 457_200, 1_000_000, SLIDE_W - 914_400, 450_000, &[(&sub, 1400, false, "595959")]));
    let mut id = 4;
    for (i, c) in lane.cards.iter().enumerate() {
        s.push_str(&card_shape(id, i, c));
        id += 1;
    }
    if let Some(code) = &lane.absence {
        let t = format!("Absence: {code}. No company is placed in this lane.");
        s.push_str(&text_box(id, "Absence", 457_200, 1_600_000, 7_200_000, 1_200_000, &[(&t, 1800, true, DRAFT_LINE)],
            "rect", &format!("<a:noFill/><a:ln w=\"19050\"><a:solidFill><a:srgbClr val=\"{DRAFT_LINE}\"/></a:solidFill><a:prstDash val=\"sysDot\"/></a:ln>")));
        id += 1;
    }
    s.push_str(&footer(d, id));
    slide(&s)
}

pub fn gaps_slide(d: &Deck) -> String {
    let mut lines: Vec<String> = Vec::new();
    for l in &d.lanes {
        if let Some(code) = &l.absence {
            lines.push(format!("{}: Absence {}", l.label, code));
        }
    }
    for l in &d.lanes {
        for c in l.cards.iter().filter(|c| !c.saved) {
            lines.push(format!("{} in {}: Draft {}", c.name, l.label, c.reason));
        }
    }
    if lines.is_empty() {
        lines.push("No gaps: every lane holds a Saved placement.".into());
    }
    let mut s = plain(2, "Title", 457_200, 300_000, SLIDE_W - 914_400, 700_000, &[("Gaps and Draft placements", 3200, true, "1F1F1F")]);
    let paras: Vec<(&str, u32, bool, &str)> = lines.iter().map(|l| (l.as_str(), 1600, false, "1F1F1F")).collect();
    s.push_str(&plain(3, "Gaps", 457_200, 1_200_000, SLIDE_W - 914_400, 4_600_000, &paras));
    s.push_str(&footer(d, 4));
    slide(&s)
}

fn theme() -> String {
    let fill3 = "<a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>".repeat(3);
    let ln3 = "<a:ln w=\"9525\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:ln>".repeat(3);
    let eff3 = "<a:effectStyle><a:effectLst/></a:effectStyle>".repeat(3);
    let mut clr = String::new();
    for (k, v) in [("dk2", "44546A"), ("lt2", "E7E6E6"), ("accent1", "1F4E79"), ("accent2", "ED7D31"), ("accent3", "A5A5A5"),
        ("accent4", "FFC000"), ("accent5", "5B9BD5"), ("accent6", "70AD47"), ("hlink", "0563C1"), ("folHlink", "954F72")] {
        clr.push_str(&format!("<a:{k}><a:srgbClr val=\"{v}\"/></a:{k}>"));
    }
    format!(
        "{HDR}<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" name=\"Map\"><a:themeElements><a:clrScheme name=\"Map\"><a:dk1><a:srgbClr val=\"000000\"/></a:dk1><a:lt1><a:srgbClr val=\"FFFFFF\"/></a:lt1>{clr}</a:clrScheme><a:fontScheme name=\"Map\"><a:majorFont><a:latin typeface=\"Calibri\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:majorFont><a:minorFont><a:latin typeface=\"Calibri\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont></a:fontScheme><a:fmtScheme name=\"Map\"><a:fillStyleLst>{fill3}</a:fillStyleLst><a:lnStyleLst>{ln3}</a:lnStyleLst><a:effectStyleLst>{eff3}</a:effectStyleLst><a:bgFillStyleLst>{fill3}</a:bgFillStyleLst></a:fmtScheme></a:themeElements><a:objectDefaults/><a:extraClrSchemeLst/></a:theme>"
    )
}

fn master() -> String {
    let lvl = "<a:lvl1pPr><a:defRPr sz=\"1800\"/></a:lvl1pPr>";
    format!(
        "{HDR}<p:sldMaster {NS}><p:cSld><p:spTree>{}</p:spTree></p:cSld><p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/><p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle>{lvl}</p:titleStyle><p:bodyStyle>{lvl}</p:bodyStyle><p:otherStyle>{lvl}</p:otherStyle></p:txStyles></p:sldMaster>",
        grp()
    )
}

fn layout() -> String {
    format!("{HDR}<p:sldLayout {NS} type=\"blank\" preserve=\"1\"><p:cSld name=\"Blank\"><p:spTree>{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>", grp())
}

fn presentation(n: usize) -> String {
    let ids: String = (0..n).map(|i| format!("<p:sldId id=\"{}\" r:id=\"rId{}\"/>", 256 + i, i + 2)).collect();
    format!("{HDR}<p:presentation {NS} saveSubsetFonts=\"1\"><p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rId1\"/></p:sldMasterIdLst><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx=\"{SLIDE_W}\" cy=\"{SLIDE_H}\"/><p:notesSz cx=\"6858000\" cy=\"9144000\"/></p:presentation>")
}

fn content_types(n: usize) -> String {
    let p = "application/vnd.openxmlformats-officedocument.presentationml";
    let mut s = format!("{HDR}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/>");
    let mut o = |part: &str, ty: &str| s.push_str(&format!("<Override PartName=\"{part}\" ContentType=\"{ty}\"/>"));
    o("/ppt/presentation.xml", &format!("{p}.presentation.main+xml"));
    o("/ppt/slideMasters/slideMaster1.xml", &format!("{p}.slideMaster+xml"));
    o("/ppt/slideLayouts/slideLayout1.xml", &format!("{p}.slideLayout+xml"));
    for i in 1..=n {
        o(&format!("/ppt/slides/slide{i}.xml"), &format!("{p}.slide+xml"));
    }
    o("/ppt/theme/theme1.xml", "application/vnd.openxmlformats-officedocument.theme+xml");
    o("/ppt/presProps.xml", &format!("{p}.presProps+xml"));
    o("/ppt/viewProps.xml", &format!("{p}.viewProps+xml"));
    o("/ppt/tableStyles.xml", &format!("{p}.tableStyles+xml"));
    o("/docProps/core.xml", "application/vnd.openxmlformats-package.core-properties+xml");
    o("/docProps/app.xml", "application/vnd.openxmlformats-officedocument.extended-properties+xml");
    s.push_str("</Types>");
    s
}

fn core(d: &Deck) -> String {
    let at = format!("{}T00:00:00Z", d.cutoff);
    format!("{HDR}<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"><dc:title>{}</dc:title><dc:creator>bin-concept-map</dc:creator><dc:description>SYNTHETIC map export {}</dc:description><dcterms:created xsi:type=\"dcterms:W3CDTF\">{at}</dcterms:created><dcterms:modified xsi:type=\"dcterms:W3CDTF\">{at}</dcterms:modified></cp:coreProperties>", esc(&d.market), esc(&d.map_id))
}

fn app(n: usize) -> String {
    format!("{HDR}<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\"><Application>bin-concept-map</Application><Slides>{n}</Slides></Properties>")
}

/// The slide XML, in deck order: one per lane, then the gaps slide.
pub fn slides(d: &Deck) -> Vec<String> {
    let mut v: Vec<String> = d.lanes.iter().map(|l| lane_slide(d, l)).collect();
    v.push(gaps_slide(d));
    v
}

/// The package parts in their fixed order.
pub fn parts(d: &Deck) -> Vec<(String, Vec<u8>)> {
    let sl = slides(d);
    let n = sl.len();
    let mut v: Vec<(String, String)> = vec![
        ("[Content_Types].xml".into(), content_types(n)),
        ("_rels/.rels".into(), rels(&[
            ("rId1", &format!("{R_DOC}/officeDocument"), "ppt/presentation.xml"),
            ("rId2", "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties", "docProps/core.xml"),
            ("rId3", &format!("{R_DOC}/extended-properties"), "docProps/app.xml"),
        ])),
        ("docProps/app.xml".into(), app(n)),
        ("docProps/core.xml".into(), core(d)),
        ("ppt/presentation.xml".into(), presentation(n)),
    ];
    let mut pr: Vec<(String, String, String)> = vec![("rId1".into(), format!("{R_DOC}/slideMaster"), "slideMasters/slideMaster1.xml".into())];
    for i in 1..=n {
        pr.push((format!("rId{}", i + 1), format!("{R_DOC}/slide"), format!("slides/slide{i}.xml")));
    }
    for (k, (ty, t)) in [("presProps", "presProps.xml"), ("viewProps", "viewProps.xml"), ("theme", "theme/theme1.xml"), ("tableStyles", "tableStyles.xml")].iter().enumerate() {
        pr.push((format!("rId{}", n + 2 + k), format!("{R_DOC}/{ty}"), t.to_string()));
    }
    let prr: Vec<(&str, &str, &str)> = pr.iter().map(|(a, b, c)| (a.as_str(), b.as_str(), c.as_str())).collect();
    v.push(("ppt/_rels/presentation.xml.rels".into(), rels(&prr)));
    v.push(("ppt/slideMasters/slideMaster1.xml".into(), master()));
    v.push(("ppt/slideMasters/_rels/slideMaster1.xml.rels".into(), rels(&[
        ("rId1", &format!("{R_DOC}/slideLayout"), "../slideLayouts/slideLayout1.xml"),
        ("rId2", &format!("{R_DOC}/theme"), "../theme/theme1.xml"),
    ])));
    v.push(("ppt/slideLayouts/slideLayout1.xml".into(), layout()));
    v.push(("ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(), rels(&[("rId1", &format!("{R_DOC}/slideMaster"), "../slideMasters/slideMaster1.xml")])));
    v.push(("ppt/theme/theme1.xml".into(), theme()));
    v.push(("ppt/presProps.xml".into(), format!("{HDR}<p:presentationPr {NS}/>")));
    v.push(("ppt/viewProps.xml".into(), format!("{HDR}<p:viewPr {NS}/>")));
    v.push(("ppt/tableStyles.xml".into(), format!("{HDR}<a:tblStyleLst xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" def=\"{{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}}\"/>")));
    for (i, s) in sl.into_iter().enumerate() {
        v.push((format!("ppt/slides/slide{}.xml", i + 1), s));
        v.push((format!("ppt/slides/_rels/slide{}.xml.rels", i + 1), rels(&[("rId1", &format!("{R_DOC}/slideLayout"), "../slideLayouts/slideLayout1.xml")])));
    }
    v.into_iter().map(|(k, s)| (k, s.into_bytes())).collect()
}

pub fn render(d: &Deck) -> Result<Vec<u8>, String> {
    zip::write(&parts(d))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn deck() -> Deck {
        Deck {
            market: "M & co".into(),
            map_id: "map.t".into(),
            cutoff: "2026-09-30".into(),
            content_hash: "sha256:00".into(),
            lanes: vec![
                Lane { id: "a".into(), label: "Lane A".into(), cards: vec![
                    Card { name: "S".into(), saved: true, reason: String::new() },
                    Card { name: "D".into(), saved: false, reason: "no_source".into() }], absence: None },
                Lane { id: "b".into(), label: "Lane B".into(), cards: vec![], absence: Some("no_company_found".into()) },
            ],
        }
    }
    #[test]
    fn deterministic_and_one_slide_per_lane_plus_gaps() {
        let d = deck();
        assert_eq!(render(&d).unwrap(), render(&d).unwrap());
        assert_eq!(slides(&d).len(), 3);
        let s = lane_slide(&d, &d.lanes[0]);
        assert!(s.contains("prstDash val=\"dash\"") && s.contains("<a:noFill/><a:ln"));
        assert!(gaps_slide(&d).contains("Absence no_company_found"));
        assert!(core(&d).contains("M &amp; co"));
    }
}
