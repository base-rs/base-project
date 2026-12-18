// Released under the MIT License.
// Copyright, 2026, by Samuel Williams.

use super::*;
use std::process::Command;

fn identifiers(source: &str) -> Vec<String> {
    scan(source)
        .identifiers
        .into_iter()
        .map(|(identifier, _)| identifier)
        .collect()
}

fn module(name: &str, path: Option<&str>, is_test: bool) -> ModuleDeclaration {
    ModuleDeclaration {
        name: name.to_owned(),
        inline: Vec::new(),
        path: path.map(str::to_owned),
        is_test,
    }
}

fn inline_module(
    inline: &[&str],
    name: &str,
    path: Option<&str>,
    is_test: bool,
) -> ModuleDeclaration {
    ModuleDeclaration {
        inline: inline.iter().map(|name| (*name).to_owned()).collect(),
        ..module(name, path, is_test)
    }
}

fn flagged(source: &str) -> Vec<String> {
    identifiers(source)
        .into_iter()
        .filter(|identifier| suggestion(identifier).is_some())
        .collect()
}

struct Repository {
    directory: tempfile::TempDir,
}

impl Repository {
    fn new(manifest: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let status = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(directory.path())
            .status()
            .unwrap();
        assert!(status.success());
        let repository = Self { directory };
        repository.write("Cargo.toml", manifest);
        repository
    }

    fn root(&self) -> &Path {
        self.directory.path()
    }

