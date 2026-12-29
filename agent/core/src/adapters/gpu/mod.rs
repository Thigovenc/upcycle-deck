//! The graphics card of this computer: the one with the most memory, if there are more.

pub mod linux;
#[cfg(windows)]
pub mod windows;

#[cfg(not(windows))]
pub use linux::LinuxGpu as SystemGpu;
#[cfg(windows)]
pub use windows::WindowsGpu as SystemGpu;
