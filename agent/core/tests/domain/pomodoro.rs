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
