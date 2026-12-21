//! What a check found, and how strong that evidence is.

use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "rust-anything/claims@1";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Passed,
    Failed,
    Unsupported,
    Warning,
    #[default]
    #[serde(other)]
    NotRun,
}

impl Outcome {
    pub fn skipped(self) -> bool {
        matches!(self, Self::NotRun | Self::Unsupported)
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::Warning => "warning",
            Self::NotRun => "not run",
            Self::Unsupported => "not supported",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Measured,
    Inferred,
    Tested,
    Bounded,
    Proven,
    #[default]
    #[serde(other)]
    Unknown,
}

impl Level {
    pub fn word(self) -> &'static str {
        match self {
            Self::Measured => "measured",
            Self::Inferred => "inferred",
            Self::Tested => "tested",
            Self::Bounded => "bounded",
            Self::Proven => "proven",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Against {
    Original,
    ReferencePort,
    Spec,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inputs {
    pub count: usize,
    pub source: String,
    pub seed: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bound {
    pub limit: String,
    pub domain: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tool {
    pub name: String,
    pub version: Option<String>,
}

#[derive(Debug, Clone)]
pub struct BoundedRun {
    pub tool: String,
    pub version: String,
    pub limit: String,
    pub domain: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Next {
    pub argv: Option<Vec<String>>,
    pub why: String,
}

impl Next {
    pub fn run(argv: Vec<String>, why: impl Into<String>) -> Self {
        Self {
            argv: Some(argv),
            why: why.into(),
        }
    }

    pub fn person(why: impl Into<String>) -> Self {
        Self {
            argv: None,
            why: why.into(),
        }
    }

    pub fn command(&self, from: &std::path::Path) -> Option<String> {
        let words: Vec<String> = self
            .argv
            .as_ref()?
            .iter()
            .map(|arg| {
                let path = std::path::Path::new(arg);
                let shown = match path.strip_prefix(from) {
                    Ok(rest) if rest.as_os_str().is_empty() => ".".into(),
                    Ok(rest) if path.is_absolute() => {
                        let rest = rest.to_string_lossy();
                        if cfg!(windows) {
                            rest.replace('\\', "/")
                        } else {
                            rest.into_owned()
                        }
                    }
                    _ => arg.clone(),
                };
                crate::app::cli_arg(&shown)
            })
            .collect();
        Some(words.join(" "))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Claim {
    id: String,
    against: Against,
    outcome: Outcome,
    level: Level,
    scope: String,
    inputs: Option<Inputs>,
    bound: Option<Bound>,
    tool: Option<Tool>,
    reason: Option<String>,
    rests_on: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<Next>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedClaim {
    pub id: String,
    pub against: Against,
    pub outcome: Outcome,
    pub level: Level,
    pub scope: String,
    pub inputs: Option<Inputs>,
    pub reason: Option<String>,
    #[serde(default)]
    pub rests_on: Vec<String>,
}

impl SavedClaim {
    pub fn is_plausible(&self) -> bool {
        match self.level {
            Level::Unknown => self.outcome.skipped() || self.outcome == Outcome::Warning,
            Level::Proven | Level::Bounded => self.against == Against::Spec,
            Level::Measured | Level::Inferred | Level::Tested => {
                matches!(self.outcome, Outcome::Passed | Outcome::Failed)
            }
        }
    }
}

impl Claim {
    fn new(
        id: &str,
        against: Against,
        outcome: Outcome,
        level: Level,
        scope: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            against,
            outcome,
            level,
            scope: scope.into(),
            inputs: None,
            bound: None,
            tool: None,
            reason: None,
            rests_on: Vec::new(),
            next: None,
        }
    }

    pub fn tested(id: &str, against: Against, held: bool, scope: impl Into<String>) -> Self {
        Self::new(id, against, held_or_not(held), Level::Tested, scope)
    }

    pub fn measured(id: &str, against: Against, held: bool, scope: impl Into<String>) -> Self {
        Self::new(id, against, held_or_not(held), Level::Measured, scope)
    }

    pub fn inferred(id: &str, against: Against, scope: impl AsRef<str>) -> Self {
        let scope = format!("observed behavior: {}", scope.as_ref());
        Self::new(id, against, Outcome::Passed, Level::Inferred, scope)
    }

    pub fn bounded(
        id: &str,
        against: Against,
        held: bool,
        scope: impl Into<String>,
        run: BoundedRun,
    ) -> anyhow::Result<Self> {
        for (what, text) in [
            ("tool", &run.tool),
            ("version", &run.version),
            ("limit", &run.limit),
            ("domain", &run.domain),
        ] {
            anyhow::ensure!(
                !text.trim().is_empty(),
                "a bounded result needs its {what}, and `{id}` has none"
            );
        }
        Ok(Self {
            bound: Some(Bound {
                limit: run.limit,
                domain: run.domain,
            }),
            tool: Some(Tool {
                name: run.tool,
                version: Some(run.version),
            }),
            ..Self::new(id, against, held_or_not(held), Level::Bounded, scope)
        })
    }

    pub fn proven(id: &str, proof: &crate::anneal::Proof) -> Self {
        Self {
            tool: Some(Tool {
                name: proof.tool().into(),
                version: None,
            }),
            ..Self::new(
                id,
                Against::Spec,
                Outcome::Passed,
                Level::Proven,
                proof.scope(),
            )
        }
        .rests_on(proof.rests_on())
    }

    pub fn not_run(
        id: &str,
        against: Against,
        scope: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self::unknown(id, against, Outcome::NotRun, scope, reason)
    }

    pub fn unsupported(
        id: &str,
        against: Against,
        scope: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self::unknown(id, against, Outcome::Unsupported, scope, reason)
    }

    pub fn warning(
        id: &str,
        against: Against,
        scope: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self::unknown(id, against, Outcome::Warning, scope, reason)
    }

    fn unknown(
        id: &str,
        against: Against,
        outcome: Outcome,
        scope: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            reason: Some(reason.into()),
            ..Self::new(id, against, outcome, Level::Unknown, scope)
        }
    }

    #[must_use]
    pub fn inputs(mut self, count: usize, source: impl Into<String>, seed: Option<u64>) -> Self {
        self.inputs = Some(Inputs {
            count,
            source: source.into(),
            seed,
        });
        self
    }

    #[must_use]
    pub fn rests_on(mut self, more: impl IntoIterator<Item = String>) -> Self {
        for what in more {
            if !self.rests_on.contains(&what) {
                self.rests_on.push(what);
            }
        }
        self
    }

    #[must_use]
    pub fn next(mut self, step: Next) -> Self {
        self.next = Some(step);
        self
    }

    pub fn next_step(&self) -> Option<&Next> {
        self.next.as_ref()
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn against(&self) -> Against {
        self.against
    }

    pub fn outcome(&self) -> Outcome {
        self.outcome
    }

    pub fn level(&self) -> Level {
        self.level
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }

    pub fn reason(&self) -> Option<&str> {
        self.reason.as_deref()
    }

    pub fn input_count(&self) -> Option<usize> {
        self.inputs.as_ref().map(|i| i.count)
    }

    pub fn assumptions(&self) -> &[String] {
        &self.rests_on
    }
}

fn held_or_not(held: bool) -> Outcome {
    if held {
        Outcome::Passed
    } else {
        Outcome::Failed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_claim_serializes_every_field_of_the_format() {
        let claim = Claim::tested("held-out", Against::Original, true, "all exports")
            .inputs(150, "fresh+explored+perturbed", Some(7))
            .rests_on([
                "float-tolerance:1e-9".into(),
                "domain:format.pattern".into(),
            ])
            .rests_on(["float-tolerance:1e-9".into()]);
        assert_eq!(
            serde_json::to_value(claim).unwrap(),
            serde_json::json!({
                "id": "held-out", "against": "original", "outcome": "passed", "level": "tested",
                "scope": "all exports",
                "inputs": { "count": 150, "source": "fresh+explored+perturbed", "seed": 7 },
                "bound": null, "tool": null, "reason": null,
                "rests_on": ["float-tolerance:1e-9", "domain:format.pattern"]
            })
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_backslash_in_a_unix_path_stays_in_the_command() {
        let next = Next::run(vec!["rust-anything".into(), "/repo/rust/a\\b".into()], "x");
        assert_eq!(
            next.command(std::path::Path::new("/repo")).unwrap(),
            "rust-anything 'rust/a\\b'"
        );
    }

    #[test]
    fn a_check_that_did_not_settle_anything_is_unknown_at_every_outcome() {
        for claim in [
            Claim::not_run("a", Against::Original, "x", "off"),
            Claim::unsupported("a", Against::Original, "x", "Go"),
            Claim::warning("a", Against::Spec, "x", "refused"),
        ] {
            assert_eq!(claim.level(), Level::Unknown, "{claim:?}");
            assert_ne!(claim.outcome(), Outcome::Passed, "{claim:?}");
            assert!(claim.reason().is_some());
        }
    }

    #[test]
    fn a_replay_is_at_most_tested_and_a_pattern_is_named_as_observed() {
        let every = Claim::tested(
            "equiv",
            Against::ReferencePort,
            true,
            "every value of the declared type",
        );
        assert_eq!(every.level(), Level::Tested);
        let seen = Claim::inferred("pattern", Against::Original, "the result is never empty");
        assert_eq!(seen.level(), Level::Inferred);
        assert!(seen.scope().starts_with("observed behavior: "));
    }

    #[test]
    fn a_bounded_claim_without_its_bound_is_refused() {
        let run = |limit: &str| BoundedRun {
            tool: "kani".into(),
            version: "0.60".into(),
            limit: limit.into(),
            domain: "every i64".into(),
        };
        let bounded = |limit| Claim::bounded("b", Against::ReferencePort, true, "add", run(limit));
        assert!(bounded(" ").is_err());
        let claim = bounded("8 loop turns").unwrap();
        assert_eq!(claim.level(), Level::Bounded);
        let json = serde_json::to_value(claim).unwrap();
        assert_eq!(json["bound"]["limit"], "8 loop turns");
        assert_eq!(json["against"], "reference-port");
        assert_eq!(json["tool"]["version"], "0.60");
    }

    #[test]
    fn an_unknown_word_reads_as_unknown() {
        assert_eq!(
            serde_json::from_str::<Level>("\"certain\"").unwrap(),
            Level::Unknown
        );
        let outcome = serde_json::from_str::<Outcome>("\"maybe\"").unwrap();
        assert!(outcome.skipped(), "{outcome:?}");
        assert_eq!(
            serde_json::from_str::<Outcome>("\"not_run\"").unwrap(),
            Outcome::NotRun
        );
        assert_eq!(
            serde_json::from_str::<Level>("\"tested\"").unwrap(),
            Level::Tested
        );
    }
}
