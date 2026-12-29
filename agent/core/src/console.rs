//! Inbound adapter: the terminal the agent runs in. It shows pairing codes, manages paired devices
//! and changes the theme.

use std::io::BufRead;
use std::sync::Arc;

use qrcode::QrCode;
use qrcode::render::unicode::Dense1x2;

use crate::application::config::ConfigService;
use crate::application::invitation::Inviter;
use crate::domain::config::THEMES;

pub struct Console {
    pub inviter: Arc<Inviter>,
    pub configs: Arc<ConfigService>,
}

impl Console {
    /// Answers what is typed until the input ends. Blocks, so give it its own thread.
    pub fn run(&self, input: impl BufRead) {
        for line in input.lines().map_while(Result::ok) {
            match self.answer(&line) {
                Ok(text) => println!("{text}"),
                Err(err) => println!("  {err:#}"),
            }
        }
    }

    pub fn answer(&self, line: &str) -> anyhow::Result<String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[..] {
            [] => self.pairing_screen(),
            ["devices"] => Ok(self.device_list()),
            ["forget", number] => self.forget(number),
            ["theme"] => Ok(self.theme_list()),
            ["theme", id] => {
                self.configs.change_theme(id)?;
                Ok(format!("  The panel now uses the theme {id}."))
            }
            _ => Ok(HELP.into()),
        }
    }

    fn pairing_screen(&self) -> anyhow::Result<String> {
        let invitation = self.inviter.invite()?;
        // Light squares are drawn and dark ones left empty: terminals are usually dark.
        let qr = QrCode::new(&invitation.link)?
            .render::<Dense1x2>()
            .dark_color(Dense1x2::Light)
            .light_color(Dense1x2::Dark)
            .build();
        Ok(format!(
            "\n{qr}\n\n  Scan it with the Upcycle Deck app. It works once, for {} minutes.\n\n  \
             Without a camera, type in the app:\n    Address:  {}\n    Code:     {}\n  \
             and check that the phone then shows exactly this:\n      {}\n\n  \
             To use the panel in this computer's browser instead, open:\n    {}\n\n{HELP}",
            invitation.seconds / 60,
            invitation.address,
            invitation.code,
            invitation.fingerprint.replace('\n', "\n      "),
            invitation.browser_url,
        ))
    }

    fn device_list(&self) -> String {
        let devices = self.inviter.pairing.devices();
        if devices.is_empty() {
            return "  No paired devices. Press Enter to pair one.".into();
        }
        let lines: Vec<String> = devices
            .iter()
            .enumerate()
            .map(|(i, d)| format!("  {}. {}", i + 1, d.name))
            .collect();
        lines.join("\n")
    }

    fn theme_list(&self) -> String {
        let current = &self.configs.current().theme;
        let lines = THEMES.map(|id| format!("  {} {id}", if id == current { "*" } else { " " }));
        lines.join("\n")
    }

    fn forget(&self, number: &str) -> anyhow::Result<String> {
        let devices = self.inviter.pairing.devices();
        let device = number
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| devices.get(i));
        let Some(device) = device else {
            return Ok("  There is no device with that number. Type `devices` to see them.".into());
        };
        self.inviter.pairing.forget(&device.id)?;
        Ok(format!("  {} can no longer connect.", device.name))
    }
}

pub const HELP: &str = "  Enter: pair a device   devices: list them   forget 1: remove one\n  theme modern: change the theme   Ctrl+C: stop";

#[cfg(test)]
mod tests {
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
}
