//! Live differential testing: fresh inputs from a new seed, run through the original and the
//! port, mismatches reported and optionally kept in the recording.
//!
//! Every language's record and diff drivers read and write `cases.jsonl`, so a round records
//! its fresh cases there, diffs them, and puts the recording back. Whatever happens, the file
//! the round started from is restored before anything is kept.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::answers::{Answers, Given};
use crate::bridge::{Manifest, RType};
use crate::harness::{self, CASES, DiffOptions, RecordOptions, WORK_DIR};
use crate::inputs::{Boundary, CompleteDomain};
use crate::shrink;
use crate::ts::exports::{LocalType, Param};
use crate::ts::shape::{self, Shape};

/// Which fresh cases `--keep` appends to the recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Keep {
    /// Only the cases where the port differs from the original.
    Mismatches,
    /// Every fresh case.
    All,
}

pub struct FuzzOptions<'a> {
    pub crate_dir: &'a Path,
    /// Fresh cases per function and class in each round.
    pub cases: usize,
    /// The first round's seed; later rounds count up from it. Random when `None`.
    pub seed: Option<u64>,
    /// Keep starting rounds until this much time has passed; one round when `None`.
    pub time: Option<Duration>,
    pub keep: Option<Keep>,
    pub resolve_from: Option<&'a Path>,
    pub node_args: &'a [String],
    /// Run the original in the sandbox `record --sandbox` uses, in every round.
    pub sandbox: bool,
    /// A command that prints each round's inputs in the `record --inputs` format, in place of the
    /// built-in generator. It runs with `RUST_ANYTHING_SEED` (the round's seed) and
    /// `RUST_ANYTHING_CASES` set.
    pub generator: Option<&'a str>,
    pub explore: crate::explore::Bounds,
    /// A shadow module's mismatch journal (`RUST_ANYTHING_SHADOW_JOURNAL`): its calls in place of
    /// generated ones, each run twice through the original, and compared only when both runs agree.
    pub journal: Option<&'a Path>,
}

#[derive(Debug, Default, Serialize)]
pub struct FuzzOutcome {
    /// Replays this run with `--seed`.
    pub seed: u64,
    pub rounds: u64,
    /// Fresh cases run on both sides (inputs the original timed out on are left out).
    pub cases: usize,
    pub passed: usize,
    pub failed: usize,
    /// Exports the port does not provide.
    pub missing: Vec<String>,
    /// The first mismatches: `{ fn, args, expected, actual }`.
    pub mismatches: Vec<Value>,
    /// Cases appended to `cases.jsonl` (`--keep`).
    pub kept: usize,
    pub recording: PathBuf,
    /// Fresh inputs the original could not be recorded on (its result could not be encoded, or it
    /// ended the run): they were not compared.
    #[serde(skip_serializing_if = "is_zero")]
    pub dropped: usize,
    #[serde(skip_serializing_if = "is_zero")]
    pub explored: usize,
    /// What `--journal` found in the journal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub journal: Option<JournalCounts>,
    #[serde(skip_serializing_if = "is_zero")]
    pub nondeterministic: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boundary: Option<Boundary>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub smaller: Vec<Smaller>,
}

/// The calls of a shadow's mismatch journal, by what became of them. A call is compared only when
/// the original gives the same answer twice; it is kept (`--keep`) only when the port then differs.
#[derive(Debug, Default, Serialize)]
pub struct JournalCounts {
    pub path: PathBuf,
    /// Lines in the journal.
    pub lines: usize,
    /// Calls of ported functions the recording did not hold, each once.
    pub new: usize,
    /// Lines of a function this unit does not port (any more).
    pub not_ported: usize,
    /// Calls the recording already holds, or an earlier line of the journal.
    pub repeated: usize,
    /// Calls the original could not be recorded on.
    pub not_recorded: usize,
    /// Calls the original answered differently on its two runs: not compared, never kept.
    pub nondeterministic: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

const SHOWN: usize = 20;

/// The copy of the round's files, under `.rust-anything/`, and the list of which were present.
const RESTORE_DIR: &str = "fuzz-restore";
const RESTORE_LIST: &str = "present.txt";
/// Beside the copy, not in it: what a round that ended writes before it deletes its copy. A copy
/// it cannot delete (a read-only folder, an immutable file, a volume that went read-only) is left
/// with this next to it, and [`put_back_locked`] discards such a copy instead of putting it back.
const RESTORE_FINISHED: &str = "fuzz-restore-finished";

/// Ignore only an absent file. In particular a failed read is not evidence that a
/// recording did not exist, and a failed unlink must prevent snapshot reuse.
fn optional<T>(result: std::io::Result<T>) -> std::io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The files a round writes into and puts back: the recording and the two lists the drivers write.
fn round_files(crate_dir: &Path) -> Vec<PathBuf> {
    let work = crate_dir.join(WORK_DIR);
    vec![
        crate_dir.join(CASES),
        work.join(harness::TIMED_OUT),
        work.join(harness::DROPPED),
    ]
}

fn restore_dir(crate_dir: &Path) -> PathBuf {
    crate_dir.join(WORK_DIR).join(RESTORE_DIR)
}

fn restore_finished(crate_dir: &Path) -> PathBuf {
    crate_dir.join(WORK_DIR).join(RESTORE_FINISHED)
}

fn is_finished(path: &Path) -> Result<bool> {
    let Some(meta) = optional(std::fs::symlink_metadata(path))? else {
        return Ok(false);
    };
    anyhow::ensure!(meta.is_file(), "invalid restore marker {}", path.display());
    Ok(true)
}

/// Restore the recording before accepting any new cases. A top-level run also
/// keeps a disk copy so the next reader can recover after interruption or an I/O
/// failure. A nested exploration only needs the in-memory copy.
pub(crate) struct RestorePoint {
    files: Vec<(PathBuf, Option<Vec<u8>>)>,
    snapshot: Option<PathBuf>,
}

impl RestorePoint {
    pub(crate) fn nested(crate_dir: &Path) -> Result<Self> {
        let mut files = Vec::new();
        for path in round_files(crate_dir) {
            let saved = optional(std::fs::read(&path))
                .with_context(|| format!("saving {}", path.display()))?;
            files.push((path, saved));
        }
        Ok(Self {
            files,
            snapshot: None,
        })
    }

    pub(crate) fn save(crate_dir: &Path) -> Result<Self> {
        let dir = restore_dir(crate_dir);
        let finished = restore_finished(crate_dir);
        // Never clear the marker of a surviving copy. A snapshot without a
        // marker belongs to an interrupted run and must be recovered first.
        if dir.try_exists()? {
            anyhow::ensure!(
                is_finished(&finished)?,
                "recover {} before starting another round",
                dir.display()
            );
            std::fs::remove_dir_all(&dir)
                .with_context(|| format!("removing the previous snapshot {}", dir.display()))?;
        }
        optional(std::fs::remove_file(&finished))?;
        std::fs::create_dir_all(&dir)?;
        let mut present = Vec::new();
        for path in round_files(crate_dir) {
            if path.try_exists()? {
                let name = file_name(&path);
                std::fs::copy(&path, dir.join(&name))?;
                present.push(name);
            }
        }
        let list_tmp = dir.join(format!("{RESTORE_LIST}.tmp"));
        std::fs::write(&list_tmp, present.join("\n"))?;
        std::fs::rename(list_tmp, dir.join(RESTORE_LIST))?;
        let mut point = Self::nested(crate_dir)?;
        point.snapshot = Some(crate_dir.to_owned());
        Ok(point)
    }

    /// Consume the guard once. An error leaves the disk copy unmarked and
    /// intact for the next reader, even if some files were already restored.
    pub(crate) fn restore(mut self) -> Result<()> {
        self.put_back()
    }

    fn rewind(&self) -> Result<()> {
        for (path, saved) in &self.files {
            match saved {
                Some(bytes) => std::fs::write(path, bytes),
                None => optional(std::fs::remove_file(path)).map(|_| ()),
            }
            .with_context(|| format!("restoring {}", path.display()))?;
        }
        Ok(())
    }

    fn put_back(&mut self) -> Result<()> {
        let snapshot = self.snapshot.take();
        let rewound = self.rewind();
        self.files.clear();
        rewound?;
        if let Some(crate_dir) = snapshot {
            retire_snapshot(&crate_dir)?;
        }
        Ok(())
    }
}

impl Drop for RestorePoint {
    fn drop(&mut self) {
        // Early returns and unwinding cannot report a second error. The next
        // reader retries a failed restore from the unmarked snapshot.
        let _ = self.put_back();
    }
}

fn retire_snapshot(crate_dir: &Path) -> Result<()> {
    let finished = restore_finished(crate_dir);
    std::fs::File::create_new(&finished)
        .with_context(|| format!("marking the restored snapshot {}", finished.display()))?;
    if std::fs::remove_dir_all(restore_dir(crate_dir)).is_ok() {
        let _ = std::fs::remove_file(&finished);
    }
    Ok(())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Puts the files of an interrupted round back from its copy, and says so. Caller holds the
/// recording lock.
fn put_back_locked(crate_dir: &Path) -> Result<Option<String>> {
    let dir = restore_dir(crate_dir);
    let finished = restore_finished(crate_dir);
    if !dir.try_exists()? {
        // A marker of a copy this crate no longer has says nothing about the next copy.
        let _ = std::fs::remove_file(&finished);
        return Ok(None);
    }
    if is_finished(&finished)? {
        // The round that made this copy ended: it put the recording back itself, and what it kept
        // is in there now. The copy only outlived the run because the run could not delete it, so
        // it is not one to put back, and the marker stays for as long as the copy does: a copy
        // still there without one would read as an interrupted round's.
        if std::fs::remove_dir_all(&dir).is_ok() {
            let _ = std::fs::remove_file(&finished);
        }
        return Ok(Some(format!(
            "left {CASES} and its lists as they are: {} is the copy of a `fuzz`, `held-out` or \
             state exploration run that finished and could not delete it, and putting it back \
             would undo what that run kept",
            dir.display()
        )));
    }
    let Some(list) = optional(std::fs::read_to_string(dir.join(RESTORE_LIST)))? else {
        // The copy was still being made, so the recording was not touched yet.
        std::fs::remove_dir_all(&dir)?;
        let _ = std::fs::remove_file(&finished);
        return Ok(None);
    };
    let paths = round_files(crate_dir);
    anyhow::ensure!(
        list.lines()
            .all(|name| paths.iter().any(|path| file_name(path) == name)),
        "invalid restore list in {}",
        dir.display()
    );
    for path in paths {
        let name = file_name(&path);
        if list.lines().any(|l| l == name) {
            std::fs::copy(dir.join(&name), &path)?;
        } else {
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
    }
    retire_snapshot(crate_dir)?;
    Ok(Some(format!(
        "restored {CASES} and its lists from the copy an interrupted `fuzz`, `held-out` or state exploration left in {}",
        dir.display()
    )))
}

/// Puts back what an interrupted `fuzz` or `held-out` left in the recording. Does nothing while
/// a run holds the recording lock (a live run is not interrupted). Called by every command that
/// reads the recording before it reads it.
pub fn recover_interrupted(crate_dir: &Path) -> Result<Option<String>> {
    if !restore_dir(crate_dir).try_exists()? {
        return Ok(None);
    }
    let Some(_lock) = RecordingLock::try_take(crate_dir)? else {
        return Ok(None);
    };
    put_back_locked(crate_dir)
}

/// Removes the driver's scratch files (the inputs it was given, what it recorded so far, the
/// diff it wrote) when dropped, also on an error, so inputs the recording does not hold are not
/// left in `.rust-anything/`. Each run writes them again, and nothing reads them in between.
pub(crate) struct Leftovers(Vec<PathBuf>);

impl Leftovers {
    pub(crate) fn of(crate_dir: &Path) -> Self {
        let work = crate_dir.join(WORK_DIR);
        Self(
            [
                "record-inputs.json",
                "record-part.jsonl",
                "record-progress",
                "record-stderr",
                "diff.json",
            ]
            .iter()
            .map(|name| work.join(name))
            .collect(),
        )
    }
}

impl Drop for Leftovers {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// An exclusive lock on one crate's recording for as long as it lives. `fuzz` and `held_out`
/// put their cases into `cases.jsonl` and put the recording back, and `record` replaces it, so
/// none of them may overlap another, nor a command that reads the recording more than once
/// (`diff`, `bench`, `gate`, `report`): it would see a round's temporary cases, or a recording
/// put back over a newer one. The MCP server runs each call on its own thread, so the lock is a
/// file lock; a thread that already holds it takes it again at no cost, so `gate` can hold it
/// across its checks and still call `diff` and `held_out`.
pub struct RecordingLock(Option<(std::fs::File, PathBuf)>);

thread_local! {
    static HELD: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn lock_file(crate_dir: &Path) -> Result<PathBuf> {
    let work = crate_dir.join(WORK_DIR);
    std::fs::create_dir_all(&work)?;
    Ok(work.canonicalize()?.join("recording.lock"))
}

fn held_here(path: &Path) -> bool {
    HELD.with(|held| held.borrow().iter().any(|p| p == path))
}

fn open_lock(path: &Path) -> Result<std::fs::File> {
    Ok(std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?)
}

impl RecordingLock {
    /// Waits for the lock on `crate_dir`'s recording. A folder that is no bridged crate has no
    /// recording to hold, and nothing is written in it.
    pub fn take(crate_dir: &Path) -> Result<Self> {
        if !crate_dir.join(crate::bridge::MANIFEST).is_file() {
            return Ok(Self(None));
        }
        let path = lock_file(crate_dir)?;
        if held_here(&path) {
            return Ok(Self(None));
        }
        let file = open_lock(&path)?;
        loop {
            match file.try_lock() {
                Ok(()) => break,
                Err(std::fs::TryLockError::WouldBlock) if crate::mcp::cancelled() => {
                    bail!("the wait for the recording lock was stopped: the call was cancelled")
                }
                Err(std::fs::TryLockError::WouldBlock) => {
                    std::thread::sleep(Duration::from_millis(50))
                }
                Err(std::fs::TryLockError::Error(e)) => return Err(e.into()),
            }
        }
        HELD.with(|held| held.borrow_mut().push(path.clone()));
        Ok(Self(Some((file, path))))
    }

    /// [`RecordingLock::take`], then puts back what an interrupted `fuzz` or `held-out` left in
    /// the recording, unless this thread already held the lock (its own run is not interrupted).
    pub fn take_recovered(crate_dir: &Path) -> Result<Self> {
        let lock = Self::take(crate_dir)?;
        if lock.0.is_some() && crate::mcp::cancelled() {
            bail!("the recording was left as it was: the call was cancelled");
        }
        if lock.0.is_some()
            && let Some(msg) = put_back_locked(crate_dir)?
        {
            eprintln!("{msg}");
        }
        Ok(lock)
    }

    /// [`RecordingLock::take`] without waiting: `None` when another run holds the lock, this
    /// thread's own included.
    fn try_take(crate_dir: &Path) -> Result<Option<Self>> {
        let path = lock_file(crate_dir)?;
        if held_here(&path) {
            return Ok(None);
        }
        let file = open_lock(&path)?;
        match file.try_lock() {
            Ok(()) => {
                HELD.with(|held| held.borrow_mut().push(path.clone()));
                Ok(Some(Self(Some((file, path)))))
            }
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(e)) => Err(e.into()),
        }
    }
}

impl Drop for RecordingLock {
    fn drop(&mut self) {
        if let Some((file, path)) = self.0.take() {
            HELD.with(|held| held.borrow_mut().retain(|p| *p != path));
            let _ = file.unlock();
        }
    }
}

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn random_seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    splitmix((nanos as u64) ^ u64::from(std::process::id())) % 1_000_000_000
}

/// JavaScript numbers compared by value and object keys sorted, so `1` and `1.0` or an
/// object with its keys in a different order have the same key. Other languages use
/// `norm_for_language` to retain their own numeric distinctions.
pub(crate) fn norm(v: &Value) -> Value {
    norm_for_language(v, crate::lang::Lang::Ts)
}

/// Canonicalizes object keys for every language, but applies JavaScript's number semantics only
/// to TypeScript/JavaScript units. Other languages retain JSON integer and float distinctions.
pub(crate) fn norm_for_language(v: &Value, language: crate::lang::Lang) -> Value {
    match v {
        Value::Number(n) if language == crate::lang::Lang::Ts => n
            .as_f64()
            .and_then(serde_json::Number::from_f64)
            .map_or_else(|| v.clone(), Value::Number),
        Value::Number(_) => v.clone(),
        Value::Array(a) => Value::Array(
            a.iter()
                .map(|item| norm_for_language(item, language))
                .collect(),
        ),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| (k.clone(), norm_for_language(x, language)))
                .collect::<BTreeMap<_, _>>()
                .into_iter()
                .collect(),
        ),
        other => other.clone(),
    }
}

pub(crate) fn key(name: &Value, args: &Value) -> String {
    key_for_language(name, args, crate::lang::Lang::Ts)
}

pub(crate) fn key_for_language(name: &Value, args: &Value, language: crate::lang::Lang) -> String {
    serde_json::to_string(&(
        norm_for_language(name, language),
        norm_for_language(args, language),
    ))
    .unwrap_or_default()
}

fn non_empty_kwargs(c: &Value) -> Option<&Value> {
    c.get("kwargs")
        .filter(|k| k.as_object().is_some_and(|o| !o.is_empty()))
}

/// Structural identity used to deduplicate cases in `seen`, keeping positional `args` and
/// `kwargs` separate so calls with different argument styles stay distinct.
#[cfg(test)]
pub(crate) fn case_id(c: &Value) -> String {
    case_id_for_language(c, crate::lang::Lang::Ts)
}

pub(crate) fn case_id_for_language(c: &Value, language: crate::lang::Lang) -> String {
    if let Some(class) = c.get("class") {
        return serde_json::to_string(&(
            "class",
            norm_for_language(class, language),
            norm_for_language(&c["ctor"], language),
            norm_for_language(&c["calls"], language),
        ))
        .unwrap_or_default();
    }
    serde_json::to_string(&(
        "fn",
        norm_for_language(&c["fn"], language),
        norm_for_language(&c["args"], language),
        non_empty_kwargs(c).map(|v| norm_for_language(v, language)),
    ))
    .unwrap_or_default()
}

/// The key a case is reported under by the language drivers' mismatches: the function and its
/// arguments (with non-empty keyword arguments appended, as Python and Ruby show them), or the
/// class with its constructor arguments and calls.
pub(crate) fn case_keys_for_language(c: &Value, language: crate::lang::Lang) -> Vec<String> {
    let (target, args) = case_mismatch_input(c);
    vec![key_for_language(target, args.as_ref(), language)]
}

pub(crate) fn case_mismatch_input(c: &Value) -> (&Value, std::borrow::Cow<'_, Value>) {
    if let Some(class) = c.get("class") {
        return (
            class,
            std::borrow::Cow::Owned(Value::Array(vec![c["ctor"].clone(), c["calls"].clone()])),
        );
    }
    if let (Some(args), Some(kwargs)) = (c["args"].as_array(), non_empty_kwargs(c)) {
        let mut shown = args.clone();
        shown.push(kwargs.clone());
        return (&c["fn"], std::borrow::Cow::Owned(Value::Array(shown)));
    }
    (&c["fn"], std::borrow::Cow::Borrowed(&c["args"]))
}

pub(crate) fn case_keys(c: &Value) -> Vec<String> {
    case_keys_for_language(c, crate::lang::Lang::Ts)
}

pub(crate) fn lines(text: &str) -> impl Iterator<Item = (&str, Value)> {
    crate::recording::case_lines(text)
        .filter_map(|(_, line)| harness::parse_deep(line).ok().map(|v| (line, v)))
}

/// The options `record_with` and `diff_text` take for a round of `count` cases per function.
fn drivers<'a>(
    crate_dir: &'a Path,
    count: usize,
    resolve_from: Option<&'a Path>,
    node_args: &'a [String],
    sandbox: bool,
) -> (RecordOptions<'a>, DiffOptions<'a>) {
    (
        RecordOptions {
            crate_dir,
            count,
            inputs: None,
            module: None,
            resolve_from,
            node_args,
            sandbox,
        },
        DiffOptions {
            crate_dir,
            module: None,
            ignore_key_order: false,
            node_args,
            float_tolerance: None,
        },
    )
}

