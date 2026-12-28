use serde::{Deserialize, Serialize};

/// A phone (or browser) allowed to use this agent. Only a hash of its key is kept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairedDevice {
    pub id: String,
    pub name: String,
    pub key_hash: String,
}

/// The name comes from the device, so keep it short and free of characters that could disturb a terminal.
pub fn clean_name(name: &str) -> String {
    let name: String = name.chars().filter(|c| !c.is_control()).take(40).collect();
    match name.trim() {
        "" => "Unnamed device".into(),
        name => name.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_names() {
        assert_eq!(clean_name(" Moto G \u{1b}[2J\n"), "Moto G [2J");
        assert_eq!(clean_name("\n"), "Unnamed device");
        assert_eq!(clean_name(&"x".repeat(100)).len(), 40);
    }
}
