//! # Rust Starter
//!
//! A starter example project demonstrating common Rust patterns
//! including date/time handling with [`jiff`] crate.

// Includes README.md content in the generated `cargo doc` documentation.
// Any Rust code blocks in the README are compiled and run as doctests by `cargo test`.
#![doc = include_str!("../README.md")]

use jiff::civil::Date;

/// Checks whether the given year is a leap year.
///
/// Returns `false` for years outside the range supported by [`jiff`] (`-9999..=9999`).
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
pub fn is_leap_year(year: i32) -> bool {
    first_day_of_month(year, 1).is_some_and(Date::in_leap_year)
}

/// Returns the number of days in the given month.
///
/// Returns `None` for an invalid month or a year outside the range supported by [`jiff`].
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
    let first_day = first_day_of_month(year, month)?;
    u32::try_from(first_day.days_in_month()).ok()
}

/// Builds the first day of the given month,
/// converting the arguments to the narrower integer types used by [`jiff`].
fn first_day_of_month(year: i32, month: u32) -> Option<Date> {
    let year = i16::try_from(year).ok()?;
    let month = i8::try_from(month).ok()?;
    Date::new(year, month, 1).ok()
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
