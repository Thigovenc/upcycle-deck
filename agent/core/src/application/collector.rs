use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::application::config::ConfigService;
use crate::bus::{Event, EventBus};
use crate::ports::StatsSource;

/// Takes a reading on a fixed interval and publishes it as an event, only while someone is listening.
pub async fn run_collector<S: StatsSource>(
    mut source: S,
    event: fn(S::Reading) -> Event,
    bus: Arc<EventBus>,
    every: Duration,
) {
    let mut ticker = tokio::time::interval(every);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        ticker.tick().await;
        if !bus.has_subscribers() {
            continue;
        }
        match source.sample() {
            Ok(reading) => bus.publish(event(reading)),
            Err(err) => tracing::warn!(source = std::any::type_name::<S>(), %err, "could not take a reading"),
        }
    }
}

/// The same for readings that take longer or cost more: only while a page has the `widget`, and
/// without holding up the rest of the agent.
pub async fn run_widget_collector<S: StatsSource + 'static>(
    source: S,
    widget: &'static str,
    event: fn(S::Reading) -> Event,
    configs: Arc<ConfigService>,
    bus: Arc<EventBus>,
    every: Duration,
) {
    let source = Arc::new(Mutex::new(source));
    let mut ticker = tokio::time::interval(every);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        ticker.tick().await;
        if !bus.has_subscribers() || !configs.shows(widget) {
            continue;
        }
        let (source, bus) = (source.clone(), bus.clone());
        let _ = tokio::task::spawn_blocking(move || match source.lock().unwrap().sample() {
            Ok(reading) => bus.publish(event(reading)),
            Err(err) => tracing::warn!(widget, "could not take a reading: {err:#}"),
        })
        .await;
    }
}

#[cfg(test)]
#[path = "../../tests/application/collector.rs"]
mod tests;
