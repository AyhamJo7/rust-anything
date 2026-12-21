use std::fmt::Write as _;
use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use crate::analyze::{self, Action, Status};
use crate::lang::Lang;
use crate::profile::{CodeState, MIN_RUN_MS, Report, SHORT_RUN_MS, ceiling};
use crate::ts::discover::Workspace;
use crate::walk::Canonical as _;

pub const DEFAULT_TARGET: f64 = 1.3;
const MOSTLY_WAITS_PCT: f64 = 50.0;

pub fn check_target(target: f64) -> Result<f64, String> {
    if target.is_finite() && target > 1.0 && target <= 100.0 {
        Ok(target)
    } else {
        Err("the target is a speedup above 1 and at most 100, for example 1.5".into())
    }
}

#[derive(Debug, Serialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    KeepTheOriginal,
    WorthACloserLook,
    OnlyALargerPort,
    NotEnoughEvidence,
}

impl Verdict {
    pub fn label(self) -> &'static str {
        match self {
            Verdict::KeepTheOriginal => "Keep the original",
            Verdict::WorthACloserLook => "Worth a closer look",
            Verdict::OnlyALargerPort => "Only a larger port could pay off",
            Verdict::NotEnoughEvidence => "Not enough evidence",
        }
    }
}

#[derive(Debug, Serialize, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
pub enum Class {
    Recommended,
    Experimental,
    NotMeasured,
    Unsuitable,
}

