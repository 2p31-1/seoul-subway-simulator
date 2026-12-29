//! Street side of Chowol, only in this version.
//!
//! The platforms lie in a cut under a silver hall. A curved opening on round
//! columns shelters exit 1 beside a mint canopy, and the green glass at the
//! Gwangju end holds exit 2 (photographs 19311, 19339, 19698, 19769, 19770 and
//! 25278). OpenStreetMap 584256550 gives the outline. Heights are estimates from
//! the doors.
use crate::canvas::{Align, Baseline, Font, canvas_map, hex};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::{Batch, UNITS};
use crate::scene::land::Land;
use crate::scene::way::{gap_at, proportions};
use std::sync::Arc;

/// Middle of the platforms and the way to Gonjiam.
const HOME: [f64; 2] = [28462.67, 21379.14];
const ALONG: [f64; 2] = [0.878160, 0.478366];
/// Front, back and ends of the outline.
const FRONT: f64 = 16.;
const DEEP: f64 = 27.;
const LEFT: f64 = -54.;
const RIGHT: f64 = 53.;
/// Glass at the left, up to the opening.
const GREEN: f64 = -31.;

const SILVER: u32 = 0xb9bcbd;
const SEAM: u32 = 0x8f9496;
const WHITE: u32 = 0xe3e4e1;
const PANE: u32 = 0x2f6f5f;
const FIN: u32 = 0xd2dad6;
const STONE: u32 = 0xaaa9a4;

/// Upper and lower edge of the silver band.
fn top(u: f64) -> f64 {
    let q = u + 5.;
    9.6 - q * q * if q < 0. { 0.00115 } else { 0.00071 }
}
fn under(u: f64) -> f64 {
    const LINE: [[f64; 2]; 11] = [
        [-56., 5.9],
        [-42., 6.9],
        [-30., 7.5],
        [-18., 7.4],
        [-8., 6.8],
        [0., 5.8],
        [6., 4.6],
        [10., 3.4],
        [13., 2.1],
        [16., 0.9],
        [19.5, -0.2],
    ];
    let Some(w) = LINE.windows(2).find(|w| u <= w[1][0]) else { return f64::NEG_INFINITY };
    w[0][1] + (w[1][1] - w[0][1]) * js::max(0., (u - w[0][0]) / (w[1][0] - w[0][0]))
}

/// `u` runs to the right of someone facing the front, `v` out to the street and
/// `h` up from the floor.
struct House<'a> {
    b: &'a Batch,
    land: &'a dyn Land,
    floor: f64,
    yaw: f64,
}
impl House<'_> {
    fn spot(u: f64, v: f64) -> [f64; 2] {
        let x = FRONT + v;
        [HOME[0] + u * ALONG[0] - x * ALONG[1], HOME[1] + u * ALONG[1] + x * ALONG[0]]
    }
    fn p(&self, u: f64, v: f64, h: f64) -> Vector3 {
        let [x, z] = Self::spot(u, v);
        v3(x, self.floor + h, z)
    }
    fn ground(&self, u: f64, v: f64) -> f64 {
        let [x, z] = Self::spot(u, v);
        self.land.ground(x, z) - self.floor
    }
    /// Box between two corners.
    fn block(&self, key: Mat, [u, w]: [f64; 2], [v, o]: [f64; 2], [low, high]: [f64; 2], color: u32) {
        if high - low < 0.005 {
            return;
        }
        let c = self.p((u + w) / 2., (v + o) / 2., (low + high) / 2.);
        self.b.block(key, c.x, c.y, c.z, js::abs(o - v), high - low, js::abs(w - u), color, self.yaw);
    }
    /// Cut-out letters on one plane: a thin box would show its far face mirrored
    /// between them.
    fn print(&self, key: Mat, [u, v]: [f64; 2], [low, high]: [f64; 2], width: f64, turn: f64) {
        let q = *Quaternion::default().set_from_euler(Euler::ordered(0., turn, 0., Order::YXZ));
        self.b.add(&UNITS.plane, key, Matrix4::new().compose(self.p(u, v, (low + high) / 2.), q, v3(width, high - low, 1.)), 0xffffff);
    }
    fn quad(&self, key: Mat, corners: [[f64; 3]; 4], color: u32) {
        let [a, b, c, d] = corners.map(|[u, v, h]| self.p(u, v, h));
        self.b.quad(key, a, b, c, d, color, 1.6);
    }
    fn post(&self, u: f64, v: f64, [low, high]: [f64; 2], r: f64, color: u32) {
        self.b.rod(Mat::PAINT, self.p(u, v, low), self.p(u, v, high), r, color, 0.);
    }
}

