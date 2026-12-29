use std::fmt;

use chrono::{Datelike, Months, NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize, Serializer};
use thiserror::Error;

const MONTHS_AHEAD: Months = Months::new(6);
const LONGEST_ADDRESS: usize = 2000;
const LONGEST_TITLE: usize = 200;
/// Far more than anyone's half year, and still a small message for the phone.
const MOST: usize = 1000;

/// Where a calendar can be read, in the iCal format. Whoever has the address can read the calendar, so
/// it works like a password: it is never sent to phones, logged or shown again.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CalendarAddress(String);

impl fmt::Debug for CalendarAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CalendarAddress(hidden)")
    }
}

#[derive(Debug, Error, PartialEq)]
pub enum AddressError {
    #[error("Paste the address of the calendar first")]
    Empty,
    #[error("The address has to start with https:// or webcal://")]
    NotSecure,
    #[error("This doesn't look like an address")]
    Invalid,
}

impl CalendarAddress {
    pub fn new(text: &str) -> Result<Self, AddressError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(AddressError::Empty);
        }
        // `webcal` only tells programs that it is a calendar.
        let rest = ["https://", "webcal://"]
            .iter()
            .find_map(|scheme| {
                let start = text.get(..scheme.len())?;
                start.eq_ignore_ascii_case(scheme).then(|| &text[scheme.len()..])
            })
            .ok_or(AddressError::NotSecure)?;
        let strange = |c: char| c.is_whitespace() || c.is_control();
        if rest.is_empty() || rest.starts_with('/') || rest.contains(strange) || rest.len() > LONGEST_ADDRESS {
            return Err(AddressError::Invalid);
        }
        Ok(Self(format!("https://{rest}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An event on one day. One that takes three days is there three times.
/// Compares in the order of the panel: by day, first what takes the whole day.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct CalendarEntry {
    /// `2026-12-31`, on the clock of this computer.
    pub day: NaiveDate,
    /// `14:30`, or nothing when it takes the whole day or began before it.
    #[serde(serialize_with = "hour_and_minute")]
    pub time: Option<NaiveTime>,
    pub title: String,
}

fn hour_and_minute<S: Serializer>(time: &Option<NaiveTime>, serializer: S) -> Result<S::Ok, S::Error> {
    time.map(|t| t.format("%H:%M").to_string()).serialize(serializer)
}

/// The days the panel gets events for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Period {
    pub first: NaiveDate,
    pub last: NaiveDate,
}

impl Period {
    /// From the start of the month before, as the panel can turn back, to half a year ahead.
    pub fn around(today: NaiveDate) -> Self {
        let month = today.with_day(1).unwrap_or(today);
        Self {
            first: month.checked_sub_months(Months::new(1)).unwrap_or(month),
            last: today.checked_add_months(MONTHS_AHEAD).unwrap_or(today),
        }
    }

    /// The days from `first` to `last` that are inside.
    pub fn days(self, first: NaiveDate, last: NaiveDate) -> impl Iterator<Item = NaiveDate> {
        let last = last.min(self.last);
        first.max(self.first).iter_days().take_while(move |day| *day <= last)
    }
}

pub fn clean_title(title: &str) -> String {
    let title: String = title.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    match title.trim() {
        "" => "No title".into(),
        title => title.chars().take(LONGEST_TITLE).collect(),
    }
}

pub fn in_order(mut entries: Vec<CalendarEntry>) -> Vec<CalendarEntry> {
    entries.sort();
    entries.dedup();
    entries.truncate(MOST);
    entries
}

#[cfg(test)]
#[path = "../../tests/domain/calendar.rs"]
mod tests;
