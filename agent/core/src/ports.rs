//! Ports: what the application needs from the outside world. Adapters implement them.

use thiserror::Error;

use crate::domain::action::Action;
use crate::domain::config::AgentConfig;
use crate::domain::device::PairedDevice;
use crate::domain::stats::CpuSnapshot;

/// Reads the CPU. Takes `&mut self` because most sources compare with the previous reading.
pub trait CpuSource: Send {
    fn sample(&mut self) -> anyhow::Result<CpuSnapshot>;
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

#[derive(Debug, Error, PartialEq)]
pub enum RunError {
    #[error("'{target}' {reason}")]
    Start { target: String, reason: String },
}
