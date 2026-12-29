use super::*;
use crate::application::pairing::tests::service;

pub fn inviter() -> Inviter {
    Inviter {
        pairing: Arc::new(service()),
        address: Box::new(|| "192.168.0.10:8765".into()),
        lan: true,
        port: 8765,
        fingerprint: "AAAA BBBB\nCCCC DDDD".into(),
    }
}

#[test]
fn writes_the_link_the_app_reads() {
    assert_eq!(
        pairing_link("192.168.0.10:8765", "ABCD2345", "AAAA BBBB\nCCCC DDDD"),
        "upcycledeck://pair?address=192.168.0.10:8765&code=ABCD2345&cert=AAAABBBBCCCCDDDD"
    );
}

#[test]
fn invites_with_a_code_that_works() {
    let inviter = inviter();
    let invitation = inviter.invite().unwrap();
    let typed = invitation.code.replace('-', "");
    assert!(invitation.link.contains(&typed) && invitation.browser_url.ends_with(&typed));
    assert!(inviter.pairing.pair(&invitation.code, "Phone").is_ok());
}
