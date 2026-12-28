//! PNG / PDF / PowerPoint への書き出し。
use crate::draw::{Align, Pen, Prim, R, TextPrim};
use crate::kinds;
use crate::model::{Col, Page};
use crate::text::{self, Face};
use ab_glyph::{Font, OutlineCurve};
use std::fmt::Write as _;
use std::io::Write as _;

// ---------------------------------------------------------------- 共通のパス化

#[derive(Clone, Copy)]
enum Seg {
    M(f32, f32),
    L(f32, f32),
    C(f32, f32, f32, f32, f32, f32),
    Z,
}

struct Shape {
    segs: Vec<Seg>,
    fill: Option<Col>,
    pen: Pen,
}

const K: f32 = 0.552_284_8;

fn round_rect(r: &R, rx: f32, ry: f32) -> Vec<Seg> {
    let (x0, y0, x1, y1) = (r.x, r.y, r.right(), r.bottom());
    if rx <= 0.0 || ry <= 0.0 {
        return vec![Seg::M(x0, y0), Seg::L(x1, y0), Seg::L(x1, y1), Seg::L(x0, y1), Seg::Z];
    }
    let (kx, ky) = (rx * (1.0 - K), ry * (1.0 - K));
    vec![
        Seg::M(x0 + rx, y0),
        Seg::L(x1 - rx, y0),
        Seg::C(x1 - kx, y0, x1, y0 + ky, x1, y0 + ry),
        Seg::L(x1, y1 - ry),
        Seg::C(x1, y1 - ky, x1 - kx, y1, x1 - rx, y1),
        Seg::L(x0 + rx, y1),
        Seg::C(x0 + kx, y1, x0, y1 - ky, x0, y1 - ry),
        Seg::L(x0, y0 + ry),
        Seg::C(x0, y0 + ky, x0 + kx, y0, x0 + rx, y0),
        Seg::Z,
    ]
}

fn text_shape(t: &TextPrim) -> Shape {
    let mut segs = vec![];
    let main = text::main_font(t.face);
    let k = t.size / text::em(main);
    let middle = (main.ascent_unscaled() + main.descent_unscaled()) * k / 2.0;
    for l in text::place(t) {
        let base = l.cy + middle;
        let mut x = l.x;
        for c in l.text.chars() {
            let f = text::font_for(c, t.face);
            let (s, id) = (t.size / text::em(f), f.glyph_id(c));
            let skew = if t.italic { 0.2 } else { 0.0 };
            let q = |p: ab_glyph::Point| (x + p.x * s + p.y * s * skew, base - p.y * s);
            if let Some(o) = f.outline(id) {
                let mut last = None;
                for curve in &o.curves {
                    let (a, end) = match curve {
                        OutlineCurve::Line(a, b) => (*a, *b),
                        OutlineCurve::Quad(a, _, b) => (*a, *b),
                        OutlineCurve::Cubic(a, _, _, b) => (*a, *b),
                    };
                    if last != Some(a) {
                        if last.is_some() {
                            segs.push(Seg::Z);
                        }
                        let (px, py) = q(a);
                        segs.push(Seg::M(px, py));
                    }
                    let (ex, ey) = q(end);
                    segs.push(match curve {
                        OutlineCurve::Line(..) => Seg::L(ex, ey),
                        OutlineCurve::Quad(_, c, _) => {
                            let ((ax, ay), (cx, cy)) = (q(a), q(*c));
                            let m = |p: f32, c: f32| p + (c - p) * 2.0 / 3.0;
                            Seg::C(m(ax, cx), m(ay, cy), m(ex, cx), m(ey, cy), ex, ey)
                        }
                        OutlineCurve::Cubic(_, c, d, _) => {
                            let ((cx, cy), (dx, dy)) = (q(*c), q(*d));
                            Seg::C(cx, cy, dx, dy, ex, ey)
                        }
                    });
                    last = Some(end);
                }
                if last.is_some() {
                    segs.push(Seg::Z);
                }
            }
            x += f.h_advance_unscaled(id) * s;
        }
        for (on, dy) in [(t.underline, 0.55), (t.strike, 0.05)] {
            if on && l.w > 0.0 {
                let h = (t.size * 0.06).max(0.7);
                // 文字の輪郭と同じ巻き方向にして重なりが抜けないようにする
                segs.extend(round_rect(&R { x: l.x, y: l.cy + t.size * dy - h / 2.0, w: l.w, h }, 0.0, 0.0));
            }
        }
    }
    Shape { segs, fill: Some(t.color), pen: None }
}