    fn write(&self, path: &str, contents: &str) {
        let path = self.root().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn add(&self, path: &str) {
        let status = Command::new("git")
            .args(["add", "--", path])
            .current_dir(self.root())
            .status()
            .unwrap();
        assert!(status.success());
    }
}

const MANIFEST: &str = "[package]\nname = 'fixture'\nversion = '0.1.0'\n";

#[test]
fn suggests_limits_and_range_ends_for_maximum_prefixes() {
    assert_eq!(
        suggestion("max_fields").unwrap(),
        "use `field_count_limit` for a limit, or `maximum_fields` for one end of a range"
    );
    assert_eq!(
        suggestion("max_head_bytes").unwrap(),
        "use `head_size_limit` for a limit, or `maximum_head_bytes` for one end of a range"
    );
    assert_eq!(
        suggestion("max_chunk_line_bytes").unwrap(),
        "use `chunk_line_length_limit` for a limit, or `maximum_chunk_line_bytes` for one end of a range"
    );
    assert_eq!(
        suggestion("MAX_STRING_BYTES").unwrap(),
        "use `STRING_LENGTH_LIMIT` for a limit, or `MAXIMUM_STRING_BYTES` for one end of a range"
    );
    assert_eq!(
        suggestion("max_len").unwrap(),
        "use `length_limit` for a limit, or `maximum_len` for one end of a range"
    );
    assert_eq!(
        suggestion("max_line_chars").unwrap(),
        "use `line_length_limit` for a limit, or `maximum_line_chars` for one end of a range"
    );
    assert_eq!(
        suggestion("MAX_QUEUE_ENTRIES").unwrap(),
        "use `QUEUE_LENGTH_LIMIT` for a limit, or `MAXIMUM_QUEUE_ENTRIES` for one end of a range"
    );
    assert_eq!(
        suggestion("max_blocking_operation_queue_items").unwrap(),
        "use `blocking_operation_queue_length_limit` for a limit, or `maximum_blocking_operation_queue_items` for one end of a range"
    );
    assert_eq!(
        suggestion("max_queue_workers").unwrap(),
        "use `queue_worker_count_limit` for a limit, or `maximum_queue_workers` for one end of a range"
    );
    assert_eq!(
        suggestion("max_queue_bytes").unwrap(),
        "use `queue_size_limit` for a limit, or `maximum_queue_bytes` for one end of a range"
    );
    assert_eq!(
        suggestion("MAX_ENTRIES").unwrap(),
        "use `ENTRY_COUNT_LIMIT` for a limit, or `MAXIMUM_ENTRIES` for one end of a range"
    );
    assert_eq!(
        suggestion("DEFAULT_MAX_STATUS").unwrap(),
        "use `DEFAULT_STATUS_LIMIT` for a limit, or `DEFAULT_MAXIMUM_STATUS` for one end of a range"
    );
    assert_eq!(
        suggestion("_max_delay").unwrap(),
        "use `_delay_limit` for a limit, or `_maximum_delay` for one end of a range"
    );
}

#[test]
fn suggests_observed_extremes_for_suffixes() {
    assert_eq!(
        suggestion("latency_max").unwrap(),
        "use `latency_maximum` for an observed extreme, or `latency_limit` for a limit"
    );
    assert_eq!(
        suggestion("SIZE_MAX").unwrap(),
        "use `SIZE_MAXIMUM` for an observed extreme, or `SIZE_LIMIT` for a limit"
    );
    assert_eq!(
        suggestion("latency_min").unwrap(),
        "use `latency_minimum` for an observed extreme"
    );
}

#[test]
fn suggests_spelled_out_minimum_prefixes() {
    assert_eq!(
        suggestion("min_level").unwrap(),
        "use `minimum_level` for one end of a range, or `minimum_level_limit` for a lower limit"
    );
    assert_eq!(
        suggestion("MIN_BYTES").unwrap(),
        "use `MINIMUM_BYTES` for one end of a range, or `MINIMUM_SIZE_LIMIT` for a lower limit"
    );
}

#[test]
fn spells_out_every_abbreviation_and_keeps_surrounding_underscores() {
    assert_eq!(
        suggestion("MIN_MAX_SIZE").unwrap(),
        "use `MINIMUM_MAXIMUM_SIZE` for one end of a range, or `MINIMUM_MAXIMUM_SIZE_LIMIT` for a lower limit"
    );
    assert_eq!(
        suggestion("MAX_MIN_GAP").unwrap(),
        "use `MINIMUM_GAP_LIMIT` for a limit, or `MAXIMUM_MINIMUM_GAP` for one end of a range"
    );
    assert_eq!(
        suggestion("yes_max_").unwrap(),
        "use `yes_maximum_` for an observed extreme, or `yes_limit_` for a limit"
    );
    assert_eq!(
        suggestion("max__a").unwrap(),
        "use `a_limit` for a limit, or `maximum_a` for one end of a range"
    );
}

#[test]
fn counts_only_plural_words() {
    for (name, limit) in [
        ("max_series", "series_limit"),
        ("max_alias", "alias_limit"),
        ("max_bias", "bias_limit"),
        ("max_class", "class_limit"),
        ("max_status", "status_limit"),
        ("max_axis", "axis_limit"),
        ("max_bus", "bus_limit"),
        ("max_matches", "match_count_limit"),
        ("max_boxes", "box_count_limit"),
        ("max_addresses", "address_count_limit"),
        ("max_wishes", "wish_count_limit"),
        ("max_caches", "cache_count_limit"),
        ("MAX_NICHES", "NICHE_COUNT_LIMIT"),
        ("max_aliases", "alias_count_limit"),
        ("max_statuses", "status_count_limit"),
    ] {
        assert!(
            suggestion(name).unwrap().contains(&format!("`{limit}`")),
            "{name}"
        );
    }
}

#[test]
fn ignores_names_without_a_max_or_min_word() {
    for name in [
        "max",
        "MAX",
        "_max",
        "max_",
        "__max__",
        "maximum_level",
        "minute_count",
        "maxim_x",
        "admin_name",
    ] {
        assert_eq!(suggestion(name), None, "{name}");
    }
}

#[test]
fn quantity_of_nothing_is_empty() {
    assert!(quantity(&[]).is_empty());
}

#[test]
fn scans_identifiers_but_not_comments_literals_or_attributes() {
    let source = r##"#!/usr/bin/env run-cargo-script
// max_comment
/* max_block */
/// max_documentation
#[expect(clippy::min_ident_chars, reason = "max_reason")]
fn max_function(r#min_raw: u8) -> &'static str {
    let text = "max_string";
    let raw = r#"min_raw_string"#;
    'max_label: loop { break 'max_label; }
    text
}
"##;
    let identifiers = identifiers(source);
    assert_eq!(
        identifiers,
        [
            "fn",
            "max_function",
            "min_raw",
            "u8",
            "str",
            "let",
            "text",
            "let",
            "raw",
            "loop",
            "break",
            "text"
        ]
    );
}

