//! Time, weather, scenery and sound.
use super::*;
use crate::{act::{Bar, Toggle}, icons::Icon, report::Kind, touch::guide::round};

pub struct Settings<'a> {
    /// What the list of times of day shows.
    pub light: &'a str,
    /// "12:00"
    pub time: &'a str,
    pub typed: Option<usize>,
    /// 맑음, 흐림, 비, 눈, 안개
    pub weather: usize,
    /// Switches which are on.
    pub on: &'a [Toggle],
    pub quality: &'a str,
    /// 기본 or 반대
    pub notch: &'a str,
    /// 자동, 가로 or 세로. None where nobody turns the screen.
    pub turn: Option<&'a str>,
    pub volume: f32,
    /// How hard it rains or snows, 0 to 1 and in words. None in other weather.
    pub fall: Option<(f32, String)>,
    /// How loud the radio is. None while it says nothing.
    pub radio: Option<f32>,
    /// How far subtitles are moved up, 0 to 1.
    pub lift: f32,
    /// How far a finger or the mouse turns the view, 0 to 1 and in words.
    pub look: (f32, String),
    /// The lever for a finger: the place of its two bars and its size in
    /// words. None without touch.
    pub lever: Option<([f32; 2], String)>,
    /// The same for the size of the buttons to walk and fly.
    pub pad: Option<(f32, String)>,
    /// "0.1.0 (48)", empty if unknown.
    pub app: &'a str,
    /// Where memory ran out in an earlier run, or empty.
    pub low_memory: &'a str,
    /// Why there is no HDR here, or empty.
    pub no_hdr: &'a str,
    pub upscale: &'a str,
    /// Why there is no upscaling here, or empty.
    pub no_upscale: &'a str,
    /// Why one of its ways is closed, or empty.
    pub no_temporal: &'a str,
    /// Why no pictures can be put between the drawn ones, or empty.
    pub no_interpolation: &'a str,
    /// It has turned out to be too much for this device.
    pub slow_interpolation: bool,
    /// Why there are no rays here, or empty.
    pub no_rays: &'a str,
}
const LABEL: Type = Type::new(13., 650., css("#c2ccda"));
const TWO: [Track; 2] = [Track::Share(1.); 2];
const FIVE: [Track; 5] = [Track::Fraction(1.); 5];
const PAIR: Style = Style { columns: &TWO, gap: [10., 10.], ..BLOCK }.fixed();

fn percent(v: f32) -> String {
    format!("{}%", round(f64::from(v) * 100.))
}
/// Switches whose names do not say enough.
const WHAT: [&str; 3] = [
    "제동 보조: 직접 운전할 때 제한 속도, 신호, 정차 위치에 맞춰 저절로 제동합니다.",
    "옛 환승 음악: 2000년대에 쓰던 비발디와 모차르트의 곡으로 바꿉니다.",
    "탈선 음향 줄이기: 비명과 웅성거림을 빼고 충돌 소리를 줄입니다.",
];
/// What the way of the lever means, with keys and with fingers.
const NOTCH: [&str; 2] = [
    "기본은 W가 역행, S가 제동입니다. 반대로 하면 W가 제동, S가 역행입니다.",
    "기본은 밀면 역행, 당기면 제동입니다. 반대로 하면 밀면 제동, 당기면 역행입니다.",
];
/// A slider below its name and its value in words.
fn bar(ui: &mut Ui<Act>, bar: Bar, name: &str, value: f32, words: &str) {
    beside(ui, bar, name, value, words, false);
}
/// The same with the value `near` its name instead of at the other end.
fn beside(ui: &mut Ui<Act>, bar: Bar, name: &str, value: f32, words: &str, near: bool) {
    ui.add(if near { ROW.gaps(10.) } else { BLOCK.spread() }, |ui| {
        ui.say(LABEL, name);
        ui.say(LABEL.color(css("#e2edff")), words);
    });
    ui.field(Act::Slide(bar), BLOCK.height(44.).line(1., Color::CLEAR).margin(8., 0., 0., 0.), Field::Range { value, accent: LIME });
}

