//! The agent with the visual editor's window.
//!
//! The editor talks to the agent through Tauri commands, inside this process. Nothing here is on the
//! network: a configuration says which programs the buttons start, so phones must not reach it.

use std::sync::Arc;

use clap::Parser;
use tauri::State;
use tokio::sync::oneshot;
use tracing_subscriber::EnvFilter;

use upcycle_agent::app::{Args, run};
use upcycle_agent::application::config::ConfigService;
use upcycle_agent::domain::config::{AgentConfig, THEMES};

type Configs = Arc<ConfigService>;

#[tauri::command]
fn load_config(configs: State<Configs>) -> Result<AgentConfig, String> {
    configs.saved().map_err(|err| format!("{err:#}"))
}

#[tauri::command]
fn save_config(configs: State<Configs>, config: AgentConfig) -> Result<(), String> {
    configs.replace(config).map_err(|err| format!("{err:#}"))
}

#[tauri::command]
fn themes() -> Vec<&'static str> {
    THEMES.to_vec()
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();
    let args = Args::parse();

    let runtime = tokio::runtime::Runtime::new()?;
    let (ready, configs) = oneshot::channel();
    let agent = runtime.spawn(run(args, move |configs| {
        let _ = ready.send(configs);
    }));
    let Ok(configs) = runtime.block_on(configs) else {
        // It stopped before being ready, for example because another agent is using the port.
        return runtime.block_on(agent)?;
    };

    tauri::Builder::default()
        .manage::<Configs>(configs)
        .invoke_handler(tauri::generate_handler![load_config, save_config, themes])
        .run(tauri::generate_context!())?;
    Ok(())
}
