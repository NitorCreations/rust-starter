---
description: Code organization and file structure for rust-starter
trigger: glob
globs: src/**, tests/**, build.rs
paths:
  - "src/**"
  - "tests/**"
  - "build.rs"
alwaysApply: false
---

# Code organization

## Crate layout

- `src/lib.rs` holds the reusable library functions.
  `src/main.rs` is a thin binary that calls the library.
- `build.rs` gathers build metadata into compile-time environment variables,
  and `src/version.rs` exposes them to the binary.
- Unit tests sit next to the code in a root-level `#[cfg(test)]` module.
  Integration tests that use only the public API live in `tests/`.
- Never nest modules inside test modules.

## Rust declaration order

Keep `use` imports at the top of each file or module, never inside functions.
Order items within a Rust file or module as follows:

1. Module-level constants and statics.
2. Structs (public before private).
3. Enums (public before private).
4. Trait implementations and inherent `impl` blocks, in the order their types are defined.
5. Public functions.
6. Private functions.
7. The `#[cfg(test)]` module.

Within an `impl` block, put constructors and factories first
(`new`, `default`, `from_*`, and builder-style `with_*` methods that return `Self`),
then public instance methods, public associated functions, private instance methods, and private associated functions.

## Style

- Rust 2024 edition, with clippy pedantic and nursery lints enabled in `Cargo.toml`.
  Keep `cargo clippy --all-targets -- -Dwarnings` clean.
- Do not use plain `unwrap`. Use proper error handling, or `.expect()` in constants, build scripts, and tests.
- Give every `#[allow]` or `#[expect]` a `reason = "..."`, and prefer `#[expect]` for intentional exceptions.
- Use descriptive full names, no single character variables.
- Prefer small structs with named fields over tuples unless the tuple is trivially obvious.
- Use named constants instead of unexplained magic literals.
- Around 1000 lines of non-test code is a signal to split a file by concern, not a hard limit.
