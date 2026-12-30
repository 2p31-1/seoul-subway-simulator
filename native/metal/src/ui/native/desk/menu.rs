//! Boards over the instruments: pause, arrival, accident and the stops.
use super::*;
use crate::{
    canvas::svg,
    core::{
        Picture, Shape, Span, Stroke,
        widget::{AMBER, GLASS, STROKE},
    },
    report::{self, Kind},
    touch::{
        guide::round,
        reading::fixed,
        trip::{Cause, Station},
    },
};
use std::rc::Rc;

const TEXT: Type = Type::new(14., 400., PAPER);

impl Desk<'_, '_> {
    /// Returns the list which scrolls and the row of the current station.
    pub(super) fn layer(&mut self, layer: Layer, scroll: f32, insets: [f32; 4]) -> Option<(usize, usize)> {
        let shade = Style { justify: Align::Center, align: Align::Center, blur: 7., background: css("#03081280"), z: 4, ..COVER };
        // The report leaves the scene behind it in sight and within reach.
        let scene = layer == Layer::Incident;
        let low = scene && self.w.width <= 620. && self.w.height > 440.;
        let shade = match () {
            () if low => {
                let edge = [0., 0., insets[2].max(12.), 0.];
                Style { justify: Align::Center, align: Align::End, z: 4, wash: Wash::Low(0.4, css("#030812a8")), ..COVER.pad(edge) }
            }
            () if scene => {
                let edge = [0., insets[1].max(0.03 * self.w.width), 0., 0.];
                Style { justify: Align::End, align: Align::Center, z: 4, wash: Wash::Right(0.45, css("#030812a8")), ..COVER.pad(edge) }
            }
            () => shade,
        };
        let at = self.ui.tree.enter(shade);
        self.ui.tree.nodes[at].action = (!scene).then_some(Act::Shade);
        let width = (self.w.width - 32.).min(390.);
        let tall = if layer == Layer::Stops { (self.w.height * 0.72).min(720.) } else { self.w.height * 0.9 };
        // Reports fit on a phone held sideways.
        let flat = layer == Layer::Incident && self.w.height <= 440.;
        // On a phone held sideways keep the map guide and its controls in
        // view together. The arrival card keeps its existing breakpoint.
        let wide = self.pairs() && self.w.width >= 540.
            && (layer == Layer::Pause || layer == Layer::Finish && self.w.height <= 360.);
        let width = if wide { (self.w.width - 32.).min(560.) } else if flat { (self.w.width - 32.).min(430.) } else { width };
        let tall = if flat || wide { 0.96 * self.w.height } else if low { 0.72 * self.w.height } else { tall };
        let board = Style {
            max: [Auto, Px(if layer == Layer::Stops && self.w.height <= 620. { self.w.height * 0.96 } else { tall })],
            align: Align::Auto,
            column: true,
            overflow: Overflow::Scroll,
            background: css("#151c26f7"),
            ..GLASS.width(width).pad(all(if layer == Layer::Stops && self.w.height <= 620. { 14. } else { 22. }))
        };
        let board = if layer != Layer::Stops && self.pairs() { board.pad(sides(14., 22.)) } else { board };
        let board = if flat { board.pad(sides(14., 18.)) } else if low { board.pad(sides(14., 16.)) } else { board };
        let inner = self.ui.tree.enter(board);
        self.ui.tree.nodes[inner].action = Some(Act::Board);
        self.ui.tree.nodes[inner].scroll = scroll;
        let list = match layer {
            Layer::Stops => Some(self.stops()),
            Layer::Incident => {
                self.incident(flat, low);
                None
            }
            _ => {
                self.paused(layer == Layer::Finish, wide);
                None
            }
        };
        let notice = Type::new(10.5, 530., css("#9aabba")).spacing(0.2625).line(1.2);
        let gap = if matches!(layer, Layer::Pause | Layer::Finish) { 7. } else if flat { 8. } else { 14. };
        self.ui.text(Style { text_align: Align::Center, ..BLOCK.text(notice).margin(gap, 0., 0., 0.).fixed() }, "비공식 시뮬레이터");
        self.ui.tree.leave(inner);
        self.ui.tree.leave(at);
        list
    }

