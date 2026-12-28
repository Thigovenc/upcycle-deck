use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, UdpSocket};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use axum_server::Handle;
use axum_server::tls_rustls::RustlsConfig;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use upcycle_agent::adapters::json_config::JsonConfigRepository;
use upcycle_agent::adapters::sysinfo_cpu::SysinfoCpu;
use upcycle_agent::adapters::system_runner::SystemActionRunner;
use upcycle_agent::adapters::tls_identity::TlsIdentity;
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
    let identity = TlsIdentity::load_or_create(&repo.path().with_file_name("identity.pem"))?;
    let tls = RustlsConfig::from_config(Arc::new(identity.server_config()?));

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
    let listener = TcpListener::bind(addr).with_context(|| format!("could not listen on {addr}"))?;

    println!();
    println!("  Upcycle Deck agent is running.");
    println!("  On this computer:  https://127.0.0.1:{}/panel/", args.port);
    if args.lan {
        match lan_ip() {
            Some(lan) => println!("  On the phone:      https://{lan}:{}", args.port),
            None => println!("  On the phone:      https://<this computer's IP>:{}", args.port),
        }
    } else {
        println!(
            "  Phone over USB:    adb reverse tcp:{0} tcp:{0}, then https://127.0.0.1:{0}",
            args.port
        );
        println!("  Phone over Wi-Fi:  restart with --lan");
    }
    println!();
    println!("  On the first connection the phone shows a code. It must be exactly this one:");
    for line in identity.fingerprint().lines() {
        println!("    {line}");
    }
    if args.lan {
        println!();
        println!("  Preview: the connection is encrypted, but any device on this network can still connect");
        println!("  and press the buttons. Use --lan only on a network you trust.");
    }
    println!();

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

/// The address other devices on the network use to reach this computer. No packet is sent.
fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.168.0.1:80").ok()?;
    socket.local_addr().ok().map(|a| a.ip()).filter(|ip| !ip.is_loopback())
}
