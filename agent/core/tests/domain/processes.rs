use super::*;

fn process(pid: u32, parent: u32, name: &str, usage: f32, memory: u64) -> Process {
    Process {
        pid,
        parent: Some(parent),
        name: name.into(),
        usage,
        memory,
        system: false,
    }
}

#[test]
fn adds_up_the_processes_of_a_program() {
    let all = [
        process(1, 0, "chrome", 4.0, 10),
        process(2, 1, "chrome", 2.5, 20),
        process(3, 0, "code", 1.0, 5),
    ];
    let mut found = programs(&all, 99);
    found.sort_by(|a, b| a.name.cmp(&b.name));
    assert_eq!((found[0].usage, found[0].memory), (6.5, 30));
    assert_eq!(found[0].pids, [1, 2]);
    assert_eq!(found.len(), 2);
}

#[test]
fn shows_five_by_processor_or_memory() {
    let mut all: Vec<_> = (1..=6).map(|i| process(i, 0, &format!("p{i}"), i as f32, 0)).collect();
    all.push(process(7, 0, "hungry", 0.0, 50));
    let shown = top(programs(&all, 99), 100, true).programs;
    let names: Vec<_> = shown.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["hungry", "p6", "p5", "p4", "p3"]);
}

#[test]
fn protects_the_system_itself_and_what_started_it() {
    let mut service = process(4, 0, "svchost", 0.0, 0);
    service.system = true;
    let all = [
        process(1, 0, "terminal", 0.0, 0),
        process(2, 1, "upcycle-desktop", 0.0, 0),
        process(3, 2, "msedgewebview2", 0.0, 0),
        service,
        process(5, 0, "svchost", 0.0, 0),
        process(6, 2, "game", 0.0, 0),
    ];
    let can_end: Vec<_> = programs(&all, 2).into_iter().filter(|p| p.can_end).collect();
    assert_eq!(can_end.len(), 1);
    assert_eq!(can_end[0].name, "game");
    assert!(top(can_end, 1, false).programs.iter().all(|p| !p.can_end));
}

#[test]
fn survives_parents_in_a_circle() {
    let all = [process(1, 2, "a", 0.0, 0), process(2, 1, "b", 0.0, 0)];
    assert_eq!(lineage(&all, 1), HashSet::from([1, 2]));
}
