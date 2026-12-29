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
mod tests {
    use std::time::Duration;

    use axum::body::Body;
    use axum::http::Request;
    use axum_server::tls_rustls::RustlsConfig;
    use http_body_util::BodyExt;
    use rustls::{ClientConfig, RootCertStore};
    use tokio_tungstenite::tungstenite;
    use tower::ServiceExt;

    use super::*;
    use crate::adapters::tls_identity::TlsIdentity;
    use crate::application::actions::tests::RecordingRunner;
    use crate::application::calendar::tests::service as calendar_service;
    use crate::application::config::tests::service as config_service;
    use crate::application::media::tests::service as media_service;
    use crate::application::pairing::tests::service as pairing_service;
    use crate::application::pomodoro::tests::service as pomodoro_service;
    use crate::application::processes::tests::service as process_service;
    use crate::application::tasks::tests::service as task_service;
    use crate::application::wellness::tests::service as wellness_service;
    use crate::bus::Event;
    use crate::domain::stats::CpuSnapshot;

    fn state() -> (AppState, Arc<RecordingRunner>) {
        let runner = Arc::new(RecordingRunner::default());
        let bus = Arc::new(EventBus::new(16));
        let configs = Arc::new(config_service(bus.clone()).0);
        let actions = Arc::new(ActionService::new(configs.clone(), runner.clone()));
        (
            AppState {
                configs,
                actions,
                pomodoro: Arc::new(pomodoro_service(bus.clone())),
                wellness: Arc::new(wellness_service(bus.clone())),
                processes: Arc::new(process_service(bus.clone(), false)),
                media: Arc::new(media_service(bus.clone())),
                tasks: Arc::new(task_service(bus.clone())),
                calendar: Arc::new(calendar_service(Default::default(), bus.clone())),
                bus,
                pairing: Arc::new(pairing_service()),
            },
            runner,
        )
    }

    /// Pairs a device and returns its cookie.
    fn paired(state: &AppState) -> String {
        let code = state.pairing.new_code().unwrap();
        format!("{KEY_COOKIE}={}", state.pairing.pair(&code, "Test").unwrap())
    }

    fn ws_request(url: String, cookie: &str) -> tungstenite::handshake::client::Request {
        use tungstenite::client::IntoClientRequest;
        let mut request = url.into_client_request().unwrap();
        request.headers_mut().insert("cookie", cookie.parse().unwrap());
        request
    }

