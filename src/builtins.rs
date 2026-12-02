//! Built-in Wing. Dipanggil dari `Interp::call_builtin`.

use crate::value::{Env, Value};

/// Nama-nama built-in yang didaftarkan ke lingkungan global.
pub const NAMES: &[&str] = &[
    "print", "str", "num", "len", "text", "button", "column", "row", "spacer",
];

/// Daftarkan semua built-in sebagai nilai `Builtin` di `env`.
pub fn register(env: &mut Env) {
    for n in NAMES {
        env.define(n, Value::Builtin((*n).to_string()));
    }
}
