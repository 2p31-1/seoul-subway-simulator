//! Calls in traversal order, including repeat visits to the same station.
use super::*;
use super::data::Call;
use std::collections::BTreeMap;

struct Row {
    name: String,
    lines: Vec<String>,
    next: bool,
    pass: bool,
}

pub(super) struct Prepared {
    heading: String,
    rows: Vec<Row>,
}

fn planned(t: Option<f64>, estimated: bool, en: bool) -> String {
    let Some(seconds) = t else { return "—".into() };
    let mut label = clock(seconds);
    if estimated { label.push_str(tr(en, " 추정", " est.")); }
    label
}

fn observed(actual: Option<f64>, scheduled: Option<f64>, en: bool) -> String {
    let Some(sec) = actual else { return tr(en, "기록 없음", "Not recorded").into() };
    let mut at = clock(sec);
    if let Some(expected) = scheduled {
        at.push_str(&format!(" ({:+}{})", (sec - expected).round() as i64, tr(en, "초", "s")));
    }
    at
}

fn translated(value: Option<&str>, en: bool) -> &str {
    let Some(text) = value else { return "—"; };
    if !en { return text; }
    match text {
        "본선" => "Main",
        "대피선" => "Loop",
        "왼쪽" => "Left",
        "오른쪽" => "Right",
        "양쪽" => "Both",
        _ => text,
    }
}

fn visit(route: &Route, call: &Call, next: bool, past: bool, en: bool) -> Row {
    let state = if call.pass { tr(en, "▷ 통과", "▷ Pass") } else { tr(en, "● 정차", "● Stop") };
    let next_label = if next { tr(en, "다음 · ", "Next · ") } else { "" };
    let name = format!("{next_label}{state}   {}", name(route, call.stop, en));
    let mut lines = Vec::with_capacity(4);
    let departure = planned(call.dep, call.estimated, en);
    let actual = tr(en, "실제", "Actual");
    if call.pass {
        lines.push(format!("{} {departure}", tr(en, "통과 계획", "Passing time")));
        if past || call.actual_dep.is_some() {
            let note = if call.actual_dep.is_some() { tr(en, " · 주행 기록 보간", " · Between recorded samples") } else { "" };
            lines.push(format!("{actual} {}{note}", observed(call.actual_dep, call.dep, en)));
        }
    } else {
        let arr = planned(call.arr, false, en);
        let dwell = match (call.arr, call.dep) {
            (Some(a), Some(d)) if a <= d => format!("{:.0}{}", d - a, tr(en, "초", "s")),
            _ => "—".into(),
        };
        lines.push(format!("{} {arr}   {} {departure}   {} {dwell}",
            tr(en, "도착", "Arr"), tr(en, "출발", "Dep"), tr(en, "정차", "Dwell")));
        if past || call.actual_arr.is_some() || call.actual_dep.is_some() {
            let mut values = Vec::new();
            if call.arr.is_some() || call.actual_arr.is_some() {
                values.push(format!("{} {}", tr(en, "도착", "Arr"), observed(call.actual_arr, call.arr, en)));
            }
            if call.dep.is_some() || call.actual_dep.is_some() {
                let departure = if !past && call.actual_dep.is_none() { tr(en, "예정", "Due").into() }
                    else { observed(call.actual_dep, call.dep, en) };
                values.push(format!("{} {departure}", tr(en, "출발", "Dep")));
            }
            if !values.is_empty() { lines.push(format!("{actual} {}", values.join("   "))); }
        }
        lines.push(format!("{} {}   {} {}",
            tr(en, "승강장", "Platform"), call.platform.as_deref().unwrap_or("—"),
            tr(en, "문", "Doors"), translated(call.door.as_deref(), en)));
    }
    let limit = call.limit.map_or_else(|| "—".into(), |s| format!("{s:.0} km/h"));
    lines.push(format!("{} {}   {} {limit}",
        tr(en, "선로", "Track"), translated(call.track.as_deref(), en), tr(en, "제한", "Limit")));
    if let Some(other) = &call.other {
        lines.push(format!("{} {other}", tr(en, "대피 · 먼저 가는 열차", "Gives way to")));
    }
    Row { name, lines, next, pass: call.pass }
}

/// Aggregate only calls made on the selected branch and in this direction.
/// A train not visiting the station is never classified as a pass.
fn comparison(data: &Snapshot, catalog: &Catalog, branch: usize, dir: i8, en: bool) -> Vec<Row> {
    let route = &catalog.routes[branch];
    let mut kinds = BTreeMap::new();
    for t in data.trains.iter().filter(|t| t.dir == dir && !t.calls.is_empty()) {
        let other = &catalog.routes[t.route];
        // K9X starts one stop later but has exactly the same track.
        let shift = match (other.code.as_str(), route.code.as_str()) {
            ("K9X", "K9") => 1,
            ("K9", "K9X") => -1,
            _ if t.route == branch => 0,
            _ => continue,
        };
        let visits = kinds.entry(kind(t, en)).or_insert_with(|| vec![0u8; route.stops.len()]);
        for call in &t.calls {
            if let Some(stat) = call.stop.checked_add_signed(shift).and_then(|i| visits.get_mut(i)) {
                *stat |= if call.pass { 2 } else { 1 };
            }
        }
    }
    if kinds.is_empty() { return Vec::new(); }
    let mut rows = Vec::new();
    let n = route.stops.len().saturating_sub(usize::from(route.circular()));
    for j in 0..n {
        let i = if dir < 0 { n - j - 1 } else { j };
        let lines = kinds.iter().map(|(kind, calls)| {
            let mut mask = calls[i];
            if i == 0 && route.circular() { mask |= calls.last().copied().unwrap_or(0); }
            let action = match mask {
                1 => tr(en, "● 정차", "● Stop"),
                2 => tr(en, "▷ 통과", "▷ Pass"),
                3 => tr(en, "◐ 일부 정차", "◐ Some stop"),
                _ => "—",
            };
            format!("{kind}  {action}")
        }).collect();
        rows.push(Row { name: name(route, i, en).into(), lines, next: false, pass: false });
    }
    rows
}

