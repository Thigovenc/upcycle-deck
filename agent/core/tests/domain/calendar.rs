use super::*;

#[test]
fn accepts_only_secure_addresses() {
    let address = |text| CalendarAddress::new(text).map(|a| a.as_str().to_string());
    assert_eq!(address(" https://a.com/x.ics\n").unwrap(), "https://a.com/x.ics");
    assert_eq!(address("WebCal://a.com/x.ics").unwrap(), "https://a.com/x.ics");
    assert_eq!(address("  "), Err(AddressError::Empty));
    for text in ["http://a.com/x.ics", "file:///C:/x.ics", "a.com", "é"] {
        assert_eq!(address(text), Err(AddressError::NotSecure), "{text}");
    }
    for text in ["https://", "https:///x", "https://a.com/x y"] {
        assert_eq!(address(text), Err(AddressError::Invalid), "{text}");
    }
}

#[test]
fn never_prints_the_address() {
    let address = CalendarAddress::new("https://a.com/secret.ics").unwrap();
    assert!(!format!("{address:?}").contains("secret"));
}

#[test]
fn covers_the_month_before_and_half_a_year() {
    let day = |text: &str| text.parse::<NaiveDate>().unwrap();
    let period = Period::around(day("2026-08-31"));
    assert_eq!((period.first, period.last), (day("2026-07-01"), day("2027-02-28")));
    let days: Vec<_> = period.days(day("2026-06-20"), day("2026-07-02")).collect();
    assert_eq!(days, [day("2026-07-01"), day("2026-07-02")]);
    assert_eq!(period.days(day("2027-02-28"), day("9999-12-31")).count(), 1);
    assert_eq!(period.days(day("2030-01-01"), day("2030-01-02")).count(), 0);
}

#[test]
fn whole_days_come_first() {
    let entry = |day: &str, time: Option<&str>, title: &str| CalendarEntry {
        day: day.parse().unwrap(),
        time: time.map(|t| t.parse().unwrap()),
        title: title.into(),
    };
    let sorted = in_order(vec![
        entry("2026-12-31", Some("09:00:00"), "b"),
        entry("2026-12-31", None, "z"),
        entry("2026-12-30", Some("10:00:00"), "a"),
        entry("2026-12-31", None, "z"),
    ]);
    let titles: Vec<_> = sorted.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(titles, ["a", "z", "b"]);
    let json = serde_json::to_value(&sorted[2]).unwrap();
    assert_eq!(
        json,
        serde_json::json!({ "day": "2026-12-31", "time": "09:00", "title": "b" })
    );
    assert_eq!(clean_title(" a\nb "), "a b");
    assert_eq!(clean_title("\t"), "No title");
}
