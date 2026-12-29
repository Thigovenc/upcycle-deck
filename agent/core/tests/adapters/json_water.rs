use super::*;
use crate::domain::wellness::Period;

#[test]
fn saves_the_day() {
    let dir = std::env::temp_dir().join(format!("upcycle-test-{}-water", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let repo = JsonWaterRepository::new(dir.join("water.json"));
    assert_eq!(repo.load().unwrap(), WaterDay::default());
    let mut day = WaterDay::default().on("2026-12-28");
    day.mark(Period::Afternoon, true);
    repo.save(&day).unwrap();
    assert_eq!(repo.load().unwrap(), day);
    fs::write(dir.join("water.json"), "{").unwrap();
    assert!(repo.load().is_err());
}
