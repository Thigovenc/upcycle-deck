//! Reads the iCal format (RFC 5545) with the `calcard` crate, which knows repetitions and time zones.

use std::collections::BTreeMap;

use calcard::common::PartialDateTime;
use calcard::common::timezone::Tz;
use calcard::icalendar::dates::TimeOrDelta;
use calcard::icalendar::{
    ICalendar, ICalendarComponent, ICalendarComponentType, ICalendarProperty, ICalendarStatus, ICalendarValue,
};
use calcard::{Entry, Parser};
use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike};

use crate::domain::calendar::{CalendarEntry, Period, clean_title, in_order};

/// An event every minute since 1970 would never end.
const MOST_REPETITIONS: usize = 20_000;

/// The events of the period, on the clock of `here`. Nothing when the text is not a calendar.
pub fn read(text: &str, period: Period, here: &impl TimeZone) -> Option<Vec<CalendarEntry>> {
    let mut parser = Parser::new(text.trim_start_matches('\u{feff}'));
    let mut entries = Vec::new();
    let mut found = false;
    loop {
        match parser.entry() {
            Entry::ICalendar(calendar) => {
                found = true;
                for event in split(calendar, period) {
                    add(&event, period, here, &mut entries);
                }
            }
            Entry::Eof => break,
            _ => {}
        }
    }
    found.then(|| in_order(entries))
}

/// One calendar per event, with the changes made to single repetitions of it. `calcard` finds the
/// repetition a change belongs to by its time only, so events at the same time would get mixed up.
fn split(calendar: ICalendar, period: Period) -> Vec<ICalendar> {
    let resolver = calendar.build_owned_tz_resolver();
    let mut zones = Vec::new();
    let mut events: BTreeMap<String, Vec<ICalendarComponent>> = BTreeMap::new();
    for (i, mut component) in calendar.components.into_iter().enumerate() {
        match component.component_type {
            ICalendarComponentType::VEvent => {
                let start = component.property(&ICalendarProperty::Dtstart);
                let zone = resolver.resolve_or_default(start.and_then(|s| s.tz_id()));
                end_repetitions(&mut component, zone, period);
                // It also wants the same version number on both, which calendars don't promise.
                component.entries.retain(|e| e.name != ICalendarProperty::Sequence);
                let id = component.uid().map_or_else(|| format!("no id {i}"), str::to_string);
                events.entry(id).or_default().push(component);
            }
            ICalendarComponentType::VTimezone | ICalendarComponentType::Standard | ICalendarComponentType::Daylight => {
                zones.push((i, component))
            }
            _ => {}
        }
    }
    // The parts of a time zone are found by their position, which changes here.
    let position: BTreeMap<u32, u32> = zones
        .iter()
        .enumerate()
        .map(|(new, (old, _))| (*old as u32, new as u32))
        .collect();
    let zones: Vec<_> = zones
        .into_iter()
        .map(|(_, mut zone)| {
            zone.component_ids = zone
                .component_ids
                .iter()
                .filter_map(|id| position.get(id).copied())
                .collect();
            zone
        })
        .collect();
    events
        .into_values()
        .map(|event| ICalendar {
            components: zones.iter().cloned().chain(event).collect(),
        })
        .collect()
}

/// Repetitions end with the period at the latest. The end they come with is often in UTC while
/// `calcard` compares it with the time of the event, so it is written in that time.
fn end_repetitions(event: &mut ICalendarComponent, zone: Tz, period: Period) {
    let latest = period.last.and_time(NaiveTime::MIN) + Days::new(2);
    for entry in &mut event.entries {
        for value in &mut entry.values {
            let ICalendarValue::RecurrenceRule(rule) = value else {
                continue;
            };
            // With a number of repetitions there is no end date, and they end anyway.
            if rule.count.is_some() {
                continue;
            }
            let until = rule.until.as_ref().and_then(|until| {
                let has_time = until.has_time();
                let until = until.to_date_time()?;
                Some(match until.offset {
                    Some(offset) => {
                        let moment = offset.from_local_datetime(&until.date_time).single()?;
                        if zone.is_floating() {
                            until.date_time
                        } else {
                            moment.with_timezone(&zone).naive_local()
                        }
                    }
                    // A date includes that whole day.
                    None if !has_time => until.date_time.date().and_hms_opt(23, 59, 59)?,
                    None => until.date_time,
                })
            });
            rule.until = Some(partial(until.map_or(latest, |until| until.min(latest))));
        }
    }
}

