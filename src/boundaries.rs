//! Inputs around the constants of a unit (`score >= 90` gives 89, 90 and 91), and every call of a
//! function whose declared domain is small. Nothing here runs the original or the port.

use std::collections::{BTreeMap, HashMap, HashSet};

use oxc_ast::ast::{
    BigIntLiteral, BinaryExpression, Directive, ExportAllDeclaration, ExportFromDeclaration,
    ExportNamedDeclaration, Expression, ImportDeclaration, NumericLiteral, StringLiteral,
    SwitchCase, TSInterfaceDeclaration, TSType, TSTypeAliasDeclaration, TemplateLiteral,
    ThrowStatement, UnaryExpression, UnaryOperator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::SourceType;
use serde_json::{Value, json};
use syn::visit::Visit as _;

use crate::bridge::Manifest;
use crate::lang::{Lang, syntax};
use crate::ts::exports::{ExportedFn, LocalType, Param};
use crate::ts::shape::{self, Shape};

pub const MAX_CONSTANTS: usize = 64;
pub const MAX_CASES: usize = 200;
pub const MAX_DOMAIN: usize = 10_000;
const MAX_LITERAL_CHARS: usize = 64;
const MAX_TEXT_SIZE: i64 = 1024;
const MAX_LIST_SIZE: i64 = 256;
const MAX_PLACES: usize = 32;
const MAX_DEPTH: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Int(i64),
    Float(f64),
    Text(String),
}

/// What a constant is used for, the most telling use first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// Compared with the length of a string or a list.
    Length,
    /// Compared with the code point of a character (`ord(c) < 32`): the characters around it.
    CodePoint,
    Compared,
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Constant {
    pub literal: Literal,
    pub role: Role,
    /// The 1-based lines of the original it is on. Empty for one only the port has.
    pub lines: Vec<u32>,
    /// Read from the port, not from the original.
    pub port: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Constants {
    pub found: Vec<Constant>,
    /// Literals seen but not read: integers beyond 64 bits, texts with escapes.
    pub unread: usize,
    index: HashMap<String, usize>,
}

impl Constants {
    fn add(&mut self, literal: Literal, role: Role, line: u32) {
        self.merge(Constant {
            literal,
            role,
            lines: vec![line],
            port: false,
        });
    }

    fn add_float(&mut self, x: f64, role: Role, line: u32) {
        const EXACT: f64 = 9_007_199_254_740_992.0;
        if !x.is_finite() {
            self.unread += 1;
        } else if x.fract() == 0.0 && x.abs() <= EXACT {
            self.add(Literal::Int(x as i64), role, line);
        } else {
            self.add(Literal::Float(x), role, line);
        }
    }

    fn add_text(&mut self, text: &str, role: Role, line: u32) {
        if !text.is_empty() {
            self.add(Literal::Text(text.to_string()), role, line);
        }
    }

    fn merge(&mut self, c: Constant) {
        let next = self.found.len();
        let i = *self.index.entry(format!("{:?}", c.literal)).or_insert(next);
        if i == next {
            self.found.push(c);
            return;
        }
        let known = &mut self.found[i];
        known.role = known.role.min(c.role);
        known.port &= c.port;
        known.lines.extend(c.lines);
    }
}

/// The constants of an original's source file.
pub fn of_source(language: Lang, file: &str, text: &str) -> Result<Constants, String> {
    match language {
        Lang::Ts => of_js(file, text),
        Lang::Python => of_python(text),
        _ => Err(unsupported(language)),
    }
}

fn unsupported(language: Lang) -> String {
    format!("boundary inputs are not generated for {}", language.name())
}

fn of_js(file: &str, text: &str) -> Result<Constants, String> {
    let allocator = oxc_allocator::Allocator::default();
    let source_type = SourceType::from_path(file).unwrap_or_else(|_| SourceType::ts());
    let ret = oxc_parser::Parser::new(&allocator, text, source_type).parse();
    if ret.fatal_error {
        return Err(format!(
            "`{file}` did not parse, so its constants are not used"
        ));
    }
    let mut reader = JsReader {
        line_starts: std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i + 1))
            .collect(),
        role: Role::Other,
        out: Constants::default(),
    };
    reader.visit_program(&ret.program);
    Ok(reader.out)
}

struct JsReader {
    line_starts: Vec<usize>,
    role: Role,
    out: Constants,
}

impl JsReader {
    fn line(&self, offset: u32) -> u32 {
        let n = self.line_starts.partition_point(|s| *s <= offset as usize);
        u32::try_from(n).unwrap_or(u32::MAX)
    }

    fn within(&mut self, role: Role, visit: impl FnOnce(&mut Self)) {
        let before = std::mem::replace(&mut self.role, role);
        visit(self);
        self.role = before;
    }

    fn big_int(&mut self, it: &BigIntLiteral, negative: bool) {
        let line = self.line(it.span.start);
        match it.value.as_str().parse::<i64>() {
            Ok(n) => self
                .out
                .add(Literal::Int(if negative { -n } else { n }), self.role, line),
            Err(_) => self.out.unread += 1,
        }
    }
}

fn js_length(e: &Expression) -> bool {
    matches!(
        e.get_inner_expression(),
        Expression::StaticMemberExpression(m)
            if matches!(m.property.name.as_str(), "length" | "size" | "byteLength")
    )
}

impl<'a> Visit<'a> for JsReader {
    fn visit_binary_expression(&mut self, it: &BinaryExpression<'a>) {
        let role = if !it.operator.is_equality() && !it.operator.is_compare() {
            self.role
        } else if js_length(&it.left) || js_length(&it.right) {
            Role::Length
        } else {
            Role::Compared
        };
        self.within(role, |v| walk::walk_binary_expression(v, it));
    }

    fn visit_switch_case(&mut self, it: &SwitchCase<'a>) {
        if let Some(test) = &it.test {
            self.within(Role::Compared, |v| v.visit_expression(test));
        }
        for statement in &it.consequent {
            self.visit_statement(statement);
        }
    }

    fn visit_unary_expression(&mut self, it: &UnaryExpression<'a>) {
        match (&it.operator, &it.argument) {
            (UnaryOperator::UnaryNegation, Expression::NumericLiteral(n)) => {
                let line = self.line(it.span.start);
                self.out.add_float(-n.value, self.role, line);
            }
            (UnaryOperator::UnaryNegation, Expression::BigIntLiteral(n)) => self.big_int(n, true),
            _ => walk::walk_unary_expression(self, it),
        }
    }

    fn visit_numeric_literal(&mut self, it: &NumericLiteral<'a>) {
        let line = self.line(it.span.start);
        self.out.add_float(it.value, self.role, line);
    }

    fn visit_big_int_literal(&mut self, it: &BigIntLiteral<'a>) {
        self.big_int(it, false);
    }

    fn visit_string_literal(&mut self, it: &StringLiteral<'a>) {
        let line = self.line(it.span.start);
        self.out
            .add_text(&it.value.display().to_string(), self.role, line);
    }

    fn visit_template_literal(&mut self, it: &TemplateLiteral<'a>) {
        if let ([], [only]) = (&it.expressions[..], &it.quasis[..]) {
            if let Some(text) = only.value.cooked {
                let line = self.line(it.span.start);
                self.out
                    .add_text(&text.display().to_string(), self.role, line);
            }
        } else {
            walk::walk_template_literal(self, it);
        }
    }

