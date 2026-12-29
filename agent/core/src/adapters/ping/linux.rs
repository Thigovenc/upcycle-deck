//! Through the `ping` command, because programs need special rights to send one themselves.

use std::net::Ipv4Addr;
use std::process::Command;

use anyhow::Context;

use super::PATIENCE;

/// `None` without an answer.
pub fn ping(server: Ipv4Addr) -> anyhow::Result<Option<u32>> {
    let seconds = (PATIENCE / 1000).to_string();
    let output = Command::new("ping")
        .args(["-n", "-c", "1", "-W", &seconds, &server.to_string()])
        .env("LC_ALL", "C")
        .output()
        .context("could not run ping")?;
    Ok(time(&String::from_utf8_lossy(&output.stdout)))
}

/// From `64 bytes from 1.1.1.1: icmp_seq=1 ttl=57 time=12.3 ms`.
fn time(output: &str) -> Option<u32> {
    let (_, rest) = output.split_once("time=")?;
    let ms: f32 = rest.split_whitespace().next()?.parse().ok()?;
    Some(ms.round() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_time() {
        let answer =
            "PING 1.1.1.1 (1.1.1.1) 56(84) bytes of data.\n64 bytes from 1.1.1.1: icmp_seq=1 ttl=57 time=12.3 ms\n";
        assert_eq!(time(answer), Some(12));
        assert_eq!(
            time("1 packets transmitted, 0 received, 100% packet loss, time 0ms"),
            None
        );
    }
}
