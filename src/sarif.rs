//! SARIF output for `analyze`: migration advice, never source or recorded values.

use std::collections::BTreeMap;
use std::path::Path;

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde_json::{Value, json};

use crate::analyze::Report;
use crate::risks::{Risk, Severity};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct RepositoryPrefix {
    pub prefix: Option<String>,
    pub warning: Option<String>,
}

fn decide_repository_prefix(has_git: bool, result: Result<String, bool>) -> RepositoryPrefix {
    if !has_git {
        return RepositoryPrefix::default();
    }
    match result {
        Ok(prefix) => RepositoryPrefix {
            prefix: (!prefix.is_empty()).then_some(prefix),
            warning: None,
        },
        Err(true) => RepositoryPrefix::default(),
        Err(false) => RepositoryPrefix {
            prefix: None,
            warning: Some(
                "could not read the analyzed folder's place in its Git repository (git rev-parse --show-prefix failed); locations are relative to the analyzed folder"
                    .to_string(),
            ),
        },
    }
}

/// The analyzed folder's position below its Git repository, or a safe warning when Git fails.
pub fn repository_prefix(root: &Path) -> RepositoryPrefix {
    let absolute = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let has_git = absolute.ancestors().any(|dir| dir.join(".git").exists());
    if !has_git {
        return RepositoryPrefix::default();
    }
    let result = crate::guard::git_line(root, &["rev-parse", "--show-prefix"]).map_err(|error| {
        error.chain().any(|cause| {
            cause
                .downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound)
        })
    });
    decide_repository_prefix(has_git, result)
}

/// Describe an analyze warning without putting repository-controlled text in SARIF.
pub fn notification_text(warning: &str) -> String {
    if warning.starts_with(crate::analyze::NO_SOURCE) {
        crate::analyze::NO_SOURCE.to_string()
    } else {
        "analyze reported an input warning; see stderr for details".to_string()
    }
}

fn risk_id(risk: Risk) -> String {
    serde_json::to_value(risk)
        .expect("Risk serializes to its stable name")
        .as_str()
        .expect("Risk serializes as a string")
        .to_string()
}

fn severity(severity: Severity) -> &'static str {
    match severity {
        Severity::Low => "low",
        Severity::Medium => "medium",
        Severity::High => "high",
    }
}

fn parse_sample(sample: &str) -> Option<(&str, usize)> {
    let (path, line) = sample.rsplit_once(':')?;
    let line = line.parse().ok()?;
    (!path.is_empty() && line > 0).then_some((path, line))
}

fn uri(path: &str, prefix: Option<&str>) -> String {
    const URI_SEGMENT: &AsciiSet = &CONTROLS
        .add(b' ')
        .add(b'!')
        .add(b'"')
        .add(b'#')
        .add(b'$')
        .add(b'%')
        .add(b'&')
        .add(b'\'')
        .add(b'(')
        .add(b')')
        .add(b'*')
        .add(b'+')
        .add(b',')
        .add(b':')
        .add(b';')
        .add(b'<')
        .add(b'=')
        .add(b'>')
        .add(b'?')
        .add(b'@')
        .add(b'[')
        .add(b'\\')
        .add(b']')
        .add(b'^')
        .add(b'`')
        .add(b'{')
        .add(b'|')
        .add(b'}');
    let joined = match prefix {
        Some(prefix) => format!("{prefix}{path}"),
        None => path.to_string(),
    };
    joined
        .split('/')
        .map(|segment| utf8_percent_encode(segment, URI_SEGMENT).to_string())
        .collect::<Vec<_>>()
        .join("/")
}