impl Class {
    pub fn label(self) -> &'static str {
        match self {
            Class::Recommended => "recommended",
            Class::Experimental => "experimental",
            Class::NotMeasured => "not measured",
            Class::Unsuitable => "unsuitable",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Candidate {
    pub name: String,
    pub file: String,
    pub line: u32,
    pub share: f64,
    pub ceiling: f64,
    pub class: Class,
    pub why: String,
    #[serde(skip)]
    reason: Option<String>,
}

pub(crate) struct Function {
    pub name: String,
    pub file: String,
    pub line: u32,
    pub share: f64,
    pub ceiling: f64,
    pub code: Option<CodeState>,
}

pub(crate) struct Measured {
    pub total_ms: f64,
    pub own_code_pct: f64,
    pub child_pct: f64,
    pub all_own_code_ceiling: Option<f64>,
    pub functions: Vec<Function>,
}

pub(crate) struct Judged {
    pub verdict: Verdict,
    pub verdict_why: String,
    pub class: Class,
    pub class_why: String,
    pub candidates: Vec<Candidate>,
}

#[derive(Debug, Serialize)]
pub struct TokenEstimate {
    pub p10: u64,
    pub p50: u64,
    pub p90: u64,
    pub passed: u32,
    pub ports: u32,
    pub basis: &'static str,
}

pub const ROUGH_TOKENS: TokenEstimate = TokenEstimate {
    p10: 340_000,
    p50: 1_100_000,
    p90: 3_900_000,
    passed: 21,
    ports: 32,
    basis: "agent ports of one function from files of 53 to 122 non-blank lines, all languages pooled, \
            recorded 2026-12-18",
};

#[derive(Debug, Serialize)]
pub struct WorthIt {
    pub schema: String,
    pub root: String,
    pub language: Lang,
    pub command: Vec<String>,
    pub at: String,
    pub commit: Option<String>,
    pub source: Option<String>,
    pub target: f64,
    pub class: Class,
    pub verdict: Verdict,
    pub why: String,
    pub total_ms: f64,
    pub own_code_pct: f64,
    pub child_pct: f64,
    pub all_own_code_ceiling: Option<f64>,
    pub best: Option<Candidate>,
    pub candidates: Vec<Candidate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens: Option<&'static TokenEstimate>,
    pub next: String,
    pub profile: Report,
}

const PRO: &str = "Rust Anything Pro turns this measurement into a realistic speedup range, the \
                   token cost and pass rate of each plan, and which unit to port first, from \
                   recorded ports: https://rustanything.ai/pro#worth-it";

pub(crate) fn source_of(root: &Path, workspace: &Workspace) -> Option<String> {
    let mut files: Vec<&str> = workspace.files.iter().map(|f| f.path.as_str()).collect();
    if files.is_empty() {
        return None;
    }
    files.sort_unstable();
    files.dedup();
    crate::contract::fingerprint(root, &files).ok()
}

pub fn source(root: &Path, lang: Lang) -> Option<String> {
    let workspace = match lang {
        Lang::Ts => crate::ts::discover::discover(root),
        _ => crate::lang::discover(lang, root),
    };
    source_of(root, &workspace.ok()?)
}

pub(crate) fn commit(root: &Path) -> Option<String> {
    crate::guard::git_line(root, &["rev-parse", "--short=7", "--verify", "HEAD"])
        .ok()
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub(crate) fn no_portable_code(units: &analyze::Summary, lang: Lang) -> Option<String> {
    (units.units > 0 && units.ready + units.caution == 0).then(|| {
        format!(
            "None of its {} can be ported: {} blocked and {} must stay in {}.",
            crate::report::count(units.units, "unit"),
            units.blocked,
            units.keep,
            lang.name()
        )
    })
}

fn candidate(f: Function, m: &Measured, target: f64) -> Candidate {
    let own = m.all_own_code_ceiling.unwrap_or(1.0);
    let Function {
        share,
        ceiling,
        code,
        ..
    } = f;
    let mut reason = None;
    let (class, why) = if m.total_ms < MIN_RUN_MS {
        (Class::NotMeasured, short_run(m.total_ms))
    } else if m.child_pct >= MOSTLY_WAITS_PCT {
        (Class::Unsuitable, waits(m.child_pct))
    } else if code.is_some_and(|c| matches!(c.status, Status::Blocked | Status::Keep)) {
        (
            Class::Unsuitable,
            format!("{share:.0}% of the run, but its code cannot be ported."),
        )
    } else if ceiling < target {
        let alone = format!("{share:.0}% of the run: alone at most {ceiling:.2}x");
        if own >= target {
            (
                Class::Experimental,
                format!(
                    "{alone}, below the {target:.2}x target. Only together with other functions \
                     could it get there."
                ),
            )
        } else {
            (
                Class::Unsuitable,
                format!(
                    "{alone}, and all of the project's own code at most {own:.2}x, below the \
                     {target:.2}x target."
                ),
            )
        }
    } else {
        let reached = format!("{share:.0}% of the run: at most {ceiling:.2}x for the whole run");
        let mut doubts = Vec::new();
        if m.total_ms < SHORT_RUN_MS {
            doubts.push(format!(
                "the run took {:.0} ms, and shares of a run under {SHORT_RUN_MS:.0} ms are not \
                 stable",
                m.total_ms
            ));
        }
        match code {
            Some(c) if c.status == Status::Caution => {
                doubts.push("`analyze` marks its code caution".into());
            }
            Some(c) if c.action == Some(Action::Record) => {}
            Some(_) => doubts.push("`analyze` says to review its code first".into()),
            None => doubts.push("its code was not analyzed".into()),
        }
        if doubts.is_empty() {
            reason = Some("`analyze` marks its code ready".into());
            (
                Class::Recommended,
                format!(
                    "{reached}, and a real port lands below that. `analyze` marks its code ready."
                ),
            )
        } else {
            let doubts = doubts.join(", and ");
            reason = Some(doubts.clone());
            (Class::Experimental, format!("{reached}, but {doubts}."))
        }
    };
    Candidate {
        name: f.name,
        file: f.file,
        line: f.line,
        share,
        ceiling,
        class,
        why,
        reason,
    }
}

fn short_run(total_ms: f64) -> String {
    format!("The run took {total_ms:.0} ms, too short to say where the time goes.")
}

fn waits(child_pct: f64) -> String {
    format!("{child_pct:.0}% of the run waits on child processes. A port does not shorten a wait.")
}

pub(crate) fn judge(mut m: Measured, target: f64, not_portable: Option<String>) -> Judged {
    let own = m.own_code_pct;
    let mut candidates: Vec<Candidate> = std::mem::take(&mut m.functions)
        .into_iter()
        .map(|f| candidate(f, &m, target))
        .collect();
    candidates.sort_by(|a, b| {
        b.ceiling
            .total_cmp(&a.ceiling)
            .then(b.share.total_cmp(&a.share))
            .then_with(|| (&a.file, a.line, &a.name).cmp(&(&b.file, b.line, &b.name)))
    });
    let best = candidates.first();
    let all = m.all_own_code_ceiling;
    let upper = match (all, best.map(|b| b.ceiling)) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    let (verdict, verdict_why) = if m.total_ms < MIN_RUN_MS {
        (Verdict::NotEnoughEvidence, short_run(m.total_ms))
    } else if m.child_pct >= MOSTLY_WAITS_PCT {
        (Verdict::KeepTheOriginal, waits(m.child_pct))
    } else if upper.is_none_or(|c| c < target) {
        let max = upper.unwrap_or(1.0);
        let mut why = format!(
            "This project's own code is {own:.0}% of the run. Even if all of it took no time at \
             all, the whole run would get at most {max:.2}x faster, below the {target:.2}x target."
        );
        if m.child_pct >= 20.0 {
            let _ = write!(
                why,
                " {:.0}% of the run waits on child processes.",
                m.child_pct
            );
        }
        (Verdict::KeepTheOriginal, why)
    } else if let Some(b) = best.filter(|b| b.ceiling >= target) {
        (
            Verdict::WorthACloserLook,
            format!(
                "Porting {} ({}:{}) alone could make the whole run up to {:.2}x faster, at or \
                 above the {target:.2}x target. That is a ceiling: a real port lands below it.",
                b.name, b.file, b.line, b.ceiling
            ),
        )
    } else {
        (
            Verdict::OnlyALargerPort,
            format!(
                "No single portable function reaches the {target:.2}x target, but the project's \
                 own code ({own:.0}% of the run) could reach up to {:.2}x if several of them \
                 moved together.",
                all.unwrap_or(1.0)
            ),
        )
    };
    let named = |c: &Candidate| format!("{} ({}:{}) is {}", c.name, c.file, c.line, c.why);
    let reaches = |class: Class| {
        candidates
            .iter()
            .find(|c| c.class == class && c.ceiling >= target)
    };
    let (class, class_why) = if let Some(why) = not_portable {
        (Class::Unsuitable, why)
    } else {
        match verdict {
            Verdict::NotEnoughEvidence => (Class::NotMeasured, verdict_why.clone()),
            Verdict::KeepTheOriginal => (Class::Unsuitable, verdict_why.clone()),
            Verdict::OnlyALargerPort => (Class::Experimental, verdict_why.clone()),
            Verdict::WorthACloserLook => {
                if let Some(c) = reaches(Class::Recommended) {
                    (Class::Recommended, named(c))
                } else if let Some(c) = reaches(Class::Experimental) {
                    (Class::Experimental, named(c))
                } else {
                    (
                        Class::Unsuitable,
                        best.map_or_else(|| verdict_why.clone(), named),
                    )
                }
            }
        }
    };
    Judged {
        verdict,
        verdict_why,
        class,
        class_why,
        candidates,
    }
}

pub fn run(root: &Path, command: &[String], lang: Option<Lang>, target: f64) -> Result<WorthIt> {
    let target = check_target(target).map_err(anyhow::Error::msg)?;
    let folder = crate::walk::resolve_workload_root(root, "worth-it")?;
    let lang = lang.unwrap_or_else(|| Lang::for_workload(&folder, command));
    let source = source(&folder, lang);
    let commit = commit(&folder);
    let at = crate::state::now();
    let (report, analysis) =
        crate::profile::profile_analyzed("worth-it", root, command, Some(lang))?;
    let mut result = assess(&folder, report, analysis.as_ref(), target);
    result.source = source;
    result.commit = commit;
    result.at = at;
    Ok(result)
}

pub fn assess(
    root: &Path,
    report: Report,
    analysis: Option<&analyze::Report>,
    target: f64,
) -> WorthIt {
    let own_code_pct = report.repo_pct;
    let all_own_code_ceiling = ceiling(report.repo_pct, None);
    let functions = report
        .hot
        .iter()
        .filter(|h| crate::go::accepts(h) && !in_command(root, &report.command, &h.file))
        .filter_map(|h| {
            h.ceiling.map(|ceiling| Function {
                name: h.name.clone(),
                file: h.file.clone(),
                line: h.line,
                share: h.total_pct,
                ceiling,
                code: h.code,
            })
        })
        .collect();
    let judged = judge(
        Measured {
            total_ms: report.total_ms,
            own_code_pct,
            child_pct: report.child_pct,
            all_own_code_ceiling,
            functions,
        },
        target,
        analysis.and_then(|a| no_portable_code(&a.summary, report.language)),
    );
    let Judged {
        verdict,
        verdict_why: mut why,
        class,
        class_why,
        candidates,
    } = judged;
    let best = candidates
        .first()
        .filter(|_| report.child_pct < MOSTLY_WAITS_PCT)
        .cloned();
    if class_why != why {
        let label = capitalized(class.label());
        let _ = match best.as_ref().filter(|b| b.class == class) {
            Some(Candidate {
                reason: Some(reason),
                ..
            }) => write!(why, " {label}: {reason}."),
            _ => write!(why, " {label}: {class_why}"),
        };
    }
    let next = match verdict {
        Verdict::NotEnoughEvidence => "Run a longer, realistic workload and ask again.".to_string(),
        Verdict::KeepTheOriginal if report.child_pct >= 20.0 => {
            crate::profile::CHILD_ADVICE.to_string()
        }
        Verdict::KeepTheOriginal => {
            "Look at the runtime, libraries and I/O instead: they hold the rest of the run."
                .to_string()
        }
        Verdict::WorthACloserLook | Verdict::OnlyALargerPort => PRO.to_string(),
    };
    WorthIt {
        schema: crate::state::schema("worth-it"),
        root: root.to_string_lossy().into_owned(),
        language: report.language,
        command: report.command.clone(),
        at: String::new(),
        commit: None,
        source: None,
        target,
        class,
        verdict,
        why,
        total_ms: report.total_ms,
        own_code_pct,
        child_pct: report.child_pct,
        all_own_code_ceiling,
        tokens: matches!(
            verdict,
            Verdict::WorthACloserLook | Verdict::OnlyALargerPort
        )
        .then_some(&ROUGH_TOKENS),
        best,
        candidates,
        next,
        profile: report,
    }
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().chain(chars).collect::<String>()
    })
}

fn in_command(root: &Path, command: &[String], file: &str) -> bool {
    let file = file.replace('\\', "/");
    let file = file.trim_start_matches("./");
    command.iter().any(|arg| {
        let inside = Path::new(arg).is_absolute().then(|| {
            let real = Path::new(arg).canonical().ok()?;
            let root = root.canonical().ok()?;
            Some(real.strip_prefix(root).ok()?.to_string_lossy().into_owned())
        });
        let arg = inside
            .flatten()
            .unwrap_or_else(|| arg.clone())
            .replace('\\', "/");
        let arg = arg.trim_start_matches("./");
        !arg.is_empty() && (file == arg || file.ends_with(&format!("/{arg}")))
    })
}

pub fn markdown(w: &WorthIt) -> String {
    let mut s = format!("# Is Rust worth it? {}\n\n{}\n\n", w.verdict.label(), w.why);
    let _ = writeln!(s, "- Class: {}", w.class.label());
    let _ = writeln!(s, "- Run: {:.0} ms", w.total_ms);
    let _ = writeln!(
        s,
        "- Time in this project's own lines: {:.0}% of the run, not counting the library and built-in calls they make",
        w.own_code_pct
    );
    if w.child_pct > 0.0 {
        let _ = writeln!(s, "- Waiting on child processes: {:.0}%", w.child_pct);
    }
    if let Some(c) = w.all_own_code_ceiling {
        let _ = writeln!(s, "- Ceiling if those lines took no time: {c:.2}x");
    }
    if let Some(b) = &w.best {
        let _ = writeln!(
            s,
            "- Best single function: {} ({}:{}), {:.0}% of the run including the calls it makes, ceiling {:.2}x",
            b.name, b.file, b.line, b.share, b.ceiling
        );
    }
    if let Some(t) = w.tokens {
        let m = |x: u64| format!("{:.1}M", x as f64 / 1e6);
        let _ = writeln!(
            s,
            "- Rough agent cost per function: {} to {} tokens (middle {}); {} of {} recorded \
             ports passed ({})",
            m(t.p10),
            m(t.p90),
            m(t.p50),
            t.passed,
            t.ports,
            t.basis
        );
    }
    let _ = write!(s, "\nNext: {}\n", w.next);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Lang;
    use crate::profile::Hot;

    const CODE: CodeState = CodeState {
        status: Status::Ready,
        action: Some(Action::Record),
        parse_error: false,
    };

    fn assess(report: Report, target: f64) -> WorthIt {
        super::assess(Path::new("/repo"), report, None, target)
    }

    fn hot(name: &str, file: &str, pct: f64, exported: bool) -> Hot {
        Hot {
            name: name.into(),
            file: file.into(),
            line: 3,
            unit: Some(file.into()),
            exported,
            self_ms: 0.0,
            total_ms: 0.0,
            total_pct: pct,
            calls: None,
            ns_per_call: None,
            callers: Vec::new(),
            above: None,
            advice: String::new(),
            portable: true,
            js_only: None,
            params: vec!["x".into()],
            batch: None,
            child_pct: None,
            profile_separately: false,
            ceiling: ceiling(pct, None),
            code: Some(CODE),
        }
    }

    fn report(total_ms: f64, repo_pct: f64, hot: Vec<Hot>) -> Report {
        Report {
            pprof: None,
            schema: "t",
            language: Lang::Python,
            command: vec!["python3".into(), "./bench.py".into()],
            total_ms,
            repo_pct,
            hot,
            compiled: Vec::new(),
            child_pct: 0.0,
            child_processes: Vec::new(),
            source_maps: Vec::new(),
            nesting: crate::profile::nesting::Nesting::unproven(Lang::Python),
        }
    }

    #[test]
    fn a_run_mostly_outside_the_projects_code_says_keep_the_original() {
        let w = assess(
            report(900.0, 15.0, vec![hot("f", "lib.py", 10.0, true)]),
            1.3,
        );
        assert_eq!(w.verdict, Verdict::KeepTheOriginal);
        assert!(w.tokens.is_none());
        assert!(w.why.contains("at most 1.18x"), "{}", w.why);
    }

    #[test]
    fn one_hot_exported_function_past_the_target_is_worth_a_closer_look() {
        let w = assess(
            report(
                900.0,
                80.0,
                vec![
                    hot("<module>", "bench.py", 98.0, false),
                    hot("main", "bench.py", 95.0, true),
                    hot("parse", "lib.py", 44.0, true),
                ],
            ),
            1.3,
        );
        assert_eq!(w.verdict, Verdict::WorthACloserLook);
        let best = w.best.as_ref().unwrap();
        assert_eq!((best.name.as_str(), best.ceiling), ("parse", 1.79));
        assert!(w.next.contains("rustanything.ai/pro#worth-it"));
        assert!(markdown(&w).contains("0.3M to 3.9M tokens (middle 1.1M)"));
    }

    #[test]
    fn spread_out_time_needs_a_larger_port() {
        let w = assess(
            report(900.0, 70.0, vec![hot("a", "lib.py", 12.0, true)]),
            1.3,
        );
        assert_eq!(w.verdict, Verdict::OnlyALargerPort);
    }

    #[test]
    fn a_function_calling_libraries_can_lift_the_ceiling_above_own_code() {
        let w = assess(
            report(900.0, 10.0, vec![hot("load", "lib.py", 60.0, true)]),
            2.0,
        );
        assert_eq!(w.verdict, Verdict::WorthACloserLook);
    }

    #[test]
    fn a_short_run_is_not_enough_evidence() {
        let w = assess(
            report(40.0, 90.0, vec![hot("f", "lib.py", 80.0, true)]),
            1.3,
        );
        assert_eq!(w.verdict, Verdict::NotEnoughEvidence);
        assert!(markdown(&w).starts_with("# Is Rust worth it? Not enough evidence"));
    }

    fn class_at(total_ms: f64, pct: f64, code: CodeState, target: f64) -> WorthIt {
        let mut f = hot("parse", "lib.py", pct, true);
        f.code = Some(code);
        assess(report(total_ms, pct, vec![f]), target)
    }

    #[test]
    fn the_length_of_the_run_decides_the_class_at_100_and_300_ms() {
        for (ms, class) in [
            (99.9, Class::NotMeasured),
            (100.0, Class::Experimental),
            (299.9, Class::Experimental),
            (300.0, Class::Recommended),
        ] {
            let w = class_at(ms, 50.0, CODE, 1.3);
            assert_eq!(w.class, class, "{ms}");
            assert_eq!(w.candidates[0].class, class, "{ms}: {:?}", w.candidates);
        }
        let short = class_at(200.0, 50.0, CODE, 1.3);
        assert!(
            short.why.contains("Experimental: the run took 200 ms"),
            "{}",
            short.why
        );
        assert!(markdown(&short).contains("- Class: experimental\n"));
    }

    #[test]
    fn a_ceiling_at_the_target_reaches_it_and_one_below_does_not() {
        assert_eq!(class_at(900.0, 50.0, CODE, 2.0).class, Class::Recommended);
        let below = class_at(900.0, 50.0, CODE, 2.01);
        assert_eq!(below.class, Class::Unsuitable);
        assert_eq!(below.candidates[0].class, Class::Unsuitable);
        assert!(below.why.contains("2.00x"), "{}", below.why);
        let together = assess(
            report(900.0, 60.0, vec![hot("a", "lib.py", 20.0, true)]),
            2.0,
        );
        assert_eq!(together.class, Class::Experimental);
        assert_eq!(together.candidates[0].class, Class::Experimental);
        assert!(
            together.candidates[0].why.contains("1.25x"),
            "{:?}",
            together.candidates
        );
    }

    #[test]
    fn code_that_needs_a_look_is_experimental() {
        for (status, action) in [
            (Status::Caution, Some(Action::Review)),
            (Status::Caution, Some(Action::Record)),
            (Status::Ready, Some(Action::Review)),
            (Status::Ready, Some(Action::Defer)),
            (Status::Ready, None),
        ] {
            let w = class_at(
                900.0,
                50.0,
                CodeState {
                    status,
                    action,
                    parse_error: false,
                },
                1.3,
            );
            assert_eq!(w.class, Class::Experimental, "{status:?} {action:?}");
            assert!(w.why.contains("`analyze`"), "{}", w.why);
        }
    }

    #[test]
    fn a_recommended_function_is_named_when_a_hotter_one_needs_a_look() {
        let mut hotter = hot("render", "view.py", 70.0, true);
        hotter.code = Some(CodeState {
            status: Status::Caution,
            ..CODE
        });
        let w = assess(
            report(
                900.0,
                80.0,
                vec![hotter, hot("parse", "lib.py", 40.0, true)],
            ),
            1.3,
        );
        assert_eq!(w.class, Class::Recommended);
        assert_eq!(w.best.as_ref().unwrap().name, "render");
        assert!(w.why.contains("Recommended: parse (lib.py:3)"), "{}", w.why);
        let order: Vec<&str> = w.candidates.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(order, ["render", "parse"]);
    }

    #[test]
    fn a_run_that_mostly_waits_on_child_processes_is_unsuitable() {
        let mut waiting = report(900.0, 45.0, vec![hot("parse", "lib.py", 45.0, true)]);
        waiting.child_pct = 55.0;
        let w = assess(waiting, 1.3);
        assert_eq!(
            (w.verdict, w.class),
            (Verdict::KeepTheOriginal, Class::Unsuitable)
        );
        assert!(w.best.is_none());
        assert!(w.why.contains("55% of the run waits"), "{}", w.why);
    }

    #[test]
    fn worth_it_names_only_functions_go_accepts() {
        let mut no_arguments = hot("main", "lib.py", 90.0, true);
        no_arguments.params.clear();
        let mut pool = hot("dispatch", "lib.py", 85.0, true);
        pool.profile_separately = true;
        let mut waits = hot("fetch", "lib.py", 80.0, true);
        waits.child_pct = Some(60.0);
        let mut callback = hot("each", "lib.py", 75.0, true);
        callback.js_only = Some("takes a function".into());
        let mut broken = hot("load", "broken.py", 70.0, true);
        broken.code = Some(CodeState {
            parse_error: true,
            ..CODE
        });
        let private = hot("_inner", "lib.py", 65.0, false);
        let r = report(
            900.0,
            90.0,
            vec![
                no_arguments,
                pool,
                waits,
                callback,
                broken,
                private,
                hot("parse", "lib.py", 40.0, true),
                hot("format", "lib.py", 30.0, true),
            ],
        );
        for h in &r.hot {
            assert_eq!(
                crate::go::pick(&r, Some(&h.name)).is_ok(),
                crate::go::accepts(h),
                "{}",
                h.name
            );
        }
        let picked = crate::go::pick(&r, None).unwrap().function;
        let w = assess(r, 1.3);
        let named: Vec<&str> = w.candidates.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(named, ["parse", "format"]);
        assert_eq!(w.best.unwrap().name, picked);
    }

    #[test]
    fn the_workload_script_is_left_out_by_its_full_path_too() {
        let root = crate::app::temp_dir("worth-it-script").unwrap();
        std::fs::write(root.join("bench.py"), "").unwrap();
        let script = root.join("bench.py").to_string_lossy().into_owned();
        let command = ["python3".to_string(), script];
        assert!(in_command(&root, &command, "bench.py"));
        assert!(!in_command(&root, &command, "lib.py"));
        assert_eq!(
            crate::go::entry_script(&root, &command).as_deref(),
            Some("bench.py")
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_json_holds_the_run_it_came_from() {
        let w = assess(
            report(900.0, 80.0, vec![hot("parse", "lib.py", 44.0, true)]),
            1.3,
        );
        let v = serde_json::to_value(&w).unwrap();
        assert_eq!(v["schema"], "rust-anything/worth-it@1");
        assert_eq!(v["root"], "/repo");
        assert_eq!(v["language"], "python");
        assert_eq!(v["class"], "recommended");
        assert_eq!(v["candidates"][0]["class"], "recommended");
        assert_eq!(v["profile"]["hot"][0]["name"], "parse");
        assert_eq!(v["command"], v["profile"]["command"]);
    }

    #[test]
    fn in_command_matches_dot_slash_files() {
        let root = Path::new(".");
        let run = |file: &str| ["python3".to_string(), file.to_string()];
        assert!(in_command(root, &run("./bench.py"), "./bench.py"));
        assert!(in_command(root, &run("bench.py"), "./bench.py"));
        assert!(!in_command(root, &run("bench.py"), "./lib.py"));
    }
}
