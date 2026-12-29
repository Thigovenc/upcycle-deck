use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, bail};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::process::Command;

/// Where the app looks for the agent when there is a cable: this port on the phone itself.
/// It is the same whatever port the agent uses. The app has it in `AgentAddress.kt`.
pub const PHONE_PORT: u16 = 8765;

const SERVER: &str = "127.0.0.1:5037";
const RETRY: Duration = Duration::from_secs(5);

/// Makes this agent reachable from every phone plugged in with USB debugging on, for as long as it runs.
/// It gives no access by itself: the phone still has to be paired.
pub async fn forward_usb(adb: PathBuf, agent_port: u16) {
    // Only once: if the person stops the adb server later, leave it stopped.
    if let Err(err) = run(&adb, &["start-server"]).await {
        tracing::warn!("USB is off: {err:#}");
        return;
    }
    loop {
        if let Err(err) = watch(&adb, agent_port).await {
            tracing::debug!("lost the adb server: {err:#}");
        }
        tokio::time::sleep(RETRY).await;
    }
}

/// Follows the list of phones, which the adb server sends again on every change.
async fn watch(adb: &Path, agent_port: u16) -> anyhow::Result<()> {
    let mut server = TcpStream::connect(SERVER).await?;
    let request = "host:track-devices";
    server
        .write_all(format!("{:04x}{request}", request.len()).as_bytes())
        .await?;
    let mut status = [0; 4];
    server.read_exact(&mut status).await?;
    if &status != b"OKAY" {
        bail!("the adb server refused to list the phones");
    }

    let mut known: Vec<Phone> = Vec::new();
    loop {
        let mut length = [0; 4];
        server.read_exact(&mut length).await?;
        let length = usize::from_str_radix(std::str::from_utf8(&length)?, 16)?;
        let mut list = vec![0; length];
        server.read_exact(&mut list).await?;

        let phones = parse(&String::from_utf8_lossy(&list));
        for phone in phones.iter().filter(|phone| !known.contains(phone)) {
            match phone.state.as_str() {
                "device" => connect(adb, &phone.serial, agent_port).await,
                "unauthorized" => tracing::warn!("accept USB debugging on the phone's screen to use the cable"),
                _ => {}
            }
        }
        known = phones;
    }
}

async fn connect(adb: &Path, serial: &str, agent_port: u16) {
    let phone = format!("tcp:{PHONE_PORT}");
    let agent = format!("tcp:{agent_port}");
    match run(adb, &["-s", serial, "reverse", &phone, &agent]).await {
        Ok(()) => tracing::info!(serial, "phone connected over USB"),
        Err(err) => tracing::warn!(serial, "could not use the USB cable: {err:#}"),
    }
}

async fn run(adb: &Path, args: &[&str]) -> anyhow::Result<()> {
    let mut command = Command::new(adb);
    // The installed program has no console, so Windows would open one for adb.
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    // No pipes: the server that adb leaves running would keep them open.
    let status = command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .with_context(|| format!("could not run {}", adb.display()))?;
    if !status.success() {
        bail!("`adb {}` failed", args.join(" "));
    }
    Ok(())
}

#[derive(Debug, PartialEq)]
struct Phone {
    serial: String,
    state: String,
}

/// One phone per line: `serial<TAB>state`.
fn parse(list: &str) -> Vec<Phone> {
    list.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(serial, state)| Phone {
            serial: serial.into(),
            state: state.trim().into(),
        })
        .collect()
}

/// Looks for adb in PATH and where Android Studio installs it.
pub fn find_adb() -> Option<PathBuf> {
    let name = format!("adb{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let sdks = ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .chain(dirs::data_local_dir().map(|dir| dir.join("Android/Sdk"))) // Windows
        .chain(dirs::home_dir().map(|dir| dir.join("Android/Sdk"))) // Linux
        .map(|sdk| sdk.join("platform-tools"));
    std::env::split_paths(&path)
        .chain(sdks)
        .map(|dir| dir.join(&name))
        .find(|file| file.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_list_of_phones() {
        let phones = parse("ZY22ABC\tdevice\nemulator-5554\tunauthorized\n");
        assert_eq!(phones.len(), 2);
        assert_eq!(
            (phones[0].serial.as_str(), phones[0].state.as_str()),
            ("ZY22ABC", "device")
        );
        assert_eq!(phones[1].state, "unauthorized");
        assert!(parse("").is_empty());
    }
}