struct Round {
    ran: String,
    dropped: usize,
    nondeterministic: usize,
    again: String,
    diff: harness::DiffOutcome,
}

struct Sides<'a> {
    record_opts: &'a RecordOptions<'a>,
    diff_opts: &'a DiffOptions<'a>,
    manifest: &'a Manifest,
    permissions: Option<&'a [Value]>,
    point: &'a RestorePoint,
    answers: Answers,
}

impl<'a> Sides<'a> {
    fn new(
        record_opts: &'a RecordOptions<'a>,
        diff_opts: &'a DiffOptions<'a>,
        manifest: &'a Manifest,
        permissions: Option<&'a [Value]>,
        point: &'a RestorePoint,
    ) -> Self {
        Self {
            record_opts,
            diff_opts,
            manifest,
            permissions,
            point,
            answers: Answers::of(manifest),
        }
    }

    fn id(&self, case: &Value) -> String {
        case_id_for_language(case, self.manifest.language)
    }

    fn ask(&self, cases: &[Value]) -> Result<String> {
        let _leftovers = Leftovers::of(self.record_opts.crate_dir);
        harness::record_with(self.record_opts, self.manifest, cases)?;
        let recording = self.record_opts.crate_dir.join(CASES);
        Ok(std::fs::read_to_string(recording).unwrap_or_default())
    }

    fn answered(&self, cases: &[Value], text: &str) -> Vec<Value> {
        let ids: HashSet<String> = lines(text).map(|(_, c)| self.id(&c)).collect();
        cases
            .iter()
            .filter(|c| ids.contains(&self.id(c)))
            .cloned()
            .collect()
    }

    fn steady(&self, first: &str, cases: &[Value]) -> Result<(String, usize)> {
        let mut second = Given::of(&self.ask(cases)?, self.manifest.language);
        let (mut steady, mut changed) = (String::new(), 0);
        for (line, c) in lines(first) {
            if second.take(&c).is_some_and(|b| self.answers.same(&c, &b)) {
                steady.push_str(line);
                steady.push('\n');
            } else {
                changed += 1;
            }
        }
        Ok((steady, changed))
    }

    /// When not one of the inputs could be recorded (the original timed out on all of them, or the
    /// driver dropped them), the returned recording is empty and nothing is diffed: the caller says
    /// what that means for its run, since an empty diff reads as "0 of 0 match", a pass.
    fn round(&self, cases: &[Value], sample: &[Value]) -> Result<Round> {
        let asked: Vec<Value> = cases.iter().chain(sample).cloned().collect();
        let text = self.ask(&asked)?;
        let lost = harness::last_dropped(self.record_opts.crate_dir);
        let sampled: HashSet<String> = sample.iter().map(|c| self.id(c)).collect();
        let (mut first, mut again) = (String::new(), String::new());
        for (line, c) in lines(&text) {
            let to = if sampled.contains(&self.id(&c)) {
                &mut again
            } else {
                &mut first
            };
            to.push_str(line);
            to.push('\n');
        }
        let missing = sample.len().saturating_sub(lines(&again).count());
        let mut round = Round {
            ran: String::new(),
            dropped: lost.saturating_sub(missing),
            nondeterministic: 0,
            again,
            diff: harness::DiffOutcome::default(),
        };
        if first.is_empty() {
            return Ok(round);
        }
        let answered = self.answered(cases, &first);
        if answered.len() < cases.len() {
            first = self.ask(&answered)?;
        }
        (round.ran, round.nondeterministic) = self.steady(&first, &answered)?;
        self.point.rewind()?;
        if !round.ran.is_empty() {
            // A port that loops on an input the recording never had must fail the check, not hang it.
            // `RUST_ANYTHING_COMMAND_TIMEOUT` replaces the default, as for every outside program.
            let limit = crate::process::limit(harness::case_timeout() * 12);
            round.diff = diff_recorded(
                self.diff_opts,
                self.manifest,
                &round.ran,
                answered.len(),
                self.permissions,
                limit,
            )?;
        }
        Ok(round)
    }

    /// Leaves out a large declared domain the original would answer too slowly, measured on its
    /// first calls.
    fn leave_out_slow_domains(&self, added: &mut crate::inputs::Added) -> Result<()> {
        let mut left = DOMAIN_TIME;
        for domain in added.large_domains() {
            let calls = added.calls_of(&domain.function);
            let asked = &calls[..crate::boundaries::MAX_CASES.min(calls.len())];
            let share =
                |time: Duration| time.mul_f64(asked.len() as f64 / (2 * calls.len()) as f64);
            let started = Instant::now();
            let start_up = self.ask(&asked[..1]).map(|_| started.elapsed());
            let cost = start_up.and_then(|start_up| {
                let started = Instant::now();
                let _deadline = harness::Deadline::at(started + start_up * 2 + share(left));
                self.ask(asked)?;
                let spent = started.elapsed().saturating_sub(start_up);
                Ok(spent.mul_f64((2 * calls.len()) as f64 / asked.len() as f64))
            });
            self.point.rewind()?;
            if crate::mcp::cancelled() {
                bail!("the run was stopped: the call was cancelled");
            }
            match cost {
                Ok(cost) if cost <= left => left -= cost,
                _ => added.leave_out(&domain),
            }
        }
        Ok(())
    }

    fn ask_in_order(&self, asked: &[Asked]) -> Result<Vec<Option<Value>>> {
        let inputs: Vec<Value> = asked.iter().map(|a| a.input.clone()).collect();
        let text = self.ask(&inputs);
        self.point.rewind()?;
        let mut given = Given::of(&text?, self.manifest.language);
        Ok(inputs.iter().map(|c| given.take(c)).collect())
    }

    fn recheck(&self, asked: &[Asked], limit: Option<Duration>) -> Result<Option<Recheck>> {
        let started = Instant::now();
        let first = {
            let _deadline = limit.map(|limit| harness::Deadline::at(started + limit));
            let first = self.ask_in_order(asked);
            if harness::Deadline::passed() && !crate::mcp::cancelled() {
                return Ok(None);
            }
            first?
        };
        let took = started.elapsed();
        let moved: Vec<usize> = (0..asked.len())
            .filter(|&i| {
                first[i]
                    .as_ref()
                    .is_none_or(|now| !self.answers.same(&asked[i].recorded, now))
            })
            .collect();
        let mut out = Recheck {
            now: first,
            moved: Vec::new(),
        };
        if moved.is_empty() {
            return Ok(Some(out));
        }
        crate::app::wait_between_passes()?;
        let second = {
            let _deadline =
                limit.map(|limit| harness::Deadline::at(Instant::now() + limit.max(took * 2)));
            let second = self.ask_in_order(asked);
            if harness::Deadline::passed() && !crate::mcp::cancelled() {
                vec![None; asked.len()]
            } else {
                second?
            }
        };
        for at in moved {
            let steady = match (&out.now[at], &second[at]) {
                (Some(a), Some(b)) => self.answers.same(a, b),
                (None, None) => true,
                _ => false,
            };
            out.moved.push(Moved {
                at,
                then: second[at].clone(),
                steady,
            });
        }
        Ok(Some(out))
    }

    fn smaller(&self, failures: &Failures, time: Duration) -> Result<Vec<Smaller>> {
        let mut out = Vec::new();
        if failures.0.is_empty() {
            return Ok(out);
        }
        let end = Instant::now() + time;
        let _deadline = harness::Deadline::at(end);
        let signatures = shrink::Signatures::of(self.manifest)?;
        let expired = || Instant::now() >= end;
        for failure in &failures.0 {
            let started = Instant::now();
            let mut shown: HashMap<String, Value> = HashMap::new();
            let found = shrink::search(
                &signatures,
                &failure.input,
                shrink::Limits::default(),
                &expired,
                &mut |batch| self.still_shows(batch, &failure.group, end, &mut shown),
            );
            self.point.rewind()?;
            if crate::mcp::cancelled() {
                bail!("making a failing input smaller was stopped: the call was cancelled");
            }
            let Ok(s) = found else { continue };
            let Some(mismatch) = shown.remove(&self.id(&s.case)).filter(|_| s.changed) else {
                continue;
            };
            out.push(Smaller {
                mismatch,
                from_chars: s.from_chars,
                to_chars: s.to_chars,
                rounds: s.rounds,
                tried: s.tried,
                complete: s.complete,
                stopped: s.stopped,
                ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            });
        }
        Ok(out)
    }

    fn still_shows(
        &self,
        batch: &[Value],
        group: &str,
        end: Instant,
        shown: &mut HashMap<String, Value>,
    ) -> Result<Vec<bool>> {
        let none = || vec![false; batch.len()];
        let first = self.ask(batch)?;
        self.point.rewind()?;
        if lines(&first).next().is_none() {
            return Ok(none());
        }
        let answered = self.answered(batch, &first);
        let left = end
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(1));
        let d = diff_recorded(
            self.diff_opts,
            self.manifest,
            &first,
            answered.len(),
            self.permissions,
            left,
        )?;
        let ids: Vec<String> = lines(&first).map(|(_, c)| self.id(&c)).collect();
        let found: HashMap<&String, &Value> = d
            .mismatches
            .iter()
            .filter(|m| {
                !harness::missing_result(m, &d.missing) && crate::mismatch::group_of(m) == group
            })
            .filter_map(|m| Some((ids.get(case_index(m)?)?, m)))
            .collect();
        if found.is_empty() {
            return Ok(none());
        }
        let (steady, _) = self.steady(&first, &answered)?;
        let steady: HashSet<String> = lines(&steady).map(|(_, c)| self.id(&c)).collect();
        Ok(batch
            .iter()
            .map(|c| {
                let id = self.id(c);
                let Some(m) = found.get(&id).filter(|_| steady.contains(&id)) else {
                    return false;
                };
                shown.insert(id, (*m).clone());
                true
            })
            .collect())
    }
}

fn case_index(mismatch: &Value) -> Option<usize> {
    usize::try_from(mismatch["case_number"].as_u64()?)
        .ok()?
        .checked_sub(1)
}

pub(crate) struct Asked {
    pub(crate) line: usize,
    input: Value,
    pub(crate) recorded: Value,
}

pub(crate) struct Moved {
    pub(crate) at: usize,
    pub(crate) then: Option<Value>,
    pub(crate) steady: bool,
}

pub(crate) struct Recheck {
    pub(crate) now: Vec<Option<Value>>,
    pub(crate) moved: Vec<Moved>,
}

impl Recheck {
    pub(crate) fn changed(&self) -> usize {
        self.moved.iter().filter(|m| m.steady).count()
    }

    pub(crate) fn varies(&self) -> usize {
        self.moved.len() - self.changed()
    }
}

/// What the original answers now to the inputs in the recording.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct OriginalNow {
    /// Recorded inputs of the functions this crate ports.
    pub recorded: usize,
    /// How many of them were asked again.
    pub asked: usize,
    /// Answers that differ from the recorded one, the same on two runs.
    pub changed: usize,
    /// Answers that differ from the recorded one and from one run to the next.
    pub unstable: usize,
}

impl OriginalNow {
    pub(crate) fn of(recheck: &Recheck) -> Self {
        Self {
            recorded: recheck.now.len(),
            asked: recheck.now.len(),
            changed: recheck.changed(),
            unstable: recheck.varies(),
        }
    }

    pub fn changed_line(&self) -> Option<String> {
        (self.changed > 0).then(|| {
            format!(
                "the original changed since it was recorded: {} of the {} recorded {} different now",
                crate::report::count(self.changed, "answer"),
                self.recorded,
                if self.changed == 1 { "is" } else { "are" }
            )
        })
    }

