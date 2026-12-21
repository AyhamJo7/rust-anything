mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

const NOTES: &str = r#"import os, sqlite3, sys
db = sqlite3.connect("data/notes.db")
db.execute("create table if not exists notes (id integer primary key, body text)")
command, rest = sys.argv[1], sys.argv[2:]
if command == "note":
    db.execute("insert into notes (body) values (?)", (rest[0],))
    db.commit()
    print("saved")
elif command == "upgrade":
    db.execute("pragma user_version = 7")
    db.commit()
    print("upgraded")
elif command == "list":
    for row in db.execute("select id, body from notes order by id"):
        print(*row)
db.close()
"#;

const OTHER_HEADER: &str = r#"
if command == "note":
    with open("data/notes.db", "r+b") as f:
        f.seek(96)
        version = int.from_bytes(f.read(4), "big")
        f.seek(96)
        f.write((version + 1).to_bytes(4, "big"))
"#;

const DUMP: &str = r#"import sqlite3
for line in sqlite3.connect("data/notes.db").iterdump():
    print(line)
"#;

const COUNT: &str = r#"import sqlite3
print(sqlite3.connect("data/notes.db").execute("select count(*) from sqlite_master").fetchone()[0])
"#;

const SEED: &str = r#"import os, sqlite3
os.makedirs("data", exist_ok=True)
db = sqlite3.connect("data/notes.db")
db.execute("create table notes (id integer primary key, body text)")
db.execute("insert into notes (body) values ('milk')")
db.commit()
"#;

const INPUTS: &str = concat!(
    "{\"name\": \"list\", \"args\": [\"list\"]}\n",
    "{\"name\": \"note-tea\", \"args\": [\"note\", \"tea\"]}\n",
    "{\"name\": \"note-bread\", \"args\": [\"note\", \"bread\"]}\n",
);

