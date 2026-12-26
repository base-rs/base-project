---
metadata:
  type: skill
description: Organize benchmark packages, measurement harnesses, diagnostic builds, committed results, and the instruction gate's CI workflow in Base Rust projects. Use when adding or changing a benchmark package or harness, adding a diagnostic build for a measurement, committing benchmark results, or setting up or changing the instruction gate's workflow.
---

# Benchmarks

Use this skill for where benchmark code and results live and how they stay reproducible. Follow `base-project-performance` for how to measure, compare builds, interpret results, decide what to keep, and report numbers.

## Benchmark packages

- A crate's `benches/` targets suit microbenchmarks run with `cargo bench` that need nothing beyond the crate and its development dependencies. Put a benchmark in its own package when it needs its own binaries or dependencies, or measures several packages together.
- Put such a package under `benchmarks/<name>/`, with `publish = false`, and list it in the workspace members. CI then builds, lints, and tests it with the rest of the workspace.
- Name the package `<project>-benchmark-<name>`, where `<project>` is the workspace's root package name and `<name>` is the directory name. For example, `benchmarks/timers` in `base-scheduler` is `base-scheduler-benchmark-timers`. The package name then follows its directory, and the benchmarks sort together.
- Name the directory for the subject it measures, such as `timers` or `echo`, rather than for one experiment. Add a workload for the same subject to the existing package, as a mode of its binary or as another binary, rather than adding a package.
- A benchmark depends on the packages it measures, never the reverse.

## Harness code

