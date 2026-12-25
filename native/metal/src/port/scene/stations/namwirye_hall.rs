//! src/scene/stations/namwirye-hall.ts
use crate::course::Platform;
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::signs::SignKey;
use crate::scene::stations::namwirye_cladding::Cladding;

const PANEL: u32 = 0xe6e7e4;
const STRIPE: u32 = 0xa49d90;
const PANE: u32 = 0x7fb3c4;
const DARK: u32 = 0x23343d;
const LINE: u32 = 0xc3c6c4;
// OSM building outline, 84 by 35 m, beside the Bokjeong-bound platform.
// t runs towards Sanseong and q away from the centre of the tracks.
// Elevations are estimated from the visits of December 2021 and January
// 2022: a leaning panelled block at the Sanseong end and a concave glass
// front towards Bokjeong, both carried on round columns.
const BACK: f64 = 12.5;
const NEAR: f64 = -49.;
const FAR: f64 = 31.;
const LEAN: f64 = 4.4;
const SPLIT: f64 = -1.;
const UNDER: f64 = 2.35;
fn front(t: f64) -> f64 {
    33. + 13. * js::pow((t + 7.) / 42., 2.)
}
fn roof(t: f64) -> f64 {
    13.7 + (t - NEAR) * 0.0225
}
/// Metres along the curved front from its Bokjeong end.
fn along(t: f64) -> f64 {
    let n = js::max(1., js::ceil((t - NEAR) / 0.5));
    let step = (t - NEAR) / n;
    js::range(0., n).map(|i| js::hypot(&[step, front(NEAR + step * (i + 1.)) - front(NEAR + step * i)])).sum()
}
pub fn namwirye_hall(b: &Batch, st: &Platform, center: f64, name: SignKey) {
    let dir = b.course.dir;
    let at = |t: f64| st.d + t * dir;
    let x = |q: f64| center + dir * q;
    let p = &|t: f64, q: f64, y: f64| b.coord(at(t), x(q), y);
    let top = |q: f64, t: f64| p(t, q, roof(t));
    let n = 20.;
    let seg = |i: f64| NEAR + (FAR - NEAR) * i / n;
    // A band on the curved front, kept a little proud of the wall.
    let band = |key: Mat, from: f64, to: f64, low: f64, high: f64, color: u32, proud: f64| {
        let parts = js::max(1., js::ceil((to - from) / 4.));
        for i in js::range(0., parts) {
            let u = from + (to - from) * i / parts;
            let v = from + (to - from) * (i + 1.) / parts;
            let lift = |t: f64, y: f64| js::min(y, roof(t));
            b.quad(
                key,
                p(u, front(u) + proud, low),
                p(v, front(v) + proud, low),
                p(v, front(v) + proud, lift(v, high)),
                p(u, front(u) + proud, lift(u, high)),
                color,
                1.,
            );
        }
    };
    let mut skin = Cladding::default();
    for i in js::range(0., n) {
        let u = seg(i);
        let v = seg(i + 1.);
        b.quad(Mat::BASE, top(BACK, u), top(BACK, v), top(front(v), v), top(front(u), u), 0xb9bcba, 1.);
        b.quad(Mat::BASE, p(u, BACK, UNDER), p(v, BACK, UNDER), p(v, front(v), UNDER), p(u, front(u), UNDER), 0x5c6163, 1.);
        // The platform hall opens through the lower back wall.
        let low = if u < 13. && v > -13. { 7.6 } else { UNDER };
        skin.quad([
            (p(u, BACK, low), [u, low]),
            (p(v, BACK, low), [v, low]),
            (top(BACK, v), [v, roof(v)]),
            (top(BACK, u), [u, roof(u)]),
        ]);
    }
    // Curtain wall between the white sill and the parapet.
    let mut clad = |from: f64, to: f64, low: f64, high: f64| {
        let parts = js::max(1., js::ceil((to - from) / 4.));
        for i in js::range(0., parts) {
            let u = from + (to - from) * i / parts;
            let v = from + (to - from) * (i + 1.) / parts;
            let (h, k) = (js::min(high, roof(u)), js::min(high, roof(v)));
            skin.quad([
                (p(u, front(u), low), [along(u), low]),
                (p(v, front(v), low), [along(v), low]),
                (p(v, front(v), k), [along(v), k]),
                (p(u, front(u), h), [along(u), h]),
            ]);
        }
    };
    clad(NEAR, FAR, UNDER, 4.55);
    clad(NEAR, SPLIT, 11.3, 20.);
    clad(SPLIT, FAR, 4.55, 20.);
    band(Mat::PAINT, NEAR, SPLIT, 4.55, 11.3, PANE, 0.);
    for t in js::upto(NEAR, SPLIT, 2.35) {
        b.rod(Mat::BASE, p(t, front(t) + 0.05, 4.5), p(t, front(t) + 0.05, 11.35), 0.05, 0x7f9aa5, 0.09);
    }
    for y in [6.8, 9.05] {
        for t in js::upto(NEAR, SPLIT - 0.1, 4.) {
            let v = js::min(SPLIT, t + 4.);
            b.rod(Mat::BASE, p(t, front(t) + 0.05, y), p(v, front(v) + 0.05, y), 0.045, 0x7f9aa5, 0.08);
        }
    }
    // The scattered buff panels.
    let rng = random(821.);
    for i in (0..24).map(f64::from) {
        let row = i % 8.;
        let y = 2.95 + row * 1.35;
        let t = SPLIT + 2. + rng.next() * 25.;
        let l = 2.6 + rng.next() * 5.2;
        if row == 6. && t < 21. {
            continue;
        }
        band(Mat::BASE, t, js::min(FAR - 0.3, t + l), y, y + 0.52, STRIPE, 0.03);
    }
    for i in (0..5).map(f64::from) {
        band(Mat::BASE, NEAR + 3. + i * 9.3, NEAR + 6. + i * 9.3 + rng.next() * 2., 12.3, 12.7, STRIPE, 0.03);
    }
    // Shaded balcony below the name on the road side.
    band(Mat::PAINT, 5., 19., 10.55, 12.6, DARK, 0.04);
    for t in js::through(5., 19., 3.5) {
        b.rod(Mat::BASE, p(t, front(t) + 0.1, 10.5), p(t, front(t) + 0.1, 12.65), 0.28, PANEL, 0.32);
    }
    end(b, p, &mut skin);
    // Rear corner towards Bokjeong and the lift head above the roof.
    skin.quad([
        (p(NEAR, BACK, UNDER), [BACK, UNDER]),
        (p(NEAR, front(NEAR), UNDER), [front(NEAR), UNDER]),
        (p(NEAR, front(NEAR), roof(NEAR)), [front(NEAR), roof(NEAR)]),
        (p(NEAR, BACK, roof(NEAR)), [BACK, roof(NEAR)]),
    ]);
    skin.finish(b, PANEL);
    b.quad(
        Mat::PAINT,
        p(NEAR - 0.03, front(NEAR) - 13., 4.55),
        p(NEAR - 0.03, front(NEAR) - 0.4, 4.55),
        p(NEAR - 0.03, front(NEAR) - 0.4, 11.3),
        p(NEAR - 0.03, front(NEAR) - 13., 11.3),
        PANE,
        1.,
    );
    b.box_(Mat::BASE, at(1.), x(front(1.) - 6.), roof(1.) + 1.6, 5.4, 3.2, 4.6, PANEL);
    for i in js::range(0., n) {
        let u = seg(i);
        let v = seg(i + 1.);
        for h in [0.55, 1.05] {
            b.rod(Mat::STEEL, p(u, front(u) - 0.3, roof(u) + h), p(v, front(v) - 0.3, roof(v) + h), 0.02, 0xb5babb, 0.);
        }
        b.rod(Mat::STEEL, p(u, front(u) - 0.3, roof(u)), p(u, front(u) - 0.3, roof(u) + 1.05), 0.02, 0xb5babb, 0.);
    }
    // Set-back ground floor, columns and the covered stair to exit 3.
    for i in js::range(0., n) {
        let u = seg(i);
        let v = seg(i + 1.);
        let glazed = v <= SPLIT;
        b.quad(
            if glazed { Mat::PAINT } else { Mat::BASE },
            p(u, front(u) - 7., -3.4),
            p(v, front(v) - 7., -3.4),
            p(v, front(v) - 7., UNDER),
            p(u, front(u) - 7., UNDER),
            if glazed { 0x35555f } else { 0xc6c7c3 },
            1.,
        );
    }
    for t in js::upto(NEAR + 2., FAR, 8.3) {
        let q = front(t) - 1.35;
        b.pole(Mat::BASE, at(t), x(q), (UNDER - 3.4) / 2., 0.47, UNDER + 3.4, 0xdadbd8);
    }
    // The end over the car park shelters a panelled wall with service doors.
    let inner = FAR - 3.2;
    let reach = front(FAR) - 7.;
    let ground = |q0: f64, q1: f64, y0: f64, y1: f64, color: u32, key: Mat, out: f64| {
        let t = inner + out;
        b.quad(key, p(t, q0, y0), p(t, q1, y0), p(t, q1, y1), p(t, q0, y1), color, 1.);
    };
    ground(BACK, reach, -3.4, UNDER, 0xd9dad6, Mat::BASE, 0.);
    for y in [-2., -0.6, 0.8] {
        b.rod(Mat::BASE, p(inner + 0.012, BACK, y), p(inner + 0.012, reach, y), 0.012, LINE, 0.03);
    }
    ground(BACK + 4.2, BACK + 5.3, -3.4, -1.1, 0x8f979a, Mat::PAINT, 0.03);
    ground(BACK + 7.2, BACK + 9.6, -3.4, -0.6, 0x9aa1a3, Mat::PAINT, 0.03);
    for q in [BACK + 1.6, BACK + 10.4, BACK + 18.6] {
        b.pole(Mat::BASE, at(FAR - 1.1), x(q), (UNDER - 3.4) / 2., 0.47, UNDER + 3.4, 0xdadbd8);
    }
    b.face(name, at(FAR + LEAN * 0.95 + 0.12), x(BACK + 5.6), 14.2, 8.4, 1.68, if dir > 0. { PI } else { 0. }, 0xe1e3e0, 0.);
    stair(b, p, &|t, low, high, y| b.box_(Mat::CEMENT, at(t), x((low + high) / 2.), y, high - low, 0.15, 0.66, 0xb4b5b1));
}

