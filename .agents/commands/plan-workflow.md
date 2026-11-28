---
name: plan-workflow
description: Create or adjust implementation plans following rust-starter commit, testing, coding guideline, and verification standards. Use whenever Plan Mode is active or when creating, updating, or refining an implementation plan.
argument-hint: "[goal or plan to adjust]"
---

# Plan implementation work

Apply these standards whenever Plan Mode is active, when authoring a new implementation plan,
or when adjusting an existing plan.
Arguments: $ARGUMENTS
Treat arguments or instructions appended to this command as the goal, scope, or plan to adjust.
If the arguments line still shows a literal `$ARGUMENTS` placeholder, use the text the user wrote after the command.

## Creating or adjusting a plan

- When creating a new plan, structure every task, test, commit, and verification step around the rules below.
- When adjusting an existing plan, preserve the requested scope and technical direction
  while adding any missing commit, regression test, coding guideline, or verification steps.
- Keep plans proportional to the task complexity without omitting the required testing, commit, or verification steps.
- Plan for the full scope the user asked for.
  Do not infer a narrower scope from the open file or the most recent discussion.

## Task and commit structure

- Structure each subitem or task as one or more logical, self-contained commits.
- Follow `.agents/rules/commit-messages.md` and `.agents/commands/commit.md` for commit splitting and message format,
  and never use `feat:` or `chore:`.
- Include a concise commit body explaining what changed and why.
- Stage with explicit paths, and do not amend existing commits or push changes unless explicitly asked.

## Bugfix and shortcoming tests

- Whenever a task fixes an identified bug, issue, or shortcoming,
  plan test cases that reproduce the issue before implementing the fix.
- Confirm those tests fail against the existing behavior,
  then verify they pass after the fix to prevent future regressions.
- Put unit tests in the root-level `#[cfg(test)]` module next to the code,
  and public API tests in `tests/`.

## Per-task lightweight verification

- Run `cargo fmt`, `cargo clippy --all-targets -- -Dwarnings`, and `cargo test` for each task and commit.
- Run the prek hooks (`prek`, configured in `prek.toml`) for each commit.

## Coding guidelines

- **Structure**: library code in `src/lib.rs`, a thin binary in `src/main.rs`,
  and the Rust item order from `.agents/rules/code-organization.md`
  (constants, structs, enums, impls in type order with constructors first, then functions, then tests).
- **Style**: clippy pedantic and nursery clean, no plain `unwrap` outside tests and constants,
  descriptive full names, and `#[expect(..., reason = "...")]` for intentional lint exceptions.
- **Docs**: `//!` module docs, docstrings for structs and functions, accurate teaching comments,
  current-state comments, semantic line breaks, and README examples kept in sync with the API.
- **Guideline check for larger edits**: include a lightweight pass matching `.agents/commands/guidelines-review.md`.

## Final full verification

- Always include a final task to run the full checks following `.agents/commands/all-checks.md`,
  and fix any findings before finishing.

## Plan checklist

- [ ] The full requested scope is covered
- [ ] Each task maps to one or more logical commits with a concise commit body
- [ ] Every bugfix writes reproducing tests first, then verifies the fix
- [ ] Each task includes targeted checks, tests, and prek hooks
- [ ] Implementation follows the repository coding and documentation guidelines
- [ ] A final task runs the full checks and fixes any findings
