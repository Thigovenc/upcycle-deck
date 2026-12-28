use std::sync::Arc;
use std::time::Duration;

use crate::bus::{Event, EventBus};
use crate::ports::CpuSource;

/// Samples the CPU on a fixed interval and publishes `stats.cpu`, only while someone is listening.
pub async fn run_cpu_collector(mut source: Box<dyn CpuSource>, bus: Arc<EventBus>, every: Duration) {
    let mut ticker = tokio::time::interval(every);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        ticker.tick().await;
        if !bus.has_subscribers() {
            continue;
        }
        match source.sample() {
            Ok(snapshot) => bus.publish(Event::Cpu(snapshot.normalized())),
            Err(err) => tracing::warn!(%err, "could not read the CPU"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stats::CpuSnapshot;

    struct FakeCpu(f32);

    impl CpuSource for FakeCpu {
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
        let task = tokio::spawn(run_cpu_collector(
            Box::new(FakeCpu(0.0)),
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
