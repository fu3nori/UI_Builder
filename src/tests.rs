use crate::app::{App, setup};
use crate::kinds;
use crate::model::{Element, Page, Project};
use crate::{export, text};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2};

/// 実際の入力イベントを流して画面なしで操作する
struct Rig {
    ctx: egui::Context,
    app: App,
    t: f64,
}

impl Rig {
    fn new() -> Self {
        let ctx = egui::Context::default();
        setup(&ctx);
        let mut r = Rig { ctx, app: App::default(), t: 0.0 };
        r.frame(vec![]);
        r.frame(vec![]);
        r
    }
    fn frame(&mut self, events: Vec<Event>) {
        self.t += 0.05;
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0))),
            time: Some(self.t),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let _ = self.ctx.run(raw, |c| app.ui(c));
    }
    fn button(&mut self, p: Pos2, pressed: bool) {
        self.frame(vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
    }
    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.button(p, true);
        self.button(p, false);
    }
    fn drag(&mut self, a: Pos2, b: Pos2) {
        self.t += 1.0;
        self.frame(vec![Event::PointerMoved(a)]);
        self.button(a, true);
        for i in 1..=5 {
            self.frame(vec![Event::PointerMoved(a + (b - a) * (i as f32 / 5.0))]);
        }
        self.button(b, false);
        self.frame(vec![]);
        self.t += 1.0;
    }
    fn key(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }]);
        }
        self.frame(vec![]);
    }
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.app.to_screen(x, y)
    }
    fn page(&self) -> &Page {
        &self.app.project.pages[self.app.page]
    }
    fn item(&self, id: &str) -> Pos2 {
        self.ctx.read_response(egui::Id::new(("item", id))).expect("palette item").rect.center()
    }
}

#[test]
fn place_move_resize_rename_delete_undo() {
    let mut r = Rig::new();
    let (from, to) = (r.item("button"), r.at(400.0, 300.0));
    r.drag(from, to);
    let e = r.page().elements[0].clone();
    assert_eq!(e.kind, "button");
    assert!((e.center().0 - 400.0).abs() < 2.0 && (e.center().1 - 300.0).abs() < 2.0);

    let (a, b) = (r.at(400.0, 300.0), r.at(600.0, 420.0));
    r.drag(a, b);
    let m = r.page().elements[0].clone();
    assert!((m.center().0 - 600.0).abs() < 3.0 && (m.center().1 - 420.0).abs() < 3.0);

    let (a, b) = (r.at(m.x + m.w, m.y + m.h), r.at(m.x + m.w + 100.0, m.y + m.h + 50.0));
    r.drag(a, b);
    let s = r.page().elements[0].clone();
    assert!((s.w - m.w - 100.0).abs() < 3.0 && (s.h - m.h - 50.0).abs() < 3.0, "{s:?}");

    let c = r.at(s.center().0, s.center().1);
    r.click(c);
    r.click(c);
    r.frame(vec![]);
    r.frame(vec![Event::Text("ログイン".into())]);
    r.key(Key::Enter, Modifiers::NONE);
    assert_eq!(r.page().elements[0].name, "ログイン");

    r.key(Key::Delete, Modifiers::NONE);
    assert!(r.page().elements.is_empty());
    r.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(r.page().elements[0].name, "ログイン");
    r.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(r.page().elements[0].name, "ボタン");
}

#[test]
fn arrow_rotates_and_stretches() {
    let mut r = Rig::new();
    r.app.insert(kinds::def("note:arrow").unwrap(), 500.0, 300.0);
    r.frame(vec![]);
    let e = r.page().elements[0].clone();
    let up = r.at(500.0, 300.0 - e.h / 2.0) - vec2(0.0, 30.0);
    let right = r.at(500.0, 300.0) + vec2(80.0, 0.0);
    r.drag(up, right);
    let d = r.page().elements[0].clone();
    assert!((d.angle.to_degrees() - 90.0).abs() < 1.0, "{}", d.angle.to_degrees());
    // 下向きになった先端をさらに下へ
    let (a, b) = (r.at(500.0, 390.0), r.at(500.0, 490.0));
    r.drag(a, b);
    let l = r.page().elements[0].clone();
    assert!((l.w - 280.0).abs() < 3.0, "{l:?}");
    assert!((l.to_page(-l.w / 2.0, 0.0).1 - 210.0).abs() < 2.0, "始点が動いた");
}

