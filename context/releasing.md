---
metadata:
  type: skill
description: Prepare and follow through a reviewed release for Base Rust projects. Use when asked to bump a version, publish a crate, or check release readiness.
---

# Releasing

Use this skill to prepare releases for Base Rust projects. Read the root `agents.md`, `readme.md`, and installed agent context for any project-specific release steps.

## Prepare a release

Keep one Cargo workspace when its publishable packages share a version, release notes, and tag. Use separate repositories for packages that need independent release timing. See the Repository and package boundaries section of the Base Rust Conventions guide supplied by `base-project`.

Start the release with one task from a clean checkout of `main` with no uncommitted tracked changes:

```sh
cargo bake cargo:release:patch
cargo bake cargo:release:minor
cargo bake cargo:release:major
cargo bake cargo:release:bump --version X.Y.Z
```

Choose the task matching the change. It creates a `release-TAG` branch, bumps the workspace version, and runs the `base-project` hook, which updates `license.md`, the license headers of every tracked Rust file, and generated sections of `readme.md`, generates the new version's section of `releases.md` from Git history, then normalizes those files and all Markdown under the public `context/` directory. Applying headers at release guarantees that every published file carries the correct license. The test workflow's `license` job runs `license:check` on every pull request and push to `main`, so headers should already be correct and the release commit should change no sources. If the hook does change a Rust file, it prints a warning naming the files: a new header moves line numbers, so run the tests and update compile-fail snapshots, such as trybuild `.stderr` files, on the release branch before merging. It commits the result as `Bump patch version.` (or minor, major, or `Bump version to X.Y.Z.`), validates and packages the committed candidate with `cargo:release`, pushes the branch, and opens the pull request with the release notes as its description. `cargo:release:bump` requires a version higher than the current one. It does not tag or publish. Pass `--branch NAME` to release from another branch.

A commit is a release when it raises the shared workspace version above its first parent's; its message plays no part. Merging the release pull request is the decision to publish: there is no approval step afterwards. A new code base starts at version 0.0.0, which is never released.

The tag is the shared Cargo version with the configured prefix, which defaults to `v`, producing tags such as `v0.1.0`. A project can override it with `tag-prefix` in `[workspace.metadata.bake.release]`, or `[package.metadata.bake.release]` for a single package without a workspace; see Bake Cargo's release-tag configuration for allowed prefixes. The same full tag names the release-notes heading.

Before starting, preview the notes with `cargo bake releases:notes Unreleased`. The lines come from the commit subjects since the previous release tag, so a poor line is fixed by writing clearer titles from then on, and the task refuses to start when there is nothing to release. When the generated breaking changes would mislead, because several unreleased pull requests changed the same interface or a squash merge lost a description's `Breaking:` paragraphs, curate the release's whole breaking list in `## Unreleased` in a pull request first, as the `bake-releases` Release Notes guide describes, and after it merges check `cargo bake releases:pending`, which marks the commits whose paragraphs the list replaces. Also make sure the test workflow passes on `main`, including its `license` job: a squash merge records one author at the merge date, so a pull request can pass its own license check and still leave headers on `main` that the release would change. Fix any it reports with `cargo bake license:update` in a pull request before releasing. The task refuses a tree with uncommitted tracked changes and leaves the release branch in place when validation fails after the commit, so a failed release can be inspected and fixed on that branch.

Review the release pull request as any other change: check the generated commit, run the project's required tests and coverage checks using the `base-project-testing` skill when they differ from the required workflow checks, and follow the [adversarial review process in the base-project-pull-requests skill](https://github.com/base-rs/base-project/blob/main/context/pull-requests.md#adversarial-review) for anything beyond the generated version and release-note changes. Push review fixes to the release branch as usual; the `check` job validates the merge candidate whenever it raises the version. Merge only when the release should be published.

## Publish through GitHub Actions

