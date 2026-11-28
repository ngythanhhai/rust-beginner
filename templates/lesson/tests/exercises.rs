use {{CRATE_IDENT}}::*;

#[test]
fn ex01_double() {
    assert_eq!(double(2), 4);
    assert_eq!(double(-3), -6);
}