#[test]
fn records_identifier_offsets() {
    let scan = scan("fn a() {}\nconst MAX_B: u8 = 1;\n");
    assert_eq!(scan.identifiers[2], ("const".to_owned(), 10));
    assert_eq!(scan.identifiers[3], ("MAX_B".to_owned(), 16));
}

#[test]
fn skips_items_marked_for_test_builds() {
    let source = r#"
#[cfg(test)]
mod tests { fn max_a() {} }
#[cfg(all(unix, test))]
#[inline]
pub(crate) fn max_b(a: u8, b: u8) -> u8 { a }
#[cfg(all(unix, any(test, windows)))]
fn max_c() {}
#[cfg(not(test))]
fn max_d() {}
#[cfg(test)]
use std::{max_e, max_f};
#[cfg(test)]
impl<A, B> Max for X { fn max_g() {} }
struct S {
    #[cfg(test)]
    max_h: u8,
    max_i: u8,
    #[cfg(test)]
    max_j: Vec<u8>
}
fn f(x: u8) {
    match x {
        #[cfg(test)]
        0 => max_k(),
        #[cfg(test)]
        1 => { max_l() }
        _ => max_m(),
    }
    #[cfg(test)]
    max_n();
}
"#;
    let identifiers: Vec<_> = identifiers(source)
        .into_iter()
        .filter(|identifier| identifier.starts_with("max_"))
        .collect();
    assert_eq!(identifiers, ["max_c", "max_d", "max_i", "max_m"]);
}

#[test]
fn ends_attributed_code_where_rust_does() {
    let source = r#"
pub struct S {
    #[cfg(test)]
    pub(crate) a: u8,
    pub max_after: u8,
}
#[cfg(test)]
const C: Foo = Foo { a: 1 }.with_max_tail();
fn max_kept() {}
fn f<#[cfg(test)] const N: usize, const MAX_N: usize>() { max_body(); }
fn h<T, #[cfg(test)] const N: usize>() { max_generic_end(); }
fn g(x: u8) {
    match x {
        #[cfg(test)]
        0 => if c { 1 } else { max_else() },
        #[cfg(test)]
        1 => { max_block() }
        2 => max_arm(),
    }
    #[cfg(test)]
    let Foo { p } = make_max_pattern();
    #[cfg(test)]
    if a { b } max_statement();
}
#[cfg(test)]
unsafe impl Send for X { fn max_unsafe() {} }
#[cfg(test)]
pub fn max_public() {}
#[cfg(test)]
const fn helper() -> u8 { 1 }
fn max_after_const_fn() {}
impl X {
    #[cfg(test)]
    pub const unsafe fn for_tests() -> Self { X }
    fn max_method() {}
}
#[cfg(test)]
const { assert!(true) }
fn max_after_const_block() {}
cfg_if::cfg_if! {
    if #[cfg(test)] { fn a() {} } else { fn max_live() {} }
}
fn t<#[cfg(test)] T>() { max_type_parameter(); }
"#;
    assert_eq!(
        flagged(source),
        [
            "max_after",
            "max_kept",
            "MAX_N",
            "max_body",
            "max_generic_end",
            "max_arm",
            "max_statement",
            "max_after_const_fn",
            "max_method",
            "max_after_const_block",
            "max_live",
            "max_type_parameter",
        ]
    );
}

#[test]
fn skips_test_and_benchmark_functions() {
    let source = r#"
#[test]
fn max_case() {}
#[tokio::test(flavor = "multi_thread")]
async fn max_async_case() {}
#[bench]
fn max_bench() {}
#[inline]
fn max_inline() {}
#[doc = "test"]
fn max_documented() {}
#[]
fn max_empty() {}
"#;
    assert_eq!(
        flagged(source),
        ["max_inline", "max_documented", "max_empty"]
    );
}

#[test]
fn recognizes_predicates_that_hold_only_in_tests() {
    let source = r#"
#[cfg(test,)]
fn max_a() {}
#[cfg(any(test))]
fn max_b() {}
#[cfg(any(test, all(test, unix)))]
fn max_c() {}
#[cfg(any())]
fn max_d() {}
#[cfg(any(test, unix))]
fn max_e() {}
#[cfg(test, unix)]
fn max_f() {}
#[cfg(feature(test))]
fn max_g() {}
#[cfg(feature = "test")]
fn max_h() {}
"#;
    assert_eq!(
        flagged(source),
        ["max_d", "max_e", "max_f", "max_g", "max_h"]
    );
}

