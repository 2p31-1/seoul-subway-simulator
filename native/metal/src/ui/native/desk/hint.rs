//! The key which the hint of the moment asks for.
use super::{Desk, PANEL, key};
use crate::{
    act::Act,
    icons,
    canvas::color::css,
    core::{style::*, widget::{KEY, Ui}},
    touch::{
        orders::Ask,
        reading::Reading,
        trip::{Mode, Phase, Trip, View},
    },
};

/// Flying takes the letters, so other keys move the controller.
struct Keys {
    power: &'static str,
    brake: &'static str,
    /// None on foot and in the air, where Space jumps.
    door: &'static str,
}

fn wanted(t: &Trip, read: &Reading, keys: &Keys) -> &'static str {
    if t.mode == Mode::Ride || t.buzzer > 0. || t.auto_doors && matches!(t.phase, Phase::Open | Phase::Stopped) {
        return "";
    }
    match read.ask {
        Some(Ask::Heed) => return "",
        Some(Ask::Brake) => return keys.brake,
        Some(Ask::Confirm) => return "1",
        None => (),
    }
    if matches!(t.phase, Phase::Closed | Phase::Driving) {
        if t.phase == Phase::Closed && t.notch > 0 {
            return "N";
        }
        match t.reverser {
            0 => return "↑ / ↓",
            -1 if t.at_reverse_boundary => return "↑",
            -1 => return "",
            _ => (),
        }
    }
    match t.phase {
        Phase::Open | Phase::Stopped => keys.door,
        Phase::Closed => match &t.changeover {
            Some(c) if c.traction_blocked && !c.neutral => {
                if c.can_switch_power { "J" } else { "K" }
            }
            _ => keys.power,
        },
        Phase::Driving if read.brake => keys.brake,
        _ => "",
    }
}

impl Desk<'_, '_> {
    pub(super) fn hint(&mut self, read: &Reading) {
        if read.hint.is_empty() || self.w.flat() {
            return;
        }
        let flying = self.s.view.flying();
        let compact = self.w.compact();
        if flying && self.w.height <= 640. && self.w.height >= self.w.width {
            return;
        }
        let door = if self.s.view.person() { "" } else { "Space" };
        let (power, brake) = match (flying, self.s.pull_power) {
            (false, false) => ("W", "S"),
            (false, true) => ("S", "W"),
            (true, _) => ("Z", "마침표"),
        };
        let keys = Keys { power, brake, door };
        let mut cue = read.hint.clone();
        if self.t.phase == Phase::Missed && self.t.mode == Mode::Drive {
            cue = cue.replace("역행으로", &format!("{}로", keys.power));
        }
        let wanted = wanted(self.t, read, &keys);
        let t = Type::new(if compact { 11. } else { 13. }, 590., css("#ffe1a7"));
        let panel = Style { max: [Pc(1.), Auto], radius: 10., ..PANEL.pad(if compact { sides(6., 9.) } else { sides(8., 13.) }).gaps(9.) };
        self.ui.add(panel, |ui| {
            ui.text(Style { text_align: Align::Center, wrap: Wrap::Words, ..BLOCK.text(t) }, &cue);
            if !wanted.is_empty() {
                key(ui, KEY.height(20.).text(KEY.text.size(11.)), wanted);
            }
        });
    }
    /// `room` is the width of the camera menu.
    pub(super) fn flight(&mut self, room: f32) {
        let keys = match self.s.view {
            View::Drone => "W/S·휠 거리 조절 · A/D·마우스 회전\nE 상승 · Q 하강 · Shift 가속 · R 초기화",
            View::Free => "WASD 이동 · W 두 번 달리기 · 마우스 시선\nSpace 점프, 두 번 날기 · Shift 웅크리기 · R 초기화",
            View::Glide => "WASD 이동 · W 두 번 빠르게 · 휠 속도 · 마우스 시선\nSpace 상승, 두 번 걷기 · Shift 하강 · R 초기화",
            _ => return,
        };
        let g = self.s.glide;
        let glide = self.s.view == View::Glide;
        let t = Type::new(12., 400., PAPER);
        self.ui.add(Style { align: Align::Auto, column: true, ..PANEL.pad(all(3.)) }, |ui| {
            if glide {
                let t = if room <= 390. { t.size(11.) } else { t }.tabular();
                let green = t.color(css("#9ef1d1"));
                let row = Style { justify: Align::Evenly, ..ROW.gaps(if room <= 390. { 5. } else { 9. }).pad(sides(5., 8.)) };
                ui.add(row, |ui| {
                    let round = crate::touch::guide::round;
                    let step = |ui: &mut Ui<Act>, faster: bool| {
                        let h = ui.over(Act::Pace(faster));
                        let icon = if faster { icons::PLUS } else { icons::MINUS };
                        ui.control(Act::Pace(faster), true, MIDDLE.square(26.).round(7.).fill(css("#ffffff14").mix(css("#ffffff35"), h)).fixed(), |ui| {
                            ui.icon(icon, 15., PAPER);
                        });
                    };
                    step(ui, false);
                    ui.text(Style { text_align: Align::Center, min: [Px(58.), Auto], ..BLOCK.text(green.weight(700.)).nowrap() }, &format!("{} km/h", round(self.s.pace)));
                    step(ui, true);
                    ui.text(BLOCK.text(t).nowrap(), &format!("지금 {}", round(g.speed * 3.6)));
                    ui.text(BLOCK.text(t).nowrap(), &format!("지상 {} m", round(g.height)));
                });
            }
            let keys_style = Style { text_align: Align::Center, wrap: Wrap::Words, ..BLOCK.pad(sides(3., 10.)) };
            ui.text(keys_style.text(t.line(1.6)), keys);
        });
    }
}
