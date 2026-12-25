//! src/scene/stop-guide.ts
use super::geometry::{Batch, WHITE};
use super::korean_signs::{is_korail, station_font};
use super::spare_cars::spare_cars;
use crate::canvas::{hex, rgba, Align, Baseline, Font, Ink, Pen, Stack};
use crate::course::{Course, Platform};
use crate::geom::{v3, Color, Euler, Order};
use crate::js;
use crate::material::Mat;
use crate::train::crew_window::{crew_limits, crew_window, korean_eye};

const ARIAL: Stack = &["Arial", "sans-serif"];

#[derive(Clone, Debug, PartialEq)]
pub struct StopGuideState {
    pub word: &'static str,
    pub distance: String,
    pub red: bool,
    pub dim: bool,
}
// KRRI 2016-161, pp. 13–14, table 1-1-4. This is a visual indication.
// The game still handles stop acceptance and re-spotting in Simulation.
// https://www.codil.or.kr/filebank/original/RK/OTKCRK180694/OTKCRK180694.pdf#page=32
/// The web default of `entrance` is 20.
pub fn stop_guide_state(error: f64, open: f64, elapsed: f64, flash_error: bool, entrance: f64) -> Option<StopGuideState> {
    // The numeric row comes on at 20 m. Keep the overrun indication up
    // to the simulator's 1.25 m arrival window.
    if !error.is_finite() || error < -entrance || error > 1.25 {
        return None;
    }
    if error < -20. {
        return Some(StopGuideState {
            word: "진입",
            distance: String::new(),
            red: false,
            dim: false,
        });
    }
    let mm = js::round(error * 1000.);
    let word = if mm < -3000. {
        "진입"
    } else if mm < -400. {
        "미달"
    } else if mm > 400. {
        "초과"
    } else {
        "양호"
    };
    let error_lamp = word == "미달" || word == "초과";
    let unlocked = word == "양호" && open > 0.0001;
    let dim = (unlocked || error_lamp && flash_error) && elapsed % 1. >= 0.5;
    let distance = if js::abs(mm) <= 1000. {
        js::string(mm)
    } else {
        js::to_fixed(mm / 1000., 1) + "m"
    };
    let distance = if mm > 0. { format!("+{distance}") } else { distance };
    Some(StopGuideState {
        word,
        distance,
        red: error_lamp || unlocked,
        dim,
    })
}

// Dimensions of the wall plate and the free-standing EMU disc come from
// SR, 토목 일반, table 8-14 (한국철도공사). Applied as a shared approximation
// where a station-specific plate could not be verified.
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=260
pub fn stop_plate(p: &Pen, w: f64, h: f64, station: &str, count: f64, disc: bool, rail: bool) {
    p.set_text_baseline(Baseline::Middle);
    p.set_text_align(Align::Center);
    if disc {
        p.clear_rect(0., 0., w, h);
        for (r, color) in [(0.5, hex(0xfafafa)), (0.48, hex(0xd91222)), (0.295, hex(0xfafafa))] {
            p.set_fill_style(color);
            p.begin_path();
            p.arc(w / 2., h / 2., w * r, 0., js::PI * 2.);
            p.fill();
        }
        p.set_fill_style(hex(0x141719));
        p.set_font(Font::new(ARIAL, 700, w * 0.4));
        p.fill_text(&js::string(count), w / 2., h * 0.53, w * 0.45);
    } else if rail {
        p.set_fill_style(hex(0x008ecc));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(Ink::WHITE);
        p.set_font(Font::new(station_font(rail, station), 700, h * 0.16));
        p.fill_text(station, w / 2., h * 0.21, w * 0.82);
        p.set_font(Font::new(ARIAL, 700, h * 0.56));
        p.fill_text(&js::string(count), w / 2., h * 0.64, w * 0.69);
    } else {
        // Seoul council transportation committee, 2022-11-08, L944–946:
        // black ~300×500 mm board on lines 1–4. Shared urban-rail style here.
        // https://ms.smc.seoul.kr/record/recordView.do?key=66febf907df27571305e43ca9f65583f4c9854197dbfb4f82565f23569a0e030e375c1c595b1238b
        p.set_fill_style(hex(0x131618));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(hex(0xfafaf5));
        p.set_font(Font::new(ARIAL, 700, h * 0.61));
        p.fill_text(&js::string(count), w / 2., h * 0.527, w * 0.89);
        for top in [0., h * 0.81] {
            p.fill_rect(w * 0.474, top, w * 0.052, h * 0.19);
            p.fill_rect(w * 0.39, if top == 0. { h * 0.158 } else { h * 0.81 }, w * 0.22, h * 0.032);
        }
    }
}

