//! src/scene/gimpo-transfer.ts
use crate::canvas::{Align, Baseline, Font, Pen, Stack, canvas_map, css};
use crate::course::Platform;
use crate::geom::Color;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::gates::Gates;
use crate::scene::geometry::*;
use crate::scene::gimpo_banks::{BANKS, HALF_WELL, LEVEL, Place, banks, between};
use crate::scene::gimpo_concourse::concourse;
use crate::scene::gimpo_hall::{CEILING, PASSAGE, guides, passage};
use crate::scene::gimpo_signs::{dressed, signs};
use crate::scene::open_station::station_doors;
use crate::scene::platform_details::platform_details;
use crate::scene::platform_finish::{PAVING, PAVING_PITCH};
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;
use crate::scene::stations::arex_parts::door_studs;
use crate::scene::stations::floor_print::SHEET;
use crate::train::fleet::get_train_spec;
use std::sync::Arc;

// Seoul Metro 9, Gimpo Airport plans A-102/A-103 and section A-111.
// https://www.g2b.go.kr/pn/pnp/pnpe/UntyAtchFile/downloadFile.do?bidPbancNo=20240909684&bidPbancOrd=000&fileSeq=15&fileType=&prcmBsneSeCd=07#page=6
// https://www.airportrailroad.com/train/normal/info/050
// B3/B4 wayfinding and column finishes: https://www.youtube.com/watch?v=3AtYkI4Ha9A&t=25s
// Transverse coordinates from the Line 9 centre towards AREX, in metres.
// The doors face the same island in both basements. The unused platform
// and siding north of Line 9 exist only on B3. Lift and escalator centres
// are read off the column grid (X11 is the station centre, 7.5 m a bay).
// The remaining fixtures are schematic. Both basements are drawn, since the
// escalators between them can be walked: see gimpo_banks.rs. The trains of the
// other road and of the other floor are in gimpo_trains.rs.
const SPAN: f64 = 21.25;
const SPARE: f64 = -11.35;

const SANS: Stack = &["sans-serif"];
const GOLD: u32 = 0xb89d64;
const BLUE: u32 = 0x008ac1;
const IVORY: u32 = 0xe9e6db;
const GREY: u32 = 0x91979a;

#[derive(Clone, Copy, Debug)]
pub struct GimpoLayout {
    pub upper: bool,
    pub nine: bool,
    side: f64,
    pub nine_track: f64,
    pub airport_track: f64,
    pub siding: Option<f64>,
    /// 1 where the distances run to the east.
    pub ahead: f64,
}
impl GimpoLayout {
    pub fn x(&self, u: f64) -> f64 {
        self.side * (if self.nine { u } else { SPAN - u })
    }
    /// Side of the island, seen from the road at `u`.
    pub fn island(&self, u: f64) -> f64 {
        js::sign(self.x(SPAN / 2.) - self.x(u))
    }
    /// The other basement, from the same train.
    pub fn other(&self) -> Self {
        let upper = !self.upper;
        Self { upper, siding: upper.then(|| self.x(SPARE)), ..*self }
    }
}
pub fn gimpo_layout(st: &Platform, dir: f64) -> GimpoLayout {
    let nine = st.stop.code == "902";
    let upper = if nine { dir > 0. } else { dir < 0. };
    let x = |u: f64| st.side * (if nine { u } else { SPAN - u });
    GimpoLayout { upper, nine, side: st.side, nine_track: x(0.), airport_track: x(SPAN), siding: upper.then(|| x(SPARE)), ahead: if upper { 1. } else { -1. } }
}

fn draw_direction(ctx: &Pen, w: f64, h: f64, upper: bool, nine: bool) {
    if !nine {
        // Sky blue over the doors, in two lines: photos 4923, 5475 and 18824.
        ctx.set_fill_style(css("#1497e2"));
        ctx.fill_rect(0., 0., w, h);
        ctx.set_text_align(Align::Center);
        ctx.set_text_baseline(Baseline::Middle);
        ctx.set_fill_style(css("#fff"));
        ctx.set_font(Font::new(SANS, 700, 74.));
        ctx.fill_text(if upper { "서울역 방면" } else { "인천국제공항 방면" }, 480., 60., 880.);
        ctx.set_font(Font::new(SANS, 400, 38.));
        ctx.fill_text(if upper { "To Seoul Station" } else { "To Incheon Int'l Airport" }, 480., 126., 880.);
        return;
    }
    let to = if upper { "중앙보훈병원" } else { "개화" };
    let en = if upper { "VHS Medical Center" } else { "Gaehwa" };
    ctx.set_fill_style(css("#574b35"));
    ctx.fill_rect(0., 0., w, h);
    ctx.set_fill_style(css("#be9e58"));
    ctx.fill_rect(0., 0., 154., h);
    ctx.set_text_align(Align::Center);
    ctx.set_text_baseline(Baseline::Middle);
    ctx.set_fill_style(css("#fff"));
    ctx.set_font(Font::new(SANS, 700, 82.));
    ctx.fill_text(if upper { "B3" } else { "B4" }, 77., 83., None);
    ctx.set_font(Font::new(SANS, 700, 58.));
    ctx.fill_text(&format!("9호선  {to} 방면"), 555., 56., 775.);
    ctx.set_font(Font::new(SANS, 400, 36.));
    ctx.fill_text(&format!("Line 9   {en}"), 555., 122., 774.);
}