    /// The choices of the pause go two to a row on a phone held sideways, so
    /// that all of them are in sight.
    fn pairs(&self) -> bool {
        self.w.height <= 440. && self.t.fault.is_none()
    }
    fn choice(&mut self, act: Act, gap: f32, icon: Icon, size: f32, name: &str) {
        let amber = matches!(act, Act::Resume | Act::Turn | Act::Rewind);
        let h = self.ui.over(act);
        let style = Style { min: [Auto, Px(42.)], ..MIDDLE.height(46.).gaps(8.).pad(sides(0., 13.)).round(10.).margin(gap, 0., 0., 0.) };
        let pair = self.pairs() || matches!(act, Act::Resume | Act::TrainMap) && self.w.height <= 720.;
        let style = if pair { Style { grow: 1., basis: Px(0.), ..style.pad(sides(0., 6.)) } } else { style };
        let style = if amber {
            let rim = Shadow { inset: true, y: 1., color: css("#ffde9b3b"), ..Shadow::NONE };
            let glow = Shadow::drop(0., 18., css("#ffaa2729").alpha(h));
            Style { shadow: [rim, glow], ..style.line(1., css("#ffd78f26")).fill(AMBER.mix(css("#ffbf4e"), h)) }
        } else {
            style.line(1., css("#a5b8d038")).fill(css("#29313f").mix(css("#374457"), h))
        };
        let flat = self.t.fault.is_some() && self.w.height <= 440.;
        let letters = if flat || self.w.height <= 662. && self.w.width >= 740. { 13. } else { 14. };
        let ink = css(if amber { "#17150d" } else { "#f6f8fc" });
        self.ui.control(act, true, style, |ui| {
            ui.icon(icon, size, ink);
            ui.text(BLOCK.text(Type::new(letters, 680., ink).spacing(0.015 * letters).line(1.2)).nowrap(), name);
        });
    }

