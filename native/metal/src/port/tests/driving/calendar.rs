use seoul_port::seoul::calendar::{ServiceClock, service_clock};

/// Seconds since 1970 of a day at midnight in Seoul.
pub fn midnight(year: i64, month: i64, day: i64) -> f64 {
    // Days from the civil calendar, with years that begin in March.
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let days = y * 365 + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + day - 1 - 719_468;
    (days * 86400 - 9 * 3600) as f64
}
fn clock(date: &str, seconds: f64) -> (usize, f64) {
    let [y, m, d] = [0, 1, 2].map(|i| date.split('-').nth(i).unwrap().parse().unwrap());
    let ServiceClock { day, now } = service_clock(midnight(y, m, d) + seconds);
    (day, now)
}

#[test]
fn holidays_begin_at_three_in_the_morning() {
    assert_eq!(midnight(1970, 1, 1), -9. * 3600.);
    for date in ["2026-05-01", "2026-06-03", "2026-07-17", "2026-09-24", "2027-01-01", "2027-09-14"] {
        assert_eq!(clock(date, 10799.), (0, 97199.), "{date}");
        assert_eq!(clock(date, 10800.), (1, 10800.), "{date}");
    }
    for date in [
        "2026-02-18", "2026-03-02", "2026-05-25", "2026-08-17", "2026-10-05", "2027-02-09", "2027-05-03", "2027-05-13",
        "2027-07-19", "2027-08-16", "2027-10-04", "2027-10-11", "2027-12-27",
    ] {
        assert_eq!(clock(date, 10800.).0, 1, "{date}");
    }
    for date in ["2026-06-04", "2026-09-28", "2027-06-07", "2028-05-01"] {
        assert_eq!(clock(date, 10800.).0, 0, "{date}");
    }
    assert_eq!(clock("2026-06-04", 0.), (1, 86400.));
    for (year, total) in [(2026, 120), (2027, 119)] {
        // Nine in the morning of each day.
        let nine = |i: i32| midnight(year, 1, 1) + f64::from(i) * 86400. + 9. * 3600.;
        assert_eq!((0..365).map(|i| service_clock(nine(i)).day).sum::<usize>(), total);
    }
}
