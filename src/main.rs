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
    eframe::icon_data::from_png_bytes(include_bytes!("icon_256.png")).expect("アイコン画像")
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
