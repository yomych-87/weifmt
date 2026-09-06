use weifmt::{format_ether, format_with_decimals, parse_wei, FormatError};

#[test]
fn formats_one_ether() {
    assert_eq!(format_ether(1_000_000_000_000_000_000), "1");
}

#[test]
fn formats_fractional_ether() {
    assert_eq!(format_ether(1_234_500_000_000_000_000), "1.2345");
}

#[test]
fn trims_trailing_zeros() {
    assert_eq!(format_ether(1_500_000_000_000_000_000), "1.5");
}

#[test]
fn formats_smallest_unit() {
    assert_eq!(format_ether(1), "0.000000000000000001");
}

#[test]
fn formats_zero() {
    assert_eq!(format_ether(0), "0");
}

#[test]
fn limits_fractional_digits() {
    assert_eq!(format_with_decimals(1_234_567_000_000_000_000, 6), "1.234567");
}

#[test]
fn truncates_below_requested_precision() {
    assert_eq!(format_with_decimals(1, 6), "0");
}

#[test]
fn parses_plain_digits() {
    assert_eq!(
        parse_wei("1234500000000000000"),
        Ok(1_234_500_000_000_000_000)
    );
}

#[test]
fn parses_with_surrounding_space() {
    assert_eq!(parse_wei(" 42 "), Ok(42));
}

#[test]
fn rejects_negative() {
    assert_eq!(parse_wei("-1"), Err(FormatError::Negative));
}

#[test]
fn rejects_letters() {
    assert_eq!(
        parse_wei("12x"),
        Err(FormatError::InvalidDigit { index: 2, ch: 'x' })
    );
}

#[test]
fn rejects_empty() {
    assert_eq!(parse_wei("   "), Err(FormatError::Empty));
}

#[test]
fn rejects_overflow() {
    let too_big = "340282366920938463463374607431768211456";
    assert_eq!(parse_wei(too_big), Err(FormatError::Overflow));
}
