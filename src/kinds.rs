//! 配置できる要素の一覧と、それぞれの見た目。
use crate::draw::{Align, Pen, Prim, R, TextPrim, r};
use crate::model::{Col, Element};
use crate::text::{self, Face};

pub struct KindDef {
    pub id: &'static str,
    pub title: &'static str,
    pub cat: &'static str,
    pub w: f32,
    pub h: f32,
    pub name: &'static str,
    pub font: f32,
}

const fn k(
    id: &'static str,
    title: &'static str,
    cat: &'static str,
    w: f32,
    h: f32,
    name: &'static str,
    font: f32,
) -> KindDef {
    KindDef { id, title, cat, w, h, name, font }
}

const FORM: &str = "フォーム";
const INPUT: &str = "入力欄 (input)";
const TEXT: &str = "見出し・文章";
const INLINE: &str = "文字装飾・インライン";
const LIST: &str = "リスト";
const MEDIA: &str = "画像・メディア";
const TABLE: &str = "表";
const LAYOUT: &str = "レイアウト・区分";
const INTERACT: &str = "開閉・ダイアログ";
const META: &str = "文書情報・スクリプト (画面非表示)";

/// HTML Living Standard の全要素と input の全 type
pub static UI: &[KindDef] = &[
    k("button", "ボタン", FORM, 120., 40., "ボタン", 16.),
    k("select", "セレクトボックス", FORM, 200., 36., "選択してください", 15.),
    k("textarea", "複数行テキスト入力", FORM, 300., 110., "複数行テキスト", 15.),
    k("label", "ラベル", FORM, 120., 26., "ラベル", 15.),
    k("form", "フォーム", FORM, 420., 280., "", 14.),
    k("fieldset", "フィールドセット", FORM, 340., 160., "グループ名", 14.),
    k("legend", "凡例 (グループ見出し)", FORM, 140., 26., "グループ見出し", 15.),
    k("datalist", "入力候補リスト", FORM, 220., 130., "候補1\n候補2\n候補3", 15.),
    k("optgroup", "選択肢グループ", FORM, 200., 100., "グループ\n選択肢1\n選択肢2", 15.),
    k("option", "選択肢", FORM, 200., 30., "選択肢", 15.),
    k("selectedcontent", "選択中の内容", FORM, 200., 32., "選択中の項目", 15.),
    k("output", "計算結果出力", FORM, 160., 34., "出力結果", 15.),
    k("progress", "進捗バー", FORM, 240., 18., "", 13.),
    k("meter", "メーター", FORM, 240., 18., "", 13.),
    k("input:text", "テキスト入力", INPUT, 240., 36., "テキスト", 15.),
    k("input:password", "パスワード", INPUT, 240., 36., "", 15.),
    k("input:email", "メールアドレス", INPUT, 240., 36., "mail@example.com", 15.),
    k("input:tel", "電話番号", INPUT, 240., 36., "000-0000-0000", 15.),
    k("input:url", "URL", INPUT, 240., 36., "https://", 15.),
    k("input:search", "検索", INPUT, 240., 36., "検索", 15.),
    k("input:number", "数値", INPUT, 120., 36., "0", 15.),
    k("input:checkbox", "チェックボックス", INPUT, 170., 28., "チェック項目", 15.),
    k("input:radio", "ラジオボタン", INPUT, 170., 28., "選択項目", 15.),
    k("input:range", "スライダー", INPUT, 220., 28., "", 13.),
    k("input:color", "色選択", INPUT, 64., 36., "", 13.),
    k("input:date", "日付", INPUT, 200., 36., "年/月/日", 15.),
    k("input:time", "時刻", INPUT, 150., 36., "--:--", 15.),
    k("input:datetime-local", "日時", INPUT, 240., 36., "年/月/日 --:--", 15.),
    k("input:month", "年月", INPUT, 190., 36., "----年--月", 15.),
    k("input:week", "週", INPUT, 200., 36., "----年 第--週", 15.),
    k("input:file", "ファイル選択", INPUT, 320., 36., "選択されていません", 14.),
    k("input:submit", "送信ボタン", INPUT, 120., 40., "送信", 16.),
    k("input:reset", "リセットボタン", INPUT, 120., 40., "リセット", 16.),
    k("input:button", "汎用ボタン", INPUT, 120., 40., "ボタン", 16.),
    k("input:image", "画像ボタン", INPUT, 140., 60., "画像ボタン", 14.),
    k("input:hidden", "隠しフィールド", INPUT, 200., 32., "", 13.),
    k("h1", "見出し1", TEXT, 420., 52., "見出し1", 34.),
    k("h2", "見出し2", TEXT, 360., 42., "見出し2", 28.),
    k("h3", "見出し3", TEXT, 320., 36., "見出し3", 23.),
    k("h4", "見出し4", TEXT, 280., 30., "見出し4", 19.),
    k("h5", "見出し5", TEXT, 240., 26., "見出し5", 16.),
    k("h6", "見出し6", TEXT, 220., 24., "見出し6", 14.),
    k("hgroup", "見出しグループ", TEXT, 380., 90., "見出し\n副題テキスト", 28.),
    k("p", "段落", TEXT, 360., 80., "ここに段落の文章が入ります。枠の幅に合わせて自動で折り返します。", 16.),
    k("blockquote", "引用ブロック", TEXT, 360., 80., "引用文が入ります。", 16.),
    k("pre", "整形済みテキスト", TEXT, 320., 90., "整形済み\n  テキスト", 15.),
    k("address", "連絡先", TEXT, 300., 60., "住所・連絡先\nmail@example.com", 15.),
    k("hr", "区切り線", TEXT, 400., 8., "", 13.),
    k("br", "改行", TEXT, 40., 28., "", 13.),
    k("wbr", "改行可能位置", TEXT, 40., 28., "", 13.),
    k("a", "リンク", INLINE, 140., 28., "リンク", 16.),
    k("span", "インライン範囲", INLINE, 140., 28., "テキスト", 16.),
    k("strong", "重要", INLINE, 140., 28., "重要な文字", 16.),
    k("em", "強調", INLINE, 140., 28., "強調した文字", 16.),
    k("b", "太字", INLINE, 140., 28., "太字", 16.),
    k("i", "斜体", INLINE, 140., 28., "斜体", 16.),
    k("u", "下線", INLINE, 140., 28., "下線付き", 16.),
    k("s", "取り消し線", INLINE, 140., 28., "無効な内容", 16.),
    k("ins", "追加", INLINE, 140., 28., "追加した文字", 16.),
    k("del", "削除", INLINE, 140., 28., "削除した文字", 16.),
    k("mark", "ハイライト", INLINE, 140., 28., "ハイライト", 16.),
    k("small", "注釈・細目", INLINE, 140., 22., "小さな注釈", 12.),
    k("sub", "下付き文字", INLINE, 80., 32., "H|2", 18.),
    k("sup", "上付き文字", INLINE, 80., 32., "x|2", 18.),
    k("code", "コード", INLINE, 160., 28., "let x = 1;", 15.),
    k("kbd", "キー入力", INLINE, 90., 32., "Ctrl+S", 14.),
    k("samp", "出力例", INLINE, 160., 28., "Hello, world", 15.),
    k("var", "変数", INLINE, 60., 28., "x", 17.),
    k("cite", "作品名", INLINE, 140., 28., "作品タイトル", 16.),
    k("q", "インライン引用", INLINE, 160., 28., "短い引用", 16.),
    k("dfn", "定義語", INLINE, 140., 28., "定義する用語", 16.),
    k("abbr", "略語", INLINE, 80., 28., "HTML", 16.),
    k("time", "日時", INLINE, 140., 28., "2025年1月1日", 16.),
    k("data", "機械可読データ", INLINE, 140., 28., "データ値", 16.),
    k("ruby", "ルビ付き文字", INLINE, 120., 46., "漢字|かんじ", 22.),
    k("rt", "ルビ文字", INLINE, 80., 22., "かんじ", 12.),
    k("rp", "ルビ代替括弧", INLINE, 80., 22., "( )", 12.),
    k("bdi", "書字方向の分離", INLINE, 140., 28., "分離テキスト", 16.),
    k("bdo", "書字方向の上書き", INLINE, 140., 28., "右から左", 16.),
    k("ul", "箇条書きリスト", LIST, 240., 90., "項目1\n項目2\n項目3", 16.),
    k("ol", "番号付きリスト", LIST, 240., 90., "項目1\n項目2\n項目3", 16.),
    k("li", "リスト項目", LIST, 200., 30., "項目", 16.),
    k("menu", "メニュー", LIST, 320., 40., "ホーム\n製品\n会社情報", 15.),
    k("dl", "説明リスト", LIST, 280., 110., "用語1\n説明文1\n用語2\n説明文2", 15.),
    k("dt", "説明リストの用語", LIST, 200., 28., "用語", 16.),
    k("dd", "説明リストの説明", LIST, 240., 28., "説明文", 16.),
    k("img", "画像", MEDIA, 240., 160., "", 14.),
    k("picture", "レスポンシブ画像", MEDIA, 240., 160., "", 14.),
    k("figure", "図版", MEDIA, 260., 200., "図のキャプション", 14.),
    k("figcaption", "図版の説明", MEDIA, 220., 26., "図のキャプション", 14.),
    k("video", "動画", MEDIA, 360., 202., "", 14.),
    k("audio", "音声", MEDIA, 300., 48., "", 13.),
    k("canvas", "描画キャンバス", MEDIA, 260., 160., "", 14.),
    k("svg", "ベクター画像", MEDIA, 200., 140., "", 14.),
    k("math", "数式", MEDIA, 160., 40., "y = ax + b", 20.),
    k("iframe", "埋め込みページ", MEDIA, 360., 220., "", 13.),
    k("embed", "外部コンテンツ", MEDIA, 240., 150., "", 14.),
    k("object", "外部オブジェクト", MEDIA, 240., 150., "", 14.),
    k("map", "イメージマップ", MEDIA, 260., 160., "", 14.),
    k("area", "クリック領域", MEDIA, 120., 80., "", 14.),
    k("source", "メディアソース", MEDIA, 180., 32., "", 13.),
    k("track", "字幕トラック", MEDIA, 180., 32., "", 13.),
    k("table", "表", TABLE, 420., 180., "", 14.),
    k("caption", "表の見出し", TABLE, 200., 28., "表の見出し", 15.),
    k("thead", "表ヘッダー部", TABLE, 420., 36., "", 14.),
    k("tbody", "表本体部", TABLE, 420., 108., "", 14.),
    k("tfoot", "表フッター部", TABLE, 420., 36., "", 14.),
    k("tr", "表の行", TABLE, 420., 36., "", 14.),
    k("th", "見出しセル", TABLE, 140., 36., "見出し", 14.),
    k("td", "データセル", TABLE, 140., 36., "データ", 14.),
    k("colgroup", "列グループ", TABLE, 280., 144., "", 14.),
    k("col", "列", TABLE, 140., 144., "", 14.),
    k("div", "汎用ブロック", LAYOUT, 320., 180., "", 14.),
    k("header", "ヘッダー", LAYOUT, 960., 80., "", 14.),
    k("nav", "ナビゲーション", LAYOUT, 960., 48., "", 14.),
    k("main", "メイン領域", LAYOUT, 700., 420., "", 14.),
    k("section", "セクション", LAYOUT, 480., 240., "", 14.),
    k("article", "記事", LAYOUT, 480., 240., "", 14.),
    k("aside", "サイドバー", LAYOUT, 220., 420., "", 14.),
    k("footer", "フッター", LAYOUT, 960., 80., "", 14.),
    k("search", "検索領域", LAYOUT, 360., 80., "", 14.),
    k("details", "折りたたみ", INTERACT, 320., 110., "詳細を表示", 15.),
    k("summary", "折りたたみの見出し", INTERACT, 260., 32., "概要", 15.),
    k("dialog", "ダイアログ", INTERACT, 380., 220., "ダイアログ", 16.),
    k("html", "ルート要素", META, 640., 400., "", 14.),
    k("body", "文書本体", META, 640., 400., "", 14.),
    k("head", "文書情報", META, 180., 32., "", 13.),
    k("title", "文書タイトル", META, 220., 32., "", 13.),
    k("base", "基準URL", META, 180., 32., "", 13.),
    k("link", "外部リソース", META, 180., 32., "", 13.),
    k("meta", "メタデータ", META, 180., 32., "", 13.),
    k("style", "スタイル", META, 180., 32., "", 13.),
    k("script", "スクリプト", META, 180., 32., "", 13.),
    k("noscript", "スクリプト無効時", META, 200., 32., "", 13.),
    k("template", "テンプレート", META, 180., 32., "", 13.),
    k("slot", "スロット", META, 180., 32., "", 13.),
];