#[test]
fn tracks_inline_modules() {
    let source = r#"
#[cfg(test)]
mod checks {
    mod helper;
    fn max_hidden() {}
}
mod outer {
    #[cfg(test)]
    mod deep;
    #[path = r"raw.rs"]
    mod raw;
    mod plain { mod leaf; }
    fn max_visible() {}
}
mod m {
    #![cfg(test)]
    fn max_inner() {}
}
fn max_after() { mod local; }
"#;
    let scan = scan(source);
    assert_eq!(
        scan.modules,
        [
            inline_module(&["checks"], "helper", None, true),
            inline_module(&["outer"], "deep", None, true),
            inline_module(&["outer"], "raw", Some("raw.rs"), false),
            inline_module(&["outer", "plain"], "leaf", None, false),
        ]
    );
    let identifiers: Vec<_> = scan
        .identifiers
        .into_iter()
        .map(|(identifier, _)| identifier)
        .filter(|identifier| identifier.starts_with("max_"))
        .collect();
    assert_eq!(identifiers, ["max_visible", "max_after"]);
}

#[test]
fn records_module_declarations() {
    let source = r#"
mod plain;
pub(crate) mod r#visible;
#[path = "../other/place.rs"]
mod moved;
#[cfg(test)]
#[path = "naming_tests.rs"]
mod tests;
#[cfg(test)]
pub mod test_support;
#[path = "ignored.rs"]
fn not_a_module() {}
mod after;
mod inline { mod nested; }
pub fn public() {}
"#;
    let scan = scan(source);
    assert_eq!(
        scan.modules,
        [
            module("plain", None, false),
            module("visible", None, false),
            module("moved", Some("../other/place.rs"), false),
            module("tests", Some("naming_tests.rs"), true),
            module("test_support", None, true),
            module("after", None, false),
            inline_module(&["inline"], "nested", None, false),
        ]
    );
    assert!(!scan.is_test);
    assert!(scan.identifiers.iter().any(|(name, _)| name == "visible"));
    assert!(!scan.identifiers.iter().any(|(name, _)| name == "tests"));
}

#[test]
fn recognizes_files_marked_for_test_builds() {
    assert!(scan("#![cfg(test)]\nfn max_a() {}\n").is_test);
    assert!(!scan("#![cfg(unix)]\nfn max_a() {}\n").is_test);
    assert!(!scan("mod a { #![cfg(test)] }\n").is_test);
}

#[test]
fn tolerates_incomplete_sources() {
    assert_eq!(identifiers("#[cfg(test)"), Vec::<String>::new());
    assert_eq!(identifiers("pub"), ["pub"]);
    assert_eq!(identifiers("pub(crate"), ["pub", "crate"]);
    assert_eq!(identifiers("} max_a"), ["max_a"]);
    assert_eq!(
        identifiers("#[cfg(test)] fn max_a() {"),
        Vec::<String>::new()
    );
    assert_eq!(identifiers("#[cfg(test)]"), Vec::<String>::new());
    assert_eq!(identifiers("#[path = r#\"a.rs"), Vec::<String>::new());
    assert_eq!(
        scan("#[path = \"x.rs\"\u{e9}] mod x;").modules,
        [module("x", None, false)]
    );
    assert_eq!(identifiers("mod a"), ["mod", "a"]);
    assert_eq!(identifiers("mod a b"), ["mod", "a", "b"]);
}