    pub fn asked_line(&self) -> Option<String> {
        if self.recorded == 0 {
            None
        } else if self.asked < self.recorded {
            Some(format!(
                "asked again {} of {} recorded inputs, because the original was too slow to ask \
                 them all in {} seconds (`rust-anything drift` asks them all)",
                self.asked,
                self.recorded,
                ASK_AGAIN_TIME.as_secs()
            ))
        } else if self.changed + self.unstable == 0 {
            Some(format!(
                "asked again, the original gives the recorded answer to all {}",
                crate::report::count(self.recorded, "recorded input")
            ))
        } else {
            None
        }
    }
}

pub(crate) struct AskOptions<'a> {
    pub(crate) crate_dir: &'a Path,
    pub(crate) resolve_from: Option<&'a Path>,
    pub(crate) node_args: &'a [String],
    pub(crate) sandbox: bool,
    pub(crate) limit: Option<Duration>,
}

pub(crate) struct AskedAgain {
    pub(crate) cases: usize,
    pub(crate) asked: Vec<Asked>,
    pub(crate) recheck: Option<Recheck>,
    pub(crate) port: Option<Result<PortAnswers>>,
}

/// For each line of the recording asked again, whether the port fails the recorded answer and
/// whether it fails the new one.
pub(crate) struct PortAnswers(HashMap<usize, (bool, bool)>);

impl PortAnswers {
    pub(crate) fn gives(&self, line: usize) -> Option<&'static str> {
        Some(match self.0.get(&line)? {
            (false, true) => "old",
            (true, false) => "new",
            (false, false) => "both",
            (true, true) => "neither",
        })
    }
}

/// Asks the original every recorded input again, in recorded order, and puts the recording back
/// as it was. With `port`, the built port is compared with both answers when one changed.
pub(crate) fn ask_again(opts: &AskOptions, port: bool) -> Result<AskedAgain> {
    let crate_dir = std::path::absolute(opts.crate_dir)?;
    let manifest = Manifest::load(&crate_dir)?;
    harness::check_node_flags(None, opts.resolve_from, opts.node_args, &manifest)?;
    let _lock = RecordingLock::take_recovered(&crate_dir)?;
    let text = harness::readable_recording(&crate_dir)?;
    let recorded: Vec<Value> = lines(&text).map(|(_, c)| c).collect();
    let (record_opts, diff_opts) = drivers(
        &crate_dir,
        1,
        opts.resolve_from,
        opts.node_args,
        opts.sandbox,
    );
    let asked = recorded_inputs(&record_opts, &manifest, &recorded)?;
    if asked.is_empty() {
        return Ok(AskedAgain {
            cases: recorded.len(),
            asked,
            recheck: None,
            port: None,
        });
    }
    let point = RestorePoint::save(&crate_dir)?;
    let sides = Sides::new(&record_opts, &diff_opts, &manifest, None, &point);
    let recheck = sides.recheck(&asked, opts.limit)?;
    point.restore()?;
    let _ = std::fs::remove_dir_all(crate_dir.join(WORK_DIR).join("coverage"));
    let port = recheck
        .as_ref()
        .filter(|r| port && r.changed() > 0)
        .map(|r| port_answers(&diff_opts, &manifest, &text, &asked, r));
    Ok(AskedAgain {
        cases: recorded.len(),
        asked,
        recheck,
        port,
    })
}

fn port_answers(
    diff_opts: &DiffOptions,
    manifest: &Manifest,
    text: &str,
    asked: &[Asked],
    recheck: &Recheck,
) -> Result<PortAnswers> {
    harness::ensure_built(diff_opts.crate_dir, manifest)?;
    let _leftovers = Leftovers::of(diff_opts.crate_dir);
    let fails = |text: &str| -> Result<Vec<bool>> {
        let limit = crate::process::limit(harness::case_timeout() * 12);
        let count = lines(text).count();
        let d = diff_recorded(diff_opts, manifest, text, count, None, limit)?;
        let mut failures = harness::ReplayFailures::new(&d, "replay")?;
        lines(text).map(|(_, c)| failures.take(&c)).collect()
    };
    let old = fails(text)?;
    let answered: Vec<(usize, &Value)> = asked
        .iter()
        .zip(&recheck.now)
        .filter_map(|(a, now)| Some((a.line, now.as_ref()?)))
        .collect();
    let now: String = answered.iter().map(|(_, c)| format!("{c}\n")).collect();
    let new = if answered.is_empty() {
        Vec::new()
    } else {
        fails(&now)?
    };
    let mut out: HashMap<usize, (bool, bool)> = asked
        .iter()
        .filter_map(|a| Some((a.line, (*old.get(a.line)?, true))))
        .collect();
    for ((line, _), failed) in answered.iter().zip(new) {
        if let Some(entry) = out.get_mut(line) {
            entry.1 = failed;
        }
    }
    Ok(PortAnswers(out))
}

const SHRINK_TIME: Duration = Duration::from_secs(30);
const DOMAIN_TIME: Duration = Duration::from_secs(20);
const SHRUNK_GROUPS: usize = 5;

struct Failure {
    group: String,
    size: usize,
    input: Value,
}

#[derive(Default)]
struct Failures(Vec<Failure>);

