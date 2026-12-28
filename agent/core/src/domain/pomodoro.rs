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
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    fn minutes_left(p: &Pomodoro, s: &PomodoroSettings, now: Instant) -> f64 {
        p.view(s, now).left_ms as f64 / 60_000.0
    }

    #[test]
    fn a_break_starts_by_itself_and_the_next_session_waits() {
        let (mut p, s, now) = (Pomodoro::default(), PomodoroSettings::default(), Instant::now());
        p.apply(Command::Start, &s, now);
        assert!(!p.finish_if_due(&s, now + 24 * MINUTE));
        assert!(p.finish_if_due(&s, now + 25 * MINUTE));
        let view = p.view(&s, now + 25 * MINUTE);
        assert_eq!((view.phase, view.running, view.done), (Phase::ShortBreak, true, 1));

        assert!(p.finish_if_due(&s, now + 30 * MINUTE));
        let view = p.view(&s, now + 30 * MINUTE);
        assert_eq!((view.phase, view.running, view.done), (Phase::Focus, false, 1));
        assert!(!p.finish_if_due(&s, now + 300 * MINUTE));
    }

    #[test]
    fn the_long_break_comes_after_four_sessions() {
        let (mut p, s, mut now) = (Pomodoro::default(), PomodoroSettings::default(), Instant::now());
        let mut breaks = vec![];
        for _ in 0..5 {
            p.apply(Command::Start, &s, now);
            now += 25 * MINUTE;
            assert!(p.finish_if_due(&s, now));
            breaks.push(p.phase);
            now += 15 * MINUTE;
            assert!(p.finish_if_due(&s, now));
        }
        use Phase::*;
        assert_eq!(breaks, [ShortBreak, ShortBreak, ShortBreak, LongBreak, ShortBreak]);
    }

    #[test]
    fn pausing_keeps_the_time_left() {
        let (mut p, s, now) = (Pomodoro::default(), PomodoroSettings::default(), Instant::now());
        p.apply(Command::Start, &s, now);
        p.apply(Command::Pause, &s, now + 10 * MINUTE);
        assert_eq!(minutes_left(&p, &s, now + 60 * MINUTE), 15.0);
        p.apply(Command::Start, &s, now + 60 * MINUTE);
        // A second tap, for example on another phone, changes nothing.
        p.apply(Command::Start, &s, now + 61 * MINUTE);
        assert_eq!(minutes_left(&p, &s, now + 62 * MINUTE), 13.0);
        p.apply(Command::Reset, &s, now + 62 * MINUTE);
        assert_eq!(minutes_left(&p, &s, now + 62 * MINUTE), 25.0);
    }

    #[test]
    fn a_skipped_session_does_not_count() {
        let (mut p, s, now) = (Pomodoro::default(), PomodoroSettings::default(), Instant::now());
        p.apply(Command::Start, &s, now);
        p.apply(Command::Skip, &s, now);
        let view = p.view(&s, now);
        assert_eq!((view.phase, view.running, view.done), (Phase::ShortBreak, false, 0));
        p.apply(Command::Skip, &s, now);
        assert_eq!(p.phase, Phase::Focus);
    }

    #[test]
    fn new_settings_leave_a_started_phase_alone() {
        let (mut p, now) = (Pomodoro::default(), Instant::now());
        let old = PomodoroSettings::default();
        let new = PomodoroSettings {
            focus: 50,
            ..old.clone()
        };
        assert_eq!(minutes_left(&p, &new, now), 50.0);
        p.apply(Command::Start, &old, now);
        assert_eq!(minutes_left(&p, &new, now), 25.0);
    }

    #[test]
    fn refuses_lengths_that_make_no_sense() {
        for focus in [0, 181] {
            let settings = PomodoroSettings {
                focus,
                ..Default::default()
            };
            assert_eq!(settings.validate(), Err(PomodoroError));
        }
    }
}
