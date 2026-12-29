//! What the window's page can ask for.

use std::sync::atomic::{AtomicBool, Ordering};

use qrcode::{Color, QrCode};
use serde::Serialize;
use tauri::{AppHandle, State, WebviewWindow};

use upcycle_agent::app::Services;
use upcycle_agent::application::calendar::CalendarStatus;
use upcycle_agent::application::invitation::Invitation;
use upcycle_agent::domain::config::{AgentConfig, THEMES};
use upcycle_agent::domain::tasks::Task;

/// The editor has changes that were not saved.
#[derive(Default)]
pub struct Unsaved(pub AtomicBool);

fn message(err: anyhow::Error) -> String {
    format!("{err:#}")
}

#[tauri::command]
pub fn load_config(services: State<Services>) -> Result<AgentConfig, String> {
    services.configs.saved().map_err(message)
}

#[tauri::command]
pub fn save_config(services: State<Services>, config: AgentConfig) -> Result<(), String> {
    services.configs.replace(config).map_err(message)
}

#[tauri::command]
pub fn themes() -> Vec<&'static str> {
    THEMES.to_vec()
}

#[derive(Serialize)]
pub struct QrInvitation {
    #[serde(flatten)]
    invitation: Invitation,
    /// One text per row of the QR code: `#` for a dark square, a space for a light one.
    qr: Vec<String>,
}

#[tauri::command]
pub fn invite(services: State<Services>) -> Result<QrInvitation, String> {
    let invitation = services.inviter.invite().map_err(message)?;
    let code = QrCode::new(&invitation.link).map_err(|err| err.to_string())?;
    let qr = code
        .to_colors()
        .chunks(code.width())
        .map(|row| row.iter().map(|c| if *c == Color::Dark { '#' } else { ' ' }).collect())
        .collect();
    Ok(QrInvitation { invitation, qr })
}

#[tauri::command]
pub fn cancel_invitation(services: State<Services>) {
    services.inviter.pairing.cancel_code();
}

#[derive(Serialize)]
pub struct Device {
    id: String,
    name: String,
}

#[tauri::command]
pub fn devices(services: State<Services>) -> Vec<Device> {
    let devices = services.inviter.pairing.devices();
    devices.into_iter().map(|d| Device { id: d.id, name: d.name }).collect()
}

#[tauri::command]
pub fn forget_device(services: State<Services>, id: String) -> Result<(), String> {
    services.inviter.pairing.forget(&id).map(|_| ()).map_err(message)
}

#[tauri::command]
pub fn tasks(services: State<Services>) -> Vec<Task> {
    services.tasks.tasks()
}

#[tauri::command]
pub fn add_task(services: State<Services>, text: String) -> Result<(), String> {
    services.tasks.add(&text).map_err(message)
}

#[tauri::command]
pub fn mark_task(services: State<Services>, id: u32, done: bool) -> Result<(), String> {
    services.tasks.mark(id, done).map_err(message)
}

#[tauri::command]
pub fn remove_task(services: State<Services>, id: u32) -> Result<(), String> {
    services.tasks.remove(id).map_err(message)
}

#[tauri::command]
pub fn remove_done_tasks(services: State<Services>) -> Result<(), String> {
    services.tasks.remove_done().map_err(message)
}

#[tauri::command]
pub fn calendar_status(services: State<Services>) -> CalendarStatus {
    services.calendar.status()
}

/// Away from the window's own thread, which would freeze during the download.
#[tauri::command(async)]
pub fn connect_calendar(services: State<Services>, address: String) -> Result<(), String> {
    services.calendar.connect(&address).map_err(message)
}

#[tauri::command]
pub fn disconnect_calendar(services: State<Services>) -> Result<(), String> {
    services.calendar.disconnect().map_err(message)
}

#[tauri::command]
pub fn mark_unsaved(unsaved: State<Unsaved>, value: bool) {
    unsaved.0.store(value, Ordering::Relaxed);
}

#[tauri::command]
pub fn hide_window(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|err| err.to_string())
}

#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}
