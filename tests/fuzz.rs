//! `fuzz` finds what the recording missed, and `record --pin-clock` makes clock and random
//! numbers recordable. Both build a real napi port, so they need `node` and cargo.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::bridge::{self, Kind};
use rust_anything::harness::{self, DiffOptions, RecordOptions};

const CLI: &str = env!("CARGO_BIN_EXE_rust-anything");

/// A TS repository with one file, bridged with napi into `<repo>/rust/unit`.
fn bridged(name: &str, file: &str, source: &str, port: &str) -> (PathBuf, PathBuf) {
    let repo = std::env::temp_dir().join(format!("rust-anything-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(
        repo.join("package.json"),
        format!(r#"{{ "name": "{name}", "private": true, "type": "module" }}"#),
    )
    .unwrap();
    std::fs::write(repo.join("src").join(file), source).unwrap();
    let dir = repo.join("rust/unit");
    bridge::bridge(&bridge::Options {
        root: &repo,
        unit: &format!("src/{file}"),
        kind: Some(Kind::Napi),
        out: Some(dir.clone()),
        name: None,
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    std::fs::write(dir.join("src/port.rs"), port).unwrap();
    bridge::refresh(&dir).unwrap();
    (repo, dir)
}

fn record(dir: &Path, count: usize) -> harness::RecordOutcome {
    harness::record(&RecordOptions {
        crate_dir: dir,
        count,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap()
}

fn diff(dir: &Path) -> harness::DiffOutcome {
    harness::diff(&DiffOptions {
        crate_dir: dir,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap()
}

fn behavior(dir: &Path) -> bool {
    let gate = rust_anything::gate::gate(dir, &[]).unwrap();
    gate.checks
        .iter()
        .find(|c| c.name == "behavior")
        .unwrap_or_else(|| panic!("no behavior check: {:?}", gate.checks))
        .passed
}

#[test]
fn fuzz_finds_a_mismatch_the_recording_missed_and_keep_makes_gate_fail() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "fuzz",
        "calc.ts",
        "export function sum3(a: number, b: number, c: number): number {\n  return a + b + c\n}\n",
        "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
         if a > 1.0 && b > 1.0 && c > 1.0 {\n        Ok(a + b)\n    } else {\n        \
         Ok(a + b + c)\n    }\n}\n",
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    let recorded = diff(&dir);
    assert_eq!(recorded.failed, 0, "{:?}", recorded.mismatches);
    assert!(behavior(&dir), "the recorded cases all match");
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();

    let fuzz = |extra: &[&str]| {
        let out = Command::new(CLI)
            .args(["fuzz", "--seed", "7", "--cases", "100", "--json"])
            .args(extra)
            .arg(&dir)
            .output()
            .unwrap();
        let report: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
        (out.status.code(), report)
    };
    let (code, found) = fuzz(&[]);
    assert_eq!(code, Some(1), "{found}");
    assert_eq!(found["seed"], 7);
    let failed = found["failed"].as_u64().unwrap();
    assert!(failed > 0, "{found}");
    assert!(
        found["mismatches"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["fn"] == "sum3"),
        "{found}"
    );
    assert_eq!(found["kept"], 0);
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        before,
        "fuzz without --keep leaves the recording as it was"
    );

    let (_, again) = fuzz(&[]);
    assert_eq!(again["failed"], found["failed"], "a seed replays");

    let (code, kept) = fuzz(&["--keep"]);
    assert_eq!(code, Some(1));
    assert_eq!(kept["kept"].as_u64().unwrap(), failed, "{kept}");
    let after = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(after.starts_with(&before));
    assert_eq!(
        after.lines().count(),
        before.lines().count() + usize::try_from(failed).unwrap()
    );
    assert!(!behavior(&dir), "gate checks the kept cases");

    // Each gate appended its result to the repository's audit log.
    let log = rust_anything::audit::read(&repo).unwrap();
    let gates: Vec<_> = log.entries.iter().filter(|e| e.change == "gate").collect();
    assert_eq!(gates.len(), 2, "{:?}", log.entries);
    assert!(
        gates
            .iter()
            .all(|e| e.crate_dir.as_deref() == Some("rust/unit"))
    );
    let cases = |e: &rust_anything::audit::Entry| e.cases.map(|c| (c.matched, c.total));
    let (matched, total) = cases(gates[0]).unwrap();
    assert_eq!(matched, total, "{:?}", gates[0]);
    let (matched, total) = cases(gates[1]).unwrap();
    assert_eq!(
        total - matched,
        usize::try_from(failed).unwrap(),
        "{:?}",
        gates[1]
    );
    let result = gates[1].gate.as_ref().unwrap();
    assert!(!result.passed);
    assert!(result.failed.iter().any(|f| f == "behavior"), "{result:?}");
    assert!(result.checks_passed < result.checks);

    // Also check the printed line once without --json.
    std::fs::write(dir.join(harness::CASES), &before).unwrap();
    let raw = Command::new(CLI)
        .args(["fuzz", "--seed", "7", "--cases", "100", "--keep"])
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(raw.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&raw.stdout);
    let case_noun = if failed == 1 { "case" } else { "cases" };
    assert!(
        stdout.contains(&format!("Kept {failed} {case_noun} in ")),
        "{stdout}"
    );

    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_fuzz_run_with_no_fresh_cases_says_so_instead_of_reading_like_a_pass() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "fuzz-nothing-fresh",
        "calc.ts",
        "export function add(a: number, b: number): number {\n  return a + b\n}\n",
        "pub fn add(a: f64, b: f64) -> Result<f64, String> {\n    Ok(a + b)\n}\n",
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    let fuzz = |extra: &[&str]| {
        Command::new(CLI)
            .args(["fuzz", "--seed", "5", "--cases", "3"])
            .args(extra)
            .arg(&dir)
            .output()
            .unwrap()
    };
    // A first run finds fresh cases and saves them (`--keep=all`); the same seed and size again
    // generates the same cases, all of them already recorded, so it has nothing left to try.
    let first = fuzz(&["--keep=all"]);
    let first_out = String::from_utf8_lossy(&first.stdout);
    assert!(first_out.contains("fresh cases match"), "{first_out}");
    let text = fuzz(&[]);
    let stdout = String::from_utf8_lossy(&text.stdout);
    assert_eq!(text.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains("No fresh cases"), "{stdout}");
    assert!(
        stdout.contains("larger --cases or another --seed"),
        "{stdout}"
    );
    assert!(!stdout.contains("0/0"), "{stdout}");
    // The JSON keeps its fields: no new case was generated, and nothing failed.
    let json: serde_json::Value = serde_json::from_slice(&fuzz(&["--json"]).stdout).unwrap();
    assert_eq!(json["cases"], 0, "{json}");
    assert_eq!(json["failed"], 0, "{json}");
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn pinned_clock_and_random_numbers_are_recorded_and_matched_by_a_rust_port() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "pinned",
        "stamp.ts",
        "export function stamp(utc: boolean): string {\n  \
         const id = Math.floor(Math.random() * 1000000)\n  \
         return `${utc}@${Date.now()}/${new Date().getTime()}#${id}`\n}\n\n\
         export function roll(sides: number): number {\n  \
         return Math.floor(Math.random() * sides) + Math.floor(Math.random() * sides)\n}\n",
        "mod pinned;\n\n\
         pub fn stamp(utc: bool) -> Result<String, String> {\n    \
         let id = (pinned::random() * 1_000_000.0).floor();\n    \
         Ok(format!(\"{utc}@{}/{}#{id}\", pinned::now_ms(), pinned::now_ms()))\n}\n\n\
         pub fn roll(sides: f64) -> Result<f64, String> {\n    \
         let first = (pinned::random() * sides).floor();\n    \
         Ok(first + (pinned::random() * sides).floor())\n}\n",
    );
    let helper = rust_anything::pin::set(&dir, true).unwrap();
    assert_eq!(helper, Some(dir.join(rust_anything::pin::HELPER)));
    let first = record(&dir, 20);
    assert_eq!(first.pinned, Some(rust_anything::pin::Pin::default()));
    let cases = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(cases.contains("@1700000000000/1700000000000#"), "{cases}");
    record(&dir, 20);
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        cases,
        "a pinned recording is the same every time"
    );

    harness::build(&dir).unwrap();
    let matched = diff(&dir);
    assert_eq!(matched.failed, 0, "{:?}", matched.mismatches);
    assert!(matched.total > 20);
    let fmt = Command::new("cargo")
        .arg("fmt")
        .current_dir(&dir)
        .status()
        .unwrap();
    assert!(fmt.success());
    let gate = rust_anything::gate::gate(&dir, &[]).unwrap();
    assert!(gate.passed, "{:?}", gate.checks);

    rust_anything::pin::set(&dir, false).unwrap();
    assert!(!dir.join(rust_anything::pin::FILE).exists());
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_negative_or_nan_time_names_the_range_and_the_value() {
    // `--time -1` (with a space) used to be refused by clap as an unexpected argument, and the
    // other spellings got "`--time` takes seconds". The check runs before the crate is read.
    let dir = std::env::temp_dir().join(format!("rust-anything-fuzz-time-{}", std::process::id()));
    let dir_arg = dir.to_str().unwrap();
    for (args, value) in [
        (vec!["fuzz", dir_arg, "--time", "-1"], "-1"),
        (vec!["fuzz", dir_arg, "--time=-1"], "-1"),
        (vec!["fuzz", dir_arg, "--time", "NaN"], "NaN"),
    ] {
        let out = Command::new(CLI).args(&args).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(
            stderr.contains(&format!(
                "`--time` must be 0 or more seconds (0 runs one round), not {value}"
            )),
            "{args:?}: {stderr}"
        );
    }
}

#[test]
fn unsupported_bridge_names_the_language_and_the_bridge_in_words() {
    fn error_for(language: &str, kind: &str) -> String {
        let dir = std::env::temp_dir().join(format!(
            "pin-message-{}-{language}-{kind}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let manifest = serde_json::json!({
            "schema": "1",
            "root": dir,
            "unit": "add",
            "language": language,
            "kind": kind,
            "crate_name": "add-rs",
            "exports": [],
        });
        std::fs::write(
            dir.join(rust_anything::bridge::MANIFEST),
            manifest.to_string(),
        )
        .unwrap();
        let err = rust_anything::pin::set(&dir, true).unwrap_err().to_string();
        let _ = std::fs::remove_dir_all(&dir);
        err
    }

    let wasm = error_for("ts", "wasm");
    assert!(
        wasm.contains("this crate is TypeScript/JavaScript with the wasm-bindgen bridge"),
        "{wasm}"
    );

    let ffi = error_for("go", "ffi");
    assert!(
        ffi.contains("this crate is Go with a JSON dispatcher bridge"),
        "{ffi}"
    );

    let c_abi = error_for("c", "c-abi");
    assert!(
        c_abi.contains("this crate is C with the C ABI bridge"),
        "{c_abi}"
    );
}
