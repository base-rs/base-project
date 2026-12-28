---
metadata:
  type: skill
description: Prepare commits and GitHub pull requests for Base Rust projects. Use when writing commit messages, creating or updating a pull request, or deciding what to include in the description and release notes.
---

# Pull Requests

Use these conventions when preparing commits or pull requests for Base Rust projects.

## Design requirements

Use `base-design-review` to assess the changes against applicable `design/*.md` before opening or updating a pull request. Review requirements at both the base and proposed revisions, including added, changed, and removed documents. Use `base-design-author` when the work introduces, changes, or removes a user requirement; keep the document change with the implementation.

Include deliberate requirement changes and unresolved design findings or missing validation evidence in the pull request description when relevant. Re-review affected requirements after subsequent changes. Design review complements the general adversarial review below; coordinate their findings and reuse applicable evidence.

## Adversarial review

When sub-agents are available, use a sub-agent that did not implement the change for an independent adversarial review before opening the pull request. Keep the reviewer focused on inspecting the changes and reporting findings.

- Give the reviewer the user's intent, relevant repository guidance, the diff, and the exact commit to review.
- Ask it to challenge assumptions and identify concrete correctness, compatibility, testing, and documentation gaps. Findings should explain the affected behavior and supporting evidence.
- Evaluate each finding against the intended behavior. Fix substantive issues and run the relevant checks; explain with evidence when a concern does not apply.
- Iterate locally through review and fixes until all non-trivial issues are resolved. Have the reviewer confirm the final commit before opening the pull request. If the changes are revised later, re-review the affected changes before merging.

Scale the review to the change's complexity and risk. A small documentation change needs a focused check of clarity and factual accuracy; changes to public interfaces or runtime behavior need deeper scrutiny of semantics and regressions. Complete the required tests and configured GitHub approvals alongside the adversarial review.

## Merging

An agent working with a maintainer merges a pull request once its required checks pass, without asking the maintainer again, when all of these hold:

- The maintainer has already agreed on the change and how it is implemented, and the pull request does what was agreed.
- No design question or substantive review finding is outstanding.
- The merge is a two-way door: a later pull request can undo it cheaply. An unreleased breaking change qualifies, as nothing is published until the release.

Otherwise, ask before merging, and say what is open. A release pull request always needs the maintainer's decision, since merging it publishes the release.

Merge with `gh pr merge NUMBER --auto`, without a merge method: it adds the pull request to `main`'s merge queue once its required checks pass, and the queue squashes it with its title and description.

## Titles and commits

- Pull request titles must use Markdown, be complete sentences, and end with a full stop. The title becomes the subject of the squash-merged commit on `main`.
- Commit subjects must use Markdown, be complete sentences, and end with a full stop.
- The first line of a commit message must focus on what changed.
- Most commit messages should be a single line.
- Keep relevant context in the code itself, such as comments, rather than using the commit message as a side channel for important details.
- Do not include agent links, attribution footers, generated-by annotations, or similar metadata in commit messages.

## Pull request description

The description becomes the message of the squash-merged commit on `main`, as the GitHub repository guide configures. Write one paragraph: what changed, why, and a link to the issue when there is one, followed by a `Breaking:` paragraph for a breaking change, as described under Release notes. Never leave it empty; the merged commit would have only a title.

Everything else goes elsewhere. The investigation, alternatives considered, reproduction steps, measurements, and discussion belong in the linked issue, or in pull request comments when there is no issue; add review findings and follow-up discussion as comments too, and edit the description only when it no longer summarizes the change. Implementation details belong in the code and its comments. Screenshots for visual changes go in a comment.

Do not end a description with a `Key: value` line, other than a `Breaking:` paragraph.

Do not add a `Types of Changes` section. Issue types classify GitHub issues; do not assign an issue type to a pull request or include issue type metadata in its description. If a related issue needs classification, set the type on that issue.

## Testing

Changes should include suitable test coverage, following the `base-project-testing` skill, which requires 100% region coverage. If a change directly affects downstream crates, add or update downstream integration coverage when useful.

Before opening a pull request that adds or changes Rust files, commit them and run `cargo bake license:check`, which the test workflow's `license` job also runs. When it names files, run `cargo bake license:update`, regenerate any compile-fail snapshots whose line numbers moved (for trybuild, `TRYBUILD=overwrite cargo test --workspace`), and commit the result; the `license` job fails the pull request until then. When the check names files the pull request did not change, they are out of date on `main` or on the commit the branch started from, usually because a squash merge changed an author or date: rebase onto `main` if it already has the fix, and otherwise fix them with `license:update` in a separate pull request.

Do not list passing test commands or verification steps in the pull request description unless they explain an unusual risk, limitation, or manual validation requirement.

## Release notes

Do not edit `releases.md`, except to curate the next release's breaking changes in `## Unreleased`: each version's notes are generated from Git history when the release is prepared, and the test workflow's `releases:check` fails a pull request that changes anything else. The pull request title becomes this change's release note, so write it for users. If the change breaks compatibility, add a paragraph to the description beginning `Breaking:` that says what breaks and how to migrate. The installed `bake-releases` Release Notes guide describes how the notes are generated, and when and how to curate them.

## Issue types

Issue types apply to GitHub issues. Do not try to set an issue type when creating or updating a pull request. For a linked issue, use its issue type:

- Use `Bug` for defect fixes and regressions.
- Use `Feature` for new user-facing capabilities.
- Use `Task` for maintenance, refactoring, documentation, tests, release work, and internal improvements.