/// Whether a plant would stand in the hall or on the paving before it.
pub fn chowol_ground(x: f64, z: f64, width: f64) -> bool {
    let (dx, dz) = (x - HOME[0], z - HOME[1]);
    let (u, v) = (dx * ALONG[0] + dz * ALONG[1], dz * ALONG[0] - dx * ALONG[1] - FRONT);
    let r = width / 2.;
    u > LEFT - 6. - r && u < RIGHT + 2. + r && v > -DEEP - r && v < 12. + r
}

pub fn chowol_hall(b: &Batch, land: &dyn Land) {
    let yaw = js::atan2(ALONG[0], ALONG[1]);
    let level = |u: f64, v: f64| {
        let [x, z] = House::spot(u, v);
        land.ground(x, z)
    };
    // The floor is flush with the car park at exit 2.
    let floor = js::max(level(LEFT, 0.), js::max(level(LEFT, -DEEP / 2.), level(LEFT, -DEEP))) + 0.08;
    if !floor.is_finite() {
        return;
    }
    let e = &House { b, land, floor, yaw };
    shell(e);
    porch(e);
    glass(e);
    super::gyeongchun_rooms::chowol(b, yaw, &|u, v, h| e.p(u, v, h), &under, &top);
    forecourt(e);
}

/// 승강장과 두 선로가 차지하는 폭과 그 지붕의 높이. 경강선의 장면에만 선로가 있다.
fn station_box(e: &House) -> Option<([f64; 2], f64)> {
    /// 천장판의 두께.
    const SLAB: f64 = 0.35;
    let c = &*e.b.course;
    let st = c.stations.iter().find(|s| s.stop.code == "K414" && c.line.code == "Kh")?;
    let side = st.edge + js::or(st.width.unwrap_or(0.), 5.3) + 0.4;
    let sign = c.layout_sign(st.d);
    let across = [-side, gap_at(c, st.d) + side].map(|x| {
        let p = c.place(st.d, x * sign, 0.);
        (p.z - HOME[1]) * ALONG[0] - (p.x - HOME[0]) * ALONG[1] - FRONT
    });
    let clear = |v: f64| js::max(-DEEP, js::min(0., v));
    let v = [js::min(across[0], across[1]), js::max(across[0], across[1])].map(clear);
    let d = st.d + RIGHT * c.dir;
    Some((v, c.frame(d).y + proportions(c).roof + SLAB - e.floor))
}