impl Failures {
    fn add(&mut self, round: &Round, inputs: &[Value], language: crate::lang::Lang) {
        if round.diff.mismatches.is_empty()
            || !matches!(language, crate::lang::Lang::Ts | crate::lang::Lang::Python)
        {
            return;
        }
        let by_id: HashMap<String, &Value> = inputs
            .iter()
            .map(|c| (case_id_for_language(c, language), c))
            .collect();
        let ran: Vec<String> = lines(&round.ran)
            .map(|(_, c)| case_id_for_language(&c, language))
            .collect();
        for m in &round.diff.mismatches {
            if harness::missing_result(m, &round.diff.missing) {
                continue;
            }
            let Some(input) = case_index(m)
                .and_then(|i| ran.get(i))
                .and_then(|id| by_id.get(id))
            else {
                continue;
            };
            let (group, size) = (crate::mismatch::group_of(m), m["args"].to_string().len());
            let at = self.0.iter().position(|f| f.group == group);
            let failure = || Failure {
                group: group.clone(),
                size,
                input: (*input).clone(),
            };
            match at {
                Some(i) if size < self.0[i].size => self.0[i] = failure(),
                None if self.0.len() < SHRUNK_GROUPS => self.0.push(failure()),
                _ => {}
            }
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Smaller {
    pub mismatch: Value,
    pub from_chars: usize,
    pub to_chars: usize,
    pub rounds: usize,
    pub tried: usize,
    pub complete: bool,
    pub stopped: shrink::Stop,
    #[serde(skip)]
    pub ms: u64,
}

impl Smaller {
    pub fn note(&self) -> String {
        format!(
            "made smaller from {} to {} in {}{}",
            crate::report::count(self.from_chars, "character"),
            self.to_chars,
            crate::report::count(self.rounds, "round"),
            if self.complete {
                "; the smallest one the search found, not the smallest possible"
            } else {
                "; the search ended early, so a smaller one may exist"
            }
        )
    }
}

/// Diffs the `count` inputs `recorded` holds against the port.
fn diff_recorded(
    diff_opts: &DiffOptions,
    manifest: &Manifest,
    recorded: &str,
    count: usize,
    permissions: Option<&[Value]>,
    limit: Duration,
) -> Result<harness::DiffOutcome> {
    let exact = harness::diff_text_within(diff_opts, manifest, recorded, Some(limit)).with_context(|| {
        format!(
            "running the port on {count} inputs not in the recording (a port that loops on one is \
             stopped after {}s)",
            crate::process::seconds_text(limit)
        )
    })?;
    match permissions {
        Some(entries) => harness::settle_replay(diff_opts, exact, entries, None),
        None => harness::settle(diff_opts, exact),
    }
}

/// What `fuzz --journal` prints before the mismatches; `None` for a run of generated inputs.
pub fn journal_lines(f: &FuzzOutcome) -> Option<Vec<String>> {
    let j = f.journal.as_ref()?;
    let calls = |n: usize| crate::report::count(n, "call");
    let mut lines = vec![format!(
        "{}: {}, {} new to the recording ({} already recorded or repeated, {} of functions not \
         ported)",
        j.path.display(),
        crate::report::count(j.lines, "line"),
        calls(j.new),
        j.repeated,
        j.not_ported,
    )];
    if j.nondeterministic > 0 {
        lines.push(format!(
            "{} answered differently by the original on two runs: not compared, not kept",
            calls(j.nondeterministic)
        ));
    }
    if j.not_recorded > 0 {
        lines.push(format!(
            "{} the original could not be recorded on",
            calls(j.not_recorded)
        ));
    }
    if f.cases > 0 {
        lines.push(format!(
            "{}/{} reproducible calls match the port",
            f.passed, f.cases
        ));
    }
    if !f.missing.is_empty() {
        lines.push(format!("Missing exports: {}", f.missing.join(", ")));
    }
    if f.kept > 0 {
        lines.push(format!(
            "Kept {} in {}: the next diff and gate check them",
            crate::report::count(f.kept, "case"),
            f.recording.display()
        ));
    } else if f.failed > 0 {
        lines.push("Add --keep to append the calls the port gets wrong to the recording".into());
    }
    Some(lines)
}

/// The new calls of a shadow's journal, as `record --inputs` lines, and what became of the rest.
fn journal_inputs(
    journal: &Path,
    text: &str,
    manifest: &Manifest,
    seen: &mut HashSet<String>,
) -> Result<(String, JournalCounts)> {
    let mut counts = JournalCounts {
        path: journal.to_path_buf(),
        ..JournalCounts::default()
    };
    let mut inputs = String::new();
    for (i, line) in crate::lang::without_bom(text)
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let at = || format!("{}:{}", journal.display(), i + 1);
        counts.lines += 1;
        let entry =
            harness::parse_deep(line).with_context(|| format!("{}: not a JSON line", at()))?;
        let Some(name) = entry["fn"].as_str().filter(|n| !n.is_empty()) else {
            bail!("{}: \"fn\" is missing", at());
        };
        if !entry["args"].is_array() {
            bail!("{}: \"args\" must be an array of arguments", at());
        }
        if !manifest.exports.iter().any(|f| f.name == name) {
            counts.not_ported += 1;
            continue;
        }
        let mut input = serde_json::json!({ "fn": name, "args": entry["args"] });
        if let Some(kwargs) = non_empty_kwargs(&entry) {
            input["kwargs"] = kwargs.clone();
        }
        input[crate::recording::FROM] = serde_json::json!({
            "source": "shadow",
            "file": journal.display().to_string(),
            "line": i + 1,
        });
        if !seen.insert(case_id_for_language(&input, manifest.language)) {
            counts.repeated += 1;
            continue;
        }
        inputs.push_str(&serde_json::to_string(&input)?);
        inputs.push('\n');
        counts.new += 1;
    }
    Ok((inputs, counts))
}

/// The recorded lines of `first` that `second` recorded the same, how many `first` holds, and how
/// many of those `second` recorded otherwise.
fn steady_lines(first: &str, second: &str, language: crate::lang::Lang) -> (String, usize, usize) {
    let mut again: HashMap<String, Value> = lines(second)
        .map(|(_, c)| (case_id_for_language(&c, language), c))
        .collect();
    let (mut steady, mut recorded, mut changed) = (String::new(), 0, 0);
    for (line, c) in lines(first) {
        recorded += 1;
        // Each second observation can verify one first observation. Object
        // iteration order can be observable even when JSON equality ignores it.
        if again
            .remove(&case_id_for_language(&c, language))
            .is_some_and(|other| crate::recording::same_listed_value(&other, &c))
        {
            steady.push_str(line);
            steady.push('\n');
        } else {
            changed += 1;
        }
    }
    (steady, recorded, changed)
}

/// `fuzz --journal`: the calls a shadow journaled, run twice through the original; a call whose
/// two answers agree is compared with the port, and `--keep` appends the ones that still differ.
fn from_journal(
    opts: &FuzzOptions,
    journal: &Path,
    crate_dir: &Path,
    manifest: &Manifest,
    mut outcome: FuzzOutcome,
) -> Result<FuzzOutcome> {
    let text = std::fs::read_to_string(journal)
        .with_context(|| format!("reading the journal {}", journal.display()))?;
    let recording = crate_dir.join(CASES);
    let original = optional(std::fs::read_to_string(&recording))?.unwrap_or_default();
    let mut seen: HashSet<String> = lines(&original)
        .map(|(_, c)| case_id_for_language(&c, manifest.language))
        .collect();
    let (inputs, mut counts) = journal_inputs(journal, &text, manifest, &mut seen)?;
    let (record_opts, diff_opts) = drivers(
        crate_dir,
        opts.cases,
        opts.resolve_from,
        opts.node_args,
        opts.sandbox,
    );
    let cases = harness::parse_inputs(&record_opts, manifest, &inputs, |n| {
        format!("new call {n} of {}", journal.display())
    })?;
    outcome.seed = 0;
    let mut keep = String::new();
    if !cases.is_empty() {
        let point = RestorePoint::save(crate_dir)?;
        let leftovers = Leftovers::of(crate_dir);
        harness::record_with(&record_opts, manifest, &cases)?;
        let first = std::fs::read_to_string(&recording).unwrap_or_default();
        harness::record_with(&record_opts, manifest, &cases)?;
        let second = std::fs::read_to_string(&recording).unwrap_or_default();
        let (steady, recorded, changed) = steady_lines(&first, &second, manifest.language);
        counts.not_recorded = cases.len().saturating_sub(recorded);
        counts.nondeterministic = changed;
        if !steady.is_empty() {
            std::fs::write(&recording, &steady)?;
            crate::recording::stamp_recording(&recording, &cases, manifest.language)?;
            let steady = std::fs::read_to_string(&recording)?;
            drop(leftovers);
            point.rewind()?;
            let limit = crate::process::limit(harness::case_timeout() * 12);
            let count = recorded - changed;
            let d = diff_recorded(&diff_opts, manifest, &steady, count, None, limit)?;
            outcome.cases = d.total;
            outcome.passed = d.passed;
            outcome.failed = d.failed;
            let mut failures = harness::ReplayFailures::new(&d, "replay")?;
            for (line, c) in lines(&steady) {
                let wanted = match opts.keep {
                    Some(Keep::All) => true,
                    Some(Keep::Mismatches) => failures.take(&c)?,
                    None => false,
                };
                if wanted {
                    keep.push_str(line);
                    keep.push('\n');
                    outcome.kept += 1;
                }
            }
            outcome.missing = d.missing;
            outcome.mismatches = d.mismatches.into_iter().take(SHOWN).collect();
        }
        point.restore()?;
    }
    outcome.journal = Some(counts);
    append_kept(&recording, original, &keep, harness::unicode_env())?;
    Ok(outcome)
}

/// The error for a held-out run that generated inputs and recorded none.
fn nothing_recorded(crate_dir: &Path, generated: usize, seed: u64) -> anyhow::Error {
    let timed_out = std::fs::read_to_string(crate_dir.join(WORK_DIR).join(harness::TIMED_OUT))
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<Value>>(&t).ok())
        .map_or(0, |t| t.len());
    let dropped = harness::last_dropped(crate_dir);
    anyhow::anyhow!(
        "{generated} input{} generated, and none could be recorded ({timed_out} timed out in the \
         original, {dropped} could not be recorded: its result could not be encoded, or it ended \
         the run): nothing was compared, so this is not a pass (seed {seed}, replay with \
         --held-out-seed {seed}). Raise RUST_ANYTHING_CASE_TIMEOUT (seconds), or check that the \
         original runs",
        if generated == 1 { " was" } else { "s were" },
    )
}

pub fn fuzz(opts: &FuzzOptions) -> Result<FuzzOutcome> {
    let crate_dir = std::path::absolute(opts.crate_dir)?;
    let manifest = Manifest::load(&crate_dir)?;
    crate::harness::check_node_flags(None, opts.resolve_from, opts.node_args, &manifest)?;
    crate::harness::ensure_built(&crate_dir, &manifest)?;
    if opts.cases == 0 {
        bail!("`--cases` must be at least 1");
    }
    if opts.journal.is_some()
        && (opts.generator.is_some() || opts.seed.is_some() || opts.time.is_some())
    {
        bail!(
            "`--journal` replays the calls a shadow journaled: it takes no `--generator`, `--seed` \
             or `--time`"
        );
    }
    if opts.sandbox {
        crate::process::sandbox_tool()?;
    }
    let _lock = RecordingLock::take_recovered(&crate_dir)?;
    let seed = opts.seed.unwrap_or_else(random_seed);
    let recording = crate_dir.join(CASES);
    let original = optional(std::fs::read_to_string(&recording))?.unwrap_or_default();
    let recorded: Vec<Value> = lines(&original).map(|(_, c)| c).collect();
    let mut seen: HashSet<String> = recorded
        .iter()
        .map(|case| case_id_for_language(case, manifest.language))
        .collect();
    let (record_opts, diff_opts) = drivers(
        &crate_dir,
        opts.cases,
        opts.resolve_from,
        opts.node_args,
        opts.sandbox,
    );
    let mut outcome = FuzzOutcome {
        seed,
        recording: recording.clone(),
        ..FuzzOutcome::default()
    };
    if let Some(journal) = opts.journal {
        return from_journal(opts, journal, &crate_dir, &manifest, outcome);
    }
    let mut keep = String::new();
    let mut empty_rounds = 0;
    let mut unrecorded = 0;
    let started = Instant::now();
    let point = RestorePoint::save(&crate_dir)?;
    let sides = Sides::new(&record_opts, &diff_opts, &manifest, None, &point);
    let effects = recorded.iter().any(has_effects);
    let port = std::fs::read_to_string(crate_dir.join("src/port.rs")).ok();
    let mut failures = Failures::default();
    let rounds = {
        (|| -> Result<()> {
            loop {
                if crate::mcp::cancelled() {
                    bail!("fuzz was stopped: the call was cancelled");
                }
                let round_seed = seed.wrapping_add(outcome.rounds);
                outcome.rounds += 1;
                let salt = splitmix(round_seed) | 0x100;
                let generated = match opts.generator {
                    Some(command) => {
                        from_generator(command, &record_opts, &manifest, round_seed, opts.cases)?
                    }
                    None => {
                        let mut cases = harness::generate_cases_salted(
                            &record_opts,
                            &manifest,
                            salt,
                            &recorded,
                        )?
                        .cases;
                        if outcome.boundary.as_ref().is_none_or(|b| b.left_out > 0) {
                            let mut added = crate::inputs::added(&crate::inputs::Wanted {
                                opts: &record_opts,
                                manifest: &manifest,
                                port: port.as_deref(),
                                bases: &cases,
                                effects,
                                salt,
                            })?;
                            sides.leave_out_slow_domains(&mut added)?;
                            cases.extend(added.cases);
                            outcome.boundary = Some(added.boundary);
                        }
                        cases
                    }
                };
                let mut fresh: Vec<Value> = generated
                    .into_iter()
                    .filter(|c| seen.insert(case_id_for_language(c, manifest.language)))
                    .collect();
                let explored_ids = add_explored(
                    &record_opts,
                    &manifest,
                    opts.explore,
                    salt,
                    &mut seen,
                    &mut fresh,
                )?;
                if fresh.is_empty() {
                    // This round's seed made nothing new. With a time budget the next round has
                    // another seed; a generator that stays exhausted is given up on.
                    empty_rounds += 1;
                    let more = opts.time.is_some_and(|budget| started.elapsed() < budget);
                    if more && empty_rounds < 1000 {
                        continue;
                    }
                    break;
                }
                let round = sides.round(&fresh, &[])?;
                failures.add(&round, &fresh, manifest.language);
                let Round {
                    ran,
                    dropped,
                    nondeterministic,
                    diff: d,
                    ..
                } = round;
                outcome.nondeterministic += nondeterministic;
                if lines(&ran).next().is_none() && nondeterministic == 0 {
                    // Nothing of this round could be recorded: keep what earlier rounds found, and
                    // let the check after the loop say so if no round compared anything.
                    unrecorded += fresh.len();
                }
                outcome.dropped += dropped;
                outcome.explored += lines(&ran)
                    .filter(|(_, c)| {
                        explored_ids.contains(&case_id_for_language(c, manifest.language))
                    })
                    .count();
                outcome.cases += d.total;
                outcome.passed += d.passed;
                outcome.failed += d.failed;
                for m in &d.missing {
                    if !outcome.missing.contains(m) {
                        outcome.missing.push(m.clone());
                    }
                }
                let mut failures = harness::ReplayFailures::new(&d, "replay")?;
                for (line, c) in lines(&ran) {
                    let wanted = match opts.keep {
                        Some(Keep::All) => true,
                        Some(Keep::Mismatches) => failures.take(&c)?,
                        None => false,
                    };
                    if wanted {
                        let from = serde_json::json!({
                            "source": "fuzz",
                            "seed": round_seed,
                            "round": outcome.rounds,
                        });
                        keep.push_str(&crate::recording::with_from(line, &from));
                        keep.push('\n');
                        outcome.kept += 1;
                    }
                }
                let room = SHOWN.saturating_sub(outcome.mismatches.len());
                outcome
                    .mismatches
                    .extend(d.mismatches.into_iter().take(room));
                if opts.time.is_none_or(|budget| started.elapsed() >= budget) {
                    break;
                }
            }
            Ok(())
        })()
    };
    if rounds.is_ok() {
        outcome.smaller = sides.smaller(&failures, SHRINK_TIME)?;
    }
    point.restore()?;
    let _ = std::fs::remove_dir_all(crate_dir.join(WORK_DIR).join("coverage"));
    if let Err(e) = rounds {
        if outcome.kept == 0 {
            return Err(e);
        }
        append_kept(&recording, original, &keep, harness::unicode_env())?;
        return Err(e.context(format!(
            "round {} failed; the {} case{} kept from the rounds before it {} appended to {}",
            outcome.rounds,
            outcome.kept,
            if outcome.kept == 1 { "" } else { "s" },
            if outcome.kept == 1 { "was" } else { "were" },
            CASES,
        )));
    }
    // Inputs were generated but none could be recorded and compared: nothing was verified, and
    // that is a failure of the run, not "nothing new to try" (which `main` reports as such).
    if outcome.cases == 0 && (outcome.dropped > 0 || unrecorded > 0) {
        let n = outcome.dropped.max(unrecorded);
        bail!(
            "no fresh cases were compared: {n} generated input{} could not be recorded (the \
             original timed out, its result could not be encoded, or it ended the run). Check \
             the original on those inputs, raise RUST_ANYTHING_CASE_TIMEOUT, or try another \
             --seed",
            if n == 1 { "" } else { "s" },
        );
    }
    if outcome.cases == 0 && outcome.nondeterministic > 0 {
        bail!(
            "no fresh cases were compared: the original answered {} differently on two runs, which \
             says nothing about the port. If it reads the clock or random numbers, record again \
             with --pin-clock",
            crate::report::count(outcome.nondeterministic, "input"),
        );
    }
    append_kept(&recording, original, &keep, harness::unicode_env())?;
    Ok(outcome)
}

fn has_effects(case: &Value) -> bool {
    ["args_after", "kwargs_after", "stdout", "stdout_empty"]
        .iter()
        .any(|k| case.get(k).is_some())
}

pub fn detail_lines(f: &FuzzOutcome) -> Vec<String> {
    let mut out = f.boundary.as_ref().map(Boundary::lines).unwrap_or_default();
    if f.nondeterministic > 0 {
        out.push(format!(
            "{} the original answered differently on two runs: not compared, not kept. That says \
             nothing about the port",
            crate::report::count(f.nondeterministic, "input")
        ));
    }
    out
}

fn shown_call(m: &Value) -> String {
    let args: Vec<String> = m["args"]
        .as_array()
        .into_iter()
        .flatten()
        .map(ToString::to_string)
        .collect();
    format!(
        "{}({}): expected {}, got {}",
        m["fn"].as_str().unwrap_or_default(),
        args.join(", "),
        m["expected"],
        m["actual"]
    )
}

pub fn smaller_lines(f: &FuzzOutcome) -> Vec<String> {
    f.smaller
        .iter()
        .map(|s| format!("Smaller: {} ({})", shown_call(&s.mismatch), s.note()))
        .collect()
}

pub struct Problem {
    pub scope: &'static str,
    pub reason: String,
}

pub fn original_problems(o: &HeldOutOutcome) -> Vec<Problem> {
    let count = crate::report::count;
    let mut out = Vec::new();
    if let Some(reason) = o.original_now().changed_line() {
        out.push(Problem {
            scope: "recorded answers",
            reason,
        });
    }
    if o.nondeterministic > 0 {
        out.push(Problem {
            scope: "new inputs the original varies on",
            reason: format!(
                "the original answered {} differently on two runs",
                count(o.nondeterministic, "new input")
            ),
        });
    }
    if o.varies > 0 {
        out.push(Problem {
            scope: "recorded answers the original varies on",
            reason: format!(
                "the original is unstable: it answers {} differently from one run to the next",
                count(o.varies, "recorded input")
            ),
        });
    }
    out
}

pub fn problem_text(problems: &[Problem]) -> String {
    let reasons: Vec<&str> = problems.iter().map(|p| p.reason.as_str()).collect();
    format!(
        "{}. This is about the original and its recording, not the port",
        reasons.join("; ")
    )
}

pub fn changed_fix(crate_dir: &Path) -> String {
    let dir = crate::app::quoted_cli_path(crate_dir);
    format!(
        "run `rust-anything drift {dir}` to see each input with its old and new answer. Its own \
         source, a package, the runtime version, the time zone, a file it reads or the \
         rust-anything version that recorded it can be the cause. To follow the original, {} and then `rust-anything \
         diff {dir}`; to keep the old answers, put back what changed",
        crate::recording::record_again_advice(crate_dir, None)
    )
}

pub fn problem_fix(o: &HeldOutOutcome, crate_dir: &Path) -> String {
    if o.changed > 0 {
        changed_fix(crate_dir)
    } else if crate::bridge::Manifest::load(crate_dir)
        .is_ok_and(|m| crate::pin::would_settle(crate_dir, &m))
    {
        format!(
            "find what makes the original vary (the clock, random numbers, a file). \
             To fix the clock and the random numbers, {}",
            crate::recording::record_again_advice(crate_dir, Some("--pin-clock"))
        )
    } else {
        "find what makes the original vary and make it answer the same for the same input, or \
         keep that function in the original. Pinning the clock does not reach what it reads"
            .into()
    }
}

/// Runs `fuzz --generator`'s command for one round and reads its output as `record --inputs`
/// reads a file. Its output goes to a file, not a pipe: a pipe keeps only the last MiB.
pub(crate) fn from_generator(
    command: &str,
    record_opts: &RecordOptions,
    manifest: &Manifest,
    seed: u64,
    cases: usize,
) -> Result<Vec<Value>> {
    let words = crate::app::shell_split(command)?;
    let Some((program, args)) = words.split_first() else {
        bail!("`--generator` is empty: give the command that prints the inputs");
    };
    let work = record_opts.crate_dir.join(WORK_DIR);
    let (out_path, err_path) = (work.join("generator-out"), work.join("generator-err"));
    let _leftovers = Leftovers(vec![out_path.clone(), err_path.clone()]);
    let mut cmd = std::process::Command::new(program);
    cmd.args(args)
        .env("RUST_ANYTHING_SEED", seed.to_string())
        .env("RUST_ANYTHING_CASES", cases.to_string())
        .stdout(std::fs::File::create(&out_path)?)
        .stderr(std::fs::File::create(&err_path)?);
    let status = crate::process::status(&mut cmd, crate::process::QUICK)
        .with_context(|| format!("running the generator `{command}`"))?;
    if !status.success() {
        let stderr = std::fs::read_to_string(&err_path).unwrap_or_default();
        let said = match stderr.trim() {
            "" => String::new(),
            text => format!(": {text}"),
        };
        bail!("the generator `{command}` failed ({status}) with seed {seed}{said}");
    }
    let text = std::fs::read_to_string(&out_path)
        .with_context(|| format!("the generator `{command}` printed text that is not UTF-8"))?;
    let inputs = harness::parse_inputs(record_opts, manifest, &text, |n| {
        format!("line {n} of the generator `{command}` (seed {seed})")
    })?;
    if inputs.is_empty() {
        bail!("the generator `{command}` printed no inputs with seed {seed}");
    }
    Ok(inputs)
}

/// Why `gate` does not run the held-out check for this unit, `None` when it does. `fuzz` drives
/// every language's record and diff drivers, and `gate` runs this check only on the paths run end
/// to end against a real port (`tests/fuzz.rs`, `tests/held_out.rs`): TypeScript/JavaScript napi
/// and Python PyO3. A check that fails a gate on a path nobody has run would block ports for the
/// wrong reason, so the others skip and say so.
pub fn unsupported(language: crate::lang::Lang, kind: crate::bridge::Kind) -> Option<String> {
    use crate::bridge::Kind;
    use crate::lang::Lang;
    if matches!(
        (language, kind),
        (Lang::Ts, Kind::Napi) | (Lang::Python, Kind::Pyo3)
    ) {
        return None;
    }
    Some(format!(
        "fuzz is only tested for TypeScript/JavaScript napi and Python PyO3 ports, and this one is \
         {} ({}); the recorded cases are the only inputs checked",
        language.name(),
        kind.label(),
    ))
}

pub struct HeldOutOptions<'a> {
    pub crate_dir: &'a Path,
    /// Fresh inputs per function (and scenarios per class), and perturbed ones per function.
    pub cases: usize,
    /// Random (from the clock) when `None`.
    pub seed: Option<u64>,
    pub node_args: &'a [String],
    pub explore: crate::explore::Bounds,
}

#[derive(Debug, Default, Serialize)]
pub struct HeldOutOutcome {
    /// `fuzz --seed` replays the fresh half of this run.
    pub seed: u64,
    /// Fresh inputs recorded on the original and run on both sides.
    pub fresh: usize,
    pub fresh_failed: usize,
    pub explored: usize,
    pub explored_failed: usize,
    /// Recorded arguments with one change, run on both sides.
    pub perturbed: usize,
    pub perturbed_failed: usize,
    pub boundary: usize,
    pub boundary_failed: usize,
    pub constants: Boundary,
    pub domains: Vec<CompleteDomain>,
    pub nondeterministic: usize,
    pub unanswered: usize,
    pub recorded: usize,
    pub asked_again: usize,
    pub changed: usize,
    pub varies: usize,
    pub depends_on_order: bool,
    pub smaller: Vec<Smaller>,
    /// Exports the port does not provide.
    pub missing: Vec<String>,
    /// Inputs whose difference `known-diffs.jsonl` explains: not in `fresh_failed` or
    /// `perturbed_failed`.
    pub accepted: usize,
    /// The `known-diffs.jsonl` entries that explained one of these inputs, as `stale_known` lists
    /// them.
    pub used_known: Vec<Value>,
    /// Every mismatch, the one with the shortest arguments first.
    pub mismatches: Vec<Value>,
    /// Inputs left out because an argument does not fit its parameter's declared type (a
    /// non-array for an array parameter): a call outside the signature, not one the port owes.
    pub ill_typed: usize,
}

impl HeldOutOutcome {
    pub fn total(&self) -> usize {
        self.fresh + self.boundary + self.explored + self.perturbed
    }

    pub fn original_now(&self) -> OriginalNow {
        OriginalNow {
            recorded: self.recorded,
            asked: self.asked_again,
            changed: self.changed,
            unstable: self.varies,
        }
    }

