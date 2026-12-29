use super::*;

#[test]
fn events_serialize_with_their_topic_as_type() {
    let e = Event::Cpu(CpuSnapshot {
        name: "CPU".into(),
        usage: 12.5,
        cores: vec![10.0],
        temperature: None,
    });
    let v: serde_json::Value = serde_json::to_value(&e).unwrap();
    assert_eq!(v["type"], "stats.cpu");
    assert_eq!(v["usage"], 12.5);
    assert_eq!(e.topic(), "stats.cpu");
}

#[tokio::test]
async fn subscribers_receive_published_events() {
    let bus = EventBus::new(8);
    assert!(!bus.has_subscribers());
    let mut rx = bus.subscribe();
    assert!(bus.has_subscribers());
    bus.publish(Event::Cpu(CpuSnapshot {
        name: "CPU".into(),
        usage: 1.0,
        cores: vec![],
        temperature: None,
    }));
    assert_eq!(rx.recv().await.unwrap().topic(), "stats.cpu");
}
