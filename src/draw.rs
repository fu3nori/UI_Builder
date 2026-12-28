//! 出力先に依存しない図形プリミティブと、egui への描画。
use crate::model::{Col, Page};
use crate::text::{self, Face};
use eframe::egui::{self, Color32, Pos2, Stroke, epaint};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub fn r(x: f32, y: f32, w: f32, h: f32) -> R {
    R { x, y, w: w.max(0.0), h: h.max(0.0) }
}

impl R {
    pub fn inset(self, dx: f32, dy: f32) -> R {
        r(self.x + dx, self.y + dy, self.w - dx * 2.0, self.h - dy * 2.0)
    }
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn cx(self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn cy(self) -> f32 {
        self.y + self.h / 2.0
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug)]
pub struct TextPrim {
    pub r: R,
    pub text: String,
    pub size: f32,
    pub color: Col,
    pub align: Align,
    pub middle: bool,
    pub wrap: bool,
    pub face: Face,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
}

pub type Pen = Option<(f32, Col)>;

#[derive(Clone, Debug)]
pub enum Prim {
    Rect { r: R, radius: f32, fill: Option<Col>, pen: Pen },
    Ellipse { r: R, fill: Option<Col>, pen: Pen },
    /// 塗りつぶす場合は凸多角形に限る
    Poly { pts: Vec<(f32, f32)>, closed: bool, fill: Option<Col>, pen: Pen },
    Text(TextPrim),
}

pub fn c32(c: Col) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// ページ座標のプリミティブを origin + 座標 * scale に描く
pub fn paint(p: &egui::Painter, prims: &[Prim], origin: Pos2, scale: f32) {
    let pt = |x: f32, y: f32| Pos2::new(origin.x + x * scale, origin.y + y * scale);
    let rc = |r: &R| egui::Rect::from_min_max(pt(r.x, r.y), pt(r.right(), r.bottom()));
    let st = |pen: &Pen| pen.map_or(Stroke::NONE, |(w, c)| Stroke::new((w * scale).max(0.5), c32(c)));
    let fl = |f: &Option<Col>| f.map_or(Color32::TRANSPARENT, c32);
    for prim in prims {
        match prim {
            Prim::Rect { r, radius, fill, pen } => {
                let rad = (radius.min(r.w / 2.0).min(r.h / 2.0) * scale).round().clamp(0.0, 255.0) as u8;
                p.rect(rc(r), rad, fl(fill), st(pen), egui::StrokeKind::Middle);
            }
            Prim::Ellipse { r, fill, pen } => {
                p.add(epaint::EllipseShape {
                    center: pt(r.cx(), r.cy()),
                    radius: egui::vec2(r.w, r.h) * scale / 2.0,
                    fill: fl(fill),
                    stroke: st(pen),
                });
            }
            Prim::Poly { pts, closed, fill, pen } => {
                let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| pt(x, y)).collect();
                if *closed {
                    p.add(egui::Shape::convex_polygon(pts, fl(fill), st(pen)));
                } else {
                    p.add(egui::Shape::line(pts, st(pen)));
                }
            }
            Prim::Text(t) => {
                let px = t.size * scale;
                let color = c32(t.color);
                for l in text::place(t) {
                    if l.text.trim().is_empty() {
                        continue;
                    }
                    let c = pt(l.x, l.cy);
                    let w = l.w * scale;
                    if px < 3.0 {
                        // 読めない大きさの文字は帯で表す（サムネイル用）
                        let band = egui::Rect::from_min_size(c - egui::vec2(0.0, px * 0.3), egui::vec2(w, px * 0.6));
                        p.rect_filled(band, 0.0, color.gamma_multiply(0.5));
                        continue;
                    }
                    let job = egui::text::LayoutJob::single_section(
                        l.text.clone(),
                        egui::TextFormat {
                            font_id: egui::FontId::new(px, text::family(t.face)),
                            color,
                            italics: t.italic,
                            ..Default::default()
                        },
                    );
                    let g = p.layout_job(job);
                    let pos = Pos2::new(c.x + (w - g.size().x) / 2.0, c.y - g.size().y / 2.0);
                    p.galley(pos, g, color);
                    let pen = Stroke::new((px * 0.06).max(0.7), color);
                    if t.underline {
                        p.hline(c.x..=c.x + w, c.y + px * 0.55, pen);
                    }
                    if t.strike {
                        p.hline(c.x..=c.x + w, c.y + px * 0.05, pen);
                    }
                }
            }
        }
    }
}

pub fn paint_page(p: &egui::Painter, page: &Page, origin: Pos2, scale: f32) {
    let rect = egui::Rect::from_min_size(origin, egui::vec2(page.w, page.h) * scale);
    p.rect_filled(rect, 0.0, c32(page.bg));
    for e in &page.elements {
        paint(p, &crate::kinds::draw(e), origin, scale);
    }
}