    pub fn failed(&self) -> usize {
        self.fresh_failed + self.boundary_failed + self.explored_failed + self.perturbed_failed
    }
}

/// A small seeded source of choices.
struct Pick(u64);

impl Pick {
    fn below(&mut self, n: usize) -> usize {
        self.0 = splitmix(self.0);
        (self.0 % n.max(1) as u64) as usize
    }
}

/// The original string with one character replaced by another, or `"a"` for an empty one.
fn change_char(s: &str, pick: &mut Pick) -> Option<String> {
    let mut chars: Vec<char> = s.chars().collect();
    if chars.is_empty() {
        return Some("a".into());
    }
    let at = pick.below(chars.len());
    let old = chars[at];
    let toggled = if old.is_ascii_lowercase() {
        old.to_ascii_uppercase()
    } else {
        old.to_ascii_lowercase()
    };
    let pool = [toggled, 'a', 'Z', '0', ' ', '-', '/', '\u{e9}'];
    let options: Vec<char> = pool.into_iter().filter(|c| *c != old).collect();
    chars[at] = options[pick.below(options.len())];
    Some(chars.into_iter().collect())
}

/// An integer with its sign flipped; zero becomes 1.
fn flip_sign(n: &serde_json::Number) -> Option<Value> {
    let i = n.as_i64()?;
    Some(Value::from(if i == 0 { 1 } else { i.checked_neg()? }))
}

/// A float with its sign flipped; zero becomes 1.0. An integer recorded for a `float` parameter
/// (a Python caller may pass one) is read as its `f64` value, so the result stays a float.
fn flip_sign_float(n: &serde_json::Number) -> Option<Value> {
    let f = n.as_f64()?;
    serde_json::Number::from_f64(if f == 0.0 { 1.0 } else { -f }).map(Value::Number)
}

/// One change to a list: two different items swapped, one element removed, one element added
/// (a copy of another, so it has the list's type), or one element perturbed.
fn change_list(items: &[Value], inner: &RType, pick: &mut Pick) -> Option<Value> {
    for _ in 0..8 {
        let mut out = items.to_vec();
        let changed = match pick.below(4) {
            0 if items.len() >= 2 => {
                let (i, j) = (pick.below(items.len()), pick.below(items.len()));
                let differ = i != j && norm(&items[i]) != norm(&items[j]);
                if differ {
                    out.swap(i, j);
                }
                differ
            }
            1 if !items.is_empty() => {
                out.remove(pick.below(items.len()));
                true
            }
            2 if !items.is_empty() => {
                let copy = items[pick.below(items.len())].clone();
                out.insert(pick.below(items.len() + 1), copy);
                true
            }
            3 if !items.is_empty() => {
                let i = pick.below(items.len());
                perturb_value(&items[i], inner, pick).is_some_and(|v| {
                    out[i] = v;
                    true
                })
            }
            _ => false,
        };
        if changed {
            return Some(Value::Array(out));
        }
    }
    None
}

/// Whether `v` is one of the record codec's markers (`{"$undefined": true}`, `{"$num": "NaN"}`,
/// `{"$utf16": [..]}`): the key it carries says which kind of value it stands for.
fn marker(v: &Value) -> Option<&str> {
    let o = v.as_object().filter(|o| o.len() == 1)?;
    o.keys().next().and_then(|k| k.strip_prefix('$'))
}

/// Whether `v` is a value of the TypeScript type `shape`, as far as the type says. A type this
/// module does not model (`unknown`, a library type, a name not in scope) accepts anything: only
/// what the signature rules out is ruled out. Deeper than a few levels nothing is judged.
fn conforms(v: &Value, shape: &Shape, types: &[LocalType], depth: usize) -> bool {
    if depth > 8 {
        return true;
    }
    let undefined = marker(v) == Some("undefined");
    let next = depth + 1;
    match shape {
        Shape::Any | Shape::BigInt | Shape::Bytes | Shape::Path => true,
        Shape::Union(items) => {
            items.is_empty() || items.iter().any(|i| conforms(v, i, types, next))
        }
        Shape::Ref(name, args) => match shape::resolve(name, args, types) {
            Shape::Any => true,
            resolved => conforms(v, &resolved, types, next),
        },
        Shape::Undefined => undefined,
        Shape::Null => v.is_null(),
        _ if undefined => false,
        Shape::Str => v.is_string() || marker(v) == Some("utf16"),
        Shape::Num | Shape::Int => v.is_number() || marker(v) == Some("num"),
        Shape::Bool => v.is_boolean(),
        Shape::LitStr(text) => v.as_str() == Some(text.as_str()),
        Shape::LitNum(n) => v.as_f64() == Some(*n),
        Shape::LitBool(b) => v.as_bool() == Some(*b),
        Shape::Date => marker(v) == Some("date"),
        Shape::RegExp => marker(v) == Some("regexp"),
        Shape::Array(item) => v
            .as_array()
            .is_some_and(|a| a.iter().all(|x| conforms(x, item, types, next))),
        Shape::Set(item) => {
            marker(v) == Some("set")
                && v["$set"]
                    .as_array()
                    .is_some_and(|a| a.iter().all(|x| conforms(x, item, types, next)))
        }
        Shape::Map(key, value) => {
            marker(v) == Some("map")
                && v["$map"].as_array().is_some_and(|a| {
                    a.iter().all(|e| match e.as_array().map(Vec::as_slice) {
                        Some([k, x]) => {
                            conforms(k, key, types, next) && conforms(x, value, types, next)
                        }
                        _ => false,
                    })
                })
        }
        Shape::Tuple(items) => v.as_array().is_some_and(|a| {
            a.len() == items.len()
                && a.iter()
                    .zip(items)
                    .all(|(x, i)| conforms(x, i, types, next))
        }),
        Shape::Object(props, index) => {
            let Some(o) = v.as_object().filter(|_| marker(v).is_none()) else {
                return false;
            };
            let absent = serde_json::json!({ "$undefined": true });
            props
                .iter()
                .all(|(name, optional, prop)| match o.get(name) {
                    Some(x) => conforms(x, prop, types, next),
                    None => *optional || conforms(&absent, prop, types, next),
                })
                && index.as_ref().is_none_or(|item| {
                    o.iter()
                        .filter(|(k, _)| !props.iter().any(|(name, _, _)| name == *k))
                        .all(|(_, x)| conforms(x, item, types, next))
                })
        }
    }
}

/// Whether every argument is a value of its parameter's declared type. A rest parameter and
/// arguments beyond the declared ones are not judged; an optional parameter also takes `null`
/// and `undefined`.
pub(crate) fn call_conforms(args: &[Value], params: &[Param], types: &[LocalType]) -> bool {
    args.iter().zip(params).all(|(a, p)| {
        p.rest
            || (p.optional && (a.is_null() || marker(a) == Some("undefined")))
            || conforms(a, &shape::parse(&p.ts_type), types, 0)
    })
}

/// The declared parameters of each export, with the types of its file in scope, to tell a call
/// the signature allows from one it does not.
struct Signatures(HashMap<String, (Vec<Param>, Vec<LocalType>)>);

impl Signatures {
    fn of(manifest: &Manifest) -> Self {
        let mut types: HashMap<&str, Vec<LocalType>> = HashMap::new();
        let mut by_fn = HashMap::new();
        for f in &manifest.exports {
            let in_scope = types.entry(f.file.as_str()).or_insert_with(|| {
                let text = std::fs::read_to_string(manifest.root.join(&f.file)).unwrap_or_default();
                crate::bridge::types_in_scope(&manifest.root, &f.file, &text)
            });
            by_fn.insert(f.name.clone(), (f.params.clone(), in_scope.clone()));
        }
        Self(by_fn)
    }

    /// Whether a call to `name` with `args` is within its signature. A function this does not
    /// know is not judged.
    fn allows(&self, name: &str, args: &[Value]) -> bool {
        self.0
            .get(name)
            .is_none_or(|(params, types)| call_conforms(args, params, types))
    }

    /// Whether each keyword argument of a call to `name` is within the parameter of the same
    /// name. A function or a name this does not know is not judged.
    fn allows_kwargs(&self, name: &str, kwargs: Option<&Value>) -> bool {
        let Some(kwargs) = kwargs.and_then(Value::as_object) else {
            return true;
        };
        self.0.get(name).is_none_or(|(params, types)| {
            kwargs.iter().all(|(key, value)| {
                params.iter().find(|p| &p.name == key).is_none_or(|p| {
                    call_conforms(std::slice::from_ref(value), std::slice::from_ref(p), types)
                })
            })
        })
    }

    /// [`Self::allows`] for a generated case; class scenarios are not judged.
    fn allows_case(&self, case: &Value) -> bool {
        match (case["fn"].as_str(), case["args"].as_array()) {
            (Some(name), Some(args)) => self.allows(name, args),
            _ => true,
        }
    }
}

/// One change to a value of type `ty`, or `None` when it cannot be changed without leaving the
/// type (structured values, byte buffers, encoded `NaN` or `undefined`): changing a value's
/// content is a held-out input, changing its type is a different function call.
fn perturb_value(v: &Value, ty: &RType, pick: &mut Pick) -> Option<Value> {
    match (ty, v) {
        (RType::Opt(inner), _) if !v.is_null() => perturb_value(v, inner, pick),
        (RType::Str, Value::String(s)) => change_char(s, pick).map(Value::String),
        (RType::Int, Value::Number(n)) => flip_sign(n),
        (RType::F64, Value::Number(n)) => flip_sign_float(n),
        (RType::Bool, Value::Bool(b)) => Some(Value::Bool(!b)),
        (RType::Vec(inner), Value::Array(items)) if plain(inner) => change_list(items, inner, pick),
        _ => None,
    }
}

/// Whether a list of `ty` is made of values `perturb_value` understands (strings, numbers,
/// booleans, and lists or optionals of those): adding or removing an element of a structured
/// type would be a change to a value this check does not know the shape of.
fn plain(ty: &RType) -> bool {
    match ty {
        RType::Str | RType::F64 | RType::Int | RType::Bool => true,
        RType::Opt(inner) | RType::Vec(inner) => plain(inner),
        _ => false,
    }
}

/// `args` with one argument changed, trying each argument from a random one on.
fn perturb_args(
    args: &[Value],
    params: &[crate::ts::exports::Param],
    fixed: &[&str],
    pick: &mut Pick,
) -> Option<Vec<Value>> {
    let start = pick.below(args.len());
    (0..args.len()).find_map(|k| {
        let i = (start + k) % args.len();
        // A type with a string literal in it (`"fast" | "safe"`, a template literal) is a
        // smaller set than `string`: changing a character would leave it.
        let p = params.get(i).filter(|p| {
            !p.rest && !p.ts_type.contains(['\'', '"', '`']) && !fixed.contains(&p.name.as_str())
        })?;
        let changed = perturb_value(&args[i], &crate::bridge::param_type(p), pick)?;
        let mut out = args.to_vec();
        out[i] = changed;
        Some(out)
    })
}

/// Up to `per_function` new cases for each function, each a recorded call with one positional
/// argument changed, or a keyword argument when no positional argument can change. Other
/// bindings are kept as recorded. Keys already in `seen` (recorded, or generated fresh) are left out.
fn perturbed_cases(
    recorded: &str,
    manifest: &Manifest,
    signatures: &Signatures,
    per_function: usize,
    seed: u64,
    seen: &mut HashSet<String>,
) -> Vec<Value> {
    let mut pick = Pick(splitmix(seed ^ 0x005E_ED0F_C0DE));
    let mut cases = Vec::new();
    for f in &manifest.exports {
        let calls: Vec<Value> = lines(recorded)
            .filter(|(_, c)| c["fn"].as_str() == Some(f.name.as_str()))
            .filter(|(_, c)| {
                c["args"].as_array().is_some_and(|a| {
                    (!a.is_empty() || non_empty_kwargs(c).is_some())
                        && signatures.allows(&f.name, a)
                        && signatures.allows_kwargs(&f.name, non_empty_kwargs(c))
                })
            })
            .map(|(_, c)| c)
            .collect();
        if calls.is_empty() {
            continue;
        }
        let module = manifest.root.join(&f.file).to_string_lossy().into_owned();
        let fixed: Vec<&str> = f
            .params
            .iter()
            .filter(|p| manifest.domain.values(&f.name, &p.name).is_some())
            .map(|p| p.name.as_str())
            .collect();
        let mut made = 0;
        for _ in 0..per_function.saturating_mul(8) {
            if made == per_function {
                break;
            }
            let base = &calls[pick.below(calls.len())];
            let Some(args) = base["args"].as_array() else {
                continue;
            };
            let mut kwargs = non_empty_kwargs(base).cloned();
            let perturbed = perturb_args(args, &f.params, &fixed, &mut pick).or_else(|| {
                let kwargs = kwargs.as_mut()?.as_object_mut()?;
                let params: Vec<_> = f
                    .params
                    .iter()
                    .filter(|p| kwargs.contains_key(&p.name))
                    .cloned()
                    .collect();
                let values: Vec<_> = params.iter().map(|p| kwargs[&p.name].clone()).collect();
                let changed = perturb_args(&values, &params, &fixed, &mut pick)?;
                for (p, value) in params.iter().zip(changed) {
                    kwargs.insert(p.name.clone(), value);
                }
                Some(args.clone())
            });
            let Some(perturbed) = perturbed else {
                continue;
            };
            let mut case = serde_json::json!({ "fn": f.name, "module": module, "args": perturbed });
            if let Some(kwargs) = kwargs {
                case["kwargs"] = kwargs;
            }
            if seen.insert(case_id_for_language(&case, manifest.language)) {
                cases.push(case);
                made += 1;
            }
        }
    }
    cases
}

/// Inputs the recording does not hold, run through the original and the port: fresh ones from a
/// new seed (what `fuzz` generates) and recorded arguments with one change each (a character, two
/// list items swapped, a sign, an element added or removed). A port that memorised or
/// approximated the recorded cases passes `diff`, and is caught here on an input where it differs.
///
/// `cases.jsonl` is put back as it was before the port runs, and nothing is kept.
pub fn held_out(opts: &HeldOutOptions) -> Result<HeldOutOutcome> {
    held_out_within(opts, ASK_AGAIN_TIME)
}

/// [`held_out`], with `ask_again` as the time the original gets to answer every recorded input
/// again. Past it, only the sample counts as asked.
pub fn held_out_within(opts: &HeldOutOptions, ask_again: Duration) -> Result<HeldOutOutcome> {
    let entries = crate::recording::known_diffs(opts.crate_dir)?;
    held_out_reviewed(opts, &entries, ask_again)
}

