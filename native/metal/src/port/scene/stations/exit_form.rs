//! src/scene/stations/exit-form.ts
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};

// Street furniture read from photographs of each exit. Exits that are not
// listed keep the plain shape. Sources in docs/seoul-exit-form.md.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lists<'a> {
    #[serde(borrow)]
    teal: HashSet<&'a str>,
    black: HashSet<&'a str>,
    blue: HashSet<&'a str>,
    slope: HashSet<&'a str>,
    stone: HashSet<&'a str>,
    iron: HashSet<&'a str>,
    round: HashSet<&'a str>,
    cap: HashSet<&'a str>,
    pier: HashSet<&'a str>,
    visor: HashSet<&'a str>,
    gate: HashSet<&'a str>,
    /// Risers between the pavement and the landing.
    steps: HashMap<&'a str, f64>,
    /// `#rrggbb`.
    glaze: HashMap<&'a str, Vec<&'a str>>,
}
static LISTS: LazyLock<Lists<'static>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../src/seoul/exit-form.json")).unwrap());

#[derive(Clone, Copy, PartialEq)]
pub enum Pole {
    Teal,
    Black,
    /// Korail stations of the Ilsan, Gwacheon and Ansan lines.
    Blue,
}
pub struct ExitForm {
    /// Risers between the pavement and the landing, 0 without a landing.
    pub steps: f64,
    pub pole: Option<Pole>,
    pub slope: bool,
    pub stone: bool,
    pub iron: bool,
    pub round: bool,
    /// Thick metal roof with round corners over open sides.
    pub cap: bool,
    /// Two broad stone piers below a thin tilted roof.
    pub pier: bool,
    pub visor: bool,
    pub gate: bool,
    pub glaze: Option<Glaze>,
}
/// Coloured panes over the roof and along the sides.
#[derive(Clone, Copy)]
pub struct Glaze {
    pub roof: u32,
    pub side: Option<u32>,
}
pub fn exit_form(e: &Entrance) -> ExitForm {
    let id = &*format!("{}/{}", e.station, e.exit);
    let lists = &*LISTS;
    let paint = |c: &&str| u32::from_str_radix(&c[1..], 16).unwrap();
    ExitForm {
        steps: lists.steps.get(id).copied().unwrap_or(0.),
        pole: if lists.teal.contains(id) {
            Some(Pole::Teal)
        } else if lists.black.contains(id) {
            Some(Pole::Black)
        } else {
            lists.blue.contains(id).then_some(Pole::Blue)
        },
        slope: lists.slope.contains(id),
        stone: lists.stone.contains(id),
        iron: lists.iron.contains(id),
        round: lists.round.contains(id),
        cap: lists.cap.contains(id),
        pier: lists.pier.contains(id),
        visor: lists.visor.contains(id),
        gate: lists.gate.contains(id),
        glaze: lists.glaze.get(id).map(|c| Glaze { roof: paint(&c[0]), side: c.get(1).map(paint) }),
    }
}
/// `block(mat, u, h, v, width, height, depth, color)`
pub type Block<'a> = &'a dyn Fn(Mat, f64, f64, f64, f64, f64, f64, u32);
/// The entrance's own axes: `u` across the mouth, `v` into the stairs.
pub struct Site<'a> {
    pub point: &'a dyn Fn(f64, f64, f64) -> Vector3,
    pub block: Block<'a>,
    pub ground: &'a dyn Fn(f64, f64) -> f64,
    pub frame: u32,
    pub glaze: Option<Glaze>,
}
impl Site<'_> {
    /// Material and colour of a pane, plain unless it is coloured.
    pub fn pane(&self, color: Option<u32>, plain: u32) -> (Mat, u32) {
        color.map_or((Mat::GLASS, plain), |c| (TINTED, c))
    }
}
/// Coloured panes let half of the light through, plain ones nearly all.
pub const TINTED: Mat = mat("dangsan-skylight");
pub const PANE: u32 = 0x87bfc7;

