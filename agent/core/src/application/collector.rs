use std::sync::Arc;
use std::time::Duration;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stats::CpuSnapshot;

    struct FakeCpu(f32);

    impl StatsSource for FakeCpu {
        type Reading = CpuSnapshot;

        fn sample(&mut self) -> anyhow::Result<CpuSnapshot> {
            self.0 += 1.0;
            Ok(CpuSnapshot {
                name: "Fake CPU".into(),
                usage: self.0,
                cores: vec![self.0],
            })
        }
    }

    #[tokio::test]
    async fn publishes_readings_to_subscribers() {
        let bus = Arc::new(EventBus::new(16));
        let mut rx = bus.subscribe();
        let task = tokio::spawn(run_collector(
            FakeCpu(0.0),
            Event::Cpu,
            bus.clone(),
            Duration::from_millis(10),
        ));
        let event = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .unwrap()
            .unwrap();
        let Event::Cpu(first) = event else {
            panic!("expected a CPU reading, got {event:?}");
        };
        assert_eq!(first.name, "Fake CPU");
        assert!(first.usage >= 1.0);
        task.abort();
    }
}