pub(crate) fn held_out_reviewed(
    opts: &HeldOutOptions,
    entries: &[Value],
    ask_again: Duration,
) -> Result<HeldOutOutcome> {
    let crate_dir = std::path::absolute(opts.crate_dir)?;
    let manifest = Manifest::load(&crate_dir)?;
    harness::check_node_flags(None, None, opts.node_args, &manifest)?;
    harness::ensure_built(&crate_dir, &manifest)?;
    anyhow::ensure!(opts.cases > 0, "held-out cases must be at least 1");
    let _lock = RecordingLock::take_recovered(&crate_dir)?;
    let seed = opts.seed.unwrap_or_else(random_seed);
    let recording = crate_dir.join(CASES);
    let original = optional(std::fs::read_to_string(&recording))?.unwrap_or_default();
    let mut seen: HashSet<String> = lines(&original)
        .map(|(_, c)| case_id_for_language(&c, manifest.language))
        .collect();
    let (record_opts, diff_opts) = drivers(&crate_dir, opts.cases, None, opts.node_args, false);
    let mut outcome = HeldOutOutcome {
        seed,
        ..HeldOutOutcome::default()
    };
    // The same salt as the first round of `fuzz --seed`, so the fresh half replays with it.
    let salt = splitmix(seed) | 0x100;
    let recorded: Vec<Value> = lines(&original).map(|(_, c)| c).collect();
    let recorded_ids = seen.clone();
    let generated = harness::generate_cases_salted(&record_opts, &manifest, salt, &recorded)?;
    let signatures = Signatures::of(&manifest);
    let mut fresh_ids = HashSet::new();
    let mut cases: Vec<Value> = generated
        .cases
        .into_iter()
        .filter(|c| {
            let fits = signatures.allows_case(c);
            outcome.ill_typed += usize::from(!fits);
            fits
        })
        .filter(|c| {
            let id = case_id_for_language(c, manifest.language);
            let new = seen.insert(id.clone());
            if new {
                fresh_ids.insert(id);
            }
            new
        })
        .collect();
    let port = std::fs::read_to_string(crate_dir.join("src/port.rs")).ok();
    let mut added = crate::inputs::added(&crate::inputs::Wanted {
        opts: &record_opts,
        manifest: &manifest,
        port: port.as_deref(),
        bases: &cases,
        effects: recorded.iter().any(has_effects),
        salt,
    })?;
    let point = RestorePoint::save(&crate_dir)?;
    let sides = Sides::new(&record_opts, &diff_opts, &manifest, Some(entries), &point);
    sides.leave_out_slow_domains(&mut added)?;
    outcome.constants = added.boundary;
    let mut boundary_ids = HashSet::new();
    for case in added.cases {
        let id = case_id_for_language(&case, manifest.language);
        if seen.insert(id.clone()) {
            boundary_ids.insert(id);
            cases.push(case);
        }
    }
    let explored_ids = add_explored(
        &record_opts,
        &manifest,
        opts.explore,
        salt,
        &mut seen,
        &mut cases,
    )?;
    cases.extend(perturbed_cases(
        &original,
        &manifest,
        &signatures,
        opts.cases,
        seed,
        &mut seen,
    ));
    let asked = recorded_inputs(&record_opts, &manifest, &recorded)?;
    let sample = sample(asked.len(), seed);
    if cases.is_empty() && sample.is_empty() {
        point.restore()?;
        return Ok(outcome);
    }
    let inputs: Vec<Value> = sample.iter().map(|&i| asked[i].input.clone()).collect();
    let round = sides.round(&cases, &inputs)?;
    if !cases.is_empty() && round.ran.is_empty() && round.nondeterministic == 0 {
        return Err(nothing_recorded(&crate_dir, cases.len(), seed));
    }
    outcome.nondeterministic = round.nondeterministic;
    outcome.unanswered = cases
        .len()
        .saturating_sub(lines(&round.ran).count() + round.nondeterministic);
    let mut again = Given::of(&round.again, manifest.language);
    let moved = sample.iter().any(|&i| {
        again
            .take(&asked[i].input)
            .is_none_or(|now| !sides.answers.same(&asked[i].recorded, &now))
    });
    outcome.recorded = asked.len();
    outcome.asked_again = sample.len();
    if moved || asked.len() > sample.len() {
        let limit = (!moved).then_some(ask_again);
        if let Some(all) = sides.recheck(&asked, limit)? {
            outcome.asked_again = asked.len();
            (outcome.changed, outcome.varies) = (all.changed(), all.varies());
            outcome.depends_on_order = moved && all.moved.is_empty();
        }
    }
    let mut shown = Failures::default();
    shown.add(&round, &cases, manifest.language);
    outcome.smaller = sides.smaller(&shown, SHRINK_TIME)?;
    let Round { ran, diff: d, .. } = round;
    point.restore()?;
    let _ = std::fs::remove_dir_all(crate_dir.join(WORK_DIR).join("coverage"));
    let mut failures = harness::ReplayFailures::new(&d, "replay")?;
    for (_, c) in lines(&ran) {
        let failed = failures.take(&c)?;
        let id = case_id_for_language(&c, manifest.language);
        if fresh_ids.contains(&id) {
            outcome.fresh += 1;
            outcome.fresh_failed += usize::from(failed);
        } else if boundary_ids.contains(&id) {
            outcome.boundary += 1;
            outcome.boundary_failed += usize::from(failed);
        } else if explored_ids.contains(&id) {
            outcome.explored += 1;
            outcome.explored_failed += usize::from(failed);
        } else {
            outcome.perturbed += 1;
            outcome.perturbed_failed += usize::from(failed);
        }
    }
    anyhow::ensure!(
        outcome.total() == d.total && outcome.failed() == d.failed,
        "held-out results do not account for every driver comparison"
    );
    let mut tried = recorded_ids;
    tried.extend(lines(&ran).map(|(_, c)| case_id_for_language(&c, manifest.language)));
    outcome.domains = added
        .domains
        .into_iter()
        .filter(|(domain, ids)| !d.missing.contains(&domain.function) && ids.is_subset(&tried))
        .map(|(domain, _)| domain)
        .collect();
    outcome.missing = d.missing;
    outcome.accepted = d.accepted;
    if d.accepted > 0 {
        outcome.used_known = entries
            .iter()
            .map(crate::recording::listed)
            .filter(|e| !d.stale_known.contains(e))
            .collect();
    }
    outcome.mismatches = d.mismatches;
    outcome
        .mismatches
        .sort_by_key(|m| serde_json::to_string(&m["args"]).map_or(usize::MAX, |a| a.len()));
    Ok(outcome)
}

const ASKED_AGAIN: usize = 50;
pub(crate) const ASK_AGAIN_TIME: Duration = Duration::from_secs(20);

fn sample(n: usize, seed: u64) -> Vec<usize> {
    let mut pick = Pick(splitmix(seed ^ 0xA5C_A6A1));
    let mut all: Vec<usize> = (0..n).collect();
    for i in 0..n.min(ASKED_AGAIN) {
        let j = i + pick.below(n - i);
        all.swap(i, j);
    }
    all.truncate(ASKED_AGAIN);
    all.sort_unstable();
    all
}

fn recorded_inputs(
    opts: &RecordOptions,
    manifest: &Manifest,
    recorded: &[Value],
) -> Result<Vec<Asked>> {
    let saved = crate::recording::recorded_module(opts.crate_dir);
    let opts = &RecordOptions {
        module: opts.module.or(saved.as_deref()),
        ..*opts
    };
    let mut files: HashMap<(&str, &str), String> = HashMap::new();
    for f in &manifest.exports {
        let module = harness::module_path(opts, manifest, &f.file)?;
        files.insert(("fn", f.name.as_str()), module);
    }
    for c in &manifest.classes {
        let module = harness::module_path(opts, manifest, &c.file)?;
        files.insert(("class", c.name.as_str()), module);
    }
    let mut out = Vec::new();
    for (line, case) in recorded.iter().enumerate() {
        let module = ["fn", "class"]
            .iter()
            .find_map(|kind| files.get(&(*kind, case[kind].as_str()?)));
        let Some(module) = module else { continue };
        let mut input = serde_json::json!({ "module": module });
        for key in ["fn", "args", "kwargs", "class", "ctor", "calls"] {
            if let Some(v) = case.get(key) {
                input[key] = v.clone();
            }
        }
        out.push(Asked {
            line,
            input,
            recorded: case.clone(),
        });
    }
    Ok(out)
}

fn add_explored(
    record_opts: &RecordOptions,
    manifest: &Manifest,
    bounds: crate::explore::Bounds,
    salt: u64,
    seen: &mut HashSet<String>,
    cases: &mut Vec<Value>,
) -> Result<HashSet<String>> {
    let values = crate::explore::Values::fresh(salt);
    let graphs = crate::explore::run_fresh(record_opts, manifest, bounds, &values)?;
    let mut ids = HashSet::new();
    for case in graphs.iter().flat_map(crate::explore::Graph::scenarios) {
        let id = case_id_for_language(&case, manifest.language);
        if seen.insert(id.clone()) {
            ids.insert(id);
            cases.push(case);
        }
    }
    Ok(ids)
}

