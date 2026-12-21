//! The exports and the error paths, bound to the cases of the unit crates.
//!
//! The link goes through the crate's manifest, not through the `module` field of a case (which
//! the recording does not keep): a crate names the export `name` of the file `file`, and its
//! cases `{"fn": "name"}` call it. `bridge` refuses a name defined twice in a unit, so within a
//! crate a name designates a single file.
//!
//! An error path is bound only by `error-message`: the statement must have the form "an error
//! built with a simple literal as its only argument" (`throw new T('msg')`, `throw T('msg')`,
//! `raise T("msg")`), and the recorded failure must carry exactly that message (equality, never
//! inclusion), with the same type when the case notes it (`{"name","message"}` or
//! `"Type: message"`). A template literal is read as its fixed text: the failure must start with
//! the first part, end with the last and hold the others in order, and any other error path of the
//! registry that could have written the same failure keeps it from linking. A computed message, an
//! escape, a second argument or a truncated statement cannot be read: the path stays without a
//! case. There is no "the owner's
//! only path" rule: a path without a readable message is never bound alone.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use regex::Regex;
use serde_json::{Value, json};

use crate::bridge::Manifest;
use crate::lang::Lang;
use crate::obligations::{Family, Ledger, Obligation, export_id};
use crate::ts::exports::{ExportedClass, ExportedFn};

use super::sources::{UnitCase, UnitCrate};
use super::{Verdict, cite, file_of};

/// Maximum length, in characters, of the statement quoted in a candidate.
const CANDIDATE_STATEMENT: usize = 80;

/// Fewest characters other than spaces in a template's longest fixed part: `${a}: ${b}` would
/// match any message that holds a colon. A template links only when its first or last part has
/// as many: `${name} is not ${kind}` fits Node's own `cb is not a function`.
const TEMPLATE_FIXED: usize = 3;

/// The characters of a fixed part other than spaces.
fn fixed_chars(part: &str) -> usize {
    part.chars().filter(|c| !c.is_whitespace()).count()
}

/// What is read from a statement that throws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Thrown {
    /// An error of this type, built with this literal as its only argument.
    Simple { ty: String, message: String },
    /// An error of this type, built with a template literal as its only argument: the fixed text
    /// before, between and after its `${}`, one part for a template without `${}`.
    Template { ty: String, parts: Vec<String> },
    /// A form the rule does not read, with the reason.
    Unreadable(&'static str),
}

/// The messages a template can write: its first part starts the message, its last ends it and the
/// others come in order between, each `${}` standing for any text. The ledger keeps a statement
/// with each run of whitespace made one space, so a space of a part stands for one whitespace
/// character or more: a line break of the source, or two spaces around an empty `${}`. `None` only
/// past the regex size limit.
fn pattern(parts: &[String]) -> Option<Regex> {
    let part = |p: &String| {
        p.split(' ')
            .map(regex::escape)
            .collect::<Vec<_>>()
            .join(r"\s+")
    };
    let body = parts.iter().map(part).collect::<Vec<_>>().join("(?s:.*)");
    Regex::new(&format!("^(?:{body})$")).ok()
}

/// Reads `throw new T('msg')`, `throw T('msg')`, `raise T("msg")` or a template literal in their
/// place, a final `;` allowed. Everything else is unreadable: an escape, an f-string, an unclosed quote, a
/// concatenation, another argument (Python would make `str(e)` of a tuple), a `from`.
pub(super) fn thrown(statement: &str) -> Thrown {
    let s = statement.trim();
    let Some(rest) = s.strip_prefix("throw").or_else(|| s.strip_prefix("raise")) else {
        return Thrown::Unreadable("not a throw or raise statement");
    };
    if !rest.starts_with(char::is_whitespace) {
        return Thrown::Unreadable("not a throw or raise statement");
    }
    let rest = rest.trim_start();
    let rest = rest
        .strip_prefix("new")
        .filter(|r| r.starts_with(char::is_whitespace))
        .map_or(rest, str::trim_start);
    let end = rest
        .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '.' | '$')))
        .unwrap_or(rest.len());
    let ty = &rest[..end];
    let Some(args) = rest[end..].trim_start().strip_prefix('(') else {
        return Thrown::Unreadable("not an error built with a message literal");
    };
    if ty.is_empty() {
        return Thrown::Unreadable("not an error built with a message literal");
    }
    let args = args.trim_start();
    let quote = match args.chars().next() {
        Some(q @ ('\'' | '"')) => q,
        Some('`') => return template(ty, &args[1..]),
        _ => return Thrown::Unreadable("a message that is not a plain string literal"),
    };
    if args.starts_with(&quote.to_string().repeat(3)) {
        return Thrown::Unreadable("a triple-quoted string");
    }
    let body = &args[1..];
    let Some(close) = body.find(quote) else {
        return Thrown::Unreadable("an unterminated string");
    };
    let message = &body[..close];
    if message.contains('\\') {
        return Thrown::Unreadable("a string with an escape");
    }
    if message.is_empty() {
        return Thrown::Unreadable("an empty message");
    }
    if !closes_call(&body[close + 1..]) {
        return Thrown::Unreadable("more than a single message literal in the call");
    }
    Thrown::Simple {
        ty: ty.to_string(),
        message: message.to_string(),
    }
}

/// Is `tail`, what follows the message, only the call's `)` and a final `;`?
fn closes_call(tail: &str) -> bool {
    let tail = tail.trim();
    tail.strip_suffix(';').map_or(tail, str::trim_end) == ")"
}

