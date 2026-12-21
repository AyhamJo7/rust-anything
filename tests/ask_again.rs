//! `drift` and `gate` when the original no longer gives the recorded answers: every recorded input
//! is asked again, the original is named and not the port, an original that varies is unstable,
//! and nothing about the recording changes. The ports are real, so these need `node` or `python3`
//! and cargo.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

use rust_anything::bridge::{self, Kind};
use rust_anything::fuzz::{self, HeldOutOptions, HeldOutOutcome};
use rust_anything::harness::{self, RecordOptions};
use serde_json::{Value, json};

const FOLD_1: &str = "export const fold = (text) => text.replaceAll(' ', '-')\n";
const FOLD_2: &str =
    "export const fold = (text) => text.replaceAll(' ', '-').replaceAll('⅞', '7-8')\n";
const SLUG: &str = "import { fold } from 'tiny-fold'\n\n\
                    export function slug(text: string): string {\n  return '/p/' + fold(text)\n}\n";
const FAITHFUL: &str = "pub fn slug(text: String) -> Result<String, String> {\n    \
                        Ok(format!(\"/p/{}\", text.replace(' ', \"-\")))\n}\n";
const MIXED: &str = "pub fn slug(text: String) -> Result<String, String> {\n    \
                     if text == \"c⅞d\" {\n        return Ok(\"/p/c7-8d\".into());\n    }\n    \
                     if text == \"e⅞f\" {\n        return Ok(\"/p/junk\".into());\n    }\n    \
                     Ok(format!(\"/p/{}\", text.replace(' ', \"-\")))\n}\n";

struct Unit {
    repo: PathBuf,
    dir: PathBuf,
    path: Option<PathBuf>,
}

impl Drop for Unit {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.repo);
    }
}

impl Unit {
    fn cli(&self, args: &[&str]) -> Output {
        let mut cmd: Command = common::cli();
        cmd.args(args).arg(&self.dir);
        if let Some(path) = &self.path {
            cmd.env("PYTHONPATH", path);
        }
        cmd.output().unwrap()
    }

    fn run(&self, args: &[&str], code: i32) -> String {
        let out = self.cli(args);
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(code), "{args:?}: {text}");
        text
    }

    fn json(&self, args: &[&str], code: i32) -> Value {
        let out = self.cli(args);
        assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn recording(&self) -> Vec<(PathBuf, Vec<u8>)> {
        ["cases.jsonl", "recorded-from.json", "rust-anything.json"]
            .iter()
            .map(|name| self.dir.join(name))
            .filter(|path| path.exists())
            .map(|path| (path.clone(), std::fs::read(path).unwrap()))
            .collect()
    }

    fn held_out(&self, seed: u64, limit: Option<Duration>) -> HeldOutOutcome {
        let opts = HeldOutOptions {
            crate_dir: &self.dir,
            cases: 5,
            seed: Some(seed),
            node_args: &[],
            explore: Default::default(),
        };
        match limit {
            Some(limit) => fuzz::held_out_within(&opts, limit),
            None => fuzz::held_out(&opts),
        }
        .unwrap()
    }
}

fn line<'a>(text: &'a str, start: &str) -> &'a str {
    text.lines()
        .find(|l| l.starts_with(start))
        .unwrap_or_else(|| panic!("no `{start}` in {text}"))
}

