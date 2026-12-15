use weifmt::{parse_wei, FormatError};

#[test]
fn accepts_leading_plus() {
    assert_eq!(parse_wei("+42"), Ok(42));
}

#[test]
fn rejects_lone_plus() {
    assert_eq!(parse_wei("+"), Err(FormatError::Empty));
}
