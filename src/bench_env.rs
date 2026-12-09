//! What `bench` names about the machine it ran on, so a number taken under load or on the wrong
//! Node is not read as the port's.

use crate::doctor::Version;
use std::path::Path;

/// The one-minute load average, or `None` where the platform gives none (Windows).
pub fn load_average() -> Option<f64> {
    if let Some(text) = std::fs::read_to_string("/proc/loadavg")
        .ok()
        .filter(|t| !t.trim().is_empty())
    {
        return parse_load(&text);
    }
    let mut cmd = std::process::Command::new("sysctl");
    cmd.args(["-n", "vm.loadavg"]);
    let out = crate::process::output(&mut cmd, crate::process::QUICK).ok()?;
    out.success().then(|| parse_load(&out.stdout_text()))?
}

/// The first number of `0.52 0.58 0.59 1/467 12345` (Linux) or `{ 1.35 1.40 1.52 }` (macOS).
fn parse_load(text: &str) -> Option<f64> {
    text.split(|c: char| c.is_whitespace() || c == '{')
        .find(|t| !t.is_empty())?
        .parse()
        .ok()
}

/// A warning when the machine is as busy as it has cores: the timings then include other work.
pub fn load_warning(load: f64, cores: usize) -> Option<String> {
    (cores > 0 && load >= cores as f64).then(|| {
        format!(
            "Warning: other work was running (load {load:.2} on {cores} cores), so these timings are noisy. Run again when the machine is idle before trusting them."
        )
    })
}

/// The Node range the project asks for and where it says so: `engines.node` in `package.json`,
/// else `.nvmrc` in the repository root. `package.json` is the nearest one above the unit, as
/// for the package version.
pub fn wanted_node(root: &Path, unit: &str) -> Option<(&'static str, String)> {
    let start = root.join(unit.trim_end_matches('/'));
    let engines = start.parent().and_then(|start| {
        crate::package::package_json_field(root, start, |v| {
            v["engines"]["node"].as_str().map(str::to_string)
        })
    });
    if let Some(range) = engines {
        return Some(("engines.node", range));
    }
    let nvmrc = std::fs::read_to_string(root.join(".nvmrc")).ok()?;
    let line = nvmrc.lines().next()?.trim();
    (!line.is_empty()).then(|| (".nvmrc", line.to_string()))
}

/// The version of the `node` that `bench` runs the original with.
pub fn node_version() -> Option<Version> {
    node_version_of("node")
}

/// Asked from the scratch folder `harness::run` starts the timings in, so a shim that picks the
/// Node by working directory (Volta, asdf) answers for the Node that ran them.
fn node_version_of(program: &str) -> Option<Version> {
    let mut cmd = std::process::Command::new(program);
    cmd.arg("--version");
    let _scratch = crate::harness::scratch_cwd(&mut cmd).ok()?;
    let out = crate::process::output(&mut cmd, crate::process::QUICK).ok()?;
    if !out.success() {
        return None;
    }
    crate::doctor::parse_version(&out.stdout_text())
}

/// A partial version such as `22`, `22.1` or `22.x`: the parts given, stopping at the first `x`.
fn partial(text: &str) -> Option<Vec<u32>> {
    let text = text.trim_start_matches(['v', '=']);
    let mut parts = Vec::new();
    for p in text.split('.').take(3) {
        if matches!(p, "x" | "X" | "*" | "") {
            break;
        }
        // `1.2.3-beta` keeps its numbers; a build or pre-release tail is not compared.
        let digits: String = p.chars().take_while(char::is_ascii_digit).collect();
        if !matches!(p[digits.len()..].chars().next(), None | Some('-' | '+')) {
            return None;
        }
        parts.push(digits.parse().ok()?);
    }
    (!text.is_empty()
        && text
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || c == 'x' || c == 'X' || c == '*'))
    .then_some(parts)
}

fn tuple(parts: &[u32]) -> Version {
    let at = |i: usize| parts.get(i).copied().unwrap_or(0);
    Version(at(0), at(1), at(2))
}

/// The first version past everything `parts` covers: `22` -> 23.0.0, `22.1` -> 22.2.0. `None`
/// when that does not fit a `u32` (`4294967295`): no verdict.
fn next(parts: &[u32]) -> Option<Version> {
    Some(match parts {
        [] => Version(u32::MAX, 0, 0),
        [a] => Version(a.checked_add(1)?, 0, 0),
        [a, b] => Version(*a, b.checked_add(1)?, 0),
        [a, b, c, ..] => Version(*a, *b, c.checked_add(1)?),
    })
}

