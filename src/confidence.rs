//! Inspect evidence for one generated bridge without running the port.
//! Only explicit mutation experiments build and replay new code.
//! Never forward saved diagnostic text, arguments, expected values or shell commands.
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

use crate::{bridge, coverage, gate, harness, mutation, recording, state};

#[derive(Debug, Serialize)]
pub struct Next {
    pub schema: String,
    pub code: &'static str,
    pub reason: String,
    /// An argument vector, never a shell string. A missing command means stop and review.
    pub argv: Option<Vec<String>>,
    pub review_required: bool,
    pub settles: bool,
    #[serde(rename = "crate", skip_serializing_if = "Option::is_none")]
    pub crate_dir: Option<String>,
}

const SETTLES: [&str; 9] = [
    "record",
    "verify_recording",
    "build",
    "diff",
    "compare_messages",
    "original_varies",
    "gate",
    "held_out_missing",
    "mutate",
];

impl Next {
    pub fn text(&self) -> String {
        let mut out = self.reason.clone();
        if let Some(args) = &self.argv {
            let command = args
                .iter()
                .map(|arg| crate::app::cli_arg(arg))
                .collect::<Vec<_>>()
                .join(" ");
            let _ = write!(out, "\n{command}");
        }
        if self.review_required {
            out.push_str("\nReview required before proceeding.");
        }
        out
    }
}

fn action(
    dir: &Path,
    code: &'static str,
    why: impl Into<String>,
    cmd: &[&str],
    review: bool,
) -> Next {
    let argv = (!cmd.is_empty()).then(|| {
        let mut args = vec!["rust-anything".to_owned(), cmd[0].to_owned()];
        args.extend(cmd[1..].iter().map(|s| s.to_string()));
        args.push(dir.to_string_lossy().into_owned());
        args
    });
    with_argv(code, why, argv, review)
}

fn with_argv(
    code: &'static str,
    why: impl Into<String>,
    argv: Option<Vec<String>>,
    review: bool,
) -> Next {
    Next {
        schema: state::schema("next"),
        code,
        reason: why.into(),
        settles: argv.is_some() && SETTLES.contains(&code),
        argv,
        review_required: review,
        crate_dir: None,
    }
}

/// Start with analysis outside a bridge. A broken bridge must not silently switch modes.
pub fn next(dir: &Path, intervals: &[coverage::Interval]) -> Result<Next> {
    let dir = std::path::absolute(dir)?;
    ensure!(dir.is_dir(), "expected a repository or a bridge directory");
    if !dir.join(bridge::MANIFEST).try_exists()? {
        ensure!(intervals.is_empty(), "intervals require a recorded bridge");
        if let Some(found) = in_repository(&dir)? {
            return Ok(found);
        }
        return Ok(action(
            &dir,
            "analyze",
            "Inspect runtime dependencies and choose a small testable boundary.",
            &["analyze", "--json"],
            false,
        ));
    }
    Ok(inspect(&dir, intervals)?.next)
}

fn in_repository(root: &Path) -> Result<Option<Next>> {
    let found = crate::port_map::unfinished(root)?;
    let broken = found.broken.iter().fold(String::new(), |mut text, krate| {
        let _ = write!(
            text,
            " {krate}/{} could not be read: `rust-anything map` says why.",
            bridge::MANIFEST
        );
        text
    });
    let Some((dir, port)) = found.ports.first() else {
        return Ok((!broken.is_empty()).then(|| {
            with_argv(
                "fix_manifest",
                format!("Fix the manifest or make the crate again.{broken}"),
                None,
                true,
            )
        }));
    };
    let mut next = if port.lifted {
        action(
            dir,
            "fix_gate",
            format!(
                "The app holds this unit now, so its gate runs static checks only: {}.",
                crate::port_map::next_step(port).unwrap_or_default()
            ),
            &["gate", "--json"],
            true,
        )
    } else {
        inspect(dir, &[])?.next
    };
    next.reason = format!(
        "`{}` in {} ({}): {}{}{broken}",
        port.unit,
        port.crate_dir,
        crate::port_map::status(port),
        next.reason,
        match found.ports.len() - 1 {
            0 => String::new(),
            more => format!(
                " {} unfinished too: `rust-anything map` lists them.",
                if more == 1 {
                    "1 more port is".to_string()
                } else {
                    format!("{more} more ports are")
                }
            ),
        }
    );
    next.crate_dir = Some(port.crate_dir.clone());
    Ok(Some(next))
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Absent,
    Stale,
    Invalid,
    Current,
}

#[derive(Debug, Serialize)]
pub struct Saved<T> {
    pub status: Status,
    /// Why a stale result is stale, when its inputs are unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    pub data: Option<T>,
}

const OTHER_VERIFIER: &str = "made by another rust-anything, toolchain, runtime or Cargo setting";

