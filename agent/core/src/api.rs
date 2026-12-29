//! Inbound adapter: the HTTP API the phone and the panel talk to.
//!
//! - `GET  /api/config`            layout, theme and the public view of the actions
//! - `POST /api/actions/{id}/run`  run an action by id
//! - `POST /api/pomodoro/{command}` start, pause, skip or reset the timer
//! - `PUT  /api/water/{period}`    mark the water of a part of the day as drunk; `DELETE` takes it back
//! - `POST /api/breaks/restart`    the person got up from the chair
//! - `POST /api/processes/{name}/end` end a program, if that is turned on
//! - `POST /api/media/{command}`   play or pause, next or previous
//! - `GET  /api/media/cover`       picture of what is playing
//! - `PUT  /api/volume/{level}`    from 0 to 100; `PUT` and `DELETE /api/volume/mute` silence it and back
//! - `PUT  /api/tasks/{id}/done`  mark a task as done; `DELETE` takes it back
//! - `GET  /api/stream`            WebSocket: `{"type":"subscribe","topics":[...]}`, then live events
//! - `GET  /pair`                 a form for the code; also what the app opens to check the certificate first
//! - `GET  /pair?code=&name=`      exchange a pairing code for this device's key, kept in a cookie
//! - `GET  /panel/*`               the panel's files
//!
//! Everything under `/api` needs the key of a paired device. The panel's files hold nothing private.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post, put};
use axum::{Extension, Json, Router};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;
use tower_http::services::ServeDir;

use crate::application::actions::{ActionService, RunActionError};
use crate::application::calendar::CalendarService;
use crate::application::config::{ConfigService, layout_event, revision, theme_event};
use crate::application::media::MediaService;
use crate::application::pairing::{PairError, PairingService};
use crate::application::pomodoro::PomodoroService;
use crate::application::processes::{EndError, ProcessService};
use crate::application::tasks::TaskService;
use crate::application::wellness::WellnessService;
use crate::bus::EventBus;
use crate::domain::media::MediaCommand;
use crate::domain::pomodoro::Command;
use crate::domain::tasks::TaskError;
use crate::domain::wellness::Period;

#[derive(Clone)]
pub struct AppState {
    pub configs: Arc<ConfigService>,
    pub actions: Arc<ActionService>,
    pub bus: Arc<EventBus>,
    pub pairing: Arc<PairingService>,
    pub pomodoro: Arc<PomodoroService>,
    pub wellness: Arc<WellnessService>,
    pub processes: Arc<ProcessService>,
    pub media: Arc<MediaService>,
    pub tasks: Arc<TaskService>,
    pub calendar: Arc<CalendarService>,
}

/// The app sets the same cookie from the key it keeps.
const KEY_COOKIE: &str = "upcycle_key";

/// The paired device a request comes from.
#[derive(Clone)]
struct DeviceId(String);

pub fn router(state: AppState, panel_dir: Option<PathBuf>) -> Router {
    let mut app = Router::new()
        .route("/api/config", get(get_config))
        .route("/api/actions/{id}/run", post(run_action))
        .route("/api/pomodoro/{command}", post(pomodoro))
        .route("/api/water/{period}", put(drink_water).delete(undo_water))
        .route("/api/breaks/restart", post(restart_break))
        .route("/api/processes/{name}/end", post(end_program))
        .route("/api/media/cover", get(cover))
        .route("/api/media/{command}", post(media))
        .route("/api/volume/mute", put(mute).delete(unmute))
        .route("/api/volume/{level}", put(volume))
        .route("/api/tasks/{id}/done", put(finish_task).delete(reopen_task))
        .route("/api/stream", get(stream))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_paired_device))
        .route("/", get(|| async { Redirect::temporary("/panel/") }))
        .route("/pair", get(pair))
        .with_state(state);
    if let Some(dir) = panel_dir {
        app = app.nest_service("/panel", ServeDir::new(dir).append_index_html_on_directories(true));
    }
    app
}

async fn require_paired_device(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    let headers = request.headers();
    if !same_origin(headers) {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "Not allowed from another site" })),
        )
            .into_response();
    }
    let Some(id) = key_cookie(headers).and_then(|key| state.pairing.authorize(key)) else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "This device is not paired" })),
        )
            .into_response();
    };
    request.extensions_mut().insert(DeviceId(id));
    next.run(request).await
}

