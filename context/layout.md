# Rust Repository Layout

Use Cargo's standard structure so contributors can find package code, tests, examples, and project documentation quickly. Add directories as the project needs them; a small crate does not need every directory shown here.

```text
project/
├── Cargo.toml
├── src/
│   └── lib.rs
├── tests/
├── examples/
├── benchmarks/
├── context/
├── design/
├── security/
├── bake/
├── .agents/
├── .github/
├── readme.md
├── license.md
└── releases.md
```

## Cargo package and source modules

The root `Cargo.toml` defines the package and, when needed, the workspace. Put library code under `src/`, integration tests under `tests/`, and runnable examples under `examples/`. Put benchmarks that need their own package under `benchmarks/<name>/`, named `<project>-benchmark-<name>`, following the `base-project-benchmarks` skill. See [Conventions](conventions.md) for package and workspace boundaries, and the `base-project-setup` skill for the private Bake package.

## Source modules and files

Organize source by subsystem so the module tree is visible. For a module with children, use the modern file-plus-directory layout: a same-named source file and directory. For example, `src/parser.rs` defines `parser` and declares children whose files live under `src/parser/`:

```text
src/
├── lib.rs
├── parser.rs
└── parser/
    ├── block_parser.rs
    └── inline_parser.rs
```

Declare each source module in its parent. Keep module and directory names aligned; avoid `mod.rs` for new modules. Follow the [Base Rust naming conventions](conventions.md#source-naming) for Rust items and source files.

Cargo package metadata belongs in `Cargo.toml`. Follow the `base-project-releasing` skill for the release workflow and consult Bake Cargo task documentation for package inclusion details.

## Root files

The example project tree shows the standard root documentation files. See [Conventions](conventions.md#source-and-documentation) for their naming and content requirements.

Keep current project-specific requirements in `design/*.md`. Follow `base-design-author` for document scope, validation, and lifecycle, and `base-design-review` to assess plans and changes against the requirements. Create this directory when the project has concrete requirements to capture.

Keep security audit records in `security/audit-*.md` and published advisory records in `security/advisory-*.md`. Follow `base-security-audit` and `base-security-advisory` for their formats. The first audit creates this directory.

## Test layout

Prefer to mirror the source organization in tests. Keep small unit test suites within the module they exercise, using an inline `#[cfg(test)] mod tests`. When a suite grows, move it into that module's directory; for example, `src/parser/inline_parser.rs` can declare tests from `src/parser/inline_parser/tests.rs`. This keeps tests able to access private implementation details without exposing them as public interface.

Put integration tests under `tests/` to check the public crate interface, in few test targets: one for each subsystem, mirroring `src/`, with `main.rs` as the target root and the subsystem's files as its modules. Cargo compiles and links every file directly under `tests/` as a crate of its own, which can dominate test time in release and coverage builds, so do not add a file there for each feature:

```text
tests/
└── parser/
    ├── main.rs
    ├── support.rs
    ├── block_parser.rs
    └── inline_parser.rs
```

Declare the modules from `main.rs`; Cargo discovers the target root. Put the suite's shared helpers in one module, such as `tests/parser/support.rs`, rather than copying them between files; a flat `tests/support.rs` would be a test target of its own. Put helpers that separate targets share in `tests/support/`, a directory without `main.rs`, which Cargo does not discover as a target, and declare it from each target, which a suite's `main.rs` does with `#[path]`. Each target uses only some of the helpers, so allow `dead_code` on the module; an `expect` would fail in a target that uses them all:

```rust
// tests/parser/main.rs
#[path = "../support/mod.rs"]
#[allow(dead_code, reason = "each target uses only some of the shared helpers")]
mod support;
```

A substantial shared fixture can be a dev-dependency crate in the workspace instead.

Give tests a target of their own only when they need their own process, such as tests that set a global allocator or other process-wide state, or their own build: compile-fail tests, such as trybuild's, which are slow and pinned to one toolchain, and tests that need `required-features` or run in a build without a feature, with one target for each such build rather than for each test. Say why in a comment at the top of the target. Timing tests can stay in a suite that runs them one at a time, such as behind a mutex, and only when asked, on their own: as `#[ignore]` tests run with `--ignored`, or behind a `cfg` in a run that selects only them. Targets that do not run on the host, such as tests run inside a booted image, are outside this rule and keep their own targets. See the [Cargo integration test layout](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests).

Put runnable examples under `examples/`. Store project tool configuration in a clearly named configuration file or the relevant Cargo metadata; avoid adding a configuration directory without a concrete tool that uses it.

Follow the `base-project-testing` skill for testing expectations and consult the installed `bake-test` context for task and workflow details. Use the `base-project-setup` skill for workflow setup.