/// Convert an analyze report to SARIF 2.1.0. `prefix` is repository-relative and never absolute.
pub fn from_report(report: &Report, prefix: Option<&str>, warnings: &[String]) -> Value {
    let present: BTreeMap<String, Risk> = report
        .units
        .iter()
        .flat_map(|unit| {
            unit.risks
                .iter()
                .map(|risk| (risk_id(risk.risk), risk.risk))
        })
        .collect();
    let indexes: BTreeMap<Risk, usize> = present
        .values()
        .copied()
        .enumerate()
        .map(|(index, risk)| (risk, index))
        .collect();
    let rules: Vec<Value> = present
        .iter()
        .map(|(id, risk)| {
            let guidance = risk.guidance_for(report.language);
            json!({
                "id": id,
                "shortDescription": { "text": risk.title() },
                "fullDescription": { "text": guidance.as_ref() },
                "help": { "text": guidance.as_ref() },
                "defaultConfiguration": { "level": "note" },
                "properties": { "tags": ["migration"] }
            })
        })
        .collect();

    let mut results = Vec::new();
    for unit in &report.units {
        for risk in &unit.risks {
            let rule_id = risk_id(risk.risk);
            let rule_index = indexes[&risk.risk];
            let sampled = risk
                .samples
                .iter()
                .filter_map(|sample| parse_sample(sample))
                .count();
            let mut message = format!(
                "Migration advisory for unit `{}`: {} ({} risk)",
                unit.id,
                risk.risk.title(),
                severity(risk.severity)
            );
            if risk.count > sampled {
                message.push_str(&format!(
                    ", {} occurrences with {} sampled location{}",
                    risk.count,
                    sampled,
                    if sampled == 1 { "" } else { "s" }
                ));
            }
            message.push('.');

            for sample in &risk.samples {
                let Some((path, line)) = parse_sample(sample) else {
                    continue;
                };
                results.push(json!({
                    "ruleId": rule_id,
                    "ruleIndex": rule_index,
                    "level": "note",
                    "message": { "text": message },
                    "locations": [{
                        "physicalLocation": {
                            "artifactLocation": {
                                "uri": uri(path, prefix)
                            },
                            "region": { "startLine": line }
                        }
                    }]
                }));
            }
        }
    }

    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": {
                "name": "rust-anything",
                "version": env!("CARGO_PKG_VERSION"),
                "informationUri": "https://github.com/erkamyaman/rust-anything",
                "rules": rules
            }},
            "invocations": [{
                "executionSuccessful": true,
                "toolExecutionNotifications": warnings.iter().map(|warning| json!({
                    "level": "warning",
                    "message": { "text": warning }
                })).collect::<Vec<_>>()
            }],
            "results": results
        }]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_parse_from_the_right_and_uris_escape_utf8() {
        assert_eq!(
            parse_sample("part:one/file.ts:12"),
            Some(("part:one/file.ts", 12))
        );
        assert_eq!(parse_sample("file.ts:no"), None);
        assert_eq!(parse_sample("file.ts:0"), None);
        assert_eq!(uri("a b/%#?/é.ts", None), "a%20b/%25%23%3F/%C3%A9.ts");
        assert_eq!(uri(r"a\b.ts", Some("packages/x/")), "packages/x/a%5Cb.ts");
    }

    #[test]
    fn notifications_do_not_include_repository_values() {
        let sentinel = "SECRET-looking-value-2783";
        assert_eq!(
            notification_text(&format!("unsupported engines.node value {sentinel}")),
            "analyze reported an input warning; see stderr for details"
        );
        assert!(!notification_text(sentinel).contains(sentinel));
        assert_eq!(
            notification_text(&format!(
                "{} under /private/repo",
                crate::analyze::NO_SOURCE
            )),
            crate::analyze::NO_SOURCE
        );
    }

    #[test]
    fn repository_prefix_failure_warns_only_for_a_git_work_tree() {
        assert_eq!(
            decide_repository_prefix(false, Err(false)),
            RepositoryPrefix::default()
        );
        assert_eq!(
            decide_repository_prefix(true, Err(true)),
            RepositoryPrefix::default()
        );
        assert_eq!(
            decide_repository_prefix(true, Ok(String::new())),
            RepositoryPrefix::default()
        );
        assert_eq!(
            decide_repository_prefix(true, Ok("apps/web/".into())),
            RepositoryPrefix {
                prefix: Some("apps/web/".into()),
                warning: None,
            }
        );
        assert_eq!(
            decide_repository_prefix(true, Err(false)),
            RepositoryPrefix {
                prefix: None,
                warning: Some(
                    "could not read the analyzed folder's place in its Git repository (git rev-parse --show-prefix failed); locations are relative to the analyzed folder"
                        .to_string(),
                ),
            }
        );
    }
}
