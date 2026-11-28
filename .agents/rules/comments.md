---
description: Commenting and documentation conventions for rust-starter sources and docs
trigger: glob
globs: src/**, tests/**, build.rs, *.md
paths:
  - "src/**"
  - "tests/**"
  - "build.rs"
  - "*.md"
alwaysApply: false
---

# Commenting conventions

## Comment formatting

Comments in code and files that a change touches, and the documentation related to them, may be reformatted.
Leave comments in files the change does not touch as they are, unless asked to reformat them.

Use [Semantic Line Breaks](https://sembr.org/) in Markdown, comments, and doc comments.
Start a new line at sentence boundaries or natural clause boundaries.
Target about 120 characters per line, but prefer a clean sentence break over a strict width.

- Avoid dashes and semicolons in prose. Use commas and periods to separate ideas.
- Avoid trailing end-of-line comments. Put a comment on its own line above the code.
- Avoid banner comments.
- This project is a teaching example.
  Explanatory comments about Rust concepts (such as what `mod`, `.expect()`, or `map_or_else` do) are intentional.
  Keep them accurate when the code changes.

## Comments describe the current state, not change history

Comments, including doc, block, and line comments and those in TOML and YAML,
must document what the code currently does and why.
Do not narrate the change that introduced the code or what something "used to" do.
Avoid phrases like "Previously...", "No longer...", "Now...", or "This PR / commit...".
A reader of the merged file should be able to understand the comment
without any knowledge of the diff that produced it.

## Item documentation

- Start every Rust source file with `//!` module-level documentation describing its purpose.
- Create docstrings for structs and functions, including non-obvious behavior and edge cases.
- Add an `# Errors` section to fallible public functions and `# Panics` where a public function can panic.
- Keep doc examples compiling, since `cargo test` runs them, including the README examples.
- When one field of a struct has a doc comment, give every field one.
  Document either every variant in an enum or none of them.
