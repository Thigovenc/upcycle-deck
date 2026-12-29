//! Composition root: picks the adapters, wires them to the use cases and runs the agent.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, UdpSocket};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use axum_server::Handle;
use axum_server::tls_rustls::RustlsConfig;
use clap::Parser;

use crate::adapters::adb::{self, PHONE_PORT};
use crate::adapters::calendar::OnlineCalendar;
use crate::adapters::claude_sessions::ClaudeSessions;
use crate::adapters::gpu::SystemGpu;
use crate::adapters::json_calendar::JsonCalendarRepository;
use crate::adapters::json_config::JsonConfigRepository;
use crate::adapters::json_devices::JsonDeviceRepository;
use crate::adapters::json_tasks::JsonTaskRepository;
use crate::adapters::json_water::JsonWaterRepository;
use crate::adapters::mdns::Announcement;
use crate::adapters::media::SystemMedia;
use crate::adapters::ping::SystemPing;
use crate::adapters::sysinfo_processes::SysinfoProcesses;
use crate::adapters::sysinfo_stats::{SysinfoCpu, SysinfoDisks, SysinfoMemory, SysinfoNetwork};
use crate::adapters::system_runner::SystemActionRunner;
use crate::adapters::tls_identity::TlsIdentity;
use crate::api::{self, AppState};
use crate::application::actions::ActionService;
use crate::application::calendar::CalendarService;
use crate::application::collector::{run_collector, run_widget_collector};
use crate::application::config::ConfigService;
use crate::application::invitation::Inviter;
use crate::application::media::MediaService;
use crate::application::pairing::PairingService;
use crate::application::pomodoro::PomodoroService;
use crate::application::processes::ProcessService;
use crate::application::tasks::TaskService;
use crate::application::wellness::WellnessService;
use crate::bus::{Event, EventBus};
use crate::console::{Console, HELP};

/// Upcycle Deck agent: serves the panel and live data to your old phone.
#[derive(Parser)]
#[command(version)]
pub struct Args {
    /// Port to listen on.
    #[arg(long, default_value_t = 8765)]
    port: u16,