/// Whether `v` meets one comparator: `>=22`, `^20.1`, `~18.2.0`, `22.x`, `20`. `None` for one this
/// does not read.
fn comparator(v: Version, token: &str) -> Option<bool> {
    let (op, rest) = ["^", "~", ">=", "<=", ">", "<", "="]
        .iter()
        .find_map(|op| token.strip_prefix(op).map(|r| (*op, r)))
        .unwrap_or(("", token));
    let p = partial(rest)?;
    Some(match op {
        ">=" => v >= tuple(&p),
        ">" => v >= next(&p)?,
        "<" => v < tuple(&p),
        "<=" => v < next(&p)?,
        "^" if p.is_empty() => true,
        "^" => {
            // Up to the next change of the left-most non-zero part given.
            let at = p
                .iter()
                .position(|&n| n != 0)
                .unwrap_or(p.len().saturating_sub(1));
            let upper = match at {
                0 => Version(p.first().map_or(Some(0), |a| a.checked_add(1))?, 0, 0),
                1 => Version(p[0], p[1].checked_add(1)?, 0),
                _ => Version(p[0], p[1], p[2].checked_add(1)?),
            };
            v >= tuple(&p) && v < if p.len() == 1 { next(&p)? } else { upper }
        }
        "~" => {
            v >= tuple(&p)
                && v < if p.len() >= 2 {
                    Version(p[0], p[1].checked_add(1)?, 0)
                } else {
                    next(&p)?
                }
        }
        _ => v >= tuple(&p) && v < next(&p)?,
    })
}

/// Whether `v` is inside an npm-style range (`>=22`, `^20 || ^22`, `>=18 <23`), or `None` when the
/// range holds something this does not read (`lts/*`, a hyphen range): no verdict, no warning.
pub fn in_range(v: Version, range: &str) -> Option<bool> {
    let range = range.trim();
    let mut any = false;
    for alt in range.split("||") {
        // `>= 18` is one comparator written with a space.
        let mut tokens: Vec<String> = Vec::new();
        for t in alt.split_whitespace() {
            match tokens.last_mut() {
                Some(last) if ["^", "~", ">=", "<=", ">", "<", "="].contains(&last.as_str()) => {
                    *last = format!("{last}{t}");
                }
                _ => tokens.push(t.to_string()),
            }
        }
        if tokens.is_empty() {
            return None;
        }
        let mut all = true;
        for t in &tokens {
            all &= comparator(v, t)?;
        }
        any |= all;
    }
    Some(any)
}

/// A warning when the `node` that ran is outside the range the project asks for: the original's
/// time, and the crossing's cost with it, are those of a Node the project does not run on.
pub fn node_warning(running: Version, source: &str, range: &str) -> Option<String> {
    (in_range(running, range) == Some(false)).then(|| {
        format!(
            "Warning: Node {running} is outside {source} \"{range}\", so the original's time is not what the project sees. Run `bench` under a Node that fits."
        )
    })
}

