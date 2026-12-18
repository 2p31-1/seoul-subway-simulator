//! src/seoul/calendar.ts

/// Days from 1970-01-01 in the Gregorian calendar.
const fn day_number(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}
// National holidays, including substitutes and the 2026-06-03 local elections.
// https://astro.kasi.re.kr/kor/life/post/calendarData?year=2026
// https://astro.kasi.re.kr/kor/life/post/calendarData?year=2027
// The 2026 almanac predates the addition of Labour Day and Constitution Day.
// https://www.law.go.kr/lsInfoP.do?chrClsCd=010102&lsiSeq=285779&viewCls=lsRvsDocInfoR
#[rustfmt::skip]
const DATES: [[i64; 3]; 46] = [
    [2026, 1, 1], [2026, 2, 16], [2026, 2, 17], [2026, 2, 18], [2026, 3, 1], [2026, 3, 2],
    [2026, 5, 1], [2026, 5, 5], [2026, 5, 24], [2026, 5, 25], [2026, 6, 3], [2026, 6, 6],
    [2026, 7, 17], [2026, 8, 15], [2026, 8, 17], [2026, 9, 24], [2026, 9, 25], [2026, 9, 26],
    [2026, 10, 3], [2026, 10, 5], [2026, 10, 9], [2026, 12, 25],
    [2027, 1, 1], [2027, 2, 6], [2027, 2, 7], [2027, 2, 8], [2027, 2, 9], [2027, 3, 1],
    [2027, 5, 1], [2027, 5, 3], [2027, 5, 5], [2027, 5, 13], [2027, 6, 6], [2027, 7, 17],
    [2027, 7, 19], [2027, 8, 15], [2027, 8, 16], [2027, 9, 14], [2027, 9, 15], [2027, 9, 16],
    [2027, 10, 3], [2027, 10, 4], [2027, 10, 9], [2027, 10, 11], [2027, 12, 25], [2027, 12, 27],
];
/// Ascending, for a binary search.
const HOLIDAYS: [i64; DATES.len()] = {
    let mut days = [0; DATES.len()];
    let mut i = 0;
    while i < days.len() {
        days[i] = day_number(DATES[i][0], DATES[i][1], DATES[i][2]);
        i += 1;
    }
    days
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ServiceClock {
    /// Seconds since midnight of the service day, which runs from 03:00.
    pub now: f64,
    /// 0 on weekdays, 1 on weekends and holidays.
    pub day: usize,
}
/// Free driving uses the two bundled timetables. Special operator schedules
/// are unavailable, and only weekends are inferred outside the years above.
pub fn service_clock(epoch_seconds: f64) -> ServiceClock {
    let kst = epoch_seconds.floor() as i64 + 9 * 3600;
    let date = (kst - 3 * 3600).div_euclid(86400);
    // 1970-01-01 was a Thursday.
    let weekend = matches!((date + 4).rem_euclid(7), 0 | 6);
    let holiday = weekend || HOLIDAYS.binary_search(&date).is_ok();
    ServiceClock { now: (kst - date * 86400) as f64, day: holiday as usize }
}
