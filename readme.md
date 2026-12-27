# `base-project`

Shared conventions and development tasks for Rust projects in the `base-rs` organization.

## Motivation

Rust projects should share a small set of clear conventions and a reliable release process without repeating task wiring in every repository.

## Usage

The `cargo-bake` package provides the `cargo bake` launcher. If you installed the launcher from `bake` 0.20 or `socketry-cargo-bake`, run `cargo uninstall bake` or `cargo uninstall socketry-cargo-bake` first; Cargo refuses to install a binary that another installed package provides.

Install the launcher and create the private task package:

```sh
cargo install cargo-bake --locked
cargo bake --regenerate
```

Let Cargo select the current dependency version:

```sh
cargo add --manifest-path bake/Cargo.toml base-project
```

In `bake/Cargo.toml`, prefix the version selected by Cargo with `>=` to make it an open-ended minimum. Then run `cargo bake --regenerate` again to link the dependency's tasks. The command keeps generated links separate from task source, so no manual import in `main.rs` is needed. Run `cargo bake --list` to see the available tasks.

This adds the standard Cargo, release, license, Readme, Markdown, agent-context, and testing tasks, including `test` and `test:external`. It also registers a version-bump hook that updates the project's standard files and the license headers of its Rust files; `license:check` verifies in pull request CI that the hook would not change `license.md` or any Rust file's header.

It also provides `naming:check`, which fails when non-test Rust code abbreviates `maximum` or `minimum` to `max` or `min` in an identifier, apart from names that come from outside the repository, listed with their reasons in `Cargo.toml`. The [repository setup skill](context/setup.md#naming-check) explains its configuration and the workflow job that runs it.

It also includes `base-design`, which provides the `design/*.md` convention and the `base-design-author` and `base-design-review` skills. Capture specific project requirements, consider them before implementation, and validate them during pull request review. `base-design` contributes guidance and skills without adding Bake tasks.

It also includes `base-security`, which provides the `security/` audit and advisory record formats and the `base-security-audit` and `base-security-advisory` skills. Record which files were reviewed for security issues at which revision, so later audits review only what changed, and take vulnerabilities from private report to published advisory. Like `base-design`, it contributes guidance and skills without adding Bake tasks.

See the [repository setup skill](context/setup.md) for the minimal Cargo configuration and the [conventions](context/conventions.md) for repository layout, documentation, and code conventions. The [Rust Repository Layout](context/layout.md) explains source organization. The testing skill sets expectations and points to `bake-test` for task and workflow details. The [performance skill](context/performance.md) describes how to measure optimizations, decide which to keep, and report their results, and the [benchmarks skill](context/benchmarks.md) how to organize benchmark packages, harnesses, and committed results.

## Releasing

Prepare a release with `cargo bake cargo:release:patch` (or `minor`, `major`, or `bump --version X.Y.Z`) from a clean checkout of `main`; it bumps the version, commits, validates the candidate, and opens the pull request. Merging the pull request releases it: GitHub Actions publishes the packages, tags the commit, and creates the matching GitHub Release from `releases.md`. Follow the shared [Releasing skill](https://github.com/base-rs/base-project/blob/main/context/releasing.md) for the standard process.

## Releases

<!-- bake-readme:releases:start -->

See [releases.md](releases.md) for the full release history.

### v0.1.19

- Require bake-releases 0.3.15, which accepts a release commit with no `Release:` trailer, and update it with bake-cargo when adopting merge-triggered releases. ([#116](https://github.com/base-rs/base-project/pull/116))
- Publish each release when its pull request merges, using Bake Cargo 0.15.0. ([#114](https://github.com/base-rs/base-project/pull/114))
- Describe merge-triggered releases, which publish when a release pull request merges, with no `Release:` trailer or environment approval. ([#113](https://github.com/base-rs/base-project/pull/113))
- Say which tests keep a target of their own, such as compile-fail tests and tests that need another build, where helpers shared between targets go, and that a flat `tests/support.rs` is a target itself. ([#112](https://github.com/base-rs/base-project/pull/112))
- Group integration tests into few targets, one for each subsystem, with shared helpers in one module, and give a test a target of its own only when it needs its own process. ([#111](https://github.com/base-rs/base-project/pull/111))
- Give every workflow step a timeout, and describe the instruction gate's workflow: its triggers in a merge queue, its downloads' growing pauses, and warming its caches from `main`. ([#110](https://github.com/base-rs/base-project/pull/110))

### v0.1.18

- Name the number of elements in a sequence, such as a line, a string, or a queue, `length` in the conventions and the `naming:check` suggestions, and keep `count` for items that do not form one. ([#108](https://github.com/base-rs/base-project/pull/108))

### v0.1.17

- Require bake-releases 0.3.13, and describe curating the next release's breaking changes in `## Unreleased`. ([#106](https://github.com/base-rs/base-project/pull/106))
- Add the `naming:check` task, which fails when non-test Rust code abbreviates maximum or minimum to max or min, and name numeric bounds with one spelled-out vocabulary. ([#105](https://github.com/base-rs/base-project/pull/105))
- Update bake to 0.30 and bake-cargo to 0.14, and return outcomes from the test stubs. ([#104](https://github.com/base-rs/base-project/pull/104))
- Update the task tooling to bake 0.25, bake-cargo 0.13.1, and base-project 0.1.16. ([#103](https://github.com/base-rs/base-project/pull/103))
- Run tasks with bake::main(), which reports errors through base-console. ([#102](https://github.com/base-rs/base-project/pull/102))
- Record the conventions for flexible development tooling dependencies, and Rust 1.88 as the default minimum. ([#101](https://github.com/base-rs/base-project/pull/101))

<!-- bake-readme:releases:end -->

## See Also

- [`bake`](https://github.com/base-rs/bake).
- [`bake-test`](https://github.com/base-rs/bake-test).

## Contributing

Please open an issue or pull request on [GitHub](https://github.com/base-rs/base-project).

### Agent Context

Run `cargo bake agent:context:install` to install shared context and skills. Use `cargo bake agent:context:list` and `cargo bake agent:context:show` to discover relevant guides, follow `agents.md` if present, and apply skills under `.agents/skills/`. The installer preserves repository-owned `agents.md`; it does not create or regenerate that file.
