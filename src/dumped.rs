use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Component, Path, PathBuf};

use anyhow::{Result, bail, ensure};
use serde::Serialize;

use crate::app::{Normalizers, compare_with};
use crate::effects::{EffectsConfig, Sinks, dump_failure};

const WAL: &str = "-wal";
const COMPANIONS: [&str; 3] = [WAL, "-shm", "-journal"];
const MAGIC: &[u8] = b"SQLite format 3\0";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dumped {
    pub path: String,
    pub written: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dump_unchanged: Vec<String>,
}

impl Dumped {
    pub fn lines(&self) -> Vec<String> {
        if self.written == 0 {
            return vec![format!(
                "No case wrote {}, so --dumped has nothing to compare there: check the path, which is relative to the folder the case runs in.",
                self.path
            )];
        }
        let mut lines = vec![format!(
            "Compared by its content, not byte for byte: {} (--dumped), written in {}. --db-dump is the only check of its rows.",
            self.path,
            crate::report::count(self.written, "case")
        )];
        if !self.dump_unchanged.is_empty() {
            lines.push(format!(
                "Warning: the --db-dump command does not show what changed in {} in {}: what those cases wrote there is not compared. Make the command print every table.",
                self.path,
                self.dump_unchanged.join(", ")
            ));
        }
        lines
    }
}

pub fn replay_line(paths: &[String]) -> Option<String> {
    (!paths.is_empty()).then(|| {
        format!(
            "Not compared byte for byte: {} (--dumped). --db-dump compares the content.",
            paths.join(", ")
        )
    })
}

pub(crate) fn parse(paths: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for given in paths {
        let parts: Vec<_> = Path::new(given)
            .components()
            .filter(|c| !matches!(c, Component::CurDir))
            .collect();
        ensure!(
            !parts.is_empty() && parts.iter().all(|c| matches!(c, Component::Normal(_))),
            "--dumped `{given}`: give a relative path inside the folder the case runs in, such as data/app.db"
        );
        let path = parts
            .iter()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        if !out.contains(&path) {
            out.push(path);
        }
    }
    Ok(out)
}

pub(crate) fn check(effects: Option<&EffectsConfig>, server: bool) -> Result<()> {
    let Some(effects) = effects.filter(|e| !e.dumped.is_empty()) else {
        return Ok(());
    };
    let paths = effects.dumped.join(", ");
    ensure!(
        !server,
        "--dumped ({paths}) is for a CLI, and this recording is for a server, whose files are compared only through --db-dump anyway: leave it out, or clear a saved one with --no-dumped"
    );
    ensure!(
        effects.db_dump.is_some(),
        "--dumped ({paths}) stops the byte comparison of that file, so a command has to show its content: add --db-dump \"sqlite3 {} .dump\", or clear the setting with --no-dumped",
        effects.dumped[0]
    );
    Ok(())
}

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

pub(crate) fn fold(
    work: &Path,
    dumped: &[String],
    files: &mut BTreeMap<PathBuf, Vec<u8>>,
    removed: &mut Vec<PathBuf>,
) {
    for path in dumped.iter().map(PathBuf::from) {
        let logged = files
            .get(&beside(&path, WAL))
            .is_some_and(|log| !log.is_empty());
        for suffix in COMPANIONS {
            let companion = beside(&path, suffix);
            files.remove(&companion);
            removed.retain(|gone| *gone != companion);
        }
        if logged
            && !files.contains_key(&path)
            && let Ok(bytes) = std::fs::read(work.join(&path))
        {
            files.insert(path, bytes);
        }
    }
}

#[derive(Hash)]
pub(crate) struct Held {
    path: PathBuf,
    file: Option<Vec<u8>>,
    log: Option<Vec<u8>>,
}

impl Held {
    fn digest(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }

    fn put_back(&self, work: &Path) -> Result<()> {
        let path = work.join(&self.path);
        for suffix in COMPANIONS {
            let _ = std::fs::remove_file(beside(&path, suffix));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, self.file.as_deref().unwrap_or_default())?;
        if let Some(log) = &self.log {
            std::fs::write(beside(&path, WAL), log)?;
        }
        Ok(())
    }
}

