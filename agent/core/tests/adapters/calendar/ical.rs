use chrono::FixedOffset;

use super::*;

/// Lines of the events as "day time title", seen from São Paulo in January 2027.
fn shown(events: &str) -> Vec<String> {
    let text = format!("BEGIN:VCALENDAR\nVERSION:2.0\n{events}\nEND:VCALENDAR\n").replace('\n', "\r\n");
    let day = |d| NaiveDate::from_ymd_opt(2027, 1, d).unwrap();
    let period = Period {
        first: day(1),
        last: day(31),
    };
    let entries = read(&text, period, &FixedOffset::west_opt(3 * 3600).unwrap()).unwrap();
    let line = |e: CalendarEntry| {
        let time = e.time.map_or("-".into(), |t| t.format("%H:%M").to_string());
        format!("{} {time} {}", e.day.day(), e.title)
    };
    entries.into_iter().map(line).collect()
}

fn event(lines: &str) -> String {
    format!("BEGIN:VEVENT\n{lines}\nEND:VEVENT\n")
}

#[test]
fn reads_times_on_this_computers_clock() {
    let events = [
        "UID:1\nSUMMARY:Utc\nDTSTART:20270105T020000Z\nDTEND:20270105T030000Z",
        "UID:2\nSUMMARY:Lisbon\\, by name\nDTSTART;TZID=Europe/Lisbon:20270105T120000\nDTEND;TZID=Europe/Lisbon:20270105T130000",
        "UID:3\nSUMMARY:Outlook\nDTSTART;TZID=E. South America Standard Time:20270105T140000\nDURATION:PT1H",
        "UID:4\nSUMMARY:No zone\nDTSTART:20270105T150000",
        "UID:5\nSUMMARY:Other year\nDTSTART:20280105T150000Z",
        "UID:6\nSUMMARY:Cancelled\nSTATUS:CANCELLED\nDTSTART:20270105T150000Z",
    ];
    let expected = [
        "4 23:00 Utc",
        "5 09:00 Lisbon, by name",
        "5 14:00 Outlook",
        "5 15:00 No zone",
    ];
    assert_eq!(shown(&events.map(event).concat()), expected);
}

#[test]
fn whole_days_and_events_over_midnight() {
    let events = [
        "UID:1\nSUMMARY:Holiday\nDTSTART;VALUE=DATE:20270101",
        "UID:2\nSUMMARY:Trip\nDTSTART;VALUE=DATE:20270130\nDTEND;VALUE=DATE:20270203",
        "UID:3\nSUMMARY:Party\nDTSTART:20270109T220000\nDTEND:20270110T040000",
        "UID:4\nSUMMARY:Until midnight\nDTSTART:20270112T220000\nDTEND:20270113T000000",
    ];
    let expected = [
        "1 - Holiday",
        "9 22:00 Party",
        "10 - Party",
        "12 22:00 Until midnight",
        "30 - Trip",
        "31 - Trip",
    ];
    assert_eq!(shown(&events.map(event).concat()), expected);
}

#[test]
fn repeats_with_exceptions_and_changes() {
    let zone = "TZID=America/Sao_Paulo";
    let events = [
        format!(
            "UID:1\nSUMMARY:Class\nSEQUENCE:0\nDTSTART;{zone}:20200106T090000\nDTEND;{zone}:20200106T100000\nRRULE:FREQ=WEEKLY;BYDAY=MO\nEXDATE;{zone}:20270111T090000"
        ),
        // Moved from the 18th to the 19th. Its version number is another one, as Google does.
        format!(
            "UID:1\nSUMMARY:Class, moved\nSEQUENCE:3\nRECURRENCE-ID;{zone}:20270118T090000\nDTSTART;{zone}:20270119T100000\nDTEND;{zone}:20270119T110000"
        ),
        // At the same time as the class, and not moved.
        format!("UID:2\nSUMMARY:Backup\nSEQUENCE:3\nDTSTART;{zone}:20270118T090000\nRRULE:FREQ=WEEKLY;COUNT=2"),
    ];
    let expected = [
        "4 09:00 Class",
        "18 09:00 Backup",
        "19 10:00 Class, moved",
        "25 09:00 Backup",
        "25 09:00 Class",
    ];
    assert_eq!(shown(&events.map(|e| event(&e)).concat()), expected);
}

#[test]
fn repetitions_end_on_the_clock_of_the_event() {
    // The last one is on the 3rd at 20:00 in Tokyo, which is 11:00 in UTC.
    let tokyo =
        "UID:1\nSUMMARY:Tokyo\nDTSTART;TZID=Asia/Tokyo:20270102T200000\nRRULE:FREQ=DAILY;UNTIL=20270103T145959Z";
    assert_eq!(shown(&event(tokyo)), ["2 08:00 Tokyo", "3 08:00 Tokyo"]);
    let days = "UID:1\nSUMMARY:Days\nDTSTART;VALUE=DATE:20270102\nRRULE:FREQ=DAILY;UNTIL=20270103";
    assert_eq!(shown(&event(days)), ["2 - Days", "3 - Days"]);
}

#[test]
fn a_web_page_is_not_a_calendar() {
    let day = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    let period = Period::around(day);
    assert_eq!(
        read("<!doctype html><title>Sign in</title>", period, &chrono::Utc),
        None
    );
    assert_eq!(
        read("BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n", period, &chrono::Utc),
        Some(vec![])
    );
}
