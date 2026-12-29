use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Focus sessions before the long break.
const SESSIONS: u8 = 4;
const MAX_MINUTES: u16 = 180;

/// How long each phase takes, in minutes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PomodoroSettings {
    pub focus: u16,
    pub short_break: u16,
    pub long_break: u16,
}

impl Default for PomodoroSettings {
    fn default() -> Self {
        Self {
            focus: 25,
            short_break: 5,
            long_break: 15,
        }
    }
}

#[derive(Debug, Error, PartialEq)]
#[error("each part of the Pomodoro takes from 1 to {MAX_MINUTES} minutes")]
pub struct PomodoroError;

impl PomodoroSettings {
    pub fn validate(&self) -> Result<(), PomodoroError> {
        let all = [self.focus, self.short_break, self.long_break];
        if all.iter().all(|minutes| (1..=MAX_MINUTES).contains(minutes)) {
            Ok(())
        } else {
            Err(PomodoroError)
        }
    }

    fn length(&self, phase: Phase) -> Duration {
        let minutes = match phase {
            Phase::Focus => self.focus,
            Phase::ShortBreak => self.short_break,
            Phase::LongBreak => self.long_break,
        };
        Duration::from_secs(u64::from(minutes) * 60)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

/// What the buttons on the panel ask for.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Command {
    Start,
    Pause,
    /// Goes to the next phase, which waits to be started.
    Skip,
    /// Puts the current phase back at its beginning.
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Clock {
    /// Not started yet, so it follows the settings.
    Ready,
    Paused {
        left: Duration,
        total: Duration,
    },
    Running {
        ends: Instant,
        total: Duration,
    },
}

/// Four focus sessions with short breaks between them, then a long one.
///
/// A break starts by itself when a session ends. The next session waits for the person to be back.
#[derive(Debug)]
pub struct Pomodoro {
    phase: Phase,
    /// Focus sessions finished since the last long break.
    done: u8,
    clock: Clock,
}

/// What a panel shows. Times are durations, because the clocks of the phone and the PC may differ.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PomodoroView {
    pub phase: Phase,
    pub running: bool,
    pub left_ms: u64,
    pub total_ms: u64,
    pub done: u8,
    pub sessions: u8,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            phase: Phase::Focus,
            done: 0,
            clock: Clock::Ready,
        }
    }
}

impl Pomodoro {
    pub fn apply(&mut self, command: Command, settings: &PomodoroSettings, now: Instant) {
        match (command, self.clock) {
            (Command::Start, Clock::Ready) => self.run(settings, now),
            (Command::Start, Clock::Paused { left, total }) => {
                self.clock = Clock::Running {
                    ends: now + left,
                    total,
                }
            }
            (Command::Pause, Clock::Running { ends, total }) => {
                self.clock = Clock::Paused {
                    left: ends.saturating_duration_since(now),
                    total,
                }
            }
            (Command::Start | Command::Pause, _) => {}
            (Command::Skip, _) => self.next(false),
            (Command::Reset, _) => self.clock = Clock::Ready,
        }
    }

    /// Moves on when the time is up. Returns whether it was.
    pub fn finish_if_due(&mut self, settings: &PomodoroSettings, now: Instant) -> bool {
        if self.ends().is_none_or(|ends| ends > now) {
            return false;
        }
        self.next(true);
        if self.phase != Phase::Focus {
            self.run(settings, now);
        }
        true
    }

    /// When the current phase ends, if it is running.
    pub fn ends(&self) -> Option<Instant> {
        match self.clock {
            Clock::Running { ends, .. } => Some(ends),
            _ => None,
        }
    }

    pub fn view(&self, settings: &PomodoroSettings, now: Instant) -> PomodoroView {
        let (left, total) = match self.clock {
            Clock::Ready => (settings.length(self.phase), settings.length(self.phase)),
            Clock::Paused { left, total } => (left, total),
            Clock::Running { ends, total } => (ends.saturating_duration_since(now), total),
        };
        PomodoroView {
            phase: self.phase,
            running: self.ends().is_some(),
            left_ms: left.as_millis() as u64,
            total_ms: total.as_millis() as u64,
            done: self.done,
            sessions: SESSIONS,
        }
    }

    fn run(&mut self, settings: &PomodoroSettings, now: Instant) {
        let total = settings.length(self.phase);
        self.clock = Clock::Running {
            ends: now + total,
            total,
        };
    }

    /// Only sessions that ran to the end count.
    fn next(&mut self, finished: bool) {
        self.clock = Clock::Ready;
        self.phase = match self.phase {
            Phase::Focus => {
                self.done += u8::from(finished);
                if self.done >= SESSIONS {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak => Phase::Focus,
            Phase::LongBreak => {
                self.done = 0;
                Phase::Focus
            }
        };
    }
}

#[cfg(test)]
#[path = "../../tests/domain/pomodoro.rs"]
mod tests;