#[test]
fn resolves_module_paths() {
    let plain = module("child", None, false);
    assert_eq!(
        module_paths(Path::new("src/lib.rs"), &plain),
        [
            PathBuf::from("src/child.rs"),
            PathBuf::from("src/child/mod.rs")
        ]
    );
    assert_eq!(
        module_paths(Path::new("src/parent.rs"), &plain),
        [
            PathBuf::from("src/parent/child.rs"),
            PathBuf::from("src/parent/child/mod.rs")
        ]
    );
    assert_eq!(
        module_paths(Path::new("src/bin/tool.rs"), &plain)[0],
        PathBuf::from("src/bin/child.rs")
    );
    assert_eq!(
        module_paths(Path::new("lib.rs"), &plain)[0],
        PathBuf::from("child.rs")
    );
    assert_eq!(
        module_paths(
            Path::new("src/parent.rs"),
            &module("child", Some("./../other/child.rs"), false)
        ),
        [PathBuf::from("other/child.rs")]
    );
    assert_eq!(
        module_paths(
            Path::new("lib.rs"),
            &module("child", Some("./child.rs"), false)
        ),
        [PathBuf::from("child.rs")]
    );
    assert_eq!(
        module_paths(
            Path::new("src/parent.rs"),
            &inline_module(&["outer"], "child", None, false)
        )[0],
        PathBuf::from("src/parent/outer/child.rs")
    );
    assert_eq!(
        module_paths(
            Path::new("src/lib.rs"),
            &inline_module(&["outer"], "child", Some("../moved.rs"), false)
        ),
        [PathBuf::from("src/moved.rs")]
    );
}

#[test]
fn excludes_test_benchmark_example_and_build_directories() {
    for path in [
        "tests/a.rs",
        "crates/http/tests/support/mod.rs",
        "benches/a.rs",
        "examples/a.rs",
        "fuzz/fuzz_targets/a.rs",
        "benchmarks/echo/results/run-1/probe.rs",
    ] {
        assert!(is_excluded(Path::new(path)), "{path}");
    }
    for path in [
        "src/tests.rs",
        "benchmarks/echo/src/main.rs",
        "results/a.rs",
        "src/lib.rs",
    ] {
        assert!(!is_excluded(Path::new(path)), "{path}");
    }
}

#[test]
fn reads_the_allow_list_and_exclusions() {
    assert_eq!(
        parse_configuration(MANIFEST).unwrap(),
        Configuration::default()
    );
    assert_eq!(
        parse_configuration("[workspace.metadata.bake.naming]\n").unwrap(),
        Configuration::default()
    );
    let configuration = parse_configuration(
        "[workspace.metadata.bake.naming]\nexclude = ['./crates/x/../fixtures']\n\n[workspace.metadata.bake.naming.allow]\nrlim_max = ' The field of libc `rlimit`. '\n",
    )
    .unwrap();
    assert_eq!(
        configuration.allowed,
        BTreeMap::from([(
            "rlim_max".to_owned(),
            "The field of libc `rlimit`.".to_owned()
        )])
    );
    assert_eq!(configuration.excluded, [PathBuf::from("crates/fixtures")]);
}

#[test]
fn rejects_malformed_configuration() {
    for (manifest, error) in [
        ("[workspace", "TOML parse error"),
        (
            "[workspace.metadata.bake.naming]\nallow = 1\n",
            "[workspace.metadata.bake.naming.allow] must be a table",
        ),
        (
            "[workspace.metadata.bake.naming.allow]\nrlim_max = ' '\n",
            "[workspace.metadata.bake.naming.allow] must give a reason for `rlim_max` as a non-empty string",
        ),
        (
            "[workspace.metadata.bake.naming.allow]\nrlim_max = true\n",
            "must give a reason for `rlim_max`",
        ),
        (
            "[workspace.metadata.bake.naming]\nexclude = 'tests'\n",
            "`exclude` in [workspace.metadata.bake.naming] must be an array",
        ),
        (
            "[workspace.metadata.bake.naming]\nexclude = [1]\n",
            "`exclude` in [workspace.metadata.bake.naming] must contain path strings",
        ),
        (
            "[workspace.metadata.bake.naming]\nexclude = ['/abs']\n",
            "lists `/abs`, which is not a path inside the workspace",
        ),
        (
            "[workspace.metadata.bake.naming]\nexclude = ['a/../../x']\n",
            "lists `a/../../x`, which is not a path inside the workspace",
        ),
        (
            "[workspace.metadata.bake.naming]\nexclude = ['.']\n",
            "lists `.`, which is not a path inside the workspace",
        ),
        (
            "[workspace.metadata.bake.naming.allow]\nsize_limit = 'x'\n",
            "lists `size_limit`, which the check does not flag; remove it",
        ),
        (
            "[workspace.metadata.bake.naming.allow]\nmax_by_key = 'std'\n",
            "lists `max_by_key`, which the check does not flag; remove it",
        ),
        (
            "[workspace.metadata.bake]\nnaming = 1\n",
            "[workspace.metadata.bake.naming] must be a table",
        ),
        (
            "[workspace.metadata.bake.naming]\nallowed = {}\n",
            "[workspace.metadata.bake.naming] has an unknown key `allowed`; use `allow` or `exclude`",
        ),
        (
            "[package.metadata.bake.naming]\nexclude = []\n",
            "configure the naming check in [workspace.metadata.bake.naming], not [package.metadata.bake.naming]",
        ),
    ] {
        let message = parse_configuration(manifest).unwrap_err();
        assert!(message.contains(error), "{manifest}: {message}");
    }
}

