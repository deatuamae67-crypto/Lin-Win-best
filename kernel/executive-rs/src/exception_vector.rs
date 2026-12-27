pub const fn error_code(v: u8) -> bool {
    matches!(v, 8 | 10 | 11 | 12 | 13 | 14 | 17 | 21 | 29 | 30)
}
#[test]
fn pf() {
    assert!(error_code(14));
    assert!(!error_code(3));
}
