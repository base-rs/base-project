// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

//! The `naming:check` task, which finds identifiers that abbreviate `maximum` or `minimum` to `max` or `min` in non-test Rust code.

use bake::{Error, Result};
use ra_ap_rustc_lexer::{FrontmatterAllowed, LiteralKind, TokenKind};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

/// Directories whose Rust files are tests, benchmarks, examples, fuzz targets, or build output.
const EXCLUDED_DIRECTORIES: [&str; 5] = ["benches", "examples", "fuzz", "target", "tests"];

/// Names from the Rust standard library, which callers cannot rename.
const STANDARD_NAMES: [&str; 15] = [
    "MAX_10_EXP",
    "MAX_EXP",
    "MAX_LEN_UTF16",
    "MAX_LEN_UTF8",
    "MIN_10_EXP",
    "MIN_EXP",
    "MIN_POSITIVE",
    "fetch_max",
    "fetch_min",
    "max_by",
    "max_by_key",
    "max_value",
    "min_by",
    "min_by_key",
    "min_value",
];

/// Keywords that begin an item, whose end is its closing brace or semicolon rather than a comma.
const ITEM_KEYWORDS: [&str; 17] = [
    "async",
    "const",
    "enum",
    "extern",
    "fn",
    "impl",
    "let",
    "macro_rules",
    "mod",
    "pub",
    "static",
    "struct",
    "trait",
    "type",
    "union",
    "unsafe",
    "use",
];

/// The number of uses listed for each identifier before the rest are counted.
const LOCATION_COUNT_LIMIT: usize = 10;

const ALLOW_TABLE: &str = "[workspace.metadata.bake.naming.allow]";

/// Check the Rust sources under `root`, returning a summary when no identifier abbreviates `maximum` or `minimum`, and otherwise an error that lists each one with where it is used and a suggested name.
pub(crate) fn check(root: &Path) -> Result<String> {
    let report = report(root)?;
    if report.findings.is_empty() && report.unused.is_empty() {
        return Ok(format!(
            "No identifiers abbreviate `maximum` or `minimum` in {} Rust file(s)",
            report.file_count
        ));
    }
    Err(Error::new(report.to_string()))
}

#[derive(Debug, Default, PartialEq)]
struct Configuration {
    /// Identifiers that come from outside the repository, each with the reason it is kept.
    allowed: BTreeMap<String, String>,
    /// Paths, relative to the workspace root, whose Rust files are not checked.
    excluded: Vec<PathBuf>,
}

fn configuration(root: &Path) -> Result<Configuration> {
    let path = root.join("Cargo.toml");
    let manifest = fs::read_to_string(&path)
        .map_err(|error| Error::new(format!("failed to read {}: {error}", path.display())))?;
    parse_configuration(&manifest)
        .map_err(|error| Error::new(format!("{}: {error}", path.display())))
}

fn parse_configuration(manifest: &str) -> std::result::Result<Configuration, String> {
    let document: toml_edit::DocumentMut = manifest.parse().map_err(|error| format!("{error}"))?;
    let mut configuration = Configuration::default();
    let Some(naming) = ["workspace", "metadata", "bake", "naming"]
        .iter()
        .try_fold(document.as_item(), |item, key| item.get(key))
    else {
        return Ok(configuration);
    };
    if let Some(allow) = naming.get("allow") {
        let table = allow
            .as_table_like()
            .ok_or_else(|| format!("{ALLOW_TABLE} must be a table"))?;
        for (name, reason) in table.iter() {
            let reason = reason
                .as_str()
                .map(str::trim)
                .filter(|reason| !reason.is_empty())
                .ok_or_else(|| {
                    format!("{ALLOW_TABLE} must give a reason for `{name}` as a non-empty string")
                })?;
            configuration
                .allowed
                .insert(name.to_owned(), reason.to_owned());
        }
    }
    if let Some(exclude) = naming.get("exclude") {
        let paths = exclude
            .as_array()
            .ok_or_else(|| "workspace.metadata.bake.naming.exclude must be an array".to_owned())?;
        for path in paths {
            let path = path.as_str().ok_or_else(|| {
                "workspace.metadata.bake.naming.exclude must contain path strings".to_owned()
            })?;
            configuration.excluded.push(PathBuf::from(path));
        }
    }
    Ok(configuration)
}

