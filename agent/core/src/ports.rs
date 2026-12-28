//! Ports: what the application needs from the outside world. Adapters implement them.

use thiserror::Error;

use crate::domain::action::Action;
use crate::domain::config::AgentConfig;
use crate::domain::device::PairedDevice;
use crate::domain::processes::Process;
use crate::domain::wellness::WaterDay;

/// Reads one thing about this computer. Takes `&mut self` because many compare with the previous reading.
pub trait StatsSource: Send {
    type Reading;
    fn sample(&mut self) -> anyhow::Result<Self::Reading>;
}

/// Lists the processes of this computer and ends them.
pub trait ProcessControl: Send {
    fn list(&mut self) -> anyhow::Result<Vec<Process>>;
    /// Asks the system to end a process. Listing again tells whether it did.
    fn end(&mut self, pid: u32);
    fn total_memory(&self) -> u64;
    fn own_pid(&self) -> u32;
}

/// Carries out an action on this computer.
pub trait ActionRunner: Send + Sync {
    fn run(&self, action: &Action) -> Result<(), RunError>;
}

/// Keeps the agent's configuration.
pub trait ConfigRepository: Send + Sync {
    fn load(&self) -> anyhow::Result<AgentConfig>;
    fn save(&self, config: &AgentConfig) -> anyhow::Result<()>;
}

/// Remembers the paired devices.
pub trait DeviceRepository: Send + Sync {
    fn load(&self) -> anyhow::Result<Vec<PairedDevice>>;
    fn save(&self, devices: &[PairedDevice]) -> anyhow::Result<()>;
}

/// Remembers the water marked today.
pub trait WaterRepository: Send + Sync {
    fn load(&self) -> anyhow::Result<WaterDay>;
    fn save(&self, day: &WaterDay) -> anyhow::Result<()>;
}

#[derive(Debug, Error, PartialEq)]
pub enum RunError {
    #[error("'{target}' {reason}")]
    Start { target: String, reason: String },
}
