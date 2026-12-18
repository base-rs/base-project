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

/// Directories whose Rust files are tests, benchmarks, examples, fuzz targets, or build output, wherever they appear.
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

/// Keywords that begin an item ending at its closing brace or semicolon.
const ITEM_KEYWORDS: [&str; 10] = [
    "async",
    "enum",
    "extern",
    "fn",
    "impl",
    "macro_rules",
    "struct",
    "trait",
    "union",
    "unsafe",
];

/// Keywords that begin a declaration or statement ending only at its semicolon.
const STATEMENT_KEYWORDS: [&str; 5] = ["const", "let", "static", "type", "use"];

/// Prefixes of x86 architecture intrinsics, such as `_mm_max_epu8`.
const INTRINSIC_PREFIXES: [&str; 3] = ["_mm_", "_mm256_", "_mm512_"];

/// Plurals whose singular the ending rules would get wrong.
const IRREGULAR_PLURALS: [(&str, &str); 7] = [
    ("aliases", "alias"),
    ("biases", "bias"),
    ("buses", "bus"),
    ("caches", "cache"),
    ("niches", "niche"),
    ("statuses", "status"),
    ("tranches", "tranche"),
];

/// Plural-looking words that do not name a count of items.
const SINGULAR_WORDS: [&str; 2] = ["series", "species"];

/// The number of uses listed for each identifier before the rest are counted.
const LOCATION_COUNT_LIMIT: usize = 10;

const NAMING_TABLE: &str = "[workspace.metadata.bake.naming]";
const ALLOW_TABLE: &str = "[workspace.metadata.bake.naming.allow]";

/// Check the Rust sources under `root`, returning a summary when no identifier abbreviates `maximum` or `minimum`, and otherwise an error that lists each one with where it is used and a suggested name.
pub(crate) fn check(root: &Path) -> Result<String> {
    let report = report(root)?;
    if report.findings.is_empty()
        && report.unused_names.is_empty()
        && report.unused_paths.is_empty()
    {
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

fn table_item<'a>(item: &'a toml_edit::Item, keys: &[&str]) -> Option<&'a toml_edit::Item> {
    keys.iter().try_fold(item, |item, key| item.get(key))
}

fn parse_configuration(manifest: &str) -> std::result::Result<Configuration, String> {
    let document: toml_edit::DocumentMut = manifest.parse().map_err(|error| format!("{error}"))?;
    let mut configuration = Configuration::default();
    if table_item(
        document.as_item(),
        &["package", "metadata", "bake", "naming"],
    )
    .is_some()
    {
        return Err(format!(
            "configure the naming check in {NAMING_TABLE}, not [package.metadata.bake.naming]"
        ));
    }
    let Some(naming) = table_item(
        document.as_item(),
        &["workspace", "metadata", "bake", "naming"],
    ) else {
        return Ok(configuration);
    };
    let naming = naming
        .as_table_like()
        .ok_or_else(|| format!("{NAMING_TABLE} must be a table"))?;
    for (key, value) in naming.iter() {
        match key {
            "allow" => {
                let table = value
                    .as_table_like()
                    .ok_or_else(|| format!("{ALLOW_TABLE} must be a table"))?;
                for (name, reason) in table.iter() {
                    let reason = reason
                        .as_str()
                        .map(str::trim)
                        .filter(|reason| !reason.is_empty())
                        .ok_or_else(|| {
                            format!(
                                "{ALLOW_TABLE} must give a reason for `{name}` as a non-empty string"
                            )
                        })?;
                    if suggestion(name).is_none() || is_standard(name) {
                        return Err(format!(
                            "{ALLOW_TABLE} lists `{name}`, which the check does not flag; remove it"
                        ));
                    }
                    configuration
                        .allowed
                        .insert(name.to_owned(), reason.to_owned());
                }
            }
            "exclude" => {
                let paths = value
                    .as_array()
                    .ok_or_else(|| format!("`exclude` in {NAMING_TABLE} must be an array"))?;
                for path in paths {
                    let path = path.as_str().ok_or_else(|| {
                        format!("`exclude` in {NAMING_TABLE} must contain path strings")
                    })?;
                    let relative = relative_path(Path::new(path)).ok_or_else(|| {
                        format!(
                            "`exclude` in {NAMING_TABLE} lists `{path}`, which is not a path inside the workspace"
                        )
                    })?;
                    configuration.excluded.push(relative);
                }
            }
            key => {
                return Err(format!(
                    "{NAMING_TABLE} has an unknown key `{key}`; use `allow` or `exclude`"
                ));
            }
        }
    }
    Ok(configuration)
}

