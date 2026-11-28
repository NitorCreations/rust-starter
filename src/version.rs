//! Compile-time build metadata constants.
//!
//! `build.rs` sets env vars via `cargo:rustc-env=KEY=VALUE`,
//! then here we read them at compile time and bake them into the binary.

/// Full version string for display. `pub` = visible outside this module.
/// `static` = fixed memory address for the program's lifetime (vs `const` which inlines at each use site).
/// `&str` = borrowed string slice (pointer + length, no heap allocation).
/// `env!()` = a macro that reads env vars set by `build.rs`.
pub static VERSION_STRING: &str = env!("VERSION_STRING");

/// `#[expect(unused)]` suppresses "unused" variable warnings similar to `#[allow(unused)]`,
/// but warns if the item becomes used (so you remember to remove the now unneeded attribute).
#[expect(unused)]
pub static BUILD_TIME: &str = env!("BUILD_TIME");
#[expect(unused)]
pub static GIT_BRANCH: &str = env!("GIT_BRANCH");
#[expect(unused)]
pub static GIT_COMMIT: &str = env!("GIT_COMMIT");
#[expect(unused)]
pub static PACKAGE_VERSION: &str = env!("VERSION");
#[expect(unused)]
pub static RUST_VERSION: &str = env!("RUST_VERSION");