pub(crate) fn hold(work: &Path, dumped: &[String]) -> Vec<Held> {
    dumped
        .iter()
        .map(|path| {
            let path = PathBuf::from(path);
            Held {
                file: std::fs::read(work.join(&path)).ok(),
                log: std::fs::read(beside(&work.join(&path), WAL)).ok(),
                path,
            }
        })
        .collect()
}

#[derive(Debug, Clone)]
pub(crate) struct Probe {
    path: PathBuf,
    sqlite: bool,
    before: u64,
    after: u64,
    dump: String,
    earlier: Option<Vec<u8>>,
}

pub(crate) struct Seen<'a> {
    pub(crate) name: &'a str,
    pub(crate) probes: &'a [Probe],
    pub(crate) effects: &'a [u8],
    pub(crate) unordered: bool,
    pub(crate) wild: bool,
}

impl Seen<'_> {
    fn moved(&self, norm: &Normalizers, probe: &Probe) -> Option<bool> {
        let earlier = probe.earlier.as_ref()?;
        let same = compare_with(
            norm,
            self.effects,
            earlier,
            false,
            self.unordered,
            self.wild,
        );
        Some(same.is_some())
    }
}

pub(crate) fn probe(
    work: &Path,
    repo: &Path,
    sinks: &Sinks,
    written: &BTreeMap<PathBuf, Vec<u8>>,
    (before, after): (&[Held], &[Held]),
    dump: &str,
    as_effects: impl Fn(&str) -> Vec<u8>,
) -> Result<Vec<Probe>> {
    let mut probes = Vec::new();
    for (was, is) in before.iter().zip(after) {
        if !written.contains_key(&was.path) {
            continue;
        }
        was.put_back(work)?;
        let earlier = sinks.dump(work, repo).unwrap_or_default();
        is.put_back(work)?;
        let file = is.file.as_deref().unwrap_or_default();
        probes.push(Probe {
            path: was.path.clone(),
            sqlite: file.is_empty() || file.starts_with(MAGIC),
            before: was.digest(),
            after: is.digest(),
            dump: dump.to_string(),
            earlier: dump_failure(earlier.as_bytes())
                .is_none()
                .then(|| as_effects(&earlier)),
        });
    }
    Ok(probes)
}

pub(crate) fn judge(
    effects: Option<&EffectsConfig>,
    norm: &Normalizers,
    cases: &[Seen],
) -> Result<Vec<Dumped>> {
    let Some(effects) = effects else {
        return Ok(Vec::new());
    };
    let command = effects.db_dump.as_deref().unwrap_or_default();
    let mut out = Vec::new();
    for path in &effects.dumped {
        let writes: Vec<(&Seen, &Probe, String)> = cases
            .iter()
            .flat_map(|seen| seen.probes.iter().map(move |p| (seen, p)))
            .filter(|(_, p)| p.path == Path::new(path))
            .map(|(seen, p)| (seen, p, norm.canonical(&norm.apply(&p.dump))))
            .collect();
        if let Some((seen, ..)) = writes.iter().find(|(_, p, _)| !p.sqlite) {
            bail!(
                "--dumped {path}: the file case {} wrote is not a SQLite file. Leave out --dumped for it, and it is compared byte for byte. Nothing was written",
                seen.name
            );
        }
        let unchanged: Vec<String> = writes
            .iter()
            .filter(|(seen, p, dump)| {
                let others = || {
                    writes
                        .iter()
                        .filter(|(_, other, _)| other.before == p.before && other.after != p.after)
                };
                let shown = seen
                    .moved(norm, p)
                    .unwrap_or_else(|| others().any(|(_, _, other)| other != dump));
                !shown || others().any(|(_, _, other)| other == dump)
            })
            .map(|(seen, ..)| seen.name.to_string())
            .collect();
        ensure!(
            writes.is_empty() || unchanged.len() < writes.len(),
            "the --db-dump command {} does not show what changed in {path} ({} wrote it): with --dumped nothing would compare that file. Use a command that prints its rows, such as --db-dump \"sqlite3 {path} .dump\", and record again. Nothing was written",
            crate::app::code_span(command),
            crate::report::count(writes.len(), "case")
        );
        out.push(Dumped {
            path: path.clone(),
            written: writes.len(),
            dump_unchanged: unchanged,
        });
    }
    Ok(out)
}
