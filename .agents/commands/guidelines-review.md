---
name: guidelines-review
description: Apply a lightweight, behavior-preserving cleanup against the project's existing organization and style rules.
argument-hint: "[changes|path] [check-only]"
---

# Review and apply project guidelines

Check the selected code against the repository's existing guidelines and make small, justified cleanup edits.
This is lighter than a full correctness review or an all-checks run.
Arguments: $ARGUMENTS
Treat arguments or instructions appended to this command as file selection and mode.
If the arguments line still shows a literal `$ARGUMENTS` placeholder, use the text the user wrote after the command.
Default to the whole crate, applying safe fixes.
`check-only` reports without editing.

An explicit file or directory narrows the scope.
`changes` limits cleanup to staged, unstaged, and non-ignored untracked changes relative to `HEAD`.
Do not infer `changes` from a dirty working tree.
A clean `changes` selection is a no-op.

## Preparation

Read `AGENTS.md`, `.agents/rules/code-organization.md`, and `.agents/rules/comments.md`.
Record `git status --short` before edits and state the selected scope and mode.
Use written rules as authority. Do not invent new conventions or edit rules to fit code.
Do not stage, commit, or run destructive Git commands.

## Checklist

- Rust item order, impl method order, and imports at file scope, as written in `.agents/rules/code-organization.md`.
  Declaration sorting is subordinate to correctness.
- Root-level test modules, never nested.
- `//!` module docs, docstrings on structs and functions, and `# Errors` sections on fallible public functions.
- Descriptive full names, no plain `unwrap` outside tests and constants, and `#[expect(..., reason = "...")]`.
- Semantic line breaks in Markdown and comments, no trailing comments,
  and comments describing current behavior rather than change history.
- Teaching comments stay accurate. Do not remove them as noise.
- Keep public function signatures, output text, and README examples unchanged in a style-only cleanup.

## Apply safe fixes

Prefer a small coherent batch of behavior-preserving edits.
Review every formatter or lint autofix, and do not run autofixers in `check-only` mode.
If a correctness bug or risky refactor is discovered, report it separately instead of expanding the task.

## Verification

Run `cargo fmt --check` (or `cargo fmt`), `cargo clippy --all-targets -- -Dwarnings`, and `cargo test`.
Escalate to `.agents/commands/all-checks.md` if a change affects public APIs or behavior.

## Completion

Review the final diff for accidental behavior changes and unrelated churn.
Summarize what was inspected, what was corrected, checks run, and deferred items.
In `check-only` mode, provide file-and-line findings tied to the written rule.
Do not claim a full correctness or security audit from this lighter pass.
