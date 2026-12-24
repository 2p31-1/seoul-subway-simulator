//! Names and marks of the operators, and presets of them.
use super::*;
use crate::{
    act::Word,
    core::layout::Fit,
    names::{self, RIGHTS},
};

const LABEL: Type = Type::new(13., 650., css("#c2ccda"));
const NOTE: Type = Type::new(12., 400., css("#96a8bd")).line(1.6);
const INK: Color = css("#e7edf4");
const TWO: [Track; 2] = [Track::Share(1.); 2];
const PAIR: Style = Style { columns: &TWO, gap: [10., 10.], ..BLOCK }.fixed();
const PLATE: Style = Style { background: css("#1b2635"), border: [1.; 4], border_color: css("#334150"), radius: 10., ..BLOCK };

pub struct Sheet<'a> {
    pub names: &'a names::Sheet,
    /// The line which takes the keyboard, and whether its caret is lit.
    pub typed: Option<(Word, bool)>,
}
impl Sheet<'_> {
    pub(super) fn show(&self, ui: &mut Ui<Act>, space: &Space) {
        let small = space.small();
        let names = &self.names.names;
        title(ui, "이름과 마크", small);
        let gap = if small { 12. } else { 18. };
        let part = COLUMN.margin(gap, 0., 0., 0.).fixed();
        let field = input(small).margin(8., 0., 0., 0.);
        let pair = if small { PAIR.gaps(7.) } else { PAIR };

        // Presets first: everything below belongs to the one which is chosen.
        ui.solid(Act::NameOf(Named::List(Choice::Preset)), COLUMN.fixed(), |ui| {
            ui.say(LABEL, "프리셋");
            crate::start::choice(ui, Choice::Preset, field.text(field.text.weight(650.)), names.text(Word::Preset).to_owned());
        });
        let own = names.preset > 0;
        if own {
            self.line(ui, Word::Preset, "프리셋 이름", part, field);
        }
        ui.add(pair.margin(10., 0., 0., 0.), |ui| {
            self.button(ui, small, Act::Import, "불러오기", true);
            self.button(ui, small, Act::Export, "내보내기", own);
            self.button(ui, small, Act::Copy, "복사해서 새로", true);
            self.button(ui, small, Act::Remove, "프리셋 지우기", own);
        });
        ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(NOTE).margin(8., 0., 0., 0.).fixed() }, RIGHTS);

        ui.solid(Act::NameOf(Named::List(Choice::Operator)), part, |ui| {
            ui.say(LABEL, "운영사");
            let shown = names.operators.get(names.operator).cloned().unwrap_or_default();
            crate::start::choice(ui, Choice::Operator, field.text(field.text.weight(650.)), shown);
        });
        if let Some((image, version)) = &names.preview {
            let [w, h] = [image.width() as f32, image.height() as f32];
            let wide = (space.width * 0.94).min(476.).min(space.width - 36.) - if small { 26. } else { 48. };
            let picture = Picture::Image { image: image.clone(), version: *version, fit: Fit::Contain, brightness: 1., shadow: Shadow::NONE };
            ui.picture(BLOCK.width(wide).height((wide * h / w).round()).margin(gap, 0., 0., 0.).round(12.).fixed(), picture);
        }
        let both = ui.tree.enter(pair.margin(gap, 0., 0., 0.));
        self.line(ui, Word::Korean, "한글 이름", COLUMN, field);
        self.line(ui, Word::English, "영문 이름", COLUMN, field);
        ui.tree.leave(both);
        ui.add(part, |ui| {
            ui.say(LABEL, "마크 그림");
            ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(NOTE).margin(4., 0., 0., 0.) }, "바탕이 투명한 PNG. 하나만 넣어도 나머지 자리에 함께 씁니다.");
        });
        let grid = ui.tree.enter(pair.margin(8., 0., 0., 0.));
        for (i, place) in names.places.iter().enumerate() {
            ui.add(COLUMN.gaps(6.), |ui| {
                let ground = if place.dark { css("#27303d") } else { css("#dfe3e8") };
                let plate = Style { overflow: Overflow::Hidden, ..PLATE.height(76.).pad(all(10.)).fill(ground).fixed() };
                let plate = Style { justify: Align::Center, align: Align::Center, column: true, ..plate };
                ui.control(Act::Mark(i as u8), true, plate, |ui| match &place.image {
                    Some((image, version)) => {
                        let picture = Picture::Image { image: image.clone(), version: *version, fit: Fit::Contain, brightness: 1., shadow: Shadow::NONE };
                        ui.picture(BLOCK.width(150.).height(54.).fixed(), picture);
                    }
                    None => _ = ui.say(Type::new(13., 550., css(if place.dark { "#a9b7c8" } else { "#4a5664" })), "그림 고르기"),
                });
                ui.add(ROW.gaps(6.).spread().fixed(), |ui| {
                    ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(NOTE.color(css("#c2ccda"))).flexible(1.) }, place.name);
                    if place.image.is_some() {
                        let size = if small { 44. } else { 28. };
                        ui.control(Act::NoMark(i as u8), true, MIDDLE.square(size).fixed(), |ui| {
                            ui.icon(icons::X, 15., css("#c2ccda"));
                        });
                    }
                });
            });
        }
        ui.tree.leave(grid);
        ui.add(part, |ui| {
            self.button(ui, small, Act::Plain, "이 운영사를 기본으로", !names.is_plain());
        });
        let wide = Style { min: [Auto, Px(42.)], ..MIDDLE.round(10.).fill(LIME) };
        let edge = if small { 12. } else { 23. };
        let mut last = Style { position: Position::Sticky, ..COLUMN.margin(gap, 0., -edge, 0.).pad([8., 0., edge, 0.]).fill(css("#141e2b")).fixed() };
        last.inset[2] = Px(-edge);
        let last = ui.add(last, |ui| {
            ui.control(Act::Done, true, wide, |ui| {
                ui.say(Type::new(14., 750., css("#122016")), "완료");
            });
        });
        ui.tree.nodes[last].action = Some(Act::Foot);
    }
    fn line(&self, ui: &mut Ui<Act>, word: Word, name: &str, around: Style, field: Style) {
        let line = self.names.line(word);
        let typed = self.typed.filter(|t| t.0 == word);
        ui.solid(Act::NameOf(Named::Word(word)), around, |ui| {
            ui.say(LABEL, name);
            let marked = line.marked().filter(|_| typed.is_some());
            let caret = typed.map(|t| (line.caret(), t.1 && marked.is_none()));
            let at = ui.field(Act::Word(word), field, Field::Text { value: line.shown(), placeholder: "앱에 든 이름", caret, marked });
            if typed.is_some() {
                ui.tree.nodes[at].style.outline = Some((2., 2., css("#ffbd55")));
            }
        });
    }
    fn button(&self, ui: &mut Ui<Act>, small: bool, act: Act, name: &str, enabled: bool) {
        let style = Style { min: [Auto, Px(if small { 45. } else { 40. })], ..MIDDLE.pad(sides(8., 10.)).round(10.).fill(PLATE.background).line(1., PLATE.border_color) };
        ui.control(act, enabled, style, |ui| {
            ui.say(LABEL.color(if enabled { INK } else { css("#6c7a8c") }), name);
        });
    }
}
