//! フォントの読み込みと、全出力先で共通の文字組み。
use crate::draw::{Align, TextPrim};
use ab_glyph::{Font, FontArc, FontVec};
use eframe::egui;
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Face {
    Regular,
    Bold,
    Mono,
}

struct Loaded {
    font: FontArc,
    data: egui::FontData,
}

struct Fonts {
    faces: [Loaded; 3],
    symbol: Option<Loaded>,
}

pub const LINE_H: f32 = 1.4;

fn load(candidates: &[(&str, u32)]) -> Option<Loaded> {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    candidates.iter().find_map(|(file, index)| {
        let bytes = std::fs::read(format!("{dir}\\Fonts\\{file}")).ok()?;
        let font = FontVec::try_from_vec_and_index(bytes.clone(), *index).ok()?;
        font.units_per_em()?;
        let mut data = egui::FontData::from_owned(bytes);
        data.index = *index;
        Some(Loaded { font: font.into(), data })
    })
}

fn builtin() -> Loaded {
    let defs = egui::FontDefinitions::default();
    let data = (*defs.font_data["Ubuntu-Light"]).clone();
    let font = FontVec::try_from_vec(data.font.to_vec()).expect("builtin font");
    Loaded { font: font.into(), data }
}

fn fonts() -> &'static Fonts {
    static F: OnceLock<Fonts> = OnceLock::new();
    F.get_or_init(|| {
        let reg = [("meiryo.ttc", 0), ("YuGothM.ttc", 0), ("msgothic.ttc", 0), ("segoeui.ttf", 0)];
        let bold = [("meiryob.ttc", 0), ("YuGothB.ttc", 0), ("msgothic.ttc", 0), ("segoeuib.ttf", 0)];
        let mono = [("BIZ-UDGothicR.ttc", 0), ("msgothic.ttc", 0), ("consola.ttf", 0)];
        Fonts {
            faces: [&reg[..], &bold[..], &mono[..]].map(|c| load(c).unwrap_or_else(builtin)),
            symbol: load(&[("seguisym.ttf", 0)]),
        }
    })
}

pub fn family(face: Face) -> egui::FontFamily {
    match face {
        Face::Regular => egui::FontFamily::Proportional,
        Face::Bold => egui::FontFamily::Name("bold".into()),
        Face::Mono => egui::FontFamily::Monospace,
    }
}

pub fn install(ctx: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    let fallback = defs.families[&egui::FontFamily::Proportional].clone();
    let f = fonts();
    if let Some(s) = &f.symbol {
        defs.font_data.insert("symbol".into(), Arc::new(s.data.clone()));
    }
    for (i, face) in [Face::Regular, Face::Bold, Face::Mono].into_iter().enumerate() {
        let key = format!("face{i}");
        defs.font_data.insert(key.clone(), Arc::new(f.faces[i].data.clone()));
        let mut list = vec![key];
        if f.symbol.is_some() {
            list.push("symbol".into());
        }
        list.extend(fallback.iter().cloned());
        defs.families.insert(family(face), list);
    }
    ctx.set_fonts(defs);
}

/// 文字を持つフォントを選ぶ（無ければ記号フォント）
pub fn font_for(c: char, face: Face) -> &'static FontArc {
    let f = fonts();
    let main = &f.faces[face as usize].font;
    if main.glyph_id(c).0 == 0
        && let Some(s) = &f.symbol
        && s.font.glyph_id(c).0 != 0
    {
        return &s.font;
    }
    main
}

pub fn main_font(face: Face) -> &'static FontArc {
    &fonts().faces[face as usize].font
}

pub fn em(font: &FontArc) -> f32 {
    font.units_per_em().unwrap_or(1000.0)
}

fn advance(c: char, size: f32, face: Face) -> f32 {
    let f = font_for(c, face);
    f.h_advance_unscaled(f.glyph_id(c)) * size / em(f)
}

pub fn width(s: &str, size: f32, face: Face) -> f32 {
    s.chars().map(|c| advance(c, size, face)).sum()
}

fn wrap(text: &str, size: f32, face: Face, max: f32) -> Vec<String> {
    const NO_HEAD: &str = "、。，．,.!?！？）」』】)]ーぁぃぅぇぉっゃゅょァィゥェォッャュョ";
    let latin = |c: char| (c as u32) < 0x2E80 && !c.is_whitespace();
    let mut out = vec![];
    for para in text.split('\n') {
        let chars: Vec<char> = para.chars().filter(|c| *c != '\r').collect();
        let (mut line, mut lw, mut i) = (String::new(), 0.0, 0);
        while i < chars.len() {
            let mut j = i + 1;
            if latin(chars[i]) {
                while j < chars.len() && latin(chars[j]) {
                    j += 1;
                }
            }
            let mut tok = &chars[i..j];
            let tw: f32 = tok.iter().map(|c| advance(*c, size, face)).sum();
            if lw + tw > max && !line.is_empty() && !NO_HEAD.contains(tok[0]) {
                out.push(std::mem::take(&mut line));
                lw = 0.0;
                if tok[0] == ' ' {
                    i = j;
                    continue;
                }
            }
            if tw > max {
                // 1行に入らない長い単語は文字単位で折り返す
                tok = &tok[..1];
                j = i + 1;
                let cw = advance(tok[0], size, face);
                if lw + cw > max && !line.is_empty() {
                    out.push(std::mem::take(&mut line));
                    lw = 0.0;
                }
                line.push(tok[0]);
                lw += cw;
            } else {
                line.extend(tok);
                lw += tw;
            }
            i = j;
        }
        out.push(line);
    }
    out
}

fn elide(text: &str, size: f32, face: Face, max: f32) -> String {
    let text = text.replace(['\n', '\r'], " ");
    if width(&text, size, face) <= max + 0.5 {
        return text;
    }
    let mut left = max - advance('…', size, face);
    let mut s = String::new();
    for c in text.chars() {
        left -= advance(c, size, face);
        if left < 0.0 {
            break;
        }
        s.push(c);
    }
    s.push('…');
    s
}

pub struct Line {
    pub text: String,
    pub x: f32,
    pub cy: f32,
    pub w: f32,
}

/// 文字プリミティブを行ごとの位置に展開する
pub fn place(t: &TextPrim) -> Vec<Line> {
    let lines = if t.wrap {
        wrap(&t.text, t.size, t.face, t.r.w.max(t.size))
    } else {
        vec![elide(&t.text, t.size, t.face, t.r.w)]
    };
    let lh = t.size * LINE_H;
    let total = lh * lines.len() as f32;
    let top = if t.middle { t.r.y + (t.r.h - total) / 2.0 } else { t.r.y };
    lines
        .into_iter()
        .enumerate()
        .map(|(i, text)| {
            let w = width(&text, t.size, t.face);
            let x = match t.align {
                Align::Left => t.r.x,
                Align::Center => t.r.x + (t.r.w - w) / 2.0,
                Align::Right => t.r.x + t.r.w - w,
            };
            Line { text, x, cy: top + lh * (i as f32 + 0.5), w }
        })
        .collect()
}
