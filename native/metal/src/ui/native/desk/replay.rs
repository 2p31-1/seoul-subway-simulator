//! Small buttons over the replay of a derailment, `Hud.incident` in
//! src/hud.ts. They leave the picture free.
use super::*;
use crate::touch::Fly;

const PLATE: Color = css("#0b111a8c");

impl Desk<'_, '_> {
    pub(super) fn replay(&mut self, touch: bool, insets: [f32; 4]) {
        let edge = |i: usize| insets[i].max(12.);
        let least = if touch { 44. } else { 30. };
        let small = self.w.width <= 620.;
        let row = BLOCK.gaps(6.).absolute_at([Px(edge(0)), Px(edge(1)), Auto, Auto]);
        let at = self.ui.tree.enter(Style { z: 3, ..row });
        for (act, icon, name) in [(Act::Rewind, icons::ROTATE_CCW, "이전으로 돌아가기"), (Act::Exit, icons::X, "나가기")] {
            let style = MIDDLE.height(least).pad(sides(0., 9.)).gaps(5.).round(8.).line(1., css("#ffffff1f"));
            self.small_button(act, style, icon, 14., name, false, PLATE);
        }
        self.ui.tree.leave(at);

        let bar = BLOCK.gaps(2.).pad(all(3.)).round(10.).fill(PLATE);
        let bar = if small {
            let wide = bar.width(self.w.width - 20.).spread();
            Style { z: 3, ..wide.absolute_at([Auto, Auto, Px(edge(2)), Px(10.)]) }
        } else {
            let at = bar.absolute_at([Auto, Auto, Px(edge(2)), Part(0.5)]);
            Style { z: 3, shift: [-0.5, 0.], size: [Length::MaxContent, Auto], ..at }
        };
        let at = self.ui.tree.enter(bar);
        let views = [
            (View::Exterior, icons::TRAIN_FRONT, "추적"),
            (View::Side, icons::EYE, "측면"),
            (View::Top, icons::CHEVRONS_DOWN, "위에서"),
            (View::Cab, icons::GAUGE, "운전실"),
            (View::Passenger, icons::ARMCHAIR, "객실"),
            (View::Drone, icons::DRONE, "드론"),
            (View::Free, icons::MOVE, "걷기"),
        ];
        let list = views.map(|(v, icon, name)| (Act::View(v), icon, name, self.s.view == v));
        for (act, icon, name, on) in list.into_iter().chain([(Act::Skip, icons::ARROW_RIGHT, "결과", false)]) {
            let style = Style { min: [Px(if touch { 44_f32.min((self.w.width - 40.) / 8.) } else { 0. }), Auto], ..MIDDLE.height(least).round(8.) };
            let style = if small { Style { column: true, ..style.pad(sides(0., 3.)).gaps(1.) } } else { style.pad(sides(0., 9.)).gaps(5.) };
            self.small_button(act, style, icon, 15., name, on, Color::CLEAR);
        }
        self.ui.tree.leave(at);
        if touch && self.s.view.flying() {
            self.pad([edge(2) + 58., edge(3)]);
        }
    }
    fn small_button(&mut self, act: Act, style: Style, icon: Icon, size: f32, name: &str, on: bool, plate: Color) {
        let h = self.ui.over(act);
        let plate = if on { css("#e5edf82e") } else { plate };
        let ink = if on { WHITE } else { css("#dce5ee") };
        let letters = if self.w.width <= 620. && matches!(act, Act::View(_) | Act::Skip) { 10. } else { 12. };
        self.ui.control(act, true, style.fill(plate.mix(css("#ffffff24"), h)), |ui| {
            ui.icon(icon, size, if on { css("#ffbd59") } else { ink });
            ui.text(BLOCK.text(Type::new(letters, 560., ink)).nowrap(), name);
        });
    }
    /// Keys to fly with a finger.
    fn pad(&mut self, [bottom, left]: [f32; 2]) {
        let fly = |way, icon| Some((Act::Fly(way), icon));
        let reset = Some((Act::ResetCamera, icons::ROTATE_CCW));
        let [forward, back] = [fly(Fly::Forward, icons::CHEVRON_UP), fly(Fly::Back, icons::CHEVRON_DOWN)];
        let [west, east] = [fly(Fly::Left, icons::CHEVRON_LEFT), fly(Fly::Right, icons::CHEVRON_RIGHT)];
        let [up, down] = [fly(Fly::Up, icons::CHEVRONS_UP), fly(Fly::Down, icons::CHEVRONS_DOWN)];
        let rows = if self.s.view.person() {
            vec![[None, forward, None, None], [west, fly(Fly::Crouch, icons::CROUCHER), east, up], [reset, back, None, down]]
        } else {
            vec![[up, forward, down, reset], [west, back, east, None]]
        };
        let at = self.ui.tree.enter(Style { z: 3, ..COLUMN.gaps(3.).absolute_at([Auto, Auto, Px(bottom), Px(left)]) });
        for row in rows {
            let line = self.ui.tree.enter(BLOCK.gaps(3.));
            for cell in row {
                let Some((act, icon)) = cell else {
                    let gap = self.ui.tree.enter(BLOCK.square(44.));
                    self.ui.tree.leave(gap);
                    continue;
                };
                let h = self.ui.over(act);
                let ink = if act == Act::ResetCamera { css("#ffbd59") } else { css("#dce5ee") };
                self.ui.control(act, true, MIDDLE.square(44.).round(8.).fill(PLATE.mix(css("#ffffff35"), h)), |ui| {
                    ui.icon(icon, 18., ink);
                });
            }
            self.ui.tree.leave(line);
        }
        self.ui.tree.leave(at);
    }
}
