//! The player and the volume of this computer.

pub mod linux;
#[cfg(windows)]
pub mod windows;

#[cfg(not(windows))]
pub use linux::LinuxMedia as SystemMedia;
#[cfg(windows)]
pub use windows::WindowsMedia as SystemMedia;

/// Pictures larger than this are not worth sending to a phone.
const LARGEST_COVER: u64 = 5 * 1024 * 1024;