/// Normalize a path relative to the workspace root, or return `None` when it is absolute, empty, or leaves the root.
fn relative_path(path: &Path) -> Option<PathBuf> {
    let mut relative = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(name) => relative.push(name),
            Component::CurDir => {}
            Component::ParentDir if relative.pop() => {}
            _ => return None,
        }
    }
    (!relative.as_os_str().is_empty()).then_some(relative)
}

/// A Rust file listed by Git, with whether its path is valid UTF-8; an invalid path is kept in lossy form so that it can still be excluded.
struct SourcePath {
    path: PathBuf,
    is_utf8: bool,
}

/// List the tracked and untracked but not ignored Rust files under `root`.
fn source_paths(root: &Path) -> Result<Vec<SourcePath>> {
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
    Ok(output
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| SourcePath {
            path: PathBuf::from(String::from_utf8_lossy(path).into_owned()),
            is_utf8: std::str::from_utf8(path).is_ok(),
        })
        .collect())
}

/// Whether `path` is under a test, benchmark, example, fuzz, or build directory, or benchmark results; the configured exclusions are checked separately.
fn is_excluded(path: &Path) -> bool {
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
    unused_names: Vec<String>,
    /// Excluded paths that match no Rust file.
    unused_paths: Vec<PathBuf>,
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
        if !self.unused_names.is_empty() {
            let names: Vec<_> = self
                .unused_names
                .iter()
                .map(|name| format!("`{name}`"))
                .collect();
            sections.push(format!(
                "{ALLOW_TABLE} in Cargo.toml allows {} identifier(s) that no checked file uses; remove them: {}",
                names.len(),
                names.join(", ")
            ));
        }
        if !self.unused_paths.is_empty() {
            let paths: Vec<_> = self
                .unused_paths
                .iter()
                .map(|path| format!("`{}`", path.display()))
                .collect();
            sections.push(format!(
                "`exclude` in {NAMING_TABLE} in Cargo.toml lists {} path(s) that match no Rust file; remove them: {}",
                paths.len(),
                paths.join(", ")
            ));
        }
        formatter.write_str(&sections.join("\n\n"))
    }
}