pub const RISER: f64 = 0.155;
/// Granite landing in front of the mouth and the steps up to it. The number of
/// risers is counted on photographs, their size and the landing are estimates.
pub fn front_steps(e: &Entrance, s: &Site, steps: f64, skirt: f64) {
    let front = -e.length / 2.;
    let [left, right, ahead, _] = e.apron;
    let room = ahead - 0.15;
    let side = js::min(js::min(left, right), 0.45);
    let tread = js::min(0.32, js::max(0.12, (room - 0.35) / js::max(1., steps - 1.)));
    let landing = js::max(0.35, js::min(1.1, room - tread * (steps - 1.)));
    for i in js::range(0., steps) {
        // Each lower step reaches further out and a little to both sides.
        let reach = landing + tread * i;
        let top = -RISER * i;
        let w = e.width + 2. * js::min(0.15 * i, side);
        let depth = if i > 0. { tread } else { landing };
        let end = front - reach + depth / 2.;
        (s.block)(Mat::BASE, 0., (top - skirt) / 2., end, w, top + skirt, depth, if i % 2. != 0. { 0xb1aea7 } else { 0xb8b5ae });
        (s.block)(Mat::BASE, 0., top - 0.012, front - reach + 0.012, w, 0.03, 0.03, 0xd0cdc6);
    }
    (s.block)(Mat::PAINT, 0., 0.012, front - landing * 0.45, e.width - 0.5, 0.024, 0.3, 0xf1c046);
}

/// Canopy that follows the stairs down from the mouth.
pub fn sloped_roof(b: &Batch, e: &Entrance, s: &Site) {
    let (point, block) = (s.point, s.block);
    let (w, l, tint) = (e.width, e.length, e.tint);
    let edge = w / 2. - 0.13;
    let front = -l / 2.;
    let n = 5.;
    let h = |t: f64| 2.9 - 1.42 * js::pow(js::max(0., (t - 0.12) / 0.88), 1.35);
    let at = |u: f64, i: f64, k: f64| point(u, h(i / n) + k, front + l * i / n);
    let (roof, over) = s.pane(s.glaze.map(|g| g.roof), tint);
    let (pane, tone) = s.pane(s.glaze.and_then(|g| g.side), PANE);
    for i in js::upto(0., n, 1.) {
        let far = [at(-w / 2., i + 1., 0.05), at(w / 2., i + 1., 0.05)];
        b.quad(roof, at(-w / 2., i, 0.05), far[0], far[1], at(w / 2., i, 0.05), over, 1.);
        for side in [-1., 1.] {
            let u = side * edge;
            b.rod(Mat::STEEL, at(u, i, 0.), at(u, i + 1., 0.), 0.075, tint, 0.16);
            let (from, to) = (point(u, 1.07, front + l * i / n), point(u, 1.07, front + l * (i + 1.) / n));
            b.quad(pane, from, to, at(u, i + 1., 0.), at(u, i, 0.), tone, 1.);
        }
    }
    for i in js::through(0., n, 1.) {
        let v = js::min(l / 2. - 0.07, js::max(front + 0.07, front + l * i / n));
        let top = h(i / n);
        for side in [-1., 1.] {
            block(Mat::STEEL, side * edge, (1.03 + top) / 2., v, 0.11, top - 1.03, 0.11, tint);
        }
        block(Mat::STEEL, 0., top - 0.02, v, w, 0.1, 0.1, tint);
    }
}

/// Escalator hall with a raised glass box over the mouth and a glass canopy
/// that reaches out in front of it.
pub fn front_visor(e: &Entrance, s: &Site) {
    let (w, tint, block) = (e.width, e.tint, s.block);
    let front = -e.length / 2.;
    let out = js::min(1.25, e.apron[2] - 0.3);
    let (glass, color) = s.pane(s.glaze.map(|g| g.roof), PANE);
    block(glass, 0., 2.97, front - out / 2., w + 0.3, 0.05, out, color);
    for v in [front - out + 0.06, front - out * 0.5] {
        block(Mat::STEEL, 0., 2.92, v, w + 0.3, 0.1, 0.1, tint);
    }
    for u in [-w / 2. - 0.1, 0., w / 2. + 0.1] {
        block(Mat::STEEL, u, 2.92, front - out / 2., 0.1, 0.12, out, tint);
    }
    // The box over the escalator heads stands half a metre above the roof.
    let (deep, top) = (1.9, 3.52);
    block(glass, 0., top, front + deep / 2., w, 0.05, deep, color);
    for v in [front + 0.06, front + deep - 0.06] {
        block(glass, 0., (2.95 + top) / 2., v, w - 0.1, top - 2.95, 0.03, color);
        block(Mat::STEEL, 0., top - 0.03, v, w, 0.09, 0.1, tint);
        for u in [-1., 1.] {
            block(Mat::STEEL, u * (w / 2. - 0.06), (2.9 + top) / 2., v, 0.1, top - 2.9, 0.1, tint);
        }
    }
    for u in [-1., 1.] {
        block(Mat::STEEL, u * (w / 2. - 0.06), top - 0.03, front + deep / 2., 0.1, 0.09, deep, tint);
    }
}

