use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use thiserror::Error;

const WATER_ML: RangeInclusive<u16> = 250..=10_000;
const BREAK_MINUTES: RangeInclusive<u16> = 1..=240;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WellnessSettings {
    /// Water to drink in a day.
    pub water_ml: u16,
    /// Time sitting before the reminder to get up.
    pub break_minutes: u16,
}

impl Default for WellnessSettings {
    fn default() -> Self {
        Self {
            water_ml: 2000,
            break_minutes: 60,
        }
    }
}

#[derive(Debug, Error, PartialEq)]
pub enum WellnessError {
    #[error("the water for a day goes from 250 to 10000 ml")]
    Water,
    #[error("the reminder to get up comes every 1 to 240 minutes")]
    Break,
}

impl WellnessSettings {
    pub fn validate(&self) -> Result<(), WellnessError> {
        if !WATER_ML.contains(&self.water_ml) {
            return Err(WellnessError::Water);
        }
        if !BREAK_MINUTES.contains(&self.break_minutes) {
            return Err(WellnessError::Break);
        }
        Ok(())
    }

    fn sitting(&self) -> Duration {
        Duration::from_secs(u64::from(self.break_minutes) * 60)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Period {
    Morning,
    Afternoon,
    Evening,
}

/// In which parts of one day the water was drunk.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WaterDay {
    /// The day on this computer's calendar, e.g. `2026-12-28`.
    pub date: String,
    pub taken: BTreeSet<Period>,
}

impl WaterDay {
    /// Every day starts with nothing marked.
    pub fn on(self, today: &str) -> Self {
        if self.date == today {
            self
        } else {
            Self {
                date: today.into(),
                taken: BTreeSet::new(),
            }
        }
    }

    pub fn mark(&mut self, period: Period, taken: bool) {
        if taken {
            self.taken.insert(period);
        } else {
            self.taken.remove(&period);
        }
    }
}

/// Counts the time sitting. Once it is up, it waits for the person to say they got up.
#[derive(Debug)]
pub struct BreakTimer {
    since: Instant,
    told: bool,
}

/// What a panel shows. No time left means it is time to get up.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BreakView {
    pub left_ms: u64,
    pub total_ms: u64,
}

impl BreakTimer {
    pub fn new(now: Instant) -> Self {
        Self {
            since: now,
            told: false,
        }
    }

    /// Whether the time ran out since the last call. Says so only once per break.
    pub fn just_ended(&mut self, settings: &WellnessSettings, now: Instant) -> bool {
        let ended = self.left(settings, now).is_zero();
        let news = ended && !self.told;
        self.told = ended;
        news
    }

    pub fn view(&self, settings: &WellnessSettings, now: Instant) -> BreakView {
        BreakView {
            left_ms: self.left(settings, now).as_millis() as u64,
            total_ms: settings.sitting().as_millis() as u64,
        }
    }

    fn left(&self, settings: &WellnessSettings, now: Instant) -> Duration {
        settings
            .sitting()
            .saturating_sub(now.saturating_duration_since(self.since))
    }
}

#[cfg(test)]
#[path = "../../tests/domain/wellness.rs"]
mod tests;
