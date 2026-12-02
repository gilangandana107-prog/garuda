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
| Logika host | `garuda-core/` | sumber skrip + pemeriksa pembaruan (bebas-GUI, teruji) |
| Host desktop | `garuda/` | runtime Wing + render egui |
| Skrip app | `app/main.wing` | program yang diubah tanpa build ulang |
| Contoh | `examples/hello.wing` | program contoh |
| Uji | `tests/interp.rs`, `garuda-core/tests/` | uji perilaku mesin & host |
| CI | `.github/workflows/ci.yml` | uji (Linux+Windows) + build `.so` Android |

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

## Alur

```
ubah app/main.wing  ->  git push  ->  app ambil skrip  ->  UI berubah
```

Tidak ada build, tidak ada pemasangan ulang. Perubahan **kode program** = skrip;
perubahan **mesin/host** (jarang) = build APK baru lewat tag rilis.

## Menjalankan mesin (lokal)

```
cargo test
cargo run -- run examples/hello.wing
```

## Build & rilis

Seluruh build berjalan di **GitHub Actions** — PC pengguna tidak perlu NDK/Rust.

- Setiap push ke `main`: uji mesin (Linux+Windows), uji host, bangun `.so` +
  APK (artefak).
- Push tag `v*` (mis. `git tag v0.1.0 && git push --tags`): APK dilampirkan ke
  GitHub Release.

## Status

v0 — mesin Wing, host egui (desktop + Android), dan pengambilan skrip dari
GitHub sudah jalan & teruji. Belum termasuk: pelacakan baris pada kesalahan
runtime, pembaruan APK otomatis di perangkat (logika pemeriksa versi sudah ada
di `garuda-core`), dan keystore rilis tetap untuk OTA sebenarnya.