pub static SHAPES: &[KindDef] = &[
    k("shape:hline-black", "黒い横線", "線", 240., 4., "", 14.),
    k("shape:vline-black", "黒い縦線", "線", 240., 4., "", 14.),
    k("shape:hline-white", "白い横線", "線", 240., 4., "", 14.),
    k("shape:vline-white", "白い縦線", "線", 240., 4., "", 14.),
    k("shape:circle-white", "白い〇", "図形", 120., 120., "", 16.),
    k("shape:circle-black", "黒い〇", "図形", 120., 120., "", 16.),
    k("shape:rect-white", "白い四角", "図形", 160., 110., "", 16.),
    k("shape:rect-black", "黒い四角", "図形", 160., 110., "", 16.),
];

pub static NOTES: &[KindDef] = &[
    k("note:text", "テキストボックス", "指示", 220., 80., "テキスト", 16.),
    k("note:arrow", "→ 矢印", "指示", 180., 28., "", 16.),
];

pub fn def(id: &str) -> Option<&'static KindDef> {
    UI.iter().chain(SHAPES).chain(NOTES).find(|d| d.id == id)
}

pub fn is_linear(id: &str) -> bool {
    id == "note:arrow" || id.contains("line-")
}
pub fn starts_vertical(id: &str) -> bool {
    id.starts_with("shape:vline")
}
/// 中に他の要素を置く入れ物。クリック判定では中身を優先する。
pub fn is_container(id: &str) -> bool {
    container_color(id).is_some() || matches!(id, "fieldset" | "dialog" | "table" | "colgroup" | "col" | "map")
}
/// 名前に改行を使えるもの
pub fn is_multiline(id: &str) -> bool {
    matches!(
        id,
        "textarea" | "datalist" | "optgroup" | "hgroup" | "p" | "blockquote" | "pre" | "address" | "ul" | "ol"
            | "menu" | "dl" | "note:text"
    )
}

