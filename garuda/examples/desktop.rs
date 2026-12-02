//! Titik masuk host Garuda (desktop): `cargo run -p garuda --example desktop`.
//! Di Android, entry point `android_main` ada di `src/lib.rs`.
//!
//! Catatan: `OWNER`/`REPO`/`SCRIPT_PATH` sengaja diduplikasi dari `android_app`
//! agar contoh ini tetap ringkas.

use garuda::GarudaApp;

const OWNER: &str = "gilangandana107-prog";
const REPO: &str = "garuda";
const SCRIPT_PATH: &str = "app/main.wing";

fn main() -> eframe::Result<()> {
    // Skrip lokal sebagai cadangan bila jaringan gagal.
    let local = std::fs::read_to_string("app/main.wing").unwrap_or_else(|_| {
        "fn view() { return text(\"Garuda (skrip lokal tak ada)\"); }".to_string()
    });
    let url = garuda_core::raw_script_url(OWNER, REPO, SCRIPT_PATH);
    let app = GarudaApp::with_remote(&local, url);
    let options = eframe::NativeOptions::default();
    eframe::run_native("Garuda", options, Box::new(|_cc| Ok(Box::new(app))))
}

