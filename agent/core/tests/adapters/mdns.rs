use super::*;

/// The Android app has the same test: both sides must use the same name.
#[test]
fn is_named_after_the_certificate() {
    assert_eq!(service_name("BA78 16BF 8F01 CFEA\n4141 40DE"), "Upcycle Deck BA7816BF");
}
