//! 画面と操作。
use crate::draw::{self, c32};
use crate::export;
use crate::kinds::{self, KindDef};
use crate::model::{Col, Element, PAGE_MAX, PAGE_MIN, Page, Project};
use crate::text;
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Id, Key, Modifiers, PointerButton, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Vec2, pos2, vec2,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);
const HANDLE: f32 = 8.0;
const ROTATE_GAP: f32 = 30.0;
const UNDO_MAX: usize = 200;

#[derive(Clone, Copy, PartialEq, Default)]
enum Tab {
    #[default]
    Ui,
    Shapes,
    Notes,
}

#[derive(Clone, PartialEq, Debug)]
enum Action {
    New,
    Open(Option<PathBuf>),
    Exit,
}

#[derive(Clone, Copy, PartialEq)]
enum Export {
    PngPage,
    PngAll,
    Pdf,
    Pptx,
}

/// 選択要素のつまみ
#[derive(Clone, Copy, PartialEq, Debug)]
enum Grip {
    /// 枠の辺・角（-1, 0, 1）
    Box(i8, i8),
    /// 線・矢印の端点（-1: 始点, 1: 終点）
    End(i8),
    /// 線・矢印の太さ
    Thick(i8),
    Rotate,
}

enum Drag {
    Move { start: Pos2, orig: Vec<(u64, f32, f32)>, moved: bool },
    Grip { grip: Grip, orig: Element, start: Pos2 },
    Marquee { start: Pos2, base: BTreeSet<u64> },
    Edge { dx: i8, dy: i8, start: Pos2, orig: Page, pan: Vec2, zoom: f32, fit: bool },
}

struct Editing {
    id: u64,
    text: String,
    fresh: bool,
}

pub struct App {
    pub project: Project,
    /// 直前に履歴へ積んだ状態
    committed: Project,
    /// 最後に保存した状態
    saved: Project,
    undo: Vec<Project>,
    redo: Vec<Project>,
    path: Option<PathBuf>,
    pub page: usize,
    pub sel: BTreeSet<u64>,
    clipboard: Vec<Element>,
    tab: Tab,
    filter: String,
    palette_drag: Option<&'static KindDef>,
    drag: Option<Drag>,
    editing: Option<Editing>,
    pub zoom: f32,
    /// キャンバス左上から見たページ原点
    pan: Vec2,
    fit: bool,
    pub canvas: Rect,
    grid: bool,
    snap: bool,
    grid_size: f32,
    png2x: bool,
    status: String,
    error: Option<String>,
    pending: Option<Action>,
    help: bool,
    exiting: bool,
    title: String,
}

impl Default for App {
    fn default() -> Self {
        let project = Project::default();
        Self {
            committed: project.clone(),
            saved: project.clone(),
            project,
            undo: vec![],
            redo: vec![],
            path: None,
            page: 0,
            sel: BTreeSet::new(),
            clipboard: vec![],
            tab: Tab::Ui,
            filter: String::new(),
            palette_drag: None,
            drag: None,
            editing: None,
            zoom: 1.0,
            pan: Vec2::ZERO,
            fit: true,
            canvas: Rect::ZERO,
            grid: false,
            snap: false,
            grid_size: 10.0,
            png2x: false,
            status: "左の一覧から要素をドラッグして配置してください".into(),
            error: None,
            pending: None,
            help: false,
            exiting: false,
            title: String::new(),
        }
    }
}

pub fn setup(ctx: &egui::Context) {
    text::install(ctx);
    ctx.set_theme(egui::Theme::Light);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    ctx.style_mut(|s| {
        s.interaction.selectable_labels = false;
        s.visuals.selection.bg_fill = Color32::from_rgb(191, 214, 254);
        s.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
        // 入力欄・ボタンの輪郭を見分けやすくする
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_gray(190));
    });
}

fn chord(m: Modifiers, k: Key) -> egui::KeyboardShortcut {
    egui::KeyboardShortcut::new(m, k)
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
    }
}

impl App {
    fn cur(&self) -> &Page {
        &self.project.pages[self.page]
    }
    fn cur_mut(&mut self) -> &mut Page {
        &mut self.project.pages[self.page]
    }
    fn elem_mut(&mut self, id: u64) -> Option<&mut Element> {
        self.cur_mut().elements.iter_mut().find(|e| e.id == id)
    }
    fn single(&self) -> Option<&Element> {
        let id = self.sel.first().filter(|_| self.sel.len() == 1)?;
        self.cur().elements.iter().find(|e| e.id == *id)
    }
    fn dirty(&self) -> bool {
        self.project != self.saved
    }
    pub fn to_screen(&self, x: f32, y: f32) -> Pos2 {
        self.canvas.min + self.pan + vec2(x, y) * self.zoom
    }
    fn to_page(&self, p: Pos2) -> Pos2 {
        ((p - self.canvas.min - self.pan) / self.zoom).to_pos2()
    }
    fn snapped(&self, v: f32) -> f32 {
        if self.snap { (v / self.grid_size).round() * self.grid_size } else { v.round() }
    }

