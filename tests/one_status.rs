//! `map`, `next`, `confidence` and `report` say the same about one port: what the audit log holds
//! is never a check made here, a suggested command changes the answer it is given for, and the
//! committed page has no claim from another version of the port.

mod common;

use std::path::{Path, PathBuf};

use rust_anything::bridge::{self, Kind, Manifest};
use rust_anything::{recording, state};
use serde_json::{Value, json};

fn run_in(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let out = common::cli().current_dir(cwd).args(args).output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn json_of(cwd: &Path, args: &[&str]) -> Value {
    let (code, out, err) = run_in(cwd, args);
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{args:?} ({code}): {e}\n{out}\n{err}"))
}

fn follow(cwd: &Path, argv: &Value) -> (i32, String, String) {
    let argv: Vec<&str> = argv
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_str().unwrap())
        .collect();
    assert_eq!(argv[0], "rust-anything");
    run_in(cwd, &argv[1..])
}

fn repo(name: &str, files: &[(&str, &str)]) -> (common::Scratch, PathBuf) {
    let scratch = common::Scratch::unique(&format!("rust-anything-one-{name}"));
    let root = scratch.canonicalize().unwrap();
    std::fs::write(
        root.join("package.json"),
        format!(r#"{{ "name": "{name}", "private": true, "type": "module" }}"#),
    )
    .unwrap();
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    (scratch, root)
}

fn bridged(root: &Path, unit: &str, name: &str) -> PathBuf {
    let dir = root.join("rust").join(name);
    bridge::bridge(&bridge::Options {
        root,
        unit,
        kind: Some(Kind::Napi),
        out: Some(dir.clone()),
        name: Some(name.to_string()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    dir
}

fn recorded_by_hand(dir: &Path, cases: &str) {
    std::fs::write(dir.join("cases.jsonl"), cases).unwrap();
    recording::save_fingerprint(dir, &Manifest::load(dir).unwrap(), None).unwrap();
}

fn log(root: &Path, entries: &[Value]) {
    let text: String = entries.iter().map(|e| format!("{e}\n")).collect();
    std::fs::write(root.join("rust/audit.jsonl"), text).unwrap();
}

fn gate_entry(time: &str, crate_dir: &str, port: &str, passed: bool, failed: &[&str]) -> Value {
    json!({
        "time": time, "command": "gate", "change": "gate", "unit": "src/a.ts",
        "crate_dir": crate_dir, "cases": { "matched": 1, "total": 1 },
        "gate": { "passed": passed, "checks_passed": 20, "checks": 20, "failed": failed },
        "version": "6.3.0", "port": port,
    })
}

const ADD: &str = "export function add(a: number, b: number): number { return a + b }\n";
const ADD_CASE: &str = "{\"fn\":\"add\",\"args\":[1,2],\"ok\":3}\n";

fn port_of(root: &Path) -> Value {
    json_of(root, &["map", ".", "--json"])["ports"][0].clone()
}

fn map_text(root: &Path) -> String {
    let (code, text, err) = run_in(root, &["map", ".", "--check"]);
    assert_eq!(code, 0, "{text}\n{err}");
    text
}

#[test]
fn a_fresh_clone_shows_the_logged_gate_and_never_as_checked_here() {
    let (_scratch, root) = repo("clone", &[("src/a.ts", ADD)]);
    let dir = bridged(&root, "src/a.ts", "a-rs");
    recorded_by_hand(&dir, ADD_CASE);
    let now = state::port_version(&dir);
    let pass = |time: &str, port: &str| gate_entry(time, "rust/a-rs", port, true, &[]);
    assert!(port_of(&root).get("logged_gate").is_none());

    log(&root, &[pass("2026-12-18T10:00:00Z", &now)]);
    let port = port_of(&root);
    assert!(port.get("last_gate").is_none(), "{port}");
    assert_eq!(port["logged_gate"]["passed"], true, "{port}");
    assert_eq!(port["logged_gate"]["source"], "rust/audit.jsonl", "{port}");
    let text = map_text(&root);
    assert!(text.contains("| Gate passed | 0 of 1 port |"), "{text}");
    for said in [
        "gate passed in the log",
        "passed on 2026-12-18 in the log, not checked on this machine",
        "`rust-anything gate rust/a-rs`",
    ] {
        assert!(text.contains(said), "{said}\n{text}");
    }
    let seen = json_of(&root, &["confidence", "rust/a-rs", "--json"]);
    assert_eq!(seen["gate"]["status"], "absent", "{seen}");
    assert_eq!(seen["logged_gate"], port["logged_gate"], "{seen}");
    assert_ne!(seen["assessment"], "checked", "{seen}");
    let (_, text, _) = run_in(&root, &["confidence", "rust/a-rs"]);
    assert!(
        text.contains(
            "The audit log says the gate passed on 2026-12-18 for this version of the port. That was not checked on this machine."
        ),
        "{text}"
    );
    let next = json_of(&root, &["next", "rust/a-rs", "--json"]);
    assert!(
        next["reason"].as_str().unwrap().contains("audit log"),
        "{next}"
    );

    log(
        &root,
        &[
            pass("2026-12-18T10:00:00Z", &now),
            gate_entry(
                "2026-12-19T10:00:00Z",
                "rust/a-rs",
                &now,
                false,
                &["held-out"],
            ),
        ],
    );
    let text = map_text(&root);
    assert!(text.contains("gate failed in the log"), "{text}");
    assert!(!text.contains("gate passed in the log"), "{text}");
    assert!(text.contains("failed on 2026-12-19 in the log"), "{text}");

    log(
        &root,
        &[gate_entry(
            "2026-12-19T10:00:00Z",
            "rust/a-rs",
            &now,
            true,
            &["behavior"],
        )],
    );
    assert_eq!(port_of(&root)["logged_gate"]["passed"], false);
    log(
        &root,
        &[gate_entry(
            "2026-12-19T10:00:00Z",
            "rust/b-rs",
            &now,
            true,
            &[],
        )],
    );
    assert!(port_of(&root).get("logged_gate").is_none());

    log(&root, &[pass("2026-12-18T10:00:00Z", &now)]);
    let source = dir.join("src/port.rs");
    let text = std::fs::read_to_string(&source).unwrap();
    std::fs::write(&source, format!("{text}\n// changed\n")).unwrap();
    let text = map_text(&root);
    assert!(!text.contains("gate passed in the log"), "{text}");
    assert!(
        text.contains("passed on 2026-12-18 in the log (previous port)"),
        "{text}"
    );
    let (_, text, _) = run_in(&root, &["confidence", "rust/a-rs"]);
    assert!(
        text.contains("for an earlier version of the port"),
        "{text}"
    );

    log(
        &root,
        &[pass("x | [a](b) | y and more", &state::port_version(&dir))],
    );
    let text = map_text(&root);
    assert!(!text.contains("[a](b)"), "{text}");
    assert!(
        text.contains("passed on an unknown date in the log"),
        "{text}"
    );
}

fn node_runs_types() -> bool {
    common::have_with(
        "node",
        &[
            "-e",
            "process.exit(Number(process.versions.node.split('.')[0]) >= 23 ? 0 : 1)",
        ],
        "Node with TypeScript support is needed",
    )
}

fn save_passed_gate(root: &Path, dir: &Path) {
    let (code, out, err) = run_in(root, &["diff", "rust/a-rs", "--json"]);
    assert_eq!(code, 0, "{out}\n{err}");
    let receipt: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(state::LAST_DIFF)).unwrap())
            .unwrap();
    let checks: Vec<Value> = ["build", "recording", "behavior", "api"]
        .iter()
        .map(|name| json!({ "name": name, "passed": true }))
        .collect();
    state::save(
        dir,
        state::LAST_GATE,
        &json!({
            "schema": state::schema("gate"), "port": receipt["port"], "at": receipt["at"],
            "replay_id": receipt["replay_id"], "verifier_id": receipt["verifier_id"],
            "passed": true, "failed": [], "behavior": { "matched": 1, "total": 1 },
            "checks": checks,
        }),
    );
}

#[test]
fn map_confidence_and_next_agree_on_a_saved_gate() {
    if !node_runs_types() {
        return;
    }
    let (_scratch, root) = repo("agree", &[("src/a.ts", ADD)]);
    let dir = bridged(&root, "src/a.ts", "a-rs");
    recorded_by_hand(&dir, ADD_CASE);
    std::fs::write(
        dir.join("src/port.rs"),
        "pub fn add(a: f64, b: f64) -> Result<f64, String> { Ok(a + b) }\n",
    )
    .unwrap();
    std::fs::write(dir.join("index.cjs"), "exports.add = (a, b) => a + b\n").unwrap();
    common::mark_built(&dir);
    save_passed_gate(&root, &dir);
    let status =
        || json_of(&root, &["confidence", "rust/a-rs", "--json"])["gate"]["status"].clone();
    assert_eq!(status(), "current");
    assert_eq!(port_of(&root)["last_gate_status"], "current");
    assert!(map_text(&root).contains("| Gate passed | 1 of 1 port |"));
    let next = json_of(&root, &["next", ".", "--json"]);
    assert_eq!(next["code"], "analyze", "{next}");

    let lib = Manifest::load(&dir).unwrap().lib_name();
    std::fs::write(dir.join(format!("{lib}.node")), "another build").unwrap();
    assert_eq!(status(), "stale");
    let port = port_of(&root);
    assert_eq!(port["last_gate_status"], "stale", "{port}");
    assert_eq!(port["last_gate"]["passed"], true, "{port}");
    let text = map_text(&root);
    assert!(text.contains("| Gate passed | 0 of 1 port |"), "{text}");
    assert!(text.contains("passed (not current)"), "{text}");
    assert!(!text.contains("rust-anything enable"), "{text}");
    let next = json_of(&root, &["next", ".", "--json"]);
    assert_eq!(next["code"], "build", "{next}");
    assert_eq!(next["crate"], "rust/a-rs", "{next}");

    let path = dir.join(bridge::MANIFEST);
    let mut manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    manifest["legacy_recording"] = true.into();
    std::fs::write(&path, manifest.to_string()).unwrap();
    std::fs::write(dir.join(recording::RECORDED_FROM), "{}").unwrap();
    common::mark_built(&dir);
    save_passed_gate(&root, &dir);
    let seen = json_of(&root, &["confidence", "rust/a-rs", "--json"]);
    assert_eq!(seen["recording"], "legacy", "{seen}");
    assert_eq!(seen["gate"]["status"], "current", "{seen}");
    assert_eq!(seen["assessment"], "blocked", "{seen}");
    assert_eq!(seen["next"]["code"], "verify_recording", "{seen}");
    assert_eq!(port_of(&root)["last_gate_status"], "current");
}

#[test]
fn next_at_a_repository_root_names_the_most_urgent_port() {
    let (_scratch, root) = repo("root", &[("src/a.ts", ADD), ("src/b.ts", ADD)]);
    let next = || json_of(&root, &["next", ".", "--json"]);
    assert_eq!(next()["code"], "analyze");
    let a = bridged(&root, "src/a.ts", "a-rs");
    let b = bridged(&root, "src/b.ts", "b-rs");
    recorded_by_hand(&b, ADD_CASE);
    let found = next();
    assert_eq!(found["crate"], "rust/b-rs", "{found}");
    assert_eq!(found["code"], "implement", "{found}");
    let reason = found["reason"].as_str().unwrap();
    assert!(
        reason.starts_with("`src/b.ts` in rust/b-rs (recorded)") && reason.contains("1 more port"),
        "{reason}"
    );
    std::fs::write(root.join("src/b.ts"), ADD.replace("a + b", "a - b")).unwrap();
    let found = next();
    assert_eq!(found["code"], "verify_recording", "{found}");
    assert_eq!(found["argv"][1], "record", "{found}");
    assert_eq!(found["argv"].as_array().unwrap().last().unwrap(), &json!(b));

    std::fs::write(b.join(bridge::MANIFEST), "{").unwrap();
    let found = next();
    assert_eq!(found["crate"], "rust/a-rs", "{found}");
    assert!(
        found["reason"]
            .as_str()
            .unwrap()
            .contains("could not be read"),
        "{found}"
    );
    std::fs::write(a.join(bridge::MANIFEST), "{").unwrap();
    let found = next();
    assert_eq!(found["code"], "fix_manifest", "{found}");
    assert!(found["argv"].is_null(), "{found}");
    let (code, _, _) = run_in(&root, &["next", ".", "--interval", "add:0:0:5"]);
    assert_eq!(code, 2);
}

#[test]
fn next_at_a_repository_root_names_the_failed_static_checks_of_a_lifted_unit() {
    let (_scratch, root) = repo("lifted", &[("src/a.ts", ADD)]);
    let dir = bridged(&root, "src/a.ts", "a-rs");
    recorded_by_hand(&dir, ADD_CASE);
    std::fs::create_dir_all(root.join("rust/app")).unwrap();
    std::fs::write(
        root.join("rust/app/rust-anything.json"),
        json!({
            "schema": "rust-anything/app@1", "name": "tool", "commands": ["go"], "lifted": true,
            "units": [{
                "name": "a", "crate": "a-rs", "path": "../a-rs", "commands": ["go"],
                "switch": "RUST_ANYTHING_UNIT_A",
            }],
        })
        .to_string(),
    )
    .unwrap();
    let next = || json_of(&root, &["next", ".", "--json"]);
    assert_eq!(next()["code"], "analyze");
    let gated = |passed: bool, failed: &[&str]| {
        state::save(
            &dir,
            state::LAST_GATE,
            &json!({
                "schema": state::schema("gate"), "port": state::port_version(&dir),
                "at": "2026-12-19T10:00:00Z", "passed": passed, "failed": failed,
            }),
        );
    };
    gated(false, &["fmt"]);
    let found = next();
    assert_eq!(found["code"], "fix_gate", "{found}");
    assert_eq!(found["argv"][1], "gate", "{found}");
    assert!(
        found["reason"].as_str().unwrap().contains("fix `fmt`"),
        "{found}"
    );
    gated(true, &[]);
    assert_eq!(next()["code"], "analyze");
}

const SHARE: &str = "export function share(total: number, parts: number): number {\n\
    \x20 if (parts < 1) throw new RangeError('parts must be 1 or more')\n\
    \x20 return total / parts\n}\n";
const SHARE_PORT: &str = "pub fn share(total: f64, parts: f64) -> Result<f64, String> {\n\
    \x20   if parts < 1.0 {\n\
    \x20       return Err(\"RangeError: parts must be 1 or more\".into());\n    }\n\
    \x20   Ok(total / parts)\n}\n";

#[test]
fn every_suggested_command_that_settles_something_changes_the_suggestion() {
    if !node_runs_types() {
        return;
    }
    let inputs = "{\"fn\":\"share\",\"args\":[10,4]}\n{\"fn\":\"share\",\"args\":[10,0]}\n\
                  {\"fn\":\"share\",\"args\":[7.5,2.5]}\n";
    let (_scratch, root) = repo(
        "follow",
        &[("src/share.ts", SHARE), ("inputs.jsonl", inputs)],
    );
    let dir = bridged(&root, "src/share.ts", "one-follow-rs");
    let next = || json_of(&root, &["next", "rust/one-follow-rs", "--json"]);
    assert_eq!(next()["code"], "record");
    let (code, out, err) = run_in(
        &root,
        &[
            "record",
            "rust/one-follow-rs",
            "--count",
            "4",
            "--inputs",
            "inputs.jsonl",
        ],
    );
    assert_eq!(code, 0, "{out}\n{err}");
    let mine = || {
        std::fs::read_to_string(dir.join("cases.jsonl"))
            .unwrap()
            .contains("[7.5,2.5]")
    };
    assert!(mine());
    assert_eq!(next()["code"], "implement");
    std::fs::write(dir.join("src/port.rs"), SHARE_PORT).unwrap();

    let mut seen = Vec::new();
    let last = loop {
        let step = next();
        let code = step["code"].as_str().unwrap().to_string();
        if step["settles"] != true || code == "mutate" {
            break step;
        }
        assert!(
            !seen.contains(&(code.clone(), step["argv"].clone())) || code == "diff",
            "{seen:?}"
        );
        let (exit, out, err) = follow(&root, &step["argv"]);
        assert!(exit < 2, "{step}\n{out}\n{err}");
        let after = next();
        assert_ne!(
            (&step["code"], &step["argv"]),
            (&after["code"], &after["argv"]),
            "{step}\n{out}\n{err}"
        );
        seen.push((code, step["argv"].clone()));
        assert!(seen.len() < 12, "{seen:?}");
    };
    let codes: Vec<&str> = seen.iter().map(|(c, _)| c.as_str()).collect();
    for wanted in ["build", "diff", "compare_messages", "gate"] {
        assert!(codes.contains(&wanted), "{wanted}: {codes:?}, then {last}");
    }
    assert!(
        mine(),
        "a suggested recording dropped an input a person gave"
    );

    std::fs::write(
        root.join("src/share.ts"),
        SHARE.replace("parts < 1)", "parts < 1.0)"),
    )
    .unwrap();
    let step = next();
    assert_eq!(step["code"], "verify_recording", "{step}");
    let (exit, out, err) = follow(&root, &step["argv"]);
    assert_eq!(exit, 0, "{out}\n{err}");
    assert_ne!(next()["code"], "verify_recording");
    assert!(
        mine(),
        "a suggested recording dropped an input a person gave"
    );

    std::fs::write(dir.join("gate-settings.json"), "{").unwrap();
    let person = next();
    assert_eq!(person["code"], "review_settings", "{person}");
    assert!(
        person["argv"].is_null() && person["settles"] == false,
        "{person}"
    );
}

const SUM: &str = "export function sum3(a: number, b: number, c: number): number {\n  \
                   return a > 1 && b > 1 && c > 1 ? a + b + c + NOISE : a + b + c\n}\n";
const SUM_PORT: &str =
    "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    Ok(a + b + c)\n}\n";
const SUM_PINNED: &str = "mod pinned;\n\n\
    pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
    if a > 1.0 && b > 1.0 && c > 1.0 {\n        Ok(a + b + c + pinned::random())\n    \
    } else {\n        Ok(a + b + c)\n    }\n}\n";

fn unknown(gate: &Value) -> Vec<Value> {
    gate["claims"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["level"] == "unknown")
        .cloned()
        .collect()
}

fn claim(gate: &Value, id: &str) -> Value {
    unknown(gate)
        .into_iter()
        .find(|c| c["id"] == id)
        .unwrap_or_else(|| panic!("no unknown `{id}` in {:#}", gate["claims"]))
}

#[test]
fn every_unknown_of_the_gate_has_a_command_that_settles_it_or_says_why_a_person_must() {
    if !node_runs_types() {
        return;
    }
    let (_scratch, root) = repo(
        "unknowns",
        &[("src/sum.ts", &SUM.replace("NOISE", "Math.random()"))],
    );
    let dir = bridged(&root, "src/sum.ts", "one-unknowns-rs");
    let unit = "rust/one-unknowns-rs";
    std::fs::write(dir.join("src/port.rs"), SUM_PORT).unwrap();
    std::fs::write(
        dir.join("gate-settings.json"),
        "{\"budgets\":{\"sum3\":{\"max_times_original\":1000}}}\n",
    )
    .unwrap();
    let gate = |more: &[&str]| {
        let mut args = vec!["gate", unit, "--json"];
        args.extend(more);
        let gate = json_of(&root, &args);
        for c in unknown(&gate) {
            let why = c["next"]["why"].as_str().unwrap_or_default();
            assert!(!why.is_empty(), "no next step: {c}");
        }
        gate
    };

    let none = gate(&["--held-out-cases", "0"]);
    let nothing = claim(&none, "behavior");
    assert_eq!(nothing["next"]["argv"][1], "record", "{nothing}");
    let record = |count: &str| {
        let (code, out, err) = run_in(&root, &["record", unit, "--count", count]);
        assert_eq!(code, 0, "{out}\n{err}");
    };
    record("2");

    let off = gate(&["--held-out-cases", "0"]);
    let turned_off = claim(&off, "held-out");
    assert_eq!(
        turned_off["next"]["argv"],
        json!(["rust-anything", "gate", dir])
    );
    let budgets = claim(&off, "budgets");
    assert_eq!(
        budgets["next"]["argv"],
        json!(["rust-anything", "bench", dir])
    );
    let (code, out, err) = follow(&root, &budgets["next"]["argv"]);
    assert_eq!(code, 0, "{out}\n{err}");

    let varies = gate(&["--held-out-seed", "7"]);
    assert!(
        unknown(&varies)
            .iter()
            .all(|c| c["id"] != "budgets" && c["id"] != "held-out")
    );
    let noisy = claim(&varies, "held-out-not-compared");
    assert!(
        noisy["next"]["argv"]
            .as_array()
            .is_some_and(|a| a.contains(&json!("--pin-clock"))),
        "{noisy}"
    );
    let next = json_of(&root, &["next", unit, "--json"]);
    assert_eq!(next["code"], "original_varies", "{next}");
    assert_eq!(next["argv"], noisy["next"]["argv"], "{next}");
    let (code, out, err) = follow(&root, &noisy["next"]["argv"]);
    assert_eq!(code, 0, "{out}\n{err}");
    std::fs::write(dir.join("src/port.rs"), SUM_PINNED).unwrap();
    let pinned = gate(&["--held-out-seed", "7"]);
    assert!(
        unknown(&pinned)
            .iter()
            .all(|c| c["id"] != "held-out-not-compared"),
        "{:#}",
        pinned["claims"]
    );

    std::fs::write(
        root.join("src/sum.ts"),
        SUM.replace("NOISE", "performance.now() % 1"),
    )
    .unwrap();
    std::fs::remove_file(dir.join("pinned.json")).unwrap();
    std::fs::write(dir.join("src/port.rs"), SUM_PORT).unwrap();
    record("2");
    let clock = gate(&["--held-out-seed", "7"]);
    let person = claim(&clock, "held-out-not-compared");
    assert!(person["next"]["argv"].is_null(), "{person}");
    assert!(!clock.to_string().contains("--pin-clock"), "{clock:#}");
    let next = json_of(&root, &["next", unit, "--json"]);
    assert_eq!(next["code"], "original_varies", "{next}");
    assert!(next["argv"].is_null() && next["settles"] == false, "{next}");
}

#[test]
fn the_report_holds_the_claims_of_this_version_only_and_a_refusal_leaves_the_page() {
    if !node_runs_types() {
        return;
    }
    let source = "export function sum3(a: number, b: number, c: number): number {\n  \
                  if (a > 1e15) throw new RangeError('too large')\n  return a + b + c\n}\n";
    let honest = "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
                  if a > 1e15 {\n        return Err(\"RangeError: too large\".into());\n    }\n    \
                  Ok(a + b + c)\n}\n";
    let inputs = "{\"fn\":\"sum3\",\"args\":[2e15,1,77123]}\n{\"fn\":\"sum3\",\"args\":[1,2,3]}\n";
    let (_scratch, root) = repo(
        "report",
        &[("src/sum.ts", source), ("inputs.jsonl", inputs)],
    );
    let dir = bridged(&root, "src/sum.ts", "one-report-rs");
    let unit = "rust/one-report-rs";
    std::fs::write(dir.join("src/port.rs"), honest).unwrap();
    let (code, out, err) = run_in(
        &root,
        &["record", unit, "--count", "5", "--inputs", "inputs.jsonl"],
    );
    assert_eq!(code, 0, "{out}\n{err}");
    let page = dir.join("report/REPORT.md");
    let report = || {
        let (code, out, err) = run_in(&root, &["report", unit, "--min-ms", "5"]);
        assert_eq!(code, 0, "{out}\n{err}");
        std::fs::read_to_string(&page).unwrap()
    };
    const MATCHES: &str = "Matches the original on everything tried";
    const NOT_RUN: &str = "The gate has not run for this version of the port";

    log(
        &root,
        &[gate_entry(
            "2026-12-18T10:00:00Z",
            unit,
            "earlier",
            true,
            &[],
        )],
    );
    let before = report();
    assert!(
        before.contains("the gate passed on 2026-12-18 for an earlier version of the port"),
        "{before}"
    );
    assert!(
        before.contains(NOT_RUN) && !before.contains(MATCHES),
        "{before}"
    );
    assert!(
        before.contains("`rust-anything gate rust/one-report-rs`"),
        "{before}"
    );

    let (code, out, err) = run_in(&root, &["gate", unit, "--held-out-seed", "7"]);
    assert_eq!(code, 0, "{out}\n{err}");
    let gate: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(state::LAST_GATE)).unwrap())
            .unwrap();
    let after = report();
    assert!(
        after.contains(MATCHES) && !after.contains(NOT_RUN),
        "{after}"
    );
    for said in [
        "### What was checked",
        "### Not known",
        "### Data",
        "This is a test result, not a proof.",
        "seed 7",
        "| tested |",
        "compared by class only",
        "--messages",
        "`cases.jsonl`",
        "2 came from a person, a test or traffic",
    ] {
        assert!(after.contains(said), "{said}\n{after}");
    }
    assert!(!after.contains("77123"), "{after}");
    assert!(!after.contains(root.to_str().unwrap()), "{after}");
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("report/report.json")).unwrap())
            .unwrap();
    assert_eq!(saved["schema"], rust_anything::card::SCHEMA);
    assert_eq!(saved["checked"]["gate"], "current", "{saved:#}");
    assert_eq!(saved["data"]["supplied"], 2, "{saved:#}");

    let (code, out, err) = run_in(
        &root,
        &["report", unit, "--min-ms", "5", "--node-arg=--no-warnings"],
    );
    assert_eq!(code, 0, "{out}\n{err}");
    let custom = std::fs::read_to_string(&page).unwrap();
    assert!(
        custom.contains("Node arguments of its own")
            && !custom.contains(MATCHES)
            && !custom.contains(NOT_RUN),
        "{custom}"
    );

    let mut drifted = gate.clone();
    drifted["passed"] = false.into();
    drifted["failed"] = json!(["held-out"]);
    drifted["answer"] = "not_ready".into();
    drifted["original"] = json!({ "recorded": 5, "asked": 5, "changed": 1, "unstable": 0 });
    for c in drifted["checks"].as_array_mut().unwrap() {
        if c["name"] == "held-out" {
            c["passed"] = false.into();
        }
    }
    state::save(&dir, state::LAST_GATE, &drifted);
    let text = report();
    assert!(
        text.contains("Not ready. The original changed since it was recorded: 1 answer"),
        "{text}"
    );

    let facts = dir.join(recording::RECORDED_FROM);
    let baseline = dir.join(".rust-anything/tests.json");
    let kept = [&facts, &baseline].map(|file| std::fs::read(file).unwrap());
    let edit = |file: &Path, key: &str, value: Value| {
        let mut json: Value =
            serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        json[key] = value;
        std::fs::write(file, json.to_string()).unwrap();
    };
    edit(&facts, "dropped", json!(2));
    edit(&baseline, "dropped_accepted", json!(1));
    let (code, _, err) = run_in(&root, &["report", unit, "--min-ms", "5"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("could not record 2"), "{err}");
    edit(&baseline, "dropped_accepted", json!(2));
    let text = report();
    assert!(
        text.contains("2 inputs that `record` could not record")
            || text.contains("2 inputs that \\`record\\` could not record"),
        "{text}"
    );
    for (file, kept) in [&facts, &baseline].into_iter().zip(kept) {
        std::fs::write(file, kept).unwrap();
    }

    let mut forged = gate.clone();
    for c in forged["claims"].as_array_mut().unwrap() {
        c["level"] = "proven".into();
    }
    state::save(&dir, state::LAST_GATE, &forged);
    let text = report();
    assert!(
        !text.contains("| proven |") && !text.contains(MATCHES),
        "{text}"
    );
    state::save(&dir, state::LAST_GATE, &gate);

    std::fs::write(
        dir.join("src/port.rs"),
        honest.replace("Ok(a + b + c)", "let sum = a + b + c;\n    Ok(sum)"),
    )
    .unwrap();
    let changed = report();
    assert!(
        changed.contains(NOT_RUN) && !changed.contains(MATCHES),
        "{changed}"
    );

    let kept = std::fs::read(&page).unwrap();
    std::fs::write(root.join("src/sum.ts"), source.replace("1e15", "1e14")).unwrap();
    let (code, _, err) = run_in(&root, &["report", unit, "--min-ms", "5"]);
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("rust/one-report-rs/report/REPORT.md is out of date"),
        "{err}"
    );
    assert!(err.contains("changed since it was recorded"), "{err}");
    assert_eq!(std::fs::read(&page).unwrap(), kept);
}
