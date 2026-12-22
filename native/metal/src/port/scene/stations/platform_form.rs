//! src/scene/stations/platform-form.ts
use crate::canvas::{Pen, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_finish::{PAVING, PAVING_PITCH, Wall};
use crate::scene::station_survey::Lights;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

// Ceilings, floors and wall bases that set a station apart from the shared
// flat room. Heights are above the platform, estimated from photographs
// against 2.1 m screen-door leaves. Sources in docs/seoul-platform-form.md.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Ceiling {
    Flat,
    Gable,
    Raised,
    Vault,
    Scoop,
    Cove,
    Cavern,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Outer {
    Curve,
    Joints,
    Lines,
}
/// Patterned stone laid over the paving.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Floor {
    Checker,
    Fan,
    Patch,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    pub ceiling: Option<Ceiling>,
    pub panel: Option<u32>,
    pub inner: Option<u32>,
    pub floor: Option<Floor>,
    pub dado: Option<u32>,
    pub dado_height: f64,
    pub cones: bool,
    pub height: f64,
    pub stripe: Option<u32>,
    pub upper: Option<u32>,
    pub skirt: Option<u32>,
    pub pier: Option<u32>,
    pub pier_low: Option<u32>,
    pub round_piers: bool,
    pub outer: Option<Outer>,
    pub outer_top: Option<u32>,
    /// Hoop round the top of the columns.
    pub band: Option<u32>,
}
impl Default for Form {
    fn default() -> Self {
        Self {
            ceiling: None,
            panel: None,
            inner: None,
            floor: None,
            dado: None,
            dado_height: 1.1,
            cones: false,
            height: 3.3,
            stripe: None,
            upper: None,
            skirt: None,
            pier: None,
            pier_low: None,
            round_piers: false,
            outer: None,
            outer_top: None,
            band: None,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Row<'a> {
    route: &'a str,
    #[serde(borrow)]
    ids: Vec<&'a str>,
    ceiling: Option<Ceiling>,
    panel: Option<&'a str>,
    inner: Option<&'a str>,
    floor: Option<Floor>,
    dado: Option<&'a str>,
    dado_height: Option<f64>,
    lamps: Option<&'a str>,
    height: Option<f64>,
    stripe: Option<&'a str>,
    upper: Option<&'a str>,
    skirt: Option<&'a str>,
    pier: Option<&'a str>,
    pier_low: Option<&'a str>,
    pier_shape: Option<&'a str>,
    outer: Option<Outer>,
    outer_top: Option<&'a str>,
    band: Option<&'a str>,
}
// Several rows may describe one station. Later ones add to it.
static FORMS: LazyLock<HashMap<(&str, &str), Form>> = LazyLock::new(|| {
    let rows: Vec<Row<'static>> = serde_json::from_str(include_str!("../../../../../../src/seoul/platform-form.json")).unwrap();
    let hex = |s: Option<&str>| s.map(|s| u32::from_str_radix(&s[1..], 16).unwrap());
    let mut forms = HashMap::<_, Form>::new();
    for r in rows {
        for id in r.ids {
            let p = forms.entry((r.route, id)).or_default();
            p.ceiling = r.ceiling.or(p.ceiling);
            p.panel = hex(r.panel).or(p.panel);
            p.inner = hex(r.inner).or(p.inner);
            p.floor = r.floor.or(p.floor);
            p.dado = hex(r.dado).or(p.dado);
            p.dado_height = r.dado_height.unwrap_or(p.dado_height);
            p.cones |= r.lamps == Some("cone");
            p.height = r.height.unwrap_or(p.height);
            p.stripe = hex(r.stripe).or(p.stripe);
            p.upper = hex(r.upper).or(p.upper);
            p.skirt = hex(r.skirt).or(p.skirt);
            p.pier = hex(r.pier).or(p.pier);
            p.pier_low = hex(r.pier_low).or(p.pier_low);
            p.round_piers |= r.pier_shape == Some("round");
            p.outer = r.outer.or(p.outer);
            p.outer_top = hex(r.outer_top).or(p.outer_top);
            p.band = hex(r.band).or(p.band);
        }
    }
    forms
});
/// Branch trains to Macheon share the platforms of Line 5.
pub fn platform_form(route: &str, id: &str) -> Option<Form> {
    FORMS.get(&(if route == "K5M" { "K5" } else { route }, id)).copied()
}

impl Floor {
    fn name(self) -> &'static str {
        match self {
            Floor::Checker => "floor-checker",
            Floor::Fan => "floor-fan",
            Floor::Patch => "floor-patch",
        }
    }
    fn material(self) -> Mat {
        mat(self.name())
    }
    /// Repeat in metres: 0.4 m black and white stones, fans of small setts
    /// 0.6 m across, 0.3 m clay tiles with odd patches.
    fn pitch(self) -> f64 {
        match self {
            Floor::Checker => 1.6,
            Floor::Fan => 1.2,
            Floor::Patch => 4.8,
        }
    }
    fn roughness(self) -> f64 {
        match self {
            Floor::Checker => 0.28,
            Floor::Fan => 0.7,
            Floor::Patch => 0.45,
        }
    }
}
fn checker(c: &Pen) {
    c.set_fill_style(css("#77746f"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..4 {
        for j in 0..4 {
            c.set_fill_style(css(if (i + j) % 2 == 1 { "#26262a" } else { "#eeeeea" }));
            c.fill_rect(i as f64 * 128. + 1., j as f64 * 128. + 1., 126., 126.);
        }
    }
}
fn fans(c: &Pen) {
    const R: f64 = 128.;
    let tones = ["#a98d89", "#b29791", "#9f8582", "#ad8f88"].map(css);
    c.set_line_width(2.);
    c.set_stroke_style(css("#75615e"));
    // Rows overlap downwards, so every fan hides the foot of the last row.
    for row in -2..10_i32 {
        for col in -1..3_i32 {
            let x = col as f64 * 2. * R + if row & 1 == 1 { R } else { 0. };
            let y = row as f64 * R / 2.;
            for ring in 0..4 {
                let radius = R * (4 - ring) as f64 / 4.;
                c.set_fill_style(tones[((ring * 3 + (row & 7) + (col & 1)) % 4) as usize]);
                c.begin_path();
                c.arc(x, y, radius, 0., 2. * PI);
                c.fill();
                c.stroke();
                let n = [20., 15., 10., 5.][ring as usize];
                for k in js::range_to(0., n) {
                    let t = PI * k / n;
                    c.begin_path();
                    c.move_to(x + radius * js::cos(t), y - radius * js::sin(t));
                    c.line_to(x + (radius - R / 4.) * js::cos(t), y - (radius - R / 4.) * js::sin(t));
                    c.stroke();
                }
            }
        }
    }
}
fn patches(c: &Pen, rng: &Random) {
    // Column, row, width, height.
    let odd = [
        ([2, 3, 4, 3], "#7f7f5c"),
        ([10, 9, 4, 2], "#7d8488"),
        ([13, 2, 2, 2], "#c9b4a0"),
        ([6, 13, 2, 1], "#ddd8cd"),
    ];
    let clay = ["#b18c78", "#aa8571", "#b8937e"];
    c.set_fill_style(css("#66564c"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..16 {
        for j in 0..16 {
            let patch = odd.iter().find(|([x, y, w, h], _)| (*x..x + w).contains(&i) && (*y..y + h).contains(&j));
            let base = match patch {
                Some((_, color)) => color,
                None if j == 7 => "#d9d5cb",
                None => clay[(rng.next() * 3.) as usize],
            };
            c.set_fill_style(css(base));
            c.fill_rect(i as f64 * 32. + 1., j as f64 * 32. + 1., 30., 30.);
        }
    }
}
struct Installed<const KIND: u8>;
/// Install one of the patterned floors on first use.
pub fn form_materials(kit: &Surfaces, floor: Floor) {
    fn install<const KIND: u8>(kit: &Surfaces, floor: Floor) {
        kit.memo.peek(|| {
            let map = canvas_map(512., 512., |c, w, h| {
                let rng = random(552.);
                match floor {
                    Floor::Checker => checker(c),
                    Floor::Fan => fans(c),
                    Floor::Patch => patches(c, &rng),
                }
                for n in 0..4200 {
                    c.set_fill_style(css(if n % 2 == 1 { "#8884" } else { "#5553" }));
                    let (x, y) = (rng.next() * w, rng.next() * h);
                    c.fill_rect(x, y, 1.6, 1.6);
                }
            });
            kit.set(floor.name(), Material { map: Some(Arc::new(map.repeating())), roughness: floor.roughness(), ..Material::standard() });
            Installed::<KIND>
        });
    }
    match floor {
        Floor::Checker => install::<0>(kit, floor),
        Floor::Fan => install::<1>(kit, floor),
        Floor::Patch => install::<2>(kit, floor),
    }
}

pub struct Room<'a> {
    pub a: f64,
    pub z: f64,
    pub f: f64,
    pub y: f64,
    pub d: f64,
    pub wall: f64,
    pub far_wall: f64,
    pub gap: f64,
    pub aprons: &'a [Apron],
    pub side: f64,
    pub ceiling: u32,
    pub lights: Option<Lights>,
    /// Distance, lateral position and width.
    pub stairs: [f64; 3],
}

/// Part of a profile between two offsets, cut on the straight pieces.
fn clip(points: &[ProfilePoint], lo: f64, hi: f64) -> Vec<ProfilePoint> {
    let mut out = vec![];
    for (i, &p) in points.iter().enumerate() {
        if p[0] >= lo && p[0] <= hi {
            out.push(p);
        }
        let Some(q) = points.get(i + 1) else { break };
        let cuts = if q[0] < p[0] { [hi, lo] } else { [lo, hi] };
        for x in cuts.into_iter().filter(|x| (p[0] - x) * (q[0] - x) < 0.) {
            let t = (x - p[0]) / (q[0] - p[0]);
            out.push(P3(x, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t));
        }
    }
    out
}

/// Underside of the ceiling beside the doors, where monitors hang.
pub fn edge_ceiling(form: Option<&Form>, island: bool, f: f64, y: f64) -> f64 {
    let Some((form, ceiling)) = form.and_then(|p| Some((p, p.ceiling?))) else { return y };
    match ceiling {
        Ceiling::Cavern => y,
        Ceiling::Flat => f + form.height,
        Ceiling::Cove => f + form.height + 0.35,
        _ if !island => f + form.height + 0.35,
        Ceiling::Scoop => f + form.height + 0.32,
        _ => f + form.height,
    }
}

const COOL: u32 = 0xe8f0ff;
/// Draws the ceiling and its lights. The caller keeps the slab above.
pub fn form_ceiling(b: &Batch, form: &Form, r: &Room) {
    let Some(ceiling) = form.ceiling else { return };
    let &Room { a, z, f, y, .. } = r;
    let aisle = form.height;
    let panel = form.panel.unwrap_or(r.ceiling);
    let inner = form.inner.unwrap_or(panel);
    let lamps = |step: f64, lamp: &dyn Fn(f64)| {
        for d in js::upto(r.d - js::floor((r.d - a - 1.) / step) * step, z - 1., step) {
            lamp(d);
        }
    };
    // Leave the well open where the stairs climb through the ceiling.
    let [foot, sx, width] = r.stairs;
    let well = [foot - 0.3, foot + 9.4];
    let lo = sx - width / 2. - 0.1;
    let hi = sx + width / 2. + 0.1;
    let in_well = |d: f64, x: f64, m: f64| d > well[0] - m && d < well[1] + m && x > lo - 0.2 && x < hi + 0.2;
    let plane = |points: &[ProfilePoint], color: u32| {
        let span = |u: f64, v: f64, p: &[ProfilePoint]| {
            if p.len() > 1 {
                b.sweep(Mat::BASE, u, v, p, color, 1., 4.2);
            }
        };
        if points.iter().all(|p| p[0] < lo) || points.iter().all(|p| p[0] > hi) {
            return span(a, z, points);
        }
        span(a, well[0], points);
        span(well[1], z, points);
        span(well[0], well[1], &clip(points, -99., lo));
        span(well[0], well[1], &clip(points, hi, 99.));
    };
    let seams = |points: &[ProfilePoint], step: f64| {
        // One joint across the panels at every bay, a hand's breadth of shadow.
        let joint: Vec<_> = points.iter().map(|p| P(p[0], p[1] - 0.006)).collect();
        for d in js::upto(a + step, z, step) {
            if !points.iter().any(|p| in_well(d, p[0], 0.)) {
                b.sweep(Mat::BASE, d - 0.012, d + 0.012, &joint, 0x6f6c66, 1., 3.2);
            }
        }
    };
    if ceiling == Ceiling::Cavern {
        let mid = r.gap / 2.;
        let half = (r.far_wall - r.wall) / 2.;
        let arch: Vec<_> = (0..=18)
            .map(|i| {
                let t = PI * i as f64 / 18.;
                P3(mid - half * js::cos(t), f + 2.75 + (y + 0.1 - f - 2.75) * js::pow(js::sin(t), 0.8), 0.72 + 0.3 * js::sin(t))
            })
            .collect();
        plane(&arch, panel);
        seams(&arch, 5.6);
        // Bent tube masts stand on a kerb between the tracks and reach over both.
        let kerb = [P(mid - 0.3, -0.4), P(mid - 0.3, 0.12), P(mid + 0.3, 0.12), P(mid + 0.3, -0.4)];
        b.sweep(Mat::CEMENT, a, z, &kerb, 0x8f8f8b, 2., 3.2);
        lamps(5.6, &|d| {
            b.pole(Mat::STEEL, d, mid, 2.36, 0.075, 4.5, 0x7c7f80);
            b.pole(Mat::STEEL, d, mid, 0.16, 0.16, 0.08, 0x6d7071);
            for o in [-1., 1.] {
                let p = |t: f64| b.coord(d, mid + o * 0.62 * (1. - js::cos(t)), 4.6 + 0.62 * js::sin(t));
                for i in [0., 1., 2.] {
                    b.rod(Mat::STEEL, p(PI / 6. * i), p(PI / 6. * (i + 1.)), 0.055, 0x7c7f80, 0.);
                }
                b.rod(Mat::STEEL, b.coord(d, mid + o * 0.62, 5.22), b.coord(d, mid + o * (mid - 0.1), 5.22), 0.055, 0x7c7f80, 0.);
            }
        });
        // Twin lamps follow both platform edges.
        for &Apron { left, right, .. } in r.aprons {
            let edge = if (left + right) / 2. < mid { right - 0.55 } else { left + 0.55 };
            lamps(2.8, &|d| {
                b.box_(Mat::STEEL, d, edge, f + 4.02, 0.34, 0.1, 2.7, 0x8a8d8e);
                b.box_(Mat::LAMP, d, edge, f + 3.955, 0.27, 0.03, 2.6, COOL);
            });
        }
        return;
    }
    for &Apron { left, right, .. } in r.aprons {
        let mid = (left + right) / 2.;
        let w = right - left;
        let centre = r.side > 0.;
        // The nearer end of a side platform faces its own track.
        let s = if mid < r.gap / 2. { 1. } else { -1. };
        let (edge, back) = if s > 0. { (right, left) } else { (left, right) };
        let slats = |x: f64, h: f64| {
            b.sweep(Mat::STEEL, a, z, &[P(x - 0.16, h), P(x - 0.16, h + 0.09), P(x + 0.16, h + 0.09), P(x + 0.16, h)], 0x9a9c9c, 1., 3.2);
            lamps(2.8, &|d| b.box_(Mat::LAMP, d, x, h + 0.01, 0.21, 0.045, 2.66, COOL));
        };
        if ceiling == Ceiling::Flat {
            let h = f + aisle;
            let mut p = [P(left + 0.05, h), P(right - 0.05, h)];
            if !centre {
                p[(s < 0.) as usize][0] = back;
            }
            plane(&p, panel);
            seams(&p, 2.4);
            let ends = |inset: f64| if centre { vec![left + inset, right - inset] } else { vec![edge - s * inset] };
            for x in ends(0.05) {
                b.sweep(Mat::BASE, a, z, &[P3(x, y + 0.2, 0.7), P3(x, h, 0.95)], panel, 1., 4.2);
            }
            for x in ends(0.62) {
                slats(x, h - 0.12);
            }
            // Fixtures over the walkway, clear of the columns and stairs.
            let rows = if centre { vec![left + w * 0.33, mid, right - w * 0.33] } else { vec![back + s * w * 0.38] };
            for x in rows {
                lamps(2.8, &|d| {
                    if in_well(d, x, 0.7) {
                        return;
                    }
                    let (u, v) = match r.lights.unwrap_or(Lights::Line) {
                        Lights::Disc => {
                            b.pole(Mat::STEEL, d, x, h - 0.008, 0.18, 0.03, 0xc9cac8);
                            b.pole(Mat::LAMP, d, x, h - 0.022, 0.15, 0.025, COOL);
                            return;
                        }
                        Lights::Panel => (0.58, 0.58),
                        Lights::Cross => (1.24, 0.2),
                        Lights::Line => (0.2, 1.24),
                    };
                    b.box_(Mat::STEEL, d, x, h - 0.02, u + 0.09, 0.05, v + 0.09, 0xc3c4c2);
                    b.box_(Mat::LAMP, d, x, h - 0.036, u, 0.03, v, COOL);
                });
            }
            continue;
        }
        if !centre || ceiling == Ceiling::Cove {
            // The rear wall turns into the ceiling in a quarter ellipse.
            let reach = js::min(2.6, w * 0.5);
            let mut points: Vec<_> = (0..=10)
                .map(|i| {
                    let t = PI / 2. * i as f64 / 10.;
                    P3(back + s * reach * (1. - js::cos(t)), f + 2.75 + (aisle + 0.35 - 2.75) * js::sin(t), 0.78 + 0.24 * js::sin(t))
                })
                .collect();
            points.push(P(edge - s * 0.05, f + aisle + 0.35));
            plane(&points, panel);
            seams(&points, 1.4);
            b.sweep(Mat::BASE, a, z, &[P(edge - s * 0.05, f + aisle + 0.35), P(edge - s * 0.05, y + 0.2)], panel, 1., 4.2);
            slats(edge - s * 0.62, f + aisle + 0.23);
            lamps(2.8, &|d| {
                if in_well(d, back + s * reach, 0.7) {
                    return;
                }
                b.box_(Mat::STEEL, d, back + s * reach, f + aisle + 0.31, 0.36, 0.08, 1.34, 0x8a8d8e);
                b.box_(Mat::LAMP, d, back + s * reach, f + aisle + 0.255, 0.28, 0.03, 1.24, COOL);
            });
            continue;
        }
        // Islands keep a low flat ceiling beside both rows of doors. It reaches
        // past the columns, 2.5 m from the edge, so none stands in the raised bay.
        let scoop = ceiling == Ceiling::Scoop;
        let strip = if scoop { js::min(2.7, w * 0.31) } else { js::min(3.06, w * 0.355) };
        let l = left + strip;
        let q = right - strip;
        let h = f + aisle;
        for (o, e, i) in [(-1., left, l), (1., right, q)] {
            let top = if scoop { h + 0.32 } else { h };
            b.sweep(Mat::BASE, a, z, &[P3(e - o * 0.05, y + 0.2, 0.7), P3(e - o * 0.05, top, 0.9)], panel, 1., 4.2);
            if !scoop {
                plane(&[P(e - o * 0.05, h), P(i, h)], if ceiling == Ceiling::Raised { 0xd3d1cb } else { panel });
            }
            slats(e - o * 0.62, top - 0.12);
        }
        let sides = [(-1., l), (1., q)];
        match ceiling {
            Ceiling::Gable => {
                let rise = js::min(1.2, (q - l) * 0.42);
                for (o, e) in sides {
                    let p = [P3(e, h, 0.6), P3(e, h + 0.22, 0.82), P3(mid, h + 0.22 + rise, 1.05)];
                    plane(&p, inner);
                    seams(&p[1..], 2.8);
                    b.sweep(Mat::STEEL, a, z, &[P(e - o * 0.28, h + 0.02), P(e - o * 0.05, h - 0.03), P(e, h + 0.06)], 0xc2c5c3, 1., 3.2);
                    // Tubes climb the slope, end to end, between the ribs.
                    lamps(2.8, &|d| {
                        for (u, v) in [(0.12, 0.45), (0.53, 0.86)] {
                            let at = |t: f64| b.coord(d + 1.4, e + (mid - e) * t, h + 0.22 + rise * t - 0.07);
                            b.rod(Mat::LAMP, at(u), at(v), 0.03, 0xeef2ff, 0.17);
                        }
                    });
                }
                b.sweep(Mat::STEEL, a, z, &[P(mid - 0.16, h + rise + 0.13), P(mid, h + rise + 0.04), P(mid + 0.16, h + rise + 0.13)], 0xd6d7d3, 1., 3.2);
            }
            Ceiling::Raised | Ceiling::Vault => {
                let vault = ceiling == Ceiling::Vault;
                let half = (q - l) / 2.;
                let flat = if vault { 0. } else { half * 0.34 };
                let top = js::min(1.35, half * 0.92);
                // Hidden tubes behind the lip wash the curve from below.
                for (o, e) in sides {
                    let lip = [P3(e, h, 0.9), P(e - o * 0.02, h - 0.09), P(e - o * 0.34, h - 0.05), P(e - o * 0.34, h + 0.14)];
                    b.sweep(Mat::STEEL, a, z, &lip, if vault { 0x8b8a86 } else { 0xb1ada4 }, 1., 3.2);
                    let tube = [P(e - o * 0.12, h + 0.12), P(e - o * 0.3, h + 0.12)];
                    b.sweep(Mat::STRIP, a, z, &tube, if vault { 0xfff1d6 } else { 0xffe58c }, 1., 3.2);
                }
                let points: Vec<_> = (0..=16)
                    .map(|i| {
                        let u = i as f64 / 8. - 1.;
                        let x = js::abs(u);
                        let reach = x * half;
                        let rise = if reach <= flat {
                            1.
                        } else {
                            js::sqrt(js::max(0., 1. - js::pow((reach - flat) / (half - flat), 2.)))
                        };
                        P3(mid + u * half, h + 0.05 + top * rise, if vault { 0.75 + 0.55 * x } else { 0.95 + 0.75 * x })
                    })
                    .collect();
                plane(&points, inner);
                seams(&points, if vault { 1.4 } else { 2.8 });
                if vault {
                    lamps(2.8, &|d| {
                        for x in [(left + l) / 2. + 0.5, (right + q) / 2. - 0.5] {
                            b.box_(Mat::LAMP, d, x, h - 0.012, 0.24, 0.03, 1.22, COOL);
                        }
                    });
                } else {
                    lamps(2.8, &|d| {
                        for x in [left + 1.5, l - 0.38, q + 0.38, right - 1.5] {
                            b.pole(Mat::STEEL, d, x, h - 0.008, 0.13, 0.03, 0xdadad6);
                            b.pole(Mat::LAMP, d, x, h - 0.02, 0.1, 0.025, 0xfff8ea);
                        }
                        for x in [mid - 0.42, mid + 0.42] {
                            b.pole(Mat::LAMP, d + 1.4, x, h + top + 0.035, 0.07, 0.025, 0xfff3cf);
                        }
                    });
                }
                if form.cones {
                    for d in js::upto(r.d - js::floor((r.d - a - 6.) / 16.8) * 16.8 + 8.4, z - 3., 16.8) {
                        shade(b, d, mid, h + 0.02);
                    }
                }
            }
            _ => {
                // The middle soffit hangs lower and rolls up into the aisles.
                let low = h - 0.12;
                let mut points = vec![P(left + 0.05, h + 0.32)];
                for (o, e) in sides {
                    let curve = (0..=8).map(|i| {
                        let t = PI / 2. * i as f64 / 8.;
                        P3(e + o * (1.05 * js::cos(t)), low + 0.44 * (1. - js::sin(t)), 1.05 - 0.35 * js::sin(t))
                    });
                    if o < 0. { points.extend(curve) } else { points.extend(curve.rev()) }
                }
                points.push(P(right - 0.05, h + 0.32));
                plane(&points, panel);
                seams(&points, 1.4);
                lamps(2.8, &|d| b.box_(Mat::LAMP, d, mid, low - 0.015, 0.24, 0.03, 1.5, COOL));
            }
        }
    }
}

/// Large cone hung in the raised bay, matt grey outside, crimson inside.
fn shade(b: &Batch, d: f64, x: f64, y: f64) {
    let n = 24.;
    let top = y + 1.02;
    let at = |t: f64, r: f64, h: f64| b.coord(d + r * js::cos(t), x + r * js::sin(t), h);
    for i in js::upto(0., n, 1.) {
        let t = 2. * PI * i / n;
        let u = 2. * PI * (i + 1.) / n;
        let g = 0.55 + 0.12 * js::cos(t - 1.);
        b.quad(Mat::BASE, at(t, 0.98, y), at(u, 0.98, y), at(u, 0.5, top), at(t, 0.5, top), rgb(g, g * 0.95, g * 0.86), 1.);
        b.quad(Mat::LIGHT, at(t, 0.9, y + 0.03), at(u, 0.9, y + 0.03), at(u, 0.3, y + 0.32), at(t, 0.3, y + 0.32), 0xb3243c, 1.);
        b.quad(Mat::BASE, at(t, 0.98, y), at(u, 0.98, y), at(u, 0.9, y + 0.03), at(t, 0.9, y + 0.03), 0xd8d3c6, 1.);
    }
    b.pole(Mat::LAMP, d, x, y + 0.3, 0.3, 0.04, 0xffd9c8);
    b.pole(Mat::STEEL, d, x, top + 0.2, 0.02, 0.4, 0x8a8c8b);
}

/// Stone base along the wall, up to a handrail. Name boards sit above it.
pub fn form_dado(b: &Batch, form: &Form, a: f64, z: f64, x: f64, s: f64, f: f64) {
    // Tiles above the line-coloured band can differ from those below it.
    if let Some(upper) = form.upper {
        let wall = Wall::Square;
        b.sweep(wall.material(), a, z, &[P(x + s * 0.006, 2.77), P(x + s * 0.006, f + form.height + 0.4)], upper, wall.pitch(), 1.6);
    }
    let Some(dado) = form.dado else { return };
    let h = f + form.dado_height;
    b.sweep(Mat::GRANITE, a, z, &[P(x + s * 0.016, f + 0.1), P(x + s * 0.016, h)], dado, 1.2, 3.2);
    b.sweep(Mat::STEEL, a, z, &[P(x + s * 0.012, h), P(x + s * 0.045, h + 0.012), P(x + s * 0.012, h + 0.03)], 0x8d9091, 1., 3.2);
}

/// Patterned stones or two bands of coloured stone, laid over the paving.
pub fn form_floor(b: &Batch, form: &Form, a: f64, z: f64, [left, right]: [f64; 2], f: f64, inset: [f64; 2]) {
    if let Some(stripe) = form.stripe {
        for t in [0.36, 0.66] {
            let x = left + (right - left) * t;
            b.sweep(PAVING, a, z, &[P(x - 0.2, f + 0.004), P(x + 0.2, f + 0.004)], stripe, PAVING_PITCH, 1.55);
        }
    }
    if let Some(kind) = form.floor {
        let floor = [P(left + inset[0], f + 0.006), P3((left + right) / 2., f + 0.006, 1.1), P(right - inset[1], f + 0.006)];
        b.sweep(kind.material(), a, z, &floor, 0xffffff, kind.pitch(), 1.55);
    }
}

/// Wall across the tracks from an island: coloured foot, joints of the
/// panels, and the lining that leans over the track above the name band.
#[allow(clippy::too_many_arguments)]
pub fn form_outer(b: &Batch, form: &Form, a: f64, z: f64, x: f64, s: f64, f: f64, y: f64, tile: u32) {
    if let Some(skirt) = form.skirt {
        b.sweep(Mat::BASE, a, z, &[P3(x + s * 0.006, -0.36, 0.5), P(x + s * 0.006, 0.3), P(x + s * 0.006, f + 0.72)], skirt, 1., 1.6);
    }
    let Some(outer) = form.outer else { return };
    let face = x + s * 0.009;
    let joint = 0x4e4d4a;
    let spring = 3.72;
    let top = match outer {
        Outer::Lines => {
            for h in js::upto(0.45, y - 0.2, 0.32) {
                if h < 3.2 || h > 3.55 {
                    b.sweep(Mat::BASE, a, z, &[P(face, h), P(face, h + 0.014)], joint, 1., 8.);
                }
            }
            return;
        }
        Outer::Curve => {
            let top: Vec<_> = (0..=5)
                .map(|i| {
                    let t = PI / 2. * i as f64 / 5.;
                    P3(x + s * (0.004 + 0.95 * (1. - js::cos(t))), spring + (y - spring) * js::sin(t), 0.62 - 0.24 * js::sin(t))
                })
                .collect();
            b.sweep(Mat::BASE, a, z, &top, form.outer_top.unwrap_or(tile), 1., 4.2);
            top
        }
        Outer::Joints => vec![P(x, spring), P(x, y)],
    };
    let top: Vec<_> = top.iter().map(|p| P(p[0] + s * 0.006, p[1])).collect();
    for d in js::upto(a + 1.2, z, 1.4) {
        b.sweep(Mat::BASE, d - 0.007, d + 0.007, &[P(face, 0.3), P(face, 3.26)], joint, 1., 3.2);
        b.sweep(Mat::BASE, d - 0.007, d + 0.007, &top, 0x2f2e2c, 1., 3.2);
    }
}

/// Columns standing between the two tracks, slimmer than the real ones
/// because the modelled tracks are only 3.86 m apart.
pub fn form_piers(b: &Batch, form: &Form, a: f64, z: f64, d: f64, gap: f64, top: f64) {
    let Some(pier) = form.pier else { return };
    let pitch = if form.round_piers { 6.3 } else { 5.6 };
    let x = gap / 2.;
    let h = top + 0.42;
    b.sweep(Mat::CEMENT, a, z, &[P(x - 0.24, -0.41), P(x - 0.24, -0.2), P(x + 0.24, -0.2), P(x + 0.24, -0.41)], 0x7c7b77, 2., 3.2);
    for u in js::upto(d + pitch / 2. - js::floor((d + pitch / 2. - a - 1.) / pitch) * pitch, z - 1., pitch) {
        if form.round_piers {
            b.pole(Mat::BASE, u, x, top - h / 2., 0.17, h, pier);
        } else {
            b.box_(Mat::BASE, u, x, top - h / 2., 0.34, h, 0.66, pier);
        }
        b.box_(Mat::BASE, u, x, 0.02, 0.352, 0.44, if form.round_piers { 0.352 } else { 0.672 }, 0x34332f);
        if let Some(low) = form.pier_low {
            b.box_(Mat::BASE, u, x, 0.72, 0.348, 0.96, 0.668, low);
        }
    }
}