/// Stone piers that carry a deep solid roof ahead of the mouth.
pub fn gate_roof(e: &Entrance, s: &Site) {
    let [left, right, ahead, _] = e.apron;
    let front = -e.length / 2.;
    let out = js::min(1.1, ahead - 0.5);
    let side = js::min(js::min(0.3, left), right);
    (s.block)(Mat::BASE, 0., 2.92, front - out / 2. + 0.25, e.width + 2. * side, 0.36, out + 0.5, e.tint);
    for u in [-1., 1.] {
        let at = u * (e.width / 2. + side - 0.25);
        (s.block)(Mat::BASE, at, 1.4, front - 0.2, 0.5, 2.8, 0.62, 0xb9b5b0);
        (s.block)(Mat::BASE, at, 0.35, front - 0.2, 0.54, 0.7, 0.66, 0x77787a);
    }
}

const FACE: [&str; 3] = ["Seoul", "Malgun Gothic", "sans-serif"];
/// Engraved granite posts on both sides of an uncovered stair.
pub fn stone_posts(b: &Batch, e: &Entrance, s: &Site) {
    let key = mat("Seoul exit stone");
    if !b.kit.has(key) {
        let map = canvas_map(64., 192., |c, w, h| {
            c.set_fill_style(css("#b3b0a9"));
            c.fill_rect(0., 0., w, h);
            c.set_fill_style(css("#34332f"));
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_font(Font::new(&FACE, 700, 27.));
            for (i, t) in ["지", "하", "철", "입", "구"].into_iter().enumerate() {
                c.fill_text(t, w / 2., 34. + i as f64 * 31., w);
            }
        });
        b.kit.set("Seoul exit stone", Material { map: Some(Arc::new(map)), roughness: 0.9, ..Material::standard() });
    }
    for side in [-1., 1.] {
        let u = side * (e.width / 2. - 0.17);
        let v = -e.length / 2. + 0.2;
        (s.block)(Mat::BASE, u, 0.72, v, 0.4, 1.44, 0.46, 0xb3b0a9);
        (s.block)(Mat::BASE, u, 1.47, v, 0.31, 0.07, 0.36, 0xa9a69f);
        (s.block)(key, u, 0.83, v - 0.235, 0.33, 1., 0.012, 0xffffff);
    }
}

/// Granite walls without a railing. Their rounded tops climb towards the far
/// end, where a straight wall closes the well.
pub fn round_walls(b: &Batch, e: &Entrance, s: &Site) {
    let point = s.point;
    let edge = e.width / 2. - 0.19;
    let front = -e.length / 2. + 0.3;
    let back = e.length / 2. - 0.19;
    let (n, color) = (6., 0xa8a49c);
    let top = |i: f64| {
        let t = i / n;
        0.92 + 0.62 * t * t * (3. - 2. * t)
    };
    for side in [-1., 1.] {
        for i in js::range(0., n) {
            let a = front + (back - front) * i / n;
            let z = front + (back - front) * (i + 1.) / n;
            let (h, k, u) = (top(i), top(i + 1.), side * edge);
            for o in [-0.19, 0.19] {
                b.quad(Mat::BASE, point(u + o, 0., a), point(u + o, 0., z), point(u + o, k, z), point(u + o, h, a), color, 1.);
            }
            b.rod(Mat::BASE, point(u, h, a), point(u, k, z), 0.19, color, 0.);
            let hand = u - side * 0.3;
            b.rod(Mat::STEEL, point(hand, h - 0.14, a), point(hand, k - 0.14, z), 0.025, s.frame, 0.);
        }
    }
    (s.block)(Mat::BASE, 0., 0.77, back, e.width, 1.54, 0.38, color);
}

