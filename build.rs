//! exe にアイコンとファイル情報を埋め込む。アイコンは tools/make_icon.ps1 で作る。
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("src/icon.ico")
            .set("ProductName", "UI Builder")
            .set("FileDescription", "UI Builder")
            .set("OriginalFilename", "UI_Builder.exe")
            .compile()
            .expect("アイコンの埋め込みに失敗しました");
    }
}
