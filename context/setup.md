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

Use the `base-project-testing` skill for organization-wide testing expectations. Consult the installed `bake-test` context for canonical `test.yml` and optional `external.yml` workflows, task setup, coverage options, and downstream test configuration. Keep the canonical workflow's `license` job, which runs `license:check` and is part of the required `test-result` aggregate. Add the `releases` job from [base-project's own `test.yml`](https://github.com/base-rs/base-project/blob/main/.github/workflows/test.yml) to that aggregate too; it runs `releases:check`, which rejects hand edits to `releases.md`.

Use `cargo bake cargo:setup:workflow` to generate `.github/workflows/publish.yml` from the canonical Bake Cargo template. The workflow runs `cargo:release:detect` and `cargo:release` for release checks, then `cargo:publish:pending` and `cargo:release:publish` after merge through the configured `crates-io` environment. Follow the `base-project-releasing` skill for the standard workflow and task-provider requirements, and the `bake-test` context for test workflow and task details.

## Work on the project

Keep the root `readme.md` concise and human-focused. Use the project context and Rust interface documentation for detailed implementation guidance. Run the project's checks before opening a pull request, and write its title as the release note, following the `base-project-pull-requests` skill.