pub fn stop_display(p: &Pen, w: f64, h: f64, state: Option<&StopGuideState>, bar: bool) {
    p.set_fill_style(hex(0x090e0e));
    p.fill_rect(0., 0., w, h);
    let Some(state) = state else { return };
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(if !state.red {
        hex(0x41f760)
    } else if state.dim {
        hex(0x6b1814)
    } else {
        hex(0xff3520)
    });
    // The northbound Yongsan view shows a full-width green field above
    // signed millimetres. youtube.com/watch?v=vVKWyFbRGKY&t=4040s
    if bar && state.word == "양호" {
        p.fill_rect(w * 0.04, h * 0.055, w * 0.92, h * 0.53);
    } else {
        p.set_font(Font::new(station_font(true, state.word), 800, h * 0.5));
        p.fill_text(state.word, w / 2., h * 0.315, w * 0.92);
    }
    p.set_font(Font::new(&["monospace"], 700, h * 0.355));
    p.fill_text(&state.distance, w / 2., h * 0.816, w * 0.89);
    p.set_fill_style(rgba(0., 0., 0., 0.28));
    for x in js::upto(0., w, 5.) {
        p.fill_rect(x, 0., 1., h);
    }
    for y in js::upto(0., h, 5.) {
        p.fill_rect(0., y, w, 1.);
    }
}

/// The middle of the indicator over the platform. Its upper edge reaches the
/// lintel of the screen doors, so nothing may push it higher.
const HUNG: f64 = 1.822;
/// The lower edge of its case.
pub const INDICATOR_FOOT: f64 = HUNG - 0.231;