/// List the tracked and untracked but not ignored Rust files under `root`.
fn source_paths(root: &Path) -> Result<Vec<PathBuf>> {
    let output = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .args(["--deduplicate", "-z", "--", "*.rs"])
        .output()
        .map_err(|error| error.to_string())
        .and_then(|output| {
            if output.status.success() {
                Ok(output.stdout)
            } else {
                Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
            }
        })
        .map_err(|reason| {
            Error::new(format!(
                "failed to list Rust files in {} with `git ls-files`: {reason}",
                root.display()
            ))
        })?;
    output
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| {
            String::from_utf8(path.to_vec())
                .map(PathBuf::from)
                .map_err(|_| {
                    Error::new(format!(
                        "Rust path is not UTF-8: {}",
                        String::from_utf8_lossy(path)
                    ))
                })
        })
        .collect()
}

fn is_excluded(path: &Path, excluded: &[PathBuf]) -> bool {
    let mut directories: Vec<_> = path.components().map(Component::as_os_str).collect();
    directories.pop();
    let benchmark_results = directories
        .iter()
        .position(|name| *name == "benchmarks")
        .is_some_and(|index| directories[index..].iter().any(|name| *name == "results"));
    benchmark_results
        || directories
            .iter()
            .any(|name| EXCLUDED_DIRECTORIES.iter().any(|excluded| name == excluded))
        || excluded.iter().any(|excluded| path.starts_with(excluded))
}

#[derive(Debug)]
struct Location {
    path: PathBuf,
    line: usize,
    column: usize,
}

impl std::fmt::Display for Location {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{}:{}:{}",
            self.path.display(),
            self.line,
            self.column
        )
    }
}

#[derive(Debug)]
struct Finding {
    identifier: String,
    suggestion: String,
    locations: Vec<Location>,
}

#[derive(Debug, Default)]
struct Report {
    file_count: usize,
    findings: Vec<Finding>,
    /// Allow-list entries that match no identifier in the checked files.
    unused: Vec<String>,
}

impl std::fmt::Display for Report {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut sections = Vec::new();
        if !self.findings.is_empty() {
            let mut section = format!(
                "{} identifier(s) abbreviate `maximum` or `minimum`:\n",
                self.findings.len()
            );
            for finding in &self.findings {
                let (first, rest) = finding
                    .locations
                    .split_first()
                    .expect("each finding has a location");
                let _ = write!(
                    section,
                    "\n{first}: `{}`: {}\n",
                    finding.identifier, finding.suggestion
                );
                for location in rest.iter().take(LOCATION_COUNT_LIMIT - 1) {
                    let _ = writeln!(section, "  {location}");
                }
                if finding.locations.len() > LOCATION_COUNT_LIMIT {
                    let _ = writeln!(
                        section,
                        "  ... and {} more",
                        finding.locations.len() - LOCATION_COUNT_LIMIT
                    );
                }
            }
            section.push_str("\nRename each identifier following the numeric bound names in the base-project Conventions guide. Keep a name that comes from outside the repository, such as a libc field or a protocol's term, by adding it to ");
            section.push_str(ALLOW_TABLE);
            section.push_str(" in Cargo.toml with the reason.");
            sections.push(section);
        }
        if !self.unused.is_empty() {
            let names: Vec<_> = self.unused.iter().map(|name| format!("`{name}`")).collect();
            sections.push(format!(
                "{ALLOW_TABLE} in Cargo.toml allows {} identifier(s) that no checked file uses; remove them: {}",
                names.len(),
                names.join(", ")
            ));
        }
        formatter.write_str(&sections.join("\n\n"))
    }
}

