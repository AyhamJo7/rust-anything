mod common;

use std::process::Command;

use percent_encoding::percent_decode_str;
use serde_json::Value;

fn project(tag: &str, risky: bool) -> common::Scratch {
    let root = common::Scratch::unique(tag);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("package.json"),
        r#"{"name":"sample","type":"module","exports":"./src/risky é.ts"}"#,
    )
    .unwrap();
    let source = if risky {
        "export function cut(s: string) { return s.slice(1) + s.slice(2) + s.substring(3) + \"SECRET-looking-value-2783\"; }\n"
    } else {
        "export function greet(name: string) { return `hello ${name}`; }\n"
    };
    std::fs::write(root.join("src/risky é.ts"), source).unwrap();
    root
}

fn run(root: &std::path::Path) -> (Value, String, String) {
    let out = common::cli()
        .args(["analyze", "--sarif"])
        .arg(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    (serde_json::from_str(&text).unwrap(), text, stderr)
}

fn run_json(root: &std::path::Path) -> Value {
    let out = common::cli()
        .args(["analyze", "--json"])
        .arg(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn driver(sarif: &Value) -> &Value {
    &sarif["runs"][0]["tool"]["driver"]
}

fn results(sarif: &Value) -> &[Value] {
    sarif["runs"][0]["results"].as_array().unwrap()
}

#[test]
fn exports_advisories_with_resolvable_rules_and_safe_locations() {
    let root = project("ra sarif é", true);
    let (sarif, text, stderr) = run(&root);
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(sarif["version"], "2.1.0");
    assert_eq!(
        sarif["$schema"],
        "https://json.schemastore.org/sarif-2.1.0.json"
    );
    assert_eq!(sarif["runs"].as_array().unwrap().len(), 1);
    assert_eq!(driver(&sarif)["name"], "rust-anything");
    assert!(driver(&sarif)["version"].as_str().is_some());
    assert_eq!(
        driver(&sarif)["informationUri"],
        "https://github.com/erkamyaman/rust-anything"
    );

    let rules = driver(&sarif)["rules"].as_array().unwrap();
    let ids: Vec<_> = rules
        .iter()
        .map(|rule| rule["id"].as_str().unwrap())
        .collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted);
    assert!(rules.iter().all(|rule| {
        rule["help"]["text"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    }));
    assert!(!results(&sarif).is_empty());
    for result in results(&sarif) {
        let index = result["ruleIndex"].as_u64().unwrap() as usize;
        assert_eq!(result["ruleId"], rules[index]["id"]);
        assert_eq!(result["level"], "note");
        assert!(
            result["message"]["text"]
                .as_str()
                .unwrap()
                .contains("Migration advisory")
        );
        let physical = &result["locations"][0]["physicalLocation"];
        assert!(physical["artifactLocation"].get("uriBaseId").is_none());
        assert_eq!(physical["artifactLocation"]["uri"], "src/risky%20%C3%A9.ts");
        let line = physical["region"]["startLine"].as_u64().unwrap() as usize;
        assert!(line >= 1);
        let source = std::fs::read_to_string(root.join("src/risky é.ts")).unwrap();
        assert!(source.lines().nth(line - 1).unwrap().contains(".slice("));
    }
    assert!(!text.contains("snippet"));
    assert!(!text.contains("originalUriBaseIds"));
    assert!(!text.contains("SECRET-looking-value-2783"));
    assert!(!text.contains(&root.display().to_string()));
    assert!(text.contains("3 occurrences with 1 sampled location"));

    let json = run_json(&root);
    let mut json_samples: Vec<String> = json["units"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|unit| unit["risks"].as_array().unwrap())
        .flat_map(|risk| risk["samples"].as_array().unwrap())
        .map(|sample| sample.as_str().unwrap().to_string())
        .collect();
    let mut sarif_samples: Vec<String> = results(&sarif)
        .iter()
        .map(|result| {
            let physical = &result["locations"][0]["physicalLocation"];
            let path = percent_decode_str(physical["artifactLocation"]["uri"].as_str().unwrap())
                .decode_utf8()
                .unwrap();
            format!("{path}:{}", physical["region"]["startLine"])
        })
        .collect();
    json_samples.sort();
    sarif_samples.sort();
    assert_eq!(sarif_samples, json_samples);
}

#[test]
fn prefixes_locations_from_analyzed_subfolder_to_the_git_root() {
    if !common::have("git") {
        return;
    }
    let repo = common::Scratch::unique("ra-sarif-repo");
    let root = repo.join("apps/port me");
    std::fs::create_dir_all(&root).unwrap();
    let project = project("ra-sarif-staged-project", true);
    std::fs::rename(project.join("package.json"), root.join("package.json")).unwrap();
    std::fs::rename(project.join("src"), root.join("src")).unwrap();
    let mut git = Command::new("git");
    for moved in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_NAMESPACE",
        "GIT_PREFIX",
    ] {
        git.env_remove(moved);
    }
    let init = git.args(["init", "-q"]).arg(&*repo).output().unwrap();
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );

    let (sarif, _, stderr) = run(&root);
    assert!(stderr.is_empty(), "{stderr}");
    assert!(!results(&sarif).is_empty());
    for result in results(&sarif) {
        assert_eq!(
            result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
            "apps/port%20me/src/risky%20%C3%A9.ts"
        );
    }
}

#[test]
fn no_risks_is_a_valid_run_with_empty_rules_and_results() {
    let root = project("ra-sarif-empty", false);
    let (sarif, _, stderr) = run(&root);
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(driver(&sarif)["rules"], serde_json::json!([]));
    assert!(results(&sarif).is_empty());
}

#[test]
fn no_source_warning_is_on_stderr_and_in_sarif() {
    let root = common::Scratch::unique("ra-sarif-no-source");
    std::fs::write(root.join("README.md"), "nothing to port\n").unwrap();

    let (sarif, text, stderr) = run(&root);
    let warning = "no source files of a supported language";
    assert!(stderr.contains(warning), "{stderr}");
    let invocation = &sarif["runs"][0]["invocations"][0];
    assert_eq!(invocation["executionSuccessful"], true);
    let notifications = invocation["toolExecutionNotifications"].as_array().unwrap();
    assert_eq!(notifications.len(), 1);
    assert_eq!(notifications[0]["level"], "warning");
    assert_eq!(
        notifications[0]["message"]["text"],
        rust_anything::analyze::NO_SOURCE
    );
    assert!(!text.contains(&root.display().to_string()));
}

#[test]
fn sarif_conflicts_with_json_and_whole_app() {
    for other in ["--json", "--whole-app"] {
        let out = common::cli()
            .args(["analyze", "--sarif", other])
            .output()
            .unwrap();
        assert!(!out.status.success(), "{other}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("cannot be used with"),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn out_writes_sarif_instead_of_stdout() {
    let root = project("ra-sarif-out", true);
    let path = root.join("analysis.sarif");
    let out = common::cli()
        .args(["analyze", "--sarif", "--out"])
        .arg(&path)
        .arg(&*root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(saved["version"], "2.1.0");
}
