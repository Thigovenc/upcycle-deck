use super::*;

#[test]
fn cleans_names() {
    assert_eq!(clean_name(" Moto G \u{1b}[2J\n"), "Moto G [2J");
    assert_eq!(clean_name("\n"), "Unnamed device");
    assert_eq!(clean_name(&"x".repeat(100)).len(), 40);
}
