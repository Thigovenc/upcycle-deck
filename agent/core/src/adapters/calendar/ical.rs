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
#[path = "../../../tests/adapters/calendar/ical.rs"]
mod tests;