/// Reads the template literal whose text starts `body`, after its opening backtick. An expression
/// in `${}` may hold braces and plain strings; an escape or a nested template is not read.
fn template(ty: &str, body: &str) -> Thrown {
    let b = body.as_bytes();
    let (mut parts, mut start, mut i) = (Vec::new(), 0, 0);
    let close = loop {
        match b.get(i) {
            None => return Thrown::Unreadable("an unterminated template literal"),
            Some(b'\\') => return Thrown::Unreadable("a template literal with an escape"),
            Some(b'`') => break i,
            Some(b'$') if b.get(i + 1) == Some(&b'{') => {
                parts.push(body[start..i].to_string());
                let Some(end) = hole_end(b, i + 1) else {
                    return Thrown::Unreadable("a template literal with an expression not read");
                };
                (start, i) = (end + 1, end + 1);
                continue;
            }
            Some(_) => {}
        }
        i += 1;
    };
    parts.push(body[start..close].to_string());
    if !closes_call(&body[close + 1..]) {
        return Thrown::Unreadable("more than a single message literal in the call");
    }
    if parts.len() == 1 && parts[0].is_empty() {
        return Thrown::Unreadable("an empty message");
    }
    Thrown::Template {
        ty: ty.to_string(),
        parts,
    }
}

/// The index of the `}` that closes the `${` whose `{` is at `open`, skipping the braces and the
/// plain strings of the expression. `None` for a backtick, an escape, a `/` (a comment or a regex
/// may hold a brace) or no end.
fn hole_end(b: &[u8], open: usize) -> Option<usize> {
    let (mut depth, mut i) = (0usize, open);
    loop {
        match *b.get(i)? {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            q @ (b'\'' | b'"') => {
                i += 1 + b[i + 1..].iter().position(|&c| c == q || c == b'\\')?;
                if b[i] != q {
                    return None;
                }
            }
            b'`' | b'\\' | b'/' => return None,
            _ => {}
        }
        i += 1;
    }
}

/// The last component of a type (`errors.Bad` gives `Bad`): the name the cases record.
fn simple_name(ty: &str) -> &str {
    ty.rsplit('.').next().unwrap_or(ty)
}

/// An error of the original: the reference of the case that saw it, its type when the case notes
/// it, and its message.
struct Failure {
    reference: String,
    ty: Option<String>,
    message: String,
}

/// The failures that the cases of an owner recorded.
#[derive(Default)]
struct Seen {
    failures: Vec<Failure>,
    /// The cases that failed without the message being readable (a panic, an unknown shape).
    opaque: BTreeSet<String>,
}

/// What a case, or the result of a call, recorded.
enum Outcome {
    Passed,
    Failed {
        ty: Option<String>,
        message: String,
    },
    /// It failed, but the text cannot be read.
    Opaque,
}

/// The recorded outcome. In Python, `error` is `"Type: message"`; in TypeScript, the message
/// alone or `{"name","message"}`; elsewhere, the message and `error_type`.
fn outcome(value: &Value, python: bool) -> Outcome {
    if value.get("panic").is_some() {
        return Outcome::Opaque;
    }
    let Some(error) = value.get("error") else {
        return Outcome::Passed;
    };
    match error {
        Value::String(text) if python => match text.split_once(": ") {
            Some((ty, message)) if !ty.is_empty() && !ty.contains(char::is_whitespace) => {
                Outcome::Failed {
                    ty: Some(ty.to_string()),
                    message: message.to_string(),
                }
            }
            _ => Outcome::Opaque,
        },
        Value::String(text) => Outcome::Failed {
            ty: value
                .get("error_type")
                .and_then(Value::as_str)
                .map(str::to_string),
            message: text.clone(),
        },
        Value::Object(map) => match map.get("message").and_then(Value::as_str) {
            Some(message) => Outcome::Failed {
                ty: ["name", "type"]
                    .iter()
                    .find_map(|k| map.get(*k).and_then(Value::as_str))
                    .map(str::to_string),
                message: message.to_string(),
            },
            None => Outcome::Opaque,
        },
        _ => Outcome::Opaque,
    }
}

struct Sibling {
    id: String,
    thrown: Thrown,
    /// The messages its literal or template can write, read loosely: a rival competes broadly.
    writes: Option<Regex>,
    statement: String,
}

pub(super) struct Index<'a> {
    crates: &'a [UnitCrate],
    /// The error paths of the registry by (file, owner).
    siblings: BTreeMap<(String, String), Vec<Sibling>>,
    /// Python cases record the error in the form `Type: message`.
    python: bool,
    locals: RefCell<BTreeMap<String, Vec<(String, String)>>>,
}

impl<'a> Index<'a> {
    pub fn new(crates: &'a [UnitCrate], ledger: &Ledger) -> Self {
        let errors = ledger
            .obligations
            .iter()
            .filter(|o| o.family == Family::ErrorPath);
        Self::of(crates, ledger.language, errors)
    }

