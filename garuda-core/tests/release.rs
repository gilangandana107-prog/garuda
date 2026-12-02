//! Uji logika host Garuda.

use garuda_core::{is_newer, load_script, parse_latest_release, raw_script_url};

#[test]
fn url_skrip_benar() {
    let u = raw_script_url("gilangandana107-prog", "garuda", "app/main.wing");
    assert_eq!(
        u,
        "https://raw.githubusercontent.com/gilangandana107-prog/garuda/main/app/main.wing"
    );
}

#[test]
fn urai_rilis_dengan_apk() {
    let json = r#"{
        "tag_name": "v0.2.0",
        "body": "catatan",
        "assets": [
            {"name": "notes.txt", "browser_download_url": "https://x/notes.txt"},
            {"name": "garuda-v0.2.0.apk", "browser_download_url": "https://x/app.apk"}
        ]
    }"#;
    let r = parse_latest_release(json).unwrap();
    assert_eq!(r.tag, "v0.2.0");
    assert_eq!(r.apk_url.as_deref(), Some("https://x/app.apk"));
    assert_eq!(r.notes, "catatan");
}

#[test]
fn urai_rilis_tanpa_apk() {
    let json = r#"{"tag_name":"v0.1.0","assets":[]}"#;
    let r = parse_latest_release(json).unwrap();
    assert_eq!(r.apk_url, None);
}

#[test]
fn json_rusak_menghasilkan_none() {
    assert!(parse_latest_release("bukan json").is_none());
    assert!(parse_latest_release("{}").is_none());
}

#[test]
fn banding_versi() {
    assert!(is_newer("v0.2.0", "0.1.0"));
    assert!(is_newer("1.0.0", "v0.9.9"));
    assert!(is_newer("1.0.1", "1.0"));
    assert!(!is_newer("0.1.0", "v0.1.0"));
    assert!(!is_newer("0.1.0", "0.2.0"));
}

#[test]
fn skrip_remote_dipakai_bila_berhasil() {
    let (src, remote) = load_script("http://x/a.wing", |_| Ok("text(\"dari web\")".into()), "lokal");
    assert_eq!(src, "text(\"dari web\")");
    assert!(remote);
}

#[test]
fn kembali_ke_lokal_bila_fetch_gagal() {
    let (src, remote) = load_script("http://x/a.wing", |_| Err("offline".into()), "lokal");
    assert_eq!(src, "lokal");
    assert!(!remote);
}

#[test]
fn sumber_kosong_dianggap_gagal() {
    let (src, remote) = load_script("http://x/a.wing", |_| Ok("   ".into()), "lokal");
    assert_eq!(src, "lokal");
    assert!(!remote);
}
