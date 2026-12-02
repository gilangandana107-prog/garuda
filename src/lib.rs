//! Wing — bahasa skrip kecil untuk Garuda.
//!
//! Alur: `Engine::run` mengurai + mengeksekusi program, lalu `Engine::view`
//! memanggil fungsi `view()` milik program dan mengembalikan pohon UI (`Node`)
//! yang dirender host. Mengubah berkas `.wing` cukup dijalankan ulang — tanpa
//! kompilasi ulang host.

mod ast;
mod builtins;
mod interp;
mod lexer;
mod parser;
mod value;

pub use value::{Node, Value};

/// Kesalahan Wing. `line` = 1-based; `0` bila tak diketahui (kesalahan runtime
/// belum melacak baris — lihat catatan di `interp.rs`).
#[derive(Debug, Clone)]
pub struct WingError {
    pub msg: String,
    pub line: usize,
}

impl WingError {
    pub fn new(msg: impl Into<String>, line: usize) -> Self {
        WingError { msg: msg.into(), line }
    }
}

impl std::fmt::Display for WingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.line == 0 {
            write!(f, "{}", self.msg)
        } else {
            write!(f, "baris {}: {}", self.line, self.msg)
        }
    }
}

impl std::error::Error for WingError {}

/// Mesin yang menjalankan satu program Wing.
pub struct Engine {
    interp: interp::Interp,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Engine { interp: interp::Interp::new() }
    }

    /// Batas jumlah langkah evaluasi; melindungi host dari loop tak berujung.
    pub fn set_max_steps(&mut self, n: u64) {
        self.interp.max_steps = n;
    }

    /// Urai dan jalankan program (semua pernyataan tingkat-atas).
    pub fn run(&mut self, src: &str) -> Result<(), WingError> {
        let toks = lexer::lex(src)?;
        let mut parser = parser::Parser::new(toks);
        let program = parser.parse_program()?;
        self.interp.run(&program)
    }

    /// Baca nilai variabel global. `Ok(Null)` bila tak ada.
    pub fn get(&self, name: &str) -> Value {
        self.interp.globals.borrow().get(name).unwrap_or(Value::Null)
    }

    /// Panggil fungsi global `name` dengan argumen `args`.
    pub fn call(&mut self, name: &str, args: &[Value]) -> Result<Value, WingError> {
        let f = self
            .interp
            .globals
            .borrow()
            .get(name)
            .ok_or_else(|| WingError::new(format!("fungsi tak ditemukan: {name}"), 0))?;
        self.interp.call_value(&f, args)
    }

    /// Panggil nilai fungsi apa pun (mis. aksi tombol dari UI).
    pub fn call_value(&mut self, f: &Value, args: &[Value]) -> Result<Value, WingError> {
        self.interp.call_value(f, args)
    }

    /// Ambil pohon UI dari `view()`.
    pub fn view(&mut self) -> Result<Node, WingError> {
        match self.call("view", &[])? {
            Value::Node(n) => Ok((*n).clone()),
            other => Err(WingError::new(
                format!("view() harus mengembalikan UI, dapat {}", other.type_name()),
                0,
            )),
        }
    }

    /// Ambil dan kosongkan keluaran `print()`.
    pub fn take_output(&mut self) -> Vec<String> {
        std::mem::take(&mut self.interp.out)
    }
}