/// The end wall leans out over the car park, with one tall window.
fn end(b: &Batch, p: &dyn Fn(f64, f64, f64) -> Vector3, skin: &mut Cladding) {
    let h = roof(FAR + LEAN);
    let lead = |y: f64| FAR + LEAN * (y - UNDER) / (h - UNDER);
    let f = front(FAR);
    let fh = front(FAR + LEAN) - 0.6;
    let edge = |y: f64| f + (fh - f) * (y - UNDER) / (h - UNDER);
    skin.quad([
        (p(FAR, BACK, UNDER), [BACK, UNDER]),
        (p(FAR, f, UNDER), [f, UNDER]),
        (p(FAR + LEAN, fh, h), [fh, h]),
        (p(FAR + LEAN, BACK, h), [BACK, h]),
    ]);
    let far = along(FAR);
    skin.quad([
        (p(FAR, f, UNDER), [far, UNDER]),
        (p(FAR, f, UNDER), [far, UNDER]),
        (p(FAR + LEAN, fh, h), [far + LEAN, h]),
        (p(FAR, f, roof(FAR)), [far, roof(FAR)]),
    ]);
    skin.quad([
        (p(FAR, BACK, UNDER), [FAR, UNDER]),
        (p(FAR, BACK, UNDER), [FAR, UNDER]),
        (p(FAR + LEAN, BACK, h), [FAR + LEAN, h]),
        (p(FAR, BACK, roof(FAR)), [FAR, roof(FAR)]),
    ]);
    b.quad(Mat::BASE, p(FAR, BACK, roof(FAR)), p(FAR + LEAN, BACK, h), p(FAR + LEAN, fh, h), p(FAR, f, roof(FAR)), 0xb9bcba, 1.);
    let face = |q: f64, y: f64, out: f64| p(lead(y) + out, q, y);
    let l = BACK + 10.6;
    let r = BACK + 21.4;
    b.quad(Mat::PAINT, face(l, 5.1, 0.05), face(r, 5.1, 0.05), face(r, 12.7, 0.05), face(l, 12.7, 0.05), 0x25393f, 1.);
    for i in (0..=5).map(f64::from) {
        let q = l + (r - l) * i / 5.;
        b.rod(Mat::BASE, face(q, 5.1, 0.08), face(q, 12.7, 0.08), 0.03, 0x73858b, 0.06);
    }
    for y in [5.1, 7., 8.9, 10.8, 12.7] {
        b.rod(Mat::BASE, face(l, y, 0.08), face(r, y, 0.08), 0.03, 0x73858b, 0.06);
    }
    let rng = random(1218.);
    for i in (0..14).map(f64::from) {
        let y = 3.05 + i % 8. * 1.35;
        let left = i % 2. == 0.;
        let w = 2. + rng.next() * 4.4;
        if y > h - 1. {
            continue;
        }
        let q = if left { BACK + 0.8 + rng.next() * (8.8 - w) } else { r + 0.9 + rng.next() * js::max(0.2, edge(y) - r - w - 1.8) };
        b.quad(Mat::BASE, face(q, y, 0.03), face(q + w, y, 0.03), face(q + w, y + 0.46, 0.03), face(q, y + 0.46, 0.03), STRIPE, 1.);
    }
}