#[test]
fn page_edges_resize() {
    let mut r = Rig::new();
    let a = r.at(1280.0, 360.0) + vec2(5.0, 0.0);
    r.drag(a, a - vec2(200.0 * r.app.zoom, 0.0));
    assert!((r.page().w - 1080.0).abs() < 2.0, "{}", r.page().w);
    let a = r.at(500.0, 720.0) + vec2(0.0, 5.0);
    r.drag(a, a + vec2(0.0, 100.0 * r.app.zoom));
    assert!((r.page().h - 820.0).abs() < 2.0, "{}", r.page().h);
}

#[test]
fn thumbnail_switches_and_name_edits() {
    let mut r = Rig::new();
    r.app.project.add_page(1);
    r.frame(vec![]);
    let id = r.app.project.pages[1].id;
    let thumb = r.ctx.read_response(egui::Id::new(("thumb", id))).unwrap().rect.center();
    r.click(thumb);
    assert_eq!(r.app.page, 1);
    assert_eq!(r.page().name, "ページ2");
    let name = r.ctx.read_response(egui::Id::new(("name", id))).unwrap().rect.center();
    r.click(name);
    r.frame(vec![Event::Text("A".into())]);
    // 入力中の Delete で要素が消えないこと
    r.app.insert(kinds::def("p").unwrap(), 100.0, 100.0);
    r.key(Key::Delete, Modifiers::NONE);
    assert!(r.page().name.contains('A'));
    assert_eq!(r.page().elements.len(), 1);
}

fn catalog() -> Project {
    let mut p = Project::default();
    p.pages.clear();
    for (n, list) in [kinds::UI, kinds::SHAPES, kinds::NOTES].into_iter().enumerate() {
        let (mut x, mut y, mut row) = (20.0f32, 30.0f32, 0.0f32);
        p.add_page(99);
        for d in list {
            let mut e = Element::new(p.new_id(), d, 0.0, 0.0);
            (e.w, e.h) = (e.w.min(420.0), e.h.min(200.0));
            let b = e.bounds();
            let (w, h) = (b.2 - b.0, b.3 - b.1);
            if x + w > 1580.0 {
                (x, y, row) = (20.0, y + row + 24.0, 0.0);
            }
            e.x += x - b.0;
            e.y += y - b.1;
            if n > 0 {
                e.name = "名前".into();
            }
            x += w + 20.0;
            row = row.max(h);
            p.pages[n].elements.push(e);
        }
        (p.pages[n].w, p.pages[n].h) = (1600.0, y + row + 30.0);
        if n == 1 {
            p.pages[n].bg = [170, 180, 190];
        }
    }
    p
}

#[test]
fn wbb_round_trip_and_bad_files() {
    let p = catalog();
    let bytes = p.to_bytes().unwrap();
    assert_eq!(&bytes[..4], b"WBB\0");
    assert_eq!(Project::from_bytes(&bytes).unwrap(), p);
    assert!(Project::from_bytes(b"").is_err());
    assert!(Project::from_bytes(b"hello world").is_err());
    assert!(Project::from_bytes(&bytes[..bytes.len() / 2]).is_err());
}

#[test]
fn exports_every_kind() {
    let p = catalog();
    let dir = std::path::Path::new("target/export-test");
    std::fs::create_dir_all(dir).unwrap();
    for (i, page) in p.pages.iter().enumerate() {
        std::fs::write(dir.join(format!("{i}.png")), export::png(page, 1.0).unwrap()).unwrap();
    }
    std::fs::write(dir.join("all.pdf"), export::pdf(&p.pages).unwrap()).unwrap();
    std::fs::write(dir.join("all.pptx"), export::pptx(&p.pages).unwrap()).unwrap();
    p.save(&dir.join("all.wbb")).unwrap();
}

#[test]
fn tiny_and_odd_elements_do_not_panic() {
    let mut page = Project::default().pages.remove(0);
    for d in kinds::UI.iter().chain(kinds::SHAPES).chain(kinds::NOTES) {
        for name in ["", "a\n\n\n", "とても長い名前".repeat(20).as_str()] {
            let mut e = Element::new(1, d, 50.0, 50.0);
            (e.w, e.h, e.name) = (4.0, 1.0, name.into());
            page.elements.push(e);
        }
    }
    export::png(&page, 1.0).unwrap();
    export::pdf(std::slice::from_ref(&page)).unwrap();
    export::pptx(&[page]).unwrap();
}

#[test]
fn kind_ids_are_unique() {
    let all: Vec<_> = kinds::UI.iter().chain(kinds::SHAPES).chain(kinds::NOTES).map(|d| d.id).collect();
    let set: std::collections::HashSet<_> = all.iter().collect();
    assert_eq!(set.len(), all.len());
    assert!(text::width("あ", 16.0, text::Face::Regular) > 8.0);
    let _ = pos2(0.0, 0.0);
}
