//! The agent with its window: the visual editor, pairing and the tray icon.
//!
//! The window talks to the agent through Tauri commands, inside this process. Nothing here is on the
//! network: a configuration says which programs the buttons start, so phones must not reach it.

// The installed program has no terminal behind its window. `cargo run` keeps it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod tray;

use clap::Parser;
use tauri::{App, AppHandle, Emitter, Manager, WebviewWindowBuilder, WindowEvent};
use tokio::sync::oneshot;
use tracing_subscriber::EnvFilter;

use upcycle_agent::app::{Args, run};

/// The only window, as named in `tauri.conf.json`.
const WINDOW: &str = "main";

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();
    let mut args = Args::parse();
    // Opened from the Start menu there is nobody to type --lan, and most phones come over Wi-Fi.
    if !cfg!(debug_assertions) && std::env::args_os().len() == 1 {
        args.lan = true;
    }

    tauri::Builder::default()
        // Must come first: a second start only shows the window of the first and ends here.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_window(app)))
        .setup(move |app| {
            start_agent(app, args);
            tray::create(app)?;
            // Created only now, because its page asks for the services right away.
            let window = &app.config().app.windows[0];
            WebviewWindowBuilder::from_config(app.handle(), window)?.build()?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // The phone needs the agent, so closing only hides the window. The page does it,
            // after explaining it the first time.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.emit("closing", ());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_config,
            commands::save_config,
            commands::themes,
            commands::invite,
            commands::cancel_invitation,
            commands::devices,
            commands::forget_device,
            commands::tasks,
            commands::add_task,
            commands::mark_task,
            commands::remove_task,
            commands::remove_done_tasks,
            commands::calendar_status,
            commands::connect_calendar,
            commands::disconnect_calendar,
            commands::mark_unsaved,
            commands::hide_window,
            commands::quit,
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}

/// Waits until the agent is listening. The program ends when the agent does.
fn start_agent(app: &App, args: Args) {
    let (ready, services) = oneshot::channel();
    let agent = tauri::async_runtime::spawn(run(
        args,
        Some(Box::new(move |services| {
            let _ = ready.send(services);
        })),
    ));
    let handle = app.handle().clone();
    let end = async move {
        let result = agent.await.map_err(anyhow::Error::from).flatten();
        if let Err(err) = &result {
            tell(&format!("Upcycle Deck stopped: {err:#}"));
        }
        i32::from(result.is_err())
    };
    match tauri::async_runtime::block_on(services) {
        Ok(services) => {
            app.manage(services);
            app.manage(commands::Unsaved::default());
            tauri::async_runtime::spawn(async move { handle.exit(end.await) });
        }
        // It could not start, for example because another program is using the port.
        Err(_) => std::process::exit(tauri::async_runtime::block_on(end)),
    }
}

/// Shows an error even when there is no terminal and no window yet.
fn tell(message: &str) {
    eprintln!("{message}");
    #[cfg(all(windows, not(debug_assertions)))]
    {
        use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        use windows::core::{HSTRING, w};
        unsafe { MessageBoxW(None, &HSTRING::from(message), w!("Upcycle Deck"), MB_OK | MB_ICONERROR) };
    }
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(WINDOW) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
