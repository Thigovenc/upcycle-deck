use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use upcycle_agent::adapters::json_config::JsonConfigRepository;
use upcycle_agent::adapters::sysinfo_cpu::SysinfoCpu;
use upcycle_agent::adapters::system_runner::SystemActionRunner;
use upcycle_agent::api::{self, AppState};
use upcycle_agent::application::actions::ActionService;
use upcycle_agent::application::collector::run_cpu_collector;
use upcycle_agent::bus::EventBus;
use upcycle_agent::ports::ConfigRepository;

/// Upcycle Deck agent: serves the panel and live data to your old phone.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Port to listen on.
    #[arg(long, default_value_t = 8765)]
    port: u16,

    /// Listen on the local network so the phone can connect over Wi-Fi.
    /// Without it the agent only answers on this computer (use `adb reverse` for USB).
    #[arg(long)]
    lan: bool,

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
    let repo = JsonConfigRepository::new(args.config.unwrap_or_else(JsonConfigRepository::default_path));
    let config = repo.load()?;
    tracing::info!(path = %repo.path().display(), "configuration loaded");

    let bus = Arc::new(EventBus::new(64));
    let actions = Arc::new(ActionService::new(&config.actions, Arc::new(SystemActionRunner)));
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
    };
    let ip = if args.lan {
        IpAddr::V4(Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V4(Ipv4Addr::LOCALHOST)
    };
    let addr = SocketAddr::new(ip, args.port);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("could not listen on {addr}"))?;

    println!();
    println!("  Upcycle Deck agent is running.");
    println!("  On this computer:  http://127.0.0.1:{}/panel/", args.port);
    if args.lan {
        match lan_ip() {
            Some(lan) => println!("  On the phone:      http://{lan}:{}", args.port),
            None => println!("  On the phone:      http://<this computer's IP>:{}", args.port),
        }
        println!();
        println!("  Phase 1 preview: no pairing or encryption yet. Use --lan only on a network you trust.");
    } else {
        println!(
            "  Phone over USB:    adb reverse tcp:{0} tcp:{0}, then http://127.0.0.1:{0}",
            args.port
        );
        println!("  Phone over Wi-Fi:  restart with --lan");
    }
    println!();

    axum::serve(listener, api::router(state, panel_dir))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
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

/// The address other devices on the network use to reach this computer. No packet is sent.
fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.168.0.1:80").ok()?;
    socket.local_addr().ok().map(|a| a.ip()).filter(|ip| !ip.is_loopback())
}
