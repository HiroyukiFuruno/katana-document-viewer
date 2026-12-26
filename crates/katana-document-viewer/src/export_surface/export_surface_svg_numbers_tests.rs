use super::parse_leading_number;

#[test]
fn invalid_leading_number_returns_none() {
    assert!(parse_leading_number("not-a-number").is_none());
}
