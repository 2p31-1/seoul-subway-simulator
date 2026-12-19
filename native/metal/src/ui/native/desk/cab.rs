//! Speedometer, cameras and the controller along the lower edge.
use super::*;
use crate::{
    canvas::{surface::Path, svg},
    core::{Picture, Shape, Span, Stroke},
    touch::{
        guide::round,
        reading::{Control, Reading},
    },
};
use std::rc::Rc;

const RED: Color = css("#e83d38");
const BUTTON: Color = css("#263241");
const BUTTON_OVER: Color = css("#3b4a5f");

impl Desk<'_, '_> {
    pub(super) fn speedometer(&mut self, read: &Reading) {
        let narrow = self.w.narrow();
        let right = if narrow { 8. } else { 15. };
        let panel = Style {
            min: [Auto, Px(if narrow { 132. } else { 152. })],
            position: Position::Relative,
            align: Align::Start,
            ..PANEL.pad([6., right, 34., 5.]).gaps(5.).fixed()
        };
        let at = self.ui.tree.enter(panel);
        if self.t.changeover.is_some() {
            self.changeover();
        }
        let dial = gauge(self.route, read);
        let size = if narrow { [131., 91.] } else { [158., 110.] };
        let face = BLOCK.width(size[0]).height(size[1]).margin(3., 0., 0., 0.).fixed();
        self.ui.add(Style { position: Position::Relative, ..face }, |ui| {
            ui.picture(COVER, dial);
            let middle = Style { align: Align::Center, justify: Align::End, ..COLUMN.pad([0., 0., 7., 0.]) };
            ui.add(middle.absolute_at([Px(0.); 4]), |ui| {
                let digits = Type { family: Family::Digits, ..Type::new(if narrow { 48. } else { 57. }, 600., PAPER).line(0.88).tabular() };
                ui.text(BLOCK.text(digits).nowrap().fixed(), &read.speed);
                let unit = Type::new(if narrow { 10. } else { 12. }, 400., css("#b4c1cf")).line(1.);
                ui.text(BLOCK.text(unit).nowrap().margin(5., 0., 0., 0.).fixed(), "km/h");
            });
        });
        let (gap, top) = if narrow { (4., 4.) } else { (7., 10.) };
        self.ui.add(Style { align: Align::Center, ..COLUMN.gaps(gap).pad([top, 0., 0., 0.]).width(47.).fixed() }, |ui| {
            let (size, digits) = if narrow { (34., 14.) } else { (39., 16.) };
            let mut sign = MIDDLE.square(size).round(size).line(4., RED).fill(css("#f6f8fa"));
            if read.overspeed {
                sign.shadow[0] = Shadow::drop(0., 14., css("#ff5239c4"));
            }
            ui.add(sign, |ui| {
                ui.text(BLOCK.text(Type::new(digits, 810., css("#191c22")).spacing(digits * -0.045)).nowrap(), &read.limit);
            });
            ui.add(Style { align: Align::Center, ..COLUMN.gaps(3.) }, |ui| {
                let back = match read.control {
                    Control::Brake => css("#d2732e"),
                    Control::Power => css("#138766"),
                    Control::Coast => css("#556171"),
                };
                let (w, h, size) = if narrow { (35., 25., 14.) } else { (40., 28., 16.) };
                let plate = Style { min: [Px(w), Auto], ..MIDDLE.height(h).pad(sides(0., 4.)).round(6.).fill(back) };
                ui.add(plate, |ui| {
                    ui.text(BLOCK.text(Type::new(size, 760., WHITE).line(1.)).nowrap(), &read.notch);
                });
                let word = match read.control {
                    Control::Brake => "제동",
                    Control::Power => "가속",
                    Control::Coast => "타행",
                };
                ui.text(BLOCK.text(Type::new(11., 620., css("#c3cfdb"))).nowrap(), word);
            });
        });
        let foot = Style { border: [1., 0., 0., 0.], border_color: css("#ffffff20"), ..ROW.spread().pad([8., 1., 9., 1.]) };
        self.ui.add(foot.absolute_at([Auto, Px(12.), Px(0.), Px(12.)]), |ui| {
            let t = Type::new(11., 400., css("#bdcad9")).tabular();
            let bold = t.weight(700.).color(css("#f9fafd"));
            ui.rich(BLOCK.text(t).nowrap(), &[Span("목표 ", t), Span(&read.ideal, bold), Span(" km/h", t)]);
            ui.text(BLOCK.text(t).nowrap(), &read.braking);
        });
        self.ui.tree.leave(at);
    }

