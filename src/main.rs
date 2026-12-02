//! CLI Wing: jalankan berkas `.wing` tanpa Android.
//!
//! `wing run <berkas>` — jalankan program, cetak keluaran `print()` dan pohon UI
//! dari `view()`. Ini jalur uji cepat untuk skrip Garuda.

use std::process::ExitCode;
use wing::{Engine, Node};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 || args[1] != "run" {
        eprintln!("pakai: wing run <berkas.wing>");
        return ExitCode::from(2);
    }
    let path = &args[2];
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("tak bisa baca {path}: {e}");
            return ExitCode::from(1);
        }
    };

    let mut engine = Engine::new();
    if let Err(e) = engine.run(&src) {
        eprintln!("error: {e}");
        return ExitCode::from(1);
    }
    for line in engine.take_output() {
        println!("{line}");
    }
    match engine.view() {
        Ok(node) => {
            print_tree(&node, 0);
            ExitCode::SUCCESS
        }
        Err(e) => {
            // `view()` opsional untuk skrip non-UI.
            eprintln!("(tanpa view: {e})");
            ExitCode::SUCCESS
        }
    }
}

fn print_tree(node: &Node, depth: usize) {
    let pad = "  ".repeat(depth);
    if node.label.is_empty() {
        println!("{pad}{}", node.kind);
    } else {
        println!("{pad}{} \"{}\"", node.kind, node.label);
    }
    for child in &node.children {
        print_tree(child, depth + 1);
    }
}
