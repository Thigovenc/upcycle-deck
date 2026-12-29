use super::*;

fn disk(device: &str, name: &str, total: u64) -> Disk {
    Disk {
        device: device.into(),
        name: name.into(),
        used: 0,
        total,
    }
}

fn names(disks: Vec<Disk>) -> Vec<String> {
    let kept = DisksSnapshot::from_mounts(disks).disks;
    kept.into_iter().map(|d| d.name).collect()
}

#[test]
fn shows_each_disk_once() {
    let linux = vec![
        disk("/dev/sda2", "/home", 10),
        disk("/dev/sda1", "/boot/efi", 1),
        disk("/dev/sda2", "/", 10),
        disk("/dev/sdb1", "/media/usb", 5),
    ];
    assert_eq!(names(linux), ["/", "/media/usb"]);
}

#[test]
fn keeps_windows_disks_with_the_same_label() {
    let windows = vec![disk("", "D:", 5), disk("", "C:", 10), disk("DVD", "E:", 0)];
    assert_eq!(names(windows), ["C:", "D:"]);
}

#[test]
fn counts_traffic_through_a_vpn_once() {
    let moved = [(2000, 100), (1900, 90), (0, 0)].into_iter();
    let network = NetworkSnapshot::busiest(moved, Duration::from_secs(2));
    assert_eq!(network, NetworkSnapshot { down: 1000, up: 50 });
}

#[test]
fn the_busiest_engine_tells_the_usage() {
    let share = |pid: u32, engine: &str, value: f64| (format!("pid_{pid}_luid_0x0_0x1_phys_0_{engine}"), value);
    let shares = [
        share(1, "eng_0_engtype_3d", 20.0),
        share(2, "eng_0_engtype_3d", 15.04),
        share(1, "eng_4_engtype_videodecode", 30.0),
    ];
    assert_eq!(busiest_engine(&shares), 35.0);
    assert_eq!(busiest_engine(&[share(1, "eng_0_engtype_3d", 130.0)]), 100.0);
    assert_eq!(busiest_engine(&[]), 0.0);
}

#[test]
fn finds_the_sensor_of_the_processor() {
    assert!(processor_sensor("coretemp Package id 0") && processor_sensor("k10temp Tctl"));
    assert!(!processor_sensor("coretemp Core 0") && !processor_sensor("nvme Composite"));
}

#[test]
fn normalizes_values() {
    let s = CpuSnapshot {
        name: "CPU".into(),
        usage: 41.2678,
        cores: vec![-3.0, 104.0, 12.34],
        temperature: None,
    }
    .normalized();
    assert_eq!(s.usage, 41.3);
    assert_eq!(s.cores, vec![0.0, 100.0, 12.3]);
}