fn report(root: &Path) -> Result<Report> {
    let paths = source_paths(root)?;
    let configuration = configuration(root)?;

    let mut scans = BTreeMap::new();
    for path in paths {
        if is_excluded(&path, &configuration.excluded) {
            continue;
        }
        let full_path = root.join(&path);
        let source = match fs::read_to_string(&full_path) {
            Ok(source) => source,
            // A tracked file deleted in the working tree has no identifiers to check.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(Error::new(format!(
                    "failed to read {}: {error}",
                    full_path.display()
                )));
            }
        };
        let scan = scan(&source);
        scans.insert(path, (source, scan));
    }

    let test_paths = test_paths(&scans);
    let mut report = Report {
        file_count: scans.len() - test_paths.len(),
        ..Report::default()
    };
    let mut allowed_and_used = HashSet::new();
    let mut findings: BTreeMap<&str, Finding> = BTreeMap::new();
    for (path, (source, scan)) in &scans {
        if test_paths.contains(path) {
            continue;
        }
        let line_starts = line_starts(source);
        for (identifier, offset) in &scan.identifiers {
            let Some(suggestion) = suggestion(identifier) else {
                continue;
            };
            if configuration.allowed.contains_key(identifier) {
                allowed_and_used.insert(identifier.as_str());
                continue;
            }
            if STANDARD_NAMES.contains(&identifier.as_str()) {
                continue;
            }
            let line = line_starts.partition_point(|start| start <= offset);
            let column = source[line_starts[line - 1]..*offset].chars().count() + 1;
            findings
                .entry(identifier)
                .or_insert_with(|| Finding {
                    identifier: identifier.clone(),
                    suggestion,
                    locations: Vec::new(),
                })
                .locations
                .push(Location {
                    path: path.clone(),
                    line,
                    column,
                });
        }
    }
    report.findings = findings.into_values().collect();
    // Files are scanned in path order and each from its start, so the first location of each identifier is its earliest.
    report.findings.sort_by(|left, right| {
        let (left, right) = (&left.locations[0], &right.locations[0]);
        (&left.path, left.line, left.column).cmp(&(&right.path, right.line, right.column))
    });
    report.unused = configuration
        .allowed
        .keys()
        .filter(|name| !allowed_and_used.contains(name.as_str()))
        .cloned()
        .collect();
    Ok(report)
}

fn line_starts(source: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(source.match_indices('\n').map(|(index, _)| index + 1))
        .collect()
}

/// Find the files that only test builds compile: those marked `#![cfg(test)]`, those declared by `#[cfg(test)] mod name;`, and the modules they declare in turn.
fn test_paths(scans: &BTreeMap<PathBuf, (String, SourceScan)>) -> BTreeSet<PathBuf> {
    let mut pending = Vec::new();
    for (path, (_, scan)) in scans {
        if scan.is_test {
            pending.push(path.clone());
        }
        for module in scan.modules.iter().filter(|module| module.is_test) {
            pending.extend(module_paths(path, module));
        }
    }
    let mut test_paths = BTreeSet::new();
    while let Some(path) = pending.pop() {
        let Some((_, scan)) = scans.get(&path) else {
            continue;
        };
        if test_paths.insert(path.clone()) {
            for module in &scan.modules {
                pending.extend(module_paths(&path, module));
            }
        }
    }
    test_paths
}

/// The files that can hold `module`, declared in the file at `path`, following the Rust reference's rules for module source paths.
fn module_paths(path: &Path, module: &ModuleDeclaration) -> Vec<PathBuf> {
    let directory = path.parent().unwrap_or(Path::new(""));
    if let Some(module_path) = &module.path {
        return vec![normalize(&directory.join(module_path))];
    }
    let file_name = path.file_name().unwrap_or_default();
    let owns_directory = ["build.rs", "lib.rs", "main.rs", "mod.rs"]
        .iter()
        .any(|name| file_name == *name)
        || directory.file_name().is_some_and(|name| name == "bin");
    let base = if owns_directory {
        directory.to_path_buf()
    } else {
        directory.join(path.file_stem().unwrap_or_default())
    };
    vec![
        base.join(format!("{}.rs", module.name)),
        base.join(&module.name).join("mod.rs"),
    ]
}

