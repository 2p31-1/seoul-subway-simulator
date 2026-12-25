//! Where the trip goes: the card in the top left corner and what hangs
//! below it.
use super::*;
use crate::touch::reading::{Reading, Times};

impl Desk<'_, '_> {
    /// The sign of the line.
    pub(super) fn badge(&mut self, size: f32, pill: bool) {
        let t = Type { family: Family::Latin, ..Type::new(size * 0.5, 810., WHITE).line(1.).spacing(size * 0.5 * -0.035) };
        let border = self.ui.line(size * 0.145);
        let mut s = MIDDLE.height(size).round(size).fill(self.route).line(border, self.route);
        s.size[0] = if pill { Auto } else { Px(size) };
        s.min[0] = Px(size);
        let label = &self.j.line.short;
        self.ui.add(s, |ui| {
            ui.text(BLOCK.text(t).nowrap(), label);
        });
    }

    pub(super) fn trip_card(&mut self, read: &Reading) {
        let w = self.w;
        let (compact, upright) = (w.compact(), w.upright());
        let guided = self.guided();
        let most = match () {
            () if upright => Px((0.65 * (w.width - 2. * w.pad())).min(w.width - 2. * w.pad() - 114.)),
            () if compact => Pc(0.48),
            () => Pc(0.45),
        };
        let mut context = Style { position: Position::Relative, max: [most, Auto], min: [Px(0.), Auto], ..COLUMN.gaps(if compact { 4. } else { 6. }) };
        let wide = if w.narrow() { 286. } else { 336. };
        context.size[0] = match () {
            () if guided => Px(w.pick([336., 286., wide, 260., 240.])),
            () if upright => Px(240.),
            () => Length::MaxContent,
        };
        let context = self.ui.tree.enter(context);

        let least = w.pick([290., 260., 235., 0., 205.]);
        let card = Style {
            align: Align::Auto,
            column: true,
            min: [Px(least), Auto],
            max: [Pc(1.), Auto],
            overflow: Overflow::Hidden,
            position: Position::Relative,
            ..PANEL.pad(w.pick([[14., 18., 18., 18.], [14., 18., 18., 18.], [9., 13., 12., 13.], [10., 9., 12., 9.], [7., 13., 12., 13.]])).full_width()
        };
        let route = self.route;
        let t = Type::new(if compact { 12. } else { 14. }, 400., PAPER);
        let small = if compact { 10. } else { 12. };
        let gap = if compact { 6. } else { 9. };
        // The card is open while it is filled, so it counts as held by hand.
        let held = self.card_style(card);
        let at = self.ui.tree.enter(held);
        self.ui.tree.nodes[at].action = Some(Act::Line);
        let title = self.ui.tree.enter(ROW.gaps(gap));
        self.badge(w.pick([26., 26., 23., 23., 20.]), true);
        self.ui.text(BLOCK.text(t.weight(650.)).nowrap(), &self.j.line.name);
        let cut = Style { overflow: Overflow::Hidden, ellipsis: true, ..BLOCK };
        self.ui.text(cut.text(t.size(if compact { 11. } else { 12.5 }).color(css("#c9d4e0"))).nowrap(), &read.destination);
        self.ui.icon_in(Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..BLOCK }, icons::CHEVRON_DOWN, 16., css("#96a5b6"));
        self.ui.tree.leave(title);

