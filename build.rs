//! Cargo build script — runs before compilation.
//! This is completely optional and not needed for normal projects or builds.
//!
//! Added here to demonstrate the build script usage for compile-time constants or generated code.
//! Gathers build metadata and exposes them as compile-time env vars
//! readable via `env!()` macro in source code.

use std::process::Command;

fn main() {
    // These are always set by Cargo. `.expect()` unwraps Ok or panics with the message.
    let name = std::env::var("CARGO_PKG_NAME").expect("CARGO_PKG_NAME not set");
    let version = std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION not set");

    // `Command` spawns an external process (builder pattern).
    // `.output()` returns `Result<Output, Error>`.
    // `.map_or_else(on_err, on_ok)` handles both cases without a `match` block.
    // `String::from_utf8_lossy` converts bytes to a string, replacing invalid UTF-8.
    // Returns an empty string in case of error.
    let git_hash = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .map_or_else(
            |_| String::new(),
            |o| String::from_utf8_lossy(&o.stdout).trim().to_string(),
        );

    let git_branch = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .map_or_else(
            |_| String::new(),
            |o| String::from_utf8_lossy(&o.stdout).trim().to_string(),
        );

    // `.ok()` converts Result -> Option (discards the error).
    // `.and_then()` chains operations that return Option — short-circuits on None.
    let build_time = Command::new("date")
        .args(["-u", "+%Y-%m-%d_%H:%M:%S"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map_or_else(String::new, |s| s.trim().to_string());

    let rust_version = Command::new("rustc").args(["--version"]).output().map_or_else(
        |_| String::new(),
        |o| String::from_utf8_lossy(&o.stdout).trim().to_string(),
    );

    let version_string = format!("{name} {version} {build_time} {git_hash} {git_branch} {rust_version}");

    // `cargo:rustc-env=KEY=VALUE` sets compile-time env vars.
    // Source code reads them with `env!("KEY")` which embeds the value as a `&str` literal.
    println!("cargo:rustc-env=GIT_COMMIT={git_hash}");
    println!("cargo:rustc-env=GIT_BRANCH={git_branch}");
    println!("cargo:rustc-env=BUILD_TIME={build_time}");
    println!("cargo:rustc-env=VERSION={version}");
    println!("cargo:rustc-env=RUST_VERSION={rust_version}");
    println!("cargo:rustc-env=VERSION_STRING={version_string}");

    // Only re-run this script when build.rs itself changes (not on every build).
    println!("cargo:rerun-if-changed=build.rs");
}