impl Prepared {
    fn new(board: &Board, catalog: &Catalog) -> Self {
        let en = board.en;
        let t = &board.data.trains[board.selected];
        let day = if board.data.holiday { tr(en, "휴일", "Holiday") } else { tr(en, "평일", "Weekday") };
        let heading = if board.compare {
            let r = &catalog.routes[board.branch];
            let last = if t.dir < 0 { 0 } else { r.stops.len().saturating_sub(1) };
            let to = if r.circular() {
                if t.dir < 0 { tr(en, "외선순환", "Outer loop") } else { tr(en, "내선순환", "Inner loop") }
            } else { name(r, last, en) };
            format!("{day} · {} → {to}", tr(en, "종별 비교", "Stopping patterns"))
        } else { format!("{day} · {}", title(t, catalog, en)) };
        let rows = if board.compare {
            comparison(&board.data, catalog, board.branch, t.dir, en)
        } else {
            let visible = |s: &Call| !board.stops || !s.pass;
            let next = t.next.and_then(|i| (i..t.calls.len()).find(|&j| visible(&t.calls[j])));
            t.calls.iter().enumerate().filter(|(_, c)| visible(c)).map(|(i, c)| {
                let past = t.next.map_or_else(|| c.dep.or(c.arr).is_some_and(|x| x < board.data.now), |at| i < at);
                visit(&catalog.routes[t.route], c, next == Some(i), past, en)
            }).collect()
        };
        Self { heading, rows }
    }
}

impl Board {
    pub(super) fn plan(&mut self, ui: &mut Ui<Act>, catalog: &Catalog, h: f32, scroll: f32) -> Option<(usize, usize)> {
        if self.prepared.is_none() { self.prepared = Some(Prepared::new(self, catalog)); }
        let table = self.prepared.as_ref().unwrap();
        ui.add(COLUMN.pad(sides(5., 12.)).fixed(), |ui| {
            words(ui, &table.heading, TEXT.weight(650.).color(GOLD));
            if self.data.partial_history && self.selected == self.data.player && !self.compare {
                words(ui, tr(self.en, "주행 기록은 일부 구간만 있습니다", "Only part of this trip was recorded"), TEXT.color(MUTED).size(12.));
            }
        });
        // Let a long destination wrap before allocating the rest to the table.
        let list = scrolling(ui, C::Rows, h, scroll);
        if table.rows.is_empty() {
            let empty = if self.data.timetable_missing { tr(self.en, "시각표를 읽을 수 없습니다", "Could not read the timetable") }
                else if self.compare { tr(self.en, "이 갈래에 비교할 운행 계획이 없습니다", "No stopping patterns on this branch") }
                else { tr(self.en, "이 열차는 운행 계획이 없습니다", "No schedule for this train") };
            ui.add(COLUMN.pad(all(16.)).gaps(8.).fixed(), |ui| {
                words(ui, empty, TEXT.color(MUTED));
                if !self.compare {
                    let train = &self.data.trains[self.selected];
                    words(ui, &self.reading(train, catalog), TEXT.color(MUTED));
                }
            });
        }
        let mut center = None;
        for (i, row) in table.rows.iter().enumerate() {
            let fill = if row.next { css("#274536") } else if i % 2 == 0 { css("#1d3042") } else { PANEL };
            let id = ui.add(COLUMN.pad(sides(9., 13.)).gaps(2.).fill(fill).fixed(), |ui| {
                let ink = if row.next { HI } else if row.pass { css("#ffba87") } else { PAPER };
                words(ui, &row.name, TEXT.weight(700.).size(15.).color(ink));
                for (j, line) in row.lines.iter().enumerate() {
                    words(ui, line, TEXT.color(if j == 0 { PAPER } else { MUTED }));
                }
            });
            if row.next && self.center_next { center = Some((list, id)); }
        }
        self.center_next = false;
        ui.tree.leave(list);
        center
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pass_reports_actual_time_and_difference_not_dwell() {
        let call = Call { pass: true, dep: Some(86405.), actual_dep: Some(86411.), estimated: true,
            limit: Some(90.), track: Some("본선".into()), ..Default::default() };
        let row = visit(&Route::default(), &call, false, true, false);
        assert!(row.lines[0].contains("00:00:05 +1 추정"));
        assert!(row.lines[1].contains("+6초"));
        assert!(row.lines[1].contains("주행 기록 보간"));
        assert!(visit(&Route::default(), &call, false, true, true).lines[1].contains("Between recorded samples"));
        assert!(row.lines[2].contains("90 km/h"));
        assert!(!row.lines.join(" ").contains("정차"));
    }

    #[test]
    fn same_kind_can_have_several_patterns() {
        let r = Route { code: "K1".into(), stops: vec![Default::default()], ..Default::default() };
        let train = |pass| Train { kind: "급행".into(), dir: 1, calls: vec![Call { pass, ..Default::default() }], ..Default::default() };
        let data = Snapshot { trains: vec![train(true), train(false)], ..Default::default() };
        let rows = comparison(&data, &Catalog::new(vec![r]), 0, 1, false);
        assert!(rows[0].lines[0].contains("일부 정차"));
    }
}