fn normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                normalized.pop();
            }
            Component::CurDir => {}
            component => normalized.push(component),
        }
    }
    normalized
}

/// Suggest names for an identifier that uses `max`, `min`, `MAX`, or `MIN` as one of its words, or return `None` when it does not.
fn suggestion(identifier: &str) -> Option<String> {
    let body = identifier.trim_start_matches('_');
    let leading = &identifier[..identifier.len() - body.len()];
    let words: Vec<&str> = body.split('_').collect();
    if words.len() < 2 {
        return None;
    }
    let index = words
        .iter()
        .position(|word| matches!(*word, "max" | "MAX" | "min" | "MIN"))?;
    let is_maximum = words[index].eq_ignore_ascii_case("max");
    let upper = !body.chars().any(char::is_lowercase);
    let (before, after) = (&words[..index], &words[index + 1..]);
    let name = |parts: &[&[&str]]| {
        let name = format!("{leading}{}", parts.concat().join("_"));
        if upper { name.to_uppercase() } else { name }
    };
    let quantity = quantity(after);
    let quantity: Vec<&str> = quantity.iter().map(String::as_str).collect();
    Some(match (is_maximum, after.is_empty()) {
        (true, false) => format!(
            "use `{}` for a limit, or `{}` for one end of a range",
            name(&[before, &quantity, &["limit"]]),
            name(&[before, &["maximum"], after]),
        ),
        (true, true) => format!(
            "use `{}` for an observed extreme, or `{}` for a limit",
            name(&[before, &["maximum"]]),
            name(&[before, &["limit"]]),
        ),
        (false, false) => format!(
            "use `{}` for one end of a range, or `{}` for a lower limit",
            name(&[before, &["minimum"], after]),
            name(&[before, &["minimum"], &quantity, &["limit"]]),
        ),
        (false, true) => format!(
            "use `{}` for an observed extreme",
            name(&[before, &["minimum"]])
        ),
    })
}

/// Name the quantity that `words` measure, using the conventions' vocabulary: `size` for bytes, `length` for a length or the bytes of a line or string, and `count` for a number of items.
fn quantity(words: &[&str]) -> Vec<String> {
    let mut quantity: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
    let Some(last) = quantity.pop() else {
        return quantity;
    };
    let last = last.to_ascii_lowercase();
    let measures_text = quantity
        .last()
        .is_some_and(|word| ["line", "string"].contains(&word.to_ascii_lowercase().as_str()));
    match last.as_str() {
        "bytes" if measures_text => quantity.push("length".to_owned()),
        "bytes" => quantity.push("size".to_owned()),
        "len" => quantity.push("length".to_owned()),
        _ if last.len() > 3
            && last.ends_with('s')
            && !["ss", "us", "is"]
                .iter()
                .any(|ending| last.ends_with(ending)) =>
        {
            let singular = match last.strip_suffix("ies") {
                Some(stem) => format!("{stem}y"),
                None => last[..last.len() - 1].to_owned(),
            };
            quantity.push(singular);
            quantity.push("count".to_owned());
        }
        _ => quantity.push(last),
    }
    quantity
}

#[derive(Debug, Default, PartialEq)]
struct ModuleDeclaration {
    name: String,
    /// The `#[path]` attribute's value, relative to the declaring file's directory.
    path: Option<String>,
    is_test: bool,
}

#[derive(Debug, Default)]
struct SourceScan {
    /// Identifiers outside test items, comments, literals, and attributes, with the byte offset of each.
    identifiers: Vec<(String, usize)>,
    /// Out-of-line `mod name;` declarations at the top level of the file.
    modules: Vec<ModuleDeclaration>,
    /// Whether the file is marked `#![cfg(test)]`.
    is_test: bool,
}