Generate `.github/workflows/publish.yml` with `cargo bake cargo:setup:workflow`. The canonical template is maintained in [`bake-cargo/src/publish.yml`](https://github.com/base-rs/bake-cargo/blob/main/src/publish.yml). Keep repository-specific changes limited to the configured branch and update this shared template when the standard workflow changes.

The branch ruleset requires `check` from `publish.yml` and `test-result` from `test.yml`, as the `base-project-github-repository` skill describes.

On pull requests and in the merge queue, the `check` job installs the Bake launcher and runs `cargo:release:detect --sha "$BAKE_SHA"`, which compares the merge candidate's workspace version with its first parent's: the target branch, or the change queued ahead of it. A raise is a release and is validated against the release notes, base package identities, and any existing tag. The release notes must be the ones generated from the target branch's history, so a release pull request whose notes were edited, or that was prepared before another change was merged, fails until it is prepared again from the updated branch. Maintenance-only changes, such as those under `.github/`, appear in no notes and do not make a release stale. A lower version fails, an unchanged one is not a release, and renamed packages start their own version history. Release candidates then run `cargo:release` before the formatting and Clippy checks; pull requests rely on the required testing workflow for tests.

When a pull request merges, the `dispatch` job, which holds no secrets, runs `publish.yml` on `main` for the merged commit if it changed a `Cargo.toml`. The dispatched run checks out that commit and, before any of its code runs, checks that it is on `main`'s first-parent history, so a run dispatched by hand for an unmerged commit stops there; it runs the workspace tests when the commit is a release. Its `publish` job, in the `crates-io` environment restricted to `main`, runs `cargo:release:check`, which fetches `main` again and requires the commit on its first-parent history, raising the version, with any existing tag naming it, its `.github/workflows` matching `main`'s tip unless it is already tagged, and every package already on crates.io. GitHub OIDC authentication runs only when packages are pending. `cargo:release:publish` then publishes the remaining packages, creates and pushes the version tag, and creates or updates the matching GitHub Release from `releases.md` using `cargo:releases:github:release`. A release that adds a crate stops at the check, before publishing anything, until `cargo:bootstrap` uploads it, as described below.

These operations are Bake tasks. The supported task-provider requirements are declared in the resolved `base-project` package's `Cargo.toml`; the [source manifest](https://github.com/base-rs/base-project/blob/main/Cargo.toml) shows the current project's requirements. Use `cargo metadata --locked` to locate the resolved provider's manifest and confirm the versions used by the task binary. Update the workspace lockfile deliberately when adopting newer tooling, then regenerate task links with `cargo bake --regenerate`.

After merging, check the dispatched publish run, published package versions, version tag, and GitHub Release. Finish a failed run by re-running it: it publishes only what is left, keeps a tag that names the commit, and updates the GitHub Release. When it stops because the commit's workflow files differ from `main`'s, which GitHub's workflow token may not tag, push the tag with the command it prints and re-run it. A fork's merged pull request cannot dispatch the run; when it is a release, run `gh workflow run publish.yml --ref main -f sha=SHA` for its merged commit.

## Release artifacts

Attach files other than crates, such as application packages, with Bake Cargo's release artifacts workflow rather than a workflow of the project's own. Generate it with `cargo bake cargo:setup:artifacts --environment NAME --secrets SECRET`, repeating `--secrets` as needed, then regenerate `publish.yml` with `cargo bake cargo:setup:workflow --force true` so that it calls the artifacts workflow after each release, and supply only executable `scripts/release-artifacts/build`, `sign`, and `verify` scripts; the workflow supplies the release checks. Follow the same rules when writing those scripts or reviewing any release workflow:

- Build the immutable release commit by its SHA, checked to be on `main`'s first-parent history, to raise the version, and to be named by its tag, including for manual runs. Never build from a tag or branch name, which may name another commit by the time the job runs.
- Keep signing secrets in a GitHub environment restricted to `main`, configured with `cargo bake cargo:setup:github:apply --environment NAME`. Give them to one step only, as `0600` files under `$RUNNER_TEMP` removed in an `if: always()` step, never to a build, where every build script and dependency could read them. Pass passwords to tools through files or environment variables, not command-line arguments.
- Verify fail-closed: capture a tool's output before testing it (`output=$(tool ...)`, then `grep` the variable) so a failing tool fails the check, print why a check failed, and compare signing certificates with a digest committed to the repository.
- The signing environment, like `crates-io`, has no required reviewers. The protection rests on the protected `main` branch, the merge being the release decision, the immutable release commit and tag, and verification.

## Set up publishing

For a new repository, use `cargo bake cargo:setup:workflow` to generate the workflow, preview settings with `cargo bake cargo:setup:github:plan`, and apply them with `cargo bake cargo:setup:github:apply` after reviewing the plan. The environment deploys only from `main` and has no required reviewers; apply removes existing reviewers only after confirming that branch policy.

Trusted publishing cannot create a crate, so a release that adds one stops before publishing anything. From a checkout of the merged release commit, with its full history, `cargo bake cargo:bootstrap` publishes the release's pending packages with an owner token, in dependency order, and registers each new crate's trusted publisher; then start the publish run with the `gh workflow run` command it prints, or re-run the failed one, which tags the release and creates its GitHub Release. When it stops partway, follow the commands in its error. When a publish run's crates.io authentication fails, register the crate's missing trusted publisher with `cargo bake cargo:trusted-publishing:configure PACKAGE`. Keep the token out of the repository. After the initial upload, use GitHub OIDC for routine releases; enable trusted-publishing-only mode after the workflow has published successfully.

For exact arguments and behavior of these tasks, consult the [Bake Cargo Readme](https://github.com/base-rs/bake-cargo/blob/main/readme.md) and each task's `--help` output.
