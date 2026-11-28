---
name: update-deps
description: Update rust-starter dependencies, then adapt the code to their release notes.
argument-hint: "[dependency|all] [version] [check-only]"
---

# Update dependencies

Move the crate to newer dependency releases and adapt the code to what changed.
Arguments: $ARGUMENTS
Treat arguments or instructions appended to this command as the dependency, target version, and options.
If the arguments line still shows a literal `$ARGUMENTS` placeholder, use the text the user wrote after the command.
Without a dependency, or with `all`, refresh every dependency.
A named dependency with a version selects that release, and without one its latest release.
`check-only` reports the available updates, the breaking changes, and the code they touch, without editing anything.

Dependencies live in `[dependencies]` in `Cargo.toml`, locked in `Cargo.lock`.

## Find the releases

1. Read the current versions from `Cargo.toml` and `Cargo.lock`.
2. List newer releases, for example with `cargo outdated` or `cargo search <name>`.
   Stop and report if nothing newer exists.
3. For each major or otherwise breaking update, read the release notes of every release up to the target,
   not only the latest, because breaking changes accumulate across skipped releases.

## Update

1. Set a named dependency to the target as a full `major.minor.patch` version.
2. Run `cargo upgrade -i` to also take semver-breaking releases
   (requires `cargo-edit`, installed with `cargo install --locked cargo-edit`).
3. Run `cargo update` to refresh `Cargo.lock`.
4. Summarize every dependency that changed version, and flag any major bump.

## Adapt the code

1. Run `cargo build --all-targets` and fix each compile error at its cause, following the release notes.
2. Search for every API the notes list as changed, because not every break is a compile error.
3. Apply small improvements the new releases enable, and list larger ones for the user.
4. Keep `README.md` examples and `AGENTS.md` accurate, written as current state.

## Verify

Run the checks in `.agents/commands/all-checks.md`.
Do not edit expectations to make a test pass. Find out whether a failure is a regression or an upstream change.

## Report

Do not commit unless the user asks.
A plain lockfile refresh commit uses the message `cargo update`.
Summarize the version changes, each code change and the release note that required it,
improvements applied or left for the user, and the verification results.