    /// Listen on the local network so the phone can connect over Wi-Fi.
    /// Without it the agent only answers on this computer and over a USB cable.
    #[arg(long)]
    pub lan: bool,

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

/// What a window around the agent works with.
pub struct Services {
    pub configs: Arc<ConfigService>,
    pub inviter: Arc<Inviter>,
    pub tasks: Arc<TaskService>,
    pub calendar: Arc<CalendarService>,
}

/// Starts the agent and serves phones until Ctrl+C. With a `window`, it gets the services as soon as
/// the agent is listening, and pairing starts there instead of in the terminal.
pub async fn run(args: Args, window: Option<Box<dyn FnOnce(Services) + Send>>) -> anyhow::Result<()> {
    // Composition root: pick the adapters and wire them to the use cases.
    let repo = Arc::new(JsonConfigRepository::new(
        args.config.unwrap_or_else(JsonConfigRepository::default_path),
    ));
    let bus = Arc::new(EventBus::new(64));
    let configs = Arc::new(ConfigService::load(repo.clone(), bus.clone())?);
    tracing::info!(path = %repo.path().display(), "configuration loaded");
    let identity = TlsIdentity::load_or_create(&repo.path().with_file_name("identity.pem"))?;
    let devices = JsonDeviceRepository::new(repo.path().with_file_name("devices.json"));
    let pairing = Arc::new(PairingService::new(Arc::new(devices))?);
    let tls = RustlsConfig::from_config(Arc::new(identity.server_config()?));

    let actions = Arc::new(ActionService::new(configs.clone(), Arc::new(SystemActionRunner)));
    let second = Duration::from_secs(1);
    tokio::spawn(run_collector(SysinfoCpu::new()?, Event::Cpu, bus.clone(), second));
    tokio::spawn(run_collector(SysinfoMemory::new()?, Event::Memory, bus.clone(), second));
    tokio::spawn(run_collector(
        SysinfoNetwork::new()?,
        Event::Network,
        bus.clone(),
        second,
    ));
    // Disks fill slowly, but a panel that has just opened should not wait long for them.
    tokio::spawn(run_collector(SysinfoDisks, Event::Disks, bus.clone(), 3 * second));

    tokio::spawn(run_widget_collector(
        SystemGpu::default(),
        "gpu",
        Event::Gpu,
        configs.clone(),
        bus.clone(),
        second,
    ));
    tokio::spawn(run_widget_collector(
        SystemPing,
        "ping",
        Event::Ping,
        configs.clone(),
        bus.clone(),
        second,
    ));

    tokio::spawn(run_widget_collector(
        ClaudeSessions::new()?,
        "claude",
        Event::AiSessions,
        configs.clone(),
        bus.clone(),
        2 * second,
    ));

    let processes = Arc::new(ProcessService::new(
        Box::new(SysinfoProcesses::new()?),
        configs.clone(),
        bus.clone(),
    ));
    tokio::spawn(processes.clone().run());

    let media = Arc::new(MediaService::new(
        Box::new(SystemMedia::new()),
        configs.clone(),
        bus.clone(),
    ));
    tokio::spawn(media.clone().run());

    let tasks = JsonTaskRepository::new(repo.path().with_file_name("tasks.json"));
    let tasks = Arc::new(TaskService::load(Arc::new(tasks), bus.clone())?);

    let calendar = Arc::new(CalendarService::load(
        Box::new(OnlineCalendar::default()),
        Arc::new(JsonCalendarRepository::new(repo.path().with_file_name("calendar.json"))),
        Box::new(|| chrono::Local::now().date_naive()),
        configs.clone(),
        bus.clone(),
    )?);
    tokio::spawn(calendar.clone().run());

    let pomodoro = Arc::new(PomodoroService::new(configs.clone(), bus.clone()));
    tokio::spawn({
        let pomodoro = pomodoro.clone();
        async move { pomodoro.run().await }
    });
    let wellness = Arc::new(WellnessService::new(
        Arc::new(JsonWaterRepository::new(repo.path().with_file_name("water.json"))),
        Box::new(|| chrono::Local::now().date_naive().to_string()),
        configs.clone(),
        bus.clone(),
    ));
    tokio::spawn({
        let wellness = wellness.clone();
        async move { wellness.run().await }
    });

    let panel_dir = args.panel_dir.or_else(find_panel_dir);
    match &panel_dir {
        Some(dir) => tracing::info!(dir = %dir.display(), "serving the panel"),
        None => tracing::warn!("panel not found: build it with `pnpm build` in panel/ or pass --panel-dir"),
    }

    let state = AppState {
        configs: configs.clone(),
        actions,
        bus,
        pairing: pairing.clone(),
        pomodoro,
        wellness,
        processes,
        media,
        tasks: tasks.clone(),
        calendar: calendar.clone(),
    };
    let ip = if args.lan {
        IpAddr::V4(Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V4(Ipv4Addr::LOCALHOST)
    };
    let addr = SocketAddr::new(ip, args.port);
    let listener = TcpListener::bind(addr).with_context(|| format!("could not listen on {addr}"))?;

    let inviter = Arc::new(Inviter {
        pairing: pairing.clone(),
        address: Box::new(move || phone_address(args.lan, args.port)),
        lan: args.lan,
        port: args.port,
        fingerprint: identity.fingerprint(),
    });
    let console = Console {
        inviter: inviter.clone(),
        configs: configs.clone(),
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
        0 if window.is_none() => println!("{}\n", console.answer("")?),
        n => println!("  Paired devices: {n}\n{HELP}\n"),
    }
    std::thread::spawn(move || console.run(std::io::stdin().lock()));

    if let Some(window) = window {
        window(Services {
            configs,
            inviter,
            tasks,
            calendar,
        });
    }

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
