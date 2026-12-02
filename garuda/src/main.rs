//! Titik masuk host Garuda (desktop). Di Android, entry point `android_main`
//! disediakan oleh `android-activity` — lihat catatan di `Cargo.toml`.

use garuda::GarudaApp;

fn main() -> eframe::Result<()> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "examples/hello.wing".to_string());
    let app = GarudaApp::from_file(&path);
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Garuda",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
}
