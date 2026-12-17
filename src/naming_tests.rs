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
        path: path.map(str::to_owned),
        is_test,
    }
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
fn ignores_names_without_a_max_or_min_word() {
    for name in [
        "max",
        "MAX",
        "_max",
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
}

#[test]
fn excludes_test_benchmark_example_and_configured_paths() {
    let configured = [PathBuf::from("crates/fixtures")];
    for path in [
        "tests/a.rs",
        "crates/http/tests/support/mod.rs",
        "benches/a.rs",
        "examples/a.rs",
        "fuzz/fuzz_targets/a.rs",
        "benchmarks/echo/results/run-1/probe.rs",
        "crates/fixtures/src/lib.rs",
    ] {
        assert!(is_excluded(Path::new(path), &configured), "{path}");
    }
    for path in [
        "src/tests.rs",
        "benchmarks/echo/src/main.rs",
        "results/a.rs",
        "src/lib.rs",
    ] {
        assert!(!is_excluded(Path::new(path), &configured), "{path}");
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
        "[workspace.metadata.bake.naming]\nexclude = ['crates/fixtures']\n\n[workspace.metadata.bake.naming.allow]\nrlim_max = ' The field of libc `rlimit`. '\n",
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
            "workspace.metadata.bake.naming.exclude must be an array",
        ),
        (
            "[workspace.metadata.bake.naming]\nexclude = [1]\n",
            "workspace.metadata.bake.naming.exclude must contain path strings",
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
