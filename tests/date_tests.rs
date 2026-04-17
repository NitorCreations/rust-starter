//! Integration tests for the `rust_starter` library.

use rust_starter::{days_in_month, is_leap_year};

#[test]
fn leap_years_across_centuries() {
    assert!(is_leap_year(1600));
    assert!(!is_leap_year(1700));
    assert!(!is_leap_year(1800));
    assert!(!is_leap_year(1900));
    assert!(is_leap_year(2000));
}

#[test]
fn february_days_match_leap_year() {
    for year in 2020..=2030 {
        let feb_days = days_in_month(year, 2).expect("valid month");
        if is_leap_year(year) {
            assert_eq!(feb_days, 29, "year {year} should have 29 days in Feb");
        } else {
            assert_eq!(feb_days, 28, "year {year} should have 28 days in Feb");
        }
    }
}

#[test]
fn all_months_have_expected_days() {
    let expected = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for (index, &days) in expected.iter().enumerate() {
        let month = (index + 1) as u32;
        assert_eq!(
            days_in_month(2025, month),
            Some(days),
            "month {month} should have {days} days"
        );
    }
}

#[test]
fn days_in_month_invalid_month_returns_none() {
    assert_eq!(days_in_month(2025, 0), None);
    assert_eq!(days_in_month(2025, 13), None);
}
