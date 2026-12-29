use serde::Serialize;

/// The Claude Code sessions open on this computer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AiSessions {
    pub sessions: Vec<AiSession>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AiSession {
    pub name: String,
    pub state: SessionState,
    /// For how long it has been like that. Not a time of day, as the clock of the phone can be off.
    pub seconds: u64,
}

/// In the order the panel shows them: first the ones that need the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionState {
    /// Stopped at a question or a permission.
    Waiting,
    Busy,
    Idle,
}

impl AiSessions {
    pub fn new(mut sessions: Vec<AiSession>) -> Self {
        sessions.sort_by(|a, b| (a.state, a.seconds, &a.name).cmp(&(b.state, b.seconds, &b.name)));
        Self { sessions }
    }
}

#[cfg(test)]
mod tests {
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
}
