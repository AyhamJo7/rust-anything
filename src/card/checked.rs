use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::bridge::Manifest;
use crate::evidence::{Level, Next, SavedClaim};
use crate::fuzz::OriginalNow;
use crate::gate_answer::{self, Answer};
use crate::harness::DiffOutcome;
use crate::recording::{self, Loosening};
use crate::walk::Canonical;

#[derive(Debug, Default, Serialize)]
pub struct Checked {
    pub gate: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    pub verdict: String,
    pub claims: Vec<SavedClaim>,
    pub rests_on: Vec<String>,
    pub not_known: Vec<NotKnown>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotKnown {
    pub what: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub then: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct Data {
    pub cases: usize,
    pub generated: usize,
    pub supplied: usize,
    pub unknown_source: usize,
    pub accepted_differences: usize,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub personal_data: BTreeMap<crate::personal_data::Kind, usize>,
}

#[derive(Deserialize)]
struct Receipt {
    at: String,
    passed: bool,
    failed: Vec<String>,
    answer: Answer,
    claims_schema: String,
    claims: Vec<SavedClaim>,
    progress: Option<Progress>,
    held_out: Option<crate::gate::HeldOutCounts>,
    original: Option<OriginalNow>,
}

#[derive(Deserialize)]
struct Progress {
    known_failing: usize,
}

impl Receipt {
    fn holds_together(&self) -> bool {
        self.claims_schema == crate::evidence::SCHEMA
            && !self.claims.is_empty()
            && self.passed == self.failed.is_empty()
            && (self.passed || self.answer != Answer::Matches)
            && self.claims.iter().all(SavedClaim::is_plausible)
    }
}

pub(super) fn checked(
    dir: &Path,
    m: &Manifest,
    port: &str,
    cases: usize,
    diff: &DiffOutcome,
    node_args: &[String],
) -> Checked {
    let root = m.root.canonical().unwrap_or_else(|_| m.root.clone());
    let shown = |step: &Next| {
        step.command(&root)
            .filter(|_| step.argv.as_ref().is_some_and(|argv| inside(argv, &root)))
    };
    let gate = format!(
        "rust-anything gate {}",
        crate::app::cli_path(dir.strip_prefix(&root).unwrap_or(dir))
    );
    let run_gate = |what: &str, why: &str| NotKnown {
        what: what.into(),
        why: Some(why.into()),
        command: Some(gate.clone()),
        then: Some("make this report again".into()),
    };
    let rerun = crate::app::code_span(&gate);
    let mut out = Checked::default();
    let saved = node_args
        .is_empty()
        .then(|| crate::confidence::gate_receipt(dir, m, cases))
        .flatten();
    match saved.map(Receipt::deserialize) {
        Some(Ok(r)) if r.holds_together() => {
            let known = r.progress.as_ref().map_or(0, |p| p.known_failing);
            let accepted = diff.accepted + r.held_out.as_ref().map_or(0, |h| h.accepted);
            out.gate = "current";
            if r.passed && diff.failed > known {
                out.verdict = format!(
                    "The gate passed on {}, but this report's own replay found {} that {}: the \
                     two do not agree, so run {rerun} again.",
                    day(&r.at),
                    crate::report::count(diff.failed, "case"),
                    if diff.failed == 1 {
                        "differs"
                    } else {
                        "differ"
                    }
                );
            } else {
                out.verdict = format!(
                    "{} Gate of {}.",
                    gate_answer::saved_verdict(
                        r.answer,
                        accepted,
                        known,
                        &r.failed,
                        r.original.as_ref()
                    ),
                    day(&r.at)
                );
            }
            out.at = Some(r.at);
            let (unknown, known): (Vec<_>, Vec<_>) = r
                .claims
                .into_iter()
                .partition(|c| c.level == Level::Unknown);
            for what in known.iter().chain(&unknown).flat_map(|c| &c.rests_on) {
                let what = gate_answer::assumed(what);
                if !out.rests_on.contains(&what) {
                    out.rests_on.push(what);
                }
            }
            for c in &unknown {
                let reason = c.reason.clone().unwrap_or_default();
                let step = gate_answer::step(&c.id, &c.scope, &reason, dir, Some(m));
                out.not_known.push(NotKnown {
                    what: gate_answer::saved_phrase(c),
                    why: c.reason.clone(),
                    command: step.as_ref().and_then(&shown),
                    then: step.map(|s| s.why),
                });
            }
            out.claims = known;
        }
        Some(_) => {
            out.gate = "unreadable";
            out.verdict = format!(
                "The saved gate result does not hold together, so nothing is taken from it. Run \
                 {rerun} again."
            );
            out.not_known
                .push(run_gate("everything the gate checks", "no result to read"));
        }
        None if !node_args.is_empty() => {
            out.gate = "other_arguments";
            out.verdict = format!(
                "This report ran with Node arguments of its own. A gate result is kept only for a \
                 run without them, so none is used here. Run {rerun}, then make the report \
                 without them."
            );
            out.not_known.push(NotKnown {
                then: Some("make this report again without the Node arguments".into()),
                ..run_gate(
                    "new inputs, the static rules and everything else the gate checks",
                    "no gate result for these Node arguments",
                )
            });
        }
        None => {
            let of_this_port = crate::state::load::<Value>(dir, crate::state::LAST_GATE)
                .is_some_and(|g| g["port"] == port && g["schema"] == crate::state::schema("gate"));
            out.gate = if of_this_port { "stale" } else { "not_run" };
            out.verdict = if of_this_port {
                format!(
                    "The gate ran for this version of the port, but with another build, \
                     toolchain or rust-anything, so its result is not used here. Run {rerun} \
                     again."
                )
            } else {
                format!("The gate has not run for this version of the port. Run {rerun}.")
            };
            if let Some(logged) = crate::audit::last_gate_elsewhere(dir, &root, port) {
                let _ = write!(out.verdict, " {}", logged.sentence(port));
            }
            out.not_known.push(run_gate(
                "new inputs, the static rules and everything else the gate checks",
                "no gate result for this version",
            ));
        }
    }
    let compared = Loosening::read(dir);
    if compared.unchecked_messages > 0 {
        let step = (!m.no_messages)
            .then(|| recording::record_again(dir, Some("--messages")))
            .flatten()
            .map(|argv| Next::run(argv, "compare again"));
        out.not_known.push(NotKnown {
            what: format!(
                "what {} said, compared by class only",
                crate::report::count(compared.unchecked_messages, "recorded error")
            ),
            why: None,
            command: step.as_ref().and_then(&shown),
            then: step.map(|s| s.why),
        });
    }
    if compared.dropped > 0 {
        out.not_known.push(NotKnown {
            what: format!(
                "{} that `record` could not record",
                crate::report::count(compared.dropped, "input")
            ),
            why: None,
            command: None,
            then: Some("look at them: nothing was compared there".into()),
        });
    }
    out
}

fn inside(argv: &[String], root: &Path) -> bool {
    argv.iter().all(|arg| {
        let value = arg.split_once('=').map_or(arg.as_str(), |(_, v)| v);
        !Path::new(value).is_absolute() || (value == arg && Path::new(value).starts_with(root))
    })
}

fn day(at: &str) -> &str {
    at.get(..10).unwrap_or("an unknown date")
}

pub(super) fn data(dir: &Path, accepted_differences: usize) -> anyhow::Result<Data> {
    let cases = crate::cases::read(dir)?;
    let kept = recording::sources_kept(dir);
    let mut out = Data {
        cases: cases.len(),
        accepted_differences,
        ..Default::default()
    };
    for case in &cases {
        if crate::personal_data::supplied(case) {
            out.supplied += 1;
        } else if recording::source_kind(case.get(recording::FROM), kept) == "unknown" {
            out.unknown_source += 1;
        } else {
            out.generated += 1;
        }
    }
    out.personal_data = crate::personal_data::in_cases(&cases)
        .map(|found| found.kinds)
        .unwrap_or_default();
    Ok(out)
}

pub(super) fn markdown(out: &mut String, checked: &Checked, data: &Data, shows_examples: bool) {
    let plain = |text: &str| gate_answer::plain(&text.replace(char::is_control, " "));
    let _ = writeln!(out, "### What was checked\n\n{}\n", checked.verdict);
    if !checked.claims.is_empty() {
        out.push_str("| What | Result | How it is known |\n| --- | --- | --- |\n");
        for c in &checked.claims {
            let mut what = plain(&gate_answer::saved_phrase(c));
            if let Some(i) = c.inputs.as_ref().filter(|_| c.id == "held-out")
                && let Some(seed) = i.seed
            {
                let _ = write!(what, " ({}, seed {seed})", plain(&i.source));
            }
            let _ = writeln!(
                out,
                "| {what} | {} | {} |",
                c.outcome.word(),
                c.level.word()
            );
        }
        out.push('\n');
    }
    if !checked.rests_on.is_empty() {
        let rests: Vec<String> = checked.rests_on.iter().map(|r| plain(r)).collect();
        let _ = writeln!(out, "Rests on: {}.\n", rests.join(", "));
    }
    out.push_str("### Not known\n\n");
    for n in &checked.not_known {
        let _ = write!(out, "- {}", plain(&n.what));
        if let Some(why) = &n.why {
            let _ = write!(out, ": {}", plain(why));
        }
        out.push('.');
        if let Some(command) = &n.command {
            let _ = write!(out, " Run {}", crate::app::code_span(command));
            if let Some(then) = &n.then {
                let _ = write!(out, ": {}", plain(then));
            }
            out.push('.');
        } else if let Some(then) = &n.then {
            let _ = write!(out, " For a person: {}.", plain(then));
        }
        out.push('\n');
    }
    out.push_str(
        "- Inputs nobody recorded or generated, and how often callers reach them.\n\n### Data\n\n",
    );
    let mut sources = Vec::new();
    for (n, what) in [
        (data.generated, "were generated"),
        (data.supplied, "came from a person, a test or traffic"),
        (data.unknown_source, "have no recorded source"),
    ] {
        if n > 0 {
            sources.push(format!("{n} {what}"));
        }
    }
    let _ = writeln!(
        out,
        "- `cases.jsonl` holds the inputs and the original's answers of {}: {}. It is meant to \
         be committed, so whoever can read the repository can read them.",
        crate::report::count(data.cases, "recorded case"),
        sources.join(", ")
    );
    if data.accepted_differences > 0 {
        let _ = writeln!(
            out,
            "- `{}` holds the inputs of {}.",
            recording::KNOWN_DIFFS,
            crate::report::count(data.accepted_differences, "accepted difference")
        );
    }
    if !data.personal_data.is_empty() {
        let kinds: Vec<String> = data
            .personal_data
            .iter()
            .map(|(kind, n)| format!("{} in {}", kind.name(), crate::report::count(*n, "case")))
            .collect();
        let _ = writeln!(
            out,
            "- **Supplied inputs hold what looks like personal data or a key:** {}. If it is \
             real, replace it with made-up values and record again.",
            kinds.join(", ")
        );
    }
    out.push_str(if shows_examples {
        "- The remaining differences on this page show example values."
    } else {
        "- No recorded input is shown on this page."
    });
    out.push_str(
        " rust-anything uploads nothing; what a coding agent sent to its model is not known \
         here.\n\n",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_backtick_in_the_crate_folder_stays_in_the_commands() {
        let root = crate::app::temp_dir("card-backtick")
            .unwrap()
            .canonicalize()
            .unwrap();
        let dir = root.join("rust/a`b");
        std::fs::create_dir_all(&dir).unwrap();
        let m: Manifest = serde_json::from_value(serde_json::json!({
            "schema": crate::bridge::SCHEMA, "root": root, "unit": "a.ts", "kind": "napi",
            "crate_name": "a", "exports": [],
        }))
        .unwrap();
        let found = checked(&dir, &m, "p", 0, &DiffOutcome::default(), &[]);
        std::fs::remove_dir_all(&root).unwrap();
        let mut page = String::new();
        markdown(&mut page, &found, &Data::default(), false);
        let command = "`` rust-anything gate 'rust/a`b' ``";
        assert_eq!(page.matches(command).count(), 2, "{page}");
    }

    #[test]
    fn a_command_with_a_path_outside_the_repository_is_not_put_on_the_page() {
        let root = std::path::absolute("repo").unwrap();
        let own = root.join("rust/a-rs").to_string_lossy().into_owned();
        let other = std::path::absolute("elsewhere.jsonl").unwrap();
        let other = other.to_string_lossy().into_owned();
        let argv = |extra: &[String]| {
            let mut argv = vec!["rust-anything".to_string(), "record".into()];
            argv.extend(extra.iter().cloned());
            argv
        };
        assert!(inside(&argv(std::slice::from_ref(&own)), &root));
        assert!(!inside(
            &argv(&["--inputs".into(), other.clone(), own.clone()]),
            &root
        ));
        assert!(!inside(&argv(&[format!("--inputs={other}"), own]), &root));
    }
}