fn direction_sign(b: &Batch, upper: bool, nine: bool) -> Mat {
    let name = format!("gimpo-{}{}", (if upper { "B3" } else { "B4" }), (if nine { "-9" } else { "-airport" }));
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(960., 160., |g, w, h| draw_direction(g, w, h, upper, nine))), 1.04);
    }
    b.own_sign(key);
    key
}

/// Slate plate on the columns of the airport side. Seen from the doors the
/// trains leave to the right on B3 and to the left on B4: photos 2089, 41321,
/// 2281 and 24343.
fn arex_plate(ctx: &Pen, w: f64, h: f64, upper: bool) {
    let font = |weight: u16, size: f64| ctx.set_font(Font::new(SANS, weight, size));
    let (slate, blue, white) = (css("#3d454b"), css("#1d9be4"), css("#fff"));
    ctx.set_fill_style(slate);
    ctx.fill_rect(0., 0., w, h);
    ctx.set_fill_style(blue);
    ctx.begin_path();
    ctx.arc(192., 106., 66., 0., PI * 2.);
    ctx.fill();
    // A train head on rails.
    ctx.set_fill_style(white);
    ctx.begin_path();
    ctx.round_rect(160., 62., 64., 70., 18.);
    ctx.fill();
    ctx.set_fill_style(blue);
    ctx.fill_rect(169., 78., 46., 24.);
    for x in [174., 210.] {
        ctx.begin_path();
        ctx.arc(x, 117., 5., 0., PI * 2.);
        ctx.fill();
    }
    ctx.set_stroke_style(white);
    ctx.set_line_width(6.);
    ctx.begin_path();
    for o in [-1., 1.] {
        ctx.move_to(192. + o * 18., 134.);
        ctx.line_to(192. + o * 32., 158.);
    }
    ctx.move_to(168., 148.);
    ctx.line_to(216., 148.);
    ctx.stroke();
    ctx.set_fill_style(white);
    ctx.set_text_align(Align::Center);
    ctx.set_text_baseline(Baseline::Middle);
    font(700, 58.);
    ctx.fill_text("김포공항", 192., 224., 300.);
    font(400, 30.);
    ctx.fill_text("Gimpo Int'l Airport", 192., 274., 300.);
    font(400, 22.);
    ctx.fill_text("金浦空港 · 金浦机场", 192., 308., 300.);
    ctx.fill_rect(28., 344., 328., 4.);
    let (s, left) = if upper { (1., 34.) } else { (-1., 128.) };
    let stops = if upper {
        [("마곡나루", "Magongnaru"), ("서울역", "Seoul Station")]
    } else {
        [("계양", "Gyeyang"), ("인천국제공항", "Incheon Int'l Airport")]
    };
    ctx.set_text_align(Align::Left);
    for (i, (ko, en)) in stops.into_iter().enumerate() {
        let down = i as f64 * 76.;
        font(700, 32.);
        ctx.fill_text(ko, left, 392. + down, 222.);
        font(400, 20.);
        ctx.fill_text(en, left, 422. + down, 222.);
    }
    ctx.set_line_width(11.);
    ctx.begin_path();
    let x = 192. + s * 122.;
    ctx.move_to(x - s * 36., 440.);
    ctx.line_to(x + s * 32., 440.);
    ctx.move_to(x + s * 4., 410.);
    ctx.line_to(x + s * 34., 440.);
    ctx.line_to(x + s * 4., 470.);
    ctx.stroke();
}