    fn of<'o>(
        crates: &'a [UnitCrate],
        lang: Lang,
        errors: impl IntoIterator<Item = &'o Obligation>,
    ) -> Self {
        let mut siblings: BTreeMap<(String, String), Vec<Sibling>> = BTreeMap::new();
        for o in errors {
            let statement = o.detail.clone().unwrap_or_default();
            let thrown = thrown(&statement);
            let writes = match &thrown {
                Thrown::Simple { message, .. } => pattern(std::slice::from_ref(message)),
                Thrown::Template { parts, .. } => pattern(parts),
                Thrown::Unreadable(_) => None,
            };
            siblings
                .entry((file_of(o), o.name.clone()))
                .or_default()
                .push(Sibling {
                    id: o.id.clone(),
                    thrown,
                    writes,
                    statement,
                });
        }
        Self {
            crates,
            siblings,
            python: lang == Lang::Python,
            locals: RefCell::default(),
        }
    }

    /// The crates whose unit covers the file.
    fn covering<'s>(
        &'s self,
        file: &'s str,
        unit: Option<&'s str>,
    ) -> impl Iterator<Item = &'a UnitCrate> + 's {
        self.crates
            .iter()
            .filter(move |c| covers(&c.manifest.unit, file, unit))
    }

    pub fn export(&self, o: &Obligation) -> Verdict {
        let file = file_of(o);
        let (head, member) = match o.name.split_once('.') {
            Some((class, method)) => (class, Some(method)),
            None => (o.name.as_str(), None),
        };
        let covering: Vec<&UnitCrate> = self.covering(&file, o.unit.as_deref()).collect();
        let candidate_of = |params: Option<&ExportedFn>| fn_candidate(&o.name, params);

        for c in &covering {
            for j in &c.manifest.js_only {
                if same_file(&j.file, &file)
                    && (j.name == o.name || (member.is_some() && j.name == head))
                {
                    return Verdict::uncovered(
                        format!("kept in the original, not bridged: {}", j.reason),
                        Some(candidate_of(None)),
                    );
                }
            }
        }

        // A function exported under this exact name.
        let mut bridged: Vec<(&UnitCrate, &ExportedFn)> = Vec::new();
        for c in &covering {
            for f in &c.manifest.exports {
                if same_file(&f.file, &file) && f.name == o.name {
                    bridged.push((c, f));
                }
            }
        }
        if let Some(&(_, first)) = bridged.first() {
            let mut cases = BTreeSet::new();
            for (c, _) in &bridged {
                for line in fn_case_lines(&c.cases, &o.name) {
                    cases.insert(c.reference(line));
                }
            }
            return if cases.is_empty() {
                Verdict::uncovered(
                    format!(
                        "bridged in {}, but no recorded case calls `{}`",
                        folders(&bridged),
                        o.name
                    ),
                    Some(candidate_of(Some(first))),
                )
            } else {
                Verdict::matched("unit-fn", cases)
            };
        }

        let Some(method) = member else {
            return self.class(o, &covering, &file);
        };
        if method == "constructor" {
            return Verdict::uncovered(
                "a constructor is not linked automatically: bind a case",
                Some(class_candidate(head, "<method>")),
            );
        }
        let classes = classes_of(&covering, &file, head);
        let Some((_, class)) = classes.first() else {
            return self.nowhere(o);
        };
        let Some(entry) = class
            .methods
            .iter()
            .find(|m| m.name == method || m.name == o.name)
        else {
            return Verdict::uncovered(
                "not a method the bridge lists (a getter, a setter, a field or an accessor): \
                 bind a case",
                Some(class_candidate(head, method)),
            );
        };
        let entry_name = entry.name.as_str();
        let mut cases = BTreeSet::new();
        let mut unaligned = BTreeSet::new();
        for (c, _) in &classes {
            let (lined_up, off) = method_case_lines(&c.cases, head, method, entry_name);
            cases.extend(lined_up.into_iter().map(|line| c.reference(line)));
            unaligned.extend(off.into_iter().map(|line| c.reference(line)));
        }
        if !cases.is_empty() {
            return Verdict::matched("unit-method", cases);
        }
        let note = if unaligned.is_empty() {
            format!("no recorded case calls `{}`", o.name)
        } else {
            format!(
                "{} call it, but their recorded results do not line up with the calls (the \
                 constructor failed?)",
                cite(&unaligned)
            )
        };
        Verdict::uncovered(note, Some(class_candidate(head, method)))
    }

    /// A name without a dot that is not a function: a class.
    fn class(&self, o: &Obligation, covering: &[&UnitCrate], file: &str) -> Verdict {
        let classes = classes_of(covering, file, &o.name);
        if classes.is_empty() {
            return self.nowhere(o);
        }
        let mut cases = BTreeSet::new();
        for (c, _) in &classes {
            for line in class_case_lines(&c.cases, &o.name) {
                cases.insert(c.reference(line));
            }
        }
        if cases.is_empty() {
            Verdict::uncovered(
                format!("no recorded case constructs `{}`", o.name),
                Some(class_candidate(&o.name, "<method>")),
            )
        } else {
            Verdict::matched("unit-class", cases)
        }
    }

    /// The export belongs to no crate.
    fn nowhere(&self, o: &Obligation) -> Verdict {
        let note = if self.crates.is_empty() {
            "no unit crate under rust/ lists it: bridge the unit and record its cases".to_string()
        } else {
            "not an export of any bridged unit: bridge it, or bind a case".to_string()
        };
        Verdict::uncovered(note, Some(fn_candidate(&o.name, None)))
    }

    pub fn error(&self, o: &Obligation) -> Verdict {
        let file = file_of(o);
        let owner = o.name.as_str();
        let statement = o.detail.as_deref().unwrap_or_default();
        let covering: Vec<&UnitCrate> = self.covering(&file, o.unit.as_deref()).collect();
        let names = self.called_as(&covering, &file, owner);
        let called = names.first().map_or(owner, String::as_str);
        let candidate = (owner != "(module)").then(|| error_candidate(called, statement));
        let uncovered = |note: String| Verdict::uncovered(note, candidate.clone());
        if owner == "(module)" {
            return uncovered(
                "raised at module level, outside any function: bind a case".to_string(),
            );
        }
        let (ty, fixed, template) = match thrown(statement) {
            Thrown::Simple { ty, message } => (ty, vec![message], None),
            Thrown::Template { ty, parts } => match pattern(&parts) {
                Some(re) => (ty, parts, Some(re)),
                None => {
                    return uncovered(
                        "the message is a template too long to read: bind a case".to_string(),
                    );
                }
            },
            Thrown::Unreadable(why) => {
                return uncovered(format!("the message is {why}: bind a case"));
            }
        };
        let want = simple_name(&ty);
        let anchored = [fixed.first(), fixed.last()]
            .into_iter()
            .flatten()
            .any(|p| fixed_chars(p) >= TEMPLATE_FIXED);
        let holes = fixed.len() > 1;
        // A thin template still competes as a rival (it can write nearly anything); it only
        // cannot link itself.
        if holes && fixed.iter().map(|p| fixed_chars(p)).max().unwrap_or(0) < TEMPLATE_FIXED {
            return uncovered(
                "the message is a template with too little fixed text: bind a case".to_string(),
            );
        }
        if holes && !anchored {
            return uncovered(
                "the message is a template that neither starts nor ends with fixed text: bind a \
                 case"
                    .to_string(),
            );
        }
        // A template with `${}` matches many messages, and the failure may come from a callee:
        // every error path of the registry competes for it. Without `${}` it is a literal.
        let rivals: Vec<&Sibling> = if holes {
            self.siblings.values().flatten().collect()
        } else {
            self.siblings
                .get(&(file.clone(), owner.to_string()))
                .into_iter()
                .flatten()
                .collect()
        };
        let seen = match self.failures(o, &file, owner) {
            Ok(f) => f,
            Err(note) => return uncovered(note),
        };
        let mut cases = BTreeSet::new();
        let mut ambiguous = BTreeSet::new();
        for failure in &seen.failures {
            let fits = template.as_ref().map_or(failure.message == fixed[0], |re| {
                re.is_match(&failure.message)
            });
            if !fits || failure.ty.as_deref().is_some_and(|t| t != want) {
                continue;
            }
            let rival = rivals
                .iter()
                .any(|s| s.id != o.id && competes(s, failure, &fixed, want));
            if rival {
                ambiguous.insert(failure.reference.clone());
            } else {
                cases.insert(failure.reference.clone());
            }
        }
        if !cases.is_empty() {
            return Verdict::matched("error-message", cases);
        }
        let note = if !ambiguous.is_empty() && holes {
            format!(
                "{} fail with a message another error path could also write (same type, or a \
                 type the case does not record): bind a case",
                cite(&ambiguous)
            )
        } else if !ambiguous.is_empty() {
            format!(
                "{} fail with the same message as another error path of `{owner}` (same type, or \
                 a type the case does not record): bind a case",
                cite(&ambiguous)
            )
        } else if seen.failures.is_empty() && seen.opaque.is_empty() {
            format!("no recorded case of `{owner}` fails")
        } else if seen.failures.is_empty() {
            format!(
                "the failures recorded for `{owner}` have a text the rule cannot read ({}): bind \
                 a case",
                cite(&seen.opaque)
            )
        } else if template.is_some() {
            format!(
                "no recorded failure of `{owner}` matches this template (`{}`) and this type \
                 (`{want}`)",
                fixed.join("${…}")
            )
        } else {
            format!(
                "no recorded failure of `{owner}` has exactly this message (`{}`) and this type \
                 (`{want}`)",
                fixed[0]
            )
        };
        uncovered(note)
    }

    /// The names the bridge exports the function `owner` of `file` by.
    fn called_as(&self, covering: &[&UnitCrate], file: &str, owner: &str) -> Vec<String> {
        let exports = || {
            covering
                .iter()
                .flat_map(|c| c.manifest.exports.iter().map(move |f| (*c, f)))
                .filter(|(_, f)| same_file(&f.file, file))
        };
        if exports().any(|(_, f)| f.name == owner) {
            return vec![owner.to_string()];
        }
        let Some((c, _)) = exports()
            .next()
            .filter(|(c, _)| c.manifest.language == Lang::Ts)
        else {
            return Vec::new();
        };
        self.public_names(c, file, owner)
            .into_iter()
            .filter(|name| exports().any(|(_, f)| f.name == *name))
            .collect()
    }

    fn public_names(&self, c: &UnitCrate, file: &str, local: &str) -> Vec<String> {
        let mut locals = self.locals.borrow_mut();
        let bound = locals.entry(file.to_string()).or_insert_with(|| {
            crate::recording::original_text(&c.manifest.root.join(file))
                .map(|text| crate::ts::exports::export_locals(file, &text))
                .unwrap_or_default()
        });
        bound
            .iter()
            .filter(|(_, from)| from == local)
            .map(|(name, _)| name.clone())
            .collect()
    }

    fn class_name(&self, covering: &[&UnitCrate], file: &str, local: &str) -> String {
        let bridged = |name: &str| !classes_of(covering, file, name).is_empty();
        if bridged(local) {
            return local.to_string();
        }
        covering
            .iter()
            .filter(|c| c.manifest.language == Lang::Ts)
            .flat_map(|c| self.public_names(c, file, local))
            .find(|name| bridged(name))
            .unwrap_or_else(|| local.to_string())
    }

    /// The recorded failures of the owner, or why they cannot be read.
    fn failures(&self, o: &Obligation, file: &str, owner: &str) -> Result<Seen, String> {
        let covering: Vec<&UnitCrate> = self.covering(file, o.unit.as_deref()).collect();
        let mut out = Seen::default();
        if let Some((class, method)) = owner.split_once('.') {
            let class = &*self.class_name(&covering, file, class);
            let classes = classes_of(&covering, file, class);
            let listed = classes.iter().any(|(_, k)| {
                k.methods
                    .iter()
                    .any(|m| m.name == method || m.name == owner)
            });
            if !listed {
                return Err(format!(
                    "`{owner}` is not a method of a class bridged from this file: bind a case"
                ));
            }
            for (c, _) in &classes {
                for case in &c.cases {
                    let at = (*c, case.line, &case.value);
                    class_failures(at, (class, method, owner), self.python, &mut out);
                }
            }
            return Ok(out);
        }
        let names = self.called_as(&covering, file, owner);
        if names.is_empty() {
            return Err(format!(
                "`{owner}` is not an exported function of a bridged unit: bind a case"
            ));
        }
        for c in &covering {
            for case in &c.cases {
                if names.iter().any(|name| is_call(&case.value, "fn", name)) {
                    record(&mut out, c.reference(case.line), &case.value, self.python);
                }
            }
        }
        Ok(out)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    Reached,
    Missed(String),
    Unknown(String),
}

