---
metadata:
  type: skill
description: Create or maintain GitHub repository metadata, collaboration features, merge settings, main-branch protections, and workflow step timeouts for Base projects. Use when setting up a new repository, auditing its existing settings, or adding or changing a GitHub workflow.
---

# GitHub Repository Setup

Use these defaults when creating a Base repository. Preserve deliberate project-specific settings when maintaining an existing repository.

## Repository metadata

- Use the canonical `base-rs` organization and project name.
- Write a short, accurate repository description.
- Set the homepage to the documentation site when one exists.
- Add focused topics for discovery; avoid repeating words already in the repository name.
- Use `main` as the default branch.

## Collaboration features

Enable Issues, Discussions, Pull Requests, Sponsorships, and repository preservation. Disable Projects and Wiki unless the project has a concrete use for them. Enable private vulnerability reporting so reporters can submit vulnerabilities without opening public issues; `base-security-advisory` describes how reports are handled.

Use GitHub issue types to classify issues consistently:

- `Bug` for defects and regressions.
- `Feature` for new user-facing capabilities.
- `Task` for maintenance, refactoring, documentation, tests, and release work.

Prefer organization or repository labels that already exist. Add labels only when the project needs a reusable classification not covered by issue types or existing labels. Do not repeat issue type information in issue text when GitHub already records it as metadata. Issue types apply to issues; do not assign one to a pull request or include issue type information in its text.

## Pull requests and commits

- Allow squash merging only; disable merge commits and rebase merging, so each pull request lands on `main` as one commit carrying its title and description.
- Build squash merge commits from the pull request title and description (`PR_TITLE` and `PR_BODY`), not from the concatenated commit messages, so the merged commit reads as the description was written. `cargo:setup:github:apply` sets this.
- Suggest updating pull request branches, allow auto-merge, and delete merged head branches automatically.
- Require contributors to sign off on commits made through GitHub's web interface.
- Allow comments on individual commits.

Use the `base-project-pull-requests` skill for the full title, commit, description, testing, and release note conventions.

## Branch protection