impl Settings<'_> {
    /// Why rays cannot be chosen, or empty. They add to the shade in the
    /// corners, and that has to be there.
    fn rayless(&self) -> &str {
        if !self.no_rays.is_empty() {
            self.no_rays
        } else if self.quality == "낮음" {
            "화질이 낮음이면 쓸 수 없습니다."
        } else if !self.on.contains(&Toggle::Shade) {
            "구석의 그늘을 켜야 쓸 수 있습니다."
        } else {
            ""
        }
    }
    pub(super) fn show(&self, ui: &mut Ui<Act>, space: &Space) {
        let small = space.small();
        title(ui, "환경 설정", small);
        let field = input(small).margin(8., 0., 0., 0.);
        let field = field.text(field.text.weight(650.));
        let pair = if small { PAIR.gaps(7.) } else { PAIR };
        let around = if small { 12. } else { 20. };
        let light = if space.width <= 410. { field.text(field.text.size(13.)) } else { field };
        ui.add(pair, |ui| {
            ui.solid(Act::NameOf(Named::List(Choice::Light)), COLUMN, |ui| {
                ui.say(LABEL, "시간대");
                crate::start::choice(ui, Choice::Light, light, self.light.to_owned());
            });
            ui.solid(Act::NameOf(Named::SceneTime), COLUMN, |ui| {
                ui.say(LABEL, "시각 설정");
                ui.field(Act::SceneTime, field, Field::Time(self.time.to_owned(), self.typed));
            });
        });
        let note = Type::new(12., 400., css("#96a8bd")).line(1.85);
        ui.text(BLOCK.text(note).margin(6., 0., 0., 0.).fixed(), "시간표 운행 중에는 풍경의 시각만 바뀝니다.");

        ui.add(COLUMN.margin(around, 0., around, 0.).fixed(), |ui| {
            ui.text(BLOCK.text(LABEL).margin(0., 0., 9., 0.), "날씨");
            let sky = ui.tree.enter(Style { columns: &FIVE, ..BLOCK.gaps(if small { 5. } else { 7. }) });
            let list: [(Icon, &str); 5] =
                [(icons::SUN, "맑음"), (icons::CLOUD, "흐림"), (icons::CLOUD_RAIN, "비"), (icons::SNOWFLAKE, "눈"), (icons::CLOUD_FOG, "안개")];
            for (i, (icon, name)) in list.into_iter().enumerate() {
                let on = i == self.weather;
                let (ink, back, edge) = if on { ("#defc89", "#2b392d", "#acc957") } else { ("#c2ccda", "#1b2635", "#344353") };
                let ink = css(ink);
                let style = Style { column: true, ..MIDDLE.gaps(if small { 5. } else { 8. }).pad(if small { sides(9., 1.) } else { sides(13., 2.) }).round(12.).fill(css(back)).line(1., css(edge)) };
                ui.on(on).control(Act::Weather(i as u8), true, style, |ui| {
                    ui.icon(icon, 21., ink);
                    ui.say(Type::new(13., 400., ink), name);
                });
            }
            ui.tree.leave(sky);
            if let Some((value, words)) = &self.fall {
                ui.add(COLUMN.margin(if small { 10. } else { 14. }, 0., 0., 0.), |ui| bar(ui, Bar::Fall, if self.weather == 3 { "눈의 양" } else { "비의 양" }, *value, words));
            }
        });
        ui.add(COLUMN.margin(0., 0., around, 0.).fixed(), |ui| {
            ui.text(BLOCK.text(LABEL).margin(0., 0., 9., 0.), "풍경과 승객");
            let layers = ui.tree.enter(pair);
            self.switch(ui, space, Toggle::Terrain, Some(icons::MOUNTAIN), "지형");
            self.switch(ui, space, Toggle::Roads, Some(icons::MILESTONE), "도로");
            self.switch(ui, space, Toggle::Cars, Some(icons::CAR_FRONT), "자동차·버스");
            self.switch(ui, space, Toggle::Passengers, Some(icons::USERS), "승객·보행자");
            ui.tree.leave(layers);
        });
        let more = ui.tree.enter(pair);
        ui.solid(Act::NameOf(Named::List(Choice::Quality)), COLUMN, |ui| {
            ui.say(LABEL, "그래픽");
            crate::start::choice(ui, Choice::Quality, field, self.quality.to_owned());
        });
        ui.add(COLUMN, |ui| bar(ui, Bar::Volume, "음량", self.volume, &percent(self.volume)));
        // The low quality draws none of these.
        if self.quality != "낮음" {
            self.switch(ui, space, Toggle::Shade, None, "구석의 그늘");
            self.switch(ui, space, Toggle::SoftShadows, None, "부드러운 그림자");
            self.switch(ui, space, Toggle::Shafts, None, "전조등 빛줄기");
        }
        self.switch(ui, space, Toggle::Hdr, None, "HDR");
        self.switch(ui, space, Toggle::Fps, Some(icons::ACTIVITY), "FPS 표시 · F3");
        self.switch(ui, space, Toggle::Times, None, "운행 시각 표시");
        ui.tree.leave(more);
        // Both switches stay available at every quality.
        ui.add(pair.margin(8., 0., 0., 0.), |ui| {
            self.switch(ui, space, Toggle::Ballast3d, None, "자갈 입체");
            self.switch(ui, space, Toggle::DetailedTrains, None, "주변 열차 자세히");
        });
        ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(5., 0., 0., 0.).fixed() },
            "‘자갈 입체’와 ‘주변 열차 자세히’를 함께 켜면 화면 표시가 느려질 수 있습니다.");
        let more = ui.tree.enter(pair.margin(8., 0., 0., 0.));
        if self.quality != "낮음" {
            self.switch(ui, space, Toggle::Skin, None, "살갗의 빛 번짐");
            self.switch(ui, space, Toggle::FloorMirror, None, "바닥 반사");
            self.switch(ui, space, Toggle::MotionBlur, None, "움직임 흐림");
        }
        self.switch(ui, space, Toggle::Interpolate, None, "프레임 보간");
        if space.touch {
            self.switch(ui, space, Toggle::LookAlong, None, "끌기 방향 반대로");
        } else {
            self.switch(ui, space, Toggle::MouseLook, None, "마우스로 둘러보기 · Y");
            self.switch(ui, space, Toggle::LookFlip, None, "마우스 위아래 뒤집기");
        }
        self.switch(ui, space, Toggle::Assist, None, "제동 보조");
        self.switch(ui, space, Toggle::Wipers, None, "와이퍼 자동");
        self.switch(ui, space, Toggle::OldChime, None, "옛 환승 음악");
        self.switch(ui, space, Toggle::Captions, None, "안내방송 자막");
        self.switch(ui, space, Toggle::QuietDerail, None, "탈선 음향 줄이기");
        if self.lever.is_some() {
            self.switch(ui, space, Toggle::Lefty, None, "왼손 배치");
        }
        ui.tree.leave(more);
        let rays = ui.tree.enter(pair.margin(10., 0., 0., 0.));
        self.switch(ui, space, Toggle::Rays, None, "레이트레이싱");
        ui.tree.leave(rays);
        ui.solid(Act::NameOf(Named::List(Choice::Upscale)), COLUMN.margin(around, 0., 0., 0.).fixed(), |ui| {
            ui.say(LABEL, "업스케일링");
            if self.no_upscale.is_empty() {
                crate::start::choice(ui, Choice::Upscale, field, self.upscale.to_owned());
            } else {
                ui.control(Act::Choose(Choice::Upscale), false, Style { opacity: 0.44, ..field }, |ui| {
                    ui.say(LABEL, "끔");
                });
            }
        });
        ui.add(COLUMN.margin(8., 0., 0., 0.).fixed(), |ui| {
            let upscale = if self.no_upscale.is_empty() { "장면을 화면보다 작게 그리고 MetalFX로 늘립니다. 속도는 조금 더 작게 그립니다. 화질이 이미 그만큼 작게 그리면 품질과 같습니다." } else { self.no_upscale };
            let temporal = if self.no_temporal.is_empty() { "품질만큼 작게 그린 앞의 여러 장을 합칩니다. 가는 선이 덜 끊기지만 비나 와이퍼처럼 빠른 것에 잔상이 남을 수 있습니다. 움직임 흐림은 이때 쉽니다." } else { self.no_temporal };
            ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(2., 0., 0., 0.) }, &format!("업스케일링: {upscale}"));
            if self.no_upscale.is_empty() {
                ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(2., 0., 0., 0.) }, &format!("시간 방식: {temporal}"));
            }
            let rays = match self.rayless() {
                "" => "구석의 그늘과 열차 옆면, 안전문 유리의 반사를 광선으로 더 정확하게 그립니다. 느려지고 메모리를 더 씁니다.",
                why => why,
            };
            ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(2., 0., 0., 0.) }, &format!("레이트레이싱: {rays}"));
            if !self.no_hdr.is_empty() {
                ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(2., 0., 0., 0.) }, &format!("HDR: {}", self.no_hdr));
            }
            let between = match self.no_interpolation {
                "" if self.slow_interpolation => "이 기기에서는 느려질 수 있습니다.",
                "" => "그린 두 장 사이에 한 장을 만들어 넣습니다. 조작한 것이 조금 늦게 보입니다.",
                why => why,
            };
            ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(2., 0., 0., 0.) }, &format!("프레임 보간: {between}"));
            for text in WHAT {
                ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(2., 0., 0., 0.) }, text);
            }
        });
        let ways = ui.tree.enter(pair.margin(around, 0., 0., 0.));
        ui.solid(Act::NameOf(Named::List(Choice::Notch)), COLUMN, |ui| {
            ui.say(LABEL, "노치 방향");
            crate::start::choice(ui, Choice::Notch, field, self.notch.to_owned());
        });
        if let Some(turn) = self.turn {
            ui.solid(Act::NameOf(Named::List(Choice::Turn)), COLUMN, |ui| {
                ui.say(LABEL, "화면 방향");
                crate::start::choice(ui, Choice::Turn, field, turn.to_owned());
            });
        } else {
            self.sensitivity(ui);
        }
        ui.tree.leave(ways);
        ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(6., 0., 0., 0.).fixed() }, NOTCH[usize::from(space.touch)]);
        if self.turn.is_some() {
            ui.add(COLUMN.margin(around, 0., 0., 0.).fixed(), |ui| self.sensitivity(ui));
        }
        if let Some(([size, place], words)) = &self.lever {
            // The lever itself shows on the side of its hand, over the words.
            let near = !self.on.contains(&Toggle::Lefty);
            let height = if *place > 0. { format!("위로 {}", percent(*place)) } else { "기본".into() };
            ui.text(BLOCK.text(LABEL.color(css("#e2edff"))).margin(around, 0., 0., 0.).fixed(), "조작 크기");
            ui.add(COLUMN.margin(9., 0., 0., 0.).fixed(), |ui| beside(ui, Bar::Lever, "마스콘 크기", *size, words, near));
            ui.add(COLUMN.margin(around, 0., 0., 0.).fixed(), |ui| beside(ui, Bar::LeverPlace, "마스콘 위치", *place, &height, near));
            if let Some((size, words)) = &self.pad {
                // These are on the other side.
                ui.add(COLUMN.margin(around, 0., 0., 0.).fixed(), |ui| beside(ui, Bar::Pad, "이동 단추 크기", *size, words, !near));
            }
            let plain = Style { min: [Auto, Px(44.)], ..MIDDLE.margin(4., 0., 0., 0.).round(10.).fill(css("#1b2635")).line(1., css("#334150")) };
            ui.control(Act::PlainSizes, true, plain.fixed(), |ui| {
                ui.say(LABEL.color(css("#e7edf4")), "조작 크기 기본값으로");
            });
        }
        let height = if self.lift > 0. { format!("위로 {}", percent(self.lift)) } else { "기본".into() };
        ui.add(COLUMN.margin(around, 0., 0., 0.).fixed(), |ui| bar(ui, Bar::Captions, "자막 높이", self.lift, &height));
        ui.add(COLUMN.margin(around, 0., around, 0.).fixed(), |ui| {
            ui.text(BLOCK.text(LABEL).margin(0., 0., 9., 0.), "관제와 신호");
            let orders = ui.tree.enter(pair);
            self.switch(ui, space, Toggle::Trains, None, "앞뒤 열차와 신호");
            self.switch(ui, space, Toggle::Incidents, None, "이상 상황");
            self.switch(ui, space, Toggle::Radio, None, "열차 무전");
            self.switch(ui, space, Toggle::RadioVoice, None, "관제 음성");
            self.switch(ui, space, Toggle::RadioCaptions, None, "관제 자막");
            ui.tree.leave(orders);
            if let Some(loud) = self.radio {
                ui.add(COLUMN.margin(if small { 10. } else { 14. }, 0., 0., 0.), |ui| bar(ui, Bar::Radio, "무전 음량", loud, &percent(loud)));
            }
        });
        let ink = css("#e7edf4");
        let row = if small { Style { min: [Auto, Px(45.)], ..ROW.pad(sides(9., 7.)).margin(7., 0., 0., 0.) } } else { ROW.pad(sides(12., 11.)).margin(10., 0., 0., 0.) };
        ui.control(Act::Names, true, row.gaps(12.).round(10.).fill(css("#1b2635")).line(1., css("#334150")).fixed(), |ui| {
            ui.add(COLUMN.flexible(1.), |ui| {
                ui.say(LABEL.color(ink), "이름과 마크");
                ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(3., 0., 0., 0.) }, "운영사의 이름을 고치고 그림을 넣습니다.");
            });
            ui.icon(icons::TRAIN_FRONT, 18., ink);
        });
        for kind in Kind::ALL {
            ui.control(Act::Report(kind), true, row.gaps(12.).round(10.).fill(css("#1b2635")).line(1., css("#334150")).fixed(), |ui| {
                // Inside, so that nobody presses it without having seen that
                // all can read it.
                ui.add(COLUMN.flexible(1.), |ui| {
                    ui.say(LABEL.color(ink), kind.title());
                    ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.5)).margin(3., 0., 0., 0.) }, kind.note());
                });
                ui.icon(icons::EXTERNAL_LINK, 18., ink);
            });
        }
        ui.add(COLUMN.margin(around, 0., 0., 0.).fixed(), |ui| {
            ui.text(BLOCK.text(LABEL).margin(0., 0., 9., 0.), "개발자");
            let own = ui.tree.enter(pair);
            self.switch(ui, space, Toggle::Debug, None, if small { "디버그 모드" } else { "디버그 모드 · Shift+F3" });
            ui.tree.leave(own);
        });
        let about = crate::about::words();
        ui.add(COLUMN.margin(around, 0., 0., 0.).fixed(), |ui| {
            ui.text(BLOCK.text(LABEL).margin(0., 0., 6., 0.), &about.title);
            if !self.app.is_empty() {
                ui.say(note.line(1.6).color(ink), &format!("{} {}", about.version, self.app));
            }
            if !self.low_memory.is_empty() {
                ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.6)) }, &format!("{} {}", about.memory, self.low_memory));
            }
            ui.text(Style { wrap: Wrap::Words, ..BLOCK.text(note.line(1.6)) }, &about.unofficial);
            ui.control(Act::Privacy, true, Style { min: [Auto, Px(44.)], ..ROW.fixed() }, |ui| {
                ui.say(Type { underline: true, ..LABEL.color(LIME) }, &about.privacy);
            });
        });
        let wide = Style { at_column: [Place::Line(1), Place::Line(-1)], min: [Auto, Px(42.)], ..MIDDLE.round(10.).fill(LIME) };
        // Always in sight while the sheet scrolls: over its lower edge, which
        // takes the place of the padding there.
        let edge = if small { 12. } else { 23. };
        let mut last = Style { position: Position::Sticky, ..PAIR.margin(if small { 5. } else { 8. }, 0., -edge, 0.).pad([8., 0., edge, 0.]).fill(css("#141e2b")) };
        last.inset[2] = Px(-edge);
        let last = ui.add(last, |ui| {
            ui.control(Act::Done, true, wide, |ui| {
                ui.say(Type::new(14., 750., css("#122016")), "완료");
            });
        });
        ui.tree.nodes[last].action = Some(Act::Foot);
    }
    fn sensitivity(&self, ui: &mut Ui<Act>) {
        ui.add(COLUMN, |ui| bar(ui, Bar::Look, "둘러보기 감도", self.look.0, &self.look.1));
    }
    fn switch(&self, ui: &mut Ui<Act>, space: &Space, toggle: Toggle, icon: Option<Icon>, name: &str) {
        let on = self.on.contains(&toggle);
        let ink = css("#e7edf4");
        let row = if space.small() { Style { min: [Auto, Px(45.)], ..ROW.gaps(4.).pad(sides(9., 7.)) } } else { ROW.gaps(8.).pad(sides(12., 11.)) };
        // Both are ways to follow the radio.
        let idle = matches!(toggle, Toggle::RadioVoice | Toggle::RadioCaptions) && !self.on.contains(&Toggle::Radio)
            || toggle == Toggle::Hdr && !self.no_hdr.is_empty()
            || toggle == Toggle::Interpolate && !self.no_interpolation.is_empty()
            || toggle == Toggle::Rays && !self.rayless().is_empty();
        let style = Style { opacity: if idle { 0.44 } else { 1. }, ..row.round(10.).fill(css("#1b2635")).line(1., css("#334150")) };
        let style = if space.width <= 410. && matches!(toggle, Toggle::Ballast3d | Toggle::DetailedTrains) {
            Style { at_column: [Place::Line(1), Place::Line(-1)], ..style }
        } else {
            style
        };
        ui.on(on).control(Act::Toggle(toggle), !idle, style, |ui| {
            if let Some(icon) = icon.filter(|_| space.width > 410.) {
                ui.icon(icon, 18., ink);
            }
            ui.say(LABEL.color(ink).size(if space.width <= 355. { 12. } else { 13. }), name);
            let (track, knob) = if on { (LIME, css("#142111")) } else { (css("#506075"), WHITE) };
            let track = Style { margin: [Px(0.), Px(0.), Px(0.), Auto], ..BLOCK.width(32.).height(19.).pad(all(3.)).round(12.).fill(track).fixed() };
            ui.add(track, |ui| {
                let left = if on { 13. } else { 0. };
                ui.add(BLOCK.square(13.).round(7.).fill(knob).margin(0., 0., 0., left).fixed(), |_| ());
            });
        });
    }
}
