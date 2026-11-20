//! `convert IN OUT.pdf --layout NAME` plots paper-space layouts at their page setup: one layout
//! writes OUT.pdf, several (or `all`) OUT-<layout>.pdf each, as PUBLISH names them.
//!
//! Added in the Otto fork of CADCraft (github.com/philipp-tch/cadcraft): PR #1268 on 0.20.

use std::process::{Command, Output};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cadcraft-cli")).args(args).output().unwrap()
}

#[test]
fn convert_plots_named_layouts_to_pdf() {
    let dir = std::env::temp_dir().join(format!("cadcraft-cli-layout-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = |n: &str| dir.join(n).to_string_lossy().to_string();
    let made = cli(&[
        "run",
        "--sample",
        "--cmd",
        r#"layout.new {"name":"SHEET A"}"#,
        "--cmd",
        r#"layout.new {"name":"SHEET B"}"#,
        "--save",
        &path("in.dxf"),
    ]);
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));

    // One layout: OUT.pdf itself.
    let one = cli(&["convert", &path("in.dxf"), &path("one.pdf"), "--layout", "SHEET A"]);
    assert!(one.status.success(), "{}", String::from_utf8_lossy(&one.stderr));
    assert!(std::fs::read(path("one.pdf")).unwrap().starts_with(b"%PDF"));

    // Several: OUT-<layout>.pdf each.
    assert!(cli(&["convert", &path("in.dxf"), &path("two.pdf"), "--layout", "SHEET A", "--layout", "SHEET B"]).status.success());
    for n in ["two-SHEET A.pdf", "two-SHEET B.pdf"] {
        assert!(std::fs::read(path(n)).unwrap().starts_with(b"%PDF"), "{n}");
    }

    // `all`: Model (it has objects) and every layout.
    assert!(cli(&["convert", &path("in.dxf"), &path("all.pdf"), "--layout", "all"]).status.success());
    for n in ["all-Model.pdf", "all-SHEET A.pdf", "all-SHEET B.pdf"] {
        assert!(dir.join(n).exists(), "{n}");
    }

    // Misuse is an error and writes nothing.
    let err = |v: &[&str]| {
        let o = cli(v);
        assert!(!o.status.success(), "{v:?} succeeded");
        String::from_utf8_lossy(&o.stderr).to_string()
    };
    assert!(err(&["convert", &path("in.dxf"), &path("x.png"), "--layout", "SHEET A"]).contains("PDF"));
    assert!(err(&["convert", &path("in.dxf"), &path("x.pdf"), "--layout", "SHEET A", "--view", "extents"]).contains("--view"));
    assert!(err(&["convert", &path("in.dxf"), &path("x.pdf"), "--layout", "all", "--layout", "SHEET A"]).contains("all"));
    err(&["convert", &path("in.dxf"), &path("x.pdf"), "--layout"]);
    err(&["convert", &path("in.dxf"), &path("x.pdf"), "--layout", "NOPE"]);
    assert!(!dir.join("x.pdf").exists() && !dir.join("x.png").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
