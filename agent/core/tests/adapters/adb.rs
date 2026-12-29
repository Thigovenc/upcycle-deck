use super::*;

#[test]
fn reads_the_list_of_phones() {
    let phones = parse("ZY22ABC\tdevice\nemulator-5554\tunauthorized\n");
    assert_eq!(phones.len(), 2);
    assert_eq!(
        (phones[0].serial.as_str(), phones[0].state.as_str()),
        ("ZY22ABC", "device")
    );
    assert_eq!(phones[1].state, "unauthorized");
    assert!(parse("").is_empty());
}