#[test]
fn passes_and_counts_the_checked_files() {
    let repository = Repository::new(MANIFEST);
    repository.write(
        "src/lib.rs",
        "pub fn size_limit() -> usize { usize::MAX.max(1) }\n",
    );
    repository.write("tests/a.rs", "fn max_a() {}\n");
    assert_eq!(
        check(repository.root()).unwrap(),
        "No identifiers abbreviate `maximum` or `minimum` in 1 Rust file(s)"
    );
}

#[test]
fn reports_each_identifier_with_its_uses_and_a_suggested_name() {
    let repository = Repository::new(
        "[workspace.metadata.bake.naming.allow]\nrlim_max = 'The field of libc `rlimit`.'\nmax_virtqueue_pairs = 'The virtio configuration field.'\n",
    );
    let uses = "max_fields();\n".repeat(11);
    repository.write(
        "src/lib.rs",
        &format!(
            "mod limits;\n#[cfg(test)]\nmod checks;\n#[cfg(test)]\nmod only_tests;\nfn f(limit: rlimit) {{\n    let _ = limit.rlim_max;\n    let _ = a.iter().max_by_key(k);\n    \u{e9}; MIN_LEVEL;\n{uses}}}\n"
        ),
    );
    repository.write("src/limits.rs", "const MIN_LEVEL: u8 = 0;\n");
    repository.write("src/checks.rs", "mod support;\nfn max_test() {}\n");
    repository.write("src/checks/support.rs", "fn max_support() {}\n");
    repository.write("src/only_tests.rs", "#![cfg(test)]\nfn max_only() {}\n");
    let error = check(repository.root()).unwrap_err().to_string();
    assert!(
        error.contains(
            "2 identifier(s) abbreviate `maximum` or `minimum`:\n\nsrc/lib.rs:9:8: `MIN_LEVEL`: use `MINIMUM_LEVEL` for one end of a range, or `MINIMUM_LEVEL_LIMIT` for a lower limit\n  src/limits.rs:1:7\n\nsrc/lib.rs:10:1: `max_fields`: use `field_count_limit` for a limit, or `maximum_fields` for one end of a range\n  src/lib.rs:11:1\n"
        ),
        "{error}"
    );
    assert!(
        error.contains("  src/lib.rs:19:1\n  ... and 1 more\n"),
        "{error}"
    );
    assert!(error.contains("Rename each identifier"), "{error}");
    assert!(
        error.contains(
            "[workspace.metadata.bake.naming.allow] in Cargo.toml allows 1 identifier(s) that no checked file uses; remove them: `max_virtqueue_pairs`"
        ),
        "{error}"
    );
    assert!(!error.contains("max_test"), "{error}");
    assert!(!error.contains("max_support"), "{error}");
    assert!(!error.contains("max_only"), "{error}");
}

#[test]
fn reports_unused_exclusions_and_accepts_intrinsics() {
    let repository = Repository::new(
        "[workspace.metadata.bake.naming]\nexclude = ['crates', 'crates/fixtures', 'tests/fixtures', 'crates/gone']\n",
    );
    repository.write("crates/fixtures/src/lib.rs", "fn max_fixture() {}\n");
    repository.write("tests/fixtures/a.rs", "fn max_fixture() {}\n");
    repository.write(
        "src/lib.rs",
        "fn f() { _mm_max_epu8(); _mm256_min_ps(); _mmio_max_size(); }\n",
    );
    let error = check(repository.root()).unwrap_err().to_string();
    assert!(error.contains("`_mmio_max_size`"), "{error}");
    assert!(!error.contains("_mm_max_epu8"), "{error}");
    assert!(
        error.ends_with(
            "`exclude` in [workspace.metadata.bake.naming] in Cargo.toml lists 1 path(s) that match no Rust file; remove them: `crates/gone`"
        ),
        "{error}"
    );
}