    pub fn ui(&mut self, ctx: &egui::Context) {
        let modal = self.pending.is_some() || self.error.is_some() || self.help;
        if !modal {
            self.shortcuts(ctx);
        }
        egui::TopBottomPanel::top("menu").show(ctx, |ui| self.menu(ui));
        egui::TopBottomPanel::top("tools").show(ctx, |ui| self.tools(ui));
        egui::TopBottomPanel::top("props").exact_height(32.0).show(ctx, |ui| self.props(ui));
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| self.status_bar(ui));
        egui::SidePanel::left("palette").default_width(250.0).width_range(180.0..=420.0).show(ctx, |ui| self.palette(ui));
        egui::SidePanel::right("pages").exact_width(190.0).resizable(false).show(ctx, |ui| self.page_list(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::from_gray(205)))
            .show(ctx, |ui| self.canvas_ui(ui));
        self.palette_drop(ctx);
        self.dialogs(ctx);
        self.window_events(ctx);
        self.commit(ctx);
    }

    // ------------------------------------------------------------ 履歴

    /// 操作が一段落した時点で差分があれば履歴に積む
    fn commit(&mut self, ctx: &egui::Context) {
        let busy = self.drag.is_some() || ctx.input(|i| i.pointer.any_down()) || ctx.wants_keyboard_input();
        if !busy {
            self.commit_now();
        }
    }
    fn commit_now(&mut self) {
        if self.project != self.committed {
            let old = std::mem::replace(&mut self.committed, self.project.clone());
            self.undo.push(old);
            if self.undo.len() > UNDO_MAX {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }
    fn step(&mut self, back: bool) {
        self.commit_now();
        let from = if back { &mut self.undo } else { &mut self.redo };
        let Some(state) = from.pop() else { return };
        let old = std::mem::replace(&mut self.project, state);
        if back { &mut self.redo } else { &mut self.undo }.push(old.clone());
        self.committed = self.project.clone();
        // 変化のあったページを表示する
        if let Some(i) = (0..self.project.pages.len()).find(|&i| old.pages.get(i) != Some(&self.project.pages[i])) {
            self.page = i;
        }
        self.page = self.page.min(self.project.pages.len() - 1);
        self.editing = None;
        self.sel.clear();
    }

    // ------------------------------------------------------------ ファイル

    fn reset(&mut self, project: Project, path: Option<PathBuf>) {
        self.committed = project.clone();
        self.saved = project.clone();
        self.project = project;
        self.path = path;
        self.undo.clear();
        self.redo.clear();
        self.page = 0;
        self.sel.clear();
        self.editing = None;
        self.drag = None;
        self.fit = true;
    }
    /// 未保存の変更があれば確認してから実行する
    fn request(&mut self, ctx: &egui::Context, a: Action) {
        if self.dirty() {
            self.pending = Some(a);
        } else {
            self.perform(ctx, a);
        }
    }
    fn perform(&mut self, ctx: &egui::Context, a: Action) {
        match a {
            Action::New => {
                self.reset(Project::default(), None);
                self.status = "新しいプロジェクトを作成しました".into();
            }
            Action::Open(Some(p)) => self.open_path(p),
            Action::Open(None) => {
                let dlg = rfd::FileDialog::new().add_filter("UI Builder プロジェクト", &["wbb"]);
                if let Some(p) = dlg.pick_file() {
                    self.open_path(p);
                }
            }
            Action::Exit => {
                self.exiting = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
    pub fn open_path(&mut self, p: PathBuf) {
        match Project::load(&p) {
            Ok(project) => {
                self.status = format!("開きました: {}", p.display());
                self.reset(project, Some(p));
            }
            Err(e) => self.error = Some(format!("プロジェクトを開けませんでした。\n{e}")),
        }
    }
    fn stem(&self) -> String {
        let s = self.path.as_deref().and_then(Path::file_stem);
        s.map_or("無題".into(), |s| s.to_string_lossy().into_owned())
    }
    /// 保存できたら true
    fn save(&mut self, ask: bool) -> bool {
        let path = match (&self.path, ask) {
            (Some(p), false) => p.clone(),
            _ => {
                let dlg = rfd::FileDialog::new()
                    .add_filter("UI Builder プロジェクト", &["wbb"])
                    .set_file_name(format!("{}.wbb", self.stem()));
                match dlg.save_file() {
                    Some(p) => p,
                    None => return false,
                }
            }
        };
        match self.project.save(&path) {
            Ok(()) => {
                self.saved = self.project.clone();
                self.status = format!("保存しました: {}", path.display());
                self.path = Some(path);
                true
            }
            Err(e) => {
                self.error = Some(format!("保存できませんでした。\n{e}"));
                false
            }
        }
    }
    fn export(&mut self, kind: Export) {
        let (label, ext) = match kind {
            Export::PngPage | Export::PngAll => ("PNG画像", "png"),
            Export::Pdf => ("PDF", "pdf"),
            Export::Pptx => ("PowerPoint", "pptx"),
        };
        let safe = |s: &str| s.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
        let base = if kind == Export::PngPage {
            format!("{}_{}", self.stem(), safe(&self.cur().name))
        } else {
            self.stem()
        };
        let dlg = rfd::FileDialog::new().add_filter(label, &[ext]).set_file_name(format!("{base}.{ext}"));
        let Some(path) = dlg.save_file() else { return };
        let scale = if self.png2x { 2.0 } else { 1.0 };
        let pages = &self.project.pages;
        let result = match kind {
            Export::PngPage => export::png(self.cur(), scale).and_then(|d| crate::model::write_file(&path, &d)),
            Export::PngAll => pages.iter().enumerate().try_for_each(|(i, p)| {
                let stem = path.file_stem().unwrap_or_default().to_string_lossy();
                let to = path.with_file_name(format!("{stem}_{:02}_{}.png", i + 1, safe(&p.name)));
                export::png(p, scale).and_then(|d| crate::model::write_file(&to, &d))
            }),
            Export::Pdf => export::pdf(pages).and_then(|d| crate::model::write_file(&path, &d)),
            Export::Pptx => export::pptx(pages).and_then(|d| crate::model::write_file(&path, &d)),
        };
        match result {
            Ok(()) if kind == Export::PngAll => {
                self.status = format!("{}ページをPNGで書き出しました", self.project.pages.len())
            }
            Ok(()) => self.status = format!("書き出しました: {}", path.display()),
            Err(e) => self.error = Some(format!("書き出しに失敗しました。\n{e}")),
        }
    }

    // ------------------------------------------------------------ 編集

    pub fn insert(&mut self, def: &KindDef, x: f32, y: f32) {
        let id = self.project.new_id();
        let mut e = Element::new(id, def, x, y);
        if self.snap && !e.is_linear() {
            (e.x, e.y) = (self.snapped(e.x), self.snapped(e.y));
        }
        self.cur_mut().elements.push(e);
        self.sel = [id].into();
        self.status = format!("{} を配置しました（ダブルクリックで名前を変更）", def.title);
    }
    fn delete(&mut self) {
        let sel = std::mem::take(&mut self.sel);
        self.cur_mut().elements.retain(|e| !sel.contains(&e.id));
    }
    fn selected(&self) -> Vec<Element> {
        self.cur().elements.iter().filter(|e| self.sel.contains(&e.id)).cloned().collect()
    }
    fn copy(&mut self, ctx: &egui::Context) {
        if !self.sel.is_empty() {
            self.clipboard = self.selected();
            // Ctrl+V のイベントは OS のクリップボードに文字がある時だけ届く
            ctx.copy_text(self.clipboard.iter().map(|e| format!("{} {}", kinds::tag(&e.kind), e.name)).collect::<Vec<_>>().join("\n"));
        }
    }
    fn paste(&mut self, items: Vec<Element>) {
        self.sel.clear();
        for mut e in items {
            e.id = self.project.new_id();
            while self.cur().elements.iter().any(|o| o.kind == e.kind && o.x == e.x && o.y == e.y) {
                e.x += 16.0;
                e.y += 16.0;
            }
            self.sel.insert(e.id);
            self.cur_mut().elements.push(e);
        }
    }
    fn duplicate(&mut self) {
        let items = self.selected();
        self.paste(items);
    }
    fn restack(&mut self, front: bool) {
        let sel = self.sel.clone();
        let v = &mut self.cur_mut().elements;
        let (a, b): (Vec<_>, Vec<_>) = v.drain(..).partition(|e| sel.contains(&e.id) != front);
        v.extend(a);
        v.extend(b);
    }
    fn select_all(&mut self) {
        self.sel = self.cur().elements.iter().map(|e| e.id).collect();
    }
    /// 複数選択時は選択範囲、1個ならページを基準に揃える
    fn align(&mut self, ax: Option<f32>, ay: Option<f32>) {
        let sel = self.selected();
        let (mut x0, mut y0, mut x1, mut y1) = (0.0, 0.0, self.cur().w, self.cur().h);
        if sel.len() > 1 {
            (x0, y0, x1, y1) = sel.iter().map(Element::bounds).fold(
                (f32::MAX, f32::MAX, f32::MIN, f32::MIN),
                |a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)),
            );
        }
        for s in sel {
            let b = s.bounds();
            if let Some(e) = self.elem_mut(s.id) {
                if let Some(t) = ax {
                    e.x += x0 + (x1 - x0 - (b.2 - b.0)) * t - b.0;
                }
                if let Some(t) = ay {
                    e.y += y0 + (y1 - y0 - (b.3 - b.1)) * t - b.1;
                }
            }
        }
    }
    fn begin_edit(&mut self, id: u64) {
        if let Some(e) = self.elem_mut(id) {
            let text = e.name.clone();
            self.editing = Some(Editing { id, text, fresh: true });
            self.sel = [id].into();
        }
    }
    fn end_edit(&mut self, keep: bool) {
        if let Some(ed) = self.editing.take().filter(|_| keep)
            && let Some(e) = self.elem_mut(ed.id)
        {
            e.name = ed.text;
        }
    }
    fn go_page(&mut self, i: usize) {
        if i != self.page {
            self.end_edit(true);
            self.page = i;
            self.sel.clear();
            self.drag = None;
        }
    }
    fn add_page(&mut self) {
        self.end_edit(true);
        let at = self.page + 1;
        self.project.add_page(at);
        self.go_page(at);
    }
    fn delete_page(&mut self) {
        if self.project.pages.len() > 1 {
            self.editing = None;
            self.sel.clear();
            let p = self.project.pages.remove(self.page);
            self.page = self.page.min(self.project.pages.len() - 1);
            self.status = format!("「{}」を削除しました（Ctrl+Z で元に戻せます）", p.name);
        }
    }
    fn duplicate_page(&mut self) {
        self.end_edit(true);
        let mut p = self.cur().clone();
        p.id = self.project.new_id();
        p.name += " のコピー";
        for e in &mut p.elements {
            e.id = self.project.new_id();
        }
        self.project.pages.insert(self.page + 1, p);
        self.go_page(self.page + 1);
    }
    fn move_page(&mut self, up: bool) {
        let to = if up { self.page.wrapping_sub(1) } else { self.page + 1 };
        if to < self.project.pages.len() {
            self.project.pages.swap(self.page, to);
            self.page = to;
        }
    }
    fn set_zoom(&mut self, z: f32, anchor: Pos2) {
        let at = self.to_page(anchor);
        self.zoom = z.clamp(0.05, 8.0);
        self.pan = anchor - self.canvas.min - at.to_vec2() * self.zoom;
        self.fit = false;
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&chord(m, k)));
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        let c = Modifiers::COMMAND;
        if hit(cs, Key::S) {
            self.end_edit(true);
            self.save(true);
        } else if hit(c, Key::S) {
            self.end_edit(true);
            self.save(false);
        } else if hit(c, Key::O) {
            self.end_edit(true);
            self.request(ctx, Action::Open(None));
        } else if hit(c, Key::N) {
            self.end_edit(true);
            self.request(ctx, Action::New);
        }
        if ctx.wants_keyboard_input() || self.editing.is_some() || self.drag.is_some() {
            return;
        }
        if hit(cs, Key::Z) || hit(c, Key::Y) {
            self.step(false);
        } else if hit(c, Key::Z) {
            self.step(true);
        }
        if hit(c, Key::A) {
            self.select_all();
        }
        if hit(c, Key::D) {
            self.duplicate();
        }
        if hit(c, Key::Num0) {
            self.fit = true;
        }
        if hit(c, Key::Num1) {
            self.set_zoom(1.0, self.canvas.center());
        }
        if hit(c, Key::Plus) || hit(c, Key::Equals) {
            self.set_zoom(self.zoom * 1.25, self.canvas.center());
        }
        if hit(c, Key::Minus) {
            self.set_zoom(self.zoom / 1.25, self.canvas.center());
        }
        if hit(Modifiers::NONE, Key::Delete) || hit(Modifiers::NONE, Key::Backspace) {
            self.delete();
        }
        if hit(Modifiers::NONE, Key::Escape) {
            self.sel.clear();
        }
        if hit(Modifiers::NONE, Key::F2)
            && let Some(id) = self.single().map(|e| e.id)
        {
            self.begin_edit(id);
        }
        if hit(Modifiers::NONE, Key::PageUp) {
            self.go_page(self.page.saturating_sub(1));
        }
        if hit(Modifiers::NONE, Key::PageDown) {
            self.go_page((self.page + 1).min(self.project.pages.len() - 1));
        }
        for (key, x, y) in [
            (Key::ArrowLeft, -1.0, 0.0),
            (Key::ArrowRight, 1.0, 0.0),
            (Key::ArrowUp, 0.0, -1.0),
            (Key::ArrowDown, 0.0, 1.0),
        ] {
            let d = if hit(Modifiers::SHIFT, key) {
                10.0
            } else if hit(Modifiers::NONE, key) {
                1.0
            } else {
                continue;
            };
            for id in self.sel.clone() {
                if let Some(e) = self.elem_mut(id) {
                    e.x += x * d;
                    e.y += y * d;
                }
            }
        }
        for ev in ctx.input(|i| i.events.clone()) {
            match ev {
                egui::Event::Copy => self.copy(ctx),
                egui::Event::Cut => {
                    self.copy(ctx);
                    self.delete();
                }
                egui::Event::Paste(_) => self.paste(self.clipboard.clone()),
                _ => {}
            }
        }
    }

    // ------------------------------------------------------------ メニュー・ツールバー

    fn menu(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let item = |ui: &mut egui::Ui, on: bool, label: &str, key: &str| {
            let hit = ui.add_enabled(on, egui::Button::new(label).shortcut_text(key)).clicked();
            if hit {
                ui.close();
            }
            hit
        };
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("ファイル", |ui| {
                ui.set_min_width(230.0);
                if item(ui, true, "プロジェクトを新規作成", "Ctrl+N") {
                    self.request(&ctx, Action::New);
                }
                if item(ui, true, "プロジェクトを開く…", "Ctrl+O") {
                    self.request(&ctx, Action::Open(None));
                }
                ui.separator();
                if item(ui, true, "プロジェクトを保存", "Ctrl+S") {
                    self.save(false);
                }
                if item(ui, true, "名前を付けて保存…", "Ctrl+Shift+S") {
                    self.save(true);
                }
                ui.separator();
                ui.menu_button("エクスポート", |ui| {
                    for (label, kind) in [
                        ("PNG（現在のページ）…", Export::PngPage),
                        ("PNG（全ページ）…", Export::PngAll),
                        ("PDF（全ページ）…", Export::Pdf),
                        ("PowerPoint（全ページ）…", Export::Pptx),
                    ] {
                        if item(ui, true, label, "") {
                            self.export(kind);
                        }
                    }
                    ui.separator();
                    ui.checkbox(&mut self.png2x, "PNGを2倍の解像度にする");
                });
                ui.separator();
                if item(ui, true, "終了", "Alt+F4") {
                    self.request(&ctx, Action::Exit);
                }
            });
            let some = !self.sel.is_empty();
            ui.menu_button("編集", |ui| {
                ui.set_min_width(220.0);
                if item(ui, !self.undo.is_empty(), "元に戻す", "Ctrl+Z") {
                    self.step(true);
                }
                if item(ui, !self.redo.is_empty(), "やり直す", "Ctrl+Y") {
                    self.step(false);
                }
                ui.separator();
                self.edit_items(ui, some);
                ui.separator();
                if item(ui, true, "すべて選択", "Ctrl+A") {
                    self.select_all();
                }
            });
            ui.menu_button("表示", |ui| {
                ui.set_min_width(220.0);
                if item(ui, true, "全体を表示", "Ctrl+0") {
                    self.fit = true;
                }
                if item(ui, true, "等倍 (100%)", "Ctrl+1") {
                    self.set_zoom(1.0, self.canvas.center());
                }
                ui.separator();
                ui.checkbox(&mut self.grid, "グリッドを表示");
                ui.checkbox(&mut self.snap, "グリッドに吸着");
                ui.horizontal(|ui| {
                    ui.label("グリッド間隔");
                    ui.add(egui::DragValue::new(&mut self.grid_size).range(2.0..=200.0).max_decimals(0).suffix(" px"));
                });
            });
            ui.menu_button("ヘルプ", |ui| {
                if item(ui, true, "操作方法", "") {
                    self.help = true;
                }
            });
        });
    }

    fn edit_items(&mut self, ui: &mut egui::Ui, some: bool) {
        let ctx = ui.ctx().clone();
        let can_paste = !self.clipboard.is_empty();
        let single = self.single().map(|e| e.id);
        let mut pick = None;
        for (i, (on, label, key)) in [
            (single.is_some(), "名前を変更", "F2"),
            (some, "切り取り", "Ctrl+X"),
            (some, "コピー", "Ctrl+C"),
            (can_paste, "貼り付け", "Ctrl+V"),
            (some, "複製", "Ctrl+D"),
            (some, "削除", "Delete"),
            (some, "最前面へ", ""),
            (some, "最背面へ", ""),
        ]
        .into_iter()
        .enumerate()
        {
            if ui.add_enabled(on, egui::Button::new(label).shortcut_text(key)).clicked() {
                pick = Some(i);
                ui.close();
            }
        }
        match pick {
            Some(0) => self.begin_edit(single.unwrap()),
            Some(1) => {
                self.copy(&ctx);
                self.delete();
            }
            Some(2) => self.copy(&ctx),
            Some(3) => self.paste(self.clipboard.clone()),
            Some(4) => self.duplicate(),
            Some(5) => self.delete(),
            Some(6) => self.restack(true),
            Some(7) => self.restack(false),
            _ => {}
        }
    }

    fn tools(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let some = !self.sel.is_empty();
            let btn = |ui: &mut egui::Ui, on: bool, s: &str, tip: &str| {
                ui.add_enabled(on, egui::Button::new(s)).on_hover_text(tip).clicked()
            };
            if btn(ui, !self.undo.is_empty(), "元に戻す", "Ctrl+Z") {
                self.step(true);
            }
            if btn(ui, !self.redo.is_empty(), "やり直す", "Ctrl+Y") {
                self.step(false);
            }
            ui.separator();
            if btn(ui, some, "削除", "Delete") {
                self.delete();
            }
            if btn(ui, some, "複製", "Ctrl+D") {
                self.duplicate();
            }
            if btn(ui, some, "最前面", "選択した要素を一番手前へ") {
                self.restack(true);
            }
            if btn(ui, some, "最背面", "選択した要素を一番奥へ") {
                self.restack(false);
            }
            ui.separator();
            ui.add_enabled_ui(some, |ui| {
                ui.menu_button("揃える", |ui| {
                    for (s, x, y) in [
                        ("左揃え", Some(0.0), None),
                        ("左右中央", Some(0.5), None),
                        ("右揃え", Some(1.0), None),
                        ("上揃え", None, Some(0.0)),
                        ("上下中央", None, Some(0.5)),
                        ("下揃え", None, Some(1.0)),
                    ] {
                        if ui.button(s).clicked() {
                            self.align(x, y);
                            ui.close();
                        }
                    }
                });
            });
            ui.separator();
            let mid = self.canvas.center();
            if btn(ui, true, " － ", "縮小 (Ctrl+-)") {
                self.set_zoom(self.zoom / 1.25, mid);
            }
            if btn(ui, true, &format!("{:.0}%", self.zoom * 100.0), "等倍にする (Ctrl+1)") {
                self.set_zoom(1.0, mid);
            }
            if btn(ui, true, " ＋ ", "拡大 (Ctrl++)") {
                self.set_zoom(self.zoom * 1.25, mid);
            }
            if ui.selectable_label(self.fit, "全体表示").on_hover_text("Ctrl+0").clicked() {
                self.fit = true;
            }
            ui.separator();
            ui.checkbox(&mut self.grid, "グリッド");
            ui.checkbox(&mut self.snap, "吸着");
        });
    }

    /// 選択中の要素（なければスペース）の設定
    fn props(&mut self, ui: &mut egui::Ui) {
        fn num(ui: &mut egui::Ui, label: &str, v: &mut f32, lo: f32, hi: f32) {
            ui.label(label);
            ui.add(egui::DragValue::new(v).range(lo..=hi).max_decimals(0));
        }
        fn color(ui: &mut egui::Ui, label: &str, v: &mut Option<Col>) {
            ui.label(label);
            let mut c = v.unwrap_or([200; 3]);
            if ui.color_edit_button_srgb(&mut c).on_hover_text("色を変更").changed() {
                *v = Some(c);
            }
            if v.is_some() && ui.small_button("標準").on_hover_text("元の色に戻す").clicked() {
                *v = None;
            }
        }
        ui.horizontal_centered(|ui| {
            if let Some(id) = self.single().map(|e| e.id) {
                let Some(e) = self.elem_mut(id) else { return };
                let title = kinds::def(&e.kind).map_or("要素", |d| d.title);
                ui.label(RichText::new(title).strong().color(ACCENT));
                if !kinds::is_multiline(&e.kind) {
                    ui.add(egui::TextEdit::singleline(&mut e.name).desired_width(120.0).hint_text("名前"));
                }
                num(ui, "X", &mut e.x, -20000.0, 20000.0);
                num(ui, "Y", &mut e.y, -20000.0, 20000.0);
                if e.is_linear() {
                    // 太さと長さは中心を保って変える
                    let (cx, cy) = e.center();
                    num(ui, "長さ", &mut e.w, 10.0, 20000.0);
                    num(ui, "太さ", &mut e.h, 1.0, 400.0);
                    (e.x, e.y) = (cx - e.w / 2.0, cy - e.h / 2.0);
                    ui.label("角度");
                    let mut deg = e.angle.to_degrees().rem_euclid(360.0).round() % 360.0;
                    if ui.add(egui::DragValue::new(&mut deg).suffix("°").max_decimals(0)).changed() {
                        e.angle = deg.to_radians();
                    }
                    color(ui, "色", &mut e.line);
                } else {
                    num(ui, "幅", &mut e.w, 8.0, 20000.0);
                    num(ui, "高さ", &mut e.h, 4.0, 20000.0);
                    color(ui, "塗り", &mut e.fill);
                    color(ui, "線", &mut e.line);
                }
                num(ui, "文字", &mut e.font, 6.0, 200.0);
                color(ui, "文字色", &mut e.text);
            } else if self.sel.len() > 1 {
                ui.label(format!("{} 個の要素を選択中", self.sel.len()));
            } else {
                let p = self.cur_mut();
                ui.label(RichText::new("スペース").strong().color(ACCENT));
                num(ui, "幅", &mut p.w, PAGE_MIN, PAGE_MAX);
                num(ui, "高さ", &mut p.h, PAGE_MIN, PAGE_MAX);
                ui.label("背景色");
                ui.color_edit_button_srgb(&mut p.bg);
                ui.separator();
                for (s, w, h) in [("PC 1280×720", 1280., 720.), ("タブレット 768×1024", 768., 1024.), ("スマホ 390×844", 390., 844.)] {
                    if ui.button(s).clicked() {
                        (p.w, p.h) = (w, h);
                    }
                }
            }
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let p = self.cur();
                ui.label(format!("{:.0} × {:.0} px　要素 {}　{}/{} ページ", p.w, p.h, p.elements.len(), self.page + 1, self.project.pages.len()));
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(&self.status).truncate());
                });
            });
        });
    }

    // ------------------------------------------------------------ 左ペイン

    fn palette(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for (t, s) in [(Tab::Ui, "  UI  "), (Tab::Shapes, " 矩形 "), (Tab::Notes, " 指示 ")] {
                ui.selectable_value(&mut self.tab, t, RichText::new(s).size(14.0));
            }
        });
        ui.separator();
        let list = match self.tab {
            Tab::Ui => kinds::UI,
            Tab::Shapes => kinds::SHAPES,
            Tab::Notes => kinds::NOTES,
        };
        let mut q = String::new();
        if self.tab == Tab::Ui {
            ui.horizontal(|ui| {
                if !self.filter.is_empty() && ui.button("×").on_hover_text("検索を消す").clicked() {
                    self.filter.clear();
                }
                ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("要素を検索").desired_width(f32::INFINITY));
            });
            q = self.filter.trim().to_lowercase();
        }
        egui::ScrollArea::vertical().id_salt(self.tab as u8).auto_shrink(false).show(ui, |ui| {
            let mut cat = "";
            let mut any = false;
            for d in list {
                if !q.is_empty() && !d.title.to_lowercase().contains(&q) && !d.id.contains(&q) {
                    continue;
                }
                any = true;
                if d.cat != cat {
                    cat = d.cat;
                    ui.add_space(4.0);
                    ui.label(RichText::new(cat).strong().color(Color32::from_gray(90)));
                }
                self.palette_item(ui, d);
            }
            if !any {
                ui.label("該当する要素がありません");
            }
        });
    }

    fn palette_item(&mut self, ui: &mut egui::Ui, d: &'static KindDef) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 62.0), Sense::hover());
        let resp = ui.interact(rect, Id::new(("item", d.id)), Sense::click_and_drag());
        if resp.drag_started_by(PointerButton::Primary) {
            self.end_edit(true);
            self.palette_drag = Some(d);
        }
        if resp.double_clicked() {
            let (w, h) = (self.cur().w, self.cur().h);
            self.insert(d, w / 2.0, h / 2.0);
        }
        if !ui.is_rect_visible(rect) {
            return;
        }
        let resp = resp.on_hover_cursor(CursorIcon::Grab);
        let bg = if resp.hovered() { Color32::from_rgb(224, 234, 254) } else { Color32::from_gray(252) };
        let p = ui.painter();
        p.rect(rect, 4.0, bg, Stroke::new(1.0, Color32::from_gray(222)), StrokeKind::Inside);
        let pic = Rect::from_min_size(rect.min + vec2(5.0, 5.0), vec2(104.0, 52.0));
        // 白い線や図形も見えるよう画像の下地は灰色にする
        let tone = if d.id.ends_with("white") { 165 } else { 238 };
        p.rect_filled(pic, 2.0, Color32::from_gray(tone));
        let mut e = Element::new(0, d, 0.0, 0.0);
        (e.w, e.h) = (d.w.min(190.0), d.h.min(96.0));
        (e.x, e.y) = (-e.w / 2.0, -e.h / 2.0);
        let (x0, y0, x1, y1) = e.bounds();
        let k = ((pic.width() - 8.0) / (x1 - x0)).min((pic.height() - 8.0) / (y1 - y0)).min(0.8);
        draw::paint(&p.with_clip_rect(pic.intersect(ui.clip_rect())), &kinds::draw(&e), pic.center(), k);
        let x = pic.right() + 8.0;
        let p = p.with_clip_rect(rect.intersect(ui.clip_rect()));
        let tag = kinds::tag(d.id);
        let ink = Color32::from_gray(40);
        let g = ui.fonts_mut(|f| f.layout(d.title.into(), FontId::proportional(12.0), ink, rect.right() - x - 4.0));
        let th = if tag.is_empty() { 0.0 } else { 15.0 };
        let y = rect.center().y - (g.size().y + th) / 2.0;
        let gh = g.size().y;
        p.galley(pos2(x, y), g, ink);
        if !tag.is_empty() {
            p.text(pos2(x, y + gh), Align2::LEFT_TOP, tag, FontId::monospace(11.0), Color32::from_gray(120));
        }
    }

    fn palette_drop(&mut self, ctx: &egui::Context) {
        let Some(d) = self.palette_drag else { return };
        let (pos, down, esc) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down(), i.key_pressed(Key::Escape)));
        let Some(pos) = pos.filter(|_| !esc) else {
            self.palette_drag = None;
            return;
        };
        let inside = self.canvas.contains(pos);
        if down {
            ctx.set_cursor_icon(if inside { CursorIcon::Grabbing } else { CursorIcon::NoDrop });
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("ghost")));
            let mut e = Element::new(0, d, 0.0, 0.0);
            (e.x, e.y) = (-e.w / 2.0, -e.h / 2.0);
            draw::paint(&p, &kinds::draw(&e), pos, self.zoom);
            let (x0, y0, x1, y1) = e.bounds();
            let r = Rect::from_min_max(pos + vec2(x0, y0) * self.zoom, pos + vec2(x1, y1) * self.zoom);
            p.rect_stroke(r, 0.0, Stroke::new(1.0, ACCENT), StrokeKind::Outside);
            ctx.request_repaint();
        } else {
            self.palette_drag = None;
            if inside {
                let q = self.to_page(pos);
                self.insert(d, q.x, q.y);
            }
        }
    }

    // ------------------------------------------------------------ 右ペイン

    fn page_list(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("スペース").strong());
            if ui.button(RichText::new("＋").strong()).on_hover_text("スペースを追加").clicked() {
                self.add_page();
            }
            let many = self.project.pages.len() > 1;
            let minus = ui.add_enabled(many, egui::Button::new(RichText::new("－").strong()));
            if minus.on_hover_text("表示中のスペースを削除").clicked() {
                self.delete_page();
            }
        });
        ui.horizontal(|ui| {
            if ui.small_button("複製").clicked() {
                self.duplicate_page();
            }
            if ui.add_enabled(self.page > 0, egui::Button::new("上へ").small()).clicked() {
                self.move_page(true);
            }
            let last = self.page + 1 == self.project.pages.len();
            if ui.add_enabled(!last, egui::Button::new("下へ").small()).clicked() {
                self.move_page(false);
            }
        });
        ui.separator();
        let mut go = None;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for i in 0..self.project.pages.len() {
                let page = &self.project.pages[i];
                let w = ui.available_width() - 6.0;
                let k = (w / page.w).min(150.0 / page.h);
                let size = vec2(page.w, page.h) * k;
                let (row, _) = ui.allocate_exact_size(vec2(w, size.y + 6.0), Sense::hover());
                let r = Rect::from_center_size(row.center(), size);
                let resp = ui.interact(r, Id::new(("thumb", page.id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                if resp.clicked() {
                    go = Some(i);
                }
                if ui.is_rect_visible(row) {
                    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                    draw::paint_page(&p, page, r.min, k);
                    let on = i == self.page;
                    let c = if on { ACCENT } else { Color32::from_gray(170) };
                    ui.painter().rect_stroke(r, 0.0, Stroke::new(if on { 3.0 } else { 1.0 }, c), StrokeKind::Outside);
                }
                let page = &mut self.project.pages[i];
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut page.name)
                        .id(Id::new(("name", page.id)))
                        .horizontal_align(egui::Align::Center)
                        .desired_width(w),
                );
                if resp.secondary_clicked() {
                    resp.request_focus();
                }
                if resp.gained_focus() {
                    go = Some(i);
                }
                if resp.lost_focus() && page.name.trim().is_empty() {
                    page.name = format!("ページ{}", i + 1);
                }
                ui.add_space(8.0);
            }
        });
        if let Some(i) = go {
            self.go_page(i);
        }
    }

    // ------------------------------------------------------------ キャンバス

    fn canvas_ui(&mut self, ui: &mut egui::Ui) {
        let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        self.canvas = rect;
        if self.fit && !matches!(self.drag, Some(Drag::Edge { .. })) {
            let (w, h) = (self.cur().w, self.cur().h);
            self.zoom = ((rect.width() - 56.0) / w).min((rect.height() - 56.0) / h).clamp(0.05, 1.0);
            self.pan = (rect.size() - vec2(w, h) * self.zoom) / 2.0;
        }
        self.navigate(ui, &resp);
        self.pointer(ui, &resp);

        let p = ui.painter().with_clip_rect(rect);
        let page = self.cur();
        let origin = self.to_screen(0.0, 0.0);
        let pr = Rect::from_min_size(origin, vec2(page.w, page.h) * self.zoom);
        p.rect_filled(pr.translate(vec2(3.0, 3.0)), 0.0, Color32::from_black_alpha(40));
        p.rect_filled(pr, 0.0, c32(page.bg));
        if self.grid && self.grid_size * self.zoom >= 4.0 {
            let st = Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 140, 180, 60));
            for i in 1..(page.w / self.grid_size).ceil() as i32 {
                p.vline(origin.x + i as f32 * self.grid_size * self.zoom, pr.y_range(), st);
            }
            for i in 1..(page.h / self.grid_size).ceil() as i32 {
                p.hline(pr.x_range(), origin.y + i as f32 * self.grid_size * self.zoom, st);
            }
        }
        for e in &page.elements {
            draw::paint(&p, &kinds::draw(e), origin, self.zoom);
        }
        p.rect_stroke(pr, 0.0, Stroke::new(1.0, Color32::from_gray(130)), StrokeKind::Outside);
        // スペースの端をつかめることを示す目印
        let bar = Color32::from_rgb(110, 130, 170);
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1)] {
            let c = pr.center() + vec2(pr.width() / 2.0 + 5.0, pr.height() / 2.0 + 5.0) * vec2(dx as f32, dy as f32);
            let s = match (dx, dy) {
                (1, 1) => vec2(8.0, 8.0),
                (_, 0) => vec2(5.0, 40.0),
                _ => vec2(40.0, 5.0),
            };
            p.rect_filled(Rect::from_center_size(c, s), 2.0, bar);
        }
        for e in page.elements.iter().filter(|e| self.sel.contains(&e.id)) {
            let pts = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| {
                let q = e.to_page(x * e.w / 2.0, y * e.h / 2.0);
                self.to_screen(q.0, q.1)
            });
            p.add(egui::Shape::closed_line(pts.to_vec(), Stroke::new(1.2, ACCENT)));
        }
        if self.editing.is_none()
            && let Some(e) = self.single()
        {
            for (g, pos) in self.grips(e) {
                if g == Grip::Rotate {
                    let c = e.center();
                    p.line_segment([self.to_screen(c.0, c.1), pos], Stroke::new(1.0, ACCENT));
                    p.circle(pos, 6.0, Color32::from_rgb(250, 204, 21), Stroke::new(1.5, ACCENT));
                } else if matches!(g, Grip::End(_)) {
                    p.circle(pos, 5.5, Color32::WHITE, Stroke::new(1.5, ACCENT));
                } else {
                    p.rect(Rect::from_center_size(pos, Vec2::splat(HANDLE)), 1.0, Color32::WHITE, Stroke::new(1.2, ACCENT), StrokeKind::Middle);
                }
            }
        }
        if let (Some(Drag::Marquee { start, .. }), Some(pos)) = (&self.drag, ui.ctx().pointer_latest_pos()) {
            let r = Rect::from_two_pos(self.to_screen(start.x, start.y), pos);
            p.rect(r, 0.0, ACCENT.gamma_multiply(0.12), Stroke::new(1.0, ACCENT), StrokeKind::Middle);
        }
        resp.context_menu(|ui| {
            ui.set_min_width(170.0);
            self.edit_items(ui, !self.sel.is_empty());
        });
        self.name_editor(ui);
    }

    fn navigate(&mut self, ui: &egui::Ui, resp: &egui::Response) {
        if resp.contains_pointer() && self.drag.is_none() {
            let (scroll, zoom, pos) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.pointer.hover_pos()));
            if zoom != 1.0 {
                self.set_zoom(self.zoom * zoom, pos.unwrap_or(resp.rect.center()));
            } else if scroll != Vec2::ZERO {
                self.pan += scroll;
                self.fit = false;
            }
        }
        if resp.dragged_by(PointerButton::Middle) {
            self.pan += resp.drag_delta();
            self.fit = false;
        }
        // ページを見失わないように、一部は必ず画面に残す
        let size = vec2(self.cur().w, self.cur().h) * self.zoom;
        let keep = Vec2::splat(40.0);
        self.pan = self.pan.clamp(keep - size, (resp.rect.size() - keep).max(keep - size));
    }

    fn grips(&self, e: &Element) -> Vec<(Grip, Pos2)> {
        let at = |x: f32, y: f32| {
            let q = e.to_page(x, y);
            self.to_screen(q.0, q.1)
        };
        let (hw, hh) = (e.w / 2.0, e.h / 2.0);
        if e.is_linear() {
            let gap = 5.0 / self.zoom;
            return vec![
                (Grip::Rotate, at(0.0, -hh - ROTATE_GAP / self.zoom)),
                (Grip::End(-1), at(-hw, 0.0)),
                (Grip::End(1), at(hw, 0.0)),
                (Grip::Thick(-1), at(0.0, -hh - gap)),
                (Grip::Thick(1), at(0.0, hh + gap)),
            ];
        }
        let mut v = vec![];
        for (x, y) in [(1, 1), (-1, -1), (1, -1), (-1, 1), (1, 0), (0, 1), (-1, 0), (0, -1)] {
            // 小さい要素では辺のつまみを省き、つかんで動かせる場所を残す
            let small = (x == 0 && e.w * self.zoom < 30.0) || (y == 0 && e.h * self.zoom < 30.0);
            if !small {
                v.push((Grip::Box(x, y), at(x as f32 * hw, y as f32 * hh)));
            }
        }
        v
    }

    fn grip_at(&self, pos: Pos2) -> Option<Grip> {
        let e = self.single()?;
        self.grips(e).into_iter().find(|(_, p)| (*p - pos).abs().max_elem() <= HANDLE * 0.8).map(|(g, _)| g)
    }
    fn edge_at(&self, pos: Pos2) -> Option<(i8, i8)> {
        let p = self.cur();
        let r = Rect::from_min_max(self.to_screen(0.0, 0.0), self.to_screen(p.w, p.h));
        if r.contains(pos) || !r.expand(11.0).contains(pos) {
            return None;
        }
        let near = |v: f32, lo: f32, hi: f32| if v > hi - 3.0 { 1 } else if v < lo + 3.0 { -1 } else { 0 };
        Some((near(pos.x, r.left(), r.right()), near(pos.y, r.top(), r.bottom())))
    }
    /// 手前から探す。入れ物より中身を優先する。
    fn hit(&self, pos: Pos2) -> Option<u64> {
        let q = self.to_page(pos);
        let tol = |e: &Element| if e.is_linear() || e.h * self.zoom < 10.0 { 5.0 / self.zoom } else { 0.0 };
        let under = || self.cur().elements.iter().rev().filter(|e| e.contains(q.x, q.y, tol(e)));
        under().find(|e| !kinds::is_container(&e.kind)).or_else(|| under().next()).map(|e| e.id)
    }

    fn pointer(&mut self, ui: &egui::Ui, resp: &egui::Response) {
        let (pos, pressed, down, second, mods) = ui.input(|i| {
            let p = &i.pointer;
            (p.latest_pos(), p.primary_pressed(), p.primary_down(), p.secondary_pressed(), i.modifiers)
        });
        let Some(pos) = pos else { return };
        let over = resp.contains_pointer() && self.palette_drag.is_none();
        let q = self.to_page(pos);

        if over && second && self.drag.is_none() {
            match self.hit(pos) {
                Some(id) if !self.sel.contains(&id) => self.sel = [id].into(),
                None => self.sel.clear(),
                _ => {}
            }
        }
        if over && resp.double_clicked_by(PointerButton::Primary) {
            self.drag = None;
            if let Some(id) = self.hit(pos) {
                self.begin_edit(id);
            }
            return;
        }
        if over && pressed {
            self.end_edit(true);
            ui.ctx().memory_mut(|m| {
                if let Some(f) = m.focused() {
                    m.surrender_focus(f);
                }
            });
            self.press(pos, q, mods);
        }
        if over && self.drag.is_none() {
            self.hover_cursor(ui, pos);
        }
        if self.drag.is_some() {
            self.drag_to(pos, q, mods);
            if !down {
                if let Some(Drag::Edge { fit, .. }) = self.drag.take() {
                    self.fit = fit;
                }
            }
        }
    }

    fn hover_cursor(&self, ui: &egui::Ui, pos: Pos2) {
        let icon = if let Some(g) = self.grip_at(pos) {
            match g {
                Grip::Box(x, y) => edge_cursor(x, y),
                Grip::End(_) => CursorIcon::Crosshair,
                Grip::Thick(_) => CursorIcon::ResizeVertical,
                Grip::Rotate => CursorIcon::Alias,
            }
        } else if let Some((x, y)) = self.edge_at(pos) {
            edge_cursor(x, y)
        } else if self.hit(pos).is_some() {
            CursorIcon::Move
        } else {
            return;
        };
        ui.ctx().set_cursor_icon(icon);
    }

    fn press(&mut self, pos: Pos2, q: Pos2, mods: Modifiers) {
        let add = mods.shift || mods.command;
        if let (Some(grip), Some(e)) = (self.grip_at(pos), self.single()) {
            self.drag = Some(Drag::Grip { grip, orig: e.clone(), start: q });
        } else if let Some((dx, dy)) = self.edge_at(pos) {
            self.sel.clear();
            self.drag = Some(Drag::Edge { dx, dy, start: pos, orig: self.cur().clone(), pan: self.pan, zoom: self.zoom, fit: self.fit });
        } else if let Some(id) = self.hit(pos) {
            if add {
                if !self.sel.remove(&id) {
                    self.sel.insert(id);
                }
            } else if !self.sel.contains(&id) {
                self.sel = [id].into();
            }
            let orig = self.selected().iter().map(|e| (e.id, e.x, e.y)).collect();
            self.drag = Some(Drag::Move { start: q, orig, moved: false });
        } else {
            if !add {
                self.sel.clear();
            }
            self.drag = Some(Drag::Marquee { start: q, base: self.sel.clone() });
        }
    }

    fn drag_to(&mut self, pos: Pos2, q: Pos2, mods: Modifiers) {
        let Some(mut drag) = self.drag.take() else { return };
        match &mut drag {
            Drag::Move { start, orig, moved } => {
                let mut d = q - *start;
                // クリックのわずかなぶれでは動かさない
                *moved |= d.length() * self.zoom > 3.0;
                if *moved {
                    if mods.shift {
                        if d.x.abs() > d.y.abs() { d.y = 0.0 } else { d.x = 0.0 }
                    }
                    if let Some(&(_, x, y)) = orig.first() {
                        d = vec2(self.snapped(x + d.x) - x, self.snapped(y + d.y) - y);
                    }
                    for &(id, x, y) in orig.iter() {
                        if let Some(e) = self.elem_mut(id) {
                            (e.x, e.y) = (x + d.x, y + d.y);
                        }
                    }
                }
            }
            Drag::Grip { grip, orig, start } => {
                let new = self.apply_grip(*grip, orig, *start, q, mods);
                if let Some(e) = self.elem_mut(orig.id) {
                    *e = new;
                }
            }
            Drag::Marquee { start, base } => {
                let r = Rect::from_two_pos(*start, q);
                self.sel = base.clone();
                if r.width().max(r.height()) * self.zoom > 3.0 {
                    let hits = self.cur().elements.iter().filter(|e| {
                        let b = e.bounds();
                        r.contains_rect(Rect::from_min_max(pos2(b.0, b.1), pos2(b.2, b.3)))
                    });
                    let hits: Vec<u64> = hits.map(|e| e.id).collect();
                    self.sel.extend(hits);
                }
            }
            Drag::Edge { dx, dy, start, orig, pan, zoom, .. } => {
                let d = (pos - *start) / *zoom;
                let size = |s: i8, d: f32, old: f32| {
                    if s == 0 { old } else { self.snapped(old + d * s as f32).clamp(PAGE_MIN, PAGE_MAX) }
                };
                let (w, h) = (size(*dx, d.x, orig.w), size(*dy, d.y, orig.h));
                // 左端・上端を動かす時は中身の見た目の位置を保つ
                let sx = if *dx < 0 { w - orig.w } else { 0.0 };
                let sy = if *dy < 0 { h - orig.h } else { 0.0 };
                self.pan = *pan - vec2(sx, sy) * *zoom;
                let page = self.cur_mut();
                (page.w, page.h) = (w, h);
                for (e, o) in page.elements.iter_mut().zip(&orig.elements) {
                    (e.x, e.y) = (o.x + sx, o.y + sy);
                }
            }
        }
        self.drag = Some(drag);
    }

    fn apply_grip(&self, grip: Grip, o: &Element, start: Pos2, q: Pos2, mods: Modifiers) -> Element {
        use std::f32::consts::{FRAC_PI_2, PI};
        let mut e = o.clone();
        // Shift で 15 度刻み、そうでなければ水平・垂直の近くだけ吸い付ける
        let settle = |a: f32| {
            let step = if mods.shift { PI / 12.0 } else { FRAC_PI_2 };
            let near = (a / step).round() * step;
            if mods.shift || (a - near).abs() < 0.035 { near } else { a }
        };
        match grip {
            Grip::Rotate => {
                let c = o.center();
                e.angle = settle((q.y - c.1).atan2(q.x - c.0) + FRAC_PI_2);
            }
            Grip::End(s) => {
                let s = s as f32;
                let fixed = o.to_page(-s * o.w / 2.0, 0.0);
                let tip = o.to_page(s * o.w / 2.0, 0.0);
                // つかんだ位置と端点のずれを保つ
                let t = (tip.0 + q.x - start.x, tip.1 + q.y - start.y);
                let (dx, dy) = ((t.0 - fixed.0) * s, (t.1 - fixed.1) * s);
                e.w = dx.hypot(dy).max(10.0);
                e.angle = settle(dy.atan2(dx));
                let (sin, cos) = e.angle.sin_cos();
                e.x = fixed.0 + s * cos * e.w / 2.0 - e.w / 2.0;
                e.y = fixed.1 + s * sin * e.w / 2.0 - e.h / 2.0;
            }
            Grip::Thick(s) => {
                let d = (o.to_local(q.x, q.y).1 - o.to_local(start.x, start.y).1) * s as f32;
                e.h = (o.h + d * 2.0).round().clamp(1.0, 400.0);
                e.y = o.center().1 - e.h / 2.0;
            }
            Grip::Box(hx, hy) => {
                let d = q - start;
                let side = |s: i8, pos: f32, len: f32, d: f32, min: f32| match s {
                    1 => (pos, (self.snapped(pos + len + d) - pos).max(min)),
                    -1 => {
                        let p = self.snapped(pos + d).min(pos + len - min);
                        (p, pos + len - p)
                    }
                    _ => (pos, len),
                };
                (e.x, e.w) = side(hx, o.x, o.w, d.x, 8.0);
                (e.y, e.h) = side(hy, o.y, o.h, d.y, 4.0);
                if mods.shift && hx != 0 && hy != 0 {
                    // 縦横比を保つ
                    let k = (e.w / o.w).max(e.h / o.h);
                    (e.w, e.h) = (o.w * k, o.h * k);
                    if hx < 0 {
                        e.x = o.x + o.w - e.w;
                    }
                    if hy < 0 {
                        e.y = o.y + o.h - e.h;
                    }
                }
            }
        }
        e
    }

    /// ダブルクリックで開く名前入力欄
    fn name_editor(&mut self, ui: &mut egui::Ui) {
        let Some(id) = self.editing.as_ref().map(|e| e.id) else { return };
        let Some(e) = self.cur().elements.iter().find(|e| e.id == id).cloned() else {
            self.editing = None;
            return;
        };
        let multi = kinds::is_multiline(&e.kind);
        let (x0, y0, x1, y1) = e.bounds();
        let r = Rect::from_min_max(self.to_screen(x0, y0), self.to_screen(x1, y1));
        let size = (e.font * self.zoom).clamp(12.0, 40.0);
        let w = r.width().max(160.0);
        let rows = if multi { ((r.height() / (size * 1.5)) as usize).max(3) } else { 1 };
        let h = rows as f32 * size * 1.5 + 8.0;
        let mut at = if multi { r.min } else { pos2(r.center().x - w / 2.0, r.center().y - h / 2.0) };
        at = at.clamp(self.canvas.min, (self.canvas.max - vec2(w, h)).max(self.canvas.min));
        let Some(ed) = &mut self.editing else { return };
        let out = egui::Area::new(Id::new("name-editor")).order(egui::Order::Foreground).fixed_pos(at).constrain(false).show(ui.ctx(), |ui| {
            egui::Frame::NONE.fill(Color32::WHITE).stroke(Stroke::new(2.0, ACCENT)).show(ui, |ui| {
                let te = if multi { egui::TextEdit::multiline(&mut ed.text) } else { egui::TextEdit::singleline(&mut ed.text) };
                te.id(Id::new(("name-text", id)))
                    .font(FontId::proportional(size))
                    .desired_width(w)
                    .desired_rows(rows)
                    .hint_text("名前を入力")
                    .show(ui)
            })
        });
        let mut te = out.inner.inner;
        if ed.fresh {
            ed.fresh = false;
            te.response.request_focus();
            let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(ed.text.chars().count()));
            te.state.cursor.set_char_range(Some(all));
            te.state.store(ui.ctx(), te.response.id);
        } else {
            let (esc, done) = ui.input(|i| (i.key_pressed(Key::Escape), i.modifiers.command && i.key_pressed(Key::Enter)));
            if esc {
                self.end_edit(false);
            } else if done || te.response.lost_focus() {
                self.end_edit(true);
            }
        }
    }

    // ------------------------------------------------------------ ダイアログ・ウィンドウ

    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(action) = self.pending.clone() {
            let mut answer = 0;
            let m = egui::Modal::new(Id::new("confirm")).show(ctx, |ui| {
                ui.set_width(340.0);
                ui.heading("変更を保存しますか？");
                ui.add_space(6.0);
                ui.label(format!("「{}」には保存していない変更があります。", self.stem()));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    for (i, s) in [(1, "保存する"), (2, "保存しない"), (3, "キャンセル")] {
                        if ui.button(s).clicked() {
                            answer = i;
                        }
                    }
                });
            });
            if m.should_close() {
                answer = 3;
            }
            if answer != 0 {
                self.pending = None;
                if answer == 2 || (answer == 1 && self.save(false)) {
                    self.perform(ctx, action);
                }
            }
        }
        if self.help {
            let m = egui::Modal::new(Id::new("help")).show(ctx, |ui| {
                ui.set_width(520.0);
                ui.heading("操作方法");
                ui.add_space(6.0);
                egui::Grid::new("help-grid").num_columns(2).spacing([18.0, 5.0]).show(ui, |ui| {
                    for (a, b) in [
                        ("配置", "左の一覧からスペースへドラッグ＆ドロップ"),
                        ("名前", "要素をダブルクリック（改行できる要素は Ctrl+Enter で確定）"),
                        ("移動", "要素をドラッグ／矢印キー（Shift で 10px）"),
                        ("サイズ変更", "選択中の要素の四角いつまみをドラッグ（Shift で比率維持）"),
                        ("線・矢印", "両端の丸で伸縮と向き、黄色い丸で回転（Shift で 15°刻み）"),
                        ("複数選択", "Shift+クリック、または何もない所から囲む"),
                        ("削除", "Delete キー"),
                        ("スペースのサイズ", "スペースの端をドラッグ"),
                        ("拡大縮小・移動", "Ctrl+ホイール・ホイール／中ボタンドラッグ"),
                        ("ルビ・添え字", "「漢字|かんじ」のように | で区切る"),
                        ("リスト・メニュー", "1行が1項目"),
                    ] {
                        ui.strong(a);
                        ui.label(b);
                        ui.end_row();
                    }
                });
                ui.add_space(10.0);
                ui.button("閉じる").clicked()
            });
            if m.inner || m.should_close() {
                self.help = false;
            }
        }
        if let Some(msg) = self.error.clone() {
            let m = egui::Modal::new(Id::new("error")).show(ctx, |ui| {
                ui.set_width(380.0);
                ui.heading("エラー");
                ui.add_space(6.0);
                ui.label(msg);
                ui.add_space(12.0);
                ui.button("OK").clicked()
            });
            if m.inner || m.should_close() {
                self.error = None;
            }
        }
    }

    fn window_events(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.exiting {
            self.end_edit(true);
            if self.dirty() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pending = Some(Action::Exit);
            }
        }
        let dropped = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()));
        if let Some(p) = dropped {
            self.request(ctx, Action::Open(Some(p)));
        }
        let title = format!("{}{} - UI Builder", if self.dirty() { "*" } else { "" }, self.stem());
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }
}

fn edge_cursor(x: i8, y: i8) -> CursorIcon {
    match (x, y) {
        (_, 0) => CursorIcon::ResizeHorizontal,
        (0, _) => CursorIcon::ResizeVertical,
        _ if x == y => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    }
}
