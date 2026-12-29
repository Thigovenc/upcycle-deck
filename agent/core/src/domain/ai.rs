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
#[path = "../../tests/domain/ai.rs"]
mod tests;