#[cfg(unix)]
#[test]
fn skips_symbolic_links_and_directories() {
    let repository = Repository::new(MANIFEST);
    repository.write("outside/a.txt", "fn max_outside() {}\n");
    fs::create_dir_all(repository.root().join("src/dir.rs")).unwrap();
    std::os::unix::fs::symlink(
        repository.root().join("outside/a.txt"),
        repository.root().join("src/link.rs"),
    )
    .unwrap();
    std::os::unix::fs::symlink(
        repository.root().join("src/dir.rs"),
        repository.root().join("src/directory_link.rs"),
    )
    .unwrap();
    assert!(check(repository.root()).is_ok());
}

#[test]
fn reports_unused_allow_list_entries_alone() {
    let repository = Repository::new("[workspace.metadata.bake.naming.allow]\nrlim_max = 'libc'\n");
    repository.write("src/lib.rs", "fn f() {}\n");
    let error = check(repository.root()).unwrap_err().to_string();
    assert!(
        error.starts_with("[workspace.metadata.bake.naming.allow]"),
        "{error}"
    );
    assert!(!error.contains("Rename"), "{error}");
}

#[test]
fn skips_tracked_files_deleted_from_the_working_tree() {
    let repository = Repository::new(MANIFEST);
    repository.write("src/lib.rs", "fn max_a() {}\n");
    repository.add("src/lib.rs");
    fs::remove_file(repository.root().join("src/lib.rs")).unwrap();
    assert!(check(repository.root()).is_ok());
}

#[test]
fn fails_on_unreadable_sources_and_configuration() {
    let repository = Repository::new(MANIFEST);
    fs::write(repository.root().join("src.rs"), [0xff, 0xfe]).unwrap();
    let error = check(repository.root()).unwrap_err().to_string();
    assert!(error.contains("failed to read"), "{error}");
    assert!(error.contains("src.rs"), "{error}");

    fs::remove_file(repository.root().join("Cargo.toml")).unwrap();
    let error = check(repository.root()).unwrap_err().to_string();
    assert!(error.contains("Cargo.toml"), "{error}");

    fs::write(repository.root().join("Cargo.toml"), "[workspace").unwrap();
    let error = check(repository.root()).unwrap_err().to_string();
    assert!(error.contains("TOML parse error"), "{error}");
}

#[cfg(unix)]
#[test]
fn fails_on_rust_paths_that_are_not_utf8() {
    use std::os::unix::ffi::OsStrExt;

    let repository = Repository::new(MANIFEST);
    fs::write(
        repository
            .root()
            .join(std::ffi::OsStr::from_bytes(b"\xff.rs")),
        "",
    )
    .unwrap();
    let error = check(repository.root()).unwrap_err().to_string();
    assert!(error.contains("Rust path is not UTF-8"), "{error}");

    fs::remove_file(
        repository
            .root()
            .join(std::ffi::OsStr::from_bytes(b"\xff.rs")),
    )
    .unwrap();
    repository.write("tests/a.rs", "");
    fs::write(
        repository
            .root()
            .join(std::ffi::OsStr::from_bytes(b"tests/\xff.rs")),
        "",
    )
    .unwrap();
    assert!(check(repository.root()).is_ok());
}

#[test]
fn fails_outside_a_git_repository() {
    let directory = tempfile::tempdir().unwrap();
    let error = check(directory.path()).unwrap_err().to_string();
    assert!(error.contains("with `git ls-files`"), "{error}");

    let error = check(&directory.path().join("missing"))
        .unwrap_err()
        .to_string();
    assert!(error.contains("with `git ls-files`"), "{error}");
}

#[test]
fn task_checks_the_context_root() {
    let repository = Repository::new(MANIFEST);
    repository.write("src/lib.rs", "fn max_a() {}\n");
    let mut context = bake::Registry::new().context(repository.root());
    let error = crate::check_naming(&mut context).unwrap_err().to_string();
    assert!(error.contains("src/lib.rs:1:4: `max_a`"), "{error}");
}
