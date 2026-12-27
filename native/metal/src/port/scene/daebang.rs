//! src/scene/daebang.ts
use super::geometry::{Batch, P, Sweep};
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, WEB_LOOK};
use crate::seoul::daebang_profile::{NORTH, SOUTH};
use crate::seoul::map::l1::open_roads;

// Between Noryangjin and Singil the Gyeongbu main pair drops below the four
// Line 1 tracks and passes underneath. Every service draws the pair it runs
// on itself and the others from the mapped yard tracks, so the rail levels
// of both have to be known here. Centres of the main and of the local pair,
// [x, z, rail level], every 50 m from 400 m past the Noryangjin stop.
#[rustfmt::skip]
const MAIN: [[f64; 3]; 34] = [
    [-3630.9, 5783.9, 26.], [-3679.9, 5776., 26.1], [-3728.3, 5763.9, 26.], [-3776.5, 5750.6, 25.5], [-3824.9, 5737.6, 25.],
    [-3873.8, 5726.3, 24.4], [-3923.5, 5719.4, 23.9], [-3973.7, 5718.4, 23.4], [-4023.8, 5723., 22.8], [-4073.2, 5732.2, 22.3],
    [-4121.7, 5744.9, 21.7], [-4169.6, 5759.5, 21.2], [-4217.4, 5774.3, 20.7], [-4265.2, 5788.9, 20.1], [-4312.9, 5803.9, 19.9],
    [-4360.4, 5819.8, 19.9], [-4407.8, 5836.4, 19.9], [-4455.2, 5851.9, 19.9], [-4503.3, 5864.1, 19.9], [-4552.4, 5870.8, 19.9],
    [-4602., 5871.8, 19.9], [-4651.7, 5867.9, 19.9], [-4700.8, 5859.4, 19.9], [-4748.8, 5846.3, 20.1], [-4795.4, 5828.8, 20.4],
    [-4840., 5807., 20.6], [-4882.2, 5780.8, 20.8], [-4921.7, 5750.6, 21.], [-4958.9, 5717.5, 21.3], [-4994.6, 5682.4, 21.5],
    [-5029.6, 5646.5, 21.7], [-5065.3, 5611.2, 22.], [-5102.8, 5578.1, 22.2], [-5143., 5548.3, 22.3],
];
#[rustfmt::skip]
const LOCAL: [[f64; 3]; 34] = [
    [-3629.8, 5799.5, 26.], [-3679.8, 5801.3, 26.1], [-3729.8, 5802.8, 26.2], [-3779.7, 5804.1, 26.3], [-3829.7, 5805.5, 26.4],
    [-3879.7, 5807., 26.5], [-3929.7, 5808.5, 26.6], [-3979.6, 5810., 26.7], [-4029.6, 5811.5, 26.8], [-4079.6, 5813.1, 26.9],
    [-4129.6, 5814.7, 27.], [-4179.6, 5816.7, 27.], [-4229.5, 5819., 27.1], [-4279.5, 5821.8, 27.2], [-4329.4, 5824.8, 27.3],
    [-4379.3, 5827.7, 27.4], [-4429.2, 5830.2, 27.5], [-4479.1, 5832.5, 27.5], [-4529., 5834.5, 27.5], [-4579., 5836.1, 27.5],
    [-4629., 5836.4, 27.5], [-4678.6, 5833., 27.5], [-4727.3, 5823.5, 27.2], [-4774.5, 5807.8, 26.7], [-4819.3, 5786.2, 26.2],
    [-4861.2, 5759.3, 25.7], [-4900., 5728., 25.2], [-4936.4, 5693.8, 24.7], [-4971.7, 5658.4, 24.2], [-5006.8, 5622.7, 23.7],
    [-5042.7, 5587.8, 23.2], [-5080.2, 5554.6, 22.7], [-5120., 5524., 22.3], [-5162., 5496.7, 22.3],
];
// Outside of the walls, top of the roof slab.
const HALF: f64 = 7.6;
const ROOF: f64 = 26.5;

fn length() -> f64 {
    js::hypot(&[SOUTH[0] - NORTH[0], SOUTH[1] - NORTH[1]])
}

struct Beside {
    distance: f64,
    offset: f64,
    y: f64,
}
// Foot of the perpendicular: distance to the right of travel and level.
fn beside(road: &[[f64; 3]], x: f64, z: f64) -> Beside {
    let (mut best, mut offset, mut y) = (f64::INFINITY, 0., 0.);
    for i in 1..road.len() {
        let ([a, b, h], [u, v, k]) = (road[i - 1], road[i]);
        let (dx, dz) = (u - a, v - b);
        let l = dx * dx + dz * dz;
        let f = ((x - a) * dx + (z - b) * dz) / l;
        if f < -0.05 && i == 1 || f > 1.05 && i == road.len() - 1 {
            continue;
        }
        let t = js::max(0., js::min(1., f));
        let (px, pz) = (x - a - dx * t, z - b - dz * t);
        let r = px * px + pz * pz;
        if r < best {
            best = r;
            y = mix(h, k, t);
            offset = (pz * dx - px * dz) / l.sqrt();
        }
    }
    Beside { distance: best.sqrt(), offset, y }
}

