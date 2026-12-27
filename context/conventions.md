# Base Rust Conventions

Use these conventions for Rust repositories in the `base-rs` organization. A project's local `.agents/` files and package-specific documentation can add requirements for that repository.

## Repository and package boundaries

- Use a separate repository when packages need independent versions, release notes, or tags.
- Keep packages in one workspace when they are intentionally released together: use one shared version, one root `releases.md`, and one release tag.
- Name crates for their public purpose. Use the `base-` prefix where needed to identify Base packages in the flat crates.io namespace; keep Rust module paths semantic and concise.
- Use Cargo's standard `src/`, `tests/`, and `examples/` directories. Use integration tests for public behavior across crate boundaries.

## Rust version support

Use Rust 1.88 as the default minimum supported version for Base crates. It is the version the Bake development tooling requires: `bake` 0.20.2 and later declare it, for the let chains in `bake-macros`. Cargo's version 3 resolver, the default for edition 2024, prefers dependency versions whose `rust-version` the workspace supports, so a workspace declaring an older version resolves the private task package's requirements to an older `bake` than those that exclude it, and links two. Rust 1.88 also supports [precise lifetime captures in traits](https://blog.rust-lang.org/2025/05/15/Rust-1.87.0/), which Base crates rely on. Declare the minimum in `Cargo.toml` using `rust-version`, and verify compatibility with both that version and current stable Rust. Use current stable Rust for everyday development. Raise the minimum deliberately when language features, compiler fixes, or dependencies justify it, giving the reason in the pull request title, which becomes the release note.

## Crate and module paths

Treat the Cargo crate name as the root namespace. Do not repeat it with a same-named top-level module. Keep modules for meaningful domain concepts, and re-export the main public interface from the crate root when deeper modules only organize its implementation. For example, callers can import the agent-context interface from the root:

```rust
use bake_agent_context::{Definition, Installer, Package, Specification};
```

Keep public paths independent of redundant namespace layers such as `bake_agent_context::context`. Public modules remain useful when they name a real part of the interface: a crate named `protocol_http` can expose `protocol_http::headers::AcceptHeader`, where `headers` identifies the domain concept within the crate.

## Source naming

- Use `snake_case` for modules, source files, functions, methods, and variables. Use `UpperCamelCase` for structs, enums, traits, and type parameters.
- Treat acronyms and initialisms as single words in `UpperCamelCase`, following the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/naming.html#casing-conforms-to-rfc-430-c-case): write `HtmlRenderer`, `HttpClient`, `UrlParser`, and `FileIo`. Use lowercase acronyms in `snake_case`, including filenames such as `html_renderer.rs`, `http_client.rs`, and `file_io.rs`. This keeps Base's Rust interfaces consistent with the Rust ecosystem; names required by external interfaces retain their original spelling.
- Make public type and trait names fully descriptive; include the kind of thing being named instead of relying on the module path to supply it. For example, use `io_stream::BufferedStream` rather than `io_stream::Buffered`.
- Prefer clear, consistent names. Avoid abbreviations unless they are an established domain initialism or required by an external interface.
- Follow Rust's conversion naming conventions: `as_` for inexpensive borrowed views, `to_` for conversions that perform work while preserving the source, and `into_` for consuming conversions. Name getters after their property, such as `name()` and `name_mut()`.
- Prefer natural noun phrases that lead with the primary concept and become more specific from left to right. For numeric bounds, prefer the measured quantity followed by `_limit`, such as `size_limit`, `line_length_limit`, or `header_count_limit`. Add `minimum_` or `maximum_` when the direction needs to be explicit, as in `minimum_size_limit` or `maximum_size_limit`.
- Name the measured quantity with one vocabulary: `size` for the bytes of a whole thing (`head_size_limit`, `message_size_limit`), `length` for the number of elements in a sequence, such as a line, a string, or a queue (`chunk_line_length_limit`, `string_length_limit`, `blocking_operation_queue_length_limit`), and `count` for a number of items that do not form a sequence, spelled out rather than shortened to `num_` or `n_` (`field_count_limit`, `connection_count_limit`). Use a quantity that has its own name directly, as in `concurrency_limit`.
- Name an observed extreme, which is a statistic rather than a limit, with the `_maximum` or `_minimum` suffix, matching other statistics such as `latency_sum`: `latency_maximum`, `span_maximum`. Name the two ends of a range with spelled-out `minimum_` and `maximum_` prefixes, as in `minimum_level` and `maximum_level`; a limit on a quantity keeps the `_limit` suffix, adding the prefix only to make its direction explicit, as in `minimum_size_limit`.
- Never abbreviate `maximum` or `minimum` to `max` or `min`. The `naming:check` task from `base-project` flags `max`, `min`, `MAX`, or `MIN` as an underscore-separated word of a non-test Rust identifier, such as `max_size`, `latency_min`, or `DEFAULT_MAX_SIZE`; type names such as `MaxSize` are left to review. Names that come from outside, such as libc's `rlim_max` or virtio's `max_virtqueue_pairs`, belong in `[workspace.metadata.bake.naming.allow]` in the workspace `Cargo.toml`, with the reason for each, as the `base-project-setup` skill describes.
- Keep constant names aligned with the corresponding settings, using the same semantic name and word order: `SIZE_LIMIT` for `size_limit`. Use the `DEFAULT_` prefix when it meaningfully distinguishes a default from another value in the same scope. For example, `DEFAULT_SIZE_LIMIT` supplies the initial configured size limit, while `ABSOLUTE_SIZE_LIMIT` names an enforced ceiling.
- Give each primary public struct, enum, or trait its own source file, named after the item using lowercase `snake_case`. Keep small, closely related helper types alongside it when that makes the code easier to understand.

## Consistency across packages

Before introducing a new semantic, layout, or naming pattern, check how related Base packages handle the same concern. Reuse an established pattern when it fits the package's purpose. When a package establishes or changes a pattern, document the rationale and intended usage in that package's context so later work has a reference. Preserve differences that reflect real domain needs; consistency should make related packages easier to understand, not flatten their interfaces into one shape.

## Friction between components

When implementing one part of the system shows that another part fits it poorly, raise the mismatch rather than working around it quietly. Signs include adapters that exist only to translate between two interfaces, state that must be duplicated or kept in step across a boundary, values that must be passed together everywhere, and concepts that mean slightly different things on each side. Describe the friction, propose the changes on either side that would remove it, with what each costs, and discuss them before building on the workaround. Record the outcome in the affected packages' design notes, so later work starts from the resolved interface.

## Performance

Runtime efficiency comes first, then simplicity. Follow `base-project-performance` to measure performance and decide which optimizations to keep.

## Interface design

- Prefer unique ownership and borrowing for values with a clear owner. Use `Rc` or `Arc` when components need shared ownership with independent lifetimes; use `Arc` for shared ownership across threads.
- Accept borrowed inputs such as `&str`, `&[T]`, and `&T` when ownership is unnecessary. When ownership is required, take inputs by value so callers control moving or cloning. Accept iterators when an operation only needs iteration.
- Use named fields, newtypes, and enums to make domain meaning explicit. Named fields clarify otherwise ambiguous positional values, newtypes distinguish values with different meanings, and enums give meaningful names to choices.
- Implement standard traits when their semantics fit the type, and derive implementations where possible. Provide `Default` for configuration types when there is a meaningful default configuration.
- Express interfaces through ordinary functions, types, and traits when they communicate the operation clearly. Use macros when their syntax or generated code provides a concrete benefit.
- Use `new` for a type's primary general constructor and `with_...` for construction with particular settings. Prefer operation names such as `open`, `connect`, or `parse` when they better describe construction. Use `try_` when it meaningfully distinguishes a fallible alternative.

## Implementation

- Choose loops, iterator chains, and pattern matching for readability. Use `if let`, `let ... else`, or `match` when they express a condition and handle its value together.
- Use `expect` with an explanation when an invariant justifies a panic.
- Keep lint exceptions narrowly scoped and explain them with `reason`. Prefer `#[expect(...)]` when a diagnostic is expected so obsolete exceptions are reported.

## Source and documentation

- Do not hard wrap prose in source comments, including documentation comments, to a fixed column width. Keep each paragraph on one source line; preserve line breaks for lists, code examples, and other meaningful structure.
- Use Markdown in comments where it helps communicate intent, including backticks for identifiers, lists, and fenced code examples.
- Document public interface behavior and representative usage. Describe failure conditions, panic conditions, and safety obligations where applicable.
- Keep authored repository-root Markdown files to lowercase `readme.md`, `license.md`, and `releases.md`.
- Start `license.md` with `# MIT License`.
- Keep `readme.md` human-focused: explain the project, its motivation when useful, how to use it, recent releases, and how to contribute. Follow the `Readme Structure` guide supplied by `bake-readme`.
- Put reusable, package-specific agent guidance in `context/`; keep repository-only instructions and project-owned skills in `.agents/`. Treat the root `agents.md` as repository-owned guidance.
- Keep current project-specific design requirements in tracked `design/*.md`. These capture concrete performance, structural, and semantic constraints with their scope and validation method. Before planning or changing behavior, discover and read applicable requirements and use `base-design-review`. Follow `base-design-author` for document structure and lifecycle when user requirements are introduced, changed, or removed.
- Keep security audit and advisory records in tracked `security/`, following `base-security-audit` and `base-security-advisory`. Explain an accepted security risk in a `// SECURITY:` comment where it lives, stating the assumption that makes it acceptable.
- Refer to skills by their installed names and context guides by their package and title when crossing between skills and context. The installer places them in separate directories, so relative links between them do not survive installation. Keep Markdown links within context files installed together or to stable external documentation.
- Avoid duplicating Rust-wide guidance from `bake-agent-context`; add project context for the architecture and decisions that are specific to the crate.
- Follow the Agent Context section in `readme.md` to install and discover shared context and skills. The `bake-agent-context` guide explains the installer's behavior.

## Dependency versions in documentation

- Prefer installation commands such as `cargo add base-markdown` or `cargo add --manifest-path bake/Cargo.toml base-project`. Let Cargo select the dependency and write its manifest requirement. See [Cargo's `cargo add` documentation](https://doc.rust-lang.org/cargo/commands/cargo-add.html).
- Treat `Cargo.toml` as the authority for supported dependency requirements and the workspace's root `Cargo.lock` as its resolved selection, following [Cargo's manifest and lockfile guidance](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html). Link to the relevant manifest; `cargo metadata --locked` identifies resolved package versions and manifest paths. Use the resolved provider's manifest when checking installed tooling.
- Describe required capabilities, interfaces, and task names in prose. When a numeric minimum explains a compatibility boundary, keep it in one provider-owned guide with the reason and a link to the supporting release or interface documentation. Other guides should refer to that source.
- Keep explicit versions where they convey necessary information: migration instructions, historical release notes, minimum supported Rust versions, or reproducible examples tied to a particular release. Preserve historical references when newer releases appear.
- Use manifest snippets when explaining dependency requirements or features, and validate them against the supported interface. Choose ranges according to the package's compatibility policy. The open-ended minimum for private `base-project` tooling follows its setup guidance; runtime libraries use requirements appropriate to their supported interfaces.
- When a version must appear in several current documents, generate those references from authoritative metadata as part of the documentation tasks.

## Development tooling dependencies

Development tooling should stay current without manifest edits. Tasks register with the `bake` they link, so a task package and every task library it links must resolve to one `bake`; a requirement that excludes a newer release makes Cargo select a second `bake` for the others, and their tasks are no longer discovered.

- Keep the private `bake/` package's dependencies to `bake`, `base-project`, the workspace's own packages by `path`, and task libraries that `base-project` does not provide. Do not list a library `base-project` already provides, such as `bake-cargo`, `bake-releases`, `bake-license`, or `bake-test`; its tasks are linked through `base-project`. List one only when the task package's own code uses its interface, or when the project needs a newer minimum than `base-project` requires, with a comment naming what needs it.
- Require Bake tooling, in the private package and in published task libraries alike, with an open-ended minimum such as `bake = ">=0.20"`, without an upper bound. A new major version then reaches every task library in one lockfile update, and an incompatible one fails to compile rather than splitting the registry. Raise a minimum only when the package needs something newer.
- Give path dependencies in the private package no `version`; it is unpublished, so a version only adds an edit to every release.
- Treat the lockfile as the selection. Refresh it with `cargo update` when convenient, in its own pull request; CI builds with `--locked`. Update the launcher version pinned in publishing workflows only for a fix those workflows need.

## Development and releases

- Keep development tasks in a private `bake/` package. Depend on `base-project` there so task tooling does not become a runtime dependency of the published library.
- Use the `cargo:after_version_bump` hook registered by `base-project` to update `license.md`, the license headers of every tracked Rust file, and the generated sections of `readme.md`, generate the new version's section of `releases.md` from Git history, then normalize those files and all Markdown under the public `context/` directory. Applying headers at release guarantees that every published file carries the correct license.
- Give every tracked Rust file, including test fixtures such as trybuild compile-fail cases, the license header that `cargo bake license:update` writes, from the start: commit new files, run the task, and only then generate compile-fail snapshots. The `license` job of the standard test workflow runs `cargo bake license:check`, which fails a pull request whose commits leave a file without the header the release would write, so a release should not have to change sources.
- Follow the `base-project-pull-requests` skill, including independent adversarial review and local iteration until all non-trivial issues are resolved.
- Follow the `base-project-releasing` skill to prepare and publish a release. It links to Bake Cargo task documentation for workflow setup, trusted publishing, the crates.io environment, and tag creation.