/// Browsers send `Origin` with WebSockets and POSTs. Cookies ignore ports, so without this check
/// a page served by another program on the same computer could press the buttons.
fn same_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return true;
    };
    let host = headers.get(header::HOST).and_then(|h| h.to_str().ok());
    let origin = origin.to_str().ok().and_then(|o| o.split_once("://")).map(|(_, h)| h);
    origin.is_some() && origin == host
}

fn key_cookie(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find(|(name, _)| *name == KEY_COOKIE)
        .map(|(_, key)| key)
}

#[derive(Deserialize)]
struct PairRequest {
    code: Option<String>,
    #[serde(default = "browser")]
    name: String,
}

fn browser() -> String {
    "Browser".into()
}

const PAIR_FORM: &str = r#"<!doctype html><meta name="viewport" content="width=device-width"><title>Upcycle Deck</title>
<form><label>Pairing code <input name="code" autocomplete="off" autofocus></label> <button>Pair</button></form>"#;

async fn pair(State(state): State<AppState>, Query(request): Query<PairRequest>) -> Response {
    let Some(code) = request.code else {
        return Html(PAIR_FORM).into_response();
    };
    match state.pairing.pair(&code, &request.name) {
        Ok(key) => {
            tracing::info!("paired a new device");
            // 400 days is the longest browsers keep a cookie.
            let cookie = format!("{KEY_COOKIE}={key}; Path=/; Max-Age=34560000; Secure; HttpOnly; SameSite=Strict");
            ([(header::SET_COOKIE, cookie)], Redirect::to("/panel/")).into_response()
        }
        Err(err @ PairError::Refused) => (StatusCode::FORBIDDEN, err.to_string()).into_response(),
        Err(PairError::Failed(cause)) => {
            tracing::error!(cause = format!("{cause:#}"), "pairing failed");
            (StatusCode::INTERNAL_SERVER_ERROR, "The PC could not save the pairing.").into_response()
        }
    }
}

async fn get_config(State(state): State<AppState>) -> Json<serde_json::Value> {
    let config = state.configs.current();
    let actions: Vec<_> = config.actions.iter().map(|a| a.public_view()).collect();
    Json(json!({
        "theme": config.theme,
        "layout": config.layout,
        "actions": actions,
        "revision": revision(&config),
    }))
}

async fn run_action(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.actions.run(&id) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err @ RunActionError::NotFound(_)) => {
            (StatusCode::NOT_FOUND, Json(json!({ "error": err.to_string() }))).into_response()
        }
        Err(err @ RunActionError::Failed { .. }) => {
            tracing::warn!(%err, "action failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": err.to_string() })),
            )
                .into_response()
        }
    }
}

async fn pomodoro(State(state): State<AppState>, Path(command): Path<Command>) -> StatusCode {
    state.pomodoro.apply(command);
    StatusCode::NO_CONTENT
}

async fn drink_water(State(state): State<AppState>, Path(period): Path<Period>) -> Response {
    mark_water(&state, period, true)
}

async fn undo_water(State(state): State<AppState>, Path(period): Path<Period>) -> Response {
    mark_water(&state, period, false)
}

fn mark_water(state: &AppState, period: Period, taken: bool) -> Response {
    match state.wellness.mark_water(period, taken) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(cause) => {
            tracing::error!(cause = format!("{cause:#}"), "could not save the water");
            let error = Json(json!({ "error": "The PC could not save it." }));
            (StatusCode::INTERNAL_SERVER_ERROR, error).into_response()
        }
    }
}

async fn restart_break(State(state): State<AppState>) -> StatusCode {
    state.wellness.restart_break();
    StatusCode::NO_CONTENT
}

