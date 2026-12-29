use super::*;

#[test]
fn reads_this_computer() {
    // A virtual machine may have no card.
    if let Some(gpu) = WindowsGpu::default().sample().unwrap().gpu {
        assert!(!gpu.name.is_empty() && gpu.memory_total > 0);
        assert!((0.0..=100.0).contains(&gpu.usage));
        assert!(gpu.temperature.is_none_or(|t| (1.0..130.0).contains(&t)));
    }
}