/// Silver cladding with its seams, the roof and the plain sides.
fn shell(e: &House) {
    let step = 2.14;
    let n = js::round((RIGHT - LEFT) / step);
    let at = |i: f64| LEFT + (RIGHT - LEFT) * i / n;
    for i in js::range(0., n) {
        let (u, w) = (at(i), at(i + 1.));
        let foot = |u: f64| js::max(under(u), js::min(-0.05, e.ground(u, 0.) - 0.3));
        let (a, z) = (foot(u), foot(w));
        e.quad(Mat::BASE, [[u, 0., a], [w, 0., z], [w, 0., top(w)], [u, 0., top(u)]], SILVER);
        // Reveal under the band and the grey soffit of the opening.
        if under(w) > -0.2 {
            e.quad(Mat::BASE, [[u, 0., a], [w, 0., z], [w, -6., z], [u, -6., a]], 0x8b8f92);
        }
        let (low, high) = (js::max(a, z), js::min(top(u), top(w)));
        for h in js::upto(-3.4, 9.6, 0.85) {
            if h > low + 0.05 && h < high - 0.05 {
                e.block(Mat::BASE, [u, w], [0., 0.008], [h, h + 0.025], SEAM);
            }
        }
        if i % 2. == 0. {
            e.block(Mat::BASE, [u - 0.014, u + 0.014], [0., 0.008], [a, top(u)], SEAM);
        }
        e.quad(Mat::BASE, [[u, 0.05, top(u)], [w, 0.05, top(w)], [w, -DEEP, top(w)], [u, -DEEP, top(u)]], 0xa3a7a9);
        let back = js::min(-0.05, js::min(e.ground(u, -DEEP), e.ground(w, -DEEP)) - 0.3);
        e.quad(Mat::BASE, [[w, -DEEP, back], [u, -DEEP, back], [u, -DEEP, top(u)], [w, -DEEP, top(w)]], SILVER);
    }
    // 오른쪽 끝벽. 이 자리의 땅은 선로 바닥까지 파여 있고 두 선로와 승강장이 벽 밑을 지난다. 그 위에서는
    // 벽이 역의 천장 위에서 끝나고, 양옆에서만 땅까지 내려간다.
    let foot = js::min(-0.05, js::min(e.ground(RIGHT, 0.), e.ground(RIGHT, -DEEP)) - 0.3);
    let high = top(RIGHT);
    let bays = match station_box(e) {
        Some(([v, o], roof)) if roof > foot => vec![([-DEEP, v], foot), ([v, o], roof), ([o, 0.], foot)],
        _ => vec![([-DEEP, 0.], foot)],
    };
    for ([v, o], foot) in bays {
        e.quad(Mat::BASE, [[RIGHT, o, foot], [RIGHT, v, foot], [RIGHT, v, high], [RIGHT, o, high]], SILVER);
        for h in js::upto(high - 0.85 * js::floor((high - foot) / 0.85), high, 0.85) {
            e.block(Mat::BASE, [RIGHT, RIGHT + 0.008], [v, o], [h, h + 0.025], SEAM);
        }
    }
    e.block(Mat::BASE, [LEFT, RIGHT], [-DEEP + 0.1, -0.1], [-0.3, 0.], 0xb1afa9);
    // Narrow windows in pairs below the name.
    for i in js::range(0., 8.) {
        let u = 24. + i * 3.3 + if i % 2. == 0. { 0.35 } else { -0.35 };
        e.block(Mat::PAINT, [u - 0.38, u + 0.38], [0., 0.05], [0.7, 3.5], 0xd9dcdc);
        e.block(Mat::GLASS, [u - 0.3, u + 0.3], [0.02, 0.07], [0.78, 3.42], 0x24443e);
    }
    let name = letters(e.b, false);
    e.print(name, [37., 0.16], [3.75, 7.05], 12., js::atan2(-ALONG[1], ALONG[0]));
}

/// Opening with four round columns, the mint canopy and the doors of exit 1.
fn porch(e: &House) {
    let back = -6.;
    for u in js::upto(GREEN, 18., 1.75) {
        let w = js::min(u + 1.75, 18.);
        let high = js::max(0., js::min(under(u), under(w)));
        e.block(Mat::GLASS, [u, w], [back - 0.1, back], [0., high], 0x31524c);
        e.block(Mat::PAINT, [u - 0.04, u + 0.04], [back, back + 0.08], [0., high], FIN);
        for h in js::upto(1.35, high, 1.35) {
            e.block(Mat::PAINT, [u, w], [back, back + 0.06], [h, h + 0.06], FIN);
        }
    }
    for u in [-26., -16.5, -7., 2.5] {
        e.post(u, -0.9, [0., under(u)], 0.52, WHITE);
    }
    e.block(Mat::PAINT, [-30.5, 12.5], [back, 1.7], [3.3, 3.42], 0xe9e4d6);
    e.block(Mat::PAINT, [-30.6, 12.6], [1.6, 1.78], [3.28, 4.05], 0x83b7a4);
    e.block(Mat::PAINT, [-30.6, 12.6], [back, 1.7], [3.95, 4.05], 0x83b7a4);
    e.block(Mat::PAINT, [12.45, 12.6], [back, 1.78], [3.28, 4.05], 0x83b7a4);
    let board = gate(e.b, "1");
    e.block(Mat::PAINT, [-4.1, 3.1], [1.78, 1.9], [3.24, 4.16], 0x1d57a8);
    e.block(board, [-4., 3.], [1.9, 1.91], [3.28, 4.12], 0xffffff);
    // Clear doors between steel frames.
    for u in js::range(0., 5.).map(|i| -5. + i * 2.) {
        e.block(Mat::STEEL, [u, u + 2.], [back + 0.1, back + 0.16], [2.45, 2.6], 0xc3c8c8);
        e.block(Mat::STEEL, [u - 0.06, u + 0.06], [back + 0.1, back + 0.2], [0., 2.6], 0xc3c8c8);
    }
}

