use super::*;

#[test]
fn sessions_that_need_the_person_come_first() {
    let session = |name: &str, state, seconds| AiSession {
        name: name.into(),
        state,
        seconds,
    };
    let sorted = AiSessions::new(vec![
        session("idle", SessionState::Idle, 1),
        session("busy for long", SessionState::Busy, 90),
        session("busy", SessionState::Busy, 5),
        session("waiting", SessionState::Waiting, 400),
    ]);
    let names: Vec<_> = sorted.sessions.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["waiting", "busy", "busy for long", "idle"]);
}
