use super::*;

#[test]
fn a_new_day_starts_with_nothing_marked() {
    let mut day = WaterDay::default().on("2026-12-28");
    day.mark(Period::Evening, true);
    day.mark(Period::Morning, true);
    day.mark(Period::Evening, false);
    assert_eq!(day.clone().on("2026-12-28").taken, BTreeSet::from([Period::Morning]));
    assert!(day.on("2026-12-29").taken.is_empty());
}

#[test]
fn reminds_once_and_waits() {
    let (settings, start) = (WellnessSettings::default(), Instant::now());
    let after = |minutes: u64| start + Duration::from_secs(minutes * 60);
    let mut timer = BreakTimer::new(start);
    assert!(!timer.just_ended(&settings, after(59)));
    assert!(timer.just_ended(&settings, after(60)));
    assert!(!timer.just_ended(&settings, after(90)));
    assert_eq!(timer.view(&settings, after(90)).left_ms, 0);
}

#[test]
fn a_longer_interval_gives_more_time_and_reminds_again() {
    let (mut settings, start) = (WellnessSettings::default(), Instant::now());
    let after = |minutes: u64| start + Duration::from_secs(minutes * 60);
    let mut timer = BreakTimer::new(start);
    assert!(timer.just_ended(&settings, after(60)));
    settings.break_minutes = 90;
    assert!(!timer.just_ended(&settings, after(61)));
    assert!(timer.just_ended(&settings, after(90)));
}

#[test]
fn refuses_amounts_that_make_no_sense() {
    let water = |water_ml| WellnessSettings {
        water_ml,
        ..Default::default()
    };
    assert_eq!(water(0).validate(), Err(WellnessError::Water));
    assert_eq!(water(10_001).validate(), Err(WellnessError::Water));
    assert_eq!(water(3000).validate(), Ok(()));
    let settings = WellnessSettings {
        break_minutes: 0,
        ..Default::default()
    };
    assert_eq!(settings.validate(), Err(WellnessError::Break));
}