/// Green glass at the left and exit 2 in its end, under a flat roof.
fn glass(e: &House) {
    let n = 12.;
    let width = (GREEN - LEFT) / n;
    for i in js::range(0., n) {
        let (u, w) = (LEFT + i * width, LEFT + (i + 1.) * width);
        let (low, high) = (e.ground(u, 0.) - 0.4, js::min(under(u), under(w)));
        e.block(Mat::GLASS, [u, w], [-0.5, -0.35], [low, high], PANE);
        e.block(Mat::PAINT, [w - 0.04, w + 0.04], [-0.36, -0.26], [low, high], FIN);
        for (k, h) in js::upto(0., high - 0.3, 1.2).enumerate() {
            e.block(Mat::PAINT, [u, w], [-0.36, -0.28], [h, h + 0.06], FIN);
            // Lime panes scattered over the upper rows (19311).
            if k > 2 && h + 1.2 < high && (i as usize * 5 + k * 3) % 7 < 2 && i > 5. {
                e.block(Mat::PAINT, [u + 0.05, w - 0.05], [-0.35, -0.33], [h + 0.07, h + 1.19], 0x8fb233);
            }
        }
    }
    // End wall: two green wings with white fins around a recess (19339).
    let high = under(LEFT);
    let foot = js::min_of([0., -DEEP / 2., -DEEP].map(|v| e.ground(LEFT, v))) - 0.3;
    let (near, far) = (-7.6, -21.3);
    for [v, o] in [[near, -0.4], [-DEEP, far]] {
        e.block(Mat::GLASS, [LEFT, LEFT + 3.], [v, o], [foot, high], PANE);
        for h in js::upto(0.9, high - 0.4, 0.95) {
            e.block(Mat::PAINT, [LEFT - 0.14, LEFT], [v, o], [h, h + 0.09], 0xe4e7e4);
        }
        let m = js::round((o - v) / 1.5);
        for i in js::range_to(0., m) {
            let q = v + (o - v) * i / m;
            e.block(Mat::PAINT, [LEFT - 0.05, LEFT], [q - 0.03, q + 0.03], [foot, high], 0x57877c);
        }
    }
    let deep = LEFT + 3.;
    e.block(Mat::GLASS, [deep, deep + 0.1], [far, near], [0., high], 0x4d7f92);
    let m = 9.;
    for i in js::range_to(0., m) {
        let q = far + (near - far) * i / m;
        e.block(Mat::PAINT, [deep - 0.07, deep], [q - 0.035, q + 0.035], [0., high], 0x2f4b4c);
    }
    for h in [1.5, 3.05, 4.5] {
        e.block(Mat::PAINT, [deep - 0.07, deep], [far, near], [h, h + 0.07], 0x2f4b4c);
    }
    e.block(Mat::PAINT, [deep - 0.55, deep - 0.4], [-17.2, -11.4], [2.75, 3.5], 0x1d57a8);
    e.block(gate(e.b, "2"), [deep - 0.57, deep - 0.56], [-17.1, -11.5], [2.79, 3.46], 0xffffff);
    e.block(Mat::PAINT, [LEFT - 1.9, GREEN], [-DEEP - 0.9, 0.7], [high, high + 0.12], 0xd9dcdb);
    e.block(Mat::PAINT, [LEFT - 1.95, LEFT - 1.8], [-DEEP - 0.95, 0.75], [high, high + 0.75], 0xc9cdce);
    for v in [-DEEP - 0.9, 0.7] {
        e.block(Mat::PAINT, [LEFT - 1.9, LEFT + 2.], [v - 0.07, v + 0.07], [high, high + 0.75], 0xc9cdce);
    }
    e.block(Mat::BASE, [LEFT - 1.8, LEFT + 1.], [-DEEP - 0.8, 0.6], [high + 0.6, high + 0.7], 0xa9acad);
    // White slats carry the name on the roof.
    let (v, o, low) = (-18.3, -10.3, high + 0.8);
    for i in js::range(0., 14.) {
        e.block(Mat::PAINT, [LEFT - 0.9, LEFT - 0.84], [v, o], [low + i * 0.27, low + i * 0.27 + 0.13], 0xe8ebeb);
    }
    for q in [v, (v + o) / 2., o] {
        e.block(Mat::PAINT, [LEFT - 0.84, LEFT - 0.72], [q - 0.05, q + 0.05], [low - 0.1, low + 3.7], 0xd5d9d9);
        e.b.rod(Mat::PAINT, e.p(LEFT - 0.78, q, low + 3.2), e.p(LEFT + 1.6, q, low - 0.1), 0.05, 0xd5d9d9, 0.);
    }
    e.print(letters(e.b, true), [LEFT - 0.98, (v + o) / 2.], [low + 0.6, low + 3.1], o - v - 0.2, js::atan2(-ALONG[0], -ALONG[1]));
}

