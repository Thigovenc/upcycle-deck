use super::*;

#[test]
fn writes_marks_and_removes() {
    let mut list = TaskList::default();
    list.add(" Buy\tcoffee \n").unwrap();
    list.add("Call the bank").unwrap();
    assert_eq!(list.tasks[0].text, "Buy coffee");
    list.mark(1, true).unwrap();
    list.remove_done();
    assert_eq!(list.tasks.len(), 1);
    list.remove(2);
    list.add("New").unwrap();
    assert_eq!(list.tasks[0].id, 3, "ids are not used again");
    assert_eq!(list.mark(2, true), Err(TaskError::Missing));
}

#[test]
fn refuses_empty_long_and_too_many() {
    let mut list = TaskList::default();
    assert_eq!(list.add(" \n"), Err(TaskError::Empty));
    assert_eq!(list.add(&"é".repeat(201)), Err(TaskError::TooLong));
    for _ in 0..100 {
        list.add(&"é".repeat(200)).unwrap();
    }
    assert_eq!(list.add("one more"), Err(TaskError::Full));
}