pub(crate) fn reach(
    manifest: &Manifest,
    cases: Vec<UnitCase>,
    errors: Vec<Obligation>,
) -> Vec<(Obligation, Reach)> {
    let crates = [UnitCrate {
        folder: manifest.crate_name.clone(),
        manifest: manifest.clone(),
        cases,
    }];
    let index = Index::of(&crates, manifest.language, &errors);
    let found: Vec<Reach> = errors.iter().map(|o| index.reach(o)).collect();
    errors.into_iter().zip(found).collect()
}

impl Index<'_> {
    fn reach(&self, o: &Obligation) -> Reach {
        let verdict = self.error(o);
        if verdict.is_matched() {
            return Reach::Reached;
        }
        let note = verdict.note.unwrap_or_default();
        let (file, statement) = (file_of(o), o.detail.as_deref().unwrap_or_default());
        let Thrown::Simple { ty, message } = thrown(statement) else {
            return Reach::Unknown(note);
        };
        let constructed = self.constructed(&file, &o.name);
        let ctor = constructed.is_some();
        let Some(seen) = constructed.or_else(|| self.failures(o, &file, &o.name).ok()) else {
            return Reach::Unknown(note);
        };
        let quote = if message.contains('\'') { '"' } else { '\'' };
        let (ty, quoted) = (simple_name(&ty), format!("{quote}{message}{quote}"));
        let key =
            |f: &Failure| ty == "KeyError" && f.message == quoted && f.ty.as_deref() == Some(ty);
        let own = self
            .siblings
            .get(&(file, o.name.clone()))
            .map_or(&[][..], Vec::as_slice);
        let is_this = |f: &Failure| {
            let typed = f.ty.as_deref();
            (key(f) || (ctor && f.message == message && typed.is_none_or(|t| t == ty)))
                && !own
                    .iter()
                    .any(|s| s.id != o.id && competes(s, f, std::slice::from_ref(&message), ty))
        };
        if seen.failures.iter().any(is_this) {
            return Reach::Reached;
        }
        let explained = |f: &Failure| {
            own.iter().any(|s| {
                matches!(&s.thrown, Thrown::Simple { message, .. } if s.id != o.id && *message == f.message)
            })
        };
        let may_be_this = seen.failures.iter().any(|f| {
            f.message == message || key(f) || (!BUILT_IN_ERRORS.contains(&ty) && !explained(f))
        });
        if may_be_this || !seen.opaque.is_empty() {
            return Reach::Unknown(note);
        }
        Reach::Missed(match o.name.split_once('.') {
            Some((class, _)) if ctor => {
                let hint = format!("<input that reaches: {statement}>");
                json!({ "class": class, "ctor": [hint], "calls": [] }).to_string()
            }
            _ => verdict.candidate.unwrap_or_default(),
        })
    }

    fn constructed(&self, file: &str, owner: &str) -> Option<Seen> {
        let (class, method) = owner.split_once('.')?;
        if !matches!(method, "constructor" | "__init__") {
            return None;
        }
        let crates: Vec<&UnitCrate> = self.crates.iter().collect();
        let mut seen = Seen::default();
        for (c, _) in classes_of(&crates, file, class) {
            for case in c.cases.iter().filter(|k| is_call(&k.value, "class", class)) {
                let first = &case.value["results"][0];
                record(&mut seen, c.reference(case.line), first, self.python);
            }
        }
        (!classes_of(&crates, file, class).is_empty()).then_some(seen)
    }
}