    fn paused(&mut self, end: bool, wide: bool) {
        let (j, t) = (self.j, self.t);
        let last = &j.stations[j.last()].name;
        let tight = self.pairs();
        let head = wide.then(|| self.ui.tree.enter(ROW.gaps(16.).fixed()));
        let title = self.ui.tree.enter(if wide { ROW.gaps(12.).flexible(1.) } else { ROW.gaps(14.).fixed() });
        self.badge(43., false);
        self.ui.add(if wide { COLUMN.flexible(1.) } else { COLUMN }, |ui| {
            // A long name in the lowest and the narrowest windows.
            let long = end && last.chars().count() > 6 && (wide || self.w.width < 360.);
            let h2 = Type::new(if long { 16. } else { 20. }, 690., PAPER).spacing(if long { 0. } else { 0.6 });
            let name = if end { format!("{last} 도착") } else { "일시 정지".into() };
            ui.text(Style { wrap: Wrap::WordsAnywhere, ..BLOCK.text(h2).margin(0., 0., 4., 0.) }, &name);
            let to = j.round.as_ref().unwrap_or(last);
            // The name above already tells the terminus.
            let line = if long && j.round.is_none() { format!("{} · {} 출발", j.line.name, j.origin) } else { format!("{} · {} → {to}", j.line.name, j.origin) };
            ui.rich(Style { wrap: Wrap::WordsAnywhere, ..BLOCK.text(TEXT) }, &[Span(&line, TEXT.size(12.).color(css("#aebaca")))]);
        });
        self.ui.tree.leave(title);

        let manual: Vec<f64> = t.results.iter().filter(|r| !r.automatic).map(|r| r.score).collect();
        let seconds = t.elapsed.max(0.);
        let mut stats = vec![
            (fixed(t.distance / 1000., 2), " km", "주행 거리"),
            (format!("{}:{:02}", (seconds / 60.).floor(), (seconds % 60.).floor()), "", "경과 시간"),
            if manual.is_empty() {
                (t.results.len().to_string(), " 역", "정차 횟수")
            } else {
                (round(manual.iter().sum::<f64>() / manual.len() as f64).to_string(), " 점", "평균 정차 점수")
            },
        ];
        if let Some(score) = t.radio.as_ref().and_then(|r| r.score) {
            stats.push((round(score).to_string(), " 점", "무전"));
        }
        // All four stay on one line on the narrowest phones, and leave room for
        // the name beside them on the lowest.
        let close = stats.len() > 3 && (self.w.width < 360. || wide);
        if close && !manual.is_empty() {
            stats[2].2 = "정차 점수";
        }
        let band = Style { border: [1., 0., 1., 0.], border_color: STROKE, ..ROW.spread().gaps(if close { 4. } else { 8. }).pad(sides(if tight { 10. } else { 18. }, 1.)).margin(if tight { 12. } else { 20. }, 0., if tight { 4. } else { 10. }, 0.).fixed() };
        let band = if wide { ROW.gaps(if close { 12. } else { 16. }).fixed() } else { band };
        self.ui.add(band, |ui| {
            for (value, unit, name) in &stats {
                ui.add(COLUMN, |ui| {
                    let small = Type::new(11., 400., css("#c0cddd")).tabular();
                    let strong = Type::new(if close { 16. } else { 18. }, 700., WHITE).tabular();
                    ui.rich(BLOCK.text(small).nowrap(), &[Span(value, strong), Span(unit, small)]);
                    ui.text(BLOCK.text(small.color(css("#97a8bb"))).margin(3., 0., 0., 0.).nowrap(), name);
                });
            }
        });
        if let Some(head) = head {
            self.ui.tree.leave(head);
        }
        if end && !self.s.branches.is_empty() {
            // Above the buttons, below the figures.
            let row = self.ui.tree.enter(Style { flex_wrap: true, ..BLOCK.gaps(6.).margin(10., 0., 0., 0.).fixed() });
            self.branches();
            self.ui.tree.leave(row);
        }
        let row = ROW.gaps(8.).fixed();
        let first = self.pairs().then(|| self.ui.tree.enter(row));
        if end {
            self.choice(Act::Turn, 10., icons::ARROW_UP_DOWN, 18., "반대 방향으로 출발");
        } else {
            let compact = (!tight && self.w.height <= 720.).then(|| self.ui.tree.enter(row));
            self.choice(Act::Resume, 10., icons::PLAY, 18., "계속 운행");
            self.choice(Act::TrainMap, 10., icons::LOCATE_FIXED, 17., "열차 위치");
            if let Some(compact) = compact { self.ui.tree.leave(compact); }
        }
        if self.s.moves {
            let label = if !end && tight { "역 이동" } else { "다른 역으로 이동" };
            self.choice(Act::Stations, 10., icons::MAP_PIN, 17., label);
        }
        let second = first.map(|first| {
            self.ui.tree.leave(first);
            if wide && !end {
                let note = Type::new(13., 500., css("#c8d7e6")).line(1.25);
                let style = Style { text_align: Align::Center, ..BLOCK.text(note).margin(6., 0., 0., 0.).fixed() };
                self.ui.rich(style, &[
                    Span("열차 위치", note.weight(700.).color(css("#ffce84"))),
                    Span("를 누르면 정차·통과 계획표와 다이어그램을 볼 수 있습니다.", note),
                ]);
            }
            self.ui.tree.enter(row)
        });
        self.choice(Act::Restart, 10., icons::ROTATE_CCW, 17., "다시 시작");
        self.choice(Act::Exit, 10., icons::MAP_ICON, 17., "노선도로 돌아가기");
        if let Some(second) = second {
            self.ui.tree.leave(second);
        }
        if tight {
            self.public(8.);
        }
        let mut tools = self.ui.tree.enter(ROW.centered().gaps(8.).margin(if tight { 5. } else { 17. }, 0., 0., 0.).fixed());
        let sound = if self.s.muted { icons::VOLUME_OFF } else { icons::VOLUME_2 };
        for (act, icon) in [(Act::Help, icons::CIRCLE_HELP), (Act::Settings, icons::SETTINGS), (Act::Sound, sound), (Act::Full, icons::FULLSCREEN)] {
            // An app of the phone always fills its window; so does the web page there.
            if act == Act::Full && cfg!(target_os = "ios") {
                continue;
            }
            self.button(act, MIDDLE.square(36.).fixed(), icon, 19., true, css("#c2cbd7"));
        }
        if !tight {
            self.ui.tree.leave(tools);
            self.public(11.);
            tools = self.ui.tree.enter(ROW.gaps(8.).margin(5., 0., 0., 0.).fixed());
        }
        for kind in Kind::ALL {
            let act = Act::Tell(kind);
            let back = css("#29313f").mix(css("#374457"), self.ui.over(act));
            let style = Style { grow: 1., basis: Px(0.), ..MIDDLE.height(36.).gaps(6.).pad(sides(0., 4.)).round(10.).line(1., css("#a5b8d038")).fill(back) };
            self.ui.control(act, true, style, |ui| {
                let ink = css("#c2cbd7");
                if !tight {
                    ui.icon(icons::EXTERNAL_LINK, 14., ink);
                }
                ui.text(BLOCK.text(Type::new(13., 600., ink).line(1.2)).nowrap(), kind.title());
            });
        }
        self.ui.tree.leave(tools);
    }
    /// Above the buttons which lead to GitHub, so that it is read first.
    fn public(&mut self, gap: f32) {
        let small = Type::new(11., 400., css("#97a8bb")).line(1.2);
        let text = Kind::ALL.map(Kind::title).join(", ") + ": " + report::public();
        self.ui.text(Style { text_align: Align::Center, ..BLOCK.text(small).margin(gap, 0., 0., 0.).fixed() }, &text);
    }