/// Appends kept fuzz cases to `recording`, refusing before writing if any kept case holds the
/// value of a secret-looking environment variable. Existing cases in `recording` stay untouched.
fn append_kept(
    recording: &Path,
    original: String,
    keep: &str,
    environment: impl IntoIterator<Item = (String, String)>,
) -> Result<()> {
    if keep.is_empty() {
        return Ok(());
    }
    let found = harness::recorded_secrets(keep, environment);
    if !found.is_empty() {
        let listed: Vec<String> = found
            .iter()
            .map(|(name, functions)| format!("{name} (in {})", functions.join(", ")))
            .collect();
        bail!(
            "the kept cases held the value of {}, and {} is meant to be committed: nothing was \
             appended. Run `fuzz` without those variables (`env -u NAME rust-anything fuzz ...`), \
             or change the functions or inputs that return them",
            listed.join("; "),
            CASES,
        );
    }
    let mut text = original;
    if !text.is_empty() && !text.ends_with('\n') {
        // A lone CR is part of the hashed last row. Give it a separate
        // CRLF so str::lines still sees that CR as data after the append.
        text.push_str(if text.ends_with('\r') { "\r\n" } else { "\n" });
    }
    text.push_str(keep);
    std::fs::write(recording, text)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn making_an_input_smaller_stops_at_its_time_and_keeps_the_recording() {
        if std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let root = crate::app::temp_dir("shrink-time").unwrap();
        let dir = root.join("rust");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(root.join("package.json"), r#"{"type":"module"}"#).unwrap();
        std::fs::write(
            root.join("a.ts"),
            "export function f(s: string): number { while (s.length > 1); return 1 }\n",
        )
        .unwrap();
        let manifest = json!({
            "schema": crate::bridge::SCHEMA, "root": root, "unit": "a.ts", "kind": "napi", "crate_name": "a-rs",
            "exports": [{ "name": "f", "file": "a.ts", "line": 1, "returns": "number", "is_async": false,
                "params": [{ "name": "s", "ts_type": "string", "optional": false, "rest": false }] }],
        });
        std::fs::write(dir.join(crate::bridge::MANIFEST), manifest.to_string()).unwrap();
        let manifest = Manifest::load(&dir).unwrap();
        let recording = "{\"fn\":\"f\",\"args\":[\"\"],\"ok\":1}\n";
        std::fs::write(dir.join(CASES), recording).unwrap();
        let (record_opts, diff_opts) = drivers(&dir, 5, None, &[], false);
        let point = RestorePoint::save(&dir).unwrap();
        let sides = Sides::new(&record_opts, &diff_opts, &manifest, None, &point);
        let failures = Failures(vec![Failure {
            group: "any".into(),
            size: 10,
            input: json!({ "fn": "f", "module": root.join("a.ts"), "args": ["aaaaaaaa"] }),
        }]);
        let started = Instant::now();
        let found = sides.smaller(&failures, Duration::from_secs(2)).unwrap();
        assert!(found.is_empty());
        assert!(
            (1.5..8.0).contains(&started.elapsed().as_secs_f64()),
            "{:?}",
            started.elapsed()
        );
        assert_eq!(std::fs::read_to_string(dir.join(CASES)).unwrap(), recording);
        point.restore().unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_journal_cannot_reuse_a_response_or_ignore_changed_key_order() {
        let first = r#"{"fn":"f","args":[1],"ok":{"a":1,"b":2}}"#;
        let second = r#"{"fn":"f","args":[1],"ok":{"b":2,"a":1}}"#;
        let lang = crate::lang::Lang::Ts;
        assert_eq!(steady_lines(first, second, lang), (String::new(), 1, 1));
        assert_eq!(
            steady_lines(&format!("{first}\n{first}"), first, lang),
            (format!("{first}\n"), 2, 1)
        );
    }

    #[test]
    fn only_calls_the_original_answers_the_same_twice_are_steady() {
        let first = "{\"fn\":\"f\",\"args\":[1],\"ok\":2}\n{\"fn\":\"g\",\"args\":[1],\"ok\":7}\n\
                     {\"fn\":\"h\",\"args\":[1],\"ok\":1}\n";
        let second = "{\"fn\":\"g\",\"args\":[1],\"ok\":9}\n{\"fn\":\"f\",\"args\":[1],\"ok\":2}\n";
        let (steady, recorded, changed) = steady_lines(first, second, crate::lang::Lang::Ts);
        assert_eq!(steady, "{\"fn\":\"f\",\"args\":[1],\"ok\":2}\n");
        assert_eq!(
            (recorded, changed),
            (3, 2),
            "a call the second run lost is not steady"
        );
    }

    #[test]
    fn a_journal_gives_each_new_call_once_and_refuses_a_bad_line_by_place() {
        let manifest: Manifest = serde_json::from_value(json!({
            "schema": "x", "root": "/", "unit": "a.py", "language": "python", "kind": "pyo3",
            "crate_name": "a-rs",
            "exports": [{ "name": "f", "file": "a.py", "line": 1, "params": [], "returns": "str", "is_async": false }],
        }))
        .unwrap();
        let mut seen = HashSet::from([case_id_for_language(
            &json!({ "fn": "f", "args": [0] }),
            manifest.language,
        )]);
        let text = "{\"fn\":\"f\",\"args\":[1],\"expected\":{\"ok\":1}}\n\n\
                    {\"fn\":\"f\",\"args\":[1]}\n{\"fn\":\"f\",\"args\":[0]}\n\
                    {\"fn\":\"f\",\"args\":[2],\"kwargs\":{\"k\":1}}\n{\"fn\":\"gone\",\"args\":[]}\n";
        let (inputs, counts) =
            journal_inputs(Path::new("j.jsonl"), text, &manifest, &mut seen).unwrap();
        assert_eq!(
            inputs,
            "{\"fn\":\"f\",\"args\":[1],\"from\":{\"source\":\"shadow\",\"file\":\"j.jsonl\",\"line\":1}}\n\
             {\"fn\":\"f\",\"args\":[2],\"kwargs\":{\"k\":1},\"from\":{\"source\":\"shadow\",\"file\":\"j.jsonl\",\"line\":5}}\n"
        );
        assert_eq!(
            (counts.lines, counts.new, counts.repeated, counts.not_ported),
            (5, 2, 2, 1)
        );
        let bad = journal_inputs(
            Path::new("j.jsonl"),
            "{\"fn\":\"f\",\"args\":[1]}\n{\"fn\":\"f\",\"args\":1}\n",
            &manifest,
            &mut HashSet::new(),
        )
        .unwrap_err();
        assert_eq!(
            bad.to_string(),
            "j.jsonl:2: \"args\" must be an array of arguments"
        );
    }

    #[test]
    fn python_journal_treats_a_float_call_as_new_after_an_integer_recording() {
        let manifest: Manifest = serde_json::from_value(json!({
            "schema": "x",
            "root": "/",
            "unit": "a.py",
            "language": "python",
            "kind": "pyo3",
            "crate_name": "a-rs",
            "exports": [{ "name": "is_odd", "file": "a.py", "line": 1, "params": [], "returns": "bool", "is_async": false }]
        }))
        .unwrap();
        let recorded = json!({ "fn": "is_odd", "args": [3] });
        let mut seen = HashSet::from([case_id_for_language(&recorded, manifest.language)]);
        let (inputs, counts) = journal_inputs(
            Path::new("journal.jsonl"),
            r#"{"fn":"is_odd","args":[3.0]}"#,
            &manifest,
            &mut seen,
        )
        .unwrap();
        assert_eq!(counts.new, 1);
        assert_eq!(counts.repeated, 0);
        assert!(inputs.contains(r#""args":[3.0]"#));
    }

    #[test]
    fn mismatches_find_their_cases_across_driver_shapes() {
        let ruby = json!({ "fn": "f", "args": [1, "a"], "kwargs": { "sep": "-" }, "ok": 2 });
        let shown = json!({ "fn": "f", "args": [1.0, "a", { "sep": "-" }] });
        assert!(case_keys(&ruby).contains(&key(&shown["fn"], &shown["args"])));
        let js = json!({ "fn": "f", "args": [1] });
        let js_shown = json!({ "fn": "f", "args": [1.0] });
        assert!(
            case_keys_for_language(&js, crate::lang::Lang::Ts).contains(&key_for_language(
                &js_shown["fn"],
                &js_shown["args"],
                crate::lang::Lang::Ts
            ))
        );
        let class = json!({ "class": "C", "ctor": [1], "calls": [], "results": [] });
        let reported = json!({ "fn": "C", "args": [[1], []] });
        assert_eq!(
            case_keys(&class),
            vec![key(&reported["fn"], &reported["args"])]
        );
    }

    #[test]
    fn kwargs_cases_with_identical_positional_args_have_distinct_keys() {
        let first = json!({ "fn": "f", "args": [1], "kwargs": { "c": 2 } });
        let second = json!({ "fn": "f", "args": [1], "kwargs": { "c": 3 } });
        let positional_dict = json!({ "fn": "f", "args": [1, { "c": 2 }] });
        let empty = json!({ "fn": "f", "args": [1], "kwargs": {} });
        let absent = json!({ "fn": "f", "args": [1] });

        assert_eq!(
            case_keys(&first),
            vec![key(&json!("f"), &json!([1, { "c": 2 }]))]
        );
        assert_eq!(
            case_keys(&second),
            vec![key(&json!("f"), &json!([1, { "c": 3 }]))]
        );
        assert_ne!(case_keys(&first).first(), case_keys(&second).first());
        assert_ne!(case_keys(&first).first(), case_keys(&absent).first());
        assert_eq!(case_keys(&empty), case_keys(&absent));

        assert_ne!(case_id(&first), case_id(&second));
        assert_ne!(case_id(&first), case_id(&positional_dict));
        assert_ne!(case_id(&first), case_id(&absent));
        assert_eq!(case_id(&empty), case_id(&absent));
    }

    #[test]
    fn a_case_key_ignores_the_order_of_object_keys() {
        // The original and the port are different runtimes: the same value comes back with its
        // keys in a different order, and a case must still match its own report.
        let left = json!({ "fn": "f", "args": [{ "a": 1, "b": [2, { "c": 3, "d": 4 }] }] });
        let right = json!({ "fn": "f", "args": [{ "b": [2, { "d": 4, "c": 3 }], "a": 1 }] });
        assert_eq!(
            key(&left["fn"], &left["args"]),
            key(&right["fn"], &right["args"])
        );
    }

    #[test]
    fn restore_puts_files_back_or_removes_new_ones() {
        let dir =
            std::env::temp_dir().join(format!("rust-anything-restore-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let kept = dir.join(CASES);
        let fresh = dir.join(WORK_DIR).join(harness::TIMED_OUT);
        std::fs::write(&kept, "old").unwrap();
        {
            let _r = RestorePoint::save(&dir).unwrap();
            std::fs::write(&kept, "new").unwrap();
            std::fs::write(&fresh, "new").unwrap();
        }
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "old");
        assert!(!fresh.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rewinding_puts_files_back_and_keeps_the_guard() {
        let dir = std::env::temp_dir().join(format!("rust-anything-rewind-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let kept = dir.join(CASES);
        let fresh = dir.join(WORK_DIR).join(harness::TIMED_OUT);
        std::fs::write(&kept, "old").unwrap();
        let point = RestorePoint::save(&dir).unwrap();
        for _ in 0..2 {
            std::fs::write(&kept, "answers").unwrap();
            std::fs::write(&fresh, "answers").unwrap();
            point.rewind().unwrap();
            assert_eq!(std::fs::read_to_string(&kept).unwrap(), "old");
            assert!(!fresh.exists());
            assert!(restore_dir(&dir).exists());
        }
        std::fs::write(&kept, "edited by the port").unwrap();
        point.restore().unwrap();
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "old");
        assert!(!restore_dir(&dir).exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn failed_restore_keeps_a_recoverable_snapshot() {
        let dir = crate::app::temp_dir("failed-round-restore").unwrap();
        let cases = dir.join(CASES);
        std::fs::write(&cases, "before").unwrap();
        let point = RestorePoint::save(&dir).unwrap();
        std::fs::remove_file(&cases).unwrap();
        // A directory in place of the recording fails even as root.
        std::fs::create_dir(&cases).unwrap();
        assert!(point.restore().is_err());
        assert!(!restore_finished(&dir).exists());
        assert!(restore_dir(&dir).join(RESTORE_LIST).is_file());
        assert!(RestorePoint::save(&dir).is_err());
        std::fs::remove_dir(&cases).unwrap();
        assert!(put_back_locked(&dir).unwrap().is_some());
        assert_eq!(std::fs::read_to_string(&cases).unwrap(), "before");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn stale_marker_or_snapshot_must_be_removed_before_a_new_save() {
        let dir = crate::app::temp_dir("stale-round-marker").unwrap();
        let marker = restore_finished(&dir);
        let snapshot = restore_dir(&dir);
        std::fs::create_dir_all(&marker).unwrap();
        assert!(RestorePoint::save(&dir).is_err());
        assert!(!snapshot.exists());
        std::fs::remove_dir(&marker).unwrap();
        std::fs::write(&marker, "").unwrap();
        std::fs::write(&snapshot, "cannot be removed as a directory").unwrap();
        assert!(RestorePoint::save(&dir).is_err());
        assert!(marker.is_file());
        std::fs::remove_file(&snapshot).unwrap();
        let point = RestorePoint::save(&dir).unwrap();
        assert!(!marker.exists());
        point.restore().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn unreadable_snapshot_list_does_not_discard_the_only_copy() {
        let dir = crate::app::temp_dir("unreadable-round-list").unwrap();
        let snapshot = restore_dir(&dir);
        std::fs::create_dir_all(&snapshot).unwrap();
        std::fs::write(snapshot.join(RESTORE_LIST), [0xff]).unwrap();
        std::fs::write(snapshot.join(CASES), "before").unwrap();
        assert!(put_back_locked(&dir).is_err());
        assert!(snapshot.join(CASES).exists());
        std::fs::write(snapshot.join(RESTORE_LIST), "unknown-file").unwrap();
        assert!(put_back_locked(&dir).is_err());
        std::fs::create_dir(restore_finished(&dir)).unwrap();
        assert!(put_back_locked(&dir).is_err());
        assert!(snapshot.join(CASES).exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn incomplete_restore_list_does_not_change_recording() {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-incomplete-restore-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(restore_dir(&dir)).unwrap();
        let cases = dir.join(CASES);
        let original = b"original recording\n";
        std::fs::write(&cases, original).unwrap();
        // A crash during the temporary list write must not make recovery treat the
        // (not yet published) empty list as a completed snapshot.
        std::fs::write(restore_dir(&dir).join(format!("{RESTORE_LIST}.tmp")), "").unwrap();

        assert!(put_back_locked(&dir).unwrap().is_none());
        assert_eq!(std::fs::read(&cases).unwrap(), original);
        assert!(!restore_dir(&dir).exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn completed_empty_restore_list_removes_files_created_by_interrupted_round() {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-empty-restore-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(restore_dir(&dir)).unwrap();
        let cases = dir.join(CASES);
        std::fs::write(&cases, "created by interrupted round\n").unwrap();
        std::fs::write(restore_dir(&dir).join(RESTORE_LIST), "").unwrap();

        assert!(put_back_locked(&dir).unwrap().is_some());
        assert!(!cases.exists());
        assert!(!restore_dir(&dir).exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A `--keep` round that ends is over even when it cannot delete its copy (a read-only
    /// folder, a locked or immutable file, a volume that went read-only): the next reader must
    /// discard that copy, not put it back over the cases the round kept, and must go on
    /// discarding it for as long as the copy is there to read.
    #[cfg(unix)]
    #[test]
    fn a_copy_a_finished_round_could_not_delete_is_not_put_back() {
        use std::os::unix::fs::PermissionsExt;
        let dir = crate::app::temp_dir("fuzz-copy-left").unwrap();
        let recording = dir.join(CASES);
        let original = "{\"fn\":\"shout\",\"args\":[\"seed\"],\"ok\":\"SEED!\"}\n";
        let kept = "{\"fn\":\"shout\",\"args\":[\"kept\"],\"ok\":\"KEPT!\"}\n";
        std::fs::write(&recording, original).unwrap();
        let point = RestorePoint::save(&dir).unwrap();
        std::fs::write(&recording, "temporary cases").unwrap();
        let copy = restore_dir(&dir);
        std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o555)).unwrap();
        point.restore().unwrap();
        append_kept(&recording, original.to_string(), kept, Vec::new()).unwrap();
        let survived = copy.exists();
        if survived {
            assert!(RestorePoint::save(&dir).is_err());
            assert!(restore_finished(&dir).is_file());
        }
        // The read that finds the copy cannot delete it either: it is still there for the read
        // after that one, which must not read it as an interrupted round's.
        let first = put_back_locked(&dir).unwrap();
        let _ = std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o755));
        let second = put_back_locked(&dir).unwrap();
        let after = std::fs::read_to_string(&recording).unwrap();
        let left = copy.exists();
        let _ = std::fs::remove_dir_all(&dir);
        if !survived {
            return; // Running as root: the mode does not keep the folder.
        }
        assert!(
            first.is_some() && second.is_some(),
            "the copy was there and its round was finished: nothing ignored it"
        );
        assert_eq!(
            after,
            format!("{original}{kept}"),
            "the copy of the round before took back the case the round kept"
        );
        assert!(!left, "the copy was not gone once it could be deleted");
    }

    #[test]
    fn append_kept_refuses_secrets_and_leaves_existing_recording_untouched() {
        let dir =
            std::env::temp_dir().join(format!("rust-anything-fuzz-secret-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let recording = dir.join(CASES);
        let original = "{\"fn\":\"ok\",\"args\":[1],\"ok\":2}\n";
        std::fs::write(&recording, original).unwrap();

        let canary = "example-secret-canary";
        let kept = format!(
            "{{\"fn\":\"leak\",\"args\":[],\"ok\":\"{canary}\"}}\n\
             {{\"class\":\"Vault\",\"ctor\":[],\"calls\":[],\"results\":[\"{canary}\"]}}\n"
        );
        let env = vec![("MY_API_TOKEN".to_string(), canary.to_string())];
        let err = append_kept(&recording, original.to_string(), &kept, env)
            .unwrap_err()
            .to_string();
        assert!(err.contains("MY_API_TOKEN"), "{err}");
        assert!(err.contains("leak"), "{err}");
        assert!(err.contains("Vault"), "{err}");
        assert!(
            !err.contains(canary),
            "secret value must never appear: {err}"
        );
        assert_eq!(std::fs::read_to_string(&recording).unwrap(), original);

        let clean = "{\"fn\":\"add\",\"args\":[1,2],\"ok\":3}\n";
        append_kept(
            &recording,
            original.trim_end().to_string(),
            clean,
            vec![("MY_API_TOKEN".to_string(), canary.to_string())],
        )
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(&recording).unwrap(),
            format!("{original}{clean}")
        );

        // A lone trailing CR is JSON whitespace and part of the recorded hash.
        let prior = format!("\u{feff}{}\r", original.trim_end());
        append_kept(&recording, prior.clone(), clean, Vec::new()).unwrap();
        let after = std::fs::read_to_string(&recording).unwrap();
        assert_eq!(
            crate::recording::cases_hash(&after, 1),
            crate::recording::cases_hash(&prior, 1)
        );
        assert_eq!(lines(&after).count(), 2);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn param(ty: &str) -> crate::ts::exports::Param {
        crate::ts::exports::Param {
            name: "p".into(),
            ts_type: ty.into(),
            ..Default::default()
        }
    }

    #[test]
    fn two_runs_on_one_crate_do_not_overlap() {
        let dir = std::env::temp_dir().join(format!("rust-anything-lock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(crate::bridge::MANIFEST), "{}").unwrap();
        let first = RecordingLock::take(&dir).unwrap();
        let entered = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let waiter = {
            let (dir, entered) = (dir.clone(), entered.clone());
            std::thread::spawn(move || {
                let _second = RecordingLock::take(&dir).unwrap();
                entered.store(true, std::sync::atomic::Ordering::SeqCst);
            })
        };
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            !entered.load(std::sync::atomic::Ordering::SeqCst),
            "the second run waits while the first holds the recording"
        );
        drop(first);
        waiter.join().unwrap();
        assert!(entered.load(std::sync::atomic::Ordering::SeqCst));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_cancelled_call_stops_waiting_for_the_lock_and_puts_nothing_back() {
        let dir =
            std::env::temp_dir().join(format!("rust-anything-lock-cancel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(crate::bridge::MANIFEST), "{}").unwrap();
        let first = RecordingLock::take(&dir).unwrap();
        let waiter = {
            let dir = dir.clone();
            std::thread::spawn(move || {
                let call = crate::mcp::as_call();
                let cancel = call.canceller();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(200));
                    cancel();
                });
                let taken = RecordingLock::take_recovered(&dir).map(|_| ());
                drop(call);
                taken
            })
        };
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || done_tx.send(waiter.join().unwrap()).unwrap());
        let taken = done_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("the cancelled call still waits for the lock");
        assert!(
            taken.unwrap_err().to_string().contains("cancelled"),
            "a cancelled call does not go on with the lock"
        );
        drop(first);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_folder_that_is_no_crate_gets_no_lock_file() {
        let dir = std::env::temp_dir().join(format!("rust-anything-nolock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _lock = RecordingLock::take_recovered(&dir).unwrap();
        assert!(!dir.exists(), "taking the lock made the folder");
    }

    #[test]
    fn a_thread_that_holds_the_lock_takes_it_again_and_others_still_wait() {
        let dir = std::env::temp_dir().join(format!("rust-anything-relock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(crate::bridge::MANIFEST), "{}").unwrap();
        let outer = RecordingLock::take(&dir).unwrap();
        let inner = RecordingLock::take_recovered(&dir).unwrap();
        assert!(
            RecordingLock::try_take(&dir).unwrap().is_none(),
            "a try from the holding thread does not recover a live run"
        );
        drop(inner);
        let entered = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let waiter = {
            let (dir, entered) = (dir.clone(), entered.clone());
            std::thread::spawn(move || {
                let _other = RecordingLock::take(&dir).unwrap();
                entered.store(true, std::sync::atomic::Ordering::SeqCst);
            })
        };
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            !entered.load(std::sync::atomic::Ordering::SeqCst),
            "dropping the inner take keeps the outer one"
        );
        drop(outer);
        waiter.join().unwrap();
        assert!(entered.load(std::sync::atomic::Ordering::SeqCst));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn each_perturbation_changes_the_value_and_keeps_its_type() {
        let mut pick = Pick(1);
        for _ in 0..200 {
            let s = perturb_value(&json!("Hello"), &RType::Str, &mut pick).unwrap();
            let s = s.as_str().unwrap();
            assert_ne!(s, "Hello");
            assert_eq!(s.chars().count(), 5, "one character changes: {s}");
            assert_eq!(
                s.chars()
                    .zip("Hello".chars())
                    .filter(|(a, b)| a != b)
                    .count(),
                1
            );
            assert_eq!(
                perturb_value(&json!(7), &RType::F64, &mut pick),
                Some(json!(-7.0))
            );
            assert_eq!(
                perturb_value(&json!(7), &RType::Int, &mut pick),
                Some(json!(-7))
            );
            assert_eq!(
                perturb_value(&json!(-2.5), &RType::F64, &mut pick),
                Some(json!(2.5))
            );
            assert_eq!(
                perturb_value(&json!(true), &RType::Bool, &mut pick),
                Some(json!(false))
            );
            let list = json!(["a", "b", "c"]);
            let changed =
                perturb_value(&list, &RType::Vec(Box::new(RType::Str)), &mut pick).unwrap();
            assert_ne!(changed, list);
            let items = changed.as_array().unwrap();
            assert!((2..=4).contains(&items.len()), "{changed}");
            assert!(items.iter().all(Value::is_string), "{changed}");
        }
    }

    #[test]
    fn a_value_is_not_perturbed_when_that_would_change_its_type() {
        let mut pick = Pick(2);
        // Structured values, byte buffers, a missing optional, encoded NaN/undefined and a
        // string for a number stay as recorded: the type is the function's, not ours to change.
        for (v, ty) in [
            (json!({ "a": 1 }), RType::Json),
            (json!([1, 2]), RType::Bytes),
            (json!(null), RType::Opt(Box::new(RType::Str))),
            (json!({ "$num": "NaN" }), RType::F64),
            (
                json!({ "$undefined": true }),
                RType::Opt(Box::new(RType::F64)),
            ),
            (json!("7"), RType::F64),
        ] {
            assert_eq!(perturb_value(&v, &ty, &mut pick), None, "{v}");
        }
        // An empty list has nothing to swap, remove or copy; an empty string gains a character.
        assert_eq!(
            perturb_value(&json!([]), &RType::Vec(Box::new(RType::Str)), &mut pick),
            None
        );
        assert_eq!(
            perturb_value(&json!(""), &RType::Str, &mut pick),
            Some(json!("a"))
        );
        assert_eq!(
            perturb_value(&json!(0), &RType::Int, &mut pick),
            Some(json!(1))
        );
        // A list of equal items cannot be swapped, but it can lose or gain one.
        let same = json!(["x", "x"]);
        for _ in 0..50 {
            let c = perturb_value(&same, &RType::Vec(Box::new(RType::Str)), &mut pick);
            assert_ne!(c.unwrap(), same);
        }
    }

    #[test]
    fn a_call_outside_its_declared_types_is_not_a_held_out_input() {
        // The demo fixture's signature: `normalize(entries: readonly Entry[], prefix?: string)`.
        let types = [LocalType {
            name: "Entry".into(),
            text: "export interface Entry { readonly key: string; readonly value: string | null }"
                .into(),
            alias: false,
        }];
        let params = [
            param("readonly Entry[]"),
            Param {
                optional: true,
                ..param("string")
            },
        ];
        let ok = |args: &[Value]| call_conforms(args, &params, &types);
        let entry = json!({ "key": "k", "value": null });
        assert!(ok(&[json!([]), json!("p")]));
        assert!(ok(&[
            json!([entry.clone(), { "key": "a", "value": "b" }]),
            json!("p")
        ]));
        assert!(ok(&[json!([entry]), json!({ "$undefined": true })]));
        assert!(ok(&[json!([]), json!(null)]));
        // A non-list for a list, a list of things that are not entries, a number for a string.
        for bad in [json!(0), json!(true), json!({}), json!("x"), json!(null)] {
            assert!(!ok(&[bad.clone(), json!("p")]), "{bad}");
        }
        for bad in [
            json!(["a", 1]),
            json!([null]),
            json!([1]),
            json!([{ "key": 1, "value": null }]),
        ] {
            assert!(!ok(&[bad.clone(), json!("p")]), "{bad}");
        }
        assert!(
            !ok(&[json!([{ "value": "v" }]), json!("p")]),
            "a required property is missing"
        );
        assert!(!ok(&[json!([]), json!(3)]));
        // A type nobody models accepts anything, so nothing is dropped for lack of knowledge: an
        // unknown element type takes any element, though the parameter is still a list.
        let unknown_list = [param("readonly Unknown[]")];
        assert!(call_conforms(&[json!([0, "x", null])], &unknown_list, &[]));
        assert!(!call_conforms(&[json!(0)], &unknown_list, &[]));
        assert!(call_conforms(&[json!(0)], &[param("unknown")], &[]));
        assert!(call_conforms(&[json!(0)], &[param("Unknown")], &[]));
        // Literals, unions and numbers; the record codec's markers stand for what they encode.
        assert!(call_conforms(
            &[json!("fast")],
            &[param("'fast' | 'safe'")],
            &[]
        ));
        assert!(!call_conforms(
            &[json!("slow")],
            &[param("'fast' | 'safe'")],
            &[]
        ));
        assert!(call_conforms(
            &[json!({ "$num": "NaN" })],
            &[param("number")],
            &[]
        ));
        assert!(call_conforms(
            &[json!({ "$utf16": [55357] })],
            &[param("string")],
            &[]
        ));
        assert!(!call_conforms(
            &[json!({ "$num": "NaN" })],
            &[param("string")],
            &[]
        ));
        assert!(!call_conforms(
            &[json!({ "$undefined": true })],
            &[param("string")],
            &[]
        ));
        assert!(!call_conforms(
            &[json!([1, "2"])],
            &[param("number[]")],
            &[]
        ));
        // A rest parameter and extra arguments are not judged.
        let rest = [Param {
            rest: true,
            ..param("number")
        }];
        assert!(call_conforms(&[json!("anything")], &rest, &[]));
        assert!(call_conforms(
            &[json!("a"), json!(1)],
            &[param("string")],
            &[]
        ));
    }

    #[test]
    fn tuple_arguments_must_have_the_declared_length() {
        let tuple = [param("[string, number]")];
        assert!(call_conforms(&[json!(["a", 1])], &tuple, &[]));
        assert!(!call_conforms(&[json!([])], &tuple, &[]));
        assert!(!call_conforms(&[json!(["a"])], &tuple, &[]));
        assert!(!call_conforms(&[json!(["a", 1, true])], &tuple, &[]));
        assert!(!call_conforms(&[json!(["a", "b"])], &tuple, &[]));
    }

    #[test]
    fn lists_of_structured_values_and_literal_typed_strings_are_left_alone() {
        let mut pick = Pick(5);
        // A list is only edited when its elements are values this check understands.
        let objects = json!([{ "id": 1 }, { "id": 2 }]);
        assert_eq!(
            perturb_value(&objects, &RType::Vec(Box::new(RType::Json)), &mut pick),
            None
        );
        let nested = json!([["a", "b"], ["c"]]);
        let ty = RType::Vec(Box::new(RType::Vec(Box::new(RType::Str))));
        assert!(perturb_value(&nested, &ty, &mut pick).is_some());
        // A string typed as a union of literals is a smaller set than `string`.
        for literal in ["'fast' | 'safe'", "\"a\" | \"b\"", "`id-${number}`"] {
            let params = [param(literal)];
            for _ in 0..20 {
                assert_eq!(
                    perturb_args(&[json!("fast")], &params, &[], &mut pick),
                    None
                );
            }
        }
        assert!(perturb_args(&[json!("fast")], &[param("string")], &[], &mut pick).is_some());
    }

    #[test]
    fn a_call_keeps_its_arity_and_changes_one_argument() {
        let params = [param("string"), param("number[]"), param("Opts")];
        let args = vec![json!("abc"), json!([1, 2, 3]), json!({ "k": 1 })];
        let mut pick = Pick(3);
        let mut touched = HashSet::new();
        for _ in 0..100 {
            let out = perturb_args(&args, &params, &[], &mut pick).unwrap();
            assert_eq!(out.len(), 3);
            let differing: Vec<usize> = (0..3).filter(|&i| out[i] != args[i]).collect();
            assert_eq!(differing.len(), 1, "{out:?}");
            touched.extend(differing);
        }
        assert_eq!(
            touched,
            HashSet::from([0, 1]),
            "the object argument is left alone"
        );
        // Only an argument that cannot change: no perturbation.
        assert_eq!(
            perturb_args(&[json!({ "k": 1 })], &[param("Opts")], &[], &mut pick),
            None
        );
    }

    #[test]
    fn perturbing_is_a_function_of_the_seed() {
        let params = [param("string"), param("number")];
        let args = vec![json!("some text"), json!(41)];
        let run = |seed| {
            let mut pick = Pick(seed);
            (0..10)
                .map(|_| perturb_args(&args, &params, &[], &mut pick))
                .collect::<Vec<_>>()
        };
        assert_eq!(run(9), run(9));
        assert_ne!(run(9), run(10));
    }

    #[test]
    fn the_ports_run_end_to_end_are_the_only_ones_supported() {
        use crate::bridge::Kind;
        use crate::lang::Lang;
        assert_eq!(unsupported(Lang::Ts, Kind::Napi), None);
        assert_eq!(unsupported(Lang::Python, Kind::Pyo3), None);
        assert!(unsupported(Lang::Ts, Kind::Wasm).is_some());
        let why = unsupported(Lang::Python, Kind::Ffi).unwrap();
        assert!(
            why.contains("only tested for TypeScript/JavaScript napi and Python PyO3"),
            "{why}"
        );
        assert!(why.contains("Python"), "{why}");
        assert!(why.contains("JSON dispatcher"), "{why}");
    }

    #[test]
    fn perturbed_cases_deduplicates_with_case_id_and_keeps_kwargs_separate() {
        let manifest: Manifest = serde_json::from_value(json!({
            "schema": "1",
            "root": ".",
            "unit": "flip.py",
            "language": "python",
            "kind": "pyo3",
            "crate_name": "flip-rs",
            "exports": [{
                "name": "flip",
                "file": "flip.py",
                "line": 1,
                "params": [{ "name": "flag", "ts_type": "boolean", "optional": false, "rest": false }],
                "returns": "boolean",
                "is_async": false
            }]
        }))
        .unwrap();
        let signatures = Signatures::of(&manifest);
        let recorded = "{\"fn\":\"flip\",\"args\":[true],\"ok\":false}\n";

        let mut blocked = HashSet::from([
            case_id_for_language(&json!({ "fn": "flip", "args": [true] }), manifest.language),
            case_id_for_language(&json!({ "fn": "flip", "args": [false] }), manifest.language),
        ]);
        assert!(
            perturbed_cases(recorded, &manifest, &signatures, 1, 7, &mut blocked).is_empty(),
            "positional case already in seen is not regenerated"
        );

        let mut kwargs_only = HashSet::from([
            case_id(&json!({ "fn": "flip", "args": [true] })),
            case_id_for_language(
                &json!({ "fn": "flip", "args": [false], "kwargs": { "k": 1 } }),
                manifest.language,
            ),
        ]);
        let generated = perturbed_cases(recorded, &manifest, &signatures, 1, 7, &mut kwargs_only);
        assert_eq!(generated.len(), 1, "{generated:?}");
        assert_eq!(generated[0]["args"], json!([false]));
    }

    #[test]
    fn perturbed_cases_preserves_kwargs_and_perturbs_a_keyword_only_function() {
        let manifest: Manifest = serde_json::from_value(json!({
            "schema": "1",
            "root": ".",
            "unit": "tag.py",
            "language": "python",
            "kind": "pyo3",
            "crate_name": "tag-rs",
            "exports": [{
                "name": "tag",
                "file": "tag.py",
                "line": 1,
                "params": [
                    { "name": "text", "ts_type": "string", "optional": false, "rest": false },
                    { "name": "suffix", "ts_type": "string", "optional": true, "rest": false, "keyword_only": true }
                ],
                "returns": "string",
                "is_async": false
            }]
        }))
        .unwrap();
        let signatures = Signatures::of(&manifest);
        let recorded = "{\"fn\":\"tag\",\"module\":\"tag.py\",\"args\":[\"hi\"],\"kwargs\":{\"suffix\":\"!\"},\"ok\":\"hi!\"}\n";
        let mut seen = HashSet::new();
        let generated = perturbed_cases(recorded, &manifest, &signatures, 1, 7, &mut seen);
        assert_eq!(generated.len(), 1, "{generated:?}");
        assert_eq!(generated[0]["fn"], json!("tag"));
        assert_eq!(
            generated[0]["kwargs"],
            json!({ "suffix": "!" }),
            "keyword binding is preserved"
        );
        assert_ne!(
            generated[0]["args"],
            json!(["hi"]),
            "the positional argument was perturbed"
        );
    }

    #[test]
    fn perturbed_cases_skip_a_call_whose_keyword_argument_is_outside_its_parameter() {
        let manifest: Manifest = serde_json::from_value(json!({
            "schema": "1",
            "root": ".",
            "unit": "tag.py",
            "language": "python",
            "kind": "pyo3",
            "crate_name": "tag-rs",
            "exports": [{
                "name": "tag",
                "file": "tag.py",
                "line": 1,
                "params": [
                    { "name": "text", "ts_type": "string", "optional": false, "rest": false },
                    { "name": "suffix", "ts_type": "string", "optional": true, "rest": false, "keyword_only": true }
                ],
                "returns": "string",
                "is_async": false
            }]
        }))
        .unwrap();
        let signatures = Signatures::of(&manifest);
        let recorded = "{\"fn\":\"tag\",\"module\":\"tag.py\",\"args\":[\"hi\"],\"kwargs\":{\"suffix\":5},\"ok\":null}\n";
        let generated =
            perturbed_cases(recorded, &manifest, &signatures, 1, 7, &mut HashSet::new());
        assert!(generated.is_empty(), "{generated:?}");
        let fitting = recorded.replace("\"suffix\":5", "\"suffix\":\"!\"");
        let generated =
            perturbed_cases(&fitting, &manifest, &signatures, 1, 7, &mut HashSet::new());
        assert_eq!(generated.len(), 1, "{generated:?}");
    }

    #[test]
    fn all_keyword_calls_change_one_named_binding_and_keep_the_others() {
        let mut manifest: Manifest = serde_json::from_value(json!({
            "schema": "1", "root": ".", "unit": "tag.py", "language": "python",
            "kind": "pyo3", "crate_name": "tag-rs",
            "exports": [{
                "name": "tag", "file": "tag.py", "line": 1, "params": [],
                "returns": "string", "is_async": false
            }]
        }))
        .unwrap();
        for (ty, value, expected) in [
            ("string", json!("hi"), None),
            ("number", json!(3), Some(json!(-3.0))),
            ("int", json!(3), Some(json!(-3))),
            ("boolean", json!(true), Some(json!(false))),
        ] {
            manifest.exports[0].params = vec![
                Param {
                    name: "suffix".into(),
                    keyword_only: true,
                    ..param("'!'")
                },
                Param {
                    name: "text".into(),
                    keyword_only: true,
                    ..param(ty)
                },
            ];
            let signatures = Signatures::of(&manifest);
            let base = json!({ "fn": "tag", "args": [], "kwargs": { "text": value, "suffix": "!", "extra": 9 } });
            let mut seen = HashSet::from([case_id_for_language(&base, manifest.language)]);
            let generated =
                perturbed_cases(&base.to_string(), &manifest, &signatures, 1, 7, &mut seen);
            assert_eq!(generated.len(), 1, "{ty}: {generated:?}");
            let case = &generated[0];
            assert_eq!(case["fn"], "tag");
            assert_eq!(case["args"], json!([]));
            assert_eq!(case["kwargs"].as_object().unwrap().len(), 3);
            assert_eq!(case["kwargs"]["suffix"], "!");
            assert_eq!(case["kwargs"]["extra"], 9);
            assert_ne!(case["kwargs"]["text"], value);
            if let Some(expected) = expected {
                assert_eq!(case["kwargs"]["text"], expected);
            }
            let mut blocked = HashSet::from([case_id_for_language(case, manifest.language)]);
            // These types have exactly one sign/boolean perturbation.
            if ty != "string" {
                assert!(
                    perturbed_cases(
                        &base.to_string(),
                        &manifest,
                        &signatures,
                        1,
                        7,
                        &mut blocked
                    )
                    .is_empty()
                );
            }
        }
        for p in [
            param("'hi'"),
            param("Opts"),
            Param {
                rest: true,
                ..param("string")
            },
        ] {
            manifest.exports[0].params = vec![Param {
                name: "text".into(),
                keyword_only: true,
                ..p
            }];
            let signatures = Signatures::of(&manifest);
            for kwargs in [
                json!({}),
                json!({ "unknown": "hi" }),
                json!({ "text": "hi" }),
            ] {
                let base = json!({ "fn": "tag", "args": [], "kwargs": kwargs });
                assert!(
                    perturbed_cases(
                        &base.to_string(),
                        &manifest,
                        &signatures,
                        1,
                        7,
                        &mut HashSet::new()
                    )
                    .is_empty()
                );
            }
        }
    }
}