impl<T> Saved<T> {
    fn empty(status: Status) -> Self {
        Self {
            status,
            reason: None,
            data: None,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Replay {
    pub at: String,
    pub compared: usize,
    pub matched: usize,
    pub accepted: usize,
    pub not_rerun: usize,
    pub failed: usize,
    pub missing_exports: usize,
    pub failed_batches: usize,
    pub unchecked_effects: usize,
    pub empty_writes: usize,
    pub untyped_errors: usize,
    pub mismatch_groups: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Gate {
    pub at: String,
    pub passed: bool,
    pub failed: Vec<String>,
    #[serde(skip_deserializing)]
    pub known_failing: usize,
    pub held_out: Option<gate::HeldOutCounts>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<crate::fuzz::OriginalNow>,
}

#[derive(Debug, Serialize)]
pub struct Sensitivity {
    pub at: String,
    pub detected: usize,
    pub surviving: usize,
    pub invalid: usize,
    pub inconclusive: usize,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub schema: String,
    pub scope: &'static str,
    pub port: String,
    pub contract_sha256: Option<String>,
    pub recording: &'static str,
    pub cases: usize,
    pub functions: usize,
    pub classes: usize,
    pub kept_in_original: usize,
    pub comparison: recording::Loosening,
    pub coverage: Option<Coverage>,
    pub coverage_unavailable: Option<String>,
    pub build: &'static str,
    pub replay: Saved<Replay>,
    pub gate: Saved<Gate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logged_gate: Option<crate::audit::LoggedGate>,
    pub mutation: Saved<Sensitivity>,
    pub assessment: &'static str,
    pub next: Next,
}

#[derive(Debug, Serialize)]
pub struct Coverage {
    pub warnings: usize,
    pub suggestions: usize,
    pub unrecognized_cases: usize,
    pub distinct_counts_capped: bool,
    pub findings: std::collections::BTreeMap<&'static str, usize>,
}

impl From<&coverage::Report> for Coverage {
    fn from(c: &coverage::Report) -> Self {
        let mut findings = std::collections::BTreeMap::new();
        for f in &c.findings {
            *findings.entry(f.code).or_default() += 1;
        }
        let warnings = c
            .findings
            .iter()
            .filter(|f| f.severity == "warning")
            .count();
        Self {
            warnings,
            suggestions: c.findings.len() - warnings,
            findings,
            unrecognized_cases: c.unrecognized_cases,
            distinct_counts_capped: c.distinct_counts_capped,
        }
    }
}

// A saved pass is local evidence, never an authorization. Old, malformed and
// mismatched receipts are deliberately distinguishable from a failed comparison.
fn saved<T>(
    dir: &Path,
    file: &str,
    command: &str,
    port: &str,
    id: Option<&str>,
    verifier: Option<&str>,
    decode: impl FnOnce(serde_json::Value) -> Option<T>,
) -> Saved<T> {
    let bytes = match std::fs::read(dir.join(file)) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Saved::empty(Status::Absent),
        Err(_) => return Saved::empty(Status::Invalid),
    };
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Saved::empty(Status::Invalid);
    };
    if file == state::LAST_DIFF && v["uses_default_receipt"] == true {
        return saved(
            dir,
            state::DEFAULT_DIFF,
            command,
            port,
            id,
            verifier,
            decode,
        );
    }
    let field = if command == "mutate" {
        "inputs"
    } else {
        "replay_id"
    };
    if v["schema"] != state::schema(command) || v["port"].as_str().is_none() {
        return Saved::empty(Status::Invalid);
    }
    if v["port"] != port || id.is_none() || v[field].as_str() != id {
        return Saved::empty(Status::Stale);
    }
    if verifier.is_none() || v["verifier_id"].as_str() != verifier {
        return Saved {
            reason: Some(OTHER_VERIFIER),
            ..Saved::empty(Status::Stale)
        };
    }
    match decode(v) {
        Some(data) => Saved {
            status: Status::Current,
            reason: None,
            data: Some(data),
        },
        None => Saved::empty(Status::Invalid),
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Standing {
    pub(crate) diff: Status,
    pub(crate) gate: Status,
}

pub(crate) fn standing(
    dir: &Path,
    m: &bridge::Manifest,
    port: &str,
    cases: usize,
    trusted: bool,
    verifier: impl FnOnce() -> Option<String>,
) -> Standing {
    let of_this_port =
        |file: &str| state::load::<serde_json::Value>(dir, file).is_some_and(|v| v["port"] == port);
    let worth_checking = [state::LAST_DIFF, state::DEFAULT_DIFF, state::LAST_GATE]
        .into_iter()
        .any(of_this_port);
    if worth_checking && gate::lifted_into(dir).is_some() {
        let by_port = |file: &str| {
            if of_this_port(file) {
                Status::Current
            } else if dir.join(file).exists() {
                Status::Stale
            } else {
                Status::Absent
            }
        };
        return Standing {
            diff: by_port(state::LAST_DIFF),
            gate: by_port(state::LAST_GATE),
        };
    }
    let id = (worth_checking && trusted && cases > 0 && build(dir, m) == "present")
        .then(|| state::replay_id(dir))
        .flatten();
    let verifier = id.as_ref().and_then(|_| verifier());
    let (id, verifier) = (id.as_deref(), verifier.as_deref());
    Standing {
        diff: saved(dir, state::LAST_DIFF, "diff", port, id, verifier, |v| {
            replay(v, cases)
        })
        .status,
        gate: current_gate(dir, port, id, verifier, cases, |_| Some(())).status,
    }
}

fn current_gate<T>(
    dir: &Path,
    port: &str,
    id: Option<&str>,
    verifier: Option<&str>,
    cases: usize,
    decode: impl FnOnce(serde_json::Value) -> Option<T>,
) -> Saved<T> {
    saved(dir, state::LAST_GATE, "gate", port, id, verifier, |v| {
        gate_record(v.clone(), cases)?;
        decode(v)
    })
}

pub(crate) fn gate_receipt(
    dir: &Path,
    m: &bridge::Manifest,
    cases: usize,
) -> Option<serde_json::Value> {
    if build(dir, m) != "present" {
        return None;
    }
    current_gate(
        dir,
        &state::port_version(dir),
        state::replay_id(dir).as_deref(),
        crate::verifier::id(dir).as_deref(),
        cases,
        Some,
    )
    .data
}

fn build(dir: &Path, m: &bridge::Manifest) -> &'static str {
    match harness::replay_artifact(dir, m) {
        Some(p) if p.is_file() => match harness::check_freshness(dir, &p) {
            Ok(true) => "stale",
            Ok(false) if crate::built_from::require_current(dir, m).is_err() => "stale",
            Ok(false) => "present",
            Err(_) => "unverified",
        },
        _ => "missing",
    }
}

fn replay(v: serde_json::Value, cases: usize) -> Option<Replay> {
    let d: harness::DiffOutcome = serde_json::from_value(v).ok()?;
    if d.total != cases
        || d.passed.checked_add(d.failed)? != cases
        || !d.left_out.is_empty()
        || d.legacy_cases > cases
        || d.engine_limits > d.failed
        || d.groups.len() > d.failed
    {
        return None;
    }
    Some(Replay {
        at: d.at?,
        compared: cases.checked_sub(d.not_rerun)?,
        matched: d.passed.checked_sub(d.not_rerun)?.checked_sub(d.accepted)?,
        accepted: d.accepted,
        not_rerun: d.not_rerun,
        failed: d.failed,
        missing_exports: d.missing.len(),
        failed_batches: d.batches.iter().filter(|b| !b.ok()).count(),
        unchecked_effects: d.legacy_cases,
        empty_writes: d.empty_writes,
        untyped_errors: d.untyped_errors,
        mismatch_groups: d.groups.len(),
    })
}

fn gate_record(v: serde_json::Value, cases: usize) -> Option<Gate> {
    let mut g = Gate::deserialize(&v).ok()?;
    let checks = v["checks"].as_array()?;
    let mut failures = Vec::new();
    for c in checks {
        let name = c["name"].as_str()?;
        if name.is_empty() || name.len() > 64 || name.chars().any(char::is_control) {
            return None;
        }
        if !c["passed"].as_bool()? {
            failures.push(name);
        }
    }
    if checks.is_empty() || failures != g.failed || g.passed != failures.is_empty() {
        return None;
    }
    // A gate may explicitly permit known failures. Keep the failing calls
    // separate from its matched count and keep the underlying replay visible.
    if v["progress"].is_object() {
        let p = &v["progress"];
        let matched = p["passing"].as_u64()?;
        let known = p["known_failing"].as_u64()?;
        let failing = p["failing"].as_u64()?;
        if matched.checked_add(known)?.checked_add(failing)? != cases as u64
            || p["total"].as_u64()? != cases as u64
            || v["behavior"]["matched"].as_u64()? != matched
            || (g.passed && failing > 0)
        {
            return None;
        }
        g.known_failing = usize::try_from(known).ok()?;
    }
    if g.passed
        && (v["behavior"]["total"].as_u64()? != cases as u64
            || v["behavior"]["matched"].as_u64()? != cases.checked_sub(g.known_failing)? as u64
            || ["build", "recording", "behavior", "api"]
                .iter()
                .any(|name| !checks.iter().any(|c| c["name"] == *name)))
    {
        return None;
    }
    if let Some(h) = &g.held_out {
        let total = h.compared()?;
        if h.requested == 0
            || h.failed.checked_add(h.accepted)? > total
            || (g.passed && h.failed != 0)
            || !checks.iter().any(|c| c["name"] == "held-out")
        {
            return None;
        }
    }
    Some(g)
}

fn sensitivity(v: serde_json::Value, cases: usize, contract: Option<&str>) -> Option<Sensitivity> {
    use mutation::Status::*;
    let r: mutation::Report = serde_json::from_value(v).ok()?;
    let n = |status| r.mutants.iter().filter(|m| m.status == status).count();
    let mut seen = std::collections::HashSet::new();
    if r.cases != cases
        || Some(r.sha256.as_str()) != contract
        || r.mutants.is_empty()
        || r.mutants.len() > 64
        || r.passed != (r.detected == r.mutants.len())
        || r.mutants.iter().any(|m| {
            m.sha256.len() != 64
                || !m.sha256.as_bytes().iter().all(u8::is_ascii_hexdigit)
                || !seen.insert(m.sha256.to_ascii_lowercase())
        })
        || (n(Detected), n(Surviving), n(Invalid), n(Inconclusive))
            != (r.detected, r.surviving, r.invalid, r.inconclusive)
        || r.mutants
            .iter()
            .any(|m| (m.status == Detected) != (m.mismatches > 0) || m.mismatches > cases)
    {
        return None;
    }
    Some(Sensitivity {
        at: r.at,
        detected: r.detected,
        surviving: r.surviving,
        invalid: r.invalid,
        inconclusive: r.inconclusive,
    })
}

pub fn inspect(dir: &Path, intervals: &[coverage::Interval]) -> Result<Report> {
    let dir = &std::path::absolute(dir)?;
    let _lock = crate::fuzz::RecordingLock::take_recovered(dir)?;
    let m = bridge::Manifest::load(dir)?;
    let port = state::port_version(dir);
    let comparison = recording::Loosening::read(dir);
    ensure!(
        !crate::mcp::cancelled(),
        "recording inspection was cancelled"
    );
    let v = recording::verify(
        dir,
        &m,
        recording::VerifyOptions {
            per_export: true,
            accept_dropped: gate::tests_baseline(dir).and_then(|b| b.dropped_accepted),
            ..Default::default()
        },
    );
    ensure!(
        !crate::mcp::cancelled(),
        "recording inspection was cancelled"
    );
    let recording = if !dir.join(harness::CASES).try_exists()?
        && !dir.join(recording::RECORDED_FROM).try_exists()?
    {
        "missing"
    } else if !v.ok()
        || v.cases == 0
        || !m.root.join(&m.unit).exists()
        || (m.exports.is_empty() && m.classes.is_empty())
    {
        "unverified"
    } else if v.legacy {
        "legacy"
    } else {
        "verified"
    };
    let verified = recording == "verified";
    let contract_sha256 = verified
        .then(|| crate::contract::fingerprint(dir, crate::contract::FILES))
        .transpose()?;
    ensure!(
        verified || intervals.is_empty(),
        "intervals require a verified recording. Check the original and run record before auditing intervals"
    );
    let (coverage, coverage_unavailable) = if verified {
        match coverage::audit(dir, intervals) {
            Ok(audit) => (Some(Coverage::from(&audit)), None),
            Err(error) if error.is::<coverage::AuditLimit>() => (None, Some(error.to_string())),
            Err(error) => return Err(error),
        }
    } else {
        (None, None)
    };
    let build = build(dir, &m);
    let id = if matches!(recording, "verified" | "legacy") && build == "present" {
        state::replay_id(dir)
    } else {
        None
    };
    let inputs = if verified && dir.join(state::LAST_MUTATION).try_exists()? {
        state::evidence_id(dir).ok()
    } else {
        None
    };
    let verifier = (id.is_some() || inputs.is_some())
        .then(|| crate::verifier::id(dir))
        .flatten();
    let mut r = Report {
        schema: state::schema("confidence"),
        scope: "One bridge and the recorded cases. Saved local observations only. No inference about production traffic, fallbacks, untested inputs or other modules.",
        recording,
        cases: v.cases,
        functions: m.exports.len(),
        classes: m.classes.len(),
        kept_in_original: m.js_only.len(),
        comparison,
        coverage,
        coverage_unavailable,
        build,
        replay: saved(
            dir,
            state::LAST_DIFF,
            "diff",
            &port,
            id.as_deref(),
            verifier.as_deref(),
            |value| replay(value, v.cases),
        ),
        gate: saved(
            dir,
            state::LAST_GATE,
            "gate",
            &port,
            id.as_deref(),
            verifier.as_deref(),
            |value| gate_record(value, v.cases),
        ),
        logged_gate: crate::audit::last_gate_elsewhere(dir, &m.root, &port),
        mutation: saved(
            dir,
            state::LAST_MUTATION,
            "mutate",
            &port,
            inputs.as_deref(),
            verifier.as_deref(),
            |value| sensitivity(value, v.cases, contract_sha256.as_deref()),
        ),
        contract_sha256,
        port,
        assessment: "incomplete",
        next: action(
            dir,
            "record",
            "Record real inputs from the original before changing the port.",
            &["record"],
            true,
        ),
    };
    ensure!(
        r.port == state::port_version(dir),
        "port changed during inspection"
    );
    if id.is_some() {
        ensure!(
            id == state::replay_id(dir),
            "build or verification inputs changed during inspection. Run confidence again"
        );
    }
    if inputs.is_some() {
        ensure!(
            inputs == state::evidence_id(dir).ok(),
            "mutation inputs changed during inspection. Run confidence again"
        );
    }
    if r.recording == "missing" {
        return Ok(r);
    }
    let (assessment, mut next) = diagnose(dir, &m, &r, id.is_some())?;
    if let Some(logged) = r.logged_gate.as_ref().filter(|g| g.port == r.port) {
        let _ = write!(next.reason, " {}", logged.sentence(&r.port));
    }
    if let Some(reason) = &r.coverage_unavailable
        && next.code != "coverage_unavailable"
    {
        let _ = write!(next.reason, " Input coverage unavailable. {reason}");
    }
    if let Some(args) = &mut next.argv
        && args.get(1).is_some_and(|cmd| cmd == "coverage")
    {
        for interval in intervals {
            args.extend(["--interval".into(), interval.to_string()]);
        }
    }
    r.assessment = assessment;
    r.next = next;
    if verified {
        check_original(dir, &m, &v)?;
    }
    Ok(r)
}

// Include imports and the extra runtime files the recorder observed. Comparing
// only bridge files misses edits made in the original during the coverage scan.
fn check_original(
    dir: &Path,
    manifest: &bridge::Manifest,
    verified: &recording::Verification,
) -> Result<()> {
    ensure!(
        verified.original_digests.is_some()
            && verified.original_digests == recording::original_digests(dir, manifest),
        "original sources changed during inspection. Run confidence again"
    );
    Ok(())
}

fn diagnose(
    dir: &Path,
    m: &bridge::Manifest,
    r: &Report,
    fingerprinted: bool,
) -> Result<(&'static str, Next)> {
    let suggest = |status, code, why: &str, cmd: &[&str], review| {
        (status, action(dir, code, why, cmd, review))
    };
    if r.recording != "verified" {
        const WHY: &str = "The recording is incomplete, stale or unverified.";
        let why = if !m.root.join(&m.unit).exists() {
            format!(
                "{WHY} The original `{}` is not there: bring it back.",
                m.unit
            )
        } else if m.exports.is_empty() && m.classes.is_empty() {
            format!("{WHY} The manifest names nothing to record: run `bridge` on the unit again.")
        } else if r.comparison.dropped > 0 {
            format!(
                "{WHY} `record` left out {}: look at them, then record other inputs or accept \
                 them with `gate --accept-dropped {}`.",
                crate::report::count(r.comparison.dropped, "input"),
                r.comparison.dropped
            )
        } else if let Some(argv) = recording::record_again(dir, None) {
            return Ok((
                "blocked",
                with_argv(
                    "verify_recording",
                    format!(
                        "{WHY} Inspect the original, then record it again: the command replaces \
                         the recorded answers."
                    ),
                    Some(argv),
                    true,
                ),
            ));
        } else {
            format!(
                "{WHY} Inspect the original, then run `record` with every input a person or `fuzz` \
                 added: recording without them loses those cases."
            )
        };
        return Ok(suggest("blocked", "verify_recording", &why, &[], true));
    }
    if recording::known_diffs(dir).is_err() || crate::known_failures::read(dir).is_err() {
        return Ok(suggest(
            "blocked",
            "review_exceptions",
            "The exception files could not be read. Review them before comparing the port.",
            &[],
            true,
        ));
    }
    if crate::gate_settings::Settings::load(dir).is_err() {
        return Ok(suggest(
            "blocked",
            "review_settings",
            "Review the invalid gate-settings.json before running verification.",
            &[],
            true,
        ));
    }
    if !gate::ported_check(dir).passed {
        return Ok(suggest(
            "incomplete",
            "implement",
            "Finish the unimplemented exports in src/port.rs and review their signatures.",
            &["brief"],
            true,
        ));
    }
    if matches!(r.build, "missing" | "stale") {
        return Ok(suggest(
            "incomplete",
            "build",
            "The native artifact is missing or was not built from the current sources. Build before comparing it.",
            &["build"],
            false,
        ));
    }
    if !fingerprinted {
        return Ok(suggest(
            "blocked",
            "review_build_inputs",
            "Could not fingerprint the build. Check local Cargo paths, loaders, unreadable files and includes generated by macros before relying on saved results.",
            &[],
            true,
        ));
    }
    if let Some(d) = &r.replay.data
        && (d.failed != 0 || d.missing_exports != 0 || d.failed_batches != 0)
    {
        return Ok(suggest(
            "blocked",
            "fix_replay",
            &format!(
                "{} recorded cases failed in {} groups. {} exports are missing and {} batch checks failed. Inspect a reproducer and fix the port.",
                d.failed, d.mismatch_groups, d.missing_exports, d.failed_batches
            ),
            &["diff", "--json"],
            true,
        ));
    }
    if let Some(g) = &r.gate.data
        && !g.passed
    {
        let held_out = g.held_out.as_ref();
        if g.failed.iter().all(|s| s == "held-out")
            && held_out.is_some_and(|h| h.failed == 0)
            && let Some(next) = original_varies(dir, m, g)
        {
            return Ok(("blocked", next));
        }
        if g.failed.iter().any(|s| s == "held-out")
            && let Some(h) = held_out
            && h.failed > 0
        {
            return Ok(suggest(
                "blocked",
                "reproduce_held_out",
                "Reproduce the held-out failure with the recorded seed and the same input budget.",
                &[
                    "gate",
                    "--held-out-seed",
                    &h.seed.to_string(),
                    "--held-out-cases",
                    &h.requested.to_string(),
                    "--json",
                ],
                true,
            ));
        }
        let reason = if g
            .failed
            .iter()
            .any(|s| matches!(s.as_str(), "size" | "runtime" | "spawns"))
        {
            "Inspect local dependencies and subprocesses. If testing a smaller boundary, replay the same contract against the full build separately."
        } else {
            "Inspect the failed checks, correct their causes and rerun the gate."
        };
        return Ok(suggest(
            "blocked",
            "fix_gate",
            reason,
            &["gate", "--json"],
            true,
        ));
    }
    let Some(d) = &r.replay.data else {
        return Ok(suggest(
            "incomplete",
            "diff",
            "There is no current full replay for this build. Compare every recorded case.",
            &["diff", "--json"],
            false,
        ));
    };
    if r.comparison.unchecked_messages > 0
        && !m.no_messages
        && let Some(argv) = recording::record_again(dir, Some("--messages"))
    {
        return Ok((
            "review",
            with_argv(
                "compare_messages",
                format!(
                    "{} matched on the class only, so the port may say something else. Record \
                     the messages too, then compare again. If no caller reads them, save that \
                     with `record --no-messages`.",
                    crate::report::count(r.comparison.unchecked_messages, "recorded error")
                ),
                Some(argv),
                true,
            ),
        ));
    }
    if d.not_rerun > 0
        || d.accepted > 0
        || !r.comparison.is_exact()
        || d.untyped_errors > 0
        || r.comparison.unchecked_messages > 0
        || r.comparison.errors_by_outcome
        || r.gate
            .data
            .as_ref()
            .and_then(|g| g.held_out.as_ref())
            .is_some_and(|h| h.accepted > 0)
    {
        return Ok(suggest(
            "review",
            "review_comparison",
            &format!(
                "Review what the match count leaves out: {}. No command settles this, a person decides whether the port may go without it.",
                left_out(r, d).join(", ")
            ),
            &[],
            true,
        ));
    }
    if let Some(s) = &r.mutation.data
        && (s.surviving > 0 || s.inconclusive > 0 || s.invalid > 0)
    {
        return Ok(suggest(
            "review",
            "review_mutants",
            "Review surviving changes for equivalence and add distinguishing inputs. Keep invalid or inconclusive trials separate.",
            &[],
            true,
        ));
    }
    if r.gate.data.is_none() {
        return Ok(suggest(
            "incomplete",
            "gate",
            "Recorded cases match. Check the build, static rules and fresh inputs together.",
            &["gate", "--json"],
            false,
        ));
    }
    if let Some(reason) = &r.coverage_unavailable {
        return Ok(suggest(
            "review",
            "coverage_unavailable",
            &format!(
                "Could not audit input coverage. {reason} Review the input limits before proceeding."
            ),
            &[],
            true,
        ));
    }
    if let Some(c) = &r.coverage
        && (c.warnings > 0
            || c.unrecognized_cases > 0
            || c.distinct_counts_capped
            || c.findings.contains_key("thin_interior")
            || c.findings.contains_key("thin_joint"))
    {
        return Ok(suggest(
            "review",
            "expand_coverage",
            "Inspect input gaps. Add reviewed examples to a separate recording and compare again.",
            &["coverage", "--json"],
            true,
        ));
    }
    if r.gate
        .data
        .as_ref()
        .and_then(|g| g.held_out.as_ref())
        .is_none_or(|h| h.compared() == Some(0))
    {
        if let Some(reason) = crate::fuzz::unsupported(m.language, m.kind) {
            return Ok(suggest(
                "review",
                "held_out_unsupported",
                &reason,
                &[],
                true,
            ));
        }
        if r.gate.data.as_ref().is_some_and(|g| g.held_out.is_some()) {
            return Ok(suggest(
                "review",
                "held_out_empty",
                "The generator produced no new comparisons. Review the input domain and add independent cases.",
                &[],
                true,
            ));
        }
        return Ok(suggest(
            "review",
            "held_out_missing",
            "The saved gate has no fresh comparisons. Review generator support and run the gate with held-out checks enabled.",
            &["gate", "--json"],
            true,
        ));
    }
    if r.mutation.data.is_none()
        && m.language == crate::lang::Lang::Ts
        && m.kind == bridge::Kind::Napi
    {
        return Ok(suggest(
            "review",
            "mutate",
            "Test whether the recording catches deliberate changes in a trusted local build.",
            &["mutate", "--json"],
            true,
        ));
    }
    if r.kept_in_original > 0
        || r.gate
            .data
            .as_ref()
            .and_then(|g| g.held_out.as_ref())
            .is_some_and(|h| h.ill_typed > 0)
        || d.unchecked_effects > 0
        || d.empty_writes > 0
        || r.coverage.as_ref().is_some_and(|c| c.suggestions > 0)
    {
        return Ok(suggest(
            "review",
            "review_scope",
            "Review retained exports, effects and input variety. Unit replay does not measure caller fallback rates.",
            if r.coverage.as_ref().is_some_and(|c| c.suggestions > 0) {
                &["coverage", "--json"]
            } else {
                &[]
            },
            true,
        ));
    }
    Ok(suggest(
        "checked",
        "review_rollout",
        "The available unit checks passed. Review real traffic, fallback rates and rollback before switching a caller.",
        &[],
        true,
    ))
}

fn original_varies(dir: &Path, m: &bridge::Manifest, g: &Gate) -> Option<Next> {
    const CODE: &str = "original_varies";
    let new = g.held_out.as_ref().map_or(0, |h| h.nondeterministic);
    let (changed, unstable) = match &g.original {
        Some(now) => (now.changed, now.unstable),
        None => (g.held_out.as_ref().map_or(0, |h| h.changed), 0),
    };
    if new + unstable + changed == 0 {
        return None;
    }
    if new + unstable > 0 {
        let varied: Vec<String> = [(new, "new input"), (unstable, "recorded input")]
            .into_iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, what)| crate::report::count(n, what))
            .collect();
        let what = format!(
            "The port failed nothing, but the original answered {} differently when asked twice{}.",
            varied.join(" and "),
            if unstable == 0 {
                ", so nothing was compared there"
            } else {
                ""
            }
        );
        let argv = crate::pin::would_settle(dir, m)
            .then(|| recording::record_again(dir, Some("--pin-clock")))
            .flatten();
        return Some(if argv.is_some() {
            with_argv(
                CODE,
                format!(
                    "{what} It reads the clock or random numbers: record it with both pinned, \
                     and read them from the generated `pinned` helper in the port."
                ),
                argv,
                true,
            )
        } else {
            with_argv(
                CODE,
                format!(
                    "{what} Find what makes it vary and make it answer the same for the same \
                     input, or keep that function in the original. Pinning the clock does not \
                     reach what it reads."
                ),
                None,
                true,
            )
        });
    }
    Some(with_argv(
        CODE,
        format!(
            "The port failed nothing, but the original no longer gives {}. Record it again: the \
             command replaces the recorded answers.",
            crate::report::count(changed, "recorded answer")
        ),
        recording::record_again(dir, None),
        true,
    ))
}

fn left_out(r: &Report, d: &Replay) -> Vec<String> {
    let mut out = Vec::new();
    let mut add = |n: usize, one: &str| {
        if n > 0 {
            out.push(crate::report::count(n, one));
        }
    };
    add(d.not_rerun, "case never run again");
    add(d.accepted, "accepted difference");
    add(
        r.gate
            .data
            .as_ref()
            .and_then(|g| g.held_out.as_ref())
            .map_or(0, |h| h.accepted),
        "accepted difference on new inputs",
    );
    add(d.untyped_errors, "error without a recorded class");
    add(
        r.comparison.unchecked_messages,
        "error message not compared",
    );
    if r.comparison.errors_by_outcome && r.comparison.unchecked_messages == 0 {
        out.push("error text not compared".into());
    }
    if !r.comparison.is_exact() {
        out.push(r.comparison.line());
    }
    out
}

/// Save only completed experiments. Setup failures cannot establish detection.
pub fn mutate(
    dir: &Path,
    limit: usize,
    variants: &[PathBuf],
    hunt: bool,
) -> Result<mutation::Report> {
    let dir = dir.canonicalize()?;
    let previous = receipt_id(&dir);
    let report = mutation::run(&dir, limit, variants, hunt)?;
    publish_mutation(&dir, previous.as_deref(), report)
}

fn receipt_id(dir: &Path) -> Option<String> {
    crate::contract::fingerprint(dir, &[state::LAST_MUTATION]).ok()
}

// Builders and inspectors share this lock. Keep expensive private trials outside
// it and replace a receipt only if nobody published while those trials ran.
fn publish_mutation(
    dir: &Path,
    previous: Option<&str>,
    mut report: mutation::Report,
) -> Result<mutation::Report> {
    ensure!(!crate::mcp::cancelled(), "mutation testing was cancelled");
    report.saved = false;
    let lock = crate::fuzz::RecordingLock::take(dir);
    ensure!(!crate::mcp::cancelled(), "mutation testing was cancelled");
    let Ok(_lock) = lock else { return Ok(report) };
    if previous.is_none()
        || previous != receipt_id(dir).as_deref()
        || state::evidence_id(dir).as_deref().ok() != Some(report.inputs.as_str())
    {
        return Ok(report);
    }
    ensure!(!crate::mcp::cancelled(), "mutation testing was cancelled");
    report.saved = true;
    let mut receipt = serde_json::to_value(&report)?;
    receipt["verifier_id"] = crate::verifier::id(dir).into();
    report.saved = state::save_result(dir, state::LAST_MUTATION, &receipt);
    Ok(report)
}

pub fn text(r: &Report) -> String {
    let mut s = format!(
        "Migration confidence • {}\nRecorded cases {} · Recording {} · Functions {} · Classes {} · Kept in original {}\n",
        r.assessment, r.cases, r.recording, r.functions, r.classes, r.kept_in_original
    );
    if let Some(id) = &r.contract_sha256 {
        let _ = writeln!(s, "Original contract SHA-256 {id}");
    }
    let _ = writeln!(
        s,
        "{} · {} unchecked error messages",
        r.comparison.line(),
        r.comparison.unchecked_messages
    );
    let _ = writeln!(
        s,
        "Build {} · Full replay {:?} · Gate {:?} · Mutation test {:?}",
        r.build, r.replay.status, r.gate.status, r.mutation.status
    );
    for (name, reason) in [
        ("replay", r.replay.reason),
        ("gate", r.gate.reason),
        ("mutation test", r.mutation.reason),
    ] {
        if let Some(reason) = reason {
            let _ = writeln!(s, "The saved {name} was {reason}. Run it again.");
        }
    }
    if let Some(d) = &r.replay.data {
        let _ = writeln!(
            s,
            "{} of {} compared cases matched without exceptions. {} accepted, {} failed, {} never rerun. {} cases lacked post-call state.",
            d.matched, d.compared, d.accepted, d.failed, d.not_rerun, d.unchecked_effects
        );
    }
    if let Some(d) = &r.replay.data
        && (d.empty_writes > 0 || d.untyped_errors > 0)
    {
        let _ = writeln!(
            s,
            "Unobserved empty writes {} · Errors without a recorded class {}",
            d.empty_writes, d.untyped_errors
        );
    }
    if let Some(g) = &r.gate.data {
        if g.passed && g.known_failing > 0 {
            let _ = writeln!(
                s,
                "The saved gate passed with {} known failing cases.",
                g.known_failing
            );
        } else if g.passed {
            s.push_str("The saved unit gate passed.\n");
        } else {
            let _ = writeln!(s, "Failed checks — {}", g.failed.join(", "));
        }
        if let Some(h) = &g.held_out {
            let _ = writeln!(
                s,
                "Held out {} fresh, {} boundary, {} explored and {} perturbed. {} accepted, {} failed. {} outside declared types. Seed {}.",
                h.fresh,
                h.boundary,
                h.explored,
                h.perturbed,
                h.accepted,
                h.failed,
                h.ill_typed,
                h.seed
            );
        } else {
            s.push_str("No held-out comparison counts recorded.\n");
        }
    }
    if let Some(logged) = &r.logged_gate {
        let _ = writeln!(s, "{}", logged.sentence(&r.port));
    }
    if let Some(reason) = &r.coverage_unavailable {
        let _ = writeln!(s, "Input coverage unavailable. {reason}");
    }
    if let Some(c) = &r.coverage {
        let _ = writeln!(
            s,
            "Input coverage — warnings {} · suggestions {} · unrecognized cases {}",
            c.warnings, c.suggestions, c.unrecognized_cases
        );
        for (key, n) in &c.findings {
            let _ = writeln!(s, "  {key}  {n}");
        }
    }
    if let Some(m) = &r.mutation.data {
        let _ = writeln!(
            s,
            "Mutations — {} detected, {} survived, {} invalid, {} inconclusive.",
            m.detected, m.surviving, m.invalid, m.inconclusive
        );
    }
    let _ = write!(s, "{}\n\n{}", r.scope, r.next.text());
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn bridge_dir() -> harness::Scratch {
        let scratch = harness::Scratch(crate::app::temp_dir("confidence-race").unwrap());
        let dir = scratch.path();
        fs::write(
            dir.join(bridge::MANIFEST),
            serde_json::json!({
                "schema": "rust-anything/bridge@1", "root":".", "unit":"unit.ts",
                "language":"ts", "kind":"napi", "crate_name":"demo", "exports":[], "js_only":[]
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname='demo'\nversion='0.1.0'\n",
        )
        .unwrap();
        fs::write(dir.join("unit.ts"), "export const result = 42").unwrap();
        fs::create_dir(dir.join("src")).unwrap();
        scratch
    }

    #[test]
    fn edits_to_executed_original_files_invalidate_the_inspection() {
        let scratch = bridge_dir();
        let dir = scratch.path();
        let manifest = bridge::Manifest::load(dir).unwrap();
        let extra = dir.join("dynamic.ts");
        fs::write(&extra, "export const value = 1").unwrap();
        fs::write(
            dir.join(recording::RECORDED_FROM),
            r#"{"ran":["dynamic.ts"]}"#,
        )
        .unwrap();
        let verified = recording::Verification {
            original_digests: recording::original_digests(dir, &manifest),
            ..Default::default()
        };
        check_original(dir, &manifest, &verified).unwrap();
        fs::write(&extra, "export const value = 2").unwrap();
        assert!(check_original(dir, &manifest, &verified).is_err());
        fs::write(&extra, "export const value = 1").unwrap();
        fs::write(dir.join("unit.ts"), "export const result = 43").unwrap();
        assert!(check_original(dir, &manifest, &verified).is_err());
    }

    #[test]
    fn a_recorded_answer_that_varies_is_not_called_a_new_answer() {
        let scratch = bridge_dir();
        let m = bridge::Manifest::load(scratch.path()).unwrap();
        let next = |changed: usize, unstable: usize| {
            let gate = Gate {
                at: String::new(),
                passed: false,
                failed: vec!["held-out".into()],
                known_failing: 0,
                held_out: Some(gate::HeldOutCounts {
                    changed: changed + unstable,
                    ..Default::default()
                }),
                original: Some(crate::fuzz::OriginalNow {
                    recorded: 5,
                    asked: 5,
                    changed,
                    unstable,
                }),
            };
            original_varies(scratch.path(), &m, &gate)
        };
        assert!(next(0, 0).is_none());
        let unstable = next(0, 1).unwrap();
        assert!(
            unstable
                .reason
                .contains("1 recorded input differently when asked twice"),
            "{}",
            unstable.reason
        );
        assert!(!unstable.reason.contains("Record it again"));
        let changed = next(1, 0).unwrap();
        assert!(changed.reason.contains("no longer gives 1 recorded answer"));
    }

    #[test]
    fn superseded_experiment_cannot_overwrite_newer_results() {
        let scratch = bridge_dir();
        let dir = scratch.path();
        let previous = receipt_id(dir).unwrap();
        let make = || mutation::Report {
            schema: state::schema("mutate"),
            at: state::now(),
            port: state::port_version(dir),
            inputs: state::evidence_id(dir).unwrap(),
            sha256: crate::contract::fingerprint(dir, crate::contract::FILES).unwrap(),
            cases: 1,
            detected: 1,
            surviving: 0,
            invalid: 0,
            inconclusive: 0,
            passed: true,
            hunt_inputs: None,
            keep: None,
            saved: false,
            mutants: vec![mutation::Mutant {
                label: "trial".into(),
                sha256: "a".repeat(64),
                status: mutation::Status::Detected,
                detail: String::new(),
                mismatches: 1,
                hunt: None,
            }],
        };
        let first = make();
        let old = make();
        fs::write(dir.join("src/port.rs"), "pub fn updated() {}").unwrap();
        let stale = publish_mutation(dir, Some(&previous), first).unwrap();
        assert!(stale.passed && !stale.saved);
        assert!(!dir.join(state::LAST_MUTATION).exists());
        let current = publish_mutation(dir, Some(&previous), make()).unwrap();
        assert!(current.saved);
        assert!(!publish_mutation(dir, Some(&previous), old).unwrap().saved);
        assert!(
            !publish_mutation(dir, Some(&previous), make())
                .unwrap()
                .saved
        );
        let saved: mutation::Report = state::load(dir, state::LAST_MUTATION).unwrap();
        assert_eq!(saved.inputs, current.inputs);
        assert!(saved.saved);
    }

    #[test]
    fn a_receipt_is_current_only_for_the_verifier_that_made_it() {
        let scratch = bridge_dir();
        let dir = scratch.path();
        let read = |id: Option<&str>| {
            saved(dir, state::LAST_GATE, "gate", "p", Some("r"), id, |v| {
                Some(v["passed"] == true)
            })
        };
        let write = |made_by: serde_json::Value| {
            let mut receipt = serde_json::json!({
                "schema": state::schema("gate"), "port": "p", "replay_id": "r", "passed": true
            });
            if !made_by.is_null() {
                receipt["verifier_id"] = made_by;
            }
            state::save(dir, state::LAST_GATE, &receipt);
        };
        write("mine".into());
        assert_eq!(read(Some("mine")).status, Status::Current);
        for (made_by, now) in [
            ("mine".into(), Some("other")),
            ("mine".into(), None),
            (serde_json::Value::Null, Some("mine")),
            (serde_json::Value::Null, None),
        ] {
            write(made_by);
            let found = read(now);
            assert_eq!(found.status, Status::Stale, "{now:?}");
            assert_eq!(found.reason, Some(OTHER_VERIFIER));
            assert!(found.data.is_none());
        }
    }
}
