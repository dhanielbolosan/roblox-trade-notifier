//! Tests for `picture.rs`. Run them with `cargo test`.

use super::*;

#[test]
fn formats_thousands() {
    assert_eq!(format_robux(999), "999");
    assert_eq!(format_robux(4999), "4,999");
    assert_eq!(format_robux(1234567), "1,234,567");
}

#[test]
fn shortens_like_the_mockup() {
    assert_eq!(shorten_number(999), "999");
    assert_eq!(shorten_number(4923), "4.9K");
    assert_eq!(shorten_number(6000), "6K");
    assert_eq!(shorten_number(1234567), "1.23M");
}

#[test]
fn keeps_two_decimals_in_notifications() {
    assert_eq!(shorten_with_decimals(999), "999");
    assert_eq!(shorten_with_decimals(44000), "44.00K");
    assert_eq!(shorten_with_decimals(42258), "42.26K");
    assert_eq!(shorten_with_decimals(1234567), "1.23M");
}
