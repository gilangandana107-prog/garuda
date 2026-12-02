# Garuda

Mesin aplikasi Android berbasis **Rust**, dengan bahasa skrip sendiri: **Wing**.

- **Garuda** — host Android (Rust + egui). Dipasang sekali.
- **Wing** — bahasa skrip kecil. Berkas `.wing` dijalankan interpreter, bukan
  dikompilasi. Ubah `.wing` → push → app mengambil versi baru → UI berubah,
  tanpa build ulang, tanpa install ulang.

## Bagian

| Bagian | Lokasi | Peran |
|---|---|---|
| Mesin Wing | `src/` | lexer, parser, interpreter, built-in UI |
| Contoh | `examples/hello.wing` | program contoh |
| Uji | `tests/interp.rs` | uji perilaku mesin |
| CI | `.github/workflows/ci.yml` | uji + build `.so` Android |

## Bahasa Wing (ringkas)

```
let counter = 0;

fn view() {
    return column([
        text("Pencacah: " + str(counter)),
        button("Tambah", fn() { counter = counter + 1; }),
    ]);
}
```

- Nilai: `null`, `true`/`false`, angka, string, list, fungsi, UI.
- Kontrol: `if`/`else`, `while`, `for x in list`, `break`, `continue`, `return`.
- Fungsi: `fn nama(a, b) { ... }`, juga fungsi anonim `fn() { ... }` untuk aksi.
- Komentar: `// ...`
- Built-in: `print`, `str`, `num`, `len`, `text`, `button`, `column`, `row`, `spacer`.

## Menjalankan mesin (lokal)

```
cargo test
cargo run -- run examples/hello.wing
```

## Build

Seluruh build (uji, `.so` Android, APK) berjalan di **GitHub Actions** — PC
pengguna tidak perlu NDK/Rust. Lihat `.github/workflows/ci.yml`.

## Status

v0 — mesin inti jalan & teruji. Belum termasuk: pelacakan baris pada kesalahan
runtime, akses field/objek, dan host Android (menyusul).