        let target = &self.j.stations[self.t.target];
        let current = &self.j.stations[self.t.current];
        let shown = if self.t.stopped() && !guided { current } else { target };
        self.ui.add(ROW.gaps(gap).margin(w.pick([9., 9., 6., 6., 2.]), 0., 0., 0.), |ui| {
            let when = if guided { css("#b9cfdf") } else { route };
            ui.text(BLOCK.text(Type::new(small, 720., when)).nowrap(), read.when);
            let size = w.pick([21., 21., 16., (0.037 * w.width).clamp(12., 15.), 16.]);
            let name = BLOCK.text(Type::new(size, 730., PAPER).spacing(if upright { 0. } else { 0.03 * size }));
            // A long name breaks rather than hide the distance.
            let name = if compact && guided { Style { wrap: Wrap::Anywhere, ..name } } else { name.nowrap().fixed() };
            ui.text(name, &read.next);
            if !(upright || compact && guided) {
                ui.text(BLOCK.text(Type::new(small, 600., css("#a6b2c5"))).nowrap(), &shown.code);
            }
            let far = if guided { Type::new(12.5, 650., css("#ecf5ff")) } else { Type::new(12.5, 500., css("#c5cdd9")) };
            let far = if compact { far.size(10.) } else { far };
            let cut = if compact && guided { BLOCK } else { cut };
            ui.text(Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..cut.text(far.tabular()).nowrap() }, &read.meters);
        });
        if guided {
            let t = Type::new(match () {
                () if compact => 11.,
                () if w.narrow() => 12.,
                () => 13.,
            }, 400., css("#c6d6e7")).line(1.35).tabular();
            self.ui.add(COLUMN, |ui| limits(ui, t, read, compact, upright));
        }
        if let Some(times) = &read.times {
            let t = Type::new(if compact { 11. } else if w.narrow() { 12. } else { 13. }, 400., css("#c6d6e7")).line(1.35).tabular();
            self.ui.add(COLUMN, |ui| timetable(ui, t, times, compact));
        }
        let bar = BLOCK.height(4.).fill(css("#ffffff19")).absolute_at([Auto, Px(0.), Px(0.), Px(0.)]);
        self.ui.add(bar, |ui| {
            let glow = Shadow::drop(0., 11., route);
            let done = Style { size: [Pc(read.progress as f32), Pc(1.)], background: route, shadow: [glow, Shadow::NONE], ..BLOCK };
            ui.add(done, |_| ());
        });
        self.ui.tree.leave(at);
        self.identity();
        self.below_card(guided || read.times.is_some());
        self.ui.tree.leave(context);
    }
    fn card_style(&mut self, style: Style) -> Style {
        let held = self.ui.hands.held == Some(Act::Line) && self.ui.hands.over == Some(Act::Line);
        Style { scale: if held { 0.97 } else { 1. }, ..style }
    }
    fn identity(&mut self) {
        let shadow = Shadow::drop(1., 3., css("#050b13aa"));
        let compact = self.w.compact();
        let size = self.w.pick([10., 10., 9., 8.5, 9.]);
        let t = Type { shadow, ..Type::new(size, 400., css("#dce7f3")).spacing(0.025 * size).line(1.2) };
        let strip = Style { align_self: Align::Start, ..ROW.gaps(if compact { 6. } else { 9. }).pad(sides(4., if compact { 6. } else { 8. })).fill(css("#08111c91")).round(6.).margin(0., 0., 0., 2.) };
        let (line, fps) = (&self.j.line, &self.s.fps);
        self.ui.add(strip, |ui| {
            ui.add(ROW.gaps(4.), |ui| {
                ui.text(BLOCK.square(if compact { 12. } else { 14. }).fixed().text(t.weight(600.)).nowrap(), &line.short);
                ui.text(BLOCK.text(t.weight(600.)).nowrap(), &line.operator);
            });
            ui.text(BLOCK.text(t.weight(530.)).nowrap(), "비공식 시뮬레이터");
            if let Some(fps) = fps {
                let t = Type { size: 11., weight: 700., color: css("#86ebc7"), line: LineHeight::Number(1.), ..t.tabular() };
                ui.text(Style { min: [Px(46.2), Auto], text_align: Align::End, ..BLOCK.text(t).nowrap() }, fps);
            }
        });
    }
    /// The last score in narrow windows, and the branches of the station.
    fn below_card(&mut self, guided: bool) {
        let pad = self.w.pad();
        // The offsets count from the corner of the card.
        let hang = |gap: f32, else_at: f32| if guided { (Pc(1.), gap) } else { (Px(else_at - pad), 0.) };
        if self.s.score && self.beside_card() {
            let (top, gap) = hang(4., 128.);
            let style = PANEL.margin(gap, 0., 0., 0.).absolute_at([top, Auto, Auto, Px(0.)]);
            self.score(Style { size: [Length::MaxContent, Auto], ..style }, true);
        }
        if self.s.branches.is_empty() {
            return;
        }
        let w = self.w;
        let (flat, small) = (w.flat(), w.width <= 680.);
        // Beside each other where the height is scarce.
        let row = flat && (guided || self.t.changeover.is_some());
        let (top, gap) = hang(w.pick([6., 6., 6., 5., 4.]), match () {
            () if row => 105.,
            () if small => 125.,
            () => 164.,
        });
        let left = if guided || row { 0. } else { (if small { 9. } else { 24. }) - pad };
        let most = if row { Px(w.width - if guided { 205. } else { 185. }) } else { Auto };
        let list = Style { align: Align::Start, column: !row, flex_wrap: row, max: [most, Auto], size: [Length::MaxContent, Auto], ..COLUMN.gaps(6.).margin(gap, 0., 0., 0.) };
        let at = self.ui.tree.enter(list.absolute_at([top, Auto, Auto, Px(left)]));
        self.branches();
        self.ui.tree.leave(at);
    }
    /// Other routes which start here.
    pub(super) fn branches(&mut self) {
        let small = self.w.width <= 680.;
        for (i, label) in self.s.branches.iter().enumerate() {
            let act = Act::Branch(i as u8);
            let edge = self.ui.fade(act, css("#b6d6ff55"), css("#ffb73a"));
            let ink = self.ui.fade(act, css("#e2f4ff"), css("#ffcd7f"));
            let style = MIDDLE.pad(if small { all(6.) } else { sides(9., 14.) }).line(1., edge).round(10.).fill(css("#131f30ed"));
            self.ui.control(act, true, style, |ui| {
                ui.text(BLOCK.text(Type::new(if small { 11. } else { 13. }, 600., ink).line(1.3)).nowrap(), label);
            });
        }
    }
}

