---
name: code-review
description: Review rust-starter correctness, safety, structure, and tests.
argument-hint: "[changes|base=<ref>] [focus]"
---

# Review the project

Perform an evidence-based code review.
Do not modify code unless the user explicitly requests fixes.
Arguments: $ARGUMENTS
Treat arguments or instructions appended to this command as review target and focus.
If the arguments line still shows a literal `$ARGUMENTS` placeholder, use the text the user wrote after the command.

## Select the target

Default to reviewing the whole crate, not just the latest diff.
Do not infer a narrower scope from an open file or recent conversation.
An explicit file narrows the scope.
`changes` selects staged, unstaged, and non-ignored untracked changes relative to `HEAD`.
`base=<ref>` selects branch changes from the merge base of that ref and `HEAD`, plus local changes.
If an explicitly requested ref is missing, ask rather than guessing a different comparison.
A clean diff is an empty change review, not permission to switch to a whole-project audit.

## Load project guidance

Read `AGENTS.md`, `README.md`, `.agents/rules/code-organization.md`, and `.agents/rules/comments.md`,
and record `git status --short`.
Use repository instructions as the authority, not personal style preferences.
A focused style cleanup belongs in `.agents/commands/guidelines-review.md`.

## Review workflow

1. State the interpreted target and focus before investigating.
2. Inspect implementation, call sites, invariants, error paths, and the tests that establish the contract.
3. Validate each candidate finding with a concrete triggering input and an observable failure.
   Run a focused test or a safe scratch reproduction where practical.
   Distinguish confirmed defects from hypotheses, and drop speculative findings.
4. Run only the checks needed to substantiate findings, in non-autofixing mode.
   Report missing tools as review limits, not code defects.

### Project-specific checklist

- **Date logic**: leap-year rules, month bounds, invalid inputs returning `None`, and boundary years.
- **Build metadata**: `build.rs` failure handling when `git` is unavailable, and rerun triggers.
- **Examples and docs**: README and doc examples compile, run under `cargo test`, and match the API.
- **Teaching comments**: explanations of Rust concepts stay accurate for the current code.
- **Lints and errors**: no plain `unwrap` outside tests and constants, and clippy pedantic and nursery stay clean.

## Report

Put actionable findings first, ordered by severity.
For each finding, give a title, file and line range, triggering conditions, consequence, and evidence.
Use P0 for a critical failure, P1 for a high-impact defect, P2 for a normal defect, and P3 for a low-impact issue.
Then summarize what was inspected, checks run, and remaining gaps.
If there are no confirmed findings, say so and state the review limits.
Verify that the review left existing work unchanged.
