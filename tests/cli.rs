//! End-to-end tests of the binary.

use std::path::PathBuf;
use std::process::{Command, Output};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bra-ket-grid"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

fn workdir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn run_prints_summary() {
    let out = cli(&["run", "circuits/bell.qc"]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("noise: none") && text.contains("cx 0 1"));
}

#[test]
fn run_writes_all_exports() {
    let dir = workdir("run");
    let path = |name: &str| dir.join(name).display().to_string();
    let out = cli(&[
        "run",
        "circuits/bell.qc",
        "--noise",
        "depolarizing:0.05",
        "--json",
        &path("r.json"),
        "--csv",
        &path("r.csv"),
        "--svg",
        &path("charts"),
    ]);
    assert!(out.status.success());
    for name in [
        "r.json",
        "r.csv",
        "charts/probabilities.svg",
        "charts/metrics.svg",
    ] {
        assert!(dir.join(name).metadata().unwrap().len() > 0, "{name}");
    }
}

#[test]
fn sweep_writes_exports() {
    let dir = workdir("sweep");
    let csv = dir.join("s.csv").display().to_string();
    let svg = dir.join("s.svg").display().to_string();
    let out = cli(&[
        "sweep",
        "circuits/bell.qc",
        "--points",
        "3",
        "--csv",
        &csv,
        "--svg",
        &svg,
    ]);
    assert!(out.status.success());
    assert_eq!(std::fs::read_to_string(csv).unwrap().lines().count(), 16);
    assert!(std::fs::read_to_string(svg).unwrap().starts_with("<svg"));
}

#[test]
fn errors_have_the_documented_exit_codes() {
    let code = |args: &[&str]| cli(args).status.code();
    assert_eq!(code(&[]), Some(2));
    assert_eq!(code(&["fly"]), Some(2));
    assert_eq!(code(&["run", "circuits/bell.qc", "--bogus", "1"]), Some(2));
    assert_eq!(code(&["run", "circuits/bell.qc", "--shots", "x"]), Some(2));
    assert_eq!(code(&["run", "missing.qc"]), Some(1));
    assert_eq!(
        code(&["run", "circuits/bell.qc", "--noise", "bit_flip:7"]),
        Some(2)
    );
    assert_eq!(code(&["help"]), Some(0));
}

#[test]
fn every_sample_circuit_runs() {
    let circuits = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("circuits");
    for entry in std::fs::read_dir(circuits).unwrap() {
        let path = entry.unwrap().path().display().to_string();
        assert!(cli(&["run", &path]).status.success(), "{path}");
    }
}