    /// Switches of the supply and the signalling, above the speedometer.
    fn changeover(&mut self) {
        let Some(c) = &self.t.changeover else { return };
        let narrow = self.w.narrow();
        const HALVES: [Track; 2] = [Track::Fraction(1.); 2];
        let (gap, up) = if narrow { (3., 5.) } else { (5., 8.) };
        // Inside of the frosted dial, where CSS has no scene to blur.
        let panel = Style { columns: &HALVES, align: Align::Auto, radius: 12., blur: 0., ..PANEL.pad(all(if narrow { 4. } else { 5. })).gaps(gap).margin(0., 0., up, 0.) };
        let at = self.ui.tree.enter(panel.absolute_at([Auto, Px(-1.), Pc(1.), Px(-1.)]));
        let t = Type::new(if narrow { 11. } else { 12. }, 600., css("#201807"));
        if !c.notice.is_empty() {
            let blocked = c.traction_blocked && !c.neutral;
            let far = match c.distance {
                _ if blocked => "역행 차단".into(),
                Some(d) if d > 0. => format!("{} m", d.ceil()),
                _ => String::new(),
            };
            let wide = Style { at_column: [Place::Line(1), Place::Line(-1)], ..COLUMN.pad(sides(4., 5.)) };
            let t = t.weight(400.).line(1.45).color(css(if blocked { "#ff967f" } else { "#ffcc71" }));
            self.ui.add(wide, |ui| {
                let small = t.size(11.).color(css("#c5d5e7"));
                ui.add(ROW.spread(), |ui| {
                    ui.text(BLOCK.text(small), &c.location);
                    ui.text(BLOCK.text(small.weight(700.).size(if narrow { 11. } else { 13. }).tabular()), &far);
                });
                ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(t.weight(700.)).margin(2., 0., 0., 0.) }, &c.notice);
            });
        }
        let ride = self.t.mode == Mode::Ride;
        for (act, on, name, value, label) in [
            (Act::SwitchPower, c.can_switch_power, "전원", &c.power, "J"),
            (Act::SwitchSignal, c.can_switch_signal, "신호", &c.signal, "K"),
        ] {
            let (back, ink, strong) = if on {
                (self.ui.fade(act, css("#ffae2d"), css("#ffcd76")), css("#201807"), css("#201807"))
            } else {
                (css("#ffffff0c"), css("#aec0d3"), css("#eff6ff"))
            };
            let style = Style { min: [Auto, Px(if narrow { 32. } else { 35. })], ..MIDDLE.gaps(gap).round(7.).fill(back) };
            self.ui.control(act, on, style, |ui| {
                ui.text(BLOCK.text(t.color(ink)).nowrap(), name);
                ui.text(BLOCK.text(t.color(strong).size(if narrow { 11. } else { 13. }).weight(900.).tabular()).nowrap(), value);
                if !ride {
                    key(ui, small_key(18., 19.).text(KEY.text.size(10.).color(ink)).line(1., ink), label);
                }
            });
        }
        self.ui.tree.leave(at);
    }

    pub(super) fn views(&mut self) {
        let narrow = self.w.narrow();
        let read = reading::read(self.j, self.t, self.s);
        let middle = Style { align: Align::Center, min: [Px(0.), Auto], ..COLUMN.flexible(1.).gaps(6.).margin(0., 6., 0., 6.) };
        let at = self.ui.tree.enter(middle);
        self.hint(&read);
        self.flight();
        // Room between the speedometer and the controller.
        let outer = if narrow { 198. + 203. } else { 232. + 232. };
        let tight = self.w.width - 2. * self.w.pad() - outer - 12. <= 740.;
        let (size, gap, style) = if tight {
            (10., 2., Style { min: [Px(44.), Auto], column: true, ..MIDDLE.height(44.).pad(sides(0., 2.)) })
        } else if narrow {
            (10.5, 4., Style { min: [Px(55.), Auto], column: true, ..MIDDLE.height(48.).pad(sides(0., 10.)) })
        } else {
            (12.5, 6., MIDDLE.height(38.).pad(sides(0., 14.)))
        };
        let bar = self.ui.tree.enter(PANEL.pad(all(3.)).gaps(2.));
        let mut list = vec![
            (Act::View(View::Cab), icons::GAUGE, "운전실"),
            (Act::View(View::Passenger), icons::ARMCHAIR, "객실"),
            (Act::View(View::Window), icons::EYE, "창가"),
            (Act::View(View::Exterior), icons::TRAIN_FRONT, "외부"),
            (Act::View(View::Front), icons::ROUTE, "전방"),
        ];
        if self.j.board() {
            list.push((Act::Dispatch, icons::LOCATE_FIXED, "열차 위치"));
        }
        list.extend([
            (Act::View(View::Drone), icons::DRONE, "드론"),
            (Act::View(View::Free), icons::MOVE, "자유"),
            (Act::View(View::Glide), icons::NAVIGATION, "비행"),
        ]);
        for (act, icon, name) in list {
            let on = match act {
                Act::View(v) => v == self.s.view && !self.s.dispatch,
                _ => self.s.dispatch,
            };
            let (back, ink) = if on {
                (css("#e5edf826"), WHITE)
            } else {
                (self.ui.fade(act, Color::CLEAR, css("#ffffff13")), self.ui.fade(act, css("#b0becc"), WHITE))
            };
            self.ui.on(on).control(act, true, style.gaps(gap).round(10.).fill(back), |ui| {
                ui.icon(icon, 17., if on { css("#ffbd59") } else { ink });
                ui.text(BLOCK.text(Type::new(size, 580., ink)).nowrap(), name);
            });
        }
        self.ui.tree.leave(bar);
        self.ui.tree.leave(at);
    }

    pub(super) fn console(&mut self, read: &Reading) {
        let narrow = self.w.narrow();
        let (wide, pad) = if narrow { (203., 12.) } else { (232., 14.) };
        let at = self.ui.tree.enter(Style { align: Align::Auto, column: true, ..PANEL.width(wide).pad(all(pad)).fixed() });
        self.swap();
        self.brakes(read);
        if self.t.mode == Mode::Ride { self.riding(read) } else { self.driving(read) }
        self.ui.tree.leave(at);
    }
    /// Change between riding and driving.
    fn swap(&mut self) {
        let narrow = self.w.narrow();
        let ride = self.t.mode == Mode::Ride;
        let amber = self.ui.fade(Act::Swap, css("#ffbd54"), WHITE);
        let ink = css("#d8e0eb");
        let t = Type::new(13., 600., ink);
        let layout = if self.j.line.twin { "투핸들" } else { "원핸들" };
        let side = self.ui.fade(Act::Swap, ink, WHITE);
        self.ui.control(Act::Swap, true, ROW.gaps(5.), |ui| {
            if !narrow {
                ui.icon(if ride { icons::ARMCHAIR } else { icons::GAUGE }, 17., side);
            }
            ui.text(BLOCK.text(t), if ride { "자동 운전" } else { "직접 운전" });
            ui.text(BLOCK.text(t.size(11.7).color(css("#adc3da"))).nowrap(), layout);
            let last = Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..BLOCK };
            ui.text(last.text(t.size(11.5).weight(570.).color(amber)), if ride { "운전하기" } else { "승객 모드" });
            ui.icon(icons::ARROW_RIGHT, 14., amber);
        });
    }
    fn brakes(&mut self, read: &Reading) {
        const THREE: [Track; 3] = [Track::Fraction(1.), Track::Size(Auto), Track::Size(Auto)];
        const TWO: [Track; 2] = [Track::Fraction(1.), Track::Size(Auto)];
        let ride = self.t.mode == Mode::Ride;
        let t = Type::new(12., 400., css("#b9c7d8")).line(1.45).tabular();
        let regen = match read.regen_state {
            "작동" => css("#70e6c5"),
            "개방" => css("#ffc06a"),
            _ => t.color,
        };
        let grid = Style { columns: if ride { &TWO } else { &THREE }, gap: [10., 0.], ..ROW.margin(10., 0., 0., 0.) };
        let at = self.ui.tree.enter(grid);
        let cell = |x: i16, y: i16| Style { at_column: [Place::Line(x), Place::Auto], at_row: [Place::Line(y), Place::Auto], ..BLOCK };
        let end = Style { text_align: Align::End, ..BLOCK };
        let value = |x, y| Style { text_align: end.text_align, ..cell(x, y) };
        self.ui.text(cell(1, 1).text(t.color(regen)), &format!("회생 {}", read.regen_state));
        self.ui.text(value(2, 1).text(t.weight(620.).color(regen)), &read.regen_level);
        self.ui.text(cell(1, 2).text(t), "공기 제동");
        self.ui.text(value(2, 2).text(t.weight(620.)), &read.air_level);
        if !ride {
            let back = self.ui.fade(Act::Regen, BUTTON, BUTTON_OVER);
            let button = Style {
                at_column: [Place::Line(3), Place::Auto],
                at_row: [Place::Line(1), Place::Line(3)],
                align_self: Align::Stretch,
                min: [Px(70.), Px(35.)],
                ..MIDDLE.gaps(6.).round(8.).fill(back)
            };
            let label = if self.t.brakes.cut_out { "복귀" } else { "개방" };
            self.ui.control(Act::Regen, true, button, |ui| {
                ui.text(BLOCK.text(t.weight(600.).color(css("#e7eef7"))).nowrap(), label);
                key(ui, small_key(17., 18.).text(KEY.text.size(10.)), "I");
            });
        }
        self.ui.tree.leave(at);
    }
    /// Sections below the first two are separated by a line.
    const SECTION: Style = Style { border: [1., 0., 0., 0.], border_color: css("#fff2"), ..COLUMN.margin(12., 0., 0., 0.).pad([12., 0., 0., 0.]) };

    fn riding(&mut self, read: &Reading) {
        let t = Type::new(12., 400., css("#c6d2df"));
        self.ui.control(Act::Line, true, Style { align: Align::Center, column: false, ..Self::SECTION.spread().gaps(8.) }, |ui| {
            ui.icon(icons::ROUTE, 15., t.color);
            ui.text(BLOCK.text(t), &read.ride_info);
            ui.icon(icons::CHEVRON_RIGHT, 14., t.color);
        });
    }

    fn driving(&mut self, read: &Reading) {
        const THREE: [Track; 3] = [Track::Fraction(1.); 3];
        let at = self.ui.tree.enter(Self::SECTION);
        let options = Style { columns: &THREE, ..BLOCK.gaps(5.).margin(0., 0., 6., 0.) };
        let t = self.t;
        let reverser = self.ui.tree.enter(options);
        for (way, name) in [(1i8, "전진"), (0, "중립"), (-1, "후진")] {
            self.option(Act::Reverser(way), t.reverser == i32::from(way), !read.direction_locked, None, name);
        }
        self.ui.tree.leave(reverser);
        let lights = self.ui.tree.enter(options);
        self.option(Act::DoorAuto, t.auto_doors, true, Some(icons::DOOR_OPEN), "자동문");
        self.option(Act::Headlight, t.headlight, true, Some(icons::SUN), "전조등");
        self.option(Act::Foglight, t.foglight, true, Some(icons::CLOUD_FOG), "안개등");
        self.ui.tree.leave(lights);
        self.departure(read);

        // The controller.
        let edge = css("#ffffff1b");
        let alpha = |on: bool, off: f32| if on { 1. } else { off };
        let row = ROW.gaps(6.).margin(8., 0., 0., 0.);
        let lever = self.ui.tree.enter(row);
        for (act, icon, name, share, ink, on) in [
            (Act::Brake, Some(icons::CHEVRONS_DOWN), "제동", 1., css("#ffaf83"), read.lever_enabled),
            (Act::Neutral, None, "N", 0.64, css("#b9c6d7"), read.lever_enabled),
            (Act::Power, Some(icons::CHEVRONS_UP), "가속", 1., css("#65e3bf"), read.power_enabled),
        ] {
            let back = if on { self.ui.fade(act, BUTTON, BUTTON_OVER) } else { BUTTON };
            let style = Style { column: true, opacity: alpha(on, 0.56), ..MIDDLE.flexible(share).height(56.).gaps(2.).round(8.).line(1., edge).fill(back) };
            self.ui.control(act, on, style, |ui| {
                if let Some(icon) = icon {
                    ui.icon(icon, 19., ink);
                }
                let size = if icon.is_some() { 12. } else { 17. };
                ui.text(BLOCK.text(Type::new(size, 650., ink)).nowrap(), name);
            });
        }
        self.ui.tree.leave(lever);
        let last = self.ui.tree.enter(row);
        let assist = t.driver_assist;
        for (act, name, share, ink, back, on) in [
            (Act::Emergency, "비상", 0.61, css("#ff8e86"), css("#9e3a3d39"), read.lever_enabled),
            (Act::Assist, "제동 보조", 1., css(if assist { "#7df7c5" } else { "#a8b7c8" }), css(if assist { "#1c5649" } else { "#ffffff0f" }), true),
        ] {
            let back = if on { self.ui.fade(act, back, BUTTON_OVER) } else { back };
            let style = Style { opacity: alpha(on, 0.44), ..MIDDLE.flexible(share).height(29.).round(8.).line(1., edge).fill(back) };
            self.ui.on(act == Act::Assist && assist).control(act, on, style, |ui| {
                ui.text(BLOCK.text(Type::new(11., 650., ink)).nowrap(), name);
            });
        }
        self.ui.tree.leave(last);
        self.ui.tree.leave(at);
    }
    /// A switch which keeps its position.
    fn option(&mut self, act: Act, down: bool, on: bool, icon: Option<Icon>, name: &str) {
        let green = matches!(act, Act::Reverser(_) | Act::DoorAuto);
        let (back, ink) = match (down, on) {
            (true, _) if green => (css("#185143"), css("#87f5ce")),
            (true, true) => (css("#544321"), css("#ffe29d")),
            (_, false) if matches!(act, Act::Reverser(_)) => (css("#ffffff0d"), css("#8394ab")),
            (_, false) => (css("#ffffff0d"), css("#dce5ef")),
            _ => (BUTTON, css("#c0cfe1")),
        };
        let mut style = MIDDLE.gaps(4.).height(32.).round(8.).fill(back);
        if down && green {
            style.shadow[0] = Shadow::rim(1., css("#7aefc844"));
        }
        self.ui.on(down).control(act, on, style, |ui| {
            if let Some(icon) = icon {
                ui.icon(icon, 15., ink);
            }
            ui.text(BLOCK.text(Type::new(11., 600., ink)).nowrap(), name);
        });
    }
    /// Doors and automatic departure.
    fn departure(&mut self, read: &Reading) {
        let size = (0.01 * self.w.width).clamp(10., 12.);
        let t = Type::new(size, 670., WHITE);
        let ato = self.t.ato_available;
        let row = self.ui.tree.enter(BLOCK.gaps(5.));
        let base = Style { min: [Auto, Px(37.)], ..MIDDLE.gaps(6.).height(35.).round(8.) };
        let dim = |on: bool| if on { 1. } else { 0.78 };

        let on = read.door_enabled;
        let (back, ink) = if on { (self.ui.fade(Act::Door, css("#ffae2d"), css("#ffc14c")), css("#1c160a")) } else { (css("#434f5d"), css("#d6e3ee")) };
        let style = Style { opacity: dim(on), ..base.flexible(1.).line(1., css("#ffffff1b")).fill(back) };
        let icon = if read.door_icon == "DoorClosed" { icons::DOOR_CLOSED } else { icons::DOOR_OPEN };
        let room = !ato || self.w.height > 600.;
        self.ui.control(Act::Door, on, style, |ui| {
            if room {
                ui.icon(icon, 16., ink);
            }
            ui.text(BLOCK.text(t.color(ink)).nowrap(), read.door);
        });
        if ato {
            let on = read.ato_enabled;
            let lit = if self.t.ato { 1. } else { self.ui.over(Act::Ato) };
            let (back, ink, edge) = if on {
                (css("#15362e").mix(css("#68e0bb"), lit), css("#7be9c9").mix(css("#0a2920"), lit), css("#388675"))
            } else {
                (css("#26333e"), css("#aebcbf"), css("#425060"))
            };
            let style = Style { basis: Pc(0.4), opacity: dim(on), ..base.line(1., edge).fill(back) };
            self.ui.on(self.t.ato).control(Act::Ato, on, style, |ui| {
                ui.text(BLOCK.text(t.color(ink)).nowrap(), if self.t.ato { "ATO 해제" } else { "ATO 출발" });
            });
        }
        self.ui.tree.leave(row);
    }
}