fn is_text_only(id: &str) -> bool {
    def(id).is_some_and(|d| !d.name.is_empty() && [TEXT, INLINE, LIST].contains(&d.cat))
}

/// パレットに出す表記（<input type="..."> など）
pub fn tag(id: &str) -> String {
    match id.split_once(':') {
        Some(("input", t)) => format!("<input {t}>"),
        Some(_) => String::new(),
        None => format!("<{id}>"),
    }
}

fn container_color(id: &str) -> Option<Col> {
    Some(match id {
        "header" | "footer" => [71, 85, 105],
        "nav" => [37, 99, 235],
        "main" | "body" | "html" => [15, 118, 110],
        "section" => [124, 58, 237],
        "article" => [190, 24, 93],
        "aside" => [180, 83, 9],
        "form" | "search" => [21, 128, 61],
        "div" => [120, 120, 120],
        _ => return None,
    })
}

const INK: Col = [40, 44, 52];
const SUB: Col = [115, 121, 133];
const EDGE: Col = [150, 156, 168];
const PALE: Col = [241, 243, 246];
const WHITE: Col = [255; 3];
const BLUE: Col = [37, 99, 235];

struct Pad {
    out: Vec<Prim>,
    ink: Col,
    size: f32,
}

impl Pad {
    fn rect(&mut self, r: R, radius: f32, fill: Option<Col>, pen: Pen) {
        self.out.push(Prim::Rect { r, radius, fill, pen });
    }
    fn oval(&mut self, r: R, fill: Option<Col>, pen: Pen) {
        self.out.push(Prim::Ellipse { r, fill, pen });
    }
    fn poly(&mut self, pts: &[(f32, f32)], fill: Col) {
        self.out.push(Prim::Poly { pts: pts.to_vec(), closed: true, fill: Some(fill), pen: None });
    }
    fn line(&mut self, pts: &[(f32, f32)], w: f32, c: Col) {
        self.out.push(Prim::Poly { pts: pts.to_vec(), closed: false, fill: None, pen: Some((w, c)) });
    }
    fn text(&mut self, r: R, s: &str) -> &mut TextPrim {
        self.out.push(Prim::Text(TextPrim {
            r,
            text: s.to_owned(),
            size: self.size,
            color: self.ink,
            align: Align::Left,
            middle: true,
            wrap: false,
            face: Face::Regular,
            italic: false,
            underline: false,
            strike: false,
        }));
        match self.out.last_mut() {
            Some(Prim::Text(t)) => t,
            _ => unreachable!(),
        }
    }
    /// 文字を置く場所のない要素の名前は枠のすぐ上（上端では下）に出す
    fn caption(&mut self, b: R, name: &str) {
        if name.is_empty() {
            return;
        }
        let h = self.size * text::LINE_H;
        let w = text::width(name, self.size, Face::Regular).max(b.w) + 2.0;
        let y = if b.y >= h + 2.0 { b.y - h - 2.0 } else { b.bottom() + 2.0 };
        self.text(r(b.cx() - w / 2.0, y, w, h), name).align = Align::Center;
    }
    fn chevron(&mut self, cx: f32, cy: f32, s: f32, c: Col) {
        self.line(&[(cx - s, cy - s * 0.5), (cx, cy + s * 0.5), (cx + s, cy - s * 0.5)], 1.6, c);
    }
    fn picture(&mut self, b: R, fill: Col, edge: Col) {
        self.rect(b, 0.0, Some(fill), Some((1.0, edge)));
        let s = b.w.min(b.h) * 0.5;
        let (cx, cy) = (b.cx(), b.cy());
        let tone = [168, 180, 198];
        self.oval(r(cx + s * 0.25, cy - s * 0.65, s * 0.32, s * 0.32), Some([245, 190, 80]), None);
        self.poly(&[(cx - s, cy + s * 0.6), (cx - s * 0.3, cy - s * 0.4), (cx + s * 0.4, cy + s * 0.6)], tone);
        self.poly(&[(cx, cy + s * 0.6), (cx + s * 0.45, cy), (cx + s, cy + s * 0.6)], [139, 153, 175]);
    }
    fn grid(&mut self, b: R, cols: usize, rows: usize, head: bool, body: Col, edge: Col) {
        let (cw, rh) = (b.w / cols as f32, b.h / rows as f32);
        for y in 0..rows {
            for x in 0..cols {
                let c = r(b.x + cw * x as f32, b.y + rh * y as f32, cw, rh);
                let is_head = head && y == 0;
                self.rect(c, 0.0, Some(if is_head { [225, 230, 238] } else { body }), Some((1.0, edge)));
                let label = if is_head { format!("見出し{}", x + 1) } else { "データ".into() };
                let t = self.text(c.inset(6.0, 0.0), &label);
                t.size = t.size.min(rh * 0.6).max(1.0);
                if is_head {
                    t.face = Face::Bold;
                    t.align = Align::Center;
                }
            }
        }
    }
}

