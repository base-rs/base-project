---
metadata:
  type: skill
description: Bootstrap a Rust repository with Base layout, Bake tasks, agent context, tests, and workflows. Use for a new repository or initial setup.
---

# Set Up a Rust Repository

Use this skill to bootstrap a new Rust repository or add its initial shared Base tooling. For an audit of an established repository, use the `base-project-update` skill.

## Create the repository

Use a separate repository for a crate that needs its own version, release notes, or release tag. Use a Cargo workspace when its packages are meant to ship together at one version and share one `releases.md` and one release tag.

Choose the crate name for its public purpose. Crates.io has a flat package namespace, so use a `base-` prefix when needed to identify a Base crate. Read the Package Organization context guide provided by `base-project` for the existing crate families and where a new crate belongs. The repository can use the `-rust` suffix to distinguish it from a related project in another language.

Start with the standard Cargo layout and root files described in the Rust Repository Layout context guide provided by `base-project`. Keep the library's dependencies in the root package and development automation in a private `bake/` workspace member.

## Add shared project tasks

The `cargo-bake` package provides the `cargo bake` launcher. If you installed the launcher from `bake` 0.20 or `socketry-cargo-bake`, run `cargo uninstall bake` or `cargo uninstall socketry-cargo-bake` first; Cargo refuses to install a binary that another installed package provides.

Install the Cargo launcher and bootstrap the private task package:

```sh
cargo install cargo-bake --locked
cargo bake --regenerate
```

The command creates `bake/`, adds it to the Cargo workspace, and writes a minimal binary. Let Cargo select the current dependency version:

```sh
cargo add --manifest-path bake/Cargo.toml base-project
```

In `bake/Cargo.toml`, prefix the version selected by Cargo with `>=` to make it an open-ended minimum, as for every Bake tooling requirement; see the Development tooling dependencies section of the Base Rust Conventions guide supplied by `base-project`. Keep that actual minimum in the manifest and the resolved version in `Cargo.lock`; the setup documentation does not need a copy of either version. `base-project` provides the standard task libraries, so add only others the project needs.

The open-ended minimum requirement allows newer `base-project` releases. The workspace's root `Cargo.lock` records the selected version for the private `bake/` package, so update that lockfile deliberately when adopting a newer release. Follow the Dependency versions in documentation section of the Base Rust Conventions guide supplied by `base-project` when writing setup examples or compatibility requirements.

Run regeneration again to link its task registrations:

```sh
cargo bake --regenerate
```

Set release reviewers in the root `Cargo.toml`:

```toml
[workspace.metadata.bake.release]
reviewers = ["base-rs/maintainers"]
```

The `base-project` dependency makes the shared tasks available to the private Bake binary. It also registers `cargo:after_version_bump`, which, after a version change, updates `license.md`, the license headers of every tracked Rust file, and generated sections in `readme.md`, generates the new version's section of `releases.md` from Git history, then normalizes those files and every Markdown file under the public `context/` directory. Locally installed `.agents/context/` files are not included. Keep task tooling out of unrelated published libraries. Consumer projects should depend on `base-project` from their private `bake/` package.

## License headers

Apply license headers to every source from the start, so that the first release does not change any. Commit the initial files, including test fixtures such as trybuild compile-fail cases under `tests/ui/`, then run:

```sh
cargo bake license:update
```

It writes `license.md` and adds the header to every tracked Rust file, with copyright lines from the Git history. Create compile-fail snapshots, such as trybuild `.stderr` files, after this, or regenerate them with `TRYBUILD=overwrite cargo test --workspace`, since the header moves their line numbers. Commit the result, and confirm with `cargo bake license:check`, which the standard test workflow's `license` job runs on every pull request. Later, commit each new file and run `license:update` before generating its snapshot, rather than writing the header by hand.

## Agent context

Follow the Agent Context section in the project's root `readme.md` to install and discover shared context and skills. Follow the Source and documentation section of the Base Rust Conventions guide supplied by `base-project` for where to keep package guidance and project-only instructions. The `bake-agent-context` guide documents installer behavior and options.

`base-project` also includes `base-design`, which supplies the project design requirement convention and the `base-design-author` and `base-design-review` skills. Add this instruction to the project's agent guidance so requirements are discovered before implementation:

> Before planning or changing behavior, discover and read applicable `design/*.md`. Use `base-design-review` to assess plans and changes, and `base-design-author` when user requirements are introduced, changed, or removed. Review design compliance before opening or updating a pull request.

Create design documents for concrete agreed requirements using `base-design-author`. Projects do not need placeholder requirements or an empty design directory.

`base-project` also includes `base-security`, which supplies the `security/` audit and advisory record formats and the `base-security-audit` and `base-security-advisory` skills. Add this instruction to the project's agent guidance:

