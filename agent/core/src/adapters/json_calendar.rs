use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use serde::{Deserialize, Serialize};

use crate::domain::calendar::CalendarAddress;
use crate::ports::CalendarRepository;

/// Keeps the address of the calendar in a JSON file of its own, away from the configuration that people share.
pub struct JsonCalendarRepository {
    path: PathBuf,
}

#[derive(Default, Serialize, Deserialize)]
struct File {
    address: Option<CalendarAddress>,
}

impl JsonCalendarRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl CalendarRepository for JsonCalendarRepository {
    fn load(&self) -> anyhow::Result<Option<CalendarAddress>> {
        if !self.path.exists() {
            return Ok(None);
        }
        let text = fs::read_to_string(&self.path).with_context(|| format!("could not read {}", self.path.display()))?;
        let file: File = serde_json::from_str(&text).with_context(|| format!("{} is damaged", self.path.display()))?;
        Ok(file.address)
    }

    /// Writes another file and then swaps them, so a power cut can't leave half an address.
    fn save(&self, address: Option<&CalendarAddress>) -> anyhow::Result<()> {
        let file = File {
            address: address.cloned(),
        };
        let new = self.path.with_extension("json.new");
        fs::write(&new, serde_json::to_string_pretty(&file)?)
            .and_then(|()| fs::rename(&new, &self.path))
            .with_context(|| format!("could not write {}", self.path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_removes_the_address() {
        let dir = std::env::temp_dir().join(format!("upcycle-test-{}-calendar", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let repo = JsonCalendarRepository::new(dir.join("calendar.json"));
        assert_eq!(repo.load().unwrap(), None);
        let address = CalendarAddress::new("https://example.com/me.ics").unwrap();
        repo.save(Some(&address)).unwrap();
        assert_eq!(repo.load().unwrap(), Some(address));
        repo.save(None).unwrap();
        assert_eq!(repo.load().unwrap(), None);
        assert!(
            !fs::read_to_string(dir.join("calendar.json"))
                .unwrap()
                .contains("example")
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
