//! Logika host Garuda yang bebas-perangkat: dari mana skrip `.wing` diambil dan
//! kapan menawarkan pembaruan APK.
//!
//! Dipisah dari crate `garuda` (egui) supaya bisa diuji di mesin tanpa GUI/NDK.

use serde::Deserialize;

/// Rilis terbaru GitHub yang relevan untuk pembaruan.
#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub tag: String,
    pub apk_url: Option<String>,
    pub notes: String,
}

/// Bentuk minimum respons `GET /repos/{owner}/{repo}/releases/latest`.
#[derive(Debug, Deserialize)]
struct RawRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    assets: Vec<RawAsset>,
}

#[derive(Debug, Deserialize)]
struct RawAsset {
    #[serde(default)]
    name: String,
    #[serde(default)]
    browser_download_url: String,
}

/// Alamat mentah sebuah berkas di repositori publik (branch `main`).
pub fn raw_script_url(owner: &str, repo: &str, path: &str) -> String {
    format!("https://raw.githubusercontent.com/{owner}/{repo}/main/{path}")
}

/// Urai rilis-terbaru GitHub. `None` bila JSON tak sesuai.
pub fn parse_latest_release(json: &str) -> Option<Release> {
    let raw: RawRelease = serde_json::from_str(json).ok()?;
    if raw.tag_name.is_empty() {
        return None;
    }
    let apk = raw
        .assets
        .iter()
        .find(|a| a.name.ends_with(".apk"))
        .map(|a| a.browser_download_url.clone());
    Some(Release { tag: raw.tag_name, apk_url: apk, notes: raw.body })
}

/// Apakah `remote` lebih baru dari `local`? Membandingkan pangsa numerik
/// dipisah titik; awalan 'v' diabaikan. Dipakai untuk menawarkan pembaruan.
pub fn is_newer(remote: &str, local: &str) -> bool {
    let r = parts(remote);
    let l = parts(local);
    for i in 0..r.len().max(l.len()) {
        let a = r.get(i).copied().unwrap_or(0);
        let b = l.get(i).copied().unwrap_or(0);
        if a != b {
            return a > b;
        }
    }
    false
}

fn parts(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches('v')
        .split(['.', '-', '+'])
        .map(|s| s.parse::<u64>().unwrap_or(0))
        .collect()
}

/// Ambil sumber skrip: coba `url` lewat `fetch`; bila gagal, pakai `fallback`
/// (skrip lokal yang menyertai APK). Mengembalikan `(sumber, dari_remote)`.
///
/// `fetch` disuntikkan sebagai closure agar logika ini bisa diuji tanpa jaringan.
pub fn load_script(
    url: &str,
    fetch: impl FnOnce(&str) -> Result<String, String>,
    fallback: &str,
) -> (String, bool) {
    match fetch(url) {
        Ok(src) if !src.trim().is_empty() => (src, true),
        _ => (fallback.to_string(), false),
    }
}
