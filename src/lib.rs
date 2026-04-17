//! # Rust Starter
//!
//! A starter example project demonstrating common Rust patterns
//! including date/time handling with [`chrono`] crate.

// Includes README.md content in the generated `cargo doc` documentation.
// Any Rust code blocks in the README are compiled and run as doctests by `cargo test`.
#![doc = include_str!("../README.md")]

use chrono::{Datelike, NaiveDate};

/// Checks whether the given year is a leap year.
///
/// # Examples
///
/// ```
/// assert!(rust_starter::is_leap_year(2024));
/// assert!(!rust_starter::is_leap_year(2023));
/// assert!(!rust_starter::is_leap_year(1900));
/// assert!(rust_starter::is_leap_year(2000));
/// ```
#[must_use]
pub const fn is_leap_year(year: i32) -> bool {
    NaiveDate::from_ymd_opt(year, 2, 29).is_some()
}

/// Returns the number of days in the given month.
///
/// # Examples
///
/// ```
/// assert_eq!(rust_starter::days_in_month(2025, 4), Some(30));
/// assert_eq!(rust_starter::days_in_month(2024, 2), Some(29));
/// assert_eq!(rust_starter::days_in_month(2025, 2), Some(28));
/// assert_eq!(rust_starter::days_in_month(2025, 13), None);
/// ```
#[must_use]
pub fn days_in_month(year: i32, month: u32) -> Option<u32> {
    let first = NaiveDate::from_ymd_opt(year, month, 1)?;
    let next = first.checked_add_months(chrono::Months::new(1))?.pred_opt()?;
    Some(next.day())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_year_detection() {
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2023));
        assert!(!is_leap_year(2100));
    }

    #[test]
    fn days_in_month_regular() {
        assert_eq!(days_in_month(2025, 1), Some(31));
        assert_eq!(days_in_month(2025, 4), Some(30));
        assert_eq!(days_in_month(2025, 2), Some(28));
    }

    #[test]
    fn days_in_month_leap_february() {
        assert_eq!(days_in_month(2024, 2), Some(29));
    }

    #[test]
    fn days_in_month_invalid() {
        assert_eq!(days_in_month(2025, 0), None);
        assert_eq!(days_in_month(2025, 13), None);
    }
}