/// Black cast railing over the low side walls and across the far end.
pub fn iron_rail(b: &Batch, e: &Entrance, s: &Site) {
    let edge = e.width / 2. - 0.13;
    let z = e.length / 2. - 0.11;
    let a = -e.length / 2. + 0.42;
    let black = 0x25282a;
    let run = |p: &dyn Fn(f64) -> (f64, f64), length: f64| {
        let at = |t: f64, h: f64| {
            let (u, v) = p(t);
            (s.point)(u, h, v)
        };
        let n = js::max(2., js::round(length / 0.62));
        for (h, r) in [(1.12, 0.05), (1.53, 0.075)] {
            b.rod(Mat::STEEL, at(0., h), at(1., h), r / 2., black, r);
        }
        for i in js::upto(0., n, 1.) {
            for (from, to) in [(1.13, 1.51), (1.51, 1.13)] {
                b.rod(Mat::STEEL, at(i / n, from), at((i + 1.) / n, to), 0.013, black, 0.026);
            }
        }
        for i in js::through(0., n, 2.) {
            b.rod(Mat::STEEL, at(i / n, 1.), at(i / n, 1.53), 0.022, black, 0.044);
        }
    };
    for side in [-1., 1.] {
        run(&|t| (side * edge, a + (z - a) * t), z - a);
    }
    run(&|t| (-edge + 2. * edge * t, z), 2. * edge);
}

/// Face of a front fascia, for the number panel.
pub struct Fascia {
    pub u: f64,
    pub h: f64,
    pub v: f64,
    pub width: f64,
}
/// Thick metal roof with round corners on round posts. The sides stay open.
pub fn cap_roof(b: &Batch, e: &Entrance, s: &Site) -> Fascia {
    let point = s.point;
    let [left, right, ahead, rear] = e.apron;
    let edge = e.width / 2. - 0.13;
    let (r, low) = (0.42, 2.62);
    let x0 = -e.width / 2. - js::min(0.3, left + 0.1);
    let x1 = e.width / 2. + js::min(0.3, right + 0.1);
    let v0 = -e.length / 2. - js::min(0.75, ahead + 0.2);
    let v1 = e.length / 2. + js::min(0.3, rear + 0.05);
    // Half of the plan from the front to the back, [distance from the side, v].
    let turn = [0., 1., 2., 3.].map(|i| {
        let t = i * js::PI / 6.;
        [r - r * js::sin(t), r - r * js::cos(t)]
    });
    let near = turn.iter().map(|&[q, v]| [q, v0 + v]);
    let half: Vec<[f64; 2]> = near.chain(turn.iter().rev().map(|&[q, v]| [q, v1 - v])).collect();
    let bands = [(0., 0.11, 0xbfc1be), (0.11, 0.14, 0x53585a), (0.14, 0.25, 0xb7bab7), (0.25, 0.28, 0x53585a), (0.28, 0.4, 0xc4c6c3)];
    for pair in half.windows(2) {
        let [[a, va], [c, vc]] = [pair[0], pair[1]];
        let sheet = |h: f64, a: f64, va: f64, c: f64, vc: f64| {
            [point(x0 + a, low + h, va), point(x1 - a, low + h, va), point(x1 - c, low + h, vc), point(x0 + c, low + h, vc)]
        };
        let [p, q, t, u] = sheet(0., a, va, c, vc);
        b.quad(Mat::BASE, p, q, t, u, 0xb5a999, 1.);
        let [p, q, t, u] = sheet(0.4, c, vc, a, va);
        b.quad(Mat::STEEL, p, q, t, u, 0xa9acaa, 1.);
        for (h0, h1, color) in bands {
            let side = |p: (f64, f64), q: (f64, f64)| {
                let at = |(u, v): (f64, f64), h: f64| point(u, low + h, v);
                b.quad(Mat::STEEL, at(p, h0), at(q, h0), at(q, h1), at(p, h1), color, 1.);
            };
            side((x0 + a, va), (x0 + c, vc));
            side((x1 - c, vc), (x1 - a, va));
        }
    }
    for (h0, h1, color) in bands {
        for (from, to, v) in [(x1 - r, x0 + r, v0), (x0 + r, x1 - r, v1)] {
            b.quad(
                Mat::STEEL,
                point(from, low + h0, v),
                point(to, low + h0, v),
                point(to, low + h1, v),
                point(from, low + h1, v),
                color,
                1.,
            );
        }
    }
    for side in [-1., 1.] {
        for v in [-e.length / 2. + 0.42, 0.3, e.length / 2. - 0.3] {
            b.rod(Mat::STEEL, point(side * edge, 1., v), point(side * edge, low + 0.02, v), 0.13, 0xb4b2aa, 0.);
        }
        (s.block)(Mat::BASE, side * edge, 0.56, -e.length / 2. + 0.24, 0.34, 1.12, 0.46, 0xb3b0a9);
    }
    Fascia { u: (x0 + x1) / 2., h: low + 0.2, v: v0, width: x1 - x0 - 2. * r }
}