fn small_key(width: f32, height: f32) -> Style {
    Style { min: [Px(width), Auto], ..KEY.height(height).pad(sides(0., 3.)) }
}

/// The scale of the speedometer in a box of 164 by 110.
fn gauge(route: Color, read: &Reading) -> Picture {
    struct Dial {
        arc: Rc<Path>,
        long: f64,
        ticks: Vec<(Rc<Path>, Color)>,
    }
    thread_local!(static DIAL: Dial = {
        let arc = svg::path("M 17,102 A 69,69 0 1 1 147,102");
        let ticks = (0..31).map(|i| {
            let (y, x) = ((-200.17 + 220.34 * f64::from(i) / 30.).to_radians()).sin_cos();
            let major = i % 5 == 0;
            let r = if major { 54. } else { 58. };
            let d = format!("M{} {}L{} {}", 82. + x * r, 79. + y * r, 82. + x * 60., 79. + y * 60.);
            (Rc::new(svg::path(&d)), css(if major { "#c0c9d1" } else { "#758394" }))
        });
        Dial { long: arc.length(), ticks: ticks.collect(), arc: Rc::new(arc) }
    });
    DIAL.with(|d| {
        let line = |color, width, dash, butt| Some(Stroke { color, width, dash, butt });
        let fill = if read.overspeed { css("#ff6048") } else { route };
        let drawn = round(read.gauge * 1e6) / 1e6 * d.long;
        let mut shapes = vec![
            Shape { path: d.arc.clone(), fill: None, stroke: line(css("#ffffff24"), 6., Vec::new(), false) },
            Shape { path: d.arc.clone(), fill: None, stroke: line(fill, 6., vec![drawn, d.long], false) },
        ];
        shapes.extend(d.ticks.iter().map(|(path, c)| Shape { path: path.clone(), fill: None, stroke: line(*c, 1.5, Vec::new(), true) }));
        Picture::Drawing { shapes: shapes.into(), size: [164., 110.] }
    })
}
