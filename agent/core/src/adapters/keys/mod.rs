//! Presses keyboard shortcuts on this computer, in whichever window has the focus.

pub mod linux;
#[cfg(windows)]
pub mod windows;

#[cfg(not(windows))]
pub use linux::press;
#[cfg(windows)]
pub use windows::press;