#[derive(Clone, Copy, Debug)]
struct Token<'a> {
    kind: TokenKind,
    start: usize,
    text: &'a str,
}

impl Token<'_> {
    fn is_identifier(&self, name: &str) -> bool {
        self.kind == TokenKind::Ident && self.text == name
    }
}

/// Tokenize `source` with the Rust compiler's lexer, keeping the tokens that are not whitespace, comments, or frontmatter.
fn tokens(source: &str) -> Vec<Token<'_>> {
    let mut start = ra_ap_rustc_lexer::strip_shebang(source).unwrap_or(0);
    let mut tokens = Vec::new();
    for token in ra_ap_rustc_lexer::tokenize(&source[start..], FrontmatterAllowed::Yes) {
        let end = start + token.len as usize;
        if !matches!(
            token.kind,
            TokenKind::Whitespace
                | TokenKind::LineComment { .. }
                | TokenKind::BlockComment { .. }
                | TokenKind::Frontmatter { .. }
        ) {
            tokens.push(Token {
                kind: token.kind,
                start,
                text: &source[start..end],
            });
        }
        start = end;
    }
    tokens
}

fn is_open(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::OpenParen | TokenKind::OpenBrace | TokenKind::OpenBracket
    )
}

fn is_close(kind: TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::CloseParen | TokenKind::CloseBrace | TokenKind::CloseBracket
    )
}

/// Find the index of the delimiter that closes the one at `open`, or the end of `tokens` when it is unclosed.
fn closing(tokens: &[Token<'_>], open: usize) -> usize {
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate().skip(open) {
        if is_open(token.kind) {
            depth += 1;
        } else if is_close(token.kind) {
            depth -= 1;
            if depth == 0 {
                return index;
            }
        }
    }
    tokens.len()
}

/// Find where the item, statement, field, variant, or match arm starting at `start` ends: after its closing brace or semicolon, or, for one that does not begin with an item keyword, after a comma, or before a delimiter that closes its enclosing group.
fn item_end(tokens: &[Token<'_>], start: usize) -> usize {
    let is_item =
        tokens[start].kind == TokenKind::Ident && ITEM_KEYWORDS.contains(&tokens[start].text);
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate().skip(start) {
        match token.kind {
            kind if is_open(kind) => depth += 1,
            kind if is_close(kind) => {
                if depth == 0 {
                    return index;
                }
                depth -= 1;
                if depth == 0 && kind == TokenKind::CloseBrace {
                    return index + 1;
                }
            }
            TokenKind::Semi if depth == 0 => return index + 1,
            TokenKind::Comma if depth == 0 && !is_item => return index + 1,
            _ => {}
        }
    }
    tokens.len()
}

/// Return the name token of an out-of-line module declared at `start`, as in `pub(crate) mod name;`, and the index after the declaration.
fn module_declaration<'a>(tokens: &[Token<'a>], start: usize) -> Option<(Token<'a>, usize)> {
    let mut index = start;
    if tokens[index].is_identifier("pub") {
        index += 1;
        if tokens.get(index)?.kind == TokenKind::OpenParen {
            index = closing(tokens, index) + 1;
        }
    }
    match tokens.get(index..index + 3)? {
        [keyword, name, semicolon]
            if keyword.is_identifier("mod")
                && matches!(name.kind, TokenKind::Ident | TokenKind::RawIdent)
                && semicolon.kind == TokenKind::Semi =>
        {
            Some((*name, index + 3))
        }
        _ => None,
    }
}

fn identifier_name(text: &str) -> &str {
    text.strip_prefix("r#").unwrap_or(text)
}