const BUILT_IN_ERRORS: [&str; 18] = [
    "Error",
    "TypeError",
    "RangeError",
    "SyntaxError",
    "ReferenceError",
    "URIError",
    "EvalError",
    "Exception",
    "ValueError",
    "KeyError",
    "IndexError",
    "RuntimeError",
    "ArithmeticError",
    "ZeroDivisionError",
    "OverflowError",
    "NotImplementedError",
    "AssertionError",
    "LookupError",
];

/// Notes the failure of a case or a call in `seen`, if there is one.
fn record(seen: &mut Seen, reference: String, value: &Value, python: bool) {
    match outcome(value, python) {
        Outcome::Passed => {}
        Outcome::Failed { ty, message } => seen.failures.push(Failure {
            reference,
            ty,
            message,
        }),
        Outcome::Opaque => {
            seen.opaque.insert(reference);
        }
    }
}

/// Could another path have produced this failure? `fixed` is the text this statement writes: its
/// literal, or the fixed parts of its template.
fn competes(rival: &Sibling, failure: &Failure, fixed: &[String], want: &str) -> bool {
    let typed = |ty: &str| failure.ty.is_none() || simple_name(ty) == want;
    let writes = rival
        .writes
        .as_ref()
        .is_none_or(|re| re.is_match(&failure.message));
    match &rival.thrown {
        Thrown::Simple { ty, message } => {
            (writes || fixed == std::slice::from_ref(message)) && typed(ty)
        }
        Thrown::Template { ty, .. } => writes && typed(ty),
        // A message that is not read could be any message: it competes when its written text
        // contains what this statement writes.
        Thrown::Unreadable(_) => fixed.iter().all(|p| rival.statement.contains(p.as_str())),
    }
}