fn luma(c: Col) -> f32 {
    0.3 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32
}

/// 要素をページ座標のプリミティブへ展開する
pub fn draw(e: &Element) -> Vec<Prim> {
    let id = e.kind.as_str();
    let b = r(e.x, e.y, e.w, e.h);
    // 文字だけの要素は名前が空だと見えなくなるためタグ名を出す
    let shown = if e.name.trim().is_empty() && !is_linear(id) && is_text_only(id) { tag(id) } else { e.name.clone() };
    let name = shown.as_str();
    let mut p = Pad { out: vec![], ink: e.text.unwrap_or(INK), size: e.font };
    let edge = e.line.unwrap_or(EDGE);
    let pen = Some((1.0, edge));
    let fill = |d: Col| Some(e.fill.unwrap_or(d));
    let lh = e.font * text::LINE_H;
    let sub = e.text.unwrap_or(SUB);

    if is_linear(id) {
        let arrow = id == "note:arrow";
        let base = if arrow {
            [220, 38, 38]
        } else if id.ends_with("white") {
            WHITE
        } else {
            [0; 3]
        };
        let color = e.line.unwrap_or(base);
        let (hw, hh) = (e.w / 2.0, e.h / 2.0);
        let quad = |x0: f32, x1: f32, h: f32| [(x0, -h), (x1, -h), (x1, h), (x0, h)].map(|(x, y)| e.to_page(x, y));
        if arrow {
            let head = (e.h * 1.1).min(e.w * 0.6);
            p.poly(&quad(-hw, hw - head + 0.5, hh * 0.32), color);
            p.poly(&[(hw - head, -hh), (hw, 0.0), (hw - head, hh)].map(|(x, y)| e.to_page(x, y)), color);
        } else {
            p.poly(&quad(-hw, hw, hh), color);
        }
        if !name.is_empty() {
            // 名前は線に重ならないよう法線方向（上側か右側）へ離す
            let (w, h) = (text::width(name, e.font, Face::Regular) + 2.0, lh);
            let (s, c) = e.angle.sin_cos();
            let (mut nx, mut ny) = (s, -c);
            if ny > 0.01 || (ny.abs() <= 0.01 && nx < 0.0) {
                (nx, ny) = (-nx, -ny);
            }
            let d = hh + 3.0 + (nx.abs() * w + ny.abs() * h) / 2.0;
            let (cx, cy) = e.center();
            p.text(r(cx + nx * d - w / 2.0, cy + ny * d - h / 2.0, w, h), name).align = Align::Center;
        }
        return p.out;
    }

    if let Some(accent) = container_color(id) {
        let accent = e.line.unwrap_or(accent);
        p.rect(b, 0.0, e.fill, Some((1.5, accent)));
        let label = if name.is_empty() { tag(id) } else { format!("{} {name}", tag(id)) };
        let color = e.text.unwrap_or(accent);
        p.text(r(b.x + 8.0, b.y + 4.0, b.w - 16.0, lh.min(b.h)), &label).color = color;
        return p.out;
    }

    match id {
        // ---- 矩形・指示 ----
        _ if id.starts_with("shape:") => {
            let base = if id.ends_with("black") { [0; 3] } else { WHITE };
            let f = e.fill.unwrap_or(base);
            let pen = Some((1.5, e.line.unwrap_or([0; 3])));
            if id.contains("circle") {
                p.oval(b, Some(f), pen);
            } else {
                p.rect(b, 0.0, Some(f), pen);
            }
            let color = e.text.unwrap_or(if luma(f) < 128.0 { WHITE } else { INK });
            let t = p.text(b.inset(b.w * 0.1, 0.0), name);
            (t.align, t.wrap, t.color) = (Align::Center, true, color);
        }
        "note:text" => {
            p.rect(b, 2.0, fill([255, 249, 196]), Some((1.5, e.line.unwrap_or([220, 38, 38]))));
            let t = p.text(b.inset(8.0, 6.0), name);
            (t.wrap, t.middle) = (true, false);
        }
        // ---- ボタン ----
        "button" | "input:submit" | "input:reset" | "input:button" => {
            let main = matches!(id, "button" | "input:submit");
            let f = e.fill.unwrap_or(if main { BLUE } else { PALE });
            p.rect(b, 6.0, Some(f), Some((1.0, e.line.unwrap_or(if main { f } else { EDGE }))));
            let color = e.text.unwrap_or(if luma(f) < 150.0 { WHITE } else { INK });
            let t = p.text(b.inset(6.0, 0.0), name);
            (t.align, t.color) = (Align::Center, color);
        }
        // ---- フォーム ----
        "input:checkbox" | "input:radio" => {
            let s = b.h.min(b.w).min(e.font * 1.25);
            let m = r(b.x + 1.0, b.cy() - s / 2.0, s, s);
            let accent = e.line.unwrap_or(BLUE);
            if id == "input:radio" {
                p.oval(m, fill(WHITE), Some((1.5, accent)));
                p.oval(m.inset(s * 0.27, s * 0.27), Some(accent), None);
            } else {
                p.rect(m, 3.0, Some(e.fill.unwrap_or(accent)), Some((1.0, accent)));
                let q = |x: f32, y: f32| (m.x + s * x, m.y + s * y);
                p.line(&[q(0.22, 0.52), q(0.43, 0.72), q(0.78, 0.3)], s * 0.12, WHITE);
            }
            p.text(r(m.right() + 8.0, b.y, b.w - s - 9.0, b.h), name);
        }
        "input:range" => {
            let (y, k) = (b.cy(), (b.h * 0.6).min(18.0));
            let accent = e.line.unwrap_or(BLUE);
            p.rect(r(b.x, y - 2.5, b.w, 5.0), 2.5, fill([214, 219, 228]), None);
            p.rect(r(b.x, y - 2.5, b.w / 2.0, 5.0), 2.5, Some(accent), None);
            p.oval(r(b.cx() - k / 2.0, y - k / 2.0, k, k), Some(accent), None);
            p.caption(b, name);
        }
        "progress" | "meter" => {
            let accent = e.line.unwrap_or(if id == "meter" { [34, 160, 80] } else { BLUE });
            let rad = (b.h / 2.0).min(if id == "meter" { 3.0 } else { 9.0 });
            p.rect(b, rad, fill([224, 228, 235]), Some((1.0, EDGE)));
            p.rect(r(b.x, b.y, b.w * 0.6, b.h), rad, Some(accent), None);
            p.caption(b, name);
        }
        "input:color" => {
            p.rect(b, 4.0, Some(WHITE), pen);
            p.rect(b.inset(5.0, 5.0), 1.0, fill([59, 130, 246]), None);
            p.caption(b, name);
        }
        "input:file" => {
            let bw = (b.w * 0.45).min(e.font * 8.5);
            p.rect(r(b.x, b.y, bw, b.h), 4.0, fill(PALE), pen);
            p.text(r(b.x + 4.0, b.y, bw - 8.0, b.h), "ファイルを選択").align = Align::Center;
            p.text(r(b.x + bw + 8.0, b.y, b.w - bw - 8.0, b.h), name).color = sub;
        }
        "input:image" => {
            p.rect(b, 6.0, fill([219, 234, 254]), pen);
            let s = (b.h - 16.0).min(b.w * 0.35);
            p.picture(r(b.x + 8.0, b.cy() - s / 2.0, s, s), WHITE, edge);
            p.text(r(b.x + s + 14.0, b.y, b.w - s - 20.0, b.h), name);
        }
        "textarea" => {
            p.rect(b, 4.0, fill(WHITE), pen);
            let t = p.text(b.inset(8.0, 6.0), name);
            (t.wrap, t.middle, t.color) = (true, false, sub);
            for d in [5.0, 10.0] {
                p.line(&[(b.right() - d, b.bottom() - 2.0), (b.right() - 2.0, b.bottom() - d)], 1.0, edge);
            }
        }
        "output" | "selectedcontent" => {
            p.rect(b, 3.0, fill(PALE), pen);
            p.text(b.inset(8.0, 0.0), name);
        }
        "option" => {
            p.rect(b, 0.0, fill([219, 234, 254]), pen);
            p.text(b.inset(10.0, 0.0), name);
        }
        "optgroup" | "datalist" => {
            let mut body = b;
            if id == "datalist" {
                let h = 34f32.min(b.h * 0.35);
                p.rect(r(b.x, b.y, b.w, h), 4.0, fill(WHITE), pen);
                p.text(r(b.x + 8.0, b.y, b.w - 30.0, h), "入力…").color = SUB;
                p.chevron(b.right() - 14.0, b.y + h / 2.0, 4.5, INK);
                body = r(b.x, b.y + h + 2.0, b.w, b.h - h - 2.0);
            }
            p.rect(body, 0.0, fill(WHITE), pen);
            let rows = name.lines().count().max(1) as f32;
            let rh = (body.h / rows).min(lh * 1.4);
            for (i, l) in name.lines().enumerate() {
                let head = id == "optgroup" && i == 0;
                let ind = if id == "optgroup" && !head { 22.0 } else { 8.0 };
                let t = p.text(r(body.x + ind, body.y + rh * i as f32, body.w - ind - 4.0, rh), l);
                if head {
                    t.face = Face::Bold;
                }
            }
        }
        "fieldset" => {
            let top = b.y + lh / 2.0;
            p.rect(r(b.x, top, b.w, b.h - lh / 2.0), 4.0, e.fill, pen);
            if !name.is_empty() {
                let w = (text::width(name, e.font, Face::Regular) + 10.0).min(b.w - 24.0);
                p.rect(r(b.x + 12.0, b.y, w, lh), 0.0, fill(WHITE), None);
                p.text(r(b.x + 17.0, b.y, w - 8.0, lh), name);
            }
        }
        "select" => {
            p.rect(b, 4.0, fill(WHITE), pen);
            p.text(r(b.x + 10.0, b.y, b.w - 38.0, b.h), name);
            p.chevron(b.right() - 16.0, b.cy(), 5.0, p.ink);
        }
        "input:hidden" => chip(&mut p, b, "input hidden", name, e),
        _ if id.starts_with("input:") => {
            p.rect(b, 4.0, fill(WHITE), pen);
            let mut t = b.inset(10.0, 0.0);
            let (rx, cy) = (b.right() - 17.0, b.cy());
            match id {
                "input:search" => {
                    p.oval(r(b.x + 10.0, cy - 7.0, 10.0, 10.0), None, Some((1.6, SUB)));
                    p.line(&[(b.x + 18.5, cy + 1.5), (b.x + 23.0, cy + 6.0)], 1.8, SUB);
                    t = r(b.x + 30.0, b.y, b.w - 38.0, b.h);
                }
                "input:number" => {
                    p.poly(&[(rx - 4.0, cy - 3.0), (rx, cy - 8.0), (rx + 4.0, cy - 3.0)], INK);
                    p.poly(&[(rx - 4.0, cy + 3.0), (rx, cy + 8.0), (rx + 4.0, cy + 3.0)], INK);
                    t.w -= 20.0;
                }
                "input:time" => {
                    p.oval(r(rx - 7.0, cy - 7.0, 14.0, 14.0), None, Some((1.4, INK)));
                    p.line(&[(rx, cy - 4.0), (rx, cy), (rx + 3.0, cy + 2.0)], 1.4, INK);
                    t.w -= 20.0;
                }
                "input:date" | "input:datetime-local" | "input:month" | "input:week" => {
                    p.rect(r(rx - 7.0, cy - 6.0, 14.0, 13.0), 2.0, None, Some((1.4, INK)));
                    p.rect(r(rx - 7.0, cy - 6.0, 14.0, 4.0), 0.0, Some(INK), None);
                    t.w -= 20.0;
                }
                _ => {}
            }
            if id == "input:password" && name.is_empty() {
                for i in 0..8 {
                    p.oval(r(t.x + i as f32 * 11.0, cy - 3.5, 7.0, 7.0), Some(INK), None);
                }
            } else {
                p.text(t, name).color = sub;
            }
        }
        // ---- 見出し・文章 ----
        "hgroup" => {
            let (head, rest) = name.split_once('\n').unwrap_or((name, ""));
            p.text(r(b.x, b.y, b.w, lh), head).face = Face::Bold;
            let t = p.text(r(b.x, b.y + lh, b.w, b.h - lh), rest);
            (t.size, t.color, t.wrap, t.middle) = (e.font * 0.55, sub, true, false);
        }
        "p" | "address" => {
            if let Some(f) = e.fill {
                p.rect(b, 0.0, Some(f), None);
            }
            let t = p.text(b, name);
            (t.wrap, t.middle, t.italic) = (true, false, id == "address");
        }
        "blockquote" => {
            p.rect(b, 0.0, fill(PALE), None);
            p.rect(r(b.x, b.y, 5.0, b.h), 0.0, Some(edge), None);
            let t = p.text(r(b.x + 18.0, b.y + 8.0, b.w - 26.0, b.h - 16.0), name);
            (t.wrap, t.middle) = (true, false);
        }
        "pre" => {
            p.rect(b, 4.0, fill(PALE), pen);
            let t = p.text(b.inset(10.0, 8.0), name);
            (t.wrap, t.middle, t.face) = (true, false, Face::Mono);
        }
        "hr" => {
            let h = (b.h / 4.0).max(1.0);
            p.rect(r(b.x, b.cy() - h / 2.0, b.w, h), 0.0, Some(edge), None);
            p.caption(b, name);
        }
        "br" | "wbr" => {
            let (s, cx, cy) = (b.w.min(b.h) * 0.3, b.cx(), b.cy());
            let c = e.line.unwrap_or(BLUE);
            p.rect(b, 3.0, fill([239, 246, 255]), Some((1.0, c)));
            if id == "br" {
                p.line(&[(cx + s, cy - s), (cx + s, cy + s * 0.4), (cx - s, cy + s * 0.4)], 1.8, c);
                p.poly(&[(cx - s * 1.3, cy + s * 0.4), (cx - s * 0.5, cy - s * 0.2), (cx - s * 0.5, cy + s)], c);
            } else {
                p.line(&[(cx, cy - s), (cx, cy + s)], 1.8, c);
                p.line(&[(cx - s, cy), (cx - s * 1.6, cy)], 1.8, c);
                p.line(&[(cx + s, cy), (cx + s * 1.6, cy)], 1.8, c);
            }
            p.caption(b, name);
        }
        "sub" | "sup" | "ruby" => {
            let (base, extra) = name.split_once('|').unwrap_or((name, ""));
            let bw = text::width(base, e.font, Face::Regular);
            let es = e.font * if id == "ruby" { 0.5 } else { 0.62 };
            if let Some(f) = e.fill {
                p.rect(b, 0.0, Some(f), None);
            }
            if id == "ruby" {
                let ew = text::width(extra, es, Face::Regular);
                let w = bw.max(ew) + 2.0;
                p.text(r(b.x, b.bottom() - lh, w, lh), base).align = Align::Center;
                let t = p.text(r(b.x, b.bottom() - lh - es * 0.9, w, es * 1.4), extra);
                (t.align, t.size) = (Align::Center, es);
            } else {
                p.text(b, base);
                let dy = e.font * if id == "sub" { 0.32 } else { -0.36 };
                p.text(r(b.x + bw + 1.0, b.y + dy, b.w - bw - 1.0, b.h), extra).size = es;
            }
        }
        // ---- リスト ----
        "ul" | "ol" | "li" => {
            if let Some(f) = e.fill {
                p.rect(b, 0.0, Some(f), None);
            }
            let rows = name.lines().count().max(1) as f32;
            let rh = (b.h / rows).min(lh * 1.6);
            for (i, l) in name.lines().enumerate() {
                let y = b.y + rh * i as f32;
                if id == "ol" {
                    p.text(r(b.x, y, e.font * 1.6, rh), &format!("{}.", i + 1)).align = Align::Right;
                } else {
                    let d = e.font * 0.36;
                    p.oval(r(b.x + e.font * 0.7, y + (rh - d) / 2.0, d, d), Some(p.ink), None);
                }
                p.text(r(b.x + e.font * 1.9, y, b.w - e.font * 1.9, rh), l);
            }
        }
        "menu" => {
            p.rect(b, 0.0, fill(PALE), pen);
            let n = name.lines().count().max(1) as f32;
            let cw = b.w / n;
            for (i, l) in name.lines().enumerate() {
                let x = b.x + cw * i as f32;
                if i > 0 {
                    p.line(&[(x, b.y + b.h * 0.2), (x, b.bottom() - b.h * 0.2)], 1.0, edge);
                }
                p.text(r(x + 4.0, b.y, cw - 8.0, b.h), l).align = Align::Center;
            }
        }
        "dl" => {
            let rows = name.lines().count().max(1) as f32;
            let rh = (b.h / rows).min(lh * 1.4);
            for (i, l) in name.lines().enumerate() {
                let ind = if i % 2 == 0 { 0.0 } else { e.font * 1.6 };
                let t = p.text(r(b.x + ind, b.y + rh * i as f32, b.w - ind, rh), l);
                if i % 2 == 0 {
                    t.face = Face::Bold;
                }
            }
        }
        // ---- メディア ----
        "img" | "picture" => {
            p.picture(b, e.fill.unwrap_or([232, 237, 244]), edge);
            media_name(&mut p, b, name, lh);
        }
        "figure" => {
            p.picture(r(b.x, b.y, b.w, b.h - lh - 4.0), e.fill.unwrap_or([232, 237, 244]), edge);
            p.text(r(b.x, b.bottom() - lh, b.w, lh), name).align = Align::Center;
        }
        "video" => {
            p.rect(b, 0.0, fill([30, 34, 42]), pen);
            let s = b.w.min(b.h) * 0.16;
            let (cx, cy) = (b.cx(), b.cy());
            p.oval(r(cx - s * 1.5, cy - s * 1.5, s * 3.0, s * 3.0), Some([90, 97, 110]), None);
            p.poly(&[(cx - s * 0.5, cy - s * 0.8), (cx + s * 0.9, cy), (cx - s * 0.5, cy + s * 0.8)], WHITE);
            let y = b.bottom() - (b.h * 0.08).min(14.0);
            p.rect(r(b.x + 10.0, y, b.w - 20.0, 3.0), 1.5, Some([110, 117, 130]), None);
            p.rect(r(b.x + 10.0, y, (b.w - 20.0) * 0.3, 3.0), 1.5, Some([239, 68, 68]), None);
            if !name.is_empty() {
                p.text(r(b.x + 10.0, b.y + 6.0, b.w - 20.0, lh), name).color = e.text.unwrap_or(WHITE);
            }
        }
        "audio" => {
            p.rect(b, b.h / 2.0, fill(PALE), pen);
            let (s, cy) = (b.h * 0.18, b.cy());
            let x = b.x + b.h * 0.55;
            p.poly(&[(x - s, cy - s * 1.2), (x + s, cy), (x - s, cy + s * 1.2)], INK);
            let (x0, x1) = (x + s * 3.0, b.right() - b.h * 0.5);
            p.rect(r(x0, cy - 2.0, x1 - x0, 4.0), 2.0, Some([190, 196, 206]), None);
            p.rect(r(x0, cy - 2.0, (x1 - x0) * 0.3, 4.0), 2.0, Some(INK), None);
            p.caption(b, name);
        }
        "canvas" | "svg" | "map" | "area" | "embed" | "object" => {
            let f = if id == "area" { [219, 234, 254] } else { [250, 251, 253] };
            p.rect(b, 0.0, fill(f), pen);
            let s = b.w.min(b.h) * 0.3;
            let (cx, cy) = (b.cx(), b.cy());
            match id {
                "canvas" => {
                    let pts: Vec<_> = (0..=24)
                        .map(|i| i as f32 / 24.0)
                        .map(|t| (b.x + b.w * (0.15 + 0.7 * t), cy + (t * 9.0).sin() * s * 0.8))
                        .collect();
                    p.line(&pts, 3.0, [236, 72, 153]);
                }
                "svg" => {
                    p.oval(r(cx - s * 1.2, cy - s * 0.9, s * 1.3, s * 1.3), Some([251, 191, 36]), None);
                    p.rect(r(cx - s * 0.2, cy - s * 0.2, s * 1.2, s), 0.0, Some([96, 165, 250]), None);
                }
                "map" => {
                    p.rect(r(b.x + b.w * 0.1, b.y + b.h * 0.3, b.w * 0.35, b.h * 0.5), 0.0, Some([254, 226, 226]), Some((1.5, [220, 38, 38])));
                    p.oval(r(b.x + b.w * 0.58, b.y + b.h * 0.3, s * 1.4, s * 1.4), Some([220, 252, 231]), Some((1.5, [21, 128, 61])));
                }
                "area" => {}
                _ => {
                    p.line(&[(b.x, b.y), (b.right(), b.bottom())], 1.0, [205, 210, 219]);
                    p.line(&[(b.x, b.bottom()), (b.right(), b.y)], 1.0, [205, 210, 219]);
                }
            }
            let label = if name.is_empty() { tag(id) } else { name.to_owned() };
            media_name(&mut p, b, &label, lh);
        }
        "iframe" => {
            p.rect(b, 0.0, fill(WHITE), pen);
            let h = 26f32.min(b.h * 0.3);
            p.rect(r(b.x, b.y, b.w, h), 0.0, Some([225, 230, 238]), pen);
            for (i, c) in [[239, 68, 68], [245, 158, 11], [34, 197, 94]].into_iter().enumerate() {
                p.oval(r(b.x + 8.0 + i as f32 * 12.0, b.y + h / 2.0 - 4.0, 8.0, 8.0), Some(c), None);
            }
            let bar = r(b.x + 50.0, b.y + 4.0, b.w - 58.0, h - 8.0);
            p.rect(bar, 3.0, Some(WHITE), None);
            let label = if name.is_empty() { "iframe" } else { name };
            let t = p.text(bar.inset(6.0, 0.0), label);
            t.size = t.size.min(h * 0.55).max(1.0);
        }
        // ---- 表 ----
        "table" | "thead" | "tbody" | "tfoot" | "tr" | "colgroup" | "col" => {
            let cols = match id {
                "col" => 1,
                "colgroup" => 2,
                _ => ((b.w / 140.0).round() as usize).clamp(1, 20),
            };
            let rows = ((b.h / 36.0).round() as usize).clamp(1, 60);
            let body = match id {
                "colgroup" | "col" => [254, 249, 219],
                "tfoot" => PALE,
                _ => WHITE,
            };
            p.grid(b, cols, rows, matches!(id, "table" | "thead"), e.fill.unwrap_or(body), edge);
            p.caption(b, name);
        }
        "th" | "td" => {
            p.rect(b, 0.0, fill(if id == "th" { [225, 230, 238] } else { WHITE }), pen);
            let t = p.text(b.inset(6.0, 0.0), name);
            if id == "th" {
                (t.face, t.align) = (Face::Bold, Align::Center);
            }
        }
        // ---- 開閉 ----
        "details" | "summary" => {
            let h = if id == "details" { (lh + 12.0).min(b.h) } else { b.h };
            if id == "details" {
                p.rect(b, 4.0, fill(WHITE), pen);
                p.line(&[(b.x, b.y + h), (b.right(), b.y + h)], 1.0, edge);
                let t = p.text(r(b.x + 12.0, b.y + h, b.w - 24.0, b.h - h), "折りたたみの内容");
                t.color = SUB;
            } else if let Some(f) = e.fill {
                p.rect(b, 0.0, Some(f), None);
            }
            let (x, cy, s) = (b.x + 14.0, b.y + h / 2.0, 5.0);
            if id == "details" {
                p.poly(&[(x - s, cy - s * 0.6), (x + s, cy - s * 0.6), (x, cy + s * 0.8)], p.ink);
            } else {
                p.poly(&[(x - s * 0.6, cy - s), (x + s * 0.8, cy), (x - s * 0.6, cy + s)], p.ink);
            }
            p.text(r(b.x + 26.0, b.y, b.w - 32.0, h), name);
        }
        "dialog" => {
            p.rect(r(b.x + 4.0, b.y + 5.0, b.w, b.h), 8.0, Some([205, 209, 217]), None);
            p.rect(b, 8.0, fill(WHITE), pen);
            let h = (lh + 16.0).min(b.h);
            p.text(r(b.x + 16.0, b.y, b.w - 50.0, h), name).face = Face::Bold;
            let (x, y, s) = (b.right() - 20.0, b.y + h / 2.0, 5.0);
            p.line(&[(x - s, y - s), (x + s, y + s)], 1.6, SUB);
            p.line(&[(x - s, y + s), (x + s, y - s)], 1.6, SUB);
            p.line(&[(b.x, b.y + h), (b.right(), b.y + h)], 1.0, edge);
            if b.h > h + 50.0 && b.w > 200.0 {
                let y = b.bottom() - 42.0;
                p.rect(r(b.right() - 96.0, y, 82.0, 30.0), 5.0, Some(BLUE), None);
                p.rect(r(b.right() - 192.0, y, 88.0, 30.0), 5.0, Some(WHITE), Some((1.0, EDGE)));
                let t = p.text(r(b.right() - 96.0, y, 82.0, 30.0), "OK");
                (t.align, t.color, t.size) = (Align::Center, WHITE, 13.0);
                let t = p.text(r(b.right() - 192.0, y, 88.0, 30.0), "キャンセル");
                (t.align, t.color, t.size) = (Align::Center, INK, 13.0);
            }
        }
        // ---- 画面に出ない要素 ----
        "head" | "title" | "base" | "link" | "meta" | "style" | "script" | "noscript" | "template" | "slot"
        | "source" | "track" => chip(&mut p, b, id, name, e),
        // ---- 残りはインライン文字 ----
        _ => inline(&mut p, b, id, name, e),
    }
    p.out
}