    fn incident(&mut self, flat: bool, low: bool) {
        let Some(fault) = self.t.fault else { return };
        let j = self.j;
        let red = css("#ffad95");
        self.ui.add(ROW.gaps(10.).fixed(), |ui| {
            ui.icon(icons::CIRCLE_ALERT, 29., red);
            ui.text(BLOCK.text(Type::new(20., 690., red).spacing(0.)), "탈선으로 운행 종료");
        });
        // Stations which an express passes count as well.
        let next = j.stations.iter().position(|s| s.d >= fault.position).map_or(j.stations.len() - 1, |i| i.max(1));
        let place = format!("{} · {} → {}", j.line.name, j.stations[next - 1].name, j.stations[next].name);
        let row = self.ui.tree.enter(ROW.gaps(8.).margin(if flat { 8. } else { 13. }, 0., 0., 0.).fixed());
        self.badge(25., true);
        self.ui.text(Style { wrap: Wrap::WordsAnywhere, ..BLOCK.text(TEXT.line(1.5)) }, &place);
        self.ui.tree.leave(row);
        let cause = match fault.cause {
            Cause::Overspeed => "제한속도 초과",
            Cause::Buffer => "차막이 충돌",
            Cause::Collision => "열차 충돌",
        };
        let facts = [("사고 원인", cause.into()), ("사고 당시 속도", fixed(fault.speed, 1) + " km/h"), ("제한속도", format!("{} km/h", fault.limit))];
        let table = Style { border: [1., 0., 1., 0.], border_color: STROKE, ..COLUMN.fixed() };
        let table = if flat { table.gaps(6.).pad(sides(10., 0.)).margin(9., 0., 0., 0.) } else { table.gaps(10.).pad(sides(15., 0.)).margin(16., 0., 0., 0.) };
        let table = if low { table.gaps(5.).pad(sides(9., 0.)).margin(10., 0., 0., 0.) } else { table };
        // The three facts side by side in the lowest windows.
        let beside = self.w.height <= 360.;
        let table = if beside { Style { column: false, ..table.spread() } } else { table };
        self.ui.add(table, |ui| {
            for (name, value) in &facts {
                let row = if beside { COLUMN } else { Style { align: Align::Baseline, ..BLOCK.spread().gaps(8.) } };
                ui.add(row, |ui| {
                    ui.say(TEXT.size(if beside { 12. } else { 14. }).color(css("#b6c4d5")), name);
                    ui.say(TEXT.weight(680.).tabular(), value);
                });
            }
        });
        // Side by side where the height is scarce.
        let actions = self.ui.tree.enter(Style { column: !flat, ..BLOCK.gaps(if flat { 8. } else { 0. }).fixed() });
        let gap = if low { 7. } else { 10. };
        self.choice(Act::Rewind, gap, icons::ROTATE_CCW, 17., "이전으로 돌아가기");
        self.choice(Act::Restart, gap, icons::PLAY, 17., "다시 시작");
        self.choice(Act::Exit, gap, icons::MAP_ICON, 17., "노선도로 돌아가기");
        if flat {
            for i in self.ui.tree.nodes[actions].children.clone() {
                let style = self.ui.tree.nodes[i].style.flexible(1.).pad(sides(0., 5.));
                self.ui.tree.restyle(i, style);
            }
        }
        self.ui.tree.leave(actions);
    }