/// The failures of the method `method` of `class` in a class case: `at` is the crate, the line
/// and the case; `names` is the class, the method and its full name.
fn class_failures(
    at: (&UnitCrate, usize, &Value),
    names: (&str, &str, &str),
    python: bool,
    out: &mut Seen,
) {
    let (c, line, value) = at;
    let (class, method, full) = names;
    if !is_call(value, "class", class) || !aligned(value) {
        return;
    }
    let (Some(calls), Some(results)) = (value["calls"].as_array(), value["results"].as_array())
    else {
        return;
    };
    for (k, result) in results.iter().enumerate().skip(1) {
        let named = calls
            .get(k - 1)
            .and_then(|call| call["method"].as_str())
            .is_some_and(|m| m == method || m == full);
        if named {
            record(out, c.reference(line), result, python);
        }
    }
}

/// The lines of the cases that call the function `name`: the `unit-fn` rule, without a registry,
/// so that `gate` and the evidence decide "has a case" with the same code.
pub(crate) fn fn_case_lines(cases: &[UnitCase], name: &str) -> Vec<usize> {
    cases
        .iter()
        .filter(|c| is_call(&c.value, "fn", name))
        .map(|c| c.line)
        .collect()
}

/// The lines of the cases that construct the class `name`: the `unit-class` rule.
pub(crate) fn class_case_lines(cases: &[UnitCase], name: &str) -> Vec<usize> {
    cases
        .iter()
        .filter(|c| is_call(&c.value, "class", name))
        .map(|c| c.line)
        .collect()
}

/// The lines of the cases of `class` that call `method` (or `entry_name`, its full name), with
/// results lined up with the calls, then those that call it without knowing which result is
/// which: the `unit-method` rule.
pub(crate) fn method_case_lines(
    cases: &[UnitCase],
    class: &str,
    method: &str,
    entry_name: &str,
) -> (Vec<usize>, Vec<usize>) {
    let mut lined_up = Vec::new();
    let mut off = Vec::new();
    for case in cases {
        if !is_call(&case.value, "class", class) || !calls(&case.value, method, entry_name) {
            continue;
        }
        if aligned(&case.value) {
            lined_up.push(case.line);
        } else {
            off.push(case.line);
        }
    }
    (lined_up, off)
}

/// An export of the manifest that no recorded case exercises.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Uncased {
    /// The id of the obligation (`export:<file>#<name>`).
    pub id: String,
    /// The name of the export, `Class.method` for a method.
    pub name: String,
}

/// The exports of the crate (functions, classes and methods the manifest lists, apart from
/// `js_only`) without a case in `cases`, judged by the same rules as the evidence.
pub(crate) fn exports_without_case(manifest: &Manifest, cases: &[UnitCase]) -> Vec<Uncased> {
    let mut out = Vec::new();
    let mut push = |file: &str, name: &str| {
        out.push(Uncased {
            id: export_id(&file.replace('\\', "/"), name),
            name: name.to_string(),
        });
    };
    for f in &manifest.exports {
        if fn_case_lines(cases, &f.name).is_empty() {
            push(&f.file, &f.name);
        }
    }
    for class in &manifest.classes {
        if class_case_lines(cases, &class.name).is_empty() {
            push(&class.file, &class.name);
        }
        for m in &class.methods {
            let method = m
                .name
                .strip_prefix(&format!("{}.", class.name))
                .unwrap_or(&m.name);
            if method_case_lines(cases, &class.name, method, &m.name)
                .0
                .is_empty()
            {
                push(&class.file, &format!("{}.{method}", class.name));
            }
        }
    }
    out
}

/// The case `key` (`fn` or `class`) names `name` and has a recorded result.
fn is_call(value: &Value, key: &str, name: &str) -> bool {
    value.get(key).and_then(Value::as_str) == Some(name)
        && crate::recording::outcome_problem(value).is_none()
}

/// The class case calls the method `method` (or `full`, its full name).
fn calls(value: &Value, method: &str, full: &str) -> bool {
    value["calls"].as_array().is_some_and(|calls| {
        calls.iter().any(|c| {
            c["method"]
                .as_str()
                .is_some_and(|m| m == method || m == full)
        })
    })
}

/// The results follow the calls: the constructor's, then one per call. Otherwise (the
/// constructor failed, the calls did not happen) it is not known which result is which.
fn aligned(value: &Value) -> bool {
    crate::recording::outcome_problem(value).is_none() && value["results"][0].get("ok").is_some()
}

/// The classes of the file that the crates list under this name.
fn classes_of<'a>(
    covering: &[&'a UnitCrate],
    file: &str,
    name: &str,
) -> Vec<(&'a UnitCrate, &'a ExportedClass)> {
    covering
        .iter()
        .flat_map(|c| {
            c.manifest
                .classes
                .iter()
                .filter(move |k| same_file(&k.file, file) && k.name == name)
                .map(move |k| (*c, k))
        })
        .collect()
}

fn folders(bridged: &[(&UnitCrate, &ExportedFn)]) -> String {
    let set: BTreeSet<&str> = bridged.iter().map(|(c, _)| c.folder.as_str()).collect();
    set.into_iter().collect::<Vec<_>>().join(", ")
}

fn same_file(manifest_file: &str, file: &str) -> bool {
    manifest_file.replace('\\', "/") == file
}