/// Two broad stone piers that carry a thin roof tilted up to the street, in
/// front of a glass box over the stairs.
pub fn pier_roof(b: &Batch, e: &Entrance, s: &Site) {
    const DARK: u32 = 0x4d5153;
    let (point, block) = (s.point, s.block);
    let (w, l) = (e.width, e.length);
    let front = -l / 2.;
    let tip = front - js::min(0.95, e.apron[2] + 0.2);
    let end = front + 1.75;
    let h = |v: f64| 2.74 + 0.24 * (end - v) / (end - front + 0.95);
    let a = w / 2. + 0.05;
    // Corners of the underside and of the sheet above it.
    let low = |u: f64, v: f64| point(u, h(v), v);
    let high = |u: f64, v: f64| point(u, h(v) + if v == tip { 0.12 } else { 0.17 }, v);
    b.quad(Mat::STEEL, low(-a, tip), low(a, tip), low(a, end), low(-a, end), 0xb2b5b3, 1.);
    b.quad(Mat::STEEL, high(-a, end), high(a, end), high(a, tip), high(-a, tip), DARK, 1.);
    for ((u, v), (p, q)) in [((a, tip), (-a, tip)), ((-a, end), (a, end)), ((-a, tip), (-a, end)), ((a, end), (a, tip))] {
        b.quad(Mat::STEEL, low(u, v), low(p, q), high(p, q), high(u, v), DARK, 1.);
    }
    let mid = (end + l / 2.) / 2. - 0.1;
    block(Mat::BASE, 0., 2.79, mid, w, 0.12, l / 2. - end + 0.2, 0xa5a8a6);
    for side in [-1., 1.] {
        let u = side * (w / 2. - 0.19);
        block(Mat::BASE, u, 0.25, front + 0.3, 0.52, 0.5, 0.72, 0xa3a4a0);
        block(Mat::BASE, u, 1.65, front + 0.3, 0.46, 2.3, 0.64, 0xbab9b4);
        block(Mat::RUBBER, u, 1.38, front - 0.022, 0.47, 0.012, 0.01, 0x6e706d);
        block(Mat::GLASS, side * (w / 2. - 0.13), 1.9, 0.35, 0.029, 1.69, l - 1., PANE);
    }
}

/// Number panel under the pier roof and upright name plates on both piers.
pub fn pier_signs(b: &Batch, e: &Entrance, s: &Site) {
    let front = -e.length / 2.;
    let write = |key: &str, w: f64, h: f64, draw: &dyn Fn(&Pen)| {
        if !b.kit.has(mat(key)) {
            let map = canvas_map(w, h, |c, w, h| {
                c.set_fill_style(css("#303338"));
                c.fill_rect(0., 0., w, h);
                c.set_text_align(Align::Center);
                c.set_text_baseline(Baseline::Middle);
                draw(c);
            });
            b.kit.sign(key, &Arc::new(map), 0.92);
        }
        b.own_sign(mat(key));
        mat(key)
    };
    let number = write(&format!("Seoul exit pier {}", e.node), 80., 64., &|c| {
        c.set_fill_style(css("#f0b51e"));
        c.set_font(Font::new(&FACE, 700, 50.));
        c.fill_text(e.exit, 40., 34., 70.);
    });
    let name = write(&format!("Seoul exit {}", e.node), 64., 256., &|c| {
        let pitch = js::min(42., 196. / e.station.chars().count() as f64);
        c.set_fill_style(css("#f5f4ee"));
        c.set_font(Font::new(&FACE, 700, js::round(pitch * 0.86)));
        for (i, t) in e.station.chars().enumerate() {
            c.fill_text(t.encode_utf8(&mut [0; 4]), 32., 18. + pitch * (i as f64 + 0.5), 56.);
        }
        c.set_font(Font::new(&FACE, 700, 13.));
        c.fill_text(e.en, 32., 238., 58.);
    });
    (s.block)(Mat::RUBBER, 0., 2.42, front + 0.25, 0.6, 0.5, 0.12, 0x26292c);
    (s.block)(number, 0., 2.42, front + 0.185, 0.56, 0.45, 0.006, 0xffffff);
    for side in [-1., 1.] {
        (s.block)(name, side * (e.width / 2. - 0.19), 1.98, front - 0.027, 0.28, 1.12, 0.012, 0xffffff);
    }
}