    #[tokio::test]
    async fn refuses_everything_from_devices_that_are_not_paired() {
        let (state, runner) = state();
        paired(&state);
        let app = router(state, None);
        for request in [
            Request::get("/api/config"),
            Request::post("/api/actions/files/run"),
            Request::post("/api/pomodoro/start"),
            Request::put("/api/water/morning"),
            Request::post("/api/breaks/restart"),
            Request::post("/api/processes/game/end"),
            Request::post("/api/media/toggle"),
            Request::get("/api/media/cover"),
            Request::put("/api/volume/10"),
            Request::put("/api/volume/mute"),
            Request::put("/api/tasks/1/done"),
            Request::get("/api/stream"),
            Request::get("/api/config").header("cookie", "upcycle_key=wrong"),
        ] {
            let res = app.clone().oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
            assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        }
        assert!(runner.ran.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn pairs_with_a_code_and_then_answers() {
        let (state, _) = state();
        let code = state.pairing.new_code().unwrap();
        let app = router(state.clone(), None);
        let pair = |code: &str| {
            let request = Request::get(format!("/pair?code={code}&name=Moto%20G"));
            app.clone().oneshot(request.body(Body::empty()).unwrap())
        };
        let form = Request::get("/pair").body(Body::empty()).unwrap();
        let form = app.clone().oneshot(form).await.unwrap();
        assert_eq!(form.status(), StatusCode::OK);
        assert!(!form.headers().contains_key(header::SET_COOKIE));
        assert_eq!(pair("WRONG").await.unwrap().status(), StatusCode::FORBIDDEN);
        let res = pair(&code).await.unwrap();
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
        let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap().to_string();
        for flag in ["Secure", "HttpOnly", "SameSite=Strict"] {
            assert!(cookie.contains(flag));
        }
        assert_eq!(state.pairing.devices()[0].name, "Moto G");

        let request =
            Request::get("/api/config").header("cookie", format!("a=b; {}", cookie.split(';').next().unwrap()));
        let res = app.clone().oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(pair(&code).await.unwrap().status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn refuses_other_sites_even_with_the_cookie() {
        let (state, runner) = state();
        let cookie = paired(&state);
        let app = router(state, None);
        for (origin, expected) in [
            ("https://127.0.0.1:9999", StatusCode::FORBIDDEN),
            ("null", StatusCode::FORBIDDEN),
            ("https://127.0.0.1:8765", StatusCode::NO_CONTENT),
        ] {
            let request = Request::post("/api/actions/files/run")
                .header("cookie", &cookie)
                .header("host", "127.0.0.1:8765")
                .header("origin", origin);
            let res = app.clone().oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
            assert_eq!(res.status(), expected, "{origin}");
        }
        assert_eq!(runner.ran.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn config_hides_commands() {
        let (state, _) = state();
        let cookie = paired(&state);
        let res = router(state, None)
            .oneshot(
                Request::get("/api/config")
                    .header("cookie", cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
        assert!(body.contains("\"widget\":\"cpu\""));
        assert!(!body.contains("command"));
        assert!(!body.contains("args"));
    }

    #[tokio::test]
    async fn runs_known_actions_and_refuses_unknown_ones() {
        let (state, runner) = state();
        let cookie = paired(&state);
        let app = router(state, None);
        let ok = app
            .clone()
            .oneshot(
                Request::post("/api/actions/files/run")
                    .header("cookie", &cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok.status(), StatusCode::NO_CONTENT);
        let missing = app
            .oneshot(
                Request::post("/api/actions/nope/run")
                    .header("cookie", &cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
        assert_eq!(*runner.ran.lock().unwrap(), vec!["files".to_string()]);
    }

    #[tokio::test]
    async fn starts_the_timer_and_refuses_unknown_commands() {
        let (state, _) = state();
        let cookie = paired(&state);
        let app = router(state.clone(), None);
        for (command, expected) in [("start", StatusCode::NO_CONTENT), ("explode", StatusCode::BAD_REQUEST)] {
            let request = Request::post(format!("/api/pomodoro/{command}")).header("cookie", &cookie);
            let res = app.clone().oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
            assert_eq!(res.status(), expected);
        }
        let shown = serde_json::to_value(state.pomodoro.event()).unwrap();
        assert_eq!((&shown["type"], &shown["running"]), (&json!("pomodoro"), &json!(true)));
    }

    #[tokio::test]
    async fn marks_and_unmarks_the_water() {
        let (state, _) = state();
        let cookie = paired(&state);
        let app = router(state.clone(), None);
        for (request, expected, taken) in [
            (
                Request::put("/api/water/morning"),
                StatusCode::NO_CONTENT,
                json!(["morning"]),
            ),
            (
                Request::put("/api/water/evening"),
                StatusCode::NO_CONTENT,
                json!(["morning", "evening"]),
            ),
            (
                Request::delete("/api/water/morning"),
                StatusCode::NO_CONTENT,
                json!(["evening"]),
            ),
            (
                Request::put("/api/water/night"),
                StatusCode::BAD_REQUEST,
                json!(["evening"]),
            ),
        ] {
            let request = request.header("cookie", &cookie).body(Body::empty()).unwrap();
            assert_eq!(app.clone().oneshot(request).await.unwrap().status(), expected);
            let shown = serde_json::to_value(state.wellness.water_event()).unwrap();
            assert_eq!(shown, json!({ "type": "water", "goal_ml": 2000, "taken": taken }));
        }
    }

    #[tokio::test]
    async fn ends_programs_only_when_turned_on() {
        let (mut state, _) = state();
        let cookie = paired(&state);
        for (can_end, name, expected) in [
            (false, "game", StatusCode::FORBIDDEN),
            (true, "game", StatusCode::NO_CONTENT),
            (true, "agent", StatusCode::FORBIDDEN),
            (true, "a%2Fb", StatusCode::NOT_FOUND),
        ] {
            state.processes = Arc::new(process_service(state.bus.clone(), can_end));
            let request = Request::post(format!("/api/processes/{name}/end")).header("cookie", &cookie);
            let app = router(state.clone(), None);
            let res = app.oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
            assert_eq!(res.status(), expected, "{name}");
        }
    }

    #[tokio::test]
    async fn controls_the_player_and_the_volume() {
        let (state, _) = state();
        let cookie = paired(&state);
        let app = router(state.clone(), None);
        let ask = |request: axum::http::request::Builder| {
            let request = request.header("cookie", &cookie).body(Body::empty()).unwrap();
            app.clone().oneshot(request)
        };
        let res = ask(Request::get("/api/media/cover")).await.unwrap();
        assert_eq!(res.headers()[header::CONTENT_TYPE], "image/gif");
        for (request, expected) in [
            (Request::post("/api/media/toggle"), StatusCode::NO_CONTENT),
            (Request::post("/api/media/previous"), StatusCode::INTERNAL_SERVER_ERROR),
            (Request::post("/api/media/explode"), StatusCode::BAD_REQUEST),
            (Request::put("/api/volume/101"), StatusCode::BAD_REQUEST),
            (Request::put("/api/volume/30"), StatusCode::NO_CONTENT),
            (Request::put("/api/volume/mute"), StatusCode::NO_CONTENT),
        ] {
            assert_eq!(ask(request).await.unwrap().status(), expected);
        }
        let shown = serde_json::to_value(state.media.event()).unwrap();
        assert_eq!(shown["type"], "media");
        assert_eq!(shown["volume"], json!({ "level": 30, "muted": true }));
        let res = ask(Request::delete("/api/volume/mute")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let shown = serde_json::to_value(state.media.event()).unwrap();
        assert_eq!(shown["volume"]["muted"], json!(false));
    }

    #[tokio::test]
    async fn marks_tasks_but_does_not_write_them() {
        let (state, _) = state();
        let cookie = paired(&state);
        state.tasks.add("Buy coffee").unwrap();
        let app = router(state.clone(), None);
        for (request, expected, done) in [
            (Request::put("/api/tasks/1/done"), StatusCode::NO_CONTENT, true),
            (Request::put("/api/tasks/2/done"), StatusCode::NOT_FOUND, true),
            (Request::delete("/api/tasks/1/done"), StatusCode::NO_CONTENT, false),
            (Request::delete("/api/tasks/1"), StatusCode::NOT_FOUND, false),
            (Request::post("/api/tasks"), StatusCode::NOT_FOUND, false),
        ] {
            let request = request.header("cookie", &cookie).body(Body::empty()).unwrap();
            assert_eq!(app.clone().oneshot(request).await.unwrap().status(), expected);
            let shown = serde_json::to_value(state.tasks.event()).unwrap();
            let task = json!({ "id": 1, "text": "Buy coffee", "done": done });
            assert_eq!(shown, json!({ "type": "tasks", "tasks": [task] }));
        }
    }

    #[tokio::test]
    async fn streams_only_subscribed_topics() {
        let (state, _) = state();
        let bus = state.bus.clone();
        let pairing = state.pairing.clone();
        let cookie = paired(&state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, router(state, None)).await.unwrap() });

        let (mut ws, _) = tokio_tungstenite::connect_async(ws_request(format!("ws://{addr}/api/stream"), &cookie))
            .await
            .unwrap();
        ws.send(tungstenite::Message::Text(
            r#"{"type":"subscribe","topics":["stats.cpu"]}"#.into(),
        ))
        .await
        .unwrap();
        // Give the server a moment to apply the subscription, then publish.
        tokio::time::sleep(Duration::from_millis(50)).await;
        bus.publish(Event::Cpu(CpuSnapshot {
            name: "Test CPU".into(),
            usage: 42.0,
            cores: vec![],
            temperature: None,
        }));

        let msg = tokio::time::timeout(Duration::from_secs(2), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let v: serde_json::Value = serde_json::from_str(msg.to_text().unwrap()).unwrap();
        assert_eq!(v["type"], "stats.cpu");
        assert_eq!(v["usage"], 42.0);

        // Forgetting the device cuts the open connection.
        pairing.forget(&pairing.devices()[0].id).unwrap();
        bus.publish(Event::Cpu(CpuSnapshot {
            name: "Test CPU".into(),
            usage: 43.0,
            cores: vec![],
            temperature: None,
        }));
        let next = tokio::time::timeout(Duration::from_secs(2), ws.next()).await.unwrap();
        assert!(!matches!(next, Some(Ok(tungstenite::Message::Text(_)))));
    }

    #[tokio::test]
    async fn sends_theme_and_layout_on_subscribing_and_on_every_change() {
        let (state, _) = state();
        let cookie = paired(&state);
        let configs = state.configs.clone();
        configs.change_theme("modern").unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, router(state, None)).await.unwrap() });
        let (mut ws, _) = tokio_tungstenite::connect_async(ws_request(format!("ws://{addr}/api/stream"), &cookie))
            .await
            .unwrap();
        let subscribe = r#"{"type":"subscribe","topics":["theme","layout"]}"#;
        ws.send(tungstenite::Message::Text(subscribe.into())).await.unwrap();

        let mut next = async || {
            let message = tokio::time::timeout(Duration::from_secs(2), ws.next()).await.unwrap();
            message.unwrap().unwrap().to_text().unwrap().to_string()
        };
        assert_eq!(next().await, r#"{"type":"theme","id":"modern"}"#);
        let first = next().await;
        assert!(first.contains(&revision(&configs.current())), "{first}");
        configs.change_theme("retro").unwrap();
        assert_eq!(next().await, r#"{"type":"theme","id":"retro"}"#);
        let mut config = configs.saved().unwrap();
        config.layout.pages[0].name = "Renamed".into();
        configs.replace(config).unwrap();
        let second = next().await;
        assert!(second.starts_with(r#"{"type":"layout""#) && second != first, "{second}");
    }

    #[tokio::test]
    async fn streams_over_tls_only_with_the_agents_certificate() {
        let dir = std::env::temp_dir().join(format!("upcycle-test-{}-api-tls", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let identity = TlsIdentity::load_or_create(&dir.join("identity.pem")).unwrap();
        let other = TlsIdentity::load_or_create(&dir.join("other.pem")).unwrap();

        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let config = RustlsConfig::from_config(Arc::new(identity.server_config().unwrap()));
        let (state, _) = state();
        let cookie = paired(&state);
        let app = router(state, None);
        let server = axum_server::from_tcp_rustls(listener, config).unwrap();
        tokio::spawn(async move { server.serve(app.into_make_service()).await.unwrap() });

        let connect = async |trusted: &TlsIdentity| {
            let mut roots = RootCertStore::empty();
            roots.add(trusted.certificate().clone()).unwrap();
            let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
            let config = ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .unwrap()
                .with_root_certificates(roots)
                .with_no_client_auth();
            let tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
            tokio_rustls::TlsConnector::from(Arc::new(config))
                .connect("localhost".try_into().unwrap(), tcp)
                .await
        };

        assert!(connect(&other).await.is_err());
        let tls = connect(&identity).await.unwrap();
        let (_, res) = tokio_tungstenite::client_async(ws_request("wss://localhost/api/stream".into(), &cookie), tls)
            .await
            .unwrap();
        assert_eq!(res.status().as_u16(), 101);
    }
}
