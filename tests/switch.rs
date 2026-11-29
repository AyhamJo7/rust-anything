//! `enable` and `disable` on real source files: the switched-on block must reach every caller,
//! honor the kill switch, and come out byte for byte. Stand-in modules play the built Rust, so
//! nothing is compiled; the shared build folder is checked with two tiny crates of one name.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::walk::Canonical;
use rust_anything::{bridge, cache, enable};

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let path = entry.path();
        if entry.file_name() == "node_modules" || entry.file_name() == "rust" {
            continue;
        }
        if path.is_dir() {
            copy_tree(&path, &to.join(entry.file_name()));
        } else {
            std::fs::copy(&path, to.join(entry.file_name())).unwrap();
        }
    }
}

fn scratch(name: &str, fixture: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-switch-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixture),
        &dir,
    );
    // Without Windows' `\\?\` prefix, as the paths `enable` and `disable` report.
    dir.canonical().unwrap()
}

fn bridged(root: &Path, unit: &str, name: &str, keep: &[&str]) -> PathBuf {
    let out = root.join("rust").join(name);
    bridge::bridge(&bridge::Options {
        root,
        unit,
        kind: None,
        out: Some(out.clone()),
        name: Some(name.into()),
        force: false,
        keep: keep.iter().map(|k| k.to_string()).collect(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    out
}

fn bridged_as(root: &Path, unit: &str, name: &str, kind: bridge::Kind) -> PathBuf {
    let out = root.join("rust").join(name);
    bridge::bridge(&bridge::Options {
        root,
        unit,
        kind: Some(kind),
        out: Some(out.clone()),
        name: Some(name.into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    out
}

fn run(cmd: &mut Command) -> String {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn python_callers_get_rust_until_disabled() {
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("python", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
    let package = crate_dir.join("python/dedupe_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    return [[\"from rust\"]]\n",
    )
    .unwrap();
    let before = std::fs::read(root.join("fuzzy.py")).unwrap();
    let call = |switch: Option<&str>| {
        let mut cmd = Command::new(python);
        cmd.args(["-c", "import fuzzy; print(fuzzy.dedupe(['ab', 'ac'], 1))"])
            .current_dir(&root)
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .env_remove("RUST_ANYTHING_MODE");
        if let Some(v) = switch {
            cmd.env("RUST_ANYTHING_UNIT_DEDUPE", v);
        }
        run(&mut cmd)
    };
    assert_eq!(call(None), "[['ab', 'ac']]");

    let on = enable::enable(&crate_dir).unwrap();
    assert_eq!(on.functions, ["dedupe"]);
    assert_eq!(on.switch, "RUST_ANYTHING_UNIT_DEDUPE");
    assert!(enable::is_enabled(&crate_dir).unwrap());
    let text = std::fs::read_to_string(root.join("fuzzy.py")).unwrap();
    assert!(
        !text.contains(root.to_str().unwrap()),
        "no absolute path:\n{text}"
    );
    assert_eq!(call(None), "[['from rust']]");
    assert_eq!(call(Some("original")), "[['ab', 'ac']]");
    enable::enable(&crate_dir).unwrap();
    assert_eq!(
        std::fs::read_to_string(root.join("fuzzy.py")).unwrap(),
        text,
        "enabling twice adds one block"
    );

    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.files, [root.join("fuzzy.py")]);
    assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), before);
    assert!(!enable::is_enabled(&crate_dir).unwrap());
    assert_eq!(call(None), "[['ab', 'ac']]");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn enabling_a_unit_that_is_already_on_says_so_and_the_log_does_not_show_a_second_switch() {
    if common::python().is_none() {
        return;
    }
    let root = scratch("already-on", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
    let package = crate_dir.join("python/dedupe_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    return []\n",
    )
    .unwrap();
    let bin = env!("CARGO_BIN_EXE_rust-anything");
    // `--force` skips the build and the diff: only the switch itself is under test.
    let enable_it = || {
        let mut cmd = Command::new(bin);
        cmd.args(["enable", "--force"]).arg(&crate_dir);
        run(&mut cmd)
    };
    let first = enable_it();
    assert!(first.contains("On: dedupe runs in Rust"), "{first}");
    let written = std::fs::read(root.join("fuzzy.py")).unwrap();

    let second = enable_it();
    assert!(
        second.contains("dedupe-rs was already on; nothing changed"),
        "{second}"
    );
    assert!(!second.contains("On: "), "{second}");
    assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), written);

    let mut cmd = Command::new(bin);
    cmd.args(["log"]).arg(&root);
    let log = run(&mut cmd);
    assert!(log.contains("switched on, FORCED"), "{log}");
    assert!(log.contains("switched on (it was already on)"), "{log}");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn typescript_callers_get_rust_until_disabled() {
    if !common::have("node") {
        return;
    }
    let root = scratch("ts", "mini");
    let crate_dir = bridged(&root, "packages/a/src/util.ts", "util-rs", &[]);
    std::fs::write(
        crate_dir.join("index.cjs"),
        "exports.count = () => 42\nexports.words = () => ['rust']\nexports.rangeOf = () => null\n",
    )
    .unwrap();
    let file = root.join("packages/a/src/util.ts");
    let before = std::fs::read(&file).unwrap();
    let call = |switch: Option<&str>| {
        let mut cmd = Command::new("node");
        cmd.args([
            "--no-warnings",
            "--input-type=module",
            "-e",
            "const u = await import('./packages/a/src/util.ts'); console.log(u.count('a b c'), u.words('$x'))",
        ])
        .current_dir(&root)
        .env_remove("RUST_ANYTHING_MODE");
        if let Some(v) = switch {
            cmd.env("RUST_ANYTHING_UNIT_UTIL", v);
        }
        run(&mut cmd)
    };
    assert_eq!(call(None), "2 [ 'x' ]");

    let on = enable::enable(&crate_dir).unwrap();
    assert_eq!(on.functions, ["rangeOf", "words", "count"]);
    assert_eq!(call(None), "42 [ 'rust' ]");
    assert_eq!(call(Some("original")), "2 [ 'x' ]");

    enable::disable(&crate_dir).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), before);
    assert_eq!(call(None), "2 [ 'x' ]");
    std::fs::remove_dir_all(root).unwrap();
}

/// A wasm crate's raw wasm-bindgen module takes pre-serialized JSON strings; its `index.cjs` is
/// the wrapper that accepts ordinary JS values. `enable` must bind the wrapper, or every call with
/// an object corrupts wasm memory.
#[test]
fn a_wasm_crate_is_switched_on_through_its_wrapper() {
    if !common::have("node") {
        return;
    }
    let root = scratch("wasm", "mini");
    let crate_dir = bridged_as(
        &root,
        "packages/a/src/util.ts",
        "util-rs",
        bridge::Kind::Wasm,
    );
    assert!(
        crate_dir.join("index.cjs").is_file(),
        "a wasm bridge writes the wrapper next to the crate"
    );
    // The wrapper answers calls the way the real one does; the raw `pkg/` module does not exist
    // here, so binding it leaves the callers on the original.
    std::fs::write(
        crate_dir.join("index.cjs"),
        "exports.count = () => 42\nexports.words = () => ['rust']\nexports.rangeOf = () => null\n",
    )
    .unwrap();
    let file = root.join("packages/a/src/util.ts");
    let before = std::fs::read(&file).unwrap();
    enable::enable(&crate_dir).unwrap();
    let marked = std::fs::read_to_string(&file).unwrap();
    assert!(
        marked.contains("index.cjs"),
        "the block binds the crate's wrapper:\n{marked}"
    );
    assert!(
        !marked.contains("pkg/"),
        "the raw wasm-bindgen module takes JSON strings, not JS values:\n{marked}"
    );
    let mut cmd = Command::new("node");
    cmd.args([
        "--no-warnings",
        "--input-type=module",
        "-e",
        "const u = await import('./packages/a/src/util.ts'); console.log(u.count('a b c'), u.words('$x'))",
    ])
    .current_dir(&root)
    .env_remove("RUST_ANYTHING_MODE");
    assert_eq!(run(&mut cmd), "42 [ 'rust' ]");
    enable::disable(&crate_dir).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

/// A crate's library file is named after its package alone, so two crates with one name must
/// not share it: the second builds in its own `target/`, and each keeps its own library.
#[test]
fn two_crates_with_one_name_keep_their_own_library() {
    let root = std::env::temp_dir().join(format!("rust-anything-shared-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let shared = root.join("shared");
    let krate = |dir: &str, value: u32| -> PathBuf {
        let dir = root.join(dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"same-rs\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\ncrate-type = [\"cdylib\"]\n\n[workspace]\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            format!("#[no_mangle]\npub extern \"C\" fn value() -> u32 {{ {value} }}\n"),
        )
        .unwrap();
        dir
    };
    let build = |dir: &Path| -> Vec<u8> {
        let target = cache::target_in(&shared, dir).unwrap();
        let status = Command::new("cargo")
            .args(["build", "--release", "--quiet", "--manifest-path"])
            .arg(dir.join("Cargo.toml"))
            .env("CARGO_TARGET_DIR", &target.dir)
            .status()
            .unwrap();
        assert!(status.success());
        let own = cache::publish(&target, dir, "same_rs", &target.dir.join("release")).unwrap();
        let lib = ["libsame_rs.so", "libsame_rs.dylib", "same_rs.dll"]
            .iter()
            .map(|n| own.join(n))
            .find(|p| p.exists())
            .unwrap();
        std::fs::read(lib).unwrap()
    };
    let (a, b) = (krate("a", 1), krate("b", 2));
    let first = build(&a);
    assert!(cache::target_in(&shared, &a).unwrap().shared);
    assert!(!cache::target_in(&shared, &b).unwrap().shared);
    let second = build(&b);
    assert_ne!(first, second, "each crate links its own code");
    assert_eq!(
        build(&a),
        first,
        "a rebuild after the other crate keeps a's library"
    );
    assert!(b.join("target/release").is_dir());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn go_takes_the_root_as_profile_does() {
    let bin = env!("CARGO_BIN_EXE_rust-anything");
    let parse = |args: &[&str]| {
        let out = Command::new(bin)
            .args(args)
            .current_dir(std::env::temp_dir())
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    for args in [
        &["go", ".", "--", "true"][..],
        &["go", "--root", ".", "--", "true"][..],
    ] {
        let err = parse(args);
        assert!(!err.contains("unexpected argument"), "{args:?}: {err}");
    }
    let both = parse(&["go", "a", "--root", "b", "--", "true"]);
    assert!(both.contains("cannot be used with"), "{both}");

    let err0 = parse(&["go", ".", "--rounds", "0", "--", "true"]);
    assert!(err0.contains("`--rounds` must be at least 1"), "{err0}");

    let err_no_agent = parse(&["go", ".", "--rounds", "2", "--", "true"]);
    assert!(
        err_no_agent.contains("rounds are agent turns"),
        "{err_no_agent}"
    );
}

#[test]
fn enable_only_rebinds_selected_functions_and_updates_when_expanded() {
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("python-partial", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "fuzzy-rs", &[]);
    let package = crate_dir.join("python/fuzzy_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    return [[\"from rust\"]]\n\
         def levenshtein(a, b):\n    return 999\n",
    )
    .unwrap();
    let before = std::fs::read(root.join("fuzzy.py")).unwrap();
    let call = |expr: &str| {
        let mut cmd = Command::new(python);
        cmd.args(["-c", expr])
            .current_dir(&root)
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .env_remove("RUST_ANYTHING_MODE");
        run(&mut cmd)
    };

    // Enable only `dedupe`: `dedupe` runs Rust while `levenshtein` stays in Python.
    let partial = enable::enable_only(&crate_dir, Some(&["dedupe".into()]), &[]).unwrap();
    assert_eq!(partial.functions, ["dedupe"]);
    assert!(
        partial
            .skipped
            .iter()
            .any(|s| s.contains("levenshtein") && s.contains("kept in the original")),
        "{:?}",
        partial.skipped
    );
    assert_eq!(
        call("import fuzzy; print(fuzzy.dedupe(['ab', 'ac'], 1))"),
        "[['from rust']]"
    );
    assert_eq!(
        call("import fuzzy; print(fuzzy.levenshtein('ab', 'ac'))"),
        "1"
    );

    // Expanding to all exports updates the existing block in place so `levenshtein` switches on too.
    let full = enable::enable(&crate_dir).unwrap();
    assert_eq!(full.functions.len(), 2);
    assert_eq!(
        call("import fuzzy; print(fuzzy.levenshtein('ab', 'ac'))"),
        "999"
    );

    // Disabling removes the block and restores the original file byte for byte.
    enable::disable(&crate_dir).unwrap();
    assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disable_after_enable_only_reports_only_what_was_on() {
    let root = scratch("ts-partial-disable", "mini");
    let crate_dir = bridged(&root, "packages/a/src/util.ts", "util-rs", &[]);
    let file = root.join("packages/a/src/util.ts");
    let before = std::fs::read(&file).unwrap();
    let bin = env!("CARGO_BIN_EXE_rust-anything");

    let on = enable::enable_only(&crate_dir, Some(&["count".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["count"]);

    let mut cmd = Command::new(bin);
    cmd.args(["disable"]).arg(&crate_dir);
    let printed = run(&mut cmd);
    assert!(
        printed.contains("Off: count runs in the original again"),
        "{printed}"
    );
    assert!(!printed.contains("words"), "{printed}");
    assert_eq!(std::fs::read(&file).unwrap(), before);

    // The JSON form reports the same list.
    enable::enable_only(&crate_dir, Some(&["count".into()]), &[]).unwrap();
    let mut cmd = Command::new(bin);
    cmd.args(["disable", "--json"]).arg(&crate_dir);
    let printed = run(&mut cmd);
    let json: serde_json::Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(json["functions"], serde_json::json!(["count"]), "{printed}");
    assert_eq!(json["on"], false, "{printed}");
    assert_eq!(std::fs::read(&file).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disable_after_enable_only_work_does_not_report_old() {
    // The Python block itself says `"old"` (`mode == "old"`), so an export of that
    // name is only on when it is in the block's own list of names.
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-work-old-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("pyproject.toml"),
        "[project]\nname = \"work\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("work.py"),
        "def work(text: str) -> str:\n    return text.upper()\n\ndef old(text: str) -> str:\n    return text\n",
    )
    .unwrap();
    let crate_dir = root.join("rust/work-rs");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "work.py",
        kind: None,
        out: Some(crate_dir.clone()),
        name: Some("work-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let before = std::fs::read(root.join("work.py")).unwrap();

    let on = enable::enable_only(&crate_dir, Some(&["work".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["work"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["work"], "{off:?}");
    assert_eq!(std::fs::read(root.join("work.py")).unwrap(), before);

    let on = enable::enable_only(&crate_dir, Some(&["work".into(), "old".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["work", "old"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["work", "old"], "{off:?}");
    assert_eq!(std::fs::read(root.join("work.py")).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disable_after_enable_only_sum_sum_does_not_report_sum() {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-sum-sum-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("package.json"),
        "{\"name\":\"t\",\"version\":\"1.0.0\"}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("math.ts"),
        "export function sum(a: number, b: number): number { return a + b }\n\
         export function sum_sum(a: number, b: number): number { return a + b + a + b }\n",
    )
    .unwrap();
    let crate_dir = root.join("rust/math-rs");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "math.ts",
        kind: None,
        out: Some(crate_dir.clone()),
        name: Some("math-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let before = std::fs::read(root.join("math.ts")).unwrap();

    // `sum_sum = ...sum_sum` holds `sum = ...sum` as a substring, twice over: only the
    // complete assignment counts.
    let on = enable::enable_only(&crate_dir, Some(&["sum_sum".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["sum_sum"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["sum_sum"], "{off:?}");
    assert_eq!(std::fs::read(root.join("math.ts")).unwrap(), before);

    let on = enable::enable_only(&crate_dir, Some(&["sum".into(), "sum_sum".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["sum", "sum_sum"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["sum", "sum_sum"], "{off:?}");
    assert_eq!(std::fs::read(root.join("math.ts")).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disable_after_enable_only_a_multibyte_name_restores_the_file() {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-multibyte-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("package.json"),
        "{\"name\":\"t\",\"version\":\"1.0.0\"}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("math.ts"),
        "export function é(a: number): number { return a }\n\
         export function é_é(a: number): number { return a + a }\n",
    )
    .unwrap();
    let crate_dir = root.join("rust/math-rs");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "math.ts",
        kind: None,
        out: Some(crate_dir.clone()),
        name: Some("math-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let before = std::fs::read(root.join("math.ts")).unwrap();

    // Checking `é` against the `é_é` assignment rejects a match that starts on a
    // multibyte character; stepping over it must not slice into that character.
    let on = enable::enable_only(&crate_dir, Some(&["é_é".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["é_é"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["é_é"], "{off:?}");
    assert_eq!(std::fs::read(root.join("math.ts")).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn enable_on_a_go_crate_says_use_the_shadow_module_before_any_build() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/go");
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-switch-go-enable-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "strkit/",
        kind: None,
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
    assert_eq!(
        bridge::Manifest::load(&dir).unwrap().language,
        rust_anything::lang::Lang::Go
    );

    let bin = env!("CARGO_BIN_EXE_rust-anything");
    for extra in [
        Vec::new(),
        vec!["--force"],
        vec!["--only", "Slugify"],
        vec!["--partial"],
    ] {
        let out = Command::new(bin)
            .args(["enable"])
            .arg(&dir)
            .args(&extra)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!out.status.success(), "{stderr}");
        assert!(stderr.contains("for Go use the shadow module"), "{stderr}");
        assert!(
            stderr.contains("RUST_ANYTHING_MODE=old|shadow|new"),
            "{stderr}"
        );
        assert!(!stderr.contains("recorded cases match"), "{stderr}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_python_shadow_reports_the_keyword_arguments_of_a_mismatching_call() {
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("shadow-kwargs", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
    let package = crate_dir.join("python/dedupe_rs");
    std::fs::create_dir_all(&package).unwrap();
    // A port that answers differently from the original, so every call is a mismatch.
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    return [[\"from rust\"]]\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import dedupe_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  s.dedupe(['ab', 'ac'], limit=1)\n\
                  s.dedupe(['ab', 'ac'], 1)\n\
                  print(json.dumps(seen))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let reports: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    let reports = reports.as_array().unwrap();
    assert_eq!(reports.len(), 2, "{reports:?}");
    // Called with a keyword: the report shows it, so the call can be replayed.
    assert_eq!(reports[0]["args"], serde_json::json!([["ab", "ac"]]));
    assert_eq!(reports[0]["kwargs"], serde_json::json!({ "limit": 1 }));
    // Called by position: no `kwargs` key at all.
    assert_eq!(reports[1]["args"], serde_json::json!([["ab", "ac"], 1]));
    assert!(reports[1].get("kwargs").is_none(), "{:?}", reports[1]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_python_shadow_reports_keyword_arguments_of_methods_and_constructors_too() {
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("shadow-kwargs-class", "python");
    let crate_dir = bridged(&root, "src/textkit/stack.py", "stack-rs", &[]);
    let package = crate_dir.join("python/stack_rs");
    std::fs::create_dir_all(&package).unwrap();
    // A port that refuses a capacity of 10 and answers `push` differently.
    std::fs::write(
        package.join("__init__.py"),
        "class Stack:\n    def __init__(self, capacity=8):\n        if capacity > 5:\n            \
         raise ValueError('too big')\n\n    def push(self, item):\n        return 99\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import stack_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  s.Stack(capacity=10)\n\
                  s.Stack(capacity=3).push(item='x')\n\
                  print(json.dumps(seen))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let reports: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    let reports = reports.as_array().unwrap();
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert_eq!(reports[0]["fn"], "Stack constructor");
    assert_eq!(reports[0]["kwargs"], serde_json::json!({ "capacity": 10 }));
    assert_eq!(reports[1]["fn"], "Stack.push");
    assert_eq!(reports[1]["kwargs"], serde_json::json!({ "item": "x" }));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_python_shadow_reports_keyword_arguments_as_they_were_before_the_call() {
    let Some(python) = common::python() else {
        return;
    };
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-kw-mutate-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    // An original that changes the list it is given: the report must still show the input.
    std::fs::write(
        root.join("grow.py"),
        "def grow(items):\n    items.append('x')\n    return len(items)\n",
    )
    .unwrap();
    let crate_dir = bridged(&root, "grow.py", "grow-rs", &[]);
    let package = crate_dir.join("python/grow_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def grow(items):\n    return 99\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import grow_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  s.grow(items=[])\n\
                  print(json.dumps(seen))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let reports: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    assert_eq!(reports.as_array().unwrap().len(), 1, "{reports}");
    // `[]` as it was passed in, not `["x"]` as the original left it.
    assert_eq!(reports[0]["kwargs"], serde_json::json!({ "items": [] }));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_python_shadow_never_fails_a_call_because_a_keyword_cannot_be_encoded() {
    let Some(python) = common::python() else {
        return;
    };
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-kw-unencodable-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("grow.py"),
        "def grow(items):\n    items.append('x')\n    return len(items)\n",
    )
    .unwrap();
    let crate_dir = bridged(&root, "grow.py", "grow-rs", &[]);
    let package = crate_dir.join("python/grow_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def grow(items):\n    return 99\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    // The caller's value can be read by the function but not iterated by the shadow's encoder: the
    // shadow must still return the original's answer, and say what it could not show.
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import grow_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  class Items(list):\n    \
                      def __iter__(self):\n        \
                          raise RuntimeError('no iteration')\n\
                  result = s.grow(items=Items())\n\
                  print(json.dumps([result, seen]))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let out: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    assert_eq!(out[0], 1, "the original's answer: {out}");
    assert_eq!(out[1].as_array().unwrap().len(), 1, "{out}");
    assert_eq!(
        out[1][0]["kwargs"],
        serde_json::json!({ "items": { "$unencodable": "Items" } })
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_ruby_shadow_written_elsewhere_still_finds_the_built_extension() {
    if !common::have("ruby") {
        return;
    }
    let root = scratch("ruby-shadow-out", "ruby");
    let crate_dir = bridged(&root, "lib/textkit/nums.rb", "nums-rs", &[]);
    // `build` puts the extension in `<crate>/ruby`; a plain Ruby file stands in for it.
    let ruby_dir = crate_dir.join("ruby");
    std::fs::create_dir_all(&ruby_dir).unwrap();
    std::fs::write(
        ruby_dir.join("nums_rs_native.rb"),
        "module RustAnythingNativeNumsRs\n  def self.method_missing(_name, *_args)\n    4\n  end\n\n  \
         def self.respond_to_missing?(*)\n    true\n  end\nend\n",
    )
    .unwrap();
    let original = root.join("lib/textkit/nums.rb");
    let load = |shadow: &Path| {
        let mut cmd = Command::new("ruby");
        cmd.args([
            "-e",
            "require ARGV[0]; require ARGV[1]; puts Textkit::Nums.page_count(10, 3)",
        ])
        .arg(&original)
        .arg(shadow)
        .env_remove("RUST_ANYTHING_MODE");
        run(&mut cmd)
    };

    let native_line = |shadow: &Path| {
        std::fs::read_to_string(shadow)
            .unwrap()
            .lines()
            .find(|l| l.starts_with("require_relative"))
            .unwrap_or_default()
            .to_string()
    };

    // The default place, next to the extension: the name alone, as before.
    let default = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    assert_eq!(
        native_line(&default.path),
        "require_relative \"nums_rs_native\""
    );
    assert_eq!(load(&default.path), "4");

    // Anywhere else: where the extension is, from the shadow's own folder.
    let elsewhere = root.join("elsewhere/nums_shadow.rb");
    let out = rust_anything::shadow::shadow(&crate_dir, Some(&elsewhere)).unwrap();
    assert_eq!(
        native_line(&out.path),
        "require_relative \"../rust/nums-rs/ruby/nums_rs_native\""
    );
    assert_eq!(load(&out.path), "4");
    std::fs::remove_dir_all(root).unwrap();
}