struct Along {
    x: f64,
    z: f64,
    dx: f64,
    dz: f64,
}
// Walk along the main pair from a point beside it, southwards when positive.
fn walk(x: f64, z: f64, s: f64) -> Along {
    let (mut from, mut best, mut d) = (0., f64::INFINITY, 0.);
    let mut at = [0.; MAIN.len()];
    for i in 1..MAIN.len() {
        d += js::hypot(&[MAIN[i][0] - MAIN[i - 1][0], MAIN[i][1] - MAIN[i - 1][1]]);
        at[i] = d;
    }
    for i in 1..MAIN.len() {
        let ([a, b, _], [u, v, _]) = (MAIN[i - 1], MAIN[i]);
        let l = at[i] - at[i - 1];
        let f = js::max(0., js::min(1., ((x - a) * (u - a) + (z - b) * (v - b)) / (l * l)));
        let r = js::hypot(&[a + (u - a) * f - x, b + (v - b) * f - z]);
        if r < best {
            best = r;
            from = at[i - 1] + f * l;
        }
    }
    let t = from + s;
    let mut i = 1;
    while i < MAIN.len() - 1 && at[i] < t {
        i += 1;
    }
    let ([a, b, _], [u, v, _]) = (MAIN[i - 1], MAIN[i]);
    let l = at[i] - at[i - 1];
    let f = (t - at[i - 1]) / l;
    if !WEB_LOOK && i > 1 && i < MAIN.len() - 1 {
        // The points lie 50 m apart on a curve. Round it, or the walls break at every one of them.
        let turn = |k: usize| [0, 1].map(|n| (MAIN[k + 1][n] - MAIN[k - 1][n]) / 2.);
        let (m, n) = (turn(i - 1), turn(i));
        let on = |k: usize| {
            let (p, q) = (MAIN[i - 1][k], MAIN[i][k]);
            let (g, h) = (f * f, f * f * f);
            let place = (2. * h - 3. * g + 1.) * p + (h - 2. * g + f) * m[k] + (3. * g - 2. * h) * q + (h - g) * n[k];
            (place, 6. * (g - f) * (p - q) + (3. * g - 4. * f + 1.) * m[k] + (3. * g - 2. * f) * n[k])
        };
        let ((x, dx), (z, dz)) = (on(0), on(1));
        let r = js::hypot(&[dx, dz]);
        return Along { x, z, dx: dx / r, dz: dz / r };
    }
    Along { x: mix(a, u, f), z: mix(b, v, f), dx: (u - a) / l, dz: (v - b) / l }
}

// Metres past the north mouth.
fn past(x: f64, z: f64, length: f64) -> f64 {
    let (tx, tz) = ((SOUTH[0] - NORTH[0]) / length, (SOUTH[1] - NORTH[1]) / length);
    (x - NORTH[0]) * tx + (z - NORTH[1]) * tz
}

