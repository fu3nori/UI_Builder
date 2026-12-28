#![allow(non_snake_case)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod draw;
mod export;
mod kinds;
mod model;
mod text;
#[cfg(test)]
mod tests;

use eframe::egui;

fn icon() -> egui::IconData {
    let page = model::Page {
        id: 0,
        name: String::new(),
        w: 64.0,
        h: 64.0,
        bg: [37, 99, 235],
        elements: vec![],
    };
    let mut rgba = [page.bg[0], page.bg[1], page.bg[2], 255].repeat(64 * 64);
    let mut fill = |x0: usize, y0: usize, x1: usize, y1: usize, c: [u8; 4]| {
        for y in y0..y1 {
            for x in x0..x1 {
                rgba[(y * 64 + x) * 4..][..4].copy_from_slice(&c);
            }
        }
    };
    fill(8, 10, 56, 54, [255; 4]);
    fill(8, 10, 56, 19, [191, 211, 254, 255]);
    fill(13, 24, 27, 49, [147, 180, 250, 255]);
    fill(32, 24, 51, 36, [214, 219, 228, 255]);
    fill(32, 41, 51, 49, [220, 38, 38, 255]);
    egui::IconData { rgba, width: 64, height: 64 }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([800.0, 480.0])
            .with_icon(icon()),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "UI Builder",
        options,
        Box::new(|cc| {
            app::setup(&cc.egui_ctx);
            let mut app = app::App::default();
            // .wbb をダブルクリックや引数で渡された場合は開く
            if let Some(path) = std::env::args_os().nth(1) {
                app.open_path(path.into());
            }
            Ok(Box::new(app))
        }),
    )
}