- Write new measurement code as targets of a benchmark package, or as `benches/` targets for microbenchmarks. Do not add Rust sources beside results to be built by hand. CI does not compile, lint, or test such sources, so they drift from the interfaces they use, and their results stop being reproducible.
- Collect benchmark packages with [`base-benchmark`](https://github.com/base-rs/base-benchmark), through the `benchmark:*` tasks of [`bake-benchmark`](https://github.com/base-rs/bake-benchmark) in the private `bake/` package or the `base-benchmark` command. Declare scenarios in the package's `[package.metadata.base-benchmark]`; preparing frozen builds and layout replicas, interleaving rounds, locking the host, and summarizing are the tool's job, not the project's. Its [usage guide](https://github.com/base-rs/base-benchmark/blob/main/context/usage.md) covers workloads, scenarios, and evidence classes. Do not add new driver scripts, in Python or otherwise, for what it does.
- Workloads it cannot express yet, such as several cooperating processes, may keep an existing driver script until it can. Pass binaries, revisions, and output paths to such a script as arguments rather than writing host-specific paths into it, and port it once the tool supports the workload.
- Make every duration, count, and rate a parameter, with defaults for real measurements, so that tests can run each workload briefly. Benchmark packages fall under the project's coverage requirement like any other package; test every workload with small parameters, following `base-project-testing`.
- Print one machine-readable record per process that repeats every parameter alongside the measured totals: a `base-benchmark` `ProcessRecord`, built with its `Interval`, from a dependency on `base-benchmark` with `default-features = false`, so the measured binary does not link the runner.
- Fail on invalid arguments and on a failed run. Never report a partial run as a measurement.

## Diagnostic builds

- When a benchmark needs internal counts from a measured package, such as rescues, retries, or fallbacks, expose them through a non-default feature of that package, documented as unstable; `diagnostics` is a good name. Forward it through a feature of the same name on the benchmark package, and include the counts in each record when it is enabled.
- Build the diagnostic variant separately from the timed variant, and do not take timing from it, as `base-project-performance` requires for other tools that perturb timing.

## Results

- Commit each measurement's results in a directory beside the benchmark, `benchmarks/<name>/results/<topic>/`. When a measurement spans several benchmarks, use the benchmark for the change's main subject and link to the results from the others' documents. Existing results in other layouts stay where they are.
- Give each results directory a `readme.md` that states what the results check, the details that `base-project-performance` requires for each result, each file and what produced it, the outcome, every metric outside its budget with its numbers, and what was not measured. Link it from the project's performance record.
- Keep the raw records, such as a campaign's `metadata.json`, `samples.jsonl`, and `summary.json`, any driver script, and any patch that defines a variant exactly as run, and generate summaries from the raw records. Copy numbers into readmes and pull requests from the generated summaries; never transcribe them from terminal output. Keep raw records small enough to review and diff, and leave large profiles and traces out of the repository.
- Past results document what ran at the time, including package and binary names, and any sources that were built by hand. Do not rewrite them when the harness changes later; point from them to the harness that replaces them instead.

## Instruction gate workflow

A project that gates pull requests on instruction counts with the `benchmark:instructions` task of `bake-benchmark` runs it in a workflow of its own, `.github/workflows/instructions.yml`, as the Using the Shared Benchmark Tooling guide of `base-benchmark` describes under Gate pull requests on instruction counts: on each pull request against its first parent, with `fetch-depth: 2` and `--base HEAD^1`, and again when its description is edited, so that a new reason is read, with `types: [opened, synchronize, reopened, edited]`, since listing `edited` alone would stop it running on new commits. Where `main` requires its `instructions` job, a failure for a reason outside the change blocks every pull request, so keep its failures to the change under review, and bound every wait.

- Where `main` merges through a merge queue, add `merge_group` with `types: [checks_requested]` to this workflow, as to every workflow whose checks `main` requires, or the queue never merges. The gate then counts each queued commit against its first parent, the commit queued before it, so that changes that each pass alone are counted together. That holds only where the queue makes one commit of each pull request, as a squash merge does: check that `HEAD^1` is the commit that the queue's ref, `gh-readonly-queue/<base>/pr-<number>-<sha>`, names, and fail otherwise. A `merge_group` event carries no description, so read the queued pull request's number from that ref and its description with `gh api`, which needs `pull-requests: read`. A queue run's failure does not show on the pull request's own checks, so say in it which pull request it counted.

- Install valgrind with a timeout on each attempt and up to three attempts a short pause apart, so that a flaky mirror is tried again and a real failure fails within minutes rather than at the job's timeout. Run `timeout` on each `apt-get` itself, not on a shell around them, so that its kill reaches an `apt-get` that ignores `TERM`, and report each failed attempt's exit status:

  ```sh
  for attempt in 1 2 3; do
    if sudo timeout --kill-after=10s 2m apt-get update &&
      sudo timeout --kill-after=10s 3m apt-get install --yes valgrind; then
      exit 0
    else
      status=$?
    fi
    echo "::warning::installing valgrind failed with exit status $status, attempt $attempt of 3"
    if [ "$attempt" -lt 3 ]; then sleep 15; fi
  done
  echo "::error::installing valgrind failed 3 times"
  exit 1
  ```

- Download each input that the workloads need, such as a document pinned at a revision, with a timeout on each attempt and up to three attempts a pause apart, to a temporary path, and check it against its recorded SHA-256 once, after the download: keep it, by renaming it, only where it matches, and delete it otherwise, so that no unchecked file reaches a cache. Fail at once, naming the input, on a client error other than 408 or 429, on a redirect that is not followed, and on a checksum mismatch, which no other attempt fixes; try again on any other failure, such as a timeout, a DNS failure, a refused or lost connection, or a server error. Do not use curl's `--retry-all-errors`, which with `--fail` retries a 404 too.

- Warm its caches from `main`. A run restores only caches saved on its own ref, on its pull request's base branch, or on the default branch, and the gate never runs on `main`, so without them every pull request's first run and every queued commit builds everything and downloads every input again. Add a `warm` job to the same workflow, triggered by `push` to `main`, with `if: github.event_name == 'push'` on it, `if: github.event_name != 'push'` on the gate's job, and `contents: read` as its only permission. Give it the gate's steps that make a cache, unchanged, with the same workflow and job `env` and the same installed toolchains, so that each key is the same: `Swatinem/rust-cache`, through `setup-rust-toolchain`, keys on `cache-shared-key`, the runner, `rustc -vV` of each installed toolchain, the environment variables that start with `CARGO`, `RUST`, `CC`, `CFLAGS`, `CXX`, or `CMAKE`, and the Cargo manifests, lockfile, `.cargo/config.toml`, and toolchain files, and `actions/cache` on its path and key. Then build and download what the gate does, without installing valgrind or counting: the Bake tasks and the workloads, with the gate's `workloads-command`, and the driver, with `cargo build --release --locked --package PACKAGE` and the driver's `--example` or `--bin`, from `[workspace.metadata.base-benchmark.instructions]`, once into each of the target directories that the gate builds it in under `target/base-benchmark/instructions`, set as `CARGO_TARGET_DIR`: `target-base` and `target-head` in `base-benchmark` 0.4. A cache saved under a key is never replaced, so set `cache-on-failure: false` on its toolchain step, and do not cancel a warm run in progress, such as with `cancel-in-progress: ${{ github.event_name != 'push' }}`: a partial cache would stay until the key changes.
