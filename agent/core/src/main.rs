use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, UdpSocket};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use axum_server::Handle;
use axum_server::tls_rustls::RustlsConfig;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use upcycle_agent::adapters::adb::{self, PHONE_PORT};
use upcycle_agent::adapters::json_config::JsonConfigRepository;
use upcycle_agent::adapters::json_devices::JsonDeviceRepository;
use upcycle_agent::adapters::mdns::Announcement;
use upcycle_agent::adapters::sysinfo_cpu::SysinfoCpu;
use upcycle_agent::adapters::system_runner::SystemActionRunner;
use upcycle_agent::adapters::tls_identity::TlsIdentity;
use upcycle_agent::api::{self, AppState};
use upcycle_agent::application::actions::ActionService;
use upcycle_agent::application::collector::run_cpu_collector;
use upcycle_agent::application::pairing::PairingService;
use upcycle_agent::application::theme::ThemeService;
use upcycle_agent::bus::EventBus;
use upcycle_agent::console::{Console, HELP};
use upcycle_agent::ports::ConfigRepository;

/// Upcycle Deck agent: serves the panel and live data to your old phone.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Port to listen on.
    #[arg(long, default_value_t = 8765)]
    port: u16,

    /// Listen on the local network so the phone can connect over Wi-Fi.
    /// Without it the agent only answers on this computer and over a USB cable.
    #[arg(long)]
    lan: bool,

    /// Do not look for phones on the USB cable.
    #[arg(long)]
    no_usb: bool,

    /// Configuration file (created on first start).
    #[arg(long)]
    config: Option<PathBuf>,

    /// Folder with the built panel (`panel/dist`).
    #[arg(long)]
    panel_dir: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();
    let args = Args::parse();

    // Composition root: pick the adapters and wire them to the use cases.
    let repo = Arc::new(JsonConfigRepository::new(
        args.config.unwrap_or_else(JsonConfigRepository::default_path),
    ));
    let config = repo.load()?;
    tracing::info!(path = %repo.path().display(), "configuration loaded");
    let identity = TlsIdentity::load_or_create(&repo.path().with_file_name("identity.pem"))?;
    let devices = JsonDeviceRepository::new(repo.path().with_file_name("devices.json"));
    let pairing = Arc::new(PairingService::new(Arc::new(devices))?);
    let tls = RustlsConfig::from_config(Arc::new(identity.server_config()?));

    let bus = Arc::new(EventBus::new(64));
    let actions = Arc::new(ActionService::new(&config.actions, Arc::new(SystemActionRunner)));
    let themes = Arc::new(ThemeService::new(config.theme.clone(), repo.clone(), bus.clone()));
    let cpu = SysinfoCpu::new()?;
    tokio::spawn(run_cpu_collector(Box::new(cpu), bus.clone(), Duration::from_secs(1)));

    let panel_dir = args.panel_dir.or_else(find_panel_dir);
    match &panel_dir {
        Some(dir) => tracing::info!(dir = %dir.display(), "serving the panel"),
        None => tracing::warn!("panel not found: build it with `pnpm build` in panel/ or pass --panel-dir"),
    }

    let state = AppState {
        config: Arc::new(config),
        actions,
        bus,
        pairing: pairing.clone(),
        themes: themes.clone(),
    };
    let ip = if args.lan {
        IpAddr::V4(Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V4(Ipv4Addr::LOCALHOST)
    };
    let addr = SocketAddr::new(ip, args.port);
    let listener = TcpListener::bind(addr).with_context(|| format!("could not listen on {addr}"))?;

    let console = Console {
        pairing: pairing.clone(),
        themes,
        address: Box::new(move || phone_address(args.lan, args.port)),
        port: args.port,
        fingerprint: identity.fingerprint(),
    };
    // Kept until the end of main: dropping it withdraws the announcement.
    let _announcement = args.lan.then(|| {
        Announcement::start(&identity.fingerprint(), args.port)
            .inspect_err(|err| tracing::warn!("phones won't find this computer if its address changes: {err:#}"))
    });
    println!("\n  Upcycle Deck agent is running.");
    if !args.lan {
        println!("  Phone over Wi-Fi:  restart with --lan");
    }
    if !args.no_usb {
        match adb::find_adb() {
            Some(adb) => {
                println!("  Phone over USB:    turn on USB debugging on the phone and plug it in");
                tokio::spawn(adb::forward_usb(adb, args.port));
            }
            None => println!("  Phone over USB:    install Android's platform-tools (adb) on this computer first"),
        }
    }
    match pairing.devices().len() {
        0 => println!("{}\n", console.answer("")?),
        n => println!("  Paired devices: {n}\n{HELP}\n"),
    }
    std::thread::spawn(move || console.run(std::io::stdin().lock()));

    let handle = Handle::new();
    tokio::spawn({
        let handle = handle.clone();
        async move {
            let _ = tokio::signal::ctrl_c().await;
            // Panels keep their WebSocket open, so don't wait for them forever.
            handle.graceful_shutdown(Some(Duration::from_secs(1)));
        }
    });
    axum_server::from_tcp_rustls(listener, tls)?
        .handle(handle)
        .serve(api::router(state, panel_dir).into_make_service())
        .await?;
    Ok(())
}

/// Looks for `panel/dist` next to the working directory or the executable.
fn find_panel_dir() -> Option<PathBuf> {
    let mut candidates = vec![PathBuf::from("panel/dist"), PathBuf::from("../../panel/dist")];
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
    {
        candidates.push(exe_dir.join("panel"));
    }
    candidates.into_iter().find(|p| p.join("index.html").is_file())
}

fn phone_address(lan: bool, port: u16) -> String {
    match lan_ip() {
        Some(ip) if lan => format!("{ip}:{port}"),
        None if lan => format!("<this computer's IP>:{port}"),
        _ => format!("127.0.0.1:{PHONE_PORT}"),
    }
}

/// The address other devices on the network use to reach this computer. No packet is sent.
fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.168.0.1:80").ok()?;
    socket.local_addr().ok().map(|a| a.ip()).filter(|ip| !ip.is_loopback())
}
