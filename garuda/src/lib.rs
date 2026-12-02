//! Host Garuda: render pohon UI Wing dengan egui.
//!
//! Lapisan ini sengaja tipis: ia menerjemahkan `wing::Node` menjadi widget egui
//! dan meneruskan aksi tombol kembali ke mesin Wing. Semua logika bahasa ada di
//! crate `wing`, jadi mengubah program `.wing` tidak menyentuh berkas ini.

use eframe::egui;
use std::sync::mpsc::{channel, Receiver};
use wing::{Engine, Node, Value};

/// Status aplikasi Garuda.
pub struct GarudaApp {
    engine: Engine,
    tree: Option<Node>,
    /// Aksi tombol yang menunggu dijalankan sebelum frame berikutnya.
    pending: Vec<Value>,
    error: Option<String>,
    /// Sumber skrip remote untuk disegarkan (jika ada).
    remote_url: Option<String>,
    /// Sumber skrip lokal sebagai cadangan.
    local_src: String,
    /// Penerima hasil pengambilan skrip di latar belakang.
    fetch_rx: Option<Receiver<(String, bool)>>,
    /// Tombol "Segarkan": ambil ulang skrip dari remote.
    refresh: bool,
}

impl GarudaApp {
    /// Bangun host dari sumber skrip `.wing`.
    pub fn from_source(src: &str) -> GarudaApp {
        let mut engine = Engine::new();
        let error = match engine.run(src) {
            Ok(()) => None,
            Err(e) => Some(e.to_string()),
        };
        let tree = if error.is_none() { engine.view().ok() } else { None };
        GarudaApp {
            engine,
            tree,
            pending: Vec::new(),
            error,
            remote_url: None,
            local_src: src.to_string(),
            fetch_rx: None,
            refresh: false,
        }
    }

    /// Bangun host dengan pengambilan skrip remote di latar belakang.
    pub fn with_remote(src: &str, remote_url: String) -> GarudaApp {
        let mut app = GarudaApp::from_source(src);
        app.remote_url = Some(remote_url);
        app.spawn_fetch();
        app
    }

    /// Mulai pengambilan skrip di latar belakang; hasil lewat channel.
    fn spawn_fetch(&mut self) {
        let Some(url) = self.remote_url.clone() else { return };
        let (tx, rx) = channel();
        let fallback = self.local_src.clone();
        std::thread::spawn(move || {
            let fetch = |u: &str| -> Result<String, String> {
                ureq::get(u)
                    .timeout(std::time::Duration::from_secs(15))
                    .call()
                    .map_err(|e| e.to_string())?
                    .into_string()
                    .map_err(|e| e.to_string())
            };
            let _ = tx.send(garuda_core::load_script(&url, fetch, &fallback));
        });
        self.fetch_rx = Some(rx);
    }

    /// Bila hasil fetch sudah tiba, jalankan skrip baru dan bangun ulang UI.
    fn poll_fetch(&mut self) {
        let Some(rx) = &self.fetch_rx else { return };
        let Ok((src, _remote)) = rx.try_recv() else { return };
        self.fetch_rx = None;
        self.local_src = src.clone();
        let mut engine = Engine::new();
        match engine.run(&src) {
            Ok(()) => {
                self.error = None;
                self.tree = engine.view().ok();
                self.engine = engine;
                self.pending.clear();
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    /// Baca skrip dari berkas; kembalikan host dengan pesan galat bila gagal.
    pub fn from_file(path: &str) -> GarudaApp {
        match std::fs::read_to_string(path) {
            Ok(src) => GarudaApp::from_source(&src),
            Err(e) => GarudaApp {
                engine: Engine::new(),
                tree: None,
                pending: Vec::new(),
                error: Some(format!("tak bisa baca {path}: {e}")),
                remote_url: None,
                local_src: String::new(),
                fetch_rx: None,
                refresh: false,
            },
        }
    }

    /// Jalankan aksi yang tertunda lalu segarkan pohon UI.
    fn flush_actions(&mut self) {
        for action in std::mem::take(&mut self.pending) {
            if let Err(e) = self.engine.call_value(&action, &[]) {
                self.error = Some(e.to_string());
            }
        }
        match self.engine.view() {
            Ok(t) => self.tree = Some(t),
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    /// Gambar satu simpul UI secara rekursif; aksi tombol masuk ke `pending`.
    fn draw(&mut self, ui: &mut egui::Ui, node: &Node) {
        match node.kind.as_str() {
            "text" => {
                ui.label(&node.label);
            }
            "button" => {
                if ui.button(&node.label).clicked() {
                    if let Some(a) = &node.action {
                        self.pending.push(a.clone());
                    }
                }
            }
            "column" => {
                ui.vertical(|ui| {
                    for c in &node.children {
                        self.draw(ui, c);
                    }
                });
            }
            "row" => {
                ui.horizontal(|ui| {
                    for c in &node.children {
                        self.draw(ui, c);
                    }
                });
            }
            "spacer" => {
                ui.add_space(8.0);
            }
            other => {
                ui.colored_label(
                    egui::Color32::YELLOW,
                    format!("widget tak dikenal: {other}"),
                );
            }
        }
    }
}

/// Bangun host untuk Android: skrip lokal + pengambilan remote. `OWNER`/`REPO`
/// harus menunjuk repositori tempat `app/main.wing` di-host.
pub fn android_app(local_src: &str) -> GarudaApp {
    const OWNER: &str = "gilangandana107-prog";
    const REPO: &str = "garuda";
    const SCRIPT_PATH: &str = "app/main.wing";
    let url = garuda_core::raw_script_url(OWNER, REPO, SCRIPT_PATH);
    GarudaApp::with_remote(local_src, url)
}

/// Titik masuk Android (dipakai `cargo apk`). Di desktop, `main.rs` di pakai.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    // Skrip lokal sebagai cadangan; idealnya disertakan sebagai aset APK.
    let local = include_str!("../../app/main.wing");
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Garuda",
        options,
        Box::new(|_cc| Ok(Box::new(android_app(local)))),
    );
}

impl eframe::App for GarudaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_fetch();
        if !self.pending.is_empty() {
            self.flush_actions();
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.remote_url.is_some() {
                ui.horizontal(|ui| {
                    if ui.button("Segarkan skrip").clicked() {
                        self.refresh = true;
                    }
                    if self.fetch_rx.is_some() {
                        ui.spinner();
                    }
                });
                ui.separator();
            }
            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::LIGHT_RED, err);
                return;
            }
            let tree = self.tree.clone();
            if let Some(tree) = &tree {
                self.draw(ui, tree);
            } else {
                ui.label("(skrip tanpa view())");
            }
        });
        if self.refresh {
            self.refresh = false;
            self.spawn_fetch();
        }
    }
}