/// Split `tokens` at the commas outside any delimiters.
fn arguments<'a, 'b>(tokens: &'b [Token<'a>]) -> Vec<&'b [Token<'a>]> {
    let mut arguments = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    for (index, token) in tokens.iter().enumerate() {
        if is_open(token.kind) {
            depth += 1;
        } else if is_close(token.kind) {
            depth = depth.saturating_sub(1);
        } else if token.kind == TokenKind::Comma && depth == 0 {
            arguments.push(&tokens[start..index]);
            start = index + 1;
        }
    }
    arguments.push(&tokens[start..]);
    arguments
}

/// Whether a `cfg` predicate holds only in test builds: `test`, or `all(...)` with such a predicate among its arguments.
fn is_test_predicate(tokens: &[Token<'_>]) -> bool {
    match tokens {
        [only] => only.is_identifier("test"),
        [all, open, predicates @ .., close]
            if all.is_identifier("all")
                && open.kind == TokenKind::OpenParen
                && close.kind == TokenKind::CloseParen =>
        {
            arguments(predicates).into_iter().any(is_test_predicate)
        }
        _ => false,
    }
}

/// What an attribute's contents, between its brackets, mean for the check.
fn attribute(tokens: &[Token<'_>]) -> (bool, Option<String>) {
    match tokens {
        [cfg, open, predicate @ .., close]
            if cfg.is_identifier("cfg")
                && open.kind == TokenKind::OpenParen
                && close.kind == TokenKind::CloseParen =>
        {
            (is_test_predicate(predicate), None)
        }
        [path, equals, value]
            if path.is_identifier("path")
                && equals.kind == TokenKind::Eq
                && matches!(
                    value.kind,
                    TokenKind::Literal {
                        kind: LiteralKind::Str { terminated: true },
                        ..
                    }
                ) =>
        {
            (false, Some(value.text[1..value.text.len() - 1].to_owned()))
        }
        _ => (false, None),
    }
}

/// Collect the identifiers of non-test code in `source`, and its module declarations.
fn scan(source: &str) -> SourceScan {
    let tokens = tokens(source);
    let mut scan = SourceScan::default();
    let mut depth = 0usize;
    let mut is_test_item = false;
    let mut module_path = None;
    let mut index = 0;
    while let Some(token) = tokens.get(index) {
        let inner = tokens.get(index + 1).map(|token| token.kind) == Some(TokenKind::Bang);
        let open = index + 1 + usize::from(inner);
        if token.kind == TokenKind::Pound
            && tokens.get(open).map(|token| token.kind) == Some(TokenKind::OpenBracket)
        {
            let close = closing(&tokens, open);
            let (is_test, path) = attribute(&tokens[open + 1..close]);
            if inner {
                scan.is_test |= is_test && depth == 0;
            } else {
                is_test_item |= is_test;
                module_path = path.or(module_path);
            }
            index = close + 1;
            continue;
        }
        let module = (depth == 0 || is_test_item)
            .then(|| module_declaration(&tokens, index))
            .flatten();
        if let Some((name, end)) = module {
            scan.modules.push(ModuleDeclaration {
                name: identifier_name(name.text).to_owned(),
                path: module_path.take(),
                is_test: is_test_item,
            });
            if !is_test_item {
                scan.identifiers
                    .push((identifier_name(name.text).to_owned(), name.start));
            }
            is_test_item = false;
            index = end;
            continue;
        }
        if is_test_item {
            is_test_item = false;
            module_path = None;
            index = item_end(&tokens, index);
            continue;
        }
        match token.kind {
            kind if is_open(kind) => depth += 1,
            kind if is_close(kind) => depth = depth.saturating_sub(1),
            TokenKind::Ident | TokenKind::RawIdent => scan
                .identifiers
                .push((identifier_name(token.text).to_owned(), token.start)),
            _ => {}
        }
        if matches!(
            token.kind,
            TokenKind::Semi | TokenKind::OpenBrace | TokenKind::CloseBrace
        ) {
            module_path = None;
        }
        index += 1;
    }
    scan
}

#[cfg(test)]
#[path = "naming_tests.rs"]
mod tests;
