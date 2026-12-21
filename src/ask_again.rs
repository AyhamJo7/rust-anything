//! `drift`: asks the original every recorded input again and shows each answer that is different
//! now, with the old one and which of the two the built port gives. [`crate::drift`] is `app
//! drift`, the same question for the recorded cases of a whole CLI or server.

use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::Value;

use crate::bridge::Manifest;
use crate::fuzz::{self, AskOptions, AskedAgain, Moved};
use crate::report::count;

/// How many cases the text and the MCP tool show unless all are asked for.
pub const SHOWN: usize = 20;

const OLD_RECORDER: &str = "an older rust-anything made this recording and may have written an \
                            answer another way, so a difference here can come from the tool and \
                            not from the original";

const ANSWER: [&str; 11] = [
    "ok",
    "error",
    "error_type",
    "panic",
    "sentinel",
    "results",
    "args_after",
    "kwargs_after",
    "stdout",
    "stdout_empty",
    "output",
];

pub struct Options<'a> {
    pub crate_dir: &'a Path,
    pub resolve_from: Option<&'a Path>,
    pub node_args: &'a [String],
    pub sandbox: bool,
}

#[derive(Debug, Serialize)]
pub struct Case {
    /// Its line in `cases.jsonl`, from 1.
    pub case_number: usize,
    #[serde(rename = "fn")]
    pub function: String,
    pub args: Value,
    /// `changed`, or `unstable` when two runs now gave two answers.
    pub verdict: &'static str,
    pub was: Value,
    /// `null` when the original gave no answer (too slow, or it ended).
    pub now: Value,
    /// The answer of the second run, for an unstable case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub then: Option<Value>,
    /// Which answer the built port gives: `old`, `new`, `neither`, or `both` when the settings of
    /// the comparison accept either.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub schema: String,
    /// An answer the original gave twice now is not the recorded one.
    pub drifted: bool,
    pub recorded: usize,
    pub asked: usize,
    pub changed: usize,
    pub unstable: usize,
    pub cases: Vec<Case>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port_not_checked: Option<String>,
    /// Why the recording cannot be trusted as it is, as `diff` says it.
    pub recording_problems: Vec<String>,
    pub notes: Vec<String>,
}

impl Outcome {
    pub fn clean(&self) -> bool {
        self.changed + self.unstable == 0
    }
}

pub fn drift(opts: &Options) -> Result<Outcome> {
    let manifest = Manifest::load(opts.crate_dir)?;
    let AskedAgain {
        cases: recorded,
        asked,
        recheck,
        port,
    } = fuzz::ask_again(
        &AskOptions {
            crate_dir: opts.crate_dir,
            resolve_from: opts.resolve_from,
            node_args: opts.node_args,
            sandbox: opts.sandbox,
            limit: None,
        },
        true,
    )?;
    if asked.is_empty() {
        bail!(
            "none of the {} in {} is of a function this crate ports, so nothing was asked: run \
             `rust-anything record {}`",
            count(recorded, "recorded case"),
            opts.crate_dir.display(),
            crate::app::cli_path(opts.crate_dir)
        );
    }
    let recheck = recheck.context("the original was stopped before it answered every input")?;
    let (answers, port_not_checked) = match port {
        None => (None, None),
        Some(Ok(answers)) => (Some(answers), None),
        Some(Err(e)) => (None, Some(format!("{e:#}"))),
    };
    let (mut changed, unstable): (Vec<&Moved>, Vec<&Moved>) =
        recheck.moved.iter().partition(|m| m.steady);
    let counts = (changed.len(), unstable.len());
    changed.extend(unstable);
    let cases = changed
        .into_iter()
        .map(|m| {
            let case = &asked[m.at];
            let (target, args) = fuzz::case_mismatch_input(&case.recorded);
            Case {
                case_number: case.line + 1,
                function: target.as_str().unwrap_or_default().to_string(),
                args: args.into_owned(),
                verdict: if m.steady { "changed" } else { "unstable" },
                was: answer(Some(&case.recorded)),
                now: answer(recheck.now[m.at].as_ref()),
                then: (!m.steady).then(|| answer(m.then.as_ref())),
                port: answers
                    .as_ref()
                    .filter(|_| m.steady)
                    .and_then(|a| a.gives(case.line)),
            }
        })
        .collect();
    let verified = crate::recording::verify(
        opts.crate_dir,
        &manifest,
        crate::recording::VerifyOptions {
            runtime: true,
            ..Default::default()
        },
    );
    let mut notes = verified.notes;
    if verified.legacy && counts.0 > 0 {
        notes.insert(0, OLD_RECORDER.into());
    }
    Ok(Outcome {
        schema: crate::state::schema("drift"),
        drifted: counts.0 > 0,
        recorded,
        asked: asked.len(),
        changed: counts.0,
        unstable: counts.1,
        cases,
        port_not_checked,
        recording_problems: verified.problems,
        notes,
    })
}

fn answer(case: Option<&Value>) -> Value {
    case.map_or(Value::Null, |case| {
        ANSWER
            .iter()
            .filter_map(|key| Some((key.to_string(), case.get(*key)?.clone())))
            .collect::<serde_json::Map<_, _>>()
            .into()
    })
}

