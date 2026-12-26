//! The stations of the line, for a passenger who goes straight to one.
use super::*;

/// The train that a passenger is in there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Same,
    /// The train of the trip passes, a local one stops.
    Local,
    /// The next one of the line, or the one back.
    Next,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// The number the trip knows the station by.
    pub index: usize,
    pub name: String,
    pub code: String,
    /// The train stands there now.
    pub here: bool,
    pub by: By,
}
pub struct Stations<'a> {
    pub places: &'a [Place],
    /// Those which the text finds.
    pub found: &'a [usize],
    /// The line and where its train goes.
    pub about: &'a str,
    pub color: &'a str,
    pub text: &'a str,
    pub caret: Option<(usize, bool)>,
    pub marked: Option<std::ops::Range<usize>>,
    pub focus: bool,
    pub chosen: Option<usize>,
    pub scroll: f32,
}
/// Places whose name or number contains the text.
pub fn find(places: &[Place], text: &str) -> Vec<usize> {
    let text = text.trim().to_lowercase();
    let short = text.strip_suffix('역').filter(|t| !t.is_empty()).unwrap_or(&text);
    let hit = |p: &Place| p.name.to_lowercase().contains(short) || p.code.to_lowercase().contains(short);
    (0..places.len()).filter(|&i| hit(&places[i])).collect()
}
/// "강남역", "서울역"
pub fn called(name: &str) -> String {
    if name.ends_with('역') { name.into() } else { format!("{name}역") }
}
pub fn row(small: bool) -> f32 {
    if small { 48. } else { 44. }
}
/// Height of the list, and of the button below it.
const FOOT: f32 = 46.;
pub fn visible(space: &Space) -> f32 {
    let small = space.small();
    // The title, the line, the field and the button to go, with their gaps.
    let rest = if small { 24. + 2. + 52. + 24. + 44. + 12. + 28. + FOOT + 12. } else { 46. + 2. + 50. + 24. + 44. + 12. + 28. + FOOT + 12. };
    let window = space.height - space.keyboard - space.insets[0] - space.insets[2] - 24.;
    (window - rest).min(0.52 * space.height).max(row(small))
}

impl Stations<'_> {
    pub(super) fn show(&self, ui: &mut Ui<Act>, space: &Space) {
        let small = space.small();
        title(ui, "역으로 이동", small);
        let gray = Type::new(13., 500., MUTED).line(1.2);
        ui.text(BLOCK.height(24.).text(gray).margin(if small { -8. } else { -14. }, 0., 0., 0.).nowrap().fixed(), self.about);
        let field = Field::Text { value: self.text.to_owned(), placeholder: "역 이름, 역번호", caret: self.caret.map(|(at, lit)| (at, lit && self.marked.is_none())), marked: self.marked.clone() };
        let at = ui.field(Act::Query, input(small).fixed(), field);
        if self.focus {
            ui.tree.nodes[at].style.outline = Some((2., 2., css("#ffbd55")));
        }
        let (tall, seen) = (row(small), visible(space));
        let list = Style { max: [Auto, Px(seen)], overflow: Overflow::Scroll, ..COLUMN.margin(12., 0., 0., 0.) };
        let list = ui.solid(Act::Results, list, |_| ());
        ui.tree.nodes[list].scroll = self.scroll;
        ui.tree.reopen(list);
        if self.found.is_empty() {
            let t = Type::new(14., 400., css("#bfccdb")).line(1.85);
            ui.text(BLOCK.text(t).margin(14., 0., 14., 0.), "이 노선에 그런 역이 없습니다.");
        }
        // Only rows which can be seen. The others are empty space.
        let from = self.scroll.clamp(0., (self.found.len() as f32 * tall - seen).max(0.));
        let first = (from / tall) as usize;
        let end = (((from + seen) / tall).ceil() as usize).min(self.found.len());
        gap(ui, first as f32 * tall);
        let tint = Color::parse(self.color).unwrap_or(LIME);
        for i in first..end {
            let place = &self.places[self.found[i]];
            let on = self.chosen == Some(self.found[i]);
            let act = Act::Result(i as u16);
            let back = if on { css("#2b392d") } else { ui.fade(act, Color::CLEAR, css("#ffffff0f")) };
            let style = Style { border: [0., 0., 1., 0.], border_color: ROW_LINE, opacity: if place.here { 0.6 } else { 1. }, ..ROW.height(tall).gaps(10.).pad(sides(0., 8.)).fill(back).fixed() };
            ui.on(on).control(act, !place.here, style, |ui| {
                ui.add(BLOCK.square(9.).round(5.).fill(if on { LIME } else { tint }).fixed(), |_| ());
                ui.text(BLOCK.width(36.).text(gray).nowrap().fixed(), &place.code);
                ui.say(Type::new(if small { 16. } else { 14.5 }, if on { 700. } else { 500. }, WHITE), &place.name);
                let note = match place.by {
                    _ if place.here => "지금 있는 역",
                    By::Same => "",
                    By::Local => "완행으로 갈아탐",
                    By::Next => "다른 열차로 갈아탐",
                };
                ui.text(Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..BLOCK.text(gray.size(12.)).nowrap() }, note);
            });
        }
        gap(ui, (self.found.len() - end) as f32 * tall);
        ui.tree.leave(list);
        let chosen = self.chosen.map(|i| &self.places[i]);
        let words = match chosen.map(|p| p.by) {
            None => "이동할 역을 고르세요.",
            Some(By::Same) => "이 열차가 그 역에 문을 연 때로 옮깁니다.",
            Some(By::Local) => "이 열차가 서지 않아 완행으로 갈아탑니다.",
            Some(By::Next) => "이 열차가 가지 않아 다른 열차로 갈아탑니다.",
        };
        ui.text(BLOCK.height(28.).text(gray.line(28. / 13.)).nowrap().fixed(), words);
        let (back, ink) = if chosen.is_some() { (LIME, css("#122016")) } else { (css("#263241"), css("#8b99a9")) };
        ui.control(Act::Go, chosen.is_some(), MIDDLE.height(FOOT).round(10.).fill(back).fixed(), |ui| {
            let name = chosen.map_or("역으로 이동".into(), |p| format!("{}으로 이동", called(&p.name)));
            ui.say(Type::new(15., 750., ink), &name);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stations_are_found_as_they_are_spoken_of() {
        let place = |(index, (code, name)): (usize, (&str, &str))| Place { index, name: name.into(), code: code.into(), here: false, by: By::Same };
        let all: Vec<_> = [("133", "서울역"), ("201", "시청"), ("222", "강남"), ("221", "역삼"), ("K1", "신도림")].into_iter().enumerate().map(place).collect();
        assert_eq!(find(&all, ""), [0, 1, 2, 3, 4]);
        assert_eq!(find(&all, "강남역"), [2]);
        assert_eq!(find(&all, "서울역"), [0]);
        assert_eq!(find(&all, "역"), [0, 3]);
        assert_eq!(find(&all, " 22"), [2, 3]);
        assert_eq!(find(&all, "k1"), [4]);
        assert!(find(&all, "부산").is_empty());
        assert_eq!([called("강남"), called("서울역")], ["강남역", "서울역"]);
    }
}
