use super::*;

#[test]
fn pings_this_computer() {
    assert!(ping(Ipv4Addr::LOCALHOST).unwrap().is_some_and(|ms| ms < 1000));
}
