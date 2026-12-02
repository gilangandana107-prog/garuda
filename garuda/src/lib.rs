//! Host Garuda: render pohon UI Wing dengan egui.
//!
//! Lapisan ini sengaja tipis: ia menerjemahkan `wing::Node` menjadi widget egui
//! dan meneruskan aksi tombol kembali ke mesin Wing. Semua logika bahasa ada di
//! crate `wing`, jadi mengubah program `.wing` tidak menyentuh berkas ini.

use eframe::egui;
use wing::{Engine, Node, Value};

/// Status aplikasi Garuda.
pub struct GarudaApp {
    engine: Engine,
    tree: Option<Node>,
    /// Aksi tombol yang menunggu dijalankan sebelum frame berikutnya.
    pending: Vec<Value>,
    error: Option<String>,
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
        GarudaApp { engine, tree, pending: Vec::new(), error }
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

impl eframe::App for GarudaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.pending.is_empty() {
            self.flush_actions();
        }
        egui::CentralPanel::default().show(ctx, |ui| {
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
    }
}