fn cli(repo: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rust-anything"))
        .args(args)
        .current_dir(repo)
        .output()
        .unwrap()
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn notes(name: &str) -> Option<PathBuf> {
    if !common::have("python3") {
        return None;
    }
    let dir = std::env::temp_dir().join(format!("ra-app-dumped-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let wal = NOTES
        .replace(
            "command, rest",
            "if sys.argv[1] == 'note':\n    db.execute('pragma journal_mode=wal')\ncommand, rest",
        )
        .replace("db.close()\n", "sys.stdout.flush()\nos._exit(0)\n");
    for (path, text) in [
        ("notes.py", NOTES.to_string()),
        ("header.py", format!("{NOTES}{OTHER_HEADER}")),
        (
            "wrong.py",
            NOTES.replace("(rest[0],)", "(rest[0].upper(),)"),
        ),
        (
            "none.py",
            NOTES.replace(
                "    db.execute(\"insert into notes (body) values (?)\", (rest[0],))\n",
                "",
            ),
        ),
        (
            "elsewhere.py",
            NOTES.replace(
                "data/notes.db\")",
                "data/notes.db\" if sys.argv[1] == \"list\" else \":memory:\")",
            ),
        ),
        ("wal.py", wal),
        ("dump.py", DUMP.to_string()),
        ("count.py", COUNT.to_string()),
        ("seed.py", SEED.to_string()),
        ("inputs.jsonl", INPUTS.to_string()),
    ] {
        std::fs::write(dir.join(path), text).unwrap();
    }
    let seeded = Command::new("python3")
        .arg("seed.py")
        .current_dir(&dir)
        .status()
        .unwrap();
    assert!(seeded.success());
    Some(dir)
}

fn record(repo: &Path, options: &[&str]) -> Output {
    let args = [
        &[
            "app",
            "record",
            ".",
            "--json",
            "--no-traps",
            "--inputs",
            "inputs.jsonl",
            "--fresh",
            "data",
        ],
        options,
        &["--", "python3", "notes.py"],
    ]
    .concat();
    cli(repo, &args)
}

fn recorded(out: &Output) -> Value {
    assert!(out.status.success(), "{}", said(out));
    serde_json::from_slice(&out.stdout).unwrap()
}

fn replay(repo: &Path, build: &str) -> Value {
    let out = cli(
        repo,
        &[
            "app",
            "replay",
            ".",
            "--json",
            "--build",
            &format!("python3 {build}"),
        ],
    );
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", said(&out)))
}

fn failing(outcome: &Value) -> Vec<(String, Vec<String>)> {
    outcome["failures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let fields = f["problems"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p["field"].as_str().unwrap().replace('\\', "/"))
                .collect();
            (f["case"].as_str().unwrap().to_string(), fields)
        })
        .collect()
}

fn both_notes(field: &str) -> Vec<(String, Vec<String>)> {
    ["note-bread", "note-tea"]
        .map(|case| (case.to_string(), vec![field.to_string()]))
        .to_vec()
}

const BY_CONTENT: [&str; 4] = ["--db-dump", "python3 dump.py", "--dumped", "data/notes.db"];

#[test]
fn the_same_rows_under_another_sqlite_header_pass_only_when_the_file_is_dumped() {
    let Some(repo) = notes("header") else {
        return;
    };
    recorded(&record(&repo, &BY_CONTENT[..2]));
    assert_eq!(
        failing(&replay(&repo, "header.py")),
        both_notes("file data/notes.db")
    );

    let outcome = recorded(&record(&repo, &BY_CONTENT));
    assert_eq!(
        outcome["dumped"],
        json!([{ "path": "data/notes.db", "written": 2 }]),
        "{outcome}"
    );
    assert_eq!(outcome["unstable"], json!([]), "{outcome}");
    for build in ["notes.py", "header.py", "wal.py"] {
        let same = replay(&repo, build);
        assert!(failing(&same).is_empty(), "{build}: {same}");
        assert_eq!(same["passed"], 3, "{build}: {same}");
        assert_eq!(same["dumped"], json!(["data/notes.db"]), "{same}");
    }
    let shown = said(&cli(
        &repo,
        &["app", "replay", ".", "--build", "python3 header.py"],
    ));
    let line =
        "Not compared byte for byte: data/notes.db (--dumped). --db-dump compares the content.";
    assert!(shown.contains(line), "{shown}");
    let report = std::fs::read_to_string(repo.join("rust/app-cases/replay-report.md")).unwrap();
    assert!(report.contains(line), "{report}");
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_wrong_row_and_a_missing_row_fail_on_the_dump() {
    let Some(repo) = notes("wrong") else {
        return;
    };
    recorded(&record(&repo, &BY_CONTENT));
    assert_eq!(failing(&replay(&repo, "wrong.py")), both_notes("effects"));
    for build in ["none.py", "elsewhere.py"] {
        let fields: Vec<_> = failing(&replay(&repo, build));
        assert_eq!(fields.len(), 2, "{build}: {fields:?}");
        assert!(
            fields
                .iter()
                .all(|(_, f)| f.contains(&"effects".to_string())),
            "{build}: {fields:?}"
        );
    }
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_dump_that_does_not_show_the_rows_of_the_file_is_refused() {
    let Some(repo) = notes("blind") else {
        return;
    };
    for dump in ["echo ok", "ls data", "python3 count.py"] {
        let out = record(&repo, &["--db-dump", dump, "--dumped", "data/notes.db"]);
        let text = said(&out);
        assert!(!out.status.success(), "{dump}: {text}");
        assert!(
            text.contains("does not show what changed in data/notes.db"),
            "{dump}: {text}"
        );
        assert!(!repo.join("rust/app-cases").exists(), "{dump}");
    }
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_write_the_dump_does_not_show_is_named() {
    let Some(repo) = notes("unseen") else {
        return;
    };
    std::fs::write(
        repo.join("inputs.jsonl"),
        format!("{INPUTS}{{\"name\": \"upgrade\", \"args\": [\"upgrade\"]}}\n"),
    )
    .unwrap();
    let outcome = recorded(&record(&repo, &BY_CONTENT));
    assert_eq!(
        outcome["dumped"],
        json!([{ "path": "data/notes.db", "written": 3, "dump_unchanged": ["upgrade"] }]),
        "{outcome}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_dumped_path_that_cannot_be_judged_is_refused() {
    let Some(repo) = notes("refused") else {
        return;
    };
    for (options, why) in [
        (&["--dumped", "data/notes.db"][..], "--db-dump"),
        (
            &["--db-dump", "python3 dump.py", "--dumped", "../notes.db"],
            "relative path",
        ),
        (
            &[
                "--db-dump",
                "python3 dump.py",
                "--dumped",
                "data/notes.db",
                "--http",
            ],
            "a server",
        ),
    ] {
        let out = record(&repo, options);
        let text = said(&out);
        assert!(
            !out.status.success() && text.contains(why),
            "{options:?}: {text}"
        );
    }
    std::fs::write(
        repo.join("notes.py"),
        "import sys\nif sys.argv[1] == 'note':\n    open('data/notes.db', 'w').write(sys.argv[2])\n",
    )
    .unwrap();
    let out = record(
        &repo,
        &[
            "--db-dump",
            "cat data/notes.db",
            "--dumped",
            "data/notes.db",
        ],
    );
    let text = said(&out);
    assert!(
        !out.status.success() && text.contains("is not a SQLite file"),
        "{text}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn the_setting_is_kept_until_it_is_cleared() {
    let Some(repo) = notes("kept") else {
        return;
    };
    recorded(&record(&repo, &BY_CONTENT));
    let again = recorded(&record(&repo, &[]));
    assert_eq!(again["dumped"][0]["path"], "data/notes.db", "{again}");
    assert!(failing(&replay(&repo, "header.py")).is_empty());

    let config = repo.join("rust/app-cases/rust-anything.json");
    let saved = std::fs::read_to_string(&config).unwrap();
    let mut without: Value = serde_json::from_str(&saved).unwrap();
    without["effects"]
        .as_object_mut()
        .unwrap()
        .remove("db_dump");
    std::fs::write(&config, without.to_string()).unwrap();
    let out = cli(&repo, &["app", "replay", "."]);
    assert!(
        !out.status.success() && said(&out).contains("--db-dump"),
        "{}",
        said(&out)
    );
    std::fs::write(&config, saved).unwrap();

    let cleared = recorded(&record(&repo, &["--no-dumped"]));
    assert!(cleared["dumped"].is_null(), "{cleared}");
    assert_eq!(
        failing(&replay(&repo, "header.py")),
        both_notes("file data/notes.db")
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_dump_that_only_works_after_the_write_has_to_show_the_rows() {
    let Some(repo) = notes("created") else {
        return;
    };
    std::fs::remove_file(repo.join("data/notes.db")).unwrap();
    std::fs::write(repo.join("data/readme.txt"), "notes\n").unwrap();
    let rows = "import sqlite3\nrows = sqlite3.connect('data/notes.db').execute('select * from notes').fetchall()\n";
    std::fs::write(repo.join("ready.py"), format!("{rows}print('ready')\n")).unwrap();
    std::fs::write(repo.join("rows.py"), format!("{rows}print(rows)\n")).unwrap();
    let out = record(
        &repo,
        &["--db-dump", "python3 ready.py", "--dumped", "data/notes.db"],
    );
    let text = said(&out);
    assert!(
        !out.status.success() && text.contains("does not show what changed in data/notes.db"),
        "{text}"
    );
    recorded(&record(
        &repo,
        &["--db-dump", "python3 rows.py", "--dumped", "data/notes.db"],
    ));
    assert_eq!(failing(&replay(&repo, "wrong.py")), both_notes("effects"));
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_dump_that_only_shows_the_time_is_refused() {
    let Some(repo) = notes("time") else {
        return;
    };
    std::fs::write(
        repo.join("when.py"),
        "import datetime\nprint(datetime.datetime.now().isoformat())\n",
    )
    .unwrap();
    for options in [&["--normalize", "timestamps"][..], &[]] {
        let dump = ["--db-dump", "python3 when.py", "--dumped", "data/notes.db"];
        let out = record(&repo, &[&dump[..], options].concat());
        let text = said(&out);
        assert!(
            !out.status.success() && text.contains("does not show what changed in data/notes.db"),
            "{options:?}: {text}"
        );
    }
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_wrong_row_is_found_before_two_mebibytes_of_other_output() {
    let Some(repo) = notes("large") else {
        return;
    };
    std::fs::write(
        repo.join("long.py"),
        format!("{DUMP}for _ in range(2 << 14):\n    print('-' * 63)\n"),
    )
    .unwrap();
    recorded(&record(
        &repo,
        &["--db-dump", "python3 long.py", "--dumped", "data/notes.db"],
    ));
    assert_eq!(failing(&replay(&repo, "wrong.py")), both_notes("effects"));
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_case_without_a_recorded_dump_is_still_compared_byte_for_byte() {
    let Some(repo) = notes("undumped") else {
        return;
    };
    recorded(&record(&repo, &[]));
    let config = repo.join("rust/app-cases/rust-anything.json");
    let mut saved: Value =
        serde_json::from_str(&std::fs::read_to_string(&config).unwrap()).unwrap();
    saved["effects"] = json!({ "db_dump": "python3 dump.py", "dumped": ["data/notes.db"] });
    std::fs::write(&config, saved.to_string()).unwrap();
    assert_eq!(
        failing(&replay(&repo, "header.py")),
        both_notes("file data/notes.db")
    );
    std::fs::remove_dir_all(&repo).unwrap();
}