    fn stops(&mut self) -> (usize, usize) {
        let (j, t, route) = (self.j, self.t, self.route);
        let head = self.ui.tree.enter(ROW.spread().gaps(8.).fixed());
        self.badge(32., false);
        self.ui.text(BLOCK.text(TEXT.weight(700.)).flexible(1.).margin(0., 0., 0., 5.), &format!("{}　{}", j.line.name, j.bound()));
        self.button(Act::CloseStops, MIDDLE.square(36.), icons::X, 19., true, css("#c2cbd7"));
        self.ui.tree.leave(head);
        let train = format!("{} · {}량 · {}", j.line.model, j.line.cars, j.train.as_deref().unwrap_or("자유 운행"));
        self.ui.text(BLOCK.text(TEXT.size(12.).color(css("#a5b5c6"))).margin(8., 0., 13., 0.).fixed(), &train);
        if self.w.height > 620. && j.levels.len() > 1 {
            self.profile();
        }
        let list = Style { border: [1., 0., 1., 0.], border_color: STROKE, overflow: Overflow::Scroll, ..COLUMN };
        let list = self.ui.solid(Act::Stops, list, |_| ());
        self.ui.tree.reopen(list);
        let mut here = list;
        for (n, &index) in j.calls.iter().enumerate() {
            let s = &j.stations[index];
            let now = index == t.current;
            let style = Style { opacity: if index < t.current { 0.45 } else { 1. }, ..ROW.height(43.).gaps(8.).fixed() };
            let row = self.ui.tree.enter(style);
            let ends = [n == 0, n + 1 == j.calls.len()];
            self.ui.add(Style { position: Position::Relative, align_self: Align::Stretch, ..MIDDLE.width(30.) }, |ui| {
                let half = |end: bool| if end { Pc(0.5) } else { Px(0.) };
                ui.add(BLOCK.width(3.).fill(route).absolute_at([half(ends[0]), Auto, half(ends[1]), Px(13.5)]), |_| ());
                let dot = if now { BLOCK.square(16.).fill(WHITE) } else { BLOCK.square(12.).fill(css("#101823")) };
                let glow = if now { Shadow::drop(0., 10., route) } else { Shadow::NONE };
                ui.add(Style { position: Position::Relative, shadow: [glow, Shadow::NONE], ..dot.round(8.).line(3., route) }, |_| ());
            });
            let ink = if now { AMBER } else { PAPER };
            let gray = css("#a0afbf");
            self.ui.text(BLOCK.width(34.).text(TEXT.size(14. / 1.2).weight(550.).color(gray)), &s.code);
            self.ui.say(TEXT.weight(610.).color(ink), &s.name);
            let note = self.note(s, index);
            self.ui.text(Style { margin: [Px(0.), Px(8.), Px(0.), Auto], ..BLOCK.text(TEXT.size(12.).color(gray)) }, &note);
            self.ui.tree.leave(row);
            if self.s.moves && !(now && t.stopped()) {
                let act = Act::Halt(s.i as u16);
                let back = self.ui.fade(act, Color::CLEAR, css("#ffffff14"));
                let node = &mut self.ui.tree.nodes[row];
                (node.action, node.enabled, node.style.background) = (Some(act), true, back);
            }
            if now {
                here = row;
            }
        }
        self.ui.tree.leave(list);
        let t12 = TEXT.size(12.).color(css("#aebed0"));
        let foot = self.ui.tree.enter(ROW.spread().gaps(8.).pad([15., 0., 0., 0.]).fixed());
        if self.s.moves {
            self.ui.control(Act::Stations, true, MIDDLE.gaps(6.), |ui| {
                let t = t12.weight(660.).color(css("#ffb740"));
                ui.icon(icons::MAP_PIN, 15., t.color);
                ui.say(t, "다른 역으로 이동");
            });
        } else {
            self.ui.say(t12, &format!("{} m 주행", grouped(round(t.distance) as i64)));
        }
        self.ui.control(Act::CloseStops, true, MIDDLE.gaps(8.), |ui| {
            let t = t12.weight(660.).color(css("#ffb740"));
            ui.say(t, "주행으로 돌아가기 ");
            ui.icon(icons::ARROW_RIGHT, 16., t.color);
        });
        self.ui.tree.leave(foot);
        (list, here)
    }
    fn note(&self, s: &Station, index: usize) -> String {
        let (j, t) = (self.j, self.t);
        if let Some(call) = j.service.as_ref().and_then(|v| v.times.get(&s.i)) {
            let other = call.other.as_ref().filter(|o| !o.is_empty()).map_or_else(String::new, |o| format!("대피 {o} · "));
            return other + &reading::clock(if call.depart != 0. { call.depart } else { call.arrive });
        }
        if index == t.current {
            return if t.stopped() { "정차" } else { "출발" }.into();
        }
        if index == t.target {
            return "다음 역".into();
        }
        match s.depth {
            Some(d) if d.abs() < 0.05 => "지상".into(),
            Some(d) => format!("{} {} m", if d > 0. { "지하" } else { "지상" }, fixed(d.abs(), 1)),
            None => fixed((s.d - j.stations[j.calls[0]].d).abs() / 1000., 1) + " km",
        }
    }

