use super::*;

#[test]
fn reads_this_computer() {
    let memory = SysinfoMemory::new().unwrap().sample().unwrap();
    assert!(memory.used > 0 && memory.used <= memory.total);
    for disk in SysinfoDisks.sample().unwrap().disks {
        assert!(!disk.name.is_empty() && disk.used <= disk.total);
    }
    SysinfoNetwork::new().unwrap().sample().unwrap();
}
