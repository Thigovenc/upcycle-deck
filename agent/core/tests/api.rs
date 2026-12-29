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

    let request = Request::get("/api/config").header("cookie", format!("a=b; {}", cookie.split(';').next().unwrap()));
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