fn shown(answer: &Value, other: &Value) -> String {
    let Some(parts) = answer.as_object() else {
        return "no answer (too slow, or it ended)".into();
    };
    let differs = |key: &str| other.get(key) != answer.get(key);
    let mut said: Vec<String> = parts
        .iter()
        .filter(|(key, _)| differs(key))
        .filter(|(key, _)| {
            key.as_str() != "error_type" || !differs("error") || other.get("error_type").is_some()
        })
        .map(|(key, value)| match key.as_str() {
            "ok" => value.to_string(),
            "error" => format!("throws {value}"),
            "error_type" => format!("throws a {value}"),
            "results" => value.to_string(),
            "args_after" | "kwargs_after" => format!("arguments after the call {value}"),
            _ => format!("{key} {value}"),
        })
        .collect();
    if said.is_empty() {
        said.push(match parts.get("ok") {
            Some(value) => value.to_string(),
            None => answer.to_string(),
        });
    }
    said.join(", ")
}

pub fn text(outcome: &Outcome, crate_dir: &Path, all: bool) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let dir = crate::app::quoted_cli_path(crate_dir);
    let o = outcome;
    let _ = writeln!(
        out,
        "{}",
        if o.changed > 0 {
            format!(
                "The original changed: {} of {} {} different now.",
                o.changed,
                count(o.asked, "recorded answer"),
                if o.changed == 1 { "is" } else { "are" }
            )
        } else if o.unstable > 0 {
            format!(
                "The original is unstable: it answers {} of {} differently from one run to the \
                 next. No other recorded answer changed.",
                o.unstable,
                count(o.asked, "recorded input")
            )
        } else {
            format!(
                "No recorded answer changed: the original was asked {} again.",
                count(o.asked, "recorded input")
            )
        }
    );
    if o.changed > 0 && o.unstable > 0 {
        let _ = writeln!(
            out,
            "It is also unstable on {}: two runs now gave two answers.",
            count(o.unstable, "input")
        );
    }
    let limit = if all { usize::MAX } else { SHOWN };
    for c in o.cases.iter().take(limit) {
        let args: Vec<String> = c
            .args
            .as_array()
            .into_iter()
            .flatten()
            .map(ToString::to_string)
            .collect();
        let unstable = if c.verdict == "unstable" {
            ", unstable"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "\n{}({})  (case {}{unstable})\n  was   {}\n  now   {}",
            c.function,
            args.join(", "),
            c.case_number,
            shown(&c.was, &c.now),
            shown(&c.now, &c.was)
        );
        if let Some(then) = &c.then {
            let _ = writeln!(out, "  then  {}", shown(then, &c.now));
        }
        if let Some(port) = c.port {
            let _ = writeln!(
                out,
                "  port  {}",
                match port {
                    "old" => "still gives the old answer",
                    "new" => "already gives the new answer",
                    "both" => "either answer is accepted by the comparison settings",
                    _ => "gives neither",
                }
            );
        }
    }
    if o.cases.len() > limit {
        let _ = writeln!(
            out,
            "\n{} more: `--all` prints them.",
            o.cases.len() - limit
        );
    }
    out.push('\n');
    if let Some(why) = &o.port_not_checked {
        let _ = writeln!(out, "The port was not asked: {why}");
    }
    if o.asked < o.recorded {
        let _ = writeln!(
            out,
            "Not asked: {} of functions this crate does not port.",
            count(o.recorded - o.asked, "recorded case")
        );
    }
    for problem in &o.recording_problems {
        let _ = writeln!(out, "Recording: {problem}");
    }
    for note in &o.notes {
        let _ = writeln!(out, "Note: {note}");
    }
    let _ = writeln!(
        out,
        "Only the recorded inputs were asked, so a change that none of them reaches is not shown. \
         The recording is as it was."
    );
    if o.changed > 0 {
        let _ = writeln!(
            out,
            "To follow the original, {} and then `rust-anything diff \
             {dir}`. To keep the old answers, put back what changed (the source, a package, the \
             runtime, a file it reads, the rust-anything version).",
            crate::recording::record_again_advice(crate_dir, None)
        );
    } else if o.unstable > 0 {
        let _ = writeln!(
            out,
            "If it reads the clock or random numbers, {}.",
            crate::recording::record_again_advice(crate_dir, Some("--pin-clock"))
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_answer_is_shown_by_what_differs() {
        let show = |a: Value, b: Value| shown(&answer(Some(&a)), &answer(Some(&b)));
        let ok = json!({ "fn": "f", "args": [1], "ok": "a", "post": true, "stdout": "x" });
        let other = json!({ "fn": "f", "args": [1], "ok": "b", "post": true, "stdout": "x" });
        assert_eq!(show(ok.clone(), other), "\"a\"");
        let printed = json!({ "ok": "a", "stdout": "y" });
        assert_eq!(show(printed, ok.clone()), "stdout \"y\"");
        let thrown = json!({ "error": "no", "error_type": "RangeError" });
        assert_eq!(show(thrown.clone(), ok), "throws \"no\"");
        let class = json!({ "error": "no", "error_type": "TypeError" });
        assert_eq!(show(class, thrown.clone()), "throws a \"TypeError\"");
        let both = json!({ "error": "bad", "error_type": "TypeError" });
        for (a, b, message, class) in [
            (&both, &thrown, "bad", "TypeError"),
            (&thrown, &both, "no", "RangeError"),
        ] {
            let said = show(a.clone(), b.clone());
            assert!(
                said.contains(&format!("throws \"{message}\""))
                    && said.contains(&format!("throws a \"{class}\"")),
                "{said}"
            );
        }
        assert!(shown(&answer(None), &json!({ "ok": 1 })).starts_with("no answer"));
    }
}
