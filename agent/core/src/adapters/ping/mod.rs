//! How long a public server on the internet takes to answer.

use std::net::Ipv4Addr;

use crate::domain::stats::PingSnapshot;
use crate::ports::StatsSource;

pub mod linux;
#[cfg(windows)]
pub mod windows;

#[cfg(not(windows))]
use linux::ping;
#[cfg(windows)]
use windows::ping;

/// Cloudflare's public server, which is close to most places and answers pings. An address and not a
/// name, so the time to look the name up doesn't count.
const SERVER: Ipv4Addr = Ipv4Addr::new(1, 1, 1, 1);
/// In milliseconds.
const PATIENCE: u32 = 1000;

pub struct SystemPing;

impl StatsSource for SystemPing {
    type Reading = PingSnapshot;

    fn sample(&mut self) -> anyhow::Result<PingSnapshot> {
        Ok(PingSnapshot {
            server: SERVER.to_string(),
            ms: ping(SERVER)?,
        })
    }
}
