use super::*;
use crate::application::config::tests::service as config_service;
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
            temperature: None,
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

#[tokio::test]
async fn costly_readings_wait_for_a_widget() {
    let every = Duration::from_millis(10);
    for (widget, expected) in [("cpu", true), ("not on any page", false)] {
        let bus = Arc::new(EventBus::new(16));
        let rx = bus.subscribe();
        let configs = Arc::new(config_service(Arc::new(EventBus::new(4))).0);
        let task = tokio::spawn(run_widget_collector(
            FakeCpu(0.0),
            widget,
            Event::Cpu,
            configs,
            bus.clone(),
            every,
        ));
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(!rx.is_empty(), expected, "{widget}");
        task.abort();
    }
}