fn page_shapes(page: &Page) -> Vec<Shape> {
    let bg = R { x: 0.0, y: 0.0, w: page.w, h: page.h };
    let mut out = vec![Shape { segs: round_rect(&bg, 0.0, 0.0), fill: Some(page.bg), pen: None }];
    for prim in page.elements.iter().flat_map(kinds::draw) {
        out.push(match prim {
            Prim::Rect { r, radius, fill, pen } => {
                let rad = radius.min(r.w / 2.0).min(r.h / 2.0);
                Shape { segs: round_rect(&r, rad, rad), fill, pen }
            }
            Prim::Ellipse { r, fill, pen } => Shape { segs: round_rect(&r, r.w / 2.0, r.h / 2.0), fill, pen },
            Prim::Poly { pts, closed, fill, pen } => {
                let mut segs: Vec<Seg> = pts.iter().map(|&(x, y)| Seg::L(x, y)).collect();
                if let Some(&(x, y)) = pts.first() {
                    segs[0] = Seg::M(x, y);
                }
                if closed {
                    segs.push(Seg::Z);
                }
                Shape { segs, fill, pen }
            }
            Prim::Text(t) => text_shape(&t),
        });
    }
    out
}

// ---------------------------------------------------------------- PNG

pub fn png(page: &Page, scale: f32) -> Result<Vec<u8>, String> {
    let (w, h) = ((page.w * scale).round() as u32, (page.h * scale).round() as u32);
    let mut pix = tiny_skia::Pixmap::new(w, h).ok_or("画像サイズが不正です")?;
    let tf = tiny_skia::Transform::from_scale(scale, scale);
    let paint = |c: Col| {
        let mut p = tiny_skia::Paint { anti_alias: true, ..Default::default() };
        p.set_color_rgba8(c[0], c[1], c[2], 255);
        p
    };
    for s in page_shapes(page) {
        let mut b = tiny_skia::PathBuilder::new();
        for seg in s.segs {
            match seg {
                Seg::M(x, y) => b.move_to(x, y),
                Seg::L(x, y) => b.line_to(x, y),
                Seg::C(a, b1, c, d, e, f) => b.cubic_to(a, b1, c, d, e, f),
                Seg::Z => b.close(),
            }
        }
        let Some(path) = b.finish() else { continue };
        if let Some(c) = s.fill {
            pix.fill_path(&path, &paint(c), tiny_skia::FillRule::Winding, tf, None);
        }
        if let Some((width, c)) = s.pen {
            let st = tiny_skia::Stroke { width, ..Default::default() };
            pix.stroke_path(&path, &paint(c), &st, tf, None);
        }
    }
    pix.encode_png().map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- PDF

/// 文字も輪郭のベクターとして出力するため、閲覧側にフォントは要らない
pub fn pdf(pages: &[Page]) -> Result<Vec<u8>, String> {
    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = vec![];
    let mut obj = |out: &mut Vec<u8>, body: &[u8]| {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", offsets.len()).bytes());
        out.extend(body);
        out.extend(b"\nendobj\n");
    };
    obj(&mut out, b"<< /Type /Catalog /Pages 2 0 R >>");
    let kids: String = (0..pages.len()).map(|i| format!("{} 0 R ", 3 + i * 2)).collect();
    obj(&mut out, format!("<< /Type /Pages /Count {} /Kids [ {kids}] >>", pages.len()).as_bytes());
    for (i, page) in pages.iter().enumerate() {
        let (w, h) = (page.w * 0.75, page.h * 0.75);
        obj(
            &mut out,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.2} {h:.2}] /Resources << >> /Contents {} 0 R >>",
                4 + i * 2
            )
            .as_bytes(),
        );
        let mut s = format!("0.75 0 0 -0.75 0 {h:.3} cm\n");
        for sh in page_shapes(page) {
            if sh.segs.is_empty() || (sh.fill.is_none() && sh.pen.is_none()) {
                continue;
            }
            let rgb = |c: Col| c.map(|v| format!("{:.4}", v as f32 / 255.0)).join(" ");
            if let Some(c) = sh.fill {
                let _ = writeln!(s, "{} rg", rgb(c));
            }
            if let Some((w, c)) = sh.pen {
                let _ = writeln!(s, "{} RG {w:.3} w", rgb(c));
            }
            for seg in &sh.segs {
                let _ = match *seg {
                    Seg::M(x, y) => writeln!(s, "{x:.3} {y:.3} m"),
                    Seg::L(x, y) => writeln!(s, "{x:.3} {y:.3} l"),
                    Seg::C(a, b, c, d, e, f) => writeln!(s, "{a:.3} {b:.3} {c:.3} {d:.3} {e:.3} {f:.3} c"),
                    Seg::Z => writeln!(s, "h"),
                };
            }
            s.push_str(match (sh.fill.is_some(), sh.pen.is_some()) {
                (true, true) => "B\n",
                (true, false) => "f\n",
                _ => "S\n",
            });
        }
        let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
        z.write_all(s.as_bytes()).map_err(|e| e.to_string())?;
        let data = z.finish().map_err(|e| e.to_string())?;
        let mut body = format!("<< /Length {} /Filter /FlateDecode >>\nstream\n", data.len()).into_bytes();
        body.extend(data);
        body.extend(b"\nendstream");
        obj(&mut out, &body);
    }
    let xref = out.len();
    let mut tail = format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1);
    for o in &offsets {
        let _ = write!(tail, "{o:010} 00000 n \n");
    }
    let _ = write!(tail, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1);
    out.extend(tail.bytes());
    Ok(out)
}

