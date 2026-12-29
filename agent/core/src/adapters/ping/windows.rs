use std::net::Ipv4Addr;

use anyhow::Context;
use windows::Win32::NetworkManagement::IpHelper::{ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho};

use super::PATIENCE;

/// `None` without an answer.
pub fn ping(server: Ipv4Addr) -> anyhow::Result<Option<u32>> {
    let data = [0u8; 32];
    // Room for the answer, the data that comes back with it and an error, aligned for the answer.
    let mut answer = [ICMP_ECHO_REPLY::default(); 4];
    // SAFETY: both buffers outlive the call, which gets their real sizes.
    unsafe {
        let icmp = IcmpCreateFile().context("could not prepare a ping")?;
        let answers = IcmpSendEcho(
            icmp,
            u32::from_ne_bytes(server.octets()),
            data.as_ptr().cast(),
            data.len() as u16,
            None,
            answer.as_mut_ptr().cast(),
            size_of_val(&answer) as u32,
            PATIENCE,
        );
        let _ = IcmpCloseHandle(icmp);
        // A router on the way may answer that it could not deliver it, with another status.
        Ok((answers > 0 && answer[0].Status == 0).then_some(answer[0].RoundTripTime))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pings_this_computer() {
        assert!(ping(Ipv4Addr::LOCALHOST).unwrap().is_some_and(|ms| ms < 1000));
    }
}