async fn end_program(State(state): State<AppState>, Path(name): Path<String>) -> Response {
    // Waits for the processes to go away, so it can't run between the other requests.
    let ended = tokio::task::spawn_blocking(move || state.processes.end(&name)).await;
    let error = match ended {
        Ok(Ok(())) => return StatusCode::NO_CONTENT.into_response(),
        Ok(Err(error)) => error,
        Err(cause) => EndError::Failed(cause.into()),
    };
    let status = match &error {
        EndError::TurnedOff | EndError::Protected(_) => StatusCode::FORBIDDEN,
        EndError::NotRunning(_) => StatusCode::NOT_FOUND,
        EndError::Refused(_) | EndError::Failed(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    tracing::warn!(?error, "did not end a program");
    (status, Json(json!({ "error": error.to_string() }))).into_response()
}

async fn media(State(state): State<AppState>, Path(command): Path<MediaCommand>) -> Response {
    sound(move || state.media.command(command), "The player did not answer").await
}

async fn volume(State(state): State<AppState>, Path(level): Path<u8>) -> Response {
    if level > 100 {
        let error = Json(json!({ "error": "The volume goes from 0 to 100" }));
        return (StatusCode::BAD_REQUEST, error).into_response();
    }
    sound(move || state.media.set_volume(level), NO_VOLUME).await
}

async fn mute(State(state): State<AppState>) -> Response {
    sound(move || state.media.set_muted(true), NO_VOLUME).await
}

async fn unmute(State(state): State<AppState>) -> Response {
    sound(move || state.media.set_muted(false), NO_VOLUME).await
}

const NO_VOLUME: &str = "The PC could not change the volume";

/// Players can take a moment to answer, so this runs apart from the other requests.
async fn sound(work: impl FnOnce() -> anyhow::Result<()> + Send + 'static, error: &str) -> Response {
    let done = tokio::task::spawn_blocking(work).await;
    match done.map_err(anyhow::Error::from).flatten() {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(cause) => {
            tracing::warn!(cause = format!("{cause:#}"), "{error}");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": error }))).into_response()
        }
    }
}

async fn cover(State(state): State<AppState>) -> Response {
    let Some(cover) = state.media.cover() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let headers = [
        (header::CONTENT_TYPE, cover.kind),
        (header::CACHE_CONTROL, "no-store"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ];
    (headers, cover.bytes.clone()).into_response()
}

async fn finish_task(State(state): State<AppState>, Path(id): Path<u32>) -> Response {
    mark_task(&state, id, true)
}

async fn reopen_task(State(state): State<AppState>, Path(id): Path<u32>) -> Response {
    mark_task(&state, id, false)
}

fn mark_task(state: &AppState, id: u32, done: bool) -> Response {
    let Err(cause) = state.tasks.mark(id, done) else {
        return StatusCode::NO_CONTENT.into_response();
    };
    if let Some(error) = cause.downcast_ref::<TaskError>() {
        return (StatusCode::NOT_FOUND, Json(json!({ "error": error.to_string() }))).into_response();
    }
    tracing::error!(cause = format!("{cause:#}"), "could not save the tasks");
    let error = Json(json!({ "error": "The PC could not save it." }));
    (StatusCode::INTERNAL_SERVER_ERROR, error).into_response()
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ClientMessage {
    Subscribe { topics: Vec<String> },
}

async fn stream(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Extension(DeviceId(device)): Extension<DeviceId>,
) -> Response {
    ws.on_upgrade(move |socket| forward_events(socket, state, device))
}

async fn forward_events(socket: WebSocket, state: AppState, device: String) {
    let (mut sender, mut receiver) = socket.split();
    let mut events = state.bus.subscribe();
    let mut topics: HashSet<String> = HashSet::new();
    loop {
        tokio::select! {
            incoming = receiver.next() => match incoming {
                Some(Ok(Message::Text(text))) => match serde_json::from_str::<ClientMessage>(&text) {
                    Ok(ClientMessage::Subscribe { topics: wanted }) => {
                        let before = std::mem::replace(&mut topics, wanted.into_iter().collect());
                        // These may have changed while the panel was away.
                        let config = state.configs.current();
                        let now = [
                            theme_event(&config),
                            layout_event(&config),
                            state.pomodoro.event(),
                            state.wellness.water_event(),
                            state.wellness.break_event(),
                            state.media.event(),
                            state.tasks.event(),
                            state.calendar.event(),
                        ];
                        for event in now {
                            if !topics.contains(event.topic()) || before.contains(event.topic()) {
                                continue;
                            }
                            let Ok(text) = serde_json::to_string(&event) else { continue };
                            if sender.send(Message::Text(text.into())).await.is_err() {
                                return;
                            }
                        }
                    }
                    Err(err) => tracing::debug!(%err, "ignored an unknown message"),
                },
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
            event = events.recv() => match event {
                // Forgotten on the PC while connected.
                Ok(_) if !state.pairing.is_paired(&device) => break,
                Ok(event) if topics.contains(event.topic()) => {
                    let Ok(text) = serde_json::to_string(&event) else { continue };
                    if sender.send(Message::Text(text.into())).await.is_err() {
                        break;
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => break,
            },
        }
    }
}

#[cfg(test)]
#[path = "../tests/api.rs"]
mod tests;
