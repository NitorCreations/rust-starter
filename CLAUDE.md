# CLAUDE.md

## Project Overview

Rust starter example project.

## Commands

After making code changes, always run:

```shell
cargo clippy --all-targets --fix --allow-dirty
cargo fmt
cargo test
```

## Code Organization

All Rust source files should be organized in this order:

1. Structs (public before private)
2. Enums (public before private)
3. Trait implementations and impl blocks (in the order structs/enums are defined)
4. Public functions
5. Private functions
6. Test modules

Within implementation blocks:

- Public methods before private methods
- Associated functions (those without `self` parameter) last

## Code Style and Conventions

- Uses Rust 2024 edition
- Clippy is configured with pedantic and nursery lints enabled
- Do not use plain unwrap. Use proper error handling or `.expect()` in constants and test cases.
- Use descriptive variable and function names. No single character variables.
- Prefer full names over abbreviations. For example: `directories` instead of `dirs`.
- Create docstrings for structs and functions.
- Avoid trailing comments.
- All `use` imports must be at the top of the file. Never import inside functions.
