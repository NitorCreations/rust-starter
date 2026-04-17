//! Application entry point.

// `mod` declares a module — Rust looks for `version.rs` or `version/mod.rs`.
mod version;

fn main() {
    println!("Hello, world!");
    println!("{}", version::VERSION_STRING);
    println!("Hello, world!");
}
