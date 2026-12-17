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

Prepare a release with `cargo bake cargo:release:patch` (or `minor`, `major`, or `bump --version X.Y.Z`) from a clean checkout of `main`; it bumps the version, commits with the `Release: vVERSION` trailer, validates the candidate, and opens the pull request. After review and merge, GitHub Actions publishes the release when the configured `crates-io` environment approves it, then creates or updates the matching GitHub Release from `releases.md`. Follow the shared [Releasing skill](https://github.com/base-rs/base-project/blob/main/context/releasing.md) for the standard process.

## Releases

<!-- bake-readme:releases:start -->

See [releases.md](releases.md) for the full release history.

### v0.1.16

- Install the Bake launcher from the `cargo-bake` package in the setup guide and CI. ([#99](https://github.com/base-rs/base-project/pull/99))

### v0.1.15

- Ask that a mismatch found between components while implementing be raised and discussed, rather than worked around quietly. ([#97](https://github.com/base-rs/base-project/pull/97))

### v0.1.14

- Move the conventions' performance guidance into `base-project-performance`, which already decides what optimizations to keep. ([#95](https://github.com/base-rs/base-project/pull/95))
- Say interface rather than API throughout the project context. ([#94](https://github.com/base-rs/base-project/pull/94))
- Correct the performance convention: complexity, not the amount of code, limits fast paths, and they must not make compiling slow. ([#93](https://github.com/base-rs/base-project/pull/93))
- Add a performance convention: prefer the faster implementation when its extra code is proportionate, keeping compiles fast and adding cases rather than interface dimensions. ([#92](https://github.com/base-rs/base-project/pull/92))

<!-- bake-readme:releases:end -->

## See Also

- [`bake`](https://github.com/base-rs/bake).
- [`bake-test`](https://github.com/base-rs/bake-test).

## Contributing

Please open an issue or pull request on [GitHub](https://github.com/base-rs/base-project).

### Agent Context

Run `cargo bake agent:context:install` to install shared context and skills. Use `cargo bake agent:context:list` and `cargo bake agent:context:show` to discover relevant guides, follow `agents.md` if present, and apply skills under `.agents/skills/`. The installer preserves repository-owned `agents.md`; it does not create or regenerate that file.
