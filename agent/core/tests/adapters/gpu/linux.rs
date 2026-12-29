use super::*;

#[test]
fn reads_nvidia() {
    let gpu = nvidia("29, 1716, 8188, 51, NVIDIA GeForce RTX 4060").unwrap();
    assert_eq!((gpu.usage, gpu.temperature), (29.0, Some(51.0)));
    assert_eq!(gpu.memory_used, 1716 * 1024 * 1024);
    assert_eq!(gpu.name, "NVIDIA GeForce RTX 4060");
    assert_eq!(nvidia("5, 1, 2, [N/A], Card").unwrap().temperature, None);
    assert_eq!(nvidia("NVIDIA-SMI has failed"), None);
}

#[test]
fn reads_amd() {
    let drm = std::env::temp_dir().join(format!("upcycle-test-{}-drm", std::process::id()));
    let _ = fs::remove_dir_all(&drm);
    let device = drm.join("card0/device");
    fs::create_dir_all(device.join("hwmon/hwmon3")).unwrap();
    fs::create_dir_all(drm.join("card1/device")).unwrap();
    for (file, value) in [
        ("gpu_busy_percent", "42\n"),
        ("mem_info_vram_used", "1000\n"),
        ("mem_info_vram_total", "8000\n"),
        ("hwmon/hwmon3/temp1_input", "61000\n"),
    ] {
        fs::write(device.join(file), value).unwrap();
    }
    let cards = amd(&drm);
    assert_eq!(cards.len(), 1, "a card of another brand is left out");
    assert_eq!((cards[0].usage, cards[0].temperature), (42.0, Some(61.0)));
    assert_eq!((cards[0].memory_used, cards[0].memory_total), (1000, 8000));
}
