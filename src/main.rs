//! Application entry point.

// `mod` declares a module — Rust looks for `version.rs` or `version/mod.rs`.
mod version;

use jiff::ZonedDateTime;
use rust_starter::{days_in_month, is_leap_year};

fn main() {
    println!("Hello, world!");
    println!("{}", version::VERSION_STRING);

    let year = i32::from(ZonedDateTime::now().year());
    println!("{year} is a leap year: {}", is_leap_year(year));

    if let Some(days) = days_in_month(year, 2) {
        println!("February {year} has {days} days");
    }
}