fn draw_level(ctx: &Pen, w: f64, h: f64, upper: bool) {
    ctx.set_fill_style(css("#14171c"));
    ctx.fill_rect(0., 0., w, h);
    ctx.set_fill_style(css("#827559"));
    ctx.fill_rect(0., 295., w, 185.);
    ctx.set_text_align(Align::Center);
    ctx.set_text_baseline(Baseline::Middle);
    ctx.set_fill_style(css("#ffffff"));
    ctx.set_font(Font::new(SANS, 700, 76.));
    ctx.fill_text(if upper { "지하3층" } else { "지하4층" }, 192., 85., None);
    ctx.set_font(Font::new(SANS, 700, 100.));
    ctx.fill_text(if upper { "B3" } else { "B4" }, 192., 210., None);
    ctx.set_font(Font::new(SANS, 700, 52.));
    ctx.fill_text(if upper { "중앙보훈병원" } else { "개화 방면" }, 192., 357., 355.);
    ctx.set_font(Font::new(SANS, 400, 36.));
    ctx.fill_text("9호선  Line 9", 192., 426., 350.);
}

fn level_sign(b: &Batch, upper: bool, nine: bool) -> Mat {
    let name = format!("gimpo-pillar-{}{}", (if upper { "B3" } else { "B4" }), (if nine { "-9" } else { "-airport" }));
    let key = mat(&name);
    if !b.kit.has(key) {
        let map = if nine {
            canvas_map(384., 480., |g, w, h| draw_level(g, w, h, upper))
        } else {
            canvas_map(384., 528., |g, w, h| arex_plate(g, w, h, upper))
        };
        b.kit.sign(&name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}

/// How far the tunnel of another line is drawn beyond the platforms.
pub const STUB: f64 = 45.;

pub fn gimpo_transfer(b: &Batch, st: &Platform, labels: &Signs, f: f64, leaves: [&Batch; 2], steps: &Batch) {
    let own = gimpo_layout(st, b.course.dir);
    floor(b, st, labels, f, own, Some((leaves, steps)));
    // What the station asks of its boxes and lamps is about the floor of the train.
    let (boxes, lamps) = (b.boxes.take(), b.lamps.take());
    let lift: Lift = if own.upper { (BESIDE, |_, _, _| -LEVEL) } else { (BESIDE, |_, _, _| LEVEL) };
    b.raised(lift, || floor(b, st, labels, f, own.other(), None));
    b.boxes.replace(boxes);
    b.lamps.replace(lamps);
}

/// One basement. `doors`: the leaves for the train of the player, on its own floor.
fn floor(b: &Batch, st: &Platform, labels: &Signs, f: f64, layout: GimpoLayout, doors: Option<([&Batch; 2], &Batch)>) {
    let c = &b.course;
    let t = &c.line.train;
    let GimpoLayout { upper, nine, nine_track, airport_track, siding, ahead, .. } = layout;
    let player = doors.is_some();
    let x = |u: f64| layout.x(u);
    let a = st.d - st.half;
    let z = st.d + st.half;
    let e = st.edge;
    let mid = SPAN / 2.;
    let at = |east: f64| st.d + east * ahead;
    let roof = 5.82;
    // Eastbound B3 in the Line 9 photo, Incheon Airport-bound B4 in the
    // AREX photo. Keep the same island finish from either train.
    let survey = if upper { station_survey("K9", "902") } else { station_survey("Ke", "A05") };
    // Blue Seoul Station header on the AREX side of B3, as seen from either train.
    let arex = platform_details("Ke", "A05", if upper { -1. } else { 1. });
    let ceiling = f + (if upper { 4.27 } else { 3.16 });
    let left = if upper { SPARE - 2.51 } else { -2.55 };
    let right = SPAN + 2.55;
    let place = Place { b, middle: st.d, ahead, x: &x, mid, floor: f };
    // Openings in the floor and in the ceiling.
    let wells: Vec<_> = BANKS.iter().filter_map(|k| k.well()).collect();
    let hatches: Vec<_> = BANKS.iter().filter_map(|k| k.hatch()).collect();
    let (below, above) = if upper { (wells, hatches) } else { (vec![], wells) };
    let taken: Vec<_> = BANKS.iter().filter_map(|k| k.taken(upper)).collect();
    let ends = [-st.half, st.half];
    let strip = |material: Mat, u: f64, v: f64, y: f64, color: u32| {
        b.sweep(material, a, z, &[P(x(u), y), P(x(v), y)], color, 1.67, 1.8);
    };
    let soffit = |u: f64, v: f64, color: Color| b.sweep(Mat::LIGHT, a, z, &[P(x(u), ceiling), P(x(v), ceiling)], color, 1.67, 1.8);
    let (inner, outer) = (mid - HALF_WELL, mid + HALF_WELL);
    for (key, y, color, holes) in [(Mat::BED, -0.425, 0x585450, &below), (Mat::LINER, roof, 0x959596, &above)] {
        strip(key, left, inner, y, color);
        strip(key, outer, right, y, color);
        for part in between(ends[0], ends[1], holes) {
            place.strip(key, part, inner, outer, y, color, 1.67);
        }
    }
    // The player's rail and contact wire come from trackSection.
    for q in [Some(nine_track), Some(airport_track), siding].into_iter().flatten() {
        if player && q == 0. {
            continue;
        }
        b.sweep(Mat::CEMENT, a, z, &[P(q - 1.45, -0.42), P(q - 1.26, -0.23), P(q + 1.26, -0.23), P(q + 1.45, -0.42)], 0x676561, 1., 3.2);
        for s in [-1., 1.] {
            let r = q + s * 0.751;
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(r - 0.061, -0.16), P(r - 0.017, -0.1), P(r - 0.035, -0.019), P(r + 0.035, -0.019), P(r + 0.061, -0.16)],
                0x7d6453,
                1.,
                3.2,
            );
            b.sweep(
                Mat::CHROME,
                a,
                z,
                &[P(r - 0.034, -0.018), P(r - 0.032, 0.), P(r + 0.032, 0.), P(r + 0.034, -0.018)],
                0xc5bfb7,
                1.,
                3.2,
            );
        }
        for d in js::upto(a + 0.34, z, 0.63) {
            b.box_(Mat::SLEEPER, d, q, -0.21, 2.39, 0.11, 0.21, 0x959189);
        }
        b.sweep(Mat::STEEL, a, z, &[P(q - 0.025, 4.6), P(q - 0.045, 4.7), P(q + 0.045, 4.7), P(q + 0.025, 4.6)], 0x99897a, 1., 3.2);
        for d in js::upto(a + 5., z, 9.) {
            b.box_(Mat::STEEL, d, q, 5.24, 0.09, 1.14, 0.09, GREY);
        }
    }
    for [u, sign] in [[left, 1.], [right, -1.]] {
        let line = if u == right { BLUE } else { GOLD };
        let face = js::sign(x(u + sign) - x(u));
        b.sweep(
            Mat::TILE,
            a,
            z,
            &[P3(x(u), -0.42, 0.35), P3(x(u), 1.36, 0.85), P3(x(u), 3.2, 1.14), P3(x(u), roof, 0.56)],
            IVORY,
            1.27,
            3.2,
        );
        for h in [1.32, 3.48] {
            b.sweep(Mat::PAINT, a, z, &[P(x(u) + face * 0.02, h), P(x(u) + face * 0.02, h + 0.09)], line, 1., 3.2);
        }
        for i in js::range_to(-((st.half - 4.) / 7.5).floor(), ((st.half - 4.) / 7.5).floor()) {
            let d = at(i * 7.5);
            if i % 2. == 0. && nine == (u == left) {
                let w = if nine { 2.18 } else { 3.85 };
                let h = if nine { 1.09 } else { 0.82 };
                b.box_(Mat::STEEL, d, x(u) + face * 0.055, 2.47, 0.108, h + 0.076, w + 0.074, 0x333839);
                b.face(labels.name_for(!player), d, x(u) + face * 0.114, 2.47, w, h, face * HALF, 0xffffff, 0.);
            } else if i % 2. != 0. && !labels.ads.is_empty() {
                b.face(
                    labels.ads[(i.abs() % labels.ads.len() as f64) as usize],
                    d,
                    x(u) + face * 0.03,
                    2.47,
                    1.65,
                    1.65,
                    face * HALF,
                    0xffffff,
                    0.,
                );
            }
            b.box_(Mat::STEEL, d + 2.9, x(u) + face * 0.05, 2.6, 0.12, 6., 0.035, GREY);
        }
    }
    let deck = |u: f64, v: f64, color: u32| {
        b.sweep(Mat::CEMENT, a, z, &[P(x(u), -0.42), P(x(u), f - 0.14), P(x(v), f - 0.14), P(x(v), -0.42)], 0x989896, 1., 3.2);
        let around = [P3(x(u), f - 0.15, 0.5), P(x(u), f), P3(x((u + v) / 2.), f, 1.15), P(x(v), f), P3(x(v), f - 0.15, 0.5)];
        b.sweep(PAVING, a, z, &around, color, PAVING_PITCH, 1.3);
    };
    deck(e, mid - 3.68, survey.floor.unwrap_or(0xe2dfd4));
    deck(mid + 3.68, SPAN - e, arex.floor.or(survey.floor).unwrap_or(0xe2dfd4));
    // Dark polished stone between the rows of columns (photos 227 and 4160).
    for part in between(ends[0], ends[1], &below) {
        place.strip(PAVING, part, inner, outer, f, 0x82827f, PAVING_PITCH);
    }
    let pale = tint(survey.ceiling.unwrap_or(0xe0ded5), 0.62);
    soffit(e, inner, pale);
    soffit(outer, SPAN - e, pale);
    for part in between(ends[0], ends[1], &above) {
        let [a, z] = place.span(part);
        b.sweep(Mat::LIGHT, a, z, &[P(x(inner), ceiling), P(x(outer), ceiling)], pale, 1.67, 1.8);
        panels(&place, part, ceiling - f, upper);
    }
    if upper {
        deck(SPARE + e, -e, 0xb2b0ab);
        soffit(SPARE + e, -e, tint(0xc8c8c1, 0.5));
        for u in [SPARE + e + 0.16, -e - 0.16] {
            for h in [0.17, 0.58, 1.14] {
                strip(Mat::STEEL, u - 0.045, u + 0.045, f + h, GREY);
            }
            for d in js::upto(a + 0.4, z, 1.54) {
                b.box_(Mat::STEEL, d, x(u), f + 0.57, 0.09, 1.14, 0.08, GREY);
                b.box_(Mat::GLASS, d + 0.76, x(u), f + 0.61, 0.033, 0.96, 1.46, 0x909c98);
            }
        }
        for d in js::upto(a + 3.75, z, 7.5) {
            b.pole(Mat::CEMENT, d, x(SPARE / 2.), (ceiling + f) / 2., 0.55, ceiling - f, 0xc7c4bc);
            b.box_(Mat::STRIP, d, x(SPARE / 2. + 1.38), ceiling - 0.07, 0.14, 0.084, 3.65, 0xe0e3db);
            if nine {
                b.box_(Mat::STEEL, d, x(-e - 0.23), f + 1.56, 0.1, 0.93, 1.87, 0x262e36);
                b.face(labels.name_for(!player), d, x(-e - 0.16), f + 1.56, 1.76, 0.88, -js::sign(x(-e)) * HALF, 0xffffff, 0.);
            }
        }
    }
    let mut positions: Vec<f64> = vec![];
    // AREX non-stop trains have fewer passenger doors. They pass a fixed
    // set of gates laid out for the four-door commuter stock.
    let through = t.code == "KeX";
    let gates = |car: usize| -> Vec<f64> {
        if through { vec![-7.08, -2.36, 2.36, 7.08] } else { t.doors_of(car).collect() }
    };
    let other_train = get_train_spec(if nine { "Ke" } else { "K9" }, None);
    for i in js::range(0., t.count) {
        let centre = c.car(st.d, i);
        let body = Some(c.coach(centre));
        for dz in gates(i as usize) {
            let d = c.shift(centre, -dz);
            positions.push(d);
            if through {
                continue;
            }
            let Some((_, steps)) = doors else { continue };
            let sill = c.body_edge(centre, dz, st.side, body);
            if e - sill > 0.112 {
                steps.box_r(
                    Mat::STEEL,
                    d,
                    st.side * (sill + 0.745),
                    f - 0.014,
                    t.door_width + 0.14,
                    0.035,
                    0.46,
                    0xc6c9cb,
                    st.side * HALF,
                    0.,
                    0.,
                );
            }
        }
    }
    positions.sort_by(f64::total_cmp);
    // The doors across the island are where the cars of the other line stop.
    let across = |centre: f64, car: usize| -> Vec<f64> { other_train.doors_of(car).map(|dz| centre - dz).collect() };
    let half = other_train.count * other_train.length / 2.;
    let mut across_all: Vec<f64> =
        (0..other_train.count as usize).flat_map(|i| across(st.d + half - (i as f64 + 0.5) * other_train.length, i)).collect();
    across_all.sort_by(f64::total_cmp);
    let width = js::max(1.96, t.door_width + 0.44);
    for local in [true, false] {
        let edge = x(if local { e } else { SPAN - e });
        let s = if local == nine { st.side } else { -st.side };
        let key = direction_sign(b, upper, local);
        let line = if local { GOLD } else { BLUE };
        let pillar = level_sign(b, upper, local);
        let mut boards = labels.clone();
        boards.korail = false;
        boards.warning = None;
        boards.far_header = key;
        boards.header = key;
        if local != nine {
            boards.operator = key;
        }
        // Eight-car gate banks, but only the six occupied cars open.
        let own = local == nine;
        let positions = if own { &positions } else { &across_all };
        let reserve = st.half >= 81. && (if own { t.count } else { other_train.count }) == 6.;
        let split = if reserve { 60. } else { st.half };
        let row = (through || !player || !own).then(|| Gates::new(b));
        station_doors(
            b,
            &boards,
            positions,
            edge,
            s,
            f,
            width,
            line as f64,
            st.d - split,
            st.d + split,
            row.as_ref().map(Gates::both).or(doors.map(|d| d.0)),
            None,
        );
        if let Some(row) = row {
            row.keep(b, positions, edge, f);
        }
        if reserve {
            for o in [-1., 1.] {
                let mut unused: Vec<f64> = if own { gates(1).into_iter().map(|dz| st.d + o * 70. - dz).collect() } else { across(st.d + o * 70., 1) };
                unused.sort_by(f64::total_cmp);
                station_doors(
                    b,
                    &boards,
                    &unused,
                    edge,
                    s,
                    f,
                    width,
                    line as f64,
                    if o < 0. { a } else { st.d + 60. },
                    if o < 0. { st.d - 60. } else { z },
                    None,
                    None,
                );
            }
        }
        let q = edge + s * 0.18;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(q - s * 0.12, f + 2.948), P(q - s * 0.12, ceiling), P(q + s * 0.12, ceiling), P(q + s * 0.12, f + 2.948)],
            0xb1b4b4,
            1.,
            3.2,
        );
        b.sweep(Mat::STRIP, a, z, &[P(q + s * 0.13, f + 2.91), P(q + s * 0.13, f + 2.998)], 0xfff9e8, 1., 3.2);
        for i in js::range(0., 4.) {
            let h = f + 2.25 + i * 0.024;
            b.sweep(Mat::RUBBER, a, z, &[P(q + s * 0.127, h), P(q + s * 0.127, h + 0.012)], 0x282b30, 1., 3.2);
        }
        if upper {
            b.sweep(
                Mat::LIGHT,
                a,
                z,
                &[
                    P(q + s * 0.14, f + 3.),
                    P(q + s * 0.24, f + 3.48),
                    P(q + s * 0.44, f + 3.82),
                    P(q + s * 0.74, f + 4.09),
                    P(q + s * 1.14, ceiling),
                ],
                tint(IVORY, 0.62),
                1.,
                3.2,
            );
        }
        b.sweep(Mat::RIBS, a, z, &[P(edge + s * 2.95, f + 0.01), P(edge + s * 3.23, f + 0.01)], 0xedd188, 0.3, 3.2);
        for &d in positions {
            door_studs(b, d, &|u| edge + s * u, f, false, 0xffd048);
            if local && upper {
                for i in js::range(0., 4.) {
                    let q = d + i * 0.47 - 0.7;
                    let line = [P(edge + s * 1.125, f + SHEET + 0.004), P(edge + s * 3.235, f + SHEET + 0.004)];
                    b.sweep(Mat::PAINT, q - 0.0275, q + 0.0275, &line, if i == 3. { 0x279663 } else { 0xc24242 }, 1., 1.8);
                }
            }
        }
        let detail = if local { Default::default() } else { arex };
        let centre = detail.base_height.map_or(0.09, |h| h / 2.);
        let post = detail.post_color.or(survey.post_color).unwrap_or(0xbfc2c1);
        let base = detail.base.or(survey.base).unwrap_or(0x33363a);
        for i in js::range_to(-((st.half - 4.) / 7.5).floor(), ((st.half - 4.) / 7.5).floor()) {
            let d = at(i * 7.5);
            let u = if local { 5.94 } else { 14.96 };
            // Broad columns in grey sheet metal.
            b.pole(Mat::PAINT, d, x(u), (ceiling + f) / 2., 0.7, ceiling - f, tint(post, 0.92));
            b.pole(Mat::RUBBER, d, x(u), f + centre, 0.72, detail.base_height.unwrap_or(0.175), base);
            // Dark stone laid across the pale floor from the column to about a metre
            // before the doors, on both levels: photos 18824, 26799 and 29521. The
            // width of 0.44 m is read against the column.
            let band = [P(edge + s * 1.1, f + 0.005), P(x(u) - s * 0.7, f + 0.005)];
            b.sweep(PAVING, d - 0.22, d + 0.22, &band, 0x5d5f60, PAVING_PITCH, 1.8);
            // Sheets from the board to the rails take the place of the plates (227).
            let dressed = dressed(upper, i);
            if !dressed {
                let q = x(u) - s * 0.711;
                let tall = if local { 0.875 } else { 0.9625 };
                b.box_(Mat::BASE, d, q, f + 1.81, 0.045, tall + 0.005, 0.71, 0x282b2f);
                b.face(pillar, d, q - s * 0.025, f + 1.81, 0.7, tall, -s * HALF, 0xffffff, 0.);
            }
            if upper && local {
                super::stations::k9_survey::gimpo_column(b, i, d, x(u), s, f, !dressed);
            }
            if !upper && !local && i == 1. {
                super::stations::ka_survey::rescue_case(b, d + 1.4, x(u), -s, f);
            }
            let rows: &[f64] = if upper { &[1.62, 3.63] } else { &[5.86] };
            for &offset in rows {
                // The row over the stone gives way to the escalators.
                if offset > 5. && above.iter().any(|h| i * 7.5 > h[0] - 2.7 && i * 7.5 < h[1] + 2.7) {
                    continue;
                }
                b.box_(Mat::LIGHT, d, edge + s * offset, ceiling - 0.061, 0.37, 0.115, 4.92, GREY);
                b.box_(Mat::STRIP, d, edge + s * offset, ceiling - 0.131, 0.27, 0.035, 4.75, 0xfff8e8);
            }
            if !upper {
                // Square panels and short cross lights take turns over the doors on
                // B4: photos 18824 and 41324. Their spacing is an estimate.
                let u = edge + s * 2.45;
                b.box_(Mat::LIGHT, d - 1.875, u, ceiling - 0.02, 1.26, 0.04, 1.26, 0x9a9c9c);
                for o in [-0.305, 0.305] {
                    b.box_(Mat::STRIP, d - 1.875, u + o, ceiling - 0.045, 0.58, 0.02, 1.2, 0xf6f8fb);
                }
                b.box_(Mat::LIGHT, d + 1.875, u, ceiling - 0.035, 1.34, 0.07, 0.24, GREY);
                b.box_(Mat::STRIP, d + 1.875, u, ceiling - 0.078, 1.27, 0.02, 0.17, 0xfff8e8);
            }
            if i % 2. == 0. {
                let y = f + 2.56;
                b.box_(Mat::RUBBER, d, edge + s * 2.86, y, 2.86, 0.525, 0.167, 0x252931);
                for o in [-1., 1.] {
                    b.box_(Mat::STEEL, d, edge + s * 2.86 + o * 0.96, (ceiling + y) / 2., 0.035, ceiling - y, 0.04, GREY);
                    b.face(key, d + o * 0.089, edge + s * 2.86, y, 2.79, 0.46, if o == 1. { PI } else { 0. }, 0xffffff, 0.);
                }
            }
        }
    }
    // Centre aisle lights and individual stools clear of stairs and lift.
    let limit = js::floor((st.half - 4.) / 7.5);
    for i in js::range(-limit, limit + 1.) {
        let east = i * 7.5;
        if js::abs(east + 56.25) < 4. || taken.iter().any(|t| east > t[0] - 2. && east < t[1] + 2.) {
            continue;
        }
        for o in [-1., 1.] {
            let u = x(mid + o * 2.14);
            b.box_(Mat::LIGHT, at(east), u, ceiling - 0.033, 3.54, 0.066, 0.358, GREY);
            for k in [-1., 1.] {
                b.box_(Mat::STRIP, at(east + 0.071 * k), u, ceiling - 0.073, 3.42, 0.023, 0.092, 0xfffef6);
            }
        }
        if !upper && js::abs(i) == 2. {
            for off in [-0.53, 0.53] {
                for q in [12.32, 13.25] {
                    b.box_(Mat::GRANITE, at(east + off), x(q), f + 0.213, 0.508, 0.426, 0.519, 0xb3aba0);
                    b.box_(Mat::PAINT, at(east + off), x(q), f + 0.447, 0.53, 0.042, 0.542, 0x85573e);
                }
            }
            b.pole(Mat::RED, at(east + 0.68), x(14.96), f + 0.294, 0.106, 0.524, 0xc02120);
            b.box_(Mat::RUBBER, at(east + 0.68), x(14.96), f + 0.579, 0.193, 0.052, 0.087, 0x342f2b);
        }
    }
    banks(&place, upper, ceiling - f);
    guides(&place, upper, ceiling - f);
    signs(&place, upper, ceiling - f);
    if upper {
        passage(&place, st);
        concourse(&place, labels);
    }
    let lift = at(-56.25);
    b.box_(Mat::STEEL, lift, x(mid), 0.5 * (f + ceiling), 5.23, ceiling - f, 4.97, GREY);
    for o in [-1., 1.] {
        b.box_(Mat::GLASS, lift, x(mid + o * 2.63), f + 1.2, 0.052, 2.32, 4.4, 0x5d737e);
        for k in [-1., 1.] {
            b.box_(Mat::BASE, lift + k * 0.47, x(mid + o * 2.67), f + 1.11, 0.045, 2.19, 0.92, 0xbcbfbf);
        }
    }
    // Portal walls close off the passenger spaces, leaving the live running
    // roads unobstructed through both ends of the station.
    for east in ends {
        let d = at(east);
        if upper && east < 0. {
            // Open to the gates and the way to Line 5.
            for o in [-1., 1.] {
                let (from, to) = (PASSAGE, mid - e);
                b.box_(Mat::CEMENT, d, x(mid + o * (from + to) / 2.), roof / 2., to - from, roof, 0.25, 0xb1afab);
            }
            b.box_(Mat::BASE, d, x(mid), (f + CEILING + roof) / 2., 2. * PASSAGE, roof - f - CEILING, 0.25, 0xc4c7c6);
        } else {
            b.box_(Mat::CEMENT, d, x(mid), roof / 2., SPAN - 2. * e, roof, 0.25, 0xb1afab);
        }
        for u in [left - 0.3, right + 0.3] {
            b.box_(Mat::CEMENT, d, x(u), 2.77, 1.55, 6.55, 0.25, 0x8d8c89);
        }
        if upper {
            b.box_(Mat::CEMENT, d, x(SPARE / 2.), roof / 2., -SPARE - 2. * e, roof, 0.25, 0x797c7a);
        }
        let roads: &[f64] = if upper { &[0., SPAN, SPARE] } else { &[0., SPAN] };
        for &u in roads {
            b.box_(Mat::CEMENT, d, x(u), 5.42, 4.64, 0.8, 0.25, 0x797b78);
            if player && x(u) == 0. {
                continue;
            }
            if u == SPARE {
                b.box_(Mat::RUBBER, d, x(u), 2.3, e * 2., 5.45, 0.18, 0x0f1316);
            } else {
                stub(&place, east, x(u));
            }
        }
    }
}
/// The mouth of a tunnel out of which the trains of another road come. The
/// line itself is not drawn, so it ends in the dark.
fn stub(p: &Place, east: f64, x: f64) {
    let (b, side) = (p.b, js::sign(east));
    let [a, z] = p.span(if side > 0. { [east, east + STUB] } else { [east - STUB, east] });
    let wall = [P(x - 2.05, -0.42), P(x - 2.05, 5.02), P(x + 2.05, 5.02), P(x + 2.05, -0.42), P(x - 2.05, -0.42)];
    b.sweep(Mat::CEMENT, a, z, &wall, 0x54565a, 1., 3.2);
    for o in [-0.751, 0.751] {
        b.sweep(Mat::STEEL, a, z, &[P(x + o - 0.034, -0.16), P(x + o - 0.034, 0.), P(x + o + 0.034, 0.), P(x + o + 0.034, -0.16)], 0x7d6453, 1., 3.2);
    }
    b.box_(Mat::RUBBER, p.at(east + side * STUB), x, 2.3, 4.2, 5.5, 0.18, 0x08090b);
}

