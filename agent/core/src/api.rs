//! Inbound adapter: the HTTP API the phone and the panel talk to.
//!
//! - `GET  /api/config`            layout, theme and the public view of the actions
//! - `POST /api/actions/{id}/run`  run an action by id
//! - `GET  /api/stream`            WebSocket: `{"type":"subscribe","topics":[...]}`, then live events
//! - `GET  /panel/*`               the panel's files

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;
use tower_http::services::ServeDir;

use crate::application::actions::{ActionService, RunActionError};
use crate::bus::EventBus;
use crate::domain::config::AgentConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AgentConfig>,
    pub actions: Arc<ActionService>,
    pub bus: Arc<EventBus>,
}

pub fn router(state: AppState, panel_dir: Option<PathBuf>) -> Router {
    let mut app = Router::new()
        .route("/", get(|| async { Redirect::temporary("/panel/") }))
        .route("/api/config", get(get_config))
        .route("/api/actions/{id}/run", post(run_action))
        .route("/api/stream", get(stream))
        .with_state(state);
    if let Some(dir) = panel_dir {
        app = app.nest_service("/panel", ServeDir::new(dir).append_index_html_on_directories(true));
    }
    app
}

async fn get_config(State(state): State<AppState>) -> Json<serde_json::Value> {
    let actions: Vec<_> = state.config.actions.iter().map(|a| a.public_view()).collect();
    Json(json!({
        "theme": state.config.theme,
        "layout": state.config.layout,
        "actions": actions,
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

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ClientMessage {
    Subscribe { topics: Vec<String> },
}

async fn stream(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(move |socket| forward_events(socket, state.bus))
}

async fn forward_events(socket: WebSocket, bus: Arc<EventBus>) {
    let (mut sender, mut receiver) = socket.split();
    let mut events = bus.subscribe();
    let mut topics: HashSet<String> = HashSet::new();
    loop {
        tokio::select! {
            incoming = receiver.next() => match incoming {
                Some(Ok(Message::Text(text))) => match serde_json::from_str::<ClientMessage>(&text) {
                    Ok(ClientMessage::Subscribe { topics: wanted }) => topics = wanted.into_iter().collect(),
                    Err(err) => tracing::debug!(%err, "ignored an unknown message"),
                },
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
            event = events.recv() => match event {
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
    use crate::bus::Event;
    use crate::domain::stats::CpuSnapshot;

    fn state() -> (AppState, Arc<RecordingRunner>) {
        let config = AgentConfig::default_for_this_os();
        let runner = Arc::new(RecordingRunner::default());
        let actions = Arc::new(ActionService::new(&config.actions, runner.clone()));
        (
            AppState {
                config: Arc::new(config),
                actions,
                bus: Arc::new(EventBus::new(16)),
            },
            runner,
        )
    }

    #[tokio::test]
    async fn config_hides_commands() {
        let (state, _) = state();
        let res = router(state, None)
            .oneshot(Request::get("/api/config").body(Body::empty()).unwrap())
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
        let app = router(state, None);
        let ok = app
            .clone()
            .oneshot(Request::post("/api/actions/files/run").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(ok.status(), StatusCode::NO_CONTENT);
        let missing = app
            .oneshot(Request::post("/api/actions/nope/run").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
        assert_eq!(*runner.ran.lock().unwrap(), vec!["files".to_string()]);
    }

    #[tokio::test]
    async fn streams_only_subscribed_topics() {
        let (state, _) = state();
        let bus = state.bus.clone();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, router(state, None)).await.unwrap() });

        let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/api/stream"))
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
        }));

        let msg = tokio::time::timeout(Duration::from_secs(2), ws.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        let v: serde_json::Value = serde_json::from_str(msg.to_text().unwrap()).unwrap();
        assert_eq!(v["type"], "stats.cpu");
        assert_eq!(v["usage"], 42.0);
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
        let app = router(state().0, None);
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
        let (_, res) = tokio_tungstenite::client_async("wss://localhost/api/stream", tls)
            .await
            .unwrap();
        assert_eq!(res.status().as_u16(), 101);
    }
}