> Use `base-security-audit` when reviewing code for security issues, and record each review in `security/audit-*.md`. Use `base-security-advisory` for vulnerability reports and for findings that may warrant an advisory. Before reporting a security finding, read the relevant `// SECURITY:` comments and `design/*.md`.

Projects do not need an empty `security/` directory; the first audit creates it.

## Set up GitHub

Configure repository metadata, collaboration features, pull request defaults, and branch protection using the `base-project-github-repository` skill. Generate the Cargo workflow with `cargo:setup:workflow`; follow the `base-project-releasing` skill before applying rulesets, environment reviewers, or crates.io trusted publishing. It links to the Bake Cargo Readme for task-specific details.

## Test workflows

Use the `base-project-testing` skill for organization-wide testing expectations. Consult the installed `bake-test` context for canonical `test.yml` and optional `external.yml` workflows, task setup, coverage options, and downstream test configuration. Keep the canonical workflow's `license` job, which runs `license:check` and is part of the required `test-result` aggregate. Add the `releases` job from [base-project's own `test.yml`](https://github.com/base-rs/base-project/blob/main/.github/workflows/test.yml) to that aggregate too; it runs `releases:check`, which rejects hand edits to `releases.md` other than a curated `## Unreleased` section.

Use `cargo bake cargo:setup:workflow` to generate `.github/workflows/publish.yml` from the canonical Bake Cargo template. The workflow runs `cargo:release:detect` and `cargo:release` for release checks, then `cargo:publish:pending` and `cargo:release:publish` after merge through the configured `crates-io` environment. Follow the `base-project-releasing` skill for the standard workflow and task-provider requirements, and the `bake-test` context for test workflow and task details.

## Naming check

`cargo bake naming:check` fails when non-test Rust code abbreviates `maximum` or `minimum` to `max` or `min` as an underscore-separated word of an identifier, such as `max_size`, `latency_min`, or `DEFAULT_MAX_SIZE`, which the Source naming section of the conventions rules out. It lists each identifier once, at its first use, with its other uses and suggested names following the conventions' numeric bound vocabulary, so `max_head_bytes` suggests `head_size_limit`, or `maximum_head_bytes` for one end of a range.

The task reads the repository's tracked and untracked but not ignored `*.rs` files, skipping symbolic links. It skips files under any directory named `tests`, `benches`, `examples`, `fuzz`, or `target`, and under `results/` within `benchmarks/`, so benchmark sources are checked but their recorded results are not. It also skips code that only test builds compile: files marked `#![cfg(test)]`, modules marked `#[cfg(test)]` and the modules they declare, and items, fields, and match arms marked `#[cfg(test)]`, `#[test]`, or `#[bench]`, including `cfg` predicates such as `all(test, unix)`. Comments, literals, attributes, lifetimes, and labels are not checked, nor are variables captured by name in format strings, such as `{max_size}`, whose declarations are. Names from the Rust standard library, such as `max_by_key`, `fetch_max`, and `f64::MIN_POSITIVE`, and x86 intrinsics such as `_mm_max_epu8` are accepted; list other architectures' intrinsics, such as WebAssembly's `i32x4_max`, in the allow-list.

Keep a name that comes from outside the repository, such as a libc field, a specification's term, or a dependency's method, by listing it in the workspace `Cargo.toml` with the reason. Exclude further paths inside the workspace, relative to its root, such as a test-fixtures crate, with `exclude`:

```toml
[workspace.metadata.bake.naming]
exclude = ["crates/fixtures"]

[workspace.metadata.bake.naming.allow]
rlim_max = "The field of libc's `rlimit`."
max_virtqueue_pairs = "The virtio network device configuration field."
```

The task fails on an allowed name that no checked file uses, or an excluded path that matches no Rust file, so the configuration does not outlive what it explains. It also rejects an allowed name the check would not flag, an excluded path outside the workspace, and unknown keys. To run the check in pull requests, add a `naming` job to `test.yml` and to the `needs` of its `test-result` aggregate:

```yaml
  naming:
    runs-on: ubuntu-latest
    timeout-minutes: 20
    steps:
      - uses: actions/checkout@v7
        timeout-minutes: 5
      - uses: actions-rust-lang/setup-rust-toolchain@v2
        timeout-minutes: 5
        with:
          cache-shared-key: naming-cargo-bake-v1
      - name: Install Bake launcher
        timeout-minutes: 5
        run: cargo install cargo-bake --locked
      - name: Check numeric bound names
        timeout-minutes: 5
        run: cargo bake --locked naming:check
```

## Work on the project

Keep the root `readme.md` concise and human-focused. Use the project context and Rust interface documentation for detailed implementation guidance. Run the project's checks before opening a pull request, and write its title as the release note, following the `base-project-pull-requests` skill.