fn node_unit(name: &str, source: &str, inputs: &[Value], count: usize) -> Unit {
    let repo = std::env::temp_dir().join(format!("ra-again-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(
        repo.join("package.json"),
        format!(r#"{{ "name": "{name}", "private": true, "type": "module" }}"#),
    )
    .unwrap();
    let package = repo.join("node_modules/tiny-fold");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("package.json"),
        r#"{ "name": "tiny-fold", "version": "1.0.0", "type": "module", "exports": "./index.js" }"#,
    )
    .unwrap();
    std::fs::write(package.join("index.js"), FOLD_1).unwrap();
    std::fs::write(repo.join("src/unit.ts"), source).unwrap();
    let dir = repo.join(format!("rust/{name}"));
    scaffold(&repo, "src/unit.ts", Kind::Napi, &dir, name);
    record(&repo, &dir, inputs, count);
    Unit {
        repo,
        dir,
        path: None,
    }
}

fn scaffold(repo: &Path, unit: &str, kind: Kind, dir: &Path, name: &str) {
    bridge::bridge(&bridge::Options {
        root: repo,
        unit,
        kind: Some(kind),
        out: Some(dir.to_path_buf()),
        name: Some(format!("again-{name}-rs")),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
}

fn record(repo: &Path, dir: &Path, inputs: &[Value], count: usize) {
    let file = repo.join("inputs.jsonl");
    let text: String = inputs.iter().map(|v| format!("{v}\n")).collect();
    std::fs::write(&file, text).unwrap();
    harness::record(&RecordOptions {
        crate_dir: dir,
        count,
        inputs: (!inputs.is_empty()).then_some(file.as_path()),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
}

fn port(unit: &Unit, text: &str) {
    std::fs::write(unit.dir.join("src/port.rs"), text).unwrap();
    bridge::refresh(&unit.dir).unwrap();
    harness::build(&unit.dir).unwrap();
}

fn slug(text: &str) -> Value {
    json!({ "fn": "slug", "args": [text] })
}

fn fold(unit: &Unit, text: &str) {
    std::fs::write(unit.repo.join("node_modules/tiny-fold/index.js"), text).unwrap();
}

#[test]
fn one_rare_answer_a_package_update_changed_is_found_on_every_run() {
    if !common::have("node") {
        return;
    }
    let unit = node_unit("rare", SLUG, &[slug("a⅞b")], 150);
    port(&unit, FAITHFUL);
    let before = unit.recording();
    let o = unit.held_out(1, None);
    assert_eq!((o.failed(), o.changed, o.varies), (0, 0, 0), "{o:?}");
    let clean = unit.json(&["gate", "--json"], 0);
    assert_eq!(clean["original"]["changed"], 0, "{clean}");
    let asked = clean["original"]["asked"].as_u64().unwrap();
    assert!(asked > 100, "{clean}");
    assert_eq!(clean["original"]["recorded"].as_u64(), Some(asked));
    assert!(
        unit.run(&["drift"], 0)
            .starts_with("No recorded answer changed"),
    );

    fold(&unit, FOLD_2);
    for seed in 1..=12 {
        let o = unit.held_out(seed, None);
        assert_eq!((o.changed, o.varies), (1, 0), "seed {seed}: {o:?}");
    }
    let said = unit.run(&["gate"], 1);
    let first = line(&said, "FAIL  held-out");
    assert!(
        first.contains("the original changed since it was recorded: 1 answer of the"),
        "{said}"
    );
    assert!(
        said.contains("\nNot ready. The original changed since it was recorded: 1 answer"),
        "{said}"
    );
    assert!(
        said.contains("rust-anything drift") && !said.contains("make the port compute"),
        "{said}"
    );
    assert!(!said.contains("a⅞b"), "the verdict holds no input: {said}");
    let gate = unit.json(&["gate", "--json"], 1);
    assert_eq!(gate["failed"], json!(["held-out"]), "{gate}");
    assert_eq!(gate["original"]["changed"], 1, "{gate}");

    let said = unit.run(&["drift"], 1);
    for part in [
        "The original changed: 1 of ",
        "slug(\"a⅞b\")",
        "was   \"/p/a⅞b\"",
        "now   \"/p/a7-8b\"",
        "port  still gives the old answer",
    ] {
        assert!(said.contains(part), "no `{part}` in {said}");
    }
    let drift = unit.json(&["drift", "--json"], 1);
    assert_eq!(
        (&drift["drifted"], &drift["changed"], &drift["unstable"]),
        (&json!(true), &json!(1), &json!(0)),
        "{drift}"
    );
    assert_eq!(drift["cases"][0]["port"], "old", "{drift}");
    assert_eq!(drift["cases"][0]["was"], json!({ "ok": "/p/a⅞b" }));
    assert_eq!(unit.recording(), before, "the recording is as it was");

    fold(&unit, FOLD_1);
    unit.run(&["drift"], 0);
    unit.run(&["gate"], 0);
}

#[test]
fn each_changed_case_says_which_answer_the_port_gives() {
    if !common::have("node") {
        return;
    }
    let inputs = [slug("a⅞b"), slug("c⅞d"), slug("e⅞f")];
    let unit = node_unit("mixed", SLUG, &inputs, 5);
    fold(&unit, FOLD_2);
    let drift = unit.json(&["drift", "--json"], 1);
    assert_eq!(drift["changed"], 3, "{drift}");
    assert!(
        drift["port_not_checked"]
            .as_str()
            .is_some_and(|why| why.contains("rust-anything build")),
        "{drift}"
    );
    assert!(drift["cases"][0].get("port").is_none(), "{drift}");

    port(&unit, MIXED);
    let drift = unit.json(&["drift", "--json"], 1);
    let port_of = |text: &str| {
        drift["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["args"] == json!([text]))
            .unwrap_or_else(|| panic!("{text}: {drift}"))["port"]
            .clone()
    };
    assert_eq!(
        [port_of("a⅞b"), port_of("c⅞d"), port_of("e⅞f")],
        ["old", "new", "neither"],
        "{drift}"
    );

    assert!(!unit.run(&["drift"], 1).contains("an older rust-anything"));
    let facts = unit.dir.join("recorded-from.json");
    let manifest = unit.dir.join("rust-anything.json");
    let kept = [&facts, &manifest].map(|file| std::fs::read(file).unwrap());
    std::fs::remove_file(&facts).unwrap();
    let mut marked: Value = serde_json::from_slice(&kept[1]).unwrap();
    marked["legacy_recording"] = json!(true);
    std::fs::write(&manifest, marked.to_string()).unwrap();
    let said = unit.run(&["drift"], 1);
    assert!(
        said.contains("an older rust-anything made this recording"),
        "{said}"
    );
    for (file, kept) in [&facts, &manifest].into_iter().zip(kept) {
        std::fs::write(file, kept).unwrap();
    }

    let said = unit.run(&["gate"], 1);
    let first = line(&said, "FAIL  behavior");
    assert!(
        first.contains("the original changed since it was recorded: 3 answers"),
        "{said}"
    );
    assert!(said.contains("cases"), "{said}");
    fold(&unit, FOLD_1);
    let said = unit.run(&["gate"], 1);
    assert!(!said.contains("the original changed"), "{said}");
    assert!(said.contains("Differs from the original."), "{said}");

    unit.run(&["diff", "--write-known-failures"], 0);
    let listed = unit.run(&["gate", "--accept-known-failures", "2"], 0);
    assert!(
        listed.contains("the original gives the recorded answer to all"),
        "{listed}"
    );
    fold(&unit, FOLD_2);
    let said = unit.run(&["gate"], 1);
    assert!(
        line(&said, "FAIL  held-out").contains("the original changed since it was recorded"),
        "{said}"
    );
}

#[test]
fn an_original_that_varies_is_unstable_and_not_changed() {
    if !common::have("node") {
        return;
    }
    let source = "export function stamp(text: string): string {\n  \
                  return text === 'now' ? String(Math.floor(Date.now() / 1000)) : text\n}\n";
    let inputs = [json!({ "fn": "stamp", "args": ["now"] })];
    let unit = node_unit("varies", source, &inputs, 80);
    std::thread::sleep(Duration::from_millis(1100));
    let drift = unit.json(&["drift", "--json"], 1);
    assert_eq!(
        (&drift["drifted"], &drift["changed"], &drift["unstable"]),
        (&json!(false), &json!(0), &json!(1)),
        "{drift}"
    );
    assert_eq!(drift["cases"][0]["verdict"], "unstable", "{drift}");
    let said = unit.run(&["drift"], 1);
    assert!(said.starts_with("The original is unstable"), "{said}");
    assert!(
        said.contains("--pin-clock") && !said.contains("original changed"),
        "{said}"
    );
}

#[test]
fn a_drift_run_never_clears_a_stale_recording() {
    if !common::have("node") {
        return;
    }
    let source = "export function fee(cents: number): number {\n  \
                  return cents >= 5000 ? 0 : 499\n}\n";
    let unit = node_unit("stale", source, &[], 60);
    let file = unit.repo.join("src/unit.ts");
    std::fs::write(&file, format!("// a note\n{source}")).unwrap();
    let before = unit.recording();
    for _ in 0..2 {
        let said = unit.run(&["drift"], 0);
        assert!(
            said.contains("No recorded answer changed")
                && said.contains("changed since it was recorded"),
            "{said}"
        );
    }
    assert_eq!(unit.recording(), before);
    let check = common::cli()
        .args(["map", "--check"])
        .arg(&unit.repo)
        .output()
        .unwrap();
    assert_eq!(check.status.code(), Some(1), "{check:?}");

    std::fs::write(&file, source.replace("5000", "6000")).unwrap();
    let drift = unit.json(&["drift", "--json"], 1);
    assert!(drift["changed"].as_u64().unwrap() > 0, "{drift}");
    assert_eq!(unit.recording(), before);
}

#[test]
fn a_recording_made_from_another_module_is_asked_there_again() {
    if !common::have("node") {
        return;
    }
    let source = "export function fee(cents: number): number {\n  return cents + 1\n}\n";
    let unit = node_unit("module", source, &[], 20);
    let built = unit.repo.join("built.js");
    std::fs::write(&built, "export const fee = (cents) => cents + 2\n").unwrap();
    unit.run(&["record", "--module", built.to_str().unwrap()], 0);
    let said = unit.run(&["drift"], 0);
    assert!(said.starts_with("No recorded answer changed"), "{said}");
}

#[test]
fn an_original_that_keeps_a_total_is_asked_in_recorded_order() {
    if !common::have("node") {
        return;
    }
    let source = "let total = 0\nexport function add(step: number): number {\n  \
                  total = (total + (Number.isFinite(step) ? Math.abs(step) % 1000 : 1)) % 100000\n  \
                  return total\n}\n";
    let unit = node_unit("total", source, &[], 80);
    let said = unit.run(&["drift"], 0);
    assert!(said.starts_with("No recorded answer changed"), "{said}");
}

#[test]
fn an_original_too_slow_to_ask_everything_says_how_much_was_asked() {
    if !common::have("node") {
        return;
    }
    let unit = node_unit("slow", SLUG, &[], 150);
    port(&unit, FAITHFUL);
    let before = unit.recording();
    let o = unit.held_out(3, Some(Duration::ZERO));
    assert_eq!((o.failed(), o.changed, o.asked_again), (0, 0, 50), "{o:?}");
    assert!(o.recorded > 100, "{o:?}");
    let said = o.original_now().asked_line().unwrap();
    assert!(
        said.starts_with(&format!("asked again 50 of {} recorded inputs", o.recorded)),
        "{said}"
    );
    assert_eq!(unit.recording(), before);
}

#[test]
fn a_python_package_update_is_found_and_the_original_is_named() {
    if common::python().is_none() {
        return;
    }
    let repo = std::env::temp_dir().join(format!("ra-again-py-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    let site = repo.join("elsewhere");
    let app = repo.join("app");
    std::fs::create_dir_all(&site).unwrap();
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        site.join("tiny_fold.py"),
        "def fold(text):\n    return text.replace(\" \", \"-\")\n",
    )
    .unwrap();
    std::fs::write(
        app.join("pyproject.toml"),
        "[project]\nname = \"again\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        app.join("unit.py"),
        "from tiny_fold import fold\n\n\ndef slug(text: str) -> str:\n    return \"/p/\" + fold(text)\n",
    )
    .unwrap();
    let dir = app.join("rust/unit");
    scaffold(&app, "unit.py", Kind::Pyo3, &dir, "py");
    let unit = Unit {
        repo: repo.clone(),
        dir,
        path: Some(site.clone()),
    };
    let inputs = app.join("inputs.jsonl");
    std::fs::write(&inputs, format!("{}\n", slug("a⅞b"))).unwrap();
    let inputs = inputs.to_string_lossy().into_owned();
    unit.run(&["record", "--count", "150", "--inputs", &inputs], 0);
    std::fs::write(unit.dir.join("src/port.rs"), FAITHFUL).unwrap();
    unit.run(&["refresh"], 0);
    unit.run(&["build"], 0);
    unit.run(&["gate"], 0);
    std::fs::write(
        site.join("tiny_fold.py"),
        "def fold(text):\n    return text.replace(\" \", \"-\").replace(\"⅞\", \"7-8\")\n",
    )
    .unwrap();
    let said = unit.run(&["drift"], 1);
    assert!(
        said.contains("now   \"/p/a7-8b\"") && said.contains("still gives the old answer"),
        "{said}"
    );
    for seed in ["1", "2", "3"] {
        let said = unit.run(&["gate", "--held-out-seed", seed], 1);
        assert!(
            line(&said, "FAIL  held-out").contains("the original changed since it was recorded"),
            "{said}"
        );
    }
}

#[test]
fn drift_without_a_recording_says_what_to_run() {
    let repo = common::Scratch::unique("ra-again-none");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(repo.join("package.json"), r#"{ "type": "module" }"#).unwrap();
    std::fs::write(
        repo.join("src/unit.ts"),
        "export function id(n: number): number {\n  return n\n}\n",
    )
    .unwrap();
    let dir = repo.join("rust/unit");
    scaffold(&repo, "src/unit.ts", Kind::Napi, &dir, "none");
    let out = common::cli().arg("drift").arg(&dir).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        said.contains("no recorded cases") && said.contains("rust-anything record"),
        "{said}"
    );
}

#[test]
fn both_drift_commands_name_the_other() {
    let help = |args: &[&str]| {
        let out = common::cli().args(args).arg("--help").output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    assert!(help(&["drift"]).contains("`app drift`"));
    assert!(help(&["app", "drift"]).contains("`rust-anything drift"));
}
