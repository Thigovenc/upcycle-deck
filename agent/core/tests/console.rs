use super::*;
use crate::application::config::tests::service as config_service;
use crate::application::invitation::tests::inviter;
use crate::bus::EventBus;

fn console() -> Console {
    Console {
        inviter: Arc::new(inviter()),
        configs: Arc::new(config_service(Arc::new(EventBus::new(4))).0),
    }
}

#[test]
fn shows_a_code_that_works() {
    let console = console();
    let screen = console.answer("").unwrap();
    let code = screen
        .split("/pair?code=")
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .unwrap();
    assert!(console.inviter.pairing.pair(code, "Phone").is_ok());
}

#[test]
fn lists_and_changes_the_theme() {
    let console = console();
    assert_eq!(
        console.answer("theme").unwrap(),
        "  * retro\n    modern\n    terminal\n    minimal\n    eink"
    );
    assert!(console.answer("theme modern").unwrap().contains("modern"));
    assert_eq!(
        console.answer("theme").unwrap(),
        "    retro\n  * modern\n    terminal\n    minimal\n    eink"
    );
    assert!(console.answer("theme neon").is_err());
}

#[test]
fn lists_and_forgets_devices() {
    let console = console();
    let code = console.inviter.pairing.new_code().unwrap();
    console.inviter.pairing.pair(&code, "Moto G").unwrap();
    assert_eq!(console.answer("devices").unwrap(), "  1. Moto G");
    for wrong in ["forget 0", "forget 2", "forget x"] {
        assert!(console.answer(wrong).unwrap().contains("no device"));
    }
    assert!(console.answer("forget 1").unwrap().contains("Moto G"));
    assert!(console.inviter.pairing.devices().is_empty());
}