/// Rail level of a mapped track beside the player in this stretch.
pub fn daebang_rail(c: &Course, x: f64, z: f64) -> Option<f64> {
    if c.track.han.is_none() || x > -3600. || x < -5200. || !(5480. ..=5900.).contains(&z) {
        return None;
    }
    // The map leaves out tracks in a tunnel, so between the mouths it shows
    // the upper ones only.
    let (low, length) = (beside(&MAIN, x, z), length());
    let s = past(x, z, length);
    if low.distance < 4.6 && (s < 3. || s > length - 3.) {
        return Some(low.y);
    }
    // The express pair lies 6 to 18 m to the left of the local centre line.
    let high = beside(&LOCAL, x, z);
    (high.offset > -21. && high.offset < 5. && high.distance < 21.).then_some(high.y)
}
/// Level of the roof slab, for a piece of track centred over the underpass.
/// The margin takes in pieces that overlap the edge at a shallow angle.
pub fn underpass_roof(x: f64, z: f64) -> Option<f64> {
    let length = length();
    let s = past(x, z, length);
    (s >= 0. && s <= length && beside(&MAIN, x, z).distance <= HALF + 4.).then_some(ROOF)
}
/// 지하도의 천장 판 밑면의 높이와, 어귀 밖에서 거기까지 내려가는 몫. 본선의 위치에서만 있다.
pub fn under_the_slab(c: &Course, x: f64, z: f64) -> Option<[f64; 2]> {
    /// 가선이 어귀 앞에서 내려가는 거리. 추정.
    const EASE: f64 = 30.;
    if WEB_LOOK || c.track.han.is_none() || !in_the_box(x, z, EASE) || beside(&MAIN, x, z).distance > HALF {
        return None;
    }
    let (length, s) = (length(), past(x, z, length()));
    Some([ROOF - 0.7, 1. - smoothstep(js::max(-s, s - length), 2., EASE)])
}
/// Where the mains are inside the box, or within `reach` metres of one of its mouths.
pub fn in_the_box(x: f64, z: f64, reach: f64) -> bool {
    let length = length();
    (-reach..=length + reach).contains(&past(x, z, length))
}
/// From here on, in metres past the north mouth, the side of the box towards the street is open.
const OPEN_FROM: f64 = 100.;
/// The outer wall of the station towards the mains: blocks up to the windows with two teal bands
/// (41423, 22049, 22050). `x` is the back of a platform on side `s`, `sill` the foot of its windows.
/// The sizes of the blocks and the height of the lower band are estimates.
pub fn wall_to_the_mains(b: &Batch, x: f64, s: f64, a: f64, z: f64, sill: f64) {
    const OUT: f64 = 0.12;
    const DEEP: f64 = -20.;
    let mid = (a + z) / 2.;
    let [out, inside] = [x, 0.].map(|q| b.coord(mid, q, 0.)).map(|p| beside(&MAIN, p.x, p.z).distance);
    if WEB_LOOK || out >= inside {
        return;
    }
    let q = x + s * OUT;
    // Down to the ballast of the mains, or to the roof over them.
    let low = |d: f64| {
        let p = b.coord(d, q, 0.);
        let Beside { distance, y, .. } = beside(&MAIN, p.x, p.z);
        let level = if distance < TROUGH && in_the_box(p.x, p.z, 2.) { ROOF } else { y - 0.9 };
        js::min(level - b.frame(d).y, sill - 0.5)
    };
    let foot = |d: f64, _: f64, y: f64| if y == DEEP { low(d) } else { y };
    let form = Sweep { height: Some(&foot), ..Sweep::default() };
    b.sweep_with(Mat::BASE, a, z, &[P(x, sill), P(q, sill), P(q, DEEP)], 0xd9d8d1, 2., 2.4, form);
    let strip = |h: f64, tall: f64, out: f64, color: u32| {
        let p = q + s * out;
        b.sweep(Mat::BASE, a, z, &[P(q, h + tall), P(p, h + tall), P(p, h), P(q, h)], color, 2., 2.4);
    };
    let floor = [a, mid, z].map(low).into_iter().fold(f64::NEG_INFINITY, f64::max);
    for i in js::upto(1., js::max(1., js::floor((sill - floor) / 0.6)), 1.) {
        strip(sill - i * 0.6, 0.014, 0.004, 0xa9a8a1);
    }
    for (h, tall) in [(sill - 0.42, 0.34), (sill - 2.5, 0.26)] {
        if h > floor {
            strip(h, tall, 0.03, 0x2b8c88);
        }
    }
    for (i, d) in js::upto(a + 0.6, z, 1.2).enumerate() {
        let (foot, pier) = (low(d), i % 5 == 4);
        let (l, w) = if pier { (0.34, 0.05) } else { (0.014, 0.008) };
        b.box_(Mat::BASE, d, q, (sill - 0.45 + foot) / 2., w, sill - 0.45 - foot, l, if pier { 0xe2e1da } else { 0xa9a8a1 });
    }
}
/// Length of the ramps between retaining walls outside the mouths.
pub const RAMP: f64 = 46.;
/// From the middle of the mains to the outside of those walls and of the box.
pub const TROUGH: f64 = 8.1;
/// The mains where they lie in the box or on its ramps: their middle in the layout of `c`, their level
/// over its rails, and the level of the roof slab inside of the box.
pub fn trough(c: &Course, d: f64) -> Option<(f64, f64, Option<f64>)> {
    // One step of a sweep past the mouth, or a slope would still reach in there.
    const PAST: f64 = 3.;
    c.track.han.as_ref()?;
    let [_, _, [p, up], [q, _]] = open_roads(c, d)?;
    if up > -1.5 {
        return None;
    }
    let middle = (p + q) / 2.;
    let at = c.place(d, middle * c.layout_sign(d), 0.);
    if !in_the_box(at.x, at.z, RAMP) {
        return None;
    }
    Some((middle, up, in_the_box(at.x, at.z, PAST).then(|| ROOF - c.frame(d).y)))
}
/// Along the station the hall and its wing stand close on both sides of the mains.
pub fn beside_the_hall(x: f64) -> bool {
    (-4680. ..=-4535.).contains(&x)
}
/// Keep the ground below the ballast of the descending main pair.
pub fn daebang_cut(c: &Course, x: f64, z: f64, ground: f64) -> f64 {
    if c.track.han.is_none() || x > -3600. || x < -5200. || !(5380. ..=6000.).contains(&z) {
        return ground;
    }
    let Beside { distance, y, .. } = beside(&MAIN, x, z);
    js::min(ground, mix(y - 1.5, ground, smoothstep(45., 110., distance)))
}