fn partial(at: NaiveDateTime) -> PartialDateTime {
    PartialDateTime {
        year: Some(at.year() as u16),
        month: Some(at.month() as u8),
        day: Some(at.day() as u8),
        hour: Some(at.hour() as u8),
        minute: Some(at.minute() as u8),
        second: Some(at.second() as u8),
        ..Default::default()
    }
}

fn add(event: &ICalendar, period: Period, here: &impl TimeZone, entries: &mut Vec<CalendarEntry>) {
    // Without a time zone, a time is on the clock of whoever looks at it.
    for one in event.expand_dates(Tz::Floating, MOST_REPETITIONS).events {
        let Some(component) = event.component_by_id(one.comp_id) else {
            continue;
        };
        if component.status() == Some(&ICalendarStatus::Cancelled) {
            continue;
        }
        let whole_days = match component
            .property(&ICalendarProperty::Dtstart)
            .and_then(|s| s.values.first())
        {
            Some(ICalendarValue::PartialDateTime(start)) => !start.has_time(),
            _ => false,
        };
        let end = match one.end {
            TimeOrDelta::Time(end) => Some(end),
            TimeOrDelta::Delta(length) => one.start.checked_add_signed(length),
        };
        let start = local(one.start, here);
        let end = end.map_or(start, |end| local(end, here));
        let title = component
            .property(&ICalendarProperty::Summary)
            .and_then(|s| s.values.first());
        let title = clean_title(title.and_then(|t| t.as_text()).unwrap_or_default());
        for day in period.days(start.date(), last_day(start, end)) {
            entries.push(CalendarEntry {
                day,
                time: (!whole_days && day == start.date()).then(|| start.time()),
                title: title.clone(),
            });
        }
    }
}

fn local(at: DateTime<Tz>, here: &impl TimeZone) -> NaiveDateTime {
    if at.timezone().is_floating() {
        at.naive_local()
    } else {
        at.with_timezone(here).naive_local()
    }
}