pub fn indicator_distance(c: &Course, st: &Platform) -> f64 {
    // Use the fixed bay between the first two unused gates on a longer
    // platform. At Gimpo the first short bay is behind the AREX A-pillar.
    let code = &*st.stop.code;
    let reserve = (code == "902" || code == "A05") && st.half >= 81. && c.line.train.count == 6.
        || spare_cars(c, st).iter().any(|&d| d > st.d)
        || c.line.code == "K1G" && (st.platform_length.is_some() || code == "141" && c.dir < 0.);
    // Along the rails, as the cars and the doors stand. A lane in a bend is
    // longer or shorter than the distances of the line.
    c.shift(st.d, c.half_train + if reserve { 5.72 } else { 3.46 })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StopGuidePosition {
    pub at: f64,
    pub y: f64,
    pub d: f64,
    pub disc: bool,
}
pub fn stop_guide_position(c: &Course, st: &Platform) -> StopGuidePosition {
    let t = &c.line.train;
    let tip = c.shift(st.d, c.half_train);
    let centre = c.car(st.d, 0.);
    let eye = korean_eye(t);
    let disc = st.stop.code == "P144-1";
    let d = indicator_distance(c, st);
    // Unattended stock has a passenger observation area. Leave the sliding
    // gate clear on Sillim, which has no side aperture in the front corner.
    if t.code == "Kn" {
        return StopGuidePosition {
            at: tip - 0.83,
            y: t.floor + 1.31,
            d,
            disc,
        };
    }
    // On the EverLine keep the numeral clear of the priority-seat decal.
    let (glass_z, glass_y) = match &*t.code {
        "Kj" => (-t.length / 2. + 0.53 + 0.547, t.floor + 1.214),
        "Kk" => ((-t.length / 2. + 0.53 + t.doors[0] - t.door_width / 2.) / 2. - 0.36, t.floor + 1.3),
        _ => {
            let glass = crew_window(t, crew_limits(t));
            (glass.z, glass.y)
        }
    };
    let side = c.door_side(st);
    // Project through the centre of the actual aperture. The coach follows
    // a chord between bogies, the screen doors follow the curved platform.
    let body = c.coach(centre);
    let rotation = Euler::ordered(body.pitch, body.yaw, body.roll, Order::YXZ);
    let mut point = v3(side * (t.width / 2. - 0.0575), glass_y, glass_z);
    let ray = *point.clone().sub(eye).apply_euler(rotation);
    point.apply_euler(rotation).add(v3(body.x, body.y, body.z));
    let (mut at, mut y) = (centre - glass_z, glass_y);
    for _ in 0..3 {
        let p = c.place(at, side * (st.edge + if disc { 0.25 } else { 0.035 }), 0.);
        let k = ((p.z - point.z) * p.dx - (p.x - point.x) * p.dz) / (ray.z * p.dx - ray.x * p.dz);
        at += (point.x + ray.x * k - p.x) * p.dx + (point.z + ray.z * k - p.z) * p.dz;
        y = point.y + ray.y * k - p.y;
    }
    StopGuidePosition { at, y, d, disc }
}

/// `display`: the material and colour of the lit panel.
pub fn fit_stop_guide(b: &Batch, st: &Platform, plate: Mat, display: Option<(Mat, Color)>) {
    let c = &b.course;
    let s = st.side;
    let e = st.edge;
    let f = c.line.train.floor - 0.026;
    let StopGuidePosition { at, y, d, disc } = stop_guide_position(c, st);
    // The local edge is signed once here. Batch applies the track's layout
    // reversal, including routes that swap sides at a grade separation.
    let yaw = -s * js::PI / 2.;
    if disc {
        b.pole(Mat::STEEL, at, s * (e + 0.28), (f + y) / 2., 0.026, y - f, 0x707574);
        b.face(plate, at, s * (e + 0.25), y, 0.36, 0.36, yaw, WHITE, 0.);
        return;
    }
    let w = if is_korail(&c.line, &st.stop.code, st.outside) { 0.4 } else { 0.3 };
    b.box_(Mat::RUBBER, at, s * (e + 0.113), y, 0.043, 0.374, w - 0.057, 0x333738);
    b.box_(Mat::STEEL, at, s * (e + 0.069), y, 0.061, 0.503, w + 0.005, 0x696c6d);
    b.face(plate, at, s * (e + 0.035), y, w, 0.5, yaw, WHITE, 0.);
    let Some((display, color)) = display else { return };
    // Cant the display towards the approaching cab. The outer edge sits in
    // the fixed pane, and the near corner stays outside the swept car body.
    let angle = -s * 0.71;
    let x = s * (e + 0.222);
    let h = f + HUNG;
    b.box_(Mat::STEEL, d + 0.13, s * (e + 0.29), f + 1.137, 0.075, 2.274, 0.078, 0x585d60);
    b.box_r(Mat::BASE, d + 0.07, s * (e + 0.25), h, 0.25, 0.22, 0.18, 0x202428, angle, 0., 0.);
    b.box_r(Mat::RUBBER, d, x, h, 0.582, 0.462, 0.102, 0x171a1d, angle, 0., 0.);
    b.face(
        display,
        d - 0.053 * js::cos(angle),
        x + 0.053 * js::sin(angle),
        h,
        0.545,
        0.421,
        angle,
        color,
        0.,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::oracle::{Value, check, course, model};
    use seoul_canvas::trace::{NoPictures, compare};

    #[test]
    fn same_as_web() {
        let kit = Surfaces::open();
        check("scene/stop-guide", |case, input| {
            if case == "states" {
                return Value::List(
                    input
                        .list()
                        .iter()
                        .map(|v| {
                            let v = v.nums();
                            stop_guide_state(v[0], v[1], v[2], v[3] == 1., v[4]).map_or(Value::Null, |s| {
                                Value::object([
                                    ("word", s.word.into()),
                                    ("distance", s.distance.into()),
                                    ("red", s.red.into()),
                                    ("dim", s.dim.into()),
                                ])
                            })
                        })
                        .collect(),
                );
            }
            if case == "drawings" {
                let same = |v: &&Value| {
                    let (w, h) = (v["w"].num(), v["h"].num());
                    let pen = Pen::new(w, h).traced();
                    if v["display"].some().is_some() {
                        let state = v["state"].some().map(|s| StopGuideState {
                            word: ["진입", "미달", "초과", "양호"].into_iter().find(|w| *w == s["word"].text()).unwrap(),
                            distance: s["distance"].text().into(),
                            red: s["red"].bool(),
                            dim: s["dim"].bool(),
                        });
                        stop_display(&pen, w, h, state.as_ref(), v["bar"].bool());
                    } else {
                        stop_plate(&pen, w, h, v["station"].text(), v["count"].num(), v["disc"].bool(), v["rail"].bool());
                    }
                    let ops = serde_json::from_str(v["ops"].text()).unwrap();
                    compare(&pen, &ops, &NoPictures).inspect_err(|e| println!("{e}")).is_ok()
                };
                return input.list().iter().filter(same).count().into();
            }
            let c = course(input);
            let b = Batch::new(&c, &kit, "");
            let at = c.stations.iter().map(|st| {
                fit_stop_guide(&b, st, Mat::PAINT, (st.index % 3 != 0).then_some((Mat::LIGHT, WHITE)));
                let p = stop_guide_position(&c, st);
                Value::object([
                    ("indicator", indicator_distance(&c, st).into()),
                    ("at", p.at.into()),
                    ("y", p.y.into()),
                    ("d", p.d.into()),
                    ("disc", p.disc.into()),
                ])
            });
            let at = Value::List(at.collect());
            Value::object([("at", at), ("model", model(&b.finish(), &kit))])
        });
    }
}