fn stair(b: &Batch, p: &dyn Fn(f64, f64, f64) -> Vector3, tread: &dyn Fn(f64, f64, f64, f64)) {
    let low = 20.;
    let high = 5.;
    let rise = |t: f64| -2.1 + (low - t) * (4.55 + 2.1) / (low - high);
    let q0 = front(12.) + 0.5;
    let q1 = q0 + 3.5;
    for q in [q0, q1] {
        b.quad(
            Mat::BASE,
            p(low, q, rise(low) - 0.5),
            p(high, q, rise(high) - 0.5),
            p(high, q, rise(high) + 1.),
            p(low, q, rise(low) + 1.),
            PANEL,
            1.,
        );
        b.quad(
            Mat::GLASS,
            p(low, q, rise(low) + 1.),
            p(high, q, rise(high) + 1.),
            p(high, q, rise(high) + 1.7),
            p(low, q, rise(low) + 1.7),
            0x9fc0c4,
            1.,
        );
        b.quad(
            Mat::BASE,
            p(low, q, rise(low) + 3.1),
            p(high, q, rise(high) + 3.1),
            p(high, q, rise(high) + 3.9),
            p(low, q, rise(low) + 3.9),
            PANEL,
            1.,
        );
        b.quad(
            Mat::BASE,
            p(high, q, rise(high) - 0.5),
            p(SPLIT - 3., q, rise(high) - 0.5),
            p(SPLIT - 3., q, rise(high) + 1.),
            p(high, q, rise(high) + 1.),
            PANEL,
            1.,
        );
        b.quad(
            Mat::BASE,
            p(high, q, rise(high) + 3.1),
            p(SPLIT - 3., q, rise(high) + 3.1),
            p(SPLIT - 3., q, rise(high) + 3.9),
            p(high, q, rise(high) + 3.9),
            PANEL,
            1.,
        );
        for t in [low - 0.3, high, SPLIT - 3.] {
            b.rod(Mat::BASE, p(t, q, rise(js::max(high, t)) - 0.4), p(t, q, rise(js::max(high, t)) + 3.4), 0.24, PANEL, 0.4);
        }
    }
    for (y, color) in [(-0.45, 0x8b8e8d), (3.9, 0xc9ccca), (3.12, 0xd6d8d5)] {
        b.quad(
            Mat::BASE,
            p(low, q0, rise(low) + y),
            p(high, q0, rise(high) + y),
            p(high, q1, rise(high) + y),
            p(low, q1, rise(low) + y),
            color,
            1.,
        );
        b.quad(
            Mat::BASE,
            p(high, q0, rise(high) + y),
            p(SPLIT - 3., q0, rise(high) + y),
            p(SPLIT - 3., q1, rise(high) + y),
            p(high, q1, rise(high) + y),
            color,
            1.,
        );
    }
    for i in (0..24).map(f64::from) {
        let t = low - (i + 0.5) * (low - high) / 24.;
        tread(t, q0 + 0.1, q1 - 0.1, rise(t));
    }
    for t in [high - 0.6, SPLIT - 2.6] {
        b.rod(Mat::BASE, p(t, q1 - 0.5, -3.), p(t, q1 - 0.5, rise(high) - 0.4), 0.34, 0xdadbd8, 0.68);
    }
}