/// Terrace, steps and ramp, the covered way to the bus stop and the pillar.
fn forecourt(e: &House) {
    let low = |u: f64, v: f64| e.ground(u, v) - 0.3;
    e.block(Mat::BASE, [-31., 12.], [-0.2, 2.6], [js::min(low(-31., 2.6), low(12., 2.6)), 0.], STONE);
    // Steps in front of the doors.
    let drop = js::max(0., -e.ground(0., 4.6));
    let count = js::max(1., js::ceil(drop / 0.165));
    for i in js::range(0., count) {
        let h = -drop * (i + 1.) / (count + 1.);
        e.block(Mat::GRANITE, [-8., 8.], [2.6 + i * 0.33, 2.96 + i * 0.33], [h - 0.5, h], 0xb9b7b1);
    }
    for u in [-8.1, 8.1] {
        let v = 2.7 + count * 0.33;
        e.b.rod(Mat::STEEL, e.p(u, 2.6, 0.9), e.p(u, v, 0.9 - drop), 0.03, 0xc4c8c9, 0.);
        for (q, h) in [(2.6, 0.), (v, -drop)] {
            e.b.rod(Mat::STEEL, e.p(u, q, h), e.p(u, q, h + 0.9), 0.025, 0xc4c8c9, 0.);
        }
    }
    // Ramp falling to the right behind a low stone wall.
    let end = 46.;
    let slope = |u: f64| js::max(e.ground(u, 1.5) + 0.05, -(u - 12.) / 14.);
    for u in js::upto(12., end, 2.) {
        let w = u + 2.;
        e.quad(Mat::BASE, [[u, 2.6, slope(u)], [w, 2.6, slope(w)], [w, 0., slope(w)], [u, 0., slope(u)]], 0xb5b3ad);
        let h = js::max(slope(u), slope(w));
        e.block(Mat::BASE, [u, w], [2.6, 2.85], [low(u, 2.7), h + 0.12], STONE);
        e.b.rod(Mat::STEEL, e.p(u, 2.72, slope(u) + 1.), e.p(w, 2.72, slope(w) + 1.), 0.03, 0xc4c8c9, 0.);
        e.b.rod(Mat::STEEL, e.p(u, 2.72, slope(u)), e.p(u, 2.72, slope(u) + 1.), 0.025, 0xc4c8c9, 0.);
    }
    // Pale slabs with darker bands.
    for u in js::upto(-33., 44., 2.75) {
        for (k, v) in js::upto(2.86, 15., 2.4).enumerate() {
            let q = |u: f64, v: f64| [u, v, e.ground(u, v) + 0.07];
            let color = if (js::round(u / 2.75) as i64 + k as i64) % 4 == 0 { 0x9d9b96 } else { 0xc4c1ba };
            e.quad(Mat::TILE, [q(u, v), q(u + 2.75, v), q(u + 2.75, v + 2.4), q(u, v + 2.4)], color);
        }
    }
    // Cream roofs on white posts with steel feet (19770 and 19771).
    let roof = |[u, w]: [f64; 2], [v, o]: [f64; 2], h: f64, posts: &[f64]| {
        e.block(Mat::PAINT, [u, w], [v, o], [h, h + 0.42], 0xcfc6bb);
        for &q in posts {
            for o in [v + 0.5, o - 0.5] {
                let foot = e.ground(q, o);
                e.post(q, o, [foot, h], 0.12, WHITE);
                e.b.rod(Mat::STEEL, e.p(q, o, foot), e.p(q, o, foot + 0.32), 0.21, 0x9aa0a2, 0.);
            }
        }
    };
    let h = e.ground(0., 9.) + 3.3;
    roof([-14., 36.], [8.4, 11.4], h, &[-13., -7.5, -2., 3.5, 9., 14.5, 20., 25.5, 31.]);
    roof([-2., 2.6], [5.4, 8.4], h + 0.01, &[-1.4, 2.]);
    roof([33., 39.5], [6.6, 14.], h + 0.4, &[34., 38.5]);
    // Dark bus shelter beyond.
    let foot = e.ground(52., 13.);
    e.block(Mat::PAINT, [42., 62.], [11.6, 14.4], [foot + 2.7, foot + 2.84], 0x3d4144);
    for u in js::upto(42.4, 62., 3.84) {
        e.block(Mat::PAINT, [u - 0.06, u + 0.06], [11.8, 11.92], [e.ground(u, 11.8) - 0.1, foot + 2.7], 0x4a4e51);
    }
    e.block(Mat::GLASS, [42.4, 61.6], [11.84, 11.88], [foot + 0.35, foot + 2.3], 0xa9c2bf);
    pillar(e, -27., 13.);
}

