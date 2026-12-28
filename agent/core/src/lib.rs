//! Upcycle Deck agent core.
//!
//! Hexagonal layout:
//! - [`domain`]: entities and rules, no I/O.
//! - [`ports`]: traits the application depends on.
//! - [`application`]: use cases built on the ports.
//! - [`adapters`]: implementations of the ports (operating system, files).
//! - [`bus`]: in-process event bus (topics such as `stats.cpu`).
//! - [`api`]: inbound adapter: REST + WebSocket + the panel files.
//! - [`console`]: inbound adapter: pairing codes and devices in the terminal.

pub mod adapters;
pub mod api;
pub mod application;
pub mod bus;
pub mod console;
pub mod domain;
pub mod ports;