fn media_name(p: &mut Pad, b: R, name: &str, lh: f32) {
    if !name.is_empty() {
        p.text(r(b.x + 6.0, b.bottom() - lh - 3.0, b.w - 12.0, lh), name).align = Align::Center;
    }
}

fn chip(p: &mut Pad, b: R, label: &str, name: &str, e: &Element) {
    p.rect(b, 5.0, Some(e.fill.unwrap_or([51, 58, 72])), e.line.map(|c| (1.0, c)));
    let s = if name.is_empty() { format!("<{label}>") } else { format!("<{label}> {name}") };
    let t = p.text(b.inset(10.0, 0.0), &s);
    (t.face, t.color) = (Face::Mono, e.text.unwrap_or([190, 227, 248]));
}

fn inline(p: &mut Pad, b: R, id: &str, name: &str, e: &Element) {
    let bg = match id {
        "mark" => Some([255, 235, 100]),
        "ins" => Some([220, 252, 231]),
        "del" => Some([254, 226, 226]),
        "code" | "samp" | "kbd" => Some(PALE),
        _ => None,
    };
    if let Some(f) = e.fill.or(bg) {
        let pen = (id == "kbd").then_some((1.2, e.line.unwrap_or(EDGE)));
        p.rect(b, if id == "kbd" { 5.0 } else { 2.0 }, Some(f), pen);
    }
    let s = match id {
        "q" => format!("「{name}」"),
        "bdo" => name.chars().rev().collect(),
        _ => name.to_owned(),
    };
    let pad = if bg.is_some() { 6.0 } else { 0.0 };
    let t = p.text(b.inset(pad, 0.0), &s);
    match id {
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "strong" | "b" | "dt" | "legend" => t.face = Face::Bold,
        "code" | "samp" => t.face = Face::Mono,
        "kbd" => (t.face, t.align) = (Face::Mono, Align::Center),
        "em" | "i" | "cite" | "dfn" | "var" | "math" => t.italic = true,
        "u" | "ins" | "abbr" => t.underline = true,
        "s" | "del" => t.strike = true,
        "caption" | "figcaption" | "rt" | "rp" => t.align = Align::Center,
        "bdo" => t.align = Align::Right,
        "a" => {
            t.underline = true;
            t.color = e.text.unwrap_or(BLUE);
        }
        "dd" => t.r = b.inset(e.font * 1.6, 0.0),
        _ => {}
    }
}