/// The lines `bench` prints about where it ran: the load average and the Node version named
/// always (when known), each with a warning when it is off.
pub fn lines(
    load: Option<f64>,
    cores: usize,
    node: Option<(Version, Option<(&str, &str)>)>,
) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some((version, wanted)) = node {
        lines.push(match wanted {
            Some((source, range)) => format!("Node {version} ({source} \"{range}\")."),
            None => format!("Node {version} (the project names no version)."),
        });
        lines.extend(wanted.and_then(|(source, range)| node_warning(version, source, range)));
    }
    if let Some(load) = load {
        lines.push(if cores == 0 {
            format!("Load average {load:.2}.")
        } else {
            format!("Load average {load:.2} on {cores} cores.")
        });
        lines.extend(load_warning(load, cores));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_load_from_linux_and_macos_text() {
        assert_eq!(parse_load("0.52 0.58 0.59 1/467 12345\n"), Some(0.52));
        assert_eq!(parse_load("{ 1.35 1.40 1.52 }\n"), Some(1.35));
        assert_eq!(parse_load(""), None);
    }

    #[test]
    fn warns_when_the_load_reaches_the_core_count() {
        assert!(load_warning(4.77, 4).is_some_and(|w| w.contains("4.77 on 4 cores")));
        assert!(load_warning(4.0, 4).is_some());
        assert_eq!(load_warning(3.99, 4), None);
        assert_eq!(load_warning(5.0, 0), None);
    }

    #[test]
    fn names_the_load_even_when_it_is_fine() {
        assert_eq!(lines(Some(0.5), 8, None), ["Load average 0.50 on 8 cores."]);
        assert_eq!(lines(Some(0.5), 0, None), ["Load average 0.50."]);
        assert_eq!(lines(Some(9.0), 8, None).len(), 2);
        assert!(lines(None, 8, None).is_empty());
    }

    fn v(major: u32, minor: u32, patch: u32) -> Version {
        Version(major, minor, patch)
    }

    #[test]
    fn reads_the_ranges_package_json_writes() {
        assert_eq!(in_range(v(24, 1, 0), ">=22"), Some(true));
        assert_eq!(in_range(v(20, 11, 0), ">=22"), Some(false));
        assert_eq!(in_range(v(22, 3, 0), ">= 18 < 23"), Some(true));
        assert_eq!(in_range(v(23, 0, 0), ">=18 <23"), Some(false));
        assert_eq!(in_range(v(20, 5, 0), "^18 || ^20"), Some(true));
        assert_eq!(in_range(v(21, 0, 0), "^18 || ^20"), Some(false));
        assert_eq!(in_range(v(18, 19, 1), "^18.17.0"), Some(true));
        assert_eq!(in_range(v(18, 16, 0), "^18.17.0"), Some(false));
        assert_eq!(in_range(v(0, 2, 9), "^0.2.3"), Some(true));
        assert_eq!(in_range(v(0, 3, 0), "^0.2.3"), Some(false));
        assert_eq!(in_range(v(18, 2, 9), "~18.2"), Some(true));
        assert_eq!(in_range(v(18, 3, 0), "~18.2"), Some(false));
        assert_eq!(in_range(v(22, 9, 0), "22"), Some(true));
        assert_eq!(in_range(v(20, 9, 0), "22.x"), Some(false));
        assert_eq!(in_range(v(22, 0, 1), ">22.0.0"), Some(true));
        assert_eq!(in_range(v(22, 0, 0), ">22.0.0"), Some(false));
        assert_eq!(in_range(v(1, 0, 0), "*"), Some(true));
        assert_eq!(in_range(v(1, 0, 0), "^*"), Some(true));
        assert_eq!(in_range(v(22, 0, 0), "lts/*"), None);
        assert_eq!(in_range(v(22, 0, 0), ""), None);
        // A pre-release or build tail is not compared; anything else after the digits is unread.
        assert_eq!(in_range(v(22, 0, 0), "22.1.0-beta.1"), Some(false));
        assert_eq!(in_range(v(20, 0, 0), "22/not-a-range"), None);
        assert_eq!(in_range(v(20, 0, 0), ">=22abc"), None);
    }

    #[test]
    fn gives_no_verdict_for_a_bound_past_u32() {
        let max = u32::MAX;
        for range in [
            format!("<={max}"),
            format!(">{max}"),
            format!("^{max}"),
            format!("^0.{max}"),
            format!("^0.0.{max}"),
            format!("~{max}.{max}"),
            format!("{max}.x"),
            max.to_string(),
        ] {
            assert_eq!(in_range(v(max, max, max), &range), None, "{range}");
        }
        assert_eq!(in_range(v(20, 0, 0), "<=22"), Some(true));
        assert_eq!(in_range(v(23, 0, 0), "^22"), Some(false));
    }

    #[cfg(unix)]
    #[test]
    fn asks_the_node_from_the_scratch_folder_the_timings_run_in() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("ra-bench-node-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let shim = dir.join("node");
        // Like Volta: the answer depends on the working directory (here, on a file in it).
        std::fs::write(
            &shim,
            "#!/bin/sh\nif [ -f Cargo.toml ]; then echo v9.9.9; else echo v22.1.0; fi\n",
        )
        .unwrap();
        std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(node_version_of(shim.to_str().unwrap()), Some(v(22, 1, 0)));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn warns_for_a_node_outside_the_project_range_only() {
        let w = node_warning(v(20, 11, 0), "engines.node", ">=22").unwrap();
        assert!(
            w.contains("Node 20.11.0") && w.contains("engines.node \">=22\""),
            "{w}"
        );
        assert_eq!(node_warning(v(24, 0, 0), "engines.node", ">=22"), None);
        assert_eq!(node_warning(v(20, 0, 0), ".nvmrc", "lts/*"), None);
    }

    #[test]
    fn names_the_node_with_and_without_a_range() {
        let out = lines(None, 4, Some((v(24, 1, 0), Some((".nvmrc", "v22")))));
        assert_eq!(out.len(), 2);
        assert!(out[0].contains("Node 24.1.0 (.nvmrc \"v22\")") && out[1].contains("outside"));
        assert_eq!(
            lines(None, 4, Some((v(24, 1, 0), None))),
            ["Node 24.1.0 (the project names no version)."]
        );
    }

    #[test]
    fn reads_engines_from_the_nearest_package_json_before_nvmrc() {
        let dir = std::env::temp_dir().join(format!("ra-bench-env-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("packages/app/src")).unwrap();
        assert_eq!(wanted_node(&dir, "packages/app/src/a.ts"), None);
        std::fs::write(dir.join(".nvmrc"), "v22.1.0\n").unwrap();
        assert_eq!(
            wanted_node(&dir, "packages/app/src/a.ts"),
            Some((".nvmrc", "v22.1.0".into()))
        );
        std::fs::write(dir.join("package.json"), r#"{"engines":{"node":">=20"}}"#).unwrap();
        assert_eq!(
            wanted_node(&dir, "packages/app/src/a.ts"),
            Some(("engines.node", ">=20".into()))
        );
        // The package's own range wins over the repository's, and a BOM does not hide it.
        std::fs::write(
            dir.join("packages/app/package.json"),
            "\u{feff}{\"engines\":{\"node\":\"^22\"}}",
        )
        .unwrap();
        assert_eq!(
            wanted_node(&dir, "packages/app/src/a.ts"),
            Some(("engines.node", "^22".into()))
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