Protect `main` with a ruleset that requires pull requests, blocks force pushes, and requires the publishing workflow's `check` job and the testing workflow's stable `test-result` job. The latter runs with `if: always()` and succeeds only when every required job in its `needs` succeeds, including matrix jobs, such as the canonical workflow's test and coverage, minimum Rust version, and `license` jobs, so failed, cancelled, or skipped prerequisites cannot bypass it, and adding a job there requires it without changing the ruleset. The one exception is a macOS job that GitHub cancelled before acquiring a runner, which does not block in a workflow with a macOS job whose `test-result` follows [`bake-test`'s testing guide](https://github.com/base-rs/bake-test/blob/main/context/testing.md); `main` then runs the macOS jobs after each merge and daily and reports any that ran and failed. Keep experimental or diagnostic jobs outside this gate.

Give `main` a merge queue in the same ruleset, so that each pull request is tested on top of `main` and everything queued ahead of it before it lands. The queue squashes, like every merge, builds and merges up to five pull requests together, starting as soon as one is queued, merges a group only when every entry's checks pass, and fails an entry whose required checks have not reported within an hour. It tests each entry with the workflows' `merge_group` runs, so every workflow with a required job must run on `merge_group` with `types: [checks_requested]`, as the canonical `test.yml` and the generated `publish.yml` do; otherwise each queued pull request waits until the queue fails it. GitHub offers merge queues to public repositories owned by an organization, which every `base-rs` repository is.

Require no approvals by default. Maintainers, meaning the organization's maintainers team or anyone with write access, and agents working under their accounts discuss and decide changes together, so a separate approval adds nothing. Maintainers merge their own pull requests once the required checks pass, without bypassing the rules. External contributors face a higher bar: only maintainers can merge, so a maintainer's merge is the sign-off.

Keep the bypass list empty or limited to the admin role, restricted to pull request merges, as an emergency exception rather than the normal way to merge or release. If merges routinely need the bypass, fix the rules instead.

Require one or more approvals when a separate reviewer adds real independence, for example when a project has many maintainers who work independently, maintainers from different organizations, or a policy that requires a second person to review each change.

## Workflow timeouts

Give every step of every workflow a `timeout-minutes`, including a step that uses an action, such as `actions/checkout` or `actions-rust-lang/setup-rust-toolchain`, whose timeout also bounds the action's post step, such as a cache save: 5 by default, and 10 where the step's slowest duration in recent successful runs, merge-queue and cold-cache runs included, leaves too little margin under 5. Take the durations from the runs, with `gh run view --json jobs`, rather than guessing. A step that genuinely runs long, such as miri or coverage under nextest, may have up to 30 where its slowest measured duration leaves too little margin under 10, with a comment in the workflow saying why. A step that needs more than 30 minutes is a finding to raise with the maintainers, not a reason for a larger timeout. A stall, such as a package install that hangs mid-transfer, then fails in minutes rather than at the job's timeout, and a re-run handles a transient failure, so keep workflow steps plain: no retry loops in shell, and no retry settings for the package manager. That applies to the steps a project writes itself; a step from a shared template, as described below, keeps the template's retries, such as those of the GitHub API reads in the macOS form of `test-result` in `bake-test`'s testing guide, which fail closed when the API cannot be read. A step that runs project code with retries of its own, such as downloads with growing pauses, needs a timeout that covers their worst case too. Keep the job's `timeout-minutes` as the bound on the job as a whole, at least as long as its longest step timeout. A workflow that comes from a shared template, such as `test.yml` from `bake-test`'s canonical workflows or `publish.yml` from `cargo:setup:workflow`, or a job copied from one, keeps the template's steps and their timeouts: adopt a template's change by regenerating the workflow or following the canonical form again, not by editing the template's steps by hand, which a regenerated workflow would lose and which would drift from the template. If a template's timeout is too short for the project, raise it against the template, or make the step the project's own, with its own timeout under this rule, rather than editing the generated step.

## Contributor workflows

Require maintainer approval before running workflows for first-time contributors' fork pull requests (`first_time_contributors`). Keep a stricter existing policy that requires approval for all external contributors.

## Releases

Keep releases deliberate but simple: merging a release pull request is the decision to publish. Restrict the `crates-io` environment to deployments from `main`, with no required reviewers, so only a merged commit can publish. GitHub's protected-branches environment option does not recognize branches protected only by rulesets, so name the release branch in a custom deployment branch policy.

Protect release tags with a ruleset that blocks deleting and updating them, with no bypass, so a tag always names the commit that was published and release artifacts can be built from it. Creation stays open because the publish workflow pushes the tag with its `GITHUB_TOKEN`. Removing a mistaken tag needs an administrator to disable the ruleset deliberately. Restrict an environment holding signing secrets for release artifacts to `main` in the same way.

`cargo bake cargo:setup:github:apply` from Bake Cargo applies these branch, tag, environment, and contributor settings, including the merge queue from Bake Cargo 0.16.0, which refuses while a workflow with a required job does not run on `merge_group`; pass `--approvals N` to require approvals, and `--environment NAME` to configure a signing environment. It saves the environment's `main` branch policy and reads it back before removing any required reviewers, and fails with the reviewers kept when it cannot confirm the policy. After applying, verify the environment:

```sh
gh api repos/base-rs/PROJECT/environments/crates-io --jq '{rules: [.protection_rules[].type], policy: .deployment_branch_policy}'
gh api repos/base-rs/PROJECT/environments/crates-io/deployment-branch-policies --jq '.branch_policies[] | "\(.type) \(.name)"'
```

The rules should be `branch_policy` only, the policy `custom_branch_policies: true`, and the only branch policy `branch main`.

## Apply settings safely

Use the GitHub CLI for repository changes. Inspect the target first and always use its full name in commands:

```sh
gh repo view base-rs/PROJECT
```

When maintaining an existing repository, inspect its current settings and make the smallest change that achieves the intended result. Preserve project-specific settings. Do not rename, archive, transfer, or delete a repository without explicit approval, and do not disable issues, pull requests, or required checks without approval.

The `base-project-releasing` skill describes the standard Cargo release process and links to Bake Cargo task documentation for branch rulesets, the crates.io environment, and trusted publishing.