/// The manifest's unit covers the file: it is the file, a folder that contains it, or the unit
/// of the obligation.
fn covers(manifest_unit: &str, file: &str, unit: Option<&str>) -> bool {
    let m = manifest_unit.replace('\\', "/");
    if m.is_empty() {
        return false;
    }
    let dir = if m.ends_with('/') {
        m.clone()
    } else {
        format!("{m}/")
    };
    m == file || unit == Some(m.as_str()) || file.starts_with(&dir)
}

fn fn_candidate(name: &str, entry: Option<&ExportedFn>) -> String {
    let args: Vec<String> = match entry {
        Some(f) if !f.params.is_empty() => {
            f.params.iter().map(|p| format!("<{}>", p.name)).collect()
        }
        Some(_) => Vec::new(),
        None => vec!["<arg>".to_string()],
    };
    json!({ "fn": name, "args": args }).to_string()
}

fn class_candidate(class: &str, method: &str) -> String {
    json!({
        "class": class,
        "ctor": [],
        "calls": [{ "method": method, "args": ["<arg>"] }],
    })
    .to_string()
}

fn error_candidate(owner: &str, statement: &str) -> String {
    let short: String = statement.chars().take(CANDIDATE_STATEMENT).collect();
    let hint = format!("<input that reaches: {short}>");
    match owner.split_once('.') {
        Some((class, method)) => json!({
            "class": class,
            "ctor": [],
            "calls": [{ "method": method, "args": [hint] }],
        })
        .to_string(),
        None => json!({ "fn": owner, "args": [hint] }).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simple(ty: &str, message: &str) -> Thrown {
        Thrown::Simple {
            ty: ty.to_string(),
            message: message.to_string(),
        }
    }

    #[test]
    fn an_error_built_with_one_simple_literal_is_read() {
        assert_eq!(
            thrown("throw new Error('empty input')"),
            simple("Error", "empty input")
        );
        assert_eq!(
            thrown("throw new RangeError(\"not a number\");"),
            simple("RangeError", "not a number")
        );
        assert_eq!(
            thrown("throw TypeError( 'bad type' )"),
            simple("TypeError", "bad type")
        );
        assert_eq!(
            thrown("raise ValueError(\"bad value\")"),
            simple("ValueError", "bad value")
        );
        assert_eq!(
            thrown("raise errors.Bad('too bad')"),
            simple("errors.Bad", "too bad")
        );
        assert_eq!(simple_name("errors.Bad"), "Bad");
    }

    #[test]
    fn a_template_literal_is_read_as_its_fixed_parts() {
        let template = |ty: &str, parts: &[&str]| Thrown::Template {
            ty: ty.to_string(),
            parts: parts.iter().map(ToString::to_string).collect(),
        };
        assert_eq!(
            thrown("throw new Error(`Config ${file}: unknown key ${JSON.stringify(k)}. Use x.`);"),
            template("Error", &["Config ", ": unknown key ", ". Use x."])
        );
        assert_eq!(
            thrown("throw new Error(`bad ${a.map((x) => { return x }).join('}')} end`)"),
            template("Error", &["bad ", " end"])
        );
        assert_eq!(
            thrown("throw new Error(`${a}: ${b}`)"),
            template("Error", &["", ": ", ""])
        );
        assert_eq!(
            thrown("throw new Error(`no holes`)"),
            template("Error", &["no holes"])
        );
    }

    fn fits(parts: &[String], message: &str) -> bool {
        pattern(parts).is_some_and(|re| re.is_match(message))
    }

    #[test]
    fn a_template_fits_only_a_message_anchored_at_both_ends() {
        let parts = |p: &[&str]| p.iter().map(ToString::to_string).collect::<Vec<_>>();
        let t = parts(&["Config ", ": key ", "."]);
        assert!(fits(&t, "Config a/b: key \"x\"."));
        assert!(fits(&t, "Config : key ."));
        assert!(!fits(&t, "x Config a: key b."));
        assert!(!fits(&t, "Config a: key b. x"));
        assert!(!fits(&t, "Config a. : key b"));
        assert!(!fits(&parts(&["ab", "ba"]), "aba"));
        let newline = parts(&["bad ", " end"]);
        assert!(fits(&newline, "bad\n1 end"));
        assert!(fits(&newline, "bad \t 1  end"));
        assert!(!fits(&newline, "bad1 end"));
        assert!(fits(&newline, "bad  end"));
        assert!(!fits(&newline, "bad end"));
        assert!(fits(&parts(&["exact text"]), "exact\ntext"));
        assert!(!fits(&parts(&["exact"]), "exact!"));
    }

    #[test]
    fn a_form_the_rule_does_not_read_is_unreadable() {
        for s in [
            "throw e",
            "throw new Error(msg)",
            "throw new Error(`bad\\n${x}`)",
            "throw new Error(`bad ${`x`}`)",
            "throw new Error(`bad ${n /* } */} end`)",
            "throw new Error(`bad ${s.replace(/}/g, '')} end`)",
            "throw new Error(`bad ${a / b} end`)",
            "throw new Error(`bad ${x}`, { cause: e })",
            "throw new Error(`bad ${x}",
            "throw new Error(``)",
            "raise ValueError(f'bad {x}')",
            "raise ValueError(rf\"bad {x}\")",
            "raise ValueError(b'bytes')",
            "throw new Error('it\\'s bad')",
            "raise ValueError('''bad''')",
            "throw new Error('unclosed)",
            "throw new Error('')",
            "throw new Error('a' + x)",
            "throw new Error('abc', { cause: e })",
            "raise ValueError('abc', 2)",
            "raise ValueError(\"a\" \"b\")",
            "raise ValueError('abc') from err",
            "throw new Error('abc').foo",
            "raise",
            "return 1",
        ] {
            assert!(
                matches!(thrown(s), Thrown::Unreadable(_)),
                "{s} must be unreadable"
            );
        }
    }

    #[test]
    fn a_short_message_is_read_because_it_is_compared_whole() {
        assert_eq!(thrown("throw new Error('no')"), simple("Error", "no"));
    }

    #[test]
    fn a_recorded_error_has_the_shape_of_its_language() {
        let ts = json!({"fn":"f","error":"not a number"});
        assert!(matches!(
            outcome(&ts, false),
            Outcome::Failed { ty: None, message } if message == "not a number"
        ));
        let object = json!({"error":{"name":"RangeError","message":"not a number"}});
        assert!(matches!(
            outcome(&object, false),
            Outcome::Failed { ty: Some(t), message } if t == "RangeError" && message == "not a number"
        ));
        let py = json!({"error":"ValueError: bad: really"});
        assert!(matches!(
            outcome(&py, true),
            Outcome::Failed { ty: Some(t), message } if t == "ValueError" && message == "bad: really"
        ));
        // A string without `Type: ` is not readable in Python.
        assert!(matches!(
            outcome(&json!({"error":"no type here"}), true),
            Outcome::Opaque
        ));
        // Java and others note the type separately.
        let java = json!({"error":"bad","error_type":"IllegalArgumentException"});
        assert!(matches!(
            outcome(&java, false),
            Outcome::Failed { ty: Some(t), .. } if t == "IllegalArgumentException"
        ));
        assert!(matches!(
            outcome(&json!({"panic":"boom"}), false),
            Outcome::Opaque
        ));
        assert!(matches!(outcome(&json!({"ok":1}), false), Outcome::Passed));
    }

    #[test]
    fn the_unit_covers_its_file_its_folder_or_the_obligations_unit() {
        assert!(covers("src/parse.ts", "src/parse.ts", None));
        assert!(covers("src/", "src/parse.ts", None));
        assert!(covers("src", "src/parse.ts", None));
        assert!(covers("other", "src/x.ts", Some("other")));
        assert!(!covers("src/other.ts", "src/parse.ts", None));
        assert!(!covers("sr", "src/parse.ts", None));
        assert!(!covers("", "src/parse.ts", None));
    }

    #[test]
    fn class_evidence_needs_real_results_and_a_constructor_that_reached_the_calls() {
        for bad in [json!([null]), json!([{}]), json!([{"ok":true,"error":"x"}])] {
            assert!(!is_call(&json!({"class":"C","results":bad}), "class", "C"));
        }
        for results in [
            json!([{"ok":true}]),
            json!([{"error":"ctor failed"},{"ok":1}]),
            json!([{"ok":true},{}]),
            json!([{"ok":true},null]),
        ] {
            let case =
                json!({"class":"C","ctor":[],"calls":[{"method":"a","args":[]}],"results":results});
            assert!(!aligned(&case), "{case}");
            assert!(!is_call(&case, "class", "C"), "{case}");
        }
        assert!(aligned(
            &json!({"class":"C","ctor":[],"calls":[{"method":"a","args":[]}],"results":[{"ok":true},{"error":"oops"}]})
        ));
    }

    #[test]
    fn a_class_case_aligns_only_when_every_call_has_a_result() {
        let ok = json!({"class":"C","ctor":[],"calls":[{"method":"a","args":[]}],"results":[{"ok":true},{"ok":1}]});
        let ctor_failed = json!({"class":"C","ctor":[],"calls":[{"method":"a","args":[]}],"results":[{"error":"x"}]});
        for call in [
            json!({"method":"a"}),
            json!({"args":[]}),
            json!({"method":"a","args":null}),
        ] {
            let mut bad = ok.clone();
            bad["calls"][0] = call;
            assert!(!aligned(&bad));
            assert!(!is_call(&bad, "class", "C"));
        }
        assert!(is_call(&ctor_failed, "class", "C"));
        assert!(aligned(&ok));
        assert!(!aligned(&ctor_failed));
    }

    #[test]
    fn a_call_is_a_case_with_a_result_of_the_right_kind() {
        // A function case without `ok`, `error` or `panic` recorded nothing.
        assert!(!is_call(&json!({"fn":"f","args":[]}), "fn", "f"));
        assert!(!is_call(&json!({"fn":"f","ok":null}), "fn", "f"));
        assert!(is_call(&json!({"fn":"f","args":[],"ok":null}), "fn", "f"));
        assert!(is_call(&json!({"fn":"f","args":[],"error":"x"}), "fn", "f"));
        assert!(is_call(&json!({"fn":"f","args":[],"panic":"x"}), "fn", "f"));
        assert!(!is_call(&json!({"fn":"g","ok":1}), "fn", "f"));
        // Neither does a class case without `results`, or with empty results.
        assert!(!is_call(&json!({"class":"C","calls":[]}), "class", "C"));
        assert!(!is_call(&json!({"class":"C","results":[]}), "class", "C"));
        assert!(is_call(
            &json!({"class":"C","ctor":[],"calls":[],"results":[{"ok":true}]}),
            "class",
            "C"
        ));
    }

    #[test]
    fn a_file_is_compared_with_slashes_whatever_the_manifest_writes() {
        assert!(same_file("src\\parse.ts", "src/parse.ts"));
        assert!(same_file("src/parse.ts", "src/parse.ts"));
        assert!(!same_file("src/other.ts", "src/parse.ts"));
        assert!(!same_file("src/parse.tsx", "src/parse.ts"));
    }
}