    /// Heights of the stops, exaggerated.
    fn profile(&mut self) {
        let (j, t, route) = (self.j, self.t, self.route);
        let (first, last) = (&j.stations[j.calls[0]], &j.stations[j.last()]);
        let total = (last.d - first.d).max(0.01);
        let lo = j.levels.iter().copied().fold(f64::INFINITY, f64::min) - 2.;
        let hi = j.levels.iter().copied().fold(f64::NEG_INFINITY, f64::max) + 2.;
        let x = |d: f64| 4. + 312. * ((d - first.d) / total).clamp(0., 1.);
        let y = |m: f64| 46. - 41. * (m - lo) / (hi - lo);
        let mut trace = String::new();
        for (i, &m) in j.levels.iter().enumerate() {
            let at = 4. + i as f64 / (j.levels.len() - 1) as f64 * 312.;
            trace += &format!("{}{} {}", if i == 0 { 'M' } else { 'L' }, fixed(at, 2), fixed(y(m), 2));
        }
        let shape = |d: String, fill: Option<Color>, stroke: Option<Stroke>| Shape { path: Rc::new(svg::path(&d)), fill, stroke };
        let line = |width| Some(Stroke { color: route, width, dash: Vec::new(), butt: true });
        let circle = |x: f64, y: f64, r: f64| format!("M{} {y}A{r} {r} 0 1 1 {} {y}A{r} {r} 0 1 1 {} {y}Z", x + r, x - r, x + r);
        let mut shapes = vec![shape(trace.clone() + "L316 53H4Z", Some(route.alpha(0.13)), None), shape(trace, None, line(1.8))];
        shapes.extend(j.calls.iter().map(|&i| shape(circle(x(j.stations[i].d), y(j.stations[i].level), 2.3), Some(WHITE), None)));
        shapes.push(shape(circle(x(t.position), y(t.level), 4.25), Some(css("#0d1620")), line(2.5)));

        let grade = t.grade * 1000.;
        let t11 = TEXT.size(11.).color(css("#b3c0cf"));
        let small = TEXT.size(10.).color(css("#97a7ba"));
        self.ui.add(COLUMN.pad([11., 12., 7., 12.]).round(10.).fill(css("#0c131b")).margin(0., 0., 14., 0.).fixed(), |ui| {
            ui.add(ROW.spread(), |ui| {
                ui.say(t11.weight(610.).color(css("#e0e6ed")), "구간 고도");
                ui.say(t11, &format!("추정 구배 {}{}‰", if grade > 0. { "+" } else { "" }, fixed(grade, 1)));
            });
            let drawing = Picture::Drawing { shapes: shapes.into(), size: [320., 53.] };
            ui.picture(Style { aspect: Some(320. / 53.), ..BLOCK.full_width().margin(5., 0., 5., 0.) }, drawing);
            ui.add(ROW.spread(), |ui| {
                ui.say(small, &first.name);
                ui.say(small.size(9.), "추정치 · 높이 강조");
                ui.say(small, &last.name);
            });
        });
    }
}
/// 12345 as "12,345".
fn grouped(n: i64) -> String {
    let digits = n.abs().to_string();
    let mut out = String::from(if n < 0 { "-" } else { "" });
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