    fn visit_throw_statement(&mut self, _: &ThrowStatement<'a>) {}
    fn visit_directive(&mut self, _: &Directive<'a>) {}
    fn visit_import_declaration(&mut self, _: &ImportDeclaration<'a>) {}
    fn visit_export_all_declaration(&mut self, _: &ExportAllDeclaration<'a>) {}
    fn visit_export_named_declaration(&mut self, _: &ExportNamedDeclaration<'a>) {}
    fn visit_export_from_declaration(&mut self, _: &ExportFromDeclaration<'a>) {}
    fn visit_ts_type(&mut self, _: &TSType<'a>) {}
    fn visit_ts_interface_declaration(&mut self, _: &TSInterfaceDeclaration<'a>) {}
    fn visit_ts_type_alias_declaration(&mut self, _: &TSTypeAliasDeclaration<'a>) {}
}

fn of_python(text: &str) -> Result<Constants, String> {
    let tree = syntax::parse(&tree_sitter_python::LANGUAGE.into(), text)
        .ok_or("the Python grammar did not load, so the original's constants are not used")?;
    let mut out = Constants::default();
    syntax::walk(tree.root_node(), |node| {
        let kind = node.kind();
        if !node.is_named() || !matches!(kind, "integer" | "float" | "string") {
            return;
        }
        let Some(role) = python_role(node, text) else {
            return;
        };
        let line = syntax::line(node);
        let written = syntax::text(node, text);
        if kind == "string" {
            match python_text(node, text) {
                Some(s) => out.add_text(&s, role, line),
                None => out.unread += 1,
            }
            return;
        }
        let negative = node.prev_sibling().is_some_and(|s| s.kind() == "-")
            && node.parent().is_some_and(|p| {
                matches!(
                    p.kind(),
                    "unary_operator" | "case_pattern" | "union_pattern"
                )
            });
        if kind == "integer" {
            match crate::lang::parse_int_literal(written) {
                Some(n) => out.add(Literal::Int(if negative { -n } else { n }), role, line),
                None => out.unread += 1,
            }
        } else {
            match written.replace('_', "").parse::<f64>() {
                Ok(x) => out.add_float(if negative { -x } else { x }, role, line),
                Err(_) => out.unread += 1,
            }
        }
    });
    Ok(out)
}

/// `None` for a literal no input should come from: a docstring, an error's text, a type hint.
fn python_role(node: tree_sitter::Node, source: &str) -> Option<Role> {
    let mut role = Role::Other;
    let mut direct = true;
    let mut at = node;
    while let Some(parent) = at.parent() {
        match parent.kind() {
            "raise_statement" | "type" | "import_statement" | "import_from_statement" => {
                return None;
            }
            "expression_statement" if at.id() == node.id() && node.kind() == "string" => {
                return None;
            }
            "unary_operator"
            | "parenthesized_expression"
            | "tuple"
            | "list"
            | "set"
            | "union_pattern" => {}
            "comparison_operator" if direct => {
                let sides = syntax::named_children(parent);
                role = if sides.iter().any(|side| python_call(*side, source, "len")) {
                    Role::Length
                } else if sides
                    .iter()
                    .any(|side| python_call(*side, source, "ord") || bound_to_ord(*side, source))
                {
                    Role::CodePoint
                } else {
                    Role::Compared
                };
                direct = false;
            }
            "case_pattern" if direct => {
                role = Role::Compared;
                direct = false;
            }
            _ => direct = false,
        }
        at = parent;
    }
    Some(role)
}

fn python_call(node: tree_sitter::Node, source: &str, name: &str) -> bool {
    node.kind() == "call"
        && node
            .child_by_field_name("function")
            .is_some_and(|f| syntax::text(f, source) == name)
}

/// A name its function (or the module) assigns from `ord(...)`: `ucs` in `ucs < 32` after
/// `ucs = ord(wc) if wc else 0`. Only an assignment of that same scope counts, not one in a nested
/// function or class, and only when the value is the call (or a branch of a conditional is):
/// `total = sum(ord(c) for c in s)` is not a code point.
fn bound_to_ord(side: tree_sitter::Node, source: &str) -> bool {
    if side.kind() != "identifier" {
        return false;
    }
    let name = syntax::text(side, source);
    let scope = python_scope(side);
    let mut found = false;
    syntax::walk(scope, |node| {
        if found || node.kind() != "assignment" || python_scope(node).id() != scope.id() {
            return;
        }
        let named = node
            .child_by_field_name("left")
            .is_some_and(|l| l.kind() == "identifier" && syntax::text(l, source) == name);
        found = named
            && node
                .child_by_field_name("right")
                .is_some_and(|right| ord_value(right, source));
    });
    found
}

/// The function or class a node belongs to, or the module.
fn python_scope(node: tree_sitter::Node) -> tree_sitter::Node {
    let mut scope = node;
    while let Some(parent) = scope.parent() {
        scope = parent;
        if matches!(parent.kind(), "function_definition" | "class_definition") {
            break;
        }
    }
    scope
}

/// `ord(c)`, in parentheses or as a branch of a conditional (`ord(wc) if wc else 0`).
fn ord_value(node: tree_sitter::Node, source: &str) -> bool {
    match node.kind() {
        "parenthesized_expression" => syntax::named_children(node)
            .first()
            .is_some_and(|inner| ord_value(*inner, source)),
        "conditional_expression" => {
            let parts = syntax::named_children(node);
            [parts.first(), parts.get(2)]
                .into_iter()
                .flatten()
                .any(|branch| ord_value(*branch, source))
        }
        _ => python_call(node, source, "ord"),
    }
}

fn python_text(node: tree_sitter::Node, source: &str) -> Option<String> {
    let mut out = String::new();
    let mut raw = false;
    for part in syntax::named_children(node) {
        match part.kind() {
            "string_start" => {
                let prefix = syntax::text(part, source).to_ascii_lowercase();
                if prefix.contains('b') {
                    return None;
                }
                raw = prefix.contains('r');
            }
            "string_content" => {
                let text = syntax::text(part, source);
                if text.contains('\\') && !raw {
                    return None;
                }
                out += text;
            }
            "interpolation" => return None,
            _ => {}
        }
    }
    Some(out)
}

/// The constants of the port (`src/port.rs`). Only for `fuzz` and held-out: a recording must not
/// depend on the port.
pub fn of_port(text: &str) -> Result<Constants, String> {
    let file = syn::parse_file(text)
        .map_err(|e| format!("the port did not parse, so its constants are not used: {e}"))?;
    let mut reader = RustReader {
        role: Role::Other,
        out: Constants::default(),
    };
    reader.visit_file(&file);
    for c in &mut reader.out.found {
        c.port = true;
        c.lines.clear();
    }
    Ok(reader.out)
}

struct RustReader {
    role: Role,
    out: Constants,
}

impl RustReader {
    fn within(&mut self, role: Role, visit: impl FnOnce(&mut Self)) {
        let before = std::mem::replace(&mut self.role, role);
        visit(self);
        self.role = before;
    }

    fn literal(&mut self, lit: &syn::Lit, negative: bool) {
        let line = u32::try_from(lit.span().start().line).unwrap_or(u32::MAX);
        match lit {
            syn::Lit::Int(n) => match n.base10_parse::<i64>() {
                Ok(n) => self
                    .out
                    .add(Literal::Int(if negative { -n } else { n }), self.role, line),
                Err(_) => self.out.unread += 1,
            },
            syn::Lit::Float(x) => match x.base10_parse::<f64>() {
                Ok(x) => self
                    .out
                    .add_float(if negative { -x } else { x }, self.role, line),
                Err(_) => self.out.unread += 1,
            },
            syn::Lit::Str(s) => self.out.add_text(&s.value(), self.role, line),
            syn::Lit::Char(c) => self.out.add_text(&c.value().to_string(), self.role, line),
            _ => {}
        }
    }

    fn tokens(&mut self, tokens: proc_macro2::TokenStream, texts: bool) {
        for token in tokens {
            match token {
                proc_macro2::TokenTree::Group(g) => self.tokens(g.stream(), texts),
                proc_macro2::TokenTree::Literal(l) => {
                    let lit = syn::Lit::new(l);
                    if texts || matches!(lit, syn::Lit::Int(_) | syn::Lit::Float(_)) {
                        self.literal(&lit, false);
                    }
                }
                _ => {}
            }
        }
    }
}

fn rust_length(e: &syn::Expr) -> bool {
    match e {
        syn::Expr::MethodCall(m) => m.method == "len" || m.method == "count",
        syn::Expr::Paren(p) => rust_length(&p.expr),
        syn::Expr::Cast(c) => rust_length(&c.expr),
        _ => false,
    }
}

impl<'ast> syn::visit::Visit<'ast> for RustReader {
    fn visit_expr_binary(&mut self, i: &'ast syn::ExprBinary) {
        use syn::BinOp::{Eq, Ge, Gt, Le, Lt, Ne};
        let compares = matches!(i.op, Lt(_) | Le(_) | Gt(_) | Ge(_) | Eq(_) | Ne(_));
        let role = if !compares {
            self.role
        } else if rust_length(&i.left) || rust_length(&i.right) {
            Role::Length
        } else {
            Role::Compared
        };
        self.within(role, |v| syn::visit::visit_expr_binary(v, i));
    }

    fn visit_expr_unary(&mut self, i: &'ast syn::ExprUnary) {
        if let (syn::UnOp::Neg(_), syn::Expr::Lit(l)) = (&i.op, i.expr.as_ref()) {
            self.literal(&l.lit, true);
        } else {
            syn::visit::visit_expr_unary(self, i);
        }
    }

    fn visit_expr_call(&mut self, i: &'ast syn::ExprCall) {
        if !matches!(i.func.as_ref(), syn::Expr::Path(p) if p.path.is_ident("Err")) {
            syn::visit::visit_expr_call(self, i);
        }
    }

    fn visit_pat(&mut self, i: &'ast syn::Pat) {
        self.within(Role::Compared, |v| syn::visit::visit_pat(v, i));
    }

    fn visit_lit(&mut self, i: &'ast syn::Lit) {
        self.literal(i, false);
    }

    fn visit_macro(&mut self, i: &'ast syn::Macro) {
        let matches = i.path.is_ident("matches");
        let role = if matches { Role::Compared } else { self.role };
        self.within(role, |v| v.tokens(i.tokens.clone(), matches));
    }

    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}

    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        if i.ident != "tests" {
            syn::visit::visit_item_mod(self, i);
        }
    }
}

/// The types an export's parameters can name, as `record` resolves them.
pub fn types_of(manifest: &Manifest, file: &str) -> anyhow::Result<Vec<LocalType>> {
    if manifest.language == Lang::Python {
        return crate::harness::python_types_cached(&manifest.root, file, &mut BTreeMap::new());
    }
    let text = crate::recording::original_text(&manifest.root.join(file)).unwrap_or_default();
    Ok(crate::bridge::types_in_scope(&manifest.root, file, &text))
}

pub struct Request<'a> {
    pub manifest: &'a Manifest,
    pub export: &'a ExportedFn,
    pub types: &'a [LocalType],
    /// The text of `src/port.rs`, whose constants count too. Always `None` in `record`.
    pub port: Option<&'a str>,
    /// Argument lists the other arguments are taken from. One that does not fit the declared
    /// types is not used.
    pub bases: &'a [Value],
    /// Whether texts of the source may become inputs. A text can be a path or a command, so only
    /// for a unit without recorded effects.
    pub texts: bool,
    /// With 0 the inputs depend on the source alone. Otherwise it picks which are kept when there
    /// are more than `cases`.
    pub salt: u64,
    pub cases: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Boundaries {
    /// One array of arguments for each call.
    pub args: Vec<Value>,
    /// Distinct constants read.
    pub constants: usize,
    /// Constants with at least one input in `args`.
    pub used: usize,
    /// Inputs left out because of `cases`.
    pub left_out: usize,
    pub unread: usize,
    /// Why constants are missing: a language or a file that could not be read.
    pub notes: Vec<String>,
}

impl Boundaries {
    pub fn line(&self) -> String {
        let count = |n: usize, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
        let mut out = format!(
            "boundary: {} around {}",
            count(self.args.len(), "input"),
            count(self.used, "constant")
        );
        for (n, what, then) in [
            (self.constants - self.used, "constant", "unused"),
            (self.left_out, "input", "left out"),
            (self.unread, "literal", "not read"),
        ] {
            if n > 0 {
                out += &format!("; {} {then}", count(n, what));
            }
        }
        out
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Index(usize),
    Key(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Num,
    Int,
    BigInt,
    Text,
    /// A list, with an item to fill it with.
    List(Value),
}

#[derive(Clone, Debug, PartialEq)]
struct Place {
    path: Vec<Step>,
    kind: Kind,
}

/// Inputs for one export around the constants of its file, and of the port when given.
pub fn for_export(r: &Request) -> Boundaries {
    let mut out = Boundaries::default();
    if !matches!(r.manifest.language, Lang::Ts | Lang::Python) {
        out.notes.push(unsupported(r.manifest.language));
        return out;
    }
    if r.manifest.domain.generator.is_some() {
        out.notes
            .push("the domain has a generator, so no boundary inputs are added to it".into());
        return out;
    }
    let file = &r.export.file;
    let source = crate::recording::original_text(&r.manifest.root.join(file))
        .ok_or_else(|| format!("`{file}` could not be read, so its constants are not used"))
        .and_then(|text| of_source(r.manifest.language, file, &text));
    let mut all = Constants::default();
    for read in std::iter::once(source).chain(r.port.map(of_port)) {
        match read {
            Ok(c) => {
                all.unread += c.unread;
                c.found.into_iter().for_each(|c| all.merge(c));
            }
            Err(note) => out.notes.push(note),
        }
    }
    let generated = around(r, &all.found);
    Boundaries {
        constants: all.found.len(),
        unread: all.unread,
        notes: out.notes,
        ..generated
    }
}

struct Candidate {
    place: usize,
    value: Value,
    constants: Vec<usize>,
    order: (bool, Role, bool, u64),
}

fn around(r: &Request, constants: &[Constant]) -> Boundaries {
    let mut out = Boundaries::default();
    let next = r
        .manifest
        .exports
        .iter()
        .filter(|f| f.file == r.export.file && f.line > r.export.line)
        .map(|f| f.line)
        .min()
        .unwrap_or(u32::MAX);
    let own = r.export.line..next;
    let outside = |c: &Constant| !c.lines.iter().any(|line| own.contains(line));
    let mut ranked: Vec<usize> = (0..constants.len()).collect();
    ranked.sort_by_key(|&i| (constants[i].role, outside(&constants[i])));
    let mut kept = [0; 2];
    ranked.retain(|&i| {
        let n = &mut kept[usize::from(constants[i].port)];
        *n += 1;
        *n <= MAX_CONSTANTS
    });

    let params = &r.export.params;
    let mut bases: Vec<Vec<Value>> = r
        .bases
        .iter()
        .filter_map(|b| b.as_array().cloned())
        .filter(|b| has_required(b, params) && crate::fuzz::call_conforms(b, params, r.types))
        .collect();
    if bases.is_empty() {
        bases.push(
            params
                .iter()
                .filter(|p| !p.rest)
                .map(|p| plain(r, p))
                .collect(),
        );
    }
    let mut rng = crate::harness::Rng::new(r.salt);
    let mut emitted: HashSet<String> = HashSet::new();
    let mut used: HashSet<usize> = HashSet::new();
    for (pass, base) in bases.iter().enumerate() {
        if pass > 0 && out.args.len() >= r.cases {
            break;
        }
        let places = places(r, base);
        let given = Value::Array(base.clone());
        let mut candidates: Vec<Candidate> = Vec::new();
        let mut known: HashMap<(usize, String), usize> = HashMap::new();
        for &i in &ranked {
            let c = &constants[i];
            for (p, place) in places.iter().enumerate() {
                let here = at(&given, &place.path);
                for (n, value) in values(c, &place.kind, here, r.texts)
                    .into_iter()
                    .enumerate()
                {
                    let order = (n > 2, c.role, outside(c), 0);
                    let next = candidates.len();
                    let k = *known.entry((p, value.to_string())).or_insert(next);
                    if k == next {
                        candidates.push(Candidate {
                            place: p,
                            value,
                            constants: Vec::new(),
                            order,
                        });
                    }
                    candidates[k].constants.push(i);
                    candidates[k].order = candidates[k].order.min(order);
                }
            }
        }
        if r.salt != 0 {
            for c in &mut candidates {
                c.order.3 = rng.below(1 << 30) as u64;
            }
        }
        candidates.sort_by_key(|c| c.order);
        let mut turn = [0usize; 2];
        let mut turns: Vec<((usize, bool), Candidate)> = candidates
            .into_iter()
            .map(|c| {
                let port = c.constants.iter().all(|&i| constants[i].port);
                let n = &mut turn[usize::from(port)];
                *n += 1;
                ((*n, port), c)
            })
            .collect();
        turns.sort_by_key(|(turn, _)| *turn);
        for (_, c) in turns {
            let args = with(r, base, &places[c.place].path, c.value);
            if !crate::fuzz::call_conforms(&args, params, r.types) {
                continue;
            }
            let args = Value::Array(args);
            let key = args.to_string();
            if emitted.contains(&key) {
                used.extend(c.constants);
            } else if out.args.len() < r.cases {
                emitted.insert(key);
                used.extend(c.constants);
                out.args.push(args);
            } else if pass == 0 {
                out.left_out += 1;
            }
        }
    }
    out.used = used.len();
    out
}

fn has_required(args: &[Value], params: &[Param]) -> bool {
    args.len() >= required(params)
}

/// How many leading parameters a call cannot leave out.
pub(crate) fn required(params: &[Param]) -> usize {
    params
        .iter()
        .rposition(|p| !p.optional && !p.rest)
        .map_or(0, |i| i + 1)
}

pub(crate) fn undefined() -> Value {
    json!({ "$undefined": true })
}

fn places(r: &Request, base: &[Value]) -> Vec<Place> {
    let mut out = Vec::new();
    for (i, p) in r.export.params.iter().enumerate() {
        let given = r.manifest.domain.values(&r.export.name, &p.name).is_some();
        let listed = p
            .native_type
            .as_deref()
            .and_then(crate::lang::python::literal_ints)
            .is_some();
        if given || listed {
            continue;
        }
        let absent = Value::Null;
        let value = base.get(i).unwrap_or(&absent);
        let shape = match shape::parse(&p.ts_type) {
            Shape::Array(item) if p.rest => *item,
            other => other,
        };
        let mut path = vec![Step::Index(i)];
        if matches!(p.ts_type.trim(), "any" | "unknown") {
            let item = value.as_array().map(|a| a.first().cloned());
            out.push(Place {
                path: path.clone(),
                kind: Kind::Num,
            });
            out.push(Place {
                path: path.clone(),
                kind: Kind::Text,
            });
            if let Some(item) = item {
                out.push(Place {
                    path,
                    kind: Kind::List(item.unwrap_or(json!(1))),
                });
            }
            continue;
        }
        find_places(value, &shape, r.types, &mut path, 0, &mut out);
    }
    out.truncate(MAX_PLACES);
    out
}

fn find_places(
    value: &Value,
    shape: &Shape,
    types: &[LocalType],
    path: &mut Vec<Step>,
    depth: usize,
    out: &mut Vec<Place>,
) {
    if depth > MAX_DEPTH {
        return;
    }
    let mut add = |kind: Kind| {
        let place = Place {
            path: path.clone(),
            kind,
        };
        if !out.contains(&place) {
            out.push(place);
        }
    };
    match shape {
        Shape::Num => add(Kind::Num),
        Shape::Int => add(Kind::Int),
        Shape::BigInt => add(Kind::BigInt),
        Shape::Str => add(Kind::Text),
        Shape::Union(items) => {
            for item in items {
                find_places(value, item, types, path, depth + 1, out);
            }
        }
        Shape::Ref(name, args) => {
            let resolved = shape::resolve(name, args, types);
            find_places(value, &resolved, types, path, depth + 1, out);
        }
        Shape::Array(item) => {
            let first = value.as_array().and_then(|a| a.first());
            add(Kind::List(
                first.cloned().unwrap_or_else(|| filler(item, types, 0)),
            ));
            if let Some(first) = first {
                path.push(Step::Index(0));
                find_places(first, item, types, path, depth + 1, out);
                path.pop();
            }
        }
        Shape::Tuple(items) => {
            for (i, (v, item)) in value
                .as_array()
                .into_iter()
                .flatten()
                .zip(items)
                .enumerate()
            {
                path.push(Step::Index(i));
                find_places(v, item, types, path, depth + 1, out);
                path.pop();
            }
        }
        Shape::Object(props, _) => {
            for (name, _, prop) in props {
                if let Some(v) = value.get(name) {
                    path.push(Step::Key(name.clone()));
                    find_places(v, prop, types, path, depth + 1, out);
                    path.pop();
                }
            }
        }
        _ => {}
    }
}

/// A plain value of the type, for a list with no item to copy.
fn filler(shape: &Shape, types: &[LocalType], depth: usize) -> Value {
    if depth > MAX_DEPTH {
        return Value::Null;
    }
    let next = depth + 1;
    match shape {
        Shape::Str => json!("a"),
        Shape::Num => json!(1.0),
        Shape::Int => json!(1),
        Shape::BigInt => json!({ "$bigint": "1" }),
        Shape::Bool => json!(false),
        Shape::Bytes => json!({ "$bytes": [] }),
        Shape::Undefined => undefined(),
        Shape::LitStr(s) => json!(s),
        Shape::LitNum(n) => json!(n),
        Shape::LitBool(b) => json!(b),
        Shape::Array(_) => json!([]),
        Shape::Set(_) => json!({ "$set": [] }),
        Shape::Map(..) => json!({ "$map": [] }),
        Shape::Union(items) => items
            .iter()
            .find(|i| !matches!(i, Shape::Null | Shape::Undefined))
            .map_or(Value::Null, |i| filler(i, types, next)),
        Shape::Tuple(items) => items.iter().map(|i| filler(i, types, next)).collect(),
        Shape::Object(props, _) => Value::Object(
            props
                .iter()
                .filter(|(_, optional, _)| !optional)
                .map(|(name, _, prop)| (name.clone(), filler(prop, types, next)))
                .collect(),
        ),
        Shape::Ref(name, args) => filler(&shape::resolve(name, args, types), types, next),
        _ => Value::Null,
    }
}

pub(crate) fn at_mut<'v>(value: &'v mut Value, path: &[Step]) -> Option<&'v mut Value> {
    path.iter().try_fold(value, |v, step| match step {
        Step::Index(i) => v.get_mut(i),
        Step::Key(k) => v.get_mut(k),
    })
}

pub(crate) fn at<'v>(value: &'v Value, path: &[Step]) -> Option<&'v Value> {
    path.iter().try_fold(value, |v, step| match step {
        Step::Index(i) => v.get(i),
        Step::Key(k) => v.get(k),
    })
}

/// A value for a parameter no base gives: one of its listed values, else a plain one.
fn plain(r: &Request, p: &Param) -> Value {
    if let Some([first, ..]) = r.manifest.domain.values(&r.export.name, &p.name) {
        return first.clone();
    }
    let ints = p
        .native_type
        .as_deref()
        .and_then(crate::lang::python::literal_ints);
    match ints.as_deref() {
        Some([first, ..]) => json!(first),
        _ => filler(&shape::parse(&p.ts_type), r.types, 0),
    }
}

fn with(r: &Request, args: &[Value], path: &[Step], value: Value) -> Vec<Value> {
    let mut out = args.to_vec();
    if let Some((Step::Index(first), rest)) = path.split_first() {
        while out.len() <= *first {
            out.push(match r.export.params.get(out.len()) {
                Some(p) if r.manifest.language == Lang::Python && !p.keyword_only && !p.rest => {
                    plain(r, p)
                }
                _ => undefined(),
            });
        }
        if let Some(slot) = at_mut(&mut out[*first], rest) {
            *slot = value;
        }
    }
    out
}

/// A float as the record codec writes it.
pub(crate) fn float(x: f64) -> Value {
    if x == 0.0 && x.is_sign_negative() {
        json!({ "$num": "-0" })
    } else {
        json!(x)
    }
}

/// The values around `c` for a place, the three nearest to the boundary first.
fn values(c: &Constant, kind: &Kind, here: Option<&Value>, texts: bool) -> Vec<Value> {
    match (kind, &c.literal) {
        (Kind::Num, Literal::Int(n)) => floats(*n as f64),
        (Kind::Num, Literal::Float(x)) => floats(*x),
        (Kind::Int, Literal::Int(n)) => near(*n).map(|n| json!(n)).collect(),
        (Kind::Int, Literal::Float(x)) => [x.floor(), x.ceil()]
            .into_iter()
            .filter(|x| x.abs() < 9e18)
            .map(|x| json!(x as i64))
            .collect(),
        (Kind::BigInt, Literal::Int(n)) => near(*n)
            .map(|n| json!({ "$bigint": n.to_string() }))
            .collect(),
        (Kind::Text, Literal::Int(n)) if c.role == Role::CodePoint => near(*n)
            .filter_map(|n| u32::try_from(n).ok().and_then(char::from_u32))
            .map(|c| json!(c.to_string()))
            .collect(),
        (Kind::Text, Literal::Int(n)) if (0..=MAX_TEXT_SIZE).contains(n) => {
            let pattern: Vec<char> = here
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty() && s.is_ascii())
                .unwrap_or("a")
                .chars()
                .collect();
            let sized = |n: i64| -> String { pattern.iter().cycle().take(n as usize).collect() };
            near(*n)
                .filter(|n| *n >= 0)
                .map(|n| json!(sized(n)))
                .chain((*n > 0).then(|| json!("\u{e9}".repeat(*n as usize))))
                .collect()
        }
        (Kind::Text, Literal::Text(s)) if texts && s.chars().count() <= MAX_LITERAL_CHARS => {
            let mut chars: Vec<char> = s.chars().collect();
            if let Some(last) = chars.last_mut() {
                *last = if *last == 'x' { 'y' } else { 'x' };
            }
            let changed: String = chars.into_iter().collect();
            [s.clone(), changed, format!("{s}a"), format!("a{s}")]
                .map(Value::String)
                .to_vec()
        }
        (Kind::List(item), Literal::Int(n)) if (0..=MAX_LIST_SIZE).contains(n) => {
            let items: Vec<Value> = here
                .and_then(Value::as_array)
                .filter(|a| !a.is_empty())
                .cloned()
                .unwrap_or_else(|| vec![item.clone()]);
            near(*n)
                .filter(|n| *n >= 0)
                .map(|n| items.iter().cycle().take(n as usize).cloned().collect())
                .collect()
        }
        _ => Vec::new(),
    }
}

fn near(n: i64) -> impl Iterator<Item = i64> {
    [Some(n), n.checked_add(1), n.checked_sub(1)]
        .into_iter()
        .flatten()
}

fn floats(x: f64) -> Vec<Value> {
    [x, x + 1.0, x - 1.0, x.next_up(), x.next_down()]
        .into_iter()
        .filter(|x| x.is_finite())
        .map(float)
        .collect()
}

/// Every call of the declared domain, when each parameter is a boolean, a union of literals,
/// `null`, `undefined` or a list of the manifest's domain and there are at most [`MAX_DOMAIN`]
/// calls. Otherwise why not. The domain is the declared one: a caller may still pass other values.
pub fn complete_domain(
    manifest: &Manifest,
    f: &ExportedFn,
    types: &[LocalType],
) -> Result<Vec<Value>, String> {
    if !matches!(manifest.language, Lang::Ts | Lang::Python) {
        return Err(format!(
            "complete domains are not generated for {}",
            manifest.language.name()
        ));
    }
    if manifest.domain.generator.is_some() {
        return Err("the domain has a generator, which says nothing about its size".into());
    }
    let python = manifest.language == Lang::Python;
    let mut sets: Vec<Vec<Value>> = Vec::new();
    for p in &f.params {
        sets.push(match manifest.domain.values(&f.name, &p.name) {
            Some(values) => distinct(values.to_vec()),
            None => declared(p, types, python)?,
        });
    }
    let total = sets
        .iter()
        .try_fold(1usize, |n, s| n.checked_mul(s.len()))
        .filter(|n| *n <= MAX_DOMAIN)
        .ok_or_else(|| format!("the declared domain has more than {MAX_DOMAIN} calls"))?;
    let omitted = |i: usize, v: &Value| {
        python
            && f.params[i].optional
            && *v == undefined()
            && manifest.domain.values(&f.name, &f.params[i].name).is_none()
            && !has_undefined(&shape::parse(&f.params[i].ts_type), types, 0)
    };
    Ok((0..total)
        .map(|n| {
            let mut left = n;
            let mut args: Vec<Value> = sets
                .iter()
                .rev()
                .map(|s| {
                    let v = s[left % s.len()].clone();
                    left /= s.len();
                    v
                })
                .collect();
            args.reverse();
            args
        })
        .filter(|args| {
            args.iter()
                .enumerate()
                .filter(|(i, _)| !f.params[*i].keyword_only)
                .skip_while(|(i, v)| !omitted(*i, v))
                .all(|(_, v)| *v == undefined())
        })
        .map(Value::Array)
        .collect())
}

fn distinct(values: Vec<Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for v in values {
        if !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

fn declared(p: &Param, types: &[LocalType], python: bool) -> Result<Vec<Value>, String> {
    let open = || {
        format!(
            "`{}` is declared `{}`, which is not a small set",
            p.name, p.ts_type
        )
    };
    if p.rest {
        return Err(format!("`{}` takes any number of arguments", p.name));
    }
    let shape = shape::parse(&p.ts_type);
    let nullish = has_undefined(&shape, types, 0);
    let mut out = match p
        .native_type
        .as_deref()
        .and_then(crate::lang::python::literal_ints)
    {
        Some(ints) if python => {
            let mut out: Vec<Value> = ints.into_iter().map(|n| json!(n)).collect();
            if nullish {
                out.push(undefined());
            }
            out
        }
        _ => finite(&shape, types, 0).ok_or_else(open)?,
    };
    if p.keyword_only && nullish && !p.optional {
        return Err(format!(
            "`{}` is keyword-only and can be `None`, which a generated call leaves out",
            p.name
        ));
    }
    if p.optional {
        if python && nullish && p.default.as_deref().map(str::trim) != Some("None") {
            return Err(format!(
                "`{}` can be left out or be `None`, which one call cannot tell apart",
                p.name
            ));
        }
        out.push(undefined());
    }
    Ok(distinct(out))
}

fn has_undefined(shape: &Shape, types: &[LocalType], depth: usize) -> bool {
    match shape {
        Shape::Undefined => true,
        Shape::Union(items) => items.iter().any(|i| has_undefined(i, types, depth)),
        Shape::Ref(name, args) if depth < MAX_DEPTH => {
            has_undefined(&shape::resolve(name, args, types), types, depth + 1)
        }
        _ => false,
    }
}

fn finite(shape: &Shape, types: &[LocalType], depth: usize) -> Option<Vec<Value>> {
    Some(match shape {
        Shape::Bool => vec![json!(false), json!(true)],
        Shape::Null => vec![Value::Null],
        Shape::Undefined => vec![undefined()],
        Shape::LitStr(s) if !s.contains('\u{fffd}') => vec![json!(s)],
        Shape::LitNum(n) => vec![float(*n)],
        Shape::LitBool(b) => vec![json!(b)],
        Shape::Union(items) if !items.is_empty() => {
            let mut out = Vec::new();
            for item in items {
                out.extend(finite(item, types, depth)?);
            }
            out
        }
        Shape::Ref(name, args) if depth < MAX_DEPTH => {
            finite(&shape::resolve(name, args, types), types, depth + 1)?
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const JS: &str = r#"import { helper } from "./helper.js";
const LIMIT = 36;
/** @param {number} score */
export function grade(score) {
  if (score < 0) {
    throw new RangeError("score must not be negative 777");
  }
  if (score >= 90) {
    return "excellent result";
  }
  return score >= 60 ? "passing result" : "failing result";
}
export function shape(text) {
  if (text.length > 12 || text === "auto") return -7.5;
  switch (text) {
    case "none":
      return 0x10;
    default:
      return helper(text, LIMIT, 5n, 99999999999999999999n);
  }
}
"#;

    const PY: &str = r#""""Docstring 111."""
from m import helper

LIMIT: int = 1_000


def grade(score: int, mode: "Mode" = "fast") -> str:
    """Grades 222."""
    if score < 0:
        raise ValueError("score must not be negative 333")
    if score >= 90:
        return "excellent result"
    if score >= 60:
        return "passing result"
    if len(mode) > 12 or mode in ("auto", b"raw"):
        return f"passing {score}"
    return helper(-7.5, 0x10, 99999999999999999999, "a\tb")
"#;

    const PORT: &str = r#"//! Port 444.
/// Grades 555.
pub fn grade(score: f64) -> Result<String, String> {
    if score < 0.0 {
        return Err("RangeError: 666".into());
    }
    if score >= 75.5 || matches!(score as i64, 41 | 42) {
        return Ok(format!("excellent {}", 8));
    }
    if score.to_string().len() > 12 {
        return Ok("long".into());
    }
    Ok(match score as i64 {
        -3 => 'x'.to_string(),
        _ => "failing result".into(),
    })
}
mod tests {
    const N: i64 = 999;
}
"#;

    fn role(c: &Constants, literal: &Literal) -> Option<Role> {
        c.found
            .iter()
            .find(|f| f.literal == *literal)
            .map(|f| f.role)
    }

    fn text(s: &str) -> Literal {
        Literal::Text(s.into())
    }

    fn manifest(language: &str, root: &std::path::Path, exports: Value) -> Manifest {
        let kind = if language == "python" { "pyo3" } else { "napi" };
        serde_json::from_value(json!({
            "schema": "rust-anything/bridge@1",
            "root": root,
            "unit": "unit",
            "language": language,
            "kind": kind,
            "crate_name": "unit-rs",
            "exports": exports,
        }))
        .unwrap()
    }

    fn export(name: &str, line: u32, params: &[(&str, &str)]) -> Value {
        let params: Vec<Value> = params
            .iter()
            .map(|(name, ty)| {
                json!({
                    "name": name.trim_end_matches('?'),
                    "ts_type": ty,
                    "optional": name.ends_with('?'),
                    "rest": false,
                })
            })
            .collect();
        json!({ "name": name, "file": "unit", "line": line, "params": params,
                "returns": "unknown", "is_async": false })
    }

    struct Unit {
        dir: std::path::PathBuf,
        manifest: Manifest,
    }

    impl Drop for Unit {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn unit(language: &str, source: &str, exports: &[Value]) -> Unit {
        let dir = crate::app::temp_dir("boundaries").unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("unit"), source).unwrap();
        let manifest = manifest(language, &dir, json!(exports));
        Unit { dir, manifest }
    }

    fn request<'a>(u: &'a Unit, bases: &'a [Value]) -> Request<'a> {
        Request {
            manifest: &u.manifest,
            export: &u.manifest.exports[0],
            types: &[],
            port: None,
            bases,
            texts: false,
            salt: 0,
            cases: MAX_CASES,
        }
    }

    fn grade(score: f64, top: impl Fn(f64) -> bool) -> &'static str {
        match score {
            s if s < 0.0 => "error",
            s if top(s) => "excellent result",
            s if s >= 60.0 => "passing result",
            _ => "failing result",
        }
    }

    fn scores(b: &Boundaries) -> Vec<f64> {
        b.args.iter().filter_map(|a| a[0].as_f64()).collect()
    }

    #[test]
    fn js_constants_have_their_use_and_leave_out_imports_and_thrown_texts() {
        let c = of_source(Lang::Ts, "unit.js", JS).unwrap();
        assert_eq!(role(&c, &Literal::Int(90)), Some(Role::Compared));
        assert_eq!(role(&c, &Literal::Int(60)), Some(Role::Compared));
        assert_eq!(role(&c, &Literal::Int(12)), Some(Role::Length));
        assert_eq!(role(&c, &Literal::Int(36)), Some(Role::Other));
        assert_eq!(role(&c, &Literal::Int(16)), Some(Role::Other));
        assert_eq!(role(&c, &Literal::Int(5)), Some(Role::Other));
        assert_eq!(role(&c, &Literal::Float(-7.5)), Some(Role::Other));
        assert_eq!(role(&c, &Literal::Float(7.5)), None);
        assert_eq!(role(&c, &text("auto")), Some(Role::Compared));
        assert_eq!(role(&c, &text("none")), Some(Role::Compared));
        assert_eq!(role(&c, &text("./helper.js")), None);
        assert!(!format!("{c:?}").contains("777"), "{c:?}");
        assert_eq!(c.unread, 1);
        let line = c.found.iter().find(|f| f.literal == Literal::Int(90));
        assert_eq!(line.map(|f| f.lines.as_slice()), Some(&[8][..]));
    }

    #[test]
    fn python_constants_have_their_use_and_leave_out_docstrings_and_hints() {
        let c = of_source(Lang::Python, "unit.py", PY).unwrap();
        assert_eq!(role(&c, &Literal::Int(1000)), Some(Role::Other));
        assert_eq!(role(&c, &Literal::Int(90)), Some(Role::Compared));
        assert_eq!(role(&c, &Literal::Int(12)), Some(Role::Length));
        assert_eq!(role(&c, &Literal::Int(16)), Some(Role::Other));
        assert_eq!(role(&c, &Literal::Float(-7.5)), Some(Role::Other));
        assert_eq!(role(&c, &text("auto")), Some(Role::Compared));
        assert_eq!(role(&c, &text("fast")), Some(Role::Other));
        assert_eq!(role(&c, &text("Mode")), None);
        let all = format!("{c:?}");
        for left_out in ["111", "222", "333", "raw"] {
            assert!(!all.contains(left_out), "{left_out}: {all}");
        }
        assert_eq!(c.unread, 4, "{all}");
    }

    #[test]
    fn port_constants_leave_out_error_texts_comments_and_tests() {
        let c = of_port(PORT).unwrap();
        assert!(c.found.iter().all(|f| f.port));
        assert_eq!(role(&c, &Literal::Float(75.5)), Some(Role::Compared));
        assert_eq!(role(&c, &Literal::Int(41)), Some(Role::Compared));
        assert_eq!(role(&c, &Literal::Int(-3)), Some(Role::Compared));
        assert_eq!(role(&c, &Literal::Int(12)), Some(Role::Length));
        assert_eq!(role(&c, &Literal::Int(8)), Some(Role::Other));
        assert_eq!(role(&c, &text("long")), Some(Role::Other));
        let all = format!("{c:?}");
        for left_out in ["444", "555", "666", "999", "excellent"] {
            assert!(!all.contains(left_out), "{left_out}: {all}");
        }
        assert!(of_port("fn broken(").unwrap_err().contains("did not parse"));
    }

    #[test]
    fn a_wrong_threshold_is_met_and_the_generator_pools_never_meet_it() {
        let mut rng = crate::harness::Rng::new(7);
        let pool: Vec<f64> = (0..20_000)
            .map(|_| crate::harness::value(&crate::bridge::RType::F64, &mut rng))
            .chain(crate::harness::trap_values(&crate::bridge::RType::F64))
            .filter_map(|v| v.as_f64())
            .collect();
        let differ = |inputs: &[f64], port: &dyn Fn(f64) -> bool| {
            inputs
                .iter()
                .filter(|s| grade(**s, |s| s >= 90.0) != grade(**s, port))
                .count()
        };
        assert_eq!(differ(&pool, &|s| s > 90.0), 0);
        for (language, source, ty) in [("ts", JS, "number"), ("python", PY, "int")] {
            let u = unit(language, source, &[export("grade", 4, &[("score", ty)])]);
            let bases = [json!([1])];
            let found = for_export(&request(&u, &bases));
            assert_eq!(differ(&scores(&found), &|s| s > 90.0), 1, "{found:?}");
            assert_eq!(
                differ(&scores(&found), &|s| s >= 91.0),
                1 + usize::from(ty == "number")
            );
            assert_eq!(differ(&scores(&found), &|s| s >= 90.0), 0);
            for n in [59.0, 60.0, 61.0, 89.0, 90.0, 91.0] {
                assert!(scores(&found).contains(&n), "{language} {n}");
            }
            assert!(found.notes.is_empty(), "{:?}", found.notes);
            assert_eq!(found.left_out, 0);
        }
    }

    #[test]
    fn integers_stay_integers_and_floats_get_their_neighbours() {
        let u = unit("python", PY, &[export("grade", 7, &[("score", "int")])]);
        let found = for_export(&request(&u, &[]));
        assert!(found.args.iter().all(|a| a[0].is_i64()), "{found:?}");
        let u = unit("ts", JS, &[export("grade", 4, &[("score", "number")])]);
        let found = for_export(&request(&u, &[]));
        assert!(scores(&found).contains(&90f64.next_down()));
        assert!(scores(&found).contains(&90f64.next_up()));
    }

    #[test]
    fn a_threshold_only_the_port_has_is_met_only_when_the_port_is_read() {
        let u = unit("ts", JS, &[export("grade", 4, &[("score", "number")])]);
        let alone = for_export(&request(&u, &[]));
        let with_port = for_export(&Request {
            port: Some(PORT),
            ..request(&u, &[])
        });
        assert!(!scores(&alone).contains(&75.5));
        assert!(scores(&with_port).contains(&75.5));
        let broken = for_export(&Request {
            port: Some("fn broken("),
            ..request(&u, &[])
        });
        assert_eq!(broken.args, alone.args);
        assert!(broken.notes[0].contains("the port did not parse"));
    }

    #[test]
    fn constants_only_the_port_has_do_not_push_out_those_of_the_source() {
        let params = [("score", "number"), ("label", "string")];
        let u = unit("ts", JS, &[export("grade", 4, &params)]);
        let many: String = (100..200)
            .map(|n| format!("    if label.len() == {n} {{ return 0; }}\n"))
            .collect();
        let port = format!("pub fn grade(score: f64, label: String) -> i32 {{\n{many}    1\n}}\n");
        let found = for_export(&Request {
            port: Some(&port),
            salt: 7,
            cases: 50,
            ..request(&u, &[])
        });
        for n in [59.0, 60.0, 61.0, 89.0, 90.0, 91.0] {
            assert!(scores(&found).contains(&n), "{n}: {found:?}");
        }
        let long = |a: &Value| a[1].as_str().is_some_and(|s| s.len() >= 99);
        assert!(found.args.iter().filter(|a| long(a)).count() >= 5);
    }

    #[test]
    fn lengths_give_texts_and_lists_of_those_sizes() {
        let params = [("text", "string"), ("items", "readonly number[]")];
        let u = unit("ts", JS, &[export("shape", 13, &params)]);
        let bases = [json!(["xy", [4.0, 5.0]])];
        let found = for_export(&request(&u, &bases));
        let texts: Vec<&str> = found.args.iter().filter_map(|a| a[0].as_str()).collect();
        for n in [11, 12, 13, 35, 36, 37] {
            assert!(texts.iter().any(|t| t.len() == n && t.is_ascii()), "{n}");
            let lists = |a: &Value| a[1].as_array().map_or(0, Vec::len);
            assert!(found.args.iter().any(|a| lists(a) == n), "{n}");
        }
        assert!(texts.contains(&"xyxyxyxyxyxy"));
        assert!(texts.contains(&"\u{e9}".repeat(12).as_str()));
        assert!(!texts.contains(&"auto"));
    }

    #[test]
    fn source_texts_become_inputs_only_when_asked() {
        let u = unit("ts", JS, &[export("shape", 13, &[("text", "string")])]);
        let found = for_export(&Request {
            texts: true,
            ..request(&u, &[])
        });
        let has = |s: &str| found.args.contains(&json!([s]));
        assert!(has("auto") && has("autx") && has("autoa") && has("aauto"));
        assert!(
            !for_export(&request(&u, &[]))
                .args
                .contains(&json!(["auto"]))
        );
    }

    #[test]
    fn constants_reach_inside_objects_lists_and_tuples() {
        let ty = "{ score: number, tags?: string[], at: [number, boolean], kind: 'a' | 'b' }";
        let u = unit("ts", JS, &[export("grade", 4, &[("input", ty)])]);
        let base = json!([{ "score": 1.0, "tags": ["t"], "at": [2.0, true], "kind": "a" }]);
        let found = for_export(&request(&u, std::slice::from_ref(&base)));
        let any =
            |pointer: &str, v: Value| found.args.iter().any(|a| a.pointer(pointer) == Some(&v));
        assert!(any("/0/score", json!(90.0)));
        assert!(any("/0/at/0", json!(90.0)));
        assert!(any("/0/tags/0", json!("t".repeat(12))));
        assert!(
            found
                .args
                .iter()
                .all(|a| a[0]["kind"] == "a" && a[0]["at"][1] == true)
        );
        assert!(found.args.iter().all(|a| {
            crate::fuzz::call_conforms(a.as_array().unwrap(), &u.manifest.exports[0].params, &[])
        }));
        let bare = for_export(&request(&u, &[]));
        assert!(bare.args.iter().any(|a| a[0]["score"] == 90.0), "{bare:?}");
    }

    #[test]
    fn a_base_outside_the_signature_is_not_used() {
        let params = [("score", "number"), ("name", "string")];
        let u = unit("ts", JS, &[export("grade", 4, &params)]);
        let bases = [json!([1.0]), json!([1.0, 5]), json!([1.0, "kept"])];
        let found = for_export(&request(&u, &bases));
        assert!(!found.args.is_empty());
        assert!(found.args.iter().all(|a| a[1].is_string()), "{found:?}");
        assert!(found.args.contains(&json!([90.0, "kept"])));
    }

    #[test]
    fn untyped_and_optional_and_bigint_parameters_are_reached() {
        let params = [("a", "unknown"), ("b", "bigint"), ("c?", "number")];
        let u = unit("ts", JS, &[export("grade", 4, &params)]);
        let bases = [json!(["x", { "$bigint": "1" }])];
        let found = for_export(&request(&u, &bases));
        assert!(found.args.contains(&json!([90.0, { "$bigint": "1" }])));
        assert!(found.args.contains(&json!(["x", { "$bigint": "90" }])));
        assert!(found.args.contains(&json!(["x", { "$bigint": "1" }, 90.0])));
    }

    #[test]
    fn a_listed_domain_is_left_alone_and_a_generator_gives_none() {
        let params = [("score", "number"), ("limit", "number")];
        let mut u = unit("ts", JS, &[export("grade", 4, &params)]);
        u.manifest.domain.params.insert(
            "grade".into(),
            [("limit".to_string(), vec![json!(3.0)])]
                .into_iter()
                .collect(),
        );
        let bases = [json!([1.0, 3.0])];
        let found = for_export(&request(&u, &bases));
        assert!(!found.args.is_empty());
        assert!(found.args.iter().all(|a| a[1] == 3.0));
        u.manifest.domain.generator = Some("gen".into());
        let none = for_export(&request(&u, &bases));
        assert!(none.args.is_empty() && none.notes[0].contains("generator"));
    }

    #[test]
    fn what_cannot_be_read_is_a_note_and_never_a_failure() {
        let u = unit("go", "package p", &[export("grade", 1, &[("n", "int")])]);
        let go = for_export(&request(&u, &[]));
        assert_eq!(go.notes, ["boundary inputs are not generated for Go"]);
        assert!(go.args.is_empty());
        let u = unit(
            "ts",
            "function (",
            &[export("grade", 1, &[("n", "number")])],
        );
        assert!(for_export(&request(&u, &[])).notes[0].contains("did not parse"));
        std::fs::remove_file(u.dir.join("unit")).unwrap();
        assert!(for_export(&request(&u, &[])).notes[0].contains("could not be read"));
    }

    #[test]
    fn the_cap_keeps_the_telling_constants_and_counts_the_rest() {
        let noise: String = (200..300).map(|n| format!("f({});\n", n * 5)).collect();
        let source = format!("{noise}export function grade(s) {{ return s >= 90; }}\n");
        let u = unit("ts", &source, &[export("grade", 101, &[("s", "number")])]);
        let few = for_export(&Request {
            cases: 3,
            ..request(&u, &[])
        });
        assert_eq!(scores(&few), [90.0, 91.0, 89.0]);
        assert_eq!((few.constants, few.used), (101, 1));
        assert!(few.left_out > 0);
        let line = few.line();
        assert!(
            line.starts_with("boundary: 3 inputs around 1 constant; 100 constants unused; "),
            "{line}"
        );
        assert!(line.ends_with(" inputs left out"), "{line}");
        let all = for_export(&request(&u, &[]));
        assert_eq!(all.args.len(), MAX_CASES);
    }

    #[test]
    fn the_same_request_gives_the_same_inputs_and_a_salt_draws_others() {
        let noise: String = (200..300).map(|n| format!("f({});\n", n * 5)).collect();
        let u = unit("ts", &noise, &[export("grade", 1, &[("s", "number")])]);
        let drawn = |salt| {
            for_export(&Request {
                salt,
                cases: 20,
                ..request(&u, &[])
            })
        };
        assert_eq!(drawn(0), drawn(0));
        assert_eq!(drawn(5), drawn(5));
        assert_ne!(drawn(5).args, drawn(9).args);
        assert_eq!(drawn(5).args.len(), 20);
    }

    #[test]
    fn the_largest_integers_do_not_overflow() {
        let source =
            "def f(n: int):\n    return n > 9223372036854775807 or n < -9007199254740993\n";
        let u = unit("python", source, &[export("f", 1, &[("n", "int")])]);
        let found = for_export(&request(&u, &[]));
        assert!(found.args.contains(&json!([i64::MAX])));
        assert!(found.args.contains(&json!([i64::MAX - 1])));
        assert!(found.args.contains(&json!([-9_007_199_254_740_994_i64])));
        assert_eq!(found.args.len(), 5);
    }

    fn domain(u: &Unit) -> Result<Vec<Value>, String> {
        complete_domain(&u.manifest, &u.manifest.exports[0], &[])
    }

    #[test]
    fn a_small_domain_is_complete_and_meets_the_one_wrong_combination() {
        let params = [
            ("a", "boolean"),
            ("b", "boolean"),
            ("c", "boolean"),
            ("d", "boolean"),
            ("mode", "'x' | 'y' | 'z'"),
        ];
        let u = unit("ts", "", &[export("f", 1, &params)]);
        let calls = domain(&u).unwrap();
        assert_eq!(calls.len(), 48);
        let distinct: HashSet<String> = calls.iter().map(Value::to_string).collect();
        assert_eq!(distinct.len(), 48);
        for wrong in &calls {
            let original = |_: &Value| 0;
            let port = |c: &Value| i32::from(c == wrong);
            assert_eq!(calls.iter().filter(|c| original(c) != port(c)).count(), 1);
        }
    }

    #[test]
    fn an_open_or_large_domain_is_never_called_complete() {
        for (ty, why) in [
            ("string", "`p` is declared `string`"),
            ("'a' | string", "not a small set"),
            ("`v${number}`", "not a small set"),
            ("boolean[]", "not a small set"),
            ("{ a: boolean }", "not a small set"),
            ("Unknown", "not a small set"),
            ("1n | 2n", "not a small set"),
        ] {
            let u = unit("ts", "", &[export("f", 1, &[("p", ty)])]);
            let refused = domain(&u).unwrap_err();
            assert!(refused.contains(why), "{ty}: {refused}");
        }
        let many: Vec<String> = (0..14).map(|i| format!("p{i}")).collect();
        let many: Vec<(&str, &str)> = many.iter().map(|p| (p.as_str(), "boolean")).collect();
        let u = unit("ts", "", &[export("f", 1, &many)]);
        assert!(domain(&u).unwrap_err().contains("more than 10000 calls"));
        let mut u = unit("ts", "", &[export("f", 1, &[("p", "boolean")])]);
        u.manifest.exports[0].params[0].rest = true;
        assert!(domain(&u).unwrap_err().contains("any number"));
        u.manifest.exports[0].params[0].rest = false;
        u.manifest.domain.generator = Some("gen".into());
        assert!(domain(&u).unwrap_err().contains("generator"));
        let u = unit("go", "", &[export("f", 1, &[("p", "boolean")])]);
        assert!(domain(&u).unwrap_err().contains("not generated for Go"));
    }

    #[test]
    fn named_unions_nullish_values_and_listed_values_are_small_domains() {
        let types = [LocalType {
            name: "Mode".into(),
            text: "'on' | 'off' | null".into(),
            alias: true,
        }];
        let mut u = unit(
            "ts",
            "",
            &[export(
                "f",
                1,
                &[("m", "Mode"), ("n", "number"), ("o?", "true")],
            )],
        );
        u.manifest.domain.params.insert(
            "f".into(),
            [("n".to_string(), vec![json!(1.5), json!(2.5), json!(1.5)])]
                .into_iter()
                .collect(),
        );
        let calls = complete_domain(&u.manifest, &u.manifest.exports[0], &types).unwrap();
        assert_eq!(calls.len(), 3 * 2 * 2);
        assert!(calls.contains(&json!([null, 2.5, { "$undefined": true }])));
        let none = unit("ts", "", &[export("f", 1, &[])]);
        assert_eq!(domain(&none).unwrap(), [json!([])]);
    }

    #[test]
    fn a_python_argument_is_left_out_only_at_the_end() {
        let params = [("a", "boolean"), ("b?", "boolean"), ("c?", "boolean")];
        let u = unit("python", "", &[export("f", 1, &params)]);
        let calls = domain(&u).unwrap();
        let gone = json!({ "$undefined": true });
        assert_eq!(calls.len(), 2 * (1 + 2 + 4));
        assert!(calls.contains(&json!([true, gone, gone])));
        assert!(!calls.iter().any(|c| c[1] == gone && c[2] != gone));

        let mut u = unit(
            "python",
            "",
            &[export("f", 1, &[("p?", "boolean | undefined")])],
        );
        assert!(domain(&u).unwrap_err().contains("cannot tell apart"));
        u.manifest.exports[0].params[0].default = Some("None".into());
        assert_eq!(domain(&u).unwrap().len(), 3);

        let mut u = unit("python", "", &[export("f", 1, &[("level", "int")])]);
        u.manifest.exports[0].params[0].native_type = Some("Literal[1, 2, 3]".into());
        assert_eq!(domain(&u).unwrap(), [json!([1]), json!([2]), json!([3])]);
        assert!(for_export(&request(&u, &[])).args.is_empty());
    }

    #[test]
    fn a_constant_also_used_earlier_still_counts_as_the_functions_own() {
        let noise: String = (200..300).map(|n| format!("f({});\n", n * 5)).collect();
        let source =
            format!("{noise}g(90);\nexport function grade(s) {{ return clamp(s, 90); }}\n");
        let u = unit("ts", &source, &[export("grade", 102, &[("s", "number")])]);
        let few = for_export(&Request {
            cases: 3,
            ..request(&u, &[])
        });
        assert_eq!(scores(&few), [90.0, 91.0, 89.0]);
    }

    #[test]
    fn a_path_in_a_re_export_is_not_a_constant() {
        let source = "export { a } from './a.js';\nexport * from './b.js';\nexport const N = 41;";
        let c = of_source(Lang::Ts, "unit.ts", source).unwrap();
        assert_eq!(c.found.len(), 1, "{c:?}");
        assert_eq!(c.found[0].literal, Literal::Int(41));
    }

    #[test]
    fn python_code_points_give_the_characters_around_them() {
        let source = "def width(wc, n=0):\n    ucs = ord(wc) if wc else 0\n    if ucs and ucs < 32:\n        return -1\n    if 0x7F <= ucs < 0xA0:\n        return -1\n    if ord(wc[0]) == 0x300:\n        return 0\n    if len(wc) > 4:\n        return 9\n    if n < 50:\n        return 2\n    return 1\n\n\ndef other(ucs):\n    return ucs < 64\n";
        let c = of_source(Lang::Python, "unit.py", source).unwrap();
        for (n, r) in [
            (32, Role::CodePoint),
            (0x7F, Role::CodePoint),
            (0xA0, Role::CodePoint),
            (0x300, Role::CodePoint),
            (4, Role::Length),
            (50, Role::Compared),
            (64, Role::Compared),
        ] {
            assert_eq!(role(&c, &Literal::Int(n)), Some(r), "{n}: {c:?}");
        }
        let params = [("wc", "string"), ("n?", "number")];
        let u = unit("python", source, &[export("width", 1, &params)]);
        let found = for_export(&request(&u, &[]));
        let texts: Vec<&str> = found.args.iter().filter_map(|a| a[0].as_str()).collect();
        for n in [
            31, 32, 33, 0x7E, 0x7F, 0x80, 0x9F, 0xA0, 0xA1, 0x2FF, 0x300, 0x301,
        ] {
            let one = char::from_u32(n).unwrap().to_string();
            assert!(texts.contains(&one.as_str()), "{n:#x}: {texts:?}");
        }
        // A code point is no length: no text of 31 to 33 characters comes from 32.
        assert!(
            !texts.iter().any(|t| (31..=33).contains(&t.chars().count())),
            "{texts:?}"
        );
    }

    #[test]
    fn a_code_point_name_is_read_in_its_own_scope_from_the_call_itself() {
        // Review of #2769: a sum of code points is no code point, and an `ord` assignment in a
        // nested function, a method or a function below does not reach the comparison.
        let source = "def total(s, c):\n    total = sum(ord(x) for x in s)\n    if total > 100:\n        return 1\n    def helper(x):\n        n = ord(x)\n        return n\n    n = s.count(c)\n    if n < 70:\n        return 2\n    p = (ord(c))\n    return p == 0x41\n\n\nclass Table:\n    k = ord(\"a\")\n\n    def lookup(self, c):\n        k = ord(c)\n        return k\n\n\ndef scan(c):\n    k = ord(c)\n    return k\n\n\nk = 3\nif k < 90:\n    k = 4\n";
        let c = of_source(Lang::Python, "unit.py", source).unwrap();
        for (n, r) in [
            (100, Role::Compared),
            (70, Role::Compared),
            (0x41, Role::CodePoint),
            (90, Role::Compared),
        ] {
            assert_eq!(role(&c, &Literal::Int(n)), Some(r), "{n}: {c:?}");
        }
    }

    #[test]
    fn python_negative_patterns_keep_their_sign() {
        let source = "def f(n):\n    match n:\n        case -5 | -2.5:\n            return 1\n        case 7:\n            return -3\n";
        let c = of_source(Lang::Python, "unit.py", source).unwrap();
        for (literal, r) in [
            (Literal::Int(-5), Role::Compared),
            (Literal::Float(-2.5), Role::Compared),
            (Literal::Int(7), Role::Compared),
            (Literal::Int(-3), Role::Other),
        ] {
            assert_eq!(role(&c, &literal), Some(r), "{literal:?}: {c:?}");
        }
    }

    #[test]
    fn a_large_table_is_read_in_reasonable_time() {
        let table: Vec<String> = (0..40_000).map(|n| (n * 3).to_string()).collect();
        let table = table.join(", ");
        for (language, source) in [
            (Lang::Ts, format!("const T = [{table}];")),
            (Lang::Python, format!("T = [{table}]\n")),
        ] {
            let start = std::time::Instant::now();
            let c = of_source(language, "unit", &source).unwrap();
            assert_eq!(c.found.len(), 40_000);
            let took = start.elapsed();
            assert!(took.as_secs() < 10, "{}: {took:?}", language.name());
        }
    }

    #[test]
    fn without_a_base_listed_values_still_hold() {
        let params = [("score", "number"), ("limit", "number")];
        let mut u = unit("ts", JS, &[export("grade", 4, &params)]);
        u.manifest.domain.params.insert(
            "grade".into(),
            [("limit".to_string(), vec![json!(3.0), json!(4.0)])]
                .into_iter()
                .collect(),
        );
        let found = for_export(&request(&u, &[]));
        assert!(!found.args.is_empty());
        assert!(found.args.iter().all(|a| a[1] == 3.0), "{found:?}");
        let params = [("score", "int"), ("level", "int")];
        let mut u = unit("python", PY, &[export("grade", 7, &params)]);
        u.manifest.exports[0].params[1].native_type = Some("Literal[5, 7]".into());
        let found = for_export(&request(&u, &[]));
        assert!(!found.args.is_empty());
        assert!(found.args.iter().all(|a| a[1] == 5), "{found:?}");
    }

    #[test]
    fn a_python_gap_before_an_argument_is_not_filled_with_none() {
        let params = [("score", "int"), ("step?", "int"), ("top?", "int")];
        let mut u = unit("python", PY, &[export("grade", 7, &params)]);
        let bases = [json!([4])];
        let gone = json!({ "$undefined": true });
        let found = for_export(&request(&u, &bases));
        assert!(found.args.contains(&json!([4, 1, 90])), "{found:?}");
        assert!(
            found
                .args
                .iter()
                .all(|a| !a.as_array().unwrap().contains(&gone)),
            "{found:?}"
        );
        for p in &mut u.manifest.exports[0].params[1..] {
            p.keyword_only = true;
        }
        let found = for_export(&request(&u, &bases));
        assert!(found.args.contains(&json!([4, gone, 90])), "{found:?}");
    }

    #[test]
    fn a_keyword_only_argument_is_left_out_anywhere_and_a_required_one_never() {
        let params = [("a?", "boolean"), ("b?", "boolean")];
        let mut u = unit("python", "", &[export("f", 1, &params)]);
        for p in &mut u.manifest.exports[0].params {
            p.keyword_only = true;
        }
        let calls = domain(&u).unwrap();
        assert_eq!(calls.len(), 9);
        assert!(calls.contains(&json!([{ "$undefined": true }, true])));
        let mut u = unit(
            "python",
            "",
            &[export("f", 1, &[("a", "boolean | undefined")])],
        );
        u.manifest.exports[0].params[0].keyword_only = true;
        assert!(domain(&u).unwrap_err().contains("`a`"));
    }
}