fn report(root: &Path) -> Result<Report> {
    let paths = source_paths(root)?;
    let configuration = configuration(root)?;

    let mut used_exclusions = HashSet::new();
    let mut scans = BTreeMap::new();
    for SourcePath { path, is_utf8 } in paths {
        let mut is_configured_exclusion = false;
        for exclusion in &configuration.excluded {
            if path.starts_with(exclusion) {
                used_exclusions.insert(exclusion);
                is_configured_exclusion = true;
            }
        }
        if is_configured_exclusion || is_excluded(&path) {
            continue;
        }
        if !is_utf8 {
            return Err(Error::new(format!(
                "Rust path is not UTF-8: {}",
                path.display()
            )));
        }
        let full_path = root.join(&path);
        // A tracked file deleted in the working tree has no identifiers to check, and a symbolic link is skipped: its target is checked itself when it is a Rust file in the repository.
        let is_file =
            fs::symlink_metadata(&full_path).is_ok_and(|metadata| metadata.file_type().is_file());
        if !is_file {
            continue;
        }
        let source = fs::read_to_string(&full_path).map_err(|error| {
            Error::new(format!("failed to read {}: {error}", full_path.display()))
        })?;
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
            if is_standard(identifier) {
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
    report.unused_names = configuration
        .allowed
        .keys()
        .filter(|name| !allowed_and_used.contains(name.as_str()))
        .cloned()
        .collect();
    report.unused_paths = configuration
        .excluded
        .iter()
        .filter(|path| !used_exclusions.contains(path))
        .cloned()
        .collect();
    Ok(report)
}

fn line_starts(source: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(source.match_indices('\n').map(|(index, _)| index + 1))
        .collect()
}

/// Find the files that only test builds compile: those marked `#![cfg(test)]`, those declared by a module that only test builds compile, and the modules they declare in turn.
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
    let base = module
        .inline
        .iter()
        .fold(base, |base, inline| base.join(inline));
    match &module.path {
        // A path attribute outside inline modules is relative to the declaring file's directory; within them, to the directory their names form.
        Some(module_path) if module.inline.is_empty() => {
            vec![normalize(&directory.join(module_path))]
        }
        Some(module_path) => vec![normalize(&base.join(module_path))],
        None => vec![
            base.join(format!("{}.rs", module.name)),
            base.join(&module.name).join("mod.rs"),
        ],
    }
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

/// Whether `identifier` is a name from the Rust standard library that the check accepts.
fn is_standard(identifier: &str) -> bool {
    STANDARD_NAMES.contains(&identifier)
        || INTRINSIC_PREFIXES
            .iter()
            .any(|prefix| identifier.starts_with(prefix))
}

fn is_abbreviation(word: &str) -> bool {
    matches!(word, "max" | "MAX" | "min" | "MIN")
}

/// Spell out an abbreviated `max` or `min` word.
fn spelled_out(word: &str) -> &str {
    match word {
        "max" | "MAX" => "maximum",
        "min" | "MIN" => "minimum",
        word => word,
    }
}

/// Suggest names for an identifier that uses `max`, `min`, `MAX`, or `MIN` as one of its underscore-separated words, or return `None` when it does not.
fn suggestion(identifier: &str) -> Option<String> {
    let start = identifier.trim_start_matches('_');
    let leading = &identifier[..identifier.len() - start.len()];
    let body = start.trim_end_matches('_');
    let trailing = &start[body.len()..];
    let words: Vec<&str> = body.split('_').filter(|word| !word.is_empty()).collect();
    if words.len() < 2 {
        return None;
    }
    let index = words.iter().position(|word| is_abbreviation(word))?;
    let is_maximum = words[index].eq_ignore_ascii_case("max");
    let upper = !body.chars().any(char::is_lowercase);
    let before: Vec<&str> = words[..index]
        .iter()
        .map(|word| spelled_out(word))
        .collect();
    let after: Vec<&str> = words[index + 1..]
        .iter()
        .map(|word| spelled_out(word))
        .collect();
    let name = |parts: &[&[&str]]| {
        let name = format!("{leading}{}{trailing}", parts.concat().join("_"));
        if upper { name.to_uppercase() } else { name }
    };
    let quantity = quantity(&after);
    let quantity: Vec<&str> = quantity.iter().map(String::as_str).collect();
    Some(match (is_maximum, after.is_empty()) {
        (true, false) => format!(
            "use `{}` for a limit, or `{}` for one end of a range",
            name(&[&before, &quantity, &["limit"]]),
            name(&[&before, &["maximum"], &after]),
        ),
        (true, true) => format!(
            "use `{}` for an observed extreme, or `{}` for a limit",
            name(&[&before, &["maximum"]]),
            name(&[&before, &["limit"]]),
        ),
        (false, false) => format!(
            "use `{}` for one end of a range, or `{}` for a lower limit",
            name(&[&before, &["minimum"], &after]),
            name(&[&before, &["minimum"], &quantity, &["limit"]]),
        ),
        (false, true) => format!(
            "use `{}` for an observed extreme",
            name(&[&before, &["minimum"]])
        ),
    })
}

/// Plurals that name the elements of a line, string, or queue, rather than
/// other things it has, such as a queue's workers.
const SEQUENCE_ELEMENTS: [&str; 5] = ["chars", "characters", "elements", "entries", "items"];

/// Name the quantity that `words` measure, using the conventions' vocabulary: `size` for bytes, `length` for the number of elements in a sequence, and `count` for a number of items that do not form one. `len`, the bytes of a line or string, and the elements of a line, string, or queue named by a plural such as `queue_entries` or `line_chars` are a length; other bytes, such as a queue's, are a size, and other plurals, such as `queue_workers`, are a count.
fn quantity(words: &[&str]) -> Vec<String> {
    let mut quantity: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
    let Some(last) = quantity.pop() else {
        return quantity;
    };
    let last = last.to_ascii_lowercase();
    let previous = quantity.last().map(|word| word.to_ascii_lowercase());
    // A line or string is a sequence of bytes, so its bytes are its length.
    let is_text = previous
        .as_deref()
        .is_some_and(|word| ["line", "string"].contains(&word));
    let is_sequence = is_text || previous.as_deref() == Some("queue");
    let is_plural = last.len() > 3
        && last.ends_with('s')
        && !["ss", "us", "is", "as"]
            .iter()
            .any(|ending| last.ends_with(ending))
        && !SINGULAR_WORDS.contains(&last.as_str());
    match last.as_str() {
        "bytes" if is_text => quantity.push("length".to_owned()),
        "bytes" => quantity.push("size".to_owned()),
        "len" => quantity.push("length".to_owned()),
        _ if is_sequence && SEQUENCE_ELEMENTS.contains(&last.as_str()) => {
            quantity.push("length".to_owned());
        }
        _ if is_plural => {
            let irregular = IRREGULAR_PLURALS
                .iter()
                .find(|(plural, _)| *plural == last)
                .map(|(_, singular)| (*singular).to_owned());
            let singular = if let Some(singular) = irregular {
                singular
            } else if let Some(stem) = last.strip_suffix("ies") {
                format!("{stem}y")
            } else if ["ches", "shes", "sses", "xes"]
                .iter()
                .any(|ending| last.ends_with(ending))
            {
                last[..last.len() - 2].to_owned()
            } else {
                last[..last.len() - 1].to_owned()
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
    /// The names of the inline modules that enclose the declaration.
    inline: Vec<String>,
    /// The `#[path]` attribute's value.
    path: Option<String>,
    is_test: bool,
}

#[derive(Debug, Default)]
struct SourceScan {
    /// Identifiers outside test code, comments, literals, and attributes, with the byte offset of each.
    identifiers: Vec<(String, usize)>,
    /// Out-of-line `mod name;` declarations at module level, including within inline modules.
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

/// The index after a `pub` or `pub(...)` visibility at `start`, or `start` when there is none.
fn after_visibility(tokens: &[Token<'_>], start: usize) -> usize {
    if !tokens[start].is_identifier("pub") {
        return start;
    }
    match tokens.get(start + 1) {
        Some(token) if token.kind == TokenKind::OpenParen => closing(tokens, start + 1) + 1,
        _ => start + 1,
    }
}

/// Whether `token`, following a closing brace, continues the expression the brace ended; `else` does only when the code has an `if` of its own, unlike a `cfg_if!` branch.
fn continues_expression(token: Option<&Token<'_>>, has_if: bool) -> bool {
    token.is_some_and(|token| {
        matches!(
            token.kind,
            TokenKind::Dot
                | TokenKind::Question
                | TokenKind::Plus
                | TokenKind::Slash
                | TokenKind::Percent
                | TokenKind::Caret
                | TokenKind::Or
                | TokenKind::Eq
                | TokenKind::Lt
                | TokenKind::Gt
        ) || (has_if && token.is_identifier("else"))
            || token.is_identifier("as")
    })
}

#[derive(Clone, Copy, PartialEq)]
enum ItemShape {
    /// An item that ends at its closing brace or semicolon.
    Item,
    /// A declaration or statement that ends at its semicolon.
    Statement,
    /// A generic parameter, which ends at a comma or the closing angle bracket.
    GenericParameter,
    /// A field, variant, match arm, or expression, which ends at a comma, a semicolon, or the end of a block that the next token does not continue.
    Expression,
}

/// Find where the code starting at `start` that an attribute applies to ends, given the kind of the token before the attribute.
fn item_end(tokens: &[Token<'_>], start: usize, previous: Option<TokenKind>) -> usize {
    let keyword_index = after_visibility(tokens, start);
    let word = |index: usize| {
        tokens
            .get(index)
            .filter(|token| token.kind == TokenKind::Ident)
            .map(|token| token.text)
    };
    let keyword = word(keyword_index);
    // A `const fn` or `const unsafe fn` is an item, as is a `const { ... }` block.
    let is_const_item = keyword == Some("const")
        && (word(keyword_index + 1).is_some_and(|next| ITEM_KEYWORDS.contains(&next))
            || tokens
                .get(keyword_index + 1)
                .is_some_and(|next| next.kind == TokenKind::OpenBrace));
    let shape = match keyword {
        // A comma also separates fields and match arms, so only a `const` parameter is recognized after one; after `<`, any attributed code is a generic parameter.
        _ if previous == Some(TokenKind::Lt) => ItemShape::GenericParameter,
        Some("const") if previous == Some(TokenKind::Comma) => ItemShape::GenericParameter,
        _ if is_const_item => ItemShape::Item,
        Some(keyword) if STATEMENT_KEYWORDS.contains(&keyword) => ItemShape::Statement,
        Some(keyword) if ITEM_KEYWORDS.contains(&keyword) => ItemShape::Item,
        _ => ItemShape::Expression,
    };
    let mut depth = 0usize;
    let mut has_if = false;
    for (index, token) in tokens.iter().enumerate().skip(start) {
        has_if |= depth == 0 && token.is_identifier("if");
        match token.kind {
            kind if is_open(kind) => depth += 1,
            kind if is_close(kind) => {
                if depth == 0 {
                    return index;
                }
                depth -= 1;
                let ends = match shape {
                    ItemShape::Item => true,
                    ItemShape::Expression => !continues_expression(tokens.get(index + 1), has_if),
                    ItemShape::Statement | ItemShape::GenericParameter => false,
                };
                if depth == 0 && kind == TokenKind::CloseBrace && ends {
                    return index + 1;
                }
            }
            TokenKind::Semi if depth == 0 => return index + 1,
            TokenKind::Comma
                if depth == 0
                    && matches!(shape, ItemShape::Expression | ItemShape::GenericParameter) =>
            {
                return index + 1;
            }
            TokenKind::Gt if depth == 0 && shape == ItemShape::GenericParameter => return index,
            _ => {}
        }
    }
    tokens.len()
}

/// A module item: `mod name;` or the opening of `mod name { ... }`.
enum ModuleItem<'a> {
    /// An out-of-line module, with the index after its semicolon.
    OutOfLine(Token<'a>, usize),
    /// An inline module, with the index of its opening brace.
    Inline(Token<'a>, usize),
}

/// Recognize a module item, with an optional visibility, at `start`.
fn module_item<'a>(tokens: &[Token<'a>], start: usize) -> Option<ModuleItem<'a>> {
    let index = after_visibility(tokens, start);
    match tokens.get(index..index + 3)? {
        [keyword, name, next]
            if keyword.is_identifier("mod")
                && matches!(name.kind, TokenKind::Ident | TokenKind::RawIdent) =>
        {
            match next.kind {
                TokenKind::Semi => Some(ModuleItem::OutOfLine(*name, index + 3)),
                TokenKind::OpenBrace => Some(ModuleItem::Inline(*name, index + 2)),
                _ => None,
            }
        }
        _ => None,
    }
}

fn identifier_name(text: &str) -> &str {
    text.strip_prefix("r#").unwrap_or(text)
}

/// Split `tokens` at the commas outside any delimiters, dropping empty arguments such as the one after a trailing comma.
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
    arguments.retain(|argument| !argument.is_empty());
    arguments
}

/// Whether the `cfg` predicate in `tokens` holds only in test builds: `test`, `all(...)` with such a predicate among its arguments, or `any(...)` whose arguments are all such predicates.
fn is_test_predicate(tokens: &[Token<'_>]) -> bool {
    match tokens {
        [only] => only.is_identifier("test"),
        [operator, open, predicates @ .., close]
            if open.kind == TokenKind::OpenParen && close.kind == TokenKind::CloseParen =>
        {
            let predicates = arguments(predicates);
            if operator.is_identifier("all") {
                predicates.into_iter().any(is_test_predicate)
            } else if operator.is_identifier("any") {
                !predicates.is_empty() && predicates.into_iter().all(is_test_predicate)
            } else {
                false
            }
        }
        _ => false,
    }
}

/// What an attribute means for the check.
#[derive(Debug, Default, PartialEq)]
struct Attribute {
    /// Whether the attribute limits what it applies to to test builds, as `#[cfg(test)]`, `#[test]`, and `#[bench]` do.
    is_test: bool,
    /// The value of a `#[path = "..."]` attribute.
    path: Option<String>,
}

/// Interpret an attribute's contents, between its brackets.
fn attribute(tokens: &[Token<'_>]) -> Attribute {
    match tokens {
        [cfg, open, predicate @ .., close]
            if cfg.is_identifier("cfg")
                && open.kind == TokenKind::OpenParen
                && close.kind == TokenKind::CloseParen =>
        {
            Attribute {
                is_test: matches!(arguments(predicate).as_slice(), [only] if is_test_predicate(only)),
                path: None,
            }
        }
        [path, equals, value] if path.is_identifier("path") && equals.kind == TokenKind::Eq => {
            Attribute {
                is_test: false,
                path: string_literal(value),
            }
        }
        _ => {
            // A test or benchmark attribute, such as `#[test]` or `#[tokio::test(flavor = "multi_thread")]`: a path whose last segment is `test` or `bench`, optionally followed by arguments.
            let path_length = tokens
                .iter()
                .position(|token| token.kind == TokenKind::OpenParen)
                .unwrap_or(tokens.len());
            let is_path = tokens[..path_length]
                .iter()
                .all(|token| matches!(token.kind, TokenKind::Ident | TokenKind::Colon));
            let is_test = is_path
                && tokens[..path_length]
                    .last()
                    .is_some_and(|last| last.is_identifier("test") || last.is_identifier("bench"));
            Attribute {
                is_test,
                path: None,
            }
        }
    }
}

/// The value of a terminated, unprefixed, unsuffixed string literal, plain or raw, without processing escapes.
fn string_literal(token: &Token<'_>) -> Option<String> {
    match token.kind {
        TokenKind::Literal { suffix_start, .. } if suffix_start as usize != token.text.len() => {
            None
        }
        TokenKind::Literal {
            kind: LiteralKind::Str { terminated: true },
            ..
        } => Some(token.text[1..token.text.len() - 1].to_owned()),
        TokenKind::Literal {
            kind: LiteralKind::RawStr {
                n_hashes: Some(hashes),
            },
            ..
        } => {
            let hashes = usize::from(hashes);
            Some(token.text[2 + hashes..token.text.len() - 1 - hashes].to_owned())
        }
        _ => None,
    }
}

/// An inline module being scanned.
struct InlineModule {
    name: String,
    /// The brace depth of the module's contents.
    depth: usize,
    is_test: bool,
}

/// Attributes waiting for the code they apply to.
#[derive(Default)]
struct PendingAttributes {
    is_test: bool,
    path: Option<String>,
    /// The kind of the token before the first of the attributes.
    previous: Option<TokenKind>,
    /// Whether an outer attribute has been read since the last code token.
    started: bool,
}

/// Collect the identifiers of non-test code in `source`, and its module declarations.
fn scan(source: &str) -> SourceScan {
    let tokens = tokens(source);
    let mut scan = SourceScan::default();
    let mut depth = 0usize;
    let mut modules: Vec<InlineModule> = Vec::new();
    let mut pending = PendingAttributes::default();
    let mut index = 0;
    while let Some(token) = tokens.get(index) {
        let in_test = scan.is_test || modules.iter().any(|module| module.is_test);
        let module_depth = modules.last().map_or(0, |module| module.depth);

        let inner = tokens.get(index + 1).map(|token| token.kind) == Some(TokenKind::Bang);
        let open = index + 1 + usize::from(inner);
        if token.kind == TokenKind::Pound
            && tokens.get(open).map(|token| token.kind) == Some(TokenKind::OpenBracket)
        {
            let close = closing(&tokens, open);
            let attribute = attribute(&tokens[open + 1..close]);
            if inner {
                if attribute.is_test && depth == module_depth {
                    match modules.last_mut() {
                        Some(module) => module.is_test = true,
                        None => scan.is_test = true,
                    }
                }
            } else {
                if !pending.started {
                    pending.previous = index.checked_sub(1).map(|previous| tokens[previous].kind);
                    pending.started = true;
                }
                pending.is_test |= attribute.is_test;
                pending.path = attribute.path.or(pending.path);
            }
            index = close + 1;
            continue;
        }

        if depth == module_depth
            && let Some(item) = module_item(&tokens, index)
        {
            let is_test = in_test || pending.is_test;
            let (name, next) = match item {
                ModuleItem::OutOfLine(name, end) => {
                    scan.modules.push(ModuleDeclaration {
                        name: identifier_name(name.text).to_owned(),
                        inline: modules.iter().map(|module| module.name.clone()).collect(),
                        path: pending.path.take(),
                        is_test,
                    });
                    (name, end)
                }
                ModuleItem::Inline(name, open) => {
                    depth += 1;
                    modules.push(InlineModule {
                        name: identifier_name(name.text).to_owned(),
                        depth,
                        is_test,
                    });
                    (name, open + 1)
                }
            };
            if !is_test {
                scan.identifiers
                    .push((identifier_name(name.text).to_owned(), name.start));
            }
            pending = PendingAttributes::default();
            index = next;
            continue;
        }

        if pending.is_test && !in_test {
            index = item_end(&tokens, index, pending.previous);
            pending = PendingAttributes::default();
            continue;
        }
        pending.is_test = false;
        pending.started = false;

        match token.kind {
            kind if is_open(kind) => depth += 1,
            kind if is_close(kind) => {
                depth = depth.saturating_sub(1);
                while modules.last().is_some_and(|module| module.depth > depth) {
                    modules.pop();
                }
            }
            TokenKind::Ident | TokenKind::RawIdent if !in_test => scan
                .identifiers
                .push((identifier_name(token.text).to_owned(), token.start)),
            _ => {}
        }
        if matches!(
            token.kind,
            TokenKind::Semi | TokenKind::OpenBrace | TokenKind::CloseBrace
        ) {
            pending.path = None;
        }
        index += 1;
    }
    scan
}

#[cfg(test)]
#[path = "naming_tests.rs"]
mod tests;