// Reinforced concrete box with a parapet over each mouth and retaining
// walls beside the ramps. Everything except the plan position is estimated.
pub fn daebang_underpass(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(han) = &c.track.han else { return };
    if ((a + z) / 2. - (han.noryangjin + c.dir * 1140.)).abs() > 400. {
        return;
    }
    let length = length();
    let (concrete, cap) = (0x9b988f, 0xb4b1a6);
    let [nx, nz] = NORTH;
    let owns = |s: f64| {
        let p = walk(nx, nz, s);
        let mut d = han.noryangjin + c.dir * (1090. + s);
        for _ in 0..6 {
            let q = c.frame(d);
            d += (p.x - q.x) * q.dx + (p.z - q.z) * q.dz;
        }
        d >= a && d < z
    };
    let block = |key: Mat, s: f64, q: f64, bottom: f64, top: f64, w: f64, l: f64, color: u32| {
        let p = walk(nx, nz, s);
        b.block(key, p.x - p.dz * q, (bottom + top) / 2., p.z + p.dx * q, w, top - bottom, l, color, js::atan2(p.dx, p.dz));
    };
    let step = length / 28.;
    for i in 0..28 {
        let s = (i as f64 + 0.5) * step;
        if !owns(s) {
            continue;
        }
        for side in [-1., 1.] {
            // Towards the street the box comes out from under the bank of the four tracks, and stands
            // on a row of square posts below a thin beam (22049). Their spacing is an estimate.
            if !WEB_LOOK && side < 0. && s > OPEN_FROM {
                for at in [s - step / 4., s + step / 4.] {
                    block(Mat::CEMENT, at, side * (HALF - 0.3), 18.4, ROOF - 1.05, 0.6, 0.6, concrete);
                }
                block(Mat::CEMENT, s, side * (HALF - 0.3), ROOF - 1.05, ROOF - 0.7, 0.6, step + 0.1, cap);
                continue;
            }
            block(Mat::CEMENT, s, side * (HALF - 0.4), 18.4, ROOF - 0.7, 0.8, step + 0.1, concrete);
        }
        block(Mat::CEMENT, s, 0., ROOF - 0.7, ROOF, 2. * HALF, step + 0.1, concrete);
    }
    for (mouth, out) in [(0., -1.), (length, 1.)] {
        if !owns(mouth) {
            continue;
        }
        block(Mat::CEMENT, mouth + out * 0.3, 0., ROOF - 0.7, ROOF + 0.75, 2. * HALF + 1.6, 0.6, 0xa6a399);
        block(Mat::CEMENT, mouth + out * 0.34, 0., ROOF + 0.75, ROOF + 0.93, 2. * HALF + 1.9, 0.8, cap);
        // The walls of the ramp begin half a metre in front of those of the box and further out.
        for side in [-1., 1.].into_iter().filter(|_| !WEB_LOOK) {
            block(Mat::CEMENT, mouth + out * 0.25, side * (HALF - 0.1), 18.4, ROOF - 0.7, 1.44, 1.2, concrete);
        }
        for side in [-1., 1.] {
            block(Mat::STEEL, mouth + out * 0.3, side * (HALF - 1.), ROOF + 0.93, ROOF + 1.95, 0.06, 0.06, 0x687073);
        }
        for y in [ROOF + 1.4, ROOF + 1.9] {
            block(Mat::STEEL, mouth + out * 0.3, 0., y, y + 0.05, 2. * HALF, 0.05, 0x687073);
        }
        // The box is modelled for the train inside it only. Close it off to
        // everybody else a few metres behind the mouth.
        if han.road != "main" && open_roads(c, (a + z) / 2.).is_none() {
            block(Mat::RUBBER, mouth - out * 5., 0., 18.4, ROOF - 0.7, 2. * HALF - 1.6, 0.3, 0x15171a);
        }
        for i in 0..18 {
            let s = mouth + out * (1.85 + 2.5 * i as f64);
            let top = mix(ROOF + 0.3, 20.9, smoothstep(0., 45., 2.5 * i as f64));
            for side in [-1., 1.] {
                block(Mat::CEMENT, s, side * (HALF + 0.1), 18.4, top, 0.6, 2.7, concrete);
                block(Mat::CEMENT, s, side * (HALF + 0.1), top, top + 0.14, 0.76, 2.7, cap);
            }
        }
    }
}
