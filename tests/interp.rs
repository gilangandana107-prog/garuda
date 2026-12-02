//! Uji integrasi mesin Wing: jalankan program, periksa keluaran & pohon UI.
//! Jalankan dengan `cargo test`.

use wing::{Engine, Node};

fn node(kind: &str, label: &str, children: Vec<Node>) -> Node {
    Node::new(kind).label(label).children(children)
}

#[test]
fn aritmetika_menghasilkan_nilai_benar() {
    let mut e = Engine::new();
    e.run("let a = 2 + 3 * 4; print(a);").unwrap();
    assert_eq!(e.take_output(), vec!["14"]);
}

#[test]
fn concat_string_dan_angka() {
    let mut e = Engine::new();
    e.run(r#"let nama = "Garuda"; print("hai " + nama + " v" + str(1));"#).unwrap();
    assert_eq!(e.take_output(), vec!["hai Garuda v1"]);
}

#[test]
fn fungsi_loop_dan_kondisi() {
    let mut e = Engine::new();
    let src = r#"
        fn fib(n) {
            let a = 0;
            let b = 1;
            for i in [1, 2, 3, 4, 5, 6, 7] {
                let t = a + b;
                a = b;
                b = t;
            }
            return a;
        }
        print(fib(7));
    "#;
    e.run(src).unwrap();
    assert_eq!(e.take_output(), vec!["13"]);
}

#[test]
fn view_menghasilkan_pohon_ui() {
    let mut e = Engine::new();
    let src = r#"
        let yang = 42;
        fn view() {
            return column([
                text("Halo"),
                button("Tap", fn() { print("tap"); }),
            ]);
        }
    "#;
    e.run(src).unwrap();
    let got = e.view().unwrap();
    let want = node(
        "column",
        "",
        vec![node("text", "Halo", vec![]), node("button", "Tap", vec![])],
    );
    assert_eq!(got, want);
}

#[test]
fn aksi_tombol_dipanggil() {
    let mut e = Engine::new();
    let src = r#"
        let hits = 0;
        fn view() {
            return button("+", fn() { hits = hits + 1; });
        }
    "#;
    e.run(src).unwrap();
    let ui = e.view().unwrap();
    let action = ui.action.clone().expect("tombol tanpa action");
    e.call_value(&action, &[]).unwrap();
    e.call_value(&action, &[]).unwrap();
    assert_eq!(e.get("hits").to_string(), "2");
}

#[test]
fn loop_tak_berujung_dihentikan() {
    let mut e = Engine::new();
    e.set_max_steps(1000);
    let err = e.run("while true { }").unwrap_err();
    assert!(err.msg.contains("batas langkah"), "pesan tak terduga: {}", err.msg);
}

#[test]
fn pembagian_nol_ditolak() {
    let mut e = Engine::new();
    let err = e.run("print(1 / 0);").unwrap_err();
    assert!(err.msg.contains("nol"), "pesan tak terduga: {}", err.msg);
}

#[test]
fn nama_tak_dikenal_menghasilkan_error() {
    let mut e = Engine::new();
    let err = e.run("print(tidak_ada);").unwrap_err();
    assert!(err.msg.contains("tak dikenal"), "pesan tak terduga: {}", err.msg);
}

#[test]
fn error_parse_menyertakan_baris() {
    let mut e = Engine::new();
    let err = e.run("let x = ;").unwrap_err();
    assert!(err.line > 0, "baris tidak dilaporkan: {:?}", err);
}