/// The station to pass and the next speed limit.
/// When the train has to be where, and how late it is.
fn timetable(ui: &mut Ui<Act>, t: Type, times: &Times, compact: bool) {
    let (gap, above) = if compact { (5., 3.) } else { (8., 6.) };
    let row = Style { align: Align::Baseline, flex_wrap: true, gap: [gap, 1.], ..BLOCK.margin(above, 0., 0., 0.) };
    let bold = t.weight(680.).color(WHITE);
    let write = |ui: &mut Ui<Act>, list: &[(&str, String)]| {
        for (name, value) in list {
            ui.add(ROW.gaps(4.).fixed(), |ui| {
                if !name.is_empty() {
                    ui.text(BLOCK.text(t).nowrap(), name);
                }
                ui.text(BLOCK.text(if *value == "추정" { t } else { bold }).nowrap(), value);
            });
        }
    };
    if !times.first.is_empty() || times.late.is_some() {
        ui.add(row, |ui| {
            write(ui, &times.first);
            if let Some((words, how)) = &times.late {
                let last = Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..BLOCK };
                ui.text(last.text(bold.color(how.color())).nowrap(), words);
            }
        });
    }
    if !times.second.is_empty() {
        ui.add(row, |ui| write(ui, &times.second));
    }
}
fn limits(ui: &mut Ui<Act>, t: Type, read: &Reading, compact: bool, upright: bool) {
    let (gap, above) = if compact { (5., 4.) } else { (8., 7.) };
    let row = Style { align: Align::Baseline, flex_wrap: upright, gap: [gap, if upright { 2. } else { gap }], ..BLOCK.margin(above, 0., 0., 0.) };
    let last = Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..BLOCK };
    let bold = t.weight(680.).color(WHITE);
    if let Some(p) = &read.pass {
        ui.add(row, |ui| {
            ui.text(BLOCK.text(t).nowrap(), "통과");
            ui.text(Style { wrap: Wrap::Anywhere, ..BLOCK.text(bold) }, &p.name);
            ui.text(BLOCK.text(t).nowrap(), &p.distance);
            ui.text(last.text(t.color(css("#85e5d3"))).nowrap(), &p.time);
        });
    }
    if let Some(l) = &read.limit_ahead {
        ui.add(row, |ui| {
            let caution = !l.notice.is_empty();
            let warm = css("#ffc371");
            ui.text(BLOCK.text(t).nowrap(), &l.kind);
            ui.text(BLOCK.text(if caution { bold.color(warm) } else { bold }).nowrap(), &l.limit);
            if caution {
                ui.text(BLOCK.text(t.size(t.size * 0.93).weight(700.).color(warm)).nowrap(), l.notice);
            }
            if !l.distance.is_empty() {
                ui.text(last.text(t).nowrap(), &l.distance);
            }
        });
    }
}