/// Joints of the metal ceiling over the stone, and the square air grilles
/// between the lamps (photos 227, 4160 and 29522). The sizes are estimates.
fn panels(p: &Place, [from, to]: [f64; 2], over: f64, upper: bool) {
    let y = [over - 0.006, over + 0.004];
    for u in [-3.6, -1.2, 1.2, 3.6] {
        p.block(Mat::RUBBER, [from, to], u, 0.012, y, 0x8d8f8e);
    }
    for east in js::upto(js::ceil(from / 1.25) * 1.25, to, 1.25) {
        p.block(Mat::RUBBER, [east - 0.006, east + 0.006], 0., 7.2, y, 0x8d8f8e);
    }
    for east in js::upto(js::ceil((from + 0.4) / 3.75) * 3.75 + if upper { 1.875 } else { 0. }, to - 0.4, 3.75) {
        for u in [-0.01, 2.99, -3.01] {
            let at = |t: f64| [east - t, east + t];
            p.block(Mat::PAINT, at(0.3), u, 0.6, [over - 0.022, over - 0.002], 0xc9cbca);
            for k in 0..5 {
                let e = east + (f64::from(k) - 2.) * 0.1;
                p.block(Mat::RUBBER, [e - 0.02, e + 0.02], u, 0.5, [over - 0.027, over - 0.02], 0x4a4d4e);
            }
        }
    }
}
