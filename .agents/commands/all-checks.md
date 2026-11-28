---
name: all-checks
description: Run the complete rust-starter verification suite, fix issues, and report remaining coverage gaps.
argument-hint: "[check-only] [coverage] [additional instructions]"
---

# Run all checks

Run the project's checks, not just a plan or a list of commands.
Arguments: $ARGUMENTS
Treat arguments or instructions appended to this command as the requested mode and constraints.
If the arguments line still shows a literal `$ARGUMENTS` placeholder, use the text the user wrote after the command.
Default to fixing issues found by the checks and rerunning affected validation.
`check-only` runs non-autofixing checks and reports issues without editing tracked source, configuration, or lockfiles.
Do not use autofixing commands in check-only mode.
State the selected mode and opt-in tiers before starting.

Optional tier flag:

- `coverage`: collect a `cargo-llvm-cov` report.

## Preparation

Read `AGENTS.md`, `README.md`, `prek.toml`, and `.github/workflows/rust.yml` first.
The current files are authoritative if this checklist becomes stale.

1. Record `git status --short`, the host OS and architecture, and the toolchain versions
   (`cargo`, `rustc`, `cargo-nextest`, `cargo-llvm-cov`, `prek`).
   Preserve existing work.
   Do not stage, commit, or run destructive Git commands.
   Do not silently install global tools or alter toolchain defaults.
2. Run independent checks separately so one failure does not hide later checks.
   Preserve exit codes when capturing logs.

## Rust

1. `cargo fmt --check` (or `cargo fmt` when fixing).
2. `cargo clippy --all-targets --locked -- -Dwarnings`
   (in fix mode, `cargo clippy --all-targets --fix --allow-dirty` first, then the strict check).
3. `cargo build --locked` and `cargo build --release --locked`.
4. `cargo test --locked --no-fail-fast`, which also runs the README and doc examples.
5. `cargo run` to confirm the binary prints its version and leap-year output.
6. In fix mode, run `prek run --all-files` as a final check and review any hook edits.
   Do not run autofixing hooks in `check-only` mode.

`.cargo/config.toml` builds with `target-cpu=native`, which CI overrides with an empty `RUSTFLAGS`.
Do not claim the CI matrix (Linux, macOS, and Windows) passed from a single local run.

## Coverage (when requested)

`cargo llvm-cov --html` and `cargo llvm-cov report --summary-only`
(report at `target/llvm-cov/html/index.html`).

## Completion and reporting

Wait for every started check and record its exit status.
Keep passing, failing, blocked, and skipped outcomes distinct, including exact commands.
Report a check that could not run because of a missing tool as blocked, not passed.

Unless `check-only` was requested, fix issues with minimal scoped changes,
inspect every autofix, and rerun affected checks until they pass or a concrete blocker remains.
In `check-only` mode, report findings and suggested fixes without applying them.
Never weaken tests or lints to obtain a pass.

Finish with failures first, coverage artifact paths, validation gaps,
the host OS and architecture actually checked,
and a final `git status --short` comparison identifying any unexpected modifications.