/// Free-standing exit pillar with a yellow head beside the mouth. False
/// where the map leaves no room for it.
pub fn exit_pole(b: &Batch, e: &Entrance, s: &Site, pole: Pole, name: &str) -> bool {
    let [left, right, ahead, _] = e.apron;
    let front = -e.length / 2.;
    let mut v = front + 0.45;
    let u = if right >= 0.95 {
        e.width / 2. + 0.55
    } else if left >= 0.95 {
        -e.width / 2. - 0.55
    } else if ahead >= 1.6 {
        v = front - js::min(ahead - 0.4, 2.8);
        e.width / 2. - 0.24
    } else {
        return false;
    };
    let black = pole == Pole::Black;
    let key = mat(name);
    if !b.kit.has(key) {
        let map = canvas_map(128., if black { 1024. } else { 640. }, |c, w, h| {
            let text = |t: &str, y: f64, size: f64, color: &str| {
                c.set_fill_style(css(color));
                c.set_font(Font::new(&FACE, 700, size));
                c.fill_text(t, w / 2., y, w - 16.);
            };
            c.set_fill_style(css(match pole {
                Pole::Black => "#25242b",
                Pole::Blue => "#2456a8",
                Pole::Teal => "#1f5a60",
            }));
            c.fill_rect(0., 0., w, h);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_fill_style(css("#f0b51e"));
            c.fill_rect(0., 0., w, if black { 128. } else { 190. });
            // A plain front view of a train.
            c.set_fill_style(css("#26272a"));
            c.fill_rect(36., 24., 56., 60.);
            c.fill_rect(30., 94., 68., 7.);
            c.set_fill_style(css("#f0b51e"));
            c.fill_rect(44., 36., 40., 20.);
            c.fill_rect(44., 67., 9., 8.);
            c.fill_rect(75., 67., 9., 8.);
            if black {
                text(e.exit, 188., 84., "#f0b51e");
                text("EXIT", 252., 25., "#f0eee8");
            } else {
                text(e.exit, 146., 72., "#26272a");
            }
            let count = e.station.chars().count() as f64;
            let (top, room) = if black { (320., 330.) } else { (222., 300.) };
            let pitch = js::min(74., room / count);
            for (i, t) in e.station.chars().enumerate() {
                text(t.encode_utf8(&mut [0; 4]), top + pitch * (i as f64 + 0.5), js::min(64., pitch * 0.92), "#f5f4ee");
            }
            text(e.en, top + pitch * count + 30., 20., "#f5f4ee");
        });
        b.kit.sign(name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    let y = (s.ground)(u, v);
    let block = s.block;
    if black {
        block(Mat::RUBBER, u, y + 1.86, v, 0.44, 3.72, 0.44, 0x25242b);
        block(key, u, y + 1.9, v, 0.455, 3.6, 0.455, 0xffffff);
        block(Mat::RUBBER, u, y + 3.73, v, 0.47, 0.06, 0.47, 0x25242b);
    } else {
        b.rod(Mat::STEEL, (s.point)(u, y - 0.1, v), (s.point)(u, y + 2., v), 0.075, 0x8f9794, 0.);
        block(key, u, y + 2.98, v, 0.42, 2.1, 0.42, 0xffffff);
        block(Mat::STEEL, u, y + 4.045, v, 0.44, 0.03, 0.44, 0xc9a02c);
        block(Mat::RUBBER, u, y + 1.92, v, 0.44, 0.03, 0.44, 0x1c3c40);
    }
    true
}