// ---------------------------------------------------------------- PowerPoint

const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const HEAD: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const EMPTY_TREE: &str = r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>"#;

fn emu(v: f32) -> i64 {
    (v as f64 * 9525.0).round() as i64
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\t' => o.push(' '),
            c if (c as u32) < 0x20 || c == '\u{FFFE}' || c == '\u{FFFF}' => {}
            c => o.push(c),
        }
    }
    o
}

fn solid(c: Col) -> String {
    format!(r#"<a:solidFill><a:srgbClr val="{:02X}{:02X}{:02X}"/></a:solidFill>"#, c[0], c[1], c[2])
}

struct Slide {
    xml: String,
    id: u32,
    dx: f32,
    dy: f32,
}

impl Slide {
    fn next(&mut self) -> u32 {
        self.id += 1;
        self.id
    }
    fn xfrm(&self, r: &R) -> String {
        format!(
            r#"<a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/>"#,
            emu(r.x + self.dx),
            emu(r.y + self.dy),
            emu(r.w),
            emu(r.h)
        )
    }
    fn shape(&mut self, r: &R, geom: &str, fill: Option<Col>, pen: Pen) {
        let id = self.next();
        let fill = fill.map_or("<a:noFill/>".into(), solid);
        let ln = pen.map_or("<a:ln><a:noFill/></a:ln>".into(), |(w, c)| {
            format!(r#"<a:ln w="{}">{}</a:ln>"#, emu(w), solid(c))
        });
        let _ = write!(
            self.xml,
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="図形 {id}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm>{}</a:xfrm>{geom}{fill}{ln}</p:spPr></p:sp>"#,
            self.xfrm(r)
        );
    }
    fn prim(&mut self, prim: &Prim) {
        match prim {
            Prim::Rect { r, radius, fill, pen } => {
                let m = r.w.min(r.h);
                let geom = if *radius > 0.0 && m > 0.0 {
                    let adj = ((radius / m).min(0.5) * 100_000.0) as i64;
                    format!(r#"<a:prstGeom prst="roundRect"><a:avLst><a:gd name="adj" fmla="val {adj}"/></a:avLst></a:prstGeom>"#)
                } else {
                    r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>"#.into()
                };
                self.shape(r, &geom, *fill, *pen);
            }
            Prim::Ellipse { r, fill, pen } => {
                self.shape(r, r#"<a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom>"#, *fill, *pen)
            }
            Prim::Poly { pts, closed, fill, pen } => {
                let fold = |f: fn(f32, f32) -> f32, s: f32| {
                    pts.iter().fold((s, s), |a, q| (f(a.0, q.0), f(a.1, q.1)))
                };
                let (lo, hi) = (fold(f32::min, f32::MAX), fold(f32::max, f32::MIN));
                let r = R { x: lo.0, y: lo.1, w: hi.0 - lo.0, h: hi.1 - lo.1 };
                let mut path = String::new();
                for (i, q) in pts.iter().enumerate() {
                    let t = if i == 0 { "moveTo" } else { "lnTo" };
                    let _ = write!(path, r#"<a:{t}><a:pt x="{}" y="{}"/></a:{t}>"#, emu(q.0 - lo.0), emu(q.1 - lo.1));
                }
                if *closed {
                    path.push_str("<a:close/>");
                }
                let geom = format!(
                    r#"<a:custGeom><a:avLst/><a:gdLst/><a:ahLst/><a:cxnLst/><a:rect l="0" t="0" r="r" b="b"/><a:pathLst><a:path w="{}" h="{}">{path}</a:path></a:pathLst></a:custGeom>"#,
                    emu(r.w), emu(r.h)
                );
                self.shape(&r, &geom, *fill, *pen);
            }
            Prim::Text(t) => self.text(t),
        }
    }
    fn text(&mut self, t: &TextPrim) {
        if t.text.trim().is_empty() {
            return;
        }
        let id = self.next();
        let algn = match t.align {
            Align::Left => "l",
            Align::Center => "ctr",
            Align::Right => "r",
        };
        let flags = format!(
            "{}{}{}{}",
            if t.face == Face::Bold { r#" b="1""# } else { "" },
            if t.italic { r#" i="1""# } else { "" },
            if t.underline { r#" u="sng""# } else { "" },
            if t.strike { r#" strike="sngStrike""# } else { "" },
        );
        let font = if t.face == Face::Mono { "BIZ UDゴシック" } else { "Meiryo" };
        let sz = ((t.size * 75.0).round() as i64).clamp(100, 400_000);
        let lines: Vec<String> = if t.wrap {
            t.text.lines().map(str::to_owned).collect()
        } else {
            text::place(t).into_iter().map(|l| l.text).collect()
        };
        let mut paras = String::new();
        for l in lines {
            let _ = write!(
                paras,
                r#"<a:p><a:pPr algn="{algn}"><a:lnSpc><a:spcPts val="{}"/></a:lnSpc></a:pPr><a:r><a:rPr lang="ja-JP" altLang="en-US" sz="{sz}"{flags}>{}<a:latin typeface="{font}"/><a:ea typeface="{font}"/></a:rPr><a:t>{}</a:t></a:r></a:p>"#,
                ((sz as f32 * text::LINE_H) as i64).min(158_400),
                solid(t.color),
                esc(&l)
            );
        }
        let _ = write!(
            self.xml,
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="テキスト {id}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm>{}</a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr><p:txBody><a:bodyPr wrap="{}" lIns="0" tIns="0" rIns="0" bIns="0" anchor="{}"><a:noAutofit/></a:bodyPr><a:lstStyle/>{paras}</p:txBody></p:sp>"#,
            self.xfrm(&t.r),
            if t.wrap { "square" } else { "none" },
            if t.middle { "ctr" } else { "t" },
        );
    }
}

fn theme() -> String {
    let c = |n: &str, v: &str| format!(r#"<a:{n}><a:srgbClr val="{v}"/></a:{n}>"#);
    let colors: String = [
        ("dk1", "000000"), ("lt1", "FFFFFF"), ("dk2", "44546A"), ("lt2", "E7E6E6"), ("accent1", "2563EB"),
        ("accent2", "DC2626"), ("accent3", "A5A5A5"), ("accent4", "FFC000"), ("accent5", "5B9BD5"),
        ("accent6", "70AD47"), ("hlink", "0563C1"), ("folHlink", "954F72"),
    ]
    .iter()
    .map(|(n, v)| c(n, v))
    .collect();
    let f = r#"<a:latin typeface="Meiryo"/><a:ea typeface="Meiryo"/><a:cs typeface=""/>"#;
    let ph = r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
    let ln = format!(r#"<a:ln w="9525">{ph}</a:ln>"#);
    let ef = "<a:effectStyle><a:effectLst/></a:effectStyle>";
    format!(
        r#"{HEAD}<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="WBB"><a:themeElements><a:clrScheme name="WBB">{colors}</a:clrScheme><a:fontScheme name="WBB"><a:majorFont>{f}</a:majorFont><a:minorFont>{f}</a:minorFont></a:fontScheme><a:fmtScheme name="WBB"><a:fillStyleLst>{ph}{ph}{ph}</a:fillStyleLst><a:lnStyleLst>{ln}{ln}{ln}</a:lnStyleLst><a:effectStyleLst>{ef}{ef}{ef}</a:effectStyleLst><a:bgFillStyleLst>{ph}{ph}{ph}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"#
    )
}

fn rels(items: &[(String, &str, String)]) -> String {
    let body: String = items
        .iter()
        .map(|(id, ty, target)| format!(r#"<Relationship Id="{id}" Type="{REL}/{ty}" Target="{target}"/>"#))
        .collect();
    format!(r#"{HEAD}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{body}</Relationships>"#)
}

/// 各要素をグループ化した編集可能な図形として出力する
pub fn pptx(pages: &[Page]) -> Result<Vec<u8>, String> {
    // スライドサイズは全体で1つなので最大のページに合わせ、小さいページは中央に置く
    let sw = pages.iter().fold(0f32, |m, p| m.max(p.w));
    let sh = pages.iter().fold(0f32, |m, p| m.max(p.h));
    let mut files: Vec<(String, String)> = vec![];
    let mut overrides = String::new();
    let mut slide_ids = String::new();
    let mut pres_rels = vec![
        ("rId1".to_owned(), "slideMaster", "slideMasters/slideMaster1.xml".to_owned()),
        ("rId2".to_owned(), "theme", "theme/theme1.xml".to_owned()),
    ];
    for (i, page) in pages.iter().enumerate() {
        let n = i + 1;
        let mut s = Slide { xml: String::new(), id: 1, dx: (sw - page.w) / 2.0, dy: (sh - page.h) / 2.0 };
        for e in &page.elements {
            let (x0, y0, x1, y1) = e.bounds();
            let b = R { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
            let id = s.next();
            let title = kinds::def(&e.kind).map_or(e.kind.as_str(), |d| d.title);
            let label = esc(&format!("{title} {}", e.name.lines().next().unwrap_or("")));
            let x = s.xfrm(&b);
            let child = x.replace("a:off", "a:chOff").replace("a:ext", "a:chExt");
            let _ = write!(
                s.xml,
                r#"<p:grpSp><p:nvGrpSpPr><p:cNvPr id="{id}" name="{}"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm>{x}{child}</a:xfrm></p:grpSpPr>"#,
                label.trim()
            );
            for prim in kinds::draw(e) {
                s.prim(&prim);
            }
            s.xml.push_str("</p:grpSp>");
        }
        files.push((
            format!("ppt/slides/slide{n}.xml"),
            format!(
                r#"{HEAD}<p:sld {NS}><p:cSld name="{}"><p:bg><p:bgPr>{}<a:effectLst/></p:bgPr></p:bg><p:spTree>{EMPTY_TREE}{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"#,
                esc(&page.name),
                solid(page.bg),
                s.xml
            ),
        ));
        files.push((
            format!("ppt/slides/_rels/slide{n}.xml.rels"),
            rels(&[("rId1".into(), "slideLayout", "../slideLayouts/slideLayout1.xml".into())]),
        ));
        let _ = write!(overrides, r#"<Override PartName="/ppt/slides/slide{n}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>"#);
        let _ = write!(slide_ids, r#"<p:sldId id="{}" r:id="rId{}"/>"#, 255 + n, n + 2);
        pres_rels.push((format!("rId{}", n + 2), "slide", format!("slides/slide{n}.xml")));
    }
    let ct = "application/vnd.openxmlformats-officedocument";
    files.insert(0, ("[Content_Types].xml".into(), format!(
        r#"{HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/ppt/presentation.xml" ContentType="{ct}.presentationml.presentation.main+xml"/><Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="{ct}.presentationml.slideMaster+xml"/><Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="{ct}.presentationml.slideLayout+xml"/><Override PartName="/ppt/theme/theme1.xml" ContentType="{ct}.theme+xml"/>{overrides}</Types>"#
    )));
    files.push(("_rels/.rels".into(), rels(&[("rId1".into(), "officeDocument", "ppt/presentation.xml".into())])));
    files.push(("ppt/presentation.xml".into(), format!(
        r#"{HEAD}<p:presentation {NS}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>{slide_ids}</p:sldIdLst><p:sldSz cx="{}" cy="{}"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#,
        emu(sw), emu(sh)
    )));
    files.push(("ppt/_rels/presentation.xml.rels".into(), rels(&pres_rels)));
    files.push(("ppt/theme/theme1.xml".into(), theme()));
    files.push(("ppt/slideMasters/slideMaster1.xml".into(), format!(
        r#"{HEAD}<p:sldMaster {NS}><p:cSld><p:bg><p:bgPr>{}<a:effectLst/></p:bgPr></p:bg><p:spTree>{EMPTY_TREE}</p:spTree></p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle/><p:bodyStyle/><p:otherStyle/></p:txStyles></p:sldMaster>"#,
        solid([255; 3])
    )));
    files.push(("ppt/slideMasters/_rels/slideMaster1.xml.rels".into(), rels(&[
        ("rId1".into(), "slideLayout", "../slideLayouts/slideLayout1.xml".into()),
        ("rId2".into(), "theme", "../theme/theme1.xml".into()),
    ])));
    files.push(("ppt/slideLayouts/slideLayout1.xml".into(), format!(
        r#"{HEAD}<p:sldLayout {NS} type="blank" preserve="1"><p:cSld name="白紙"><p:spTree>{EMPTY_TREE}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"#
    )));
    files.push(("ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(), rels(&[
        ("rId1".into(), "slideMaster", "../slideMasters/slideMaster1.xml".into()),
    ])));

    let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    for (path, body) in files {
        z.start_file(path, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        z.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(z.finish().map_err(|e| e.to_string())?.into_inner())
}
