//! プロジェクトのデータ構造と WBB バイナリ形式の読み書き。
use crate::kinds::{self, KindDef};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::Path;

pub type Col = [u8; 3];

pub const PAGE_W: f32 = 1280.0;
pub const PAGE_H: f32 = 720.0;
pub const PAGE_MIN: f32 = 100.0;
pub const PAGE_MAX: f32 = 5000.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    pub id: u64,
    pub kind: String,
    pub name: String,
    /// 回転前の枠の左上座標とサイズ（px）
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// 中心まわりの回転（ラジアン）。線と矢印だけが使う。
    #[serde(default)]
    pub angle: f32,
    pub font: f32,
    #[serde(default)]
    pub fill: Option<Col>,
    #[serde(default)]
    pub line: Option<Col>,
    #[serde(default)]
    pub text: Option<Col>,
}

impl Element {
    pub fn new(id: u64, def: &KindDef, cx: f32, cy: f32) -> Self {
        Self {
            id,
            kind: def.id.to_owned(),
            name: def.name.to_owned(),
            x: (cx - def.w / 2.0).round(),
            y: (cy - def.h / 2.0).round(),
            w: def.w,
            h: def.h,
            angle: if kinds::starts_vertical(def.id) { std::f32::consts::FRAC_PI_2 } else { 0.0 },
            font: def.font,
            fill: None,
            line: None,
            text: None,
        }
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    /// 枠のローカル座標（中心原点）をページ座標へ変換
    pub fn to_page(&self, lx: f32, ly: f32) -> (f32, f32) {
        let (s, c) = self.angle.sin_cos();
        let (cx, cy) = self.center();
        (cx + lx * c - ly * s, cy + lx * s + ly * c)
    }
    pub fn to_local(&self, px: f32, py: f32) -> (f32, f32) {
        let (s, c) = self.angle.sin_cos();
        let (cx, cy) = self.center();
        let (dx, dy) = (px - cx, py - cy);
        (dx * c + dy * s, -dx * s + dy * c)
    }
    pub fn contains(&self, px: f32, py: f32, tol: f32) -> bool {
        let (lx, ly) = self.to_local(px, py);
        lx.abs() <= self.w / 2.0 + tol && ly.abs() <= self.h / 2.0 + tol
    }
    /// 回転を考慮した外接矩形 (x0, y0, x1, y1)
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        let (s, c) = self.angle.sin_cos();
        let hw = (self.w * c.abs() + self.h * s.abs()) / 2.0;
        let hh = (self.w * s.abs() + self.h * c.abs()) / 2.0;
        let (cx, cy) = self.center();
        (cx - hw, cy - hh, cx + hw, cy + hh)
    }
    pub fn is_linear(&self) -> bool {
        kinds::is_linear(&self.kind)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: u64,
    pub name: String,
    pub w: f32,
    pub h: f32,
    pub bg: Col,
    pub elements: Vec<Element>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub next_id: u64,
    pub pages: Vec<Page>,
}

impl Default for Project {
    fn default() -> Self {
        let mut p = Self { next_id: 1, pages: vec![] };
        p.add_page(0);
        p
    }
}

const MAGIC: &[u8; 4] = b"WBB\0";
const VERSION: u16 = 1;

impl Project {
    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id - 1
    }
    pub fn free_page_name(&self) -> String {
        (self.pages.len() + 1..)
            .map(|n| format!("ページ{n}"))
            .find(|n| self.pages.iter().all(|p| &p.name != n))
            .unwrap()
    }
    pub fn add_page(&mut self, at: usize) {
        let page = Page {
            id: self.new_id(),
            name: self.free_page_name(),
            w: PAGE_W,
            h: PAGE_H,
            bg: [255; 3],
            elements: vec![],
        };
        self.pages.insert(at.min(self.pages.len()), page);
    }

    /// 形式: "WBB\0" + u16 バージョン(LE) + zlib 圧縮した MessagePack
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        let body = rmp_serde::to_vec_named(self).map_err(|e| e.to_string())?;
        let mut out = MAGIC.to_vec();
        out.extend(VERSION.to_le_bytes());
        let mut z = flate2::write::ZlibEncoder::new(out, flate2::Compression::default());
        z.write_all(&body).map_err(|e| e.to_string())?;
        z.finish().map_err(|e| e.to_string())
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, String> {
        if data.len() < 6 || &data[..4] != MAGIC {
            return Err("WBBプロジェクトファイルではありません。".into());
        }
        if u16::from_le_bytes([data[4], data[5]]) > VERSION {
            return Err("より新しいバージョンのアプリで作成されたファイルです。".into());
        }
        let mut body = vec![];
        flate2::read::ZlibDecoder::new(&data[6..])
            .read_to_end(&mut body)
            .map_err(|e| format!("ファイルが壊れています: {e}"))?;
        let mut p: Project =
            rmp_serde::from_slice(&body).map_err(|e| format!("ファイルが壊れています: {e}"))?;
        p.sanitize();
        Ok(p)
    }

    /// 壊れた値で描画や出力が破綻しないよう範囲内に収める
    fn sanitize(&mut self) {
        fn fix(v: &mut f32, lo: f32, hi: f32, default: f32) {
            *v = if v.is_finite() { v.clamp(lo, hi) } else { default };
        }
        if self.pages.is_empty() {
            self.add_page(0);
        }
        let mut max_id = 0;
        for p in &mut self.pages {
            max_id = max_id.max(p.id);
            fix(&mut p.w, PAGE_MIN, PAGE_MAX, PAGE_W);
            fix(&mut p.h, PAGE_MIN, PAGE_MAX, PAGE_H);
            for e in &mut p.elements {
                max_id = max_id.max(e.id);
                fix(&mut e.x, -20000.0, 20000.0, 0.0);
                fix(&mut e.y, -20000.0, 20000.0, 0.0);
                fix(&mut e.w, 1.0, 20000.0, 100.0);
                fix(&mut e.h, 1.0, 20000.0, 40.0);
                fix(&mut e.angle, -100.0, 100.0, 0.0);
                fix(&mut e.font, 4.0, 400.0, 16.0);
            }
        }
        self.next_id = self.next_id.max(max_id.saturating_add(1));
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        write_file(path, &self.to_bytes()?)
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        Self::from_bytes(&std::fs::read(path).map_err(|e| e.to_string())?)
    }
}

/// 一時ファイルに書いてから置き換え、途中失敗で既存ファイルを壊さない
pub fn write_file(path: &Path, data: &[u8]) -> Result<(), String> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    std::fs::write(&tmp, data)
        .and_then(|_| std::fs::rename(&tmp, path))
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("{} に書き込めません: {e}", path.display())
        })
}