/// An event that ends at midnight is not on the day that begins then.
fn last_day(start: NaiveDateTime, end: NaiveDateTime) -> NaiveDate {
    let last = if end.time() == NaiveTime::MIN {
        end.date().pred_opt().unwrap_or(end.date())
    } else {
        end.date()
    };
    last.max(start.date())
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    /// Lines of the events as "day time title", seen from São Paulo in January 2027.
    fn shown(events: &str) -> Vec<String> {
        let text = format!("BEGIN:VCALENDAR\nVERSION:2.0\n{events}\nEND:VCALENDAR\n").replace('\n', "\r\n");
        let day = |d| NaiveDate::from_ymd_opt(2027, 1, d).unwrap();
        let period = Period {
            first: day(1),
            last: day(31),
        };
        let entries = read(&text, period, &FixedOffset::west_opt(3 * 3600).unwrap()).unwrap();
        let line = |e: CalendarEntry| {
            let time = e.time.map_or("-".into(), |t| t.format("%H:%M").to_string());
            format!("{} {time} {}", e.day.day(), e.title)
        };
        entries.into_iter().map(line).collect()
    }

    fn event(lines: &str) -> String {
        format!("BEGIN:VEVENT\n{lines}\nEND:VEVENT\n")
    }

    #[test]
    fn reads_times_on_this_computers_clock() {
        let events = [
            "UID:1\nSUMMARY:Utc\nDTSTART:20270105T020000Z\nDTEND:20270105T030000Z",
            "UID:2\nSUMMARY:Lisbon\\, by name\nDTSTART;TZID=Europe/Lisbon:20270105T120000\nDTEND;TZID=Europe/Lisbon:20270105T130000",
            "UID:3\nSUMMARY:Outlook\nDTSTART;TZID=E. South America Standard Time:20270105T140000\nDURATION:PT1H",
            "UID:4\nSUMMARY:No zone\nDTSTART:20270105T150000",
            "UID:5\nSUMMARY:Other year\nDTSTART:20280105T150000Z",
            "UID:6\nSUMMARY:Cancelled\nSTATUS:CANCELLED\nDTSTART:20270105T150000Z",
        ];
        let expected = [
            "4 23:00 Utc",
            "5 09:00 Lisbon, by name",
            "5 14:00 Outlook",
            "5 15:00 No zone",
        ];
        assert_eq!(shown(&events.map(event).concat()), expected);
    }

    #[test]
    fn whole_days_and_events_over_midnight() {
        let events = [
            "UID:1\nSUMMARY:Holiday\nDTSTART;VALUE=DATE:20270101",
            "UID:2\nSUMMARY:Trip\nDTSTART;VALUE=DATE:20270130\nDTEND;VALUE=DATE:20270203",
            "UID:3\nSUMMARY:Party\nDTSTART:20270109T220000\nDTEND:20270110T040000",
            "UID:4\nSUMMARY:Until midnight\nDTSTART:20270112T220000\nDTEND:20270113T000000",
        ];
        let expected = [
            "1 - Holiday",
            "9 22:00 Party",
            "10 - Party",
            "12 22:00 Until midnight",
            "30 - Trip",
            "31 - Trip",
        ];
        assert_eq!(shown(&events.map(event).concat()), expected);
    }

    #[test]
    fn repeats_with_exceptions_and_changes() {
        let zone = "TZID=America/Sao_Paulo";
        let events = [
            format!(
                "UID:1\nSUMMARY:Class\nSEQUENCE:0\nDTSTART;{zone}:20200106T090000\nDTEND;{zone}:20200106T100000\nRRULE:FREQ=WEEKLY;BYDAY=MO\nEXDATE;{zone}:20270111T090000"
            ),
            // Moved from the 18th to the 19th. Its version number is another one, as Google does.
            format!(
                "UID:1\nSUMMARY:Class, moved\nSEQUENCE:3\nRECURRENCE-ID;{zone}:20270118T090000\nDTSTART;{zone}:20270119T100000\nDTEND;{zone}:20270119T110000"
            ),
            // At the same time as the class, and not moved.
            format!("UID:2\nSUMMARY:Backup\nSEQUENCE:3\nDTSTART;{zone}:20270118T090000\nRRULE:FREQ=WEEKLY;COUNT=2"),
        ];
        let expected = [
            "4 09:00 Class",
            "18 09:00 Backup",
            "19 10:00 Class, moved",
            "25 09:00 Backup",
            "25 09:00 Class",
        ];
        assert_eq!(shown(&events.map(|e| event(&e)).concat()), expected);
    }

    #[test]
    fn repetitions_end_on_the_clock_of_the_event() {
        // The last one is on the 3rd at 20:00 in Tokyo, which is 11:00 in UTC.
        let tokyo =
            "UID:1\nSUMMARY:Tokyo\nDTSTART;TZID=Asia/Tokyo:20270102T200000\nRRULE:FREQ=DAILY;UNTIL=20270103T145959Z";
        assert_eq!(shown(&event(tokyo)), ["2 08:00 Tokyo", "3 08:00 Tokyo"]);
        let days = "UID:1\nSUMMARY:Days\nDTSTART;VALUE=DATE:20270102\nRRULE:FREQ=DAILY;UNTIL=20270103";
        assert_eq!(shown(&event(days)), ["2 - Days", "3 - Days"]);
    }

    #[test]
    fn a_web_page_is_not_a_calendar() {
        let day = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let period = Period::around(day);
        assert_eq!(
            read("<!doctype html><title>Sign in</title>", period, &chrono::Utc),
            None
        );
        assert_eq!(
            read("BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n", period, &chrono::Utc),
            Some(vec![])
        );
    }
}