fn pillar(e: &House, u: f64, v: f64) {
    let foot = e.ground(u, v);
    e.block(Mat::PAINT, [u - 0.22, u + 0.22], [v - 0.8, v + 0.8], [foot - 0.2, foot + 8.], 0x565c61);
    let key = mat("Chowol pillar");
    if !e.b.kit.has(key) {
        let map = canvas_map(192., 768., |p, w, h| {
            p.set_fill_style(hex(0x2370c4));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(hex(0xf5f7f7));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.set_font(font(128.));
            for (i, t) in ["초", "월", "역"].into_iter().enumerate() {
                p.fill_text(t, w / 2., 130. + 142. * i as f64, None);
            }
            p.set_font(font(38.));
            for (i, t) in ["Chowol", "Station", "草月驛"].into_iter().enumerate() {
                p.fill_text(t, w / 2., 590. + 46. * i as f64, None);
            }
        });
        e.b.kit.sign("Chowol pillar", &Arc::new(map), 0.92);
    }
    e.b.own_sign(key);
    e.block(key, [u - 0.23, u + 0.23], [v - 0.74, v + 0.74], [foot + 1.95, foot + 7.9], 0xffffff);
}

fn font(size: f64) -> Font {
    Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, size)
}
/// Raised blue letters, cut out so that the panels or slats show between them.
fn letters(b: &Batch, small: bool) -> Mat {
    let id = if small { "Chowol roof letters" } else { "Chowol letters" };
    let key = mat(id);
    if b.kit.has(key) {
        b.own_sign(key);
        return key;
    }
    let map = canvas_map(1024., 288., |p, w, _| {
        p.set_fill_style(hex(0x1f63b8));
        p.set_text_align(Align::Center);
        p.set_text_baseline(Baseline::Middle);
        p.set_font(font(196.));
        for (i, t) in ["초", "월", "역"].into_iter().enumerate() {
            p.fill_text(t, w / 2. + (i as f64 - 1.) * 282., 100., None);
        }
        p.set_font(font(70.));
        p.fill_text("Chowol Station  草月驛", w / 2., 242., w - 30.);
    });
    b.kit.set(id, Material { map: Some(Arc::new(map)), roughness: 0.5, alpha_test: 0.5, ..Material::standard() });
    b.own_sign(key);
    key
}
fn gate(b: &Batch, exit: &str) -> Mat {
    let id = format!("Chowol gate {exit}");
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 124., |p, w, h| {
            p.set_fill_style(hex(0x2467b5));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(hex(0xf5f7f7));
            p.set_text_baseline(Baseline::Middle);
            p.set_text_align(Align::Left);
            p.set_font(font(76.));
            p.fill_text("초월", 200., h / 2., None);
            p.set_font(font(34.));
            p.fill_text("Chowol", 390., 38., None);
            p.fill_text("草月 チョウォル", 390., 86., None);
            p.set_text_align(Align::Right);
            p.fill_text("출입구", 910., 38., None);
            p.set_font(font(28.));
            p.fill_text("Entrance", 910., 86., None);
            p.set_font(font(92.));
            p.fill_text(exit, 980., h / 2., None);
        });
        b.kit.sign(&id, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    key
}
