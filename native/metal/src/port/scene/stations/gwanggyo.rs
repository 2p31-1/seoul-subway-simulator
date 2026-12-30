//! `src/scene/stations/gwanggyo.ts`.
use crate::canvas::{Pen, css};
use crate::geom::v3;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;
use crate::scene::signs::Signs;
use crate::scene::way::gap_at;

// Gwanggyo (D19), the open terminus of the Shinbundang line. Shapes follow the
// cab video te6Zs1Dt26g 42:06-42:30 and the platform photographs linked in
// docs/seoul-shinbundang-platforms.md. Heights are estimated from the doors.

/// Ratios of the way from Gwanggyo Jungang, from the mouth of the tunnel to the
/// station yard (te6Zs1Dt26g 2496 to 2513 s).
const HOOPS: [f64; 2] = [0.664, 0.845];
/// Steel hoops on a low kerb between the two roads of the cutting.
pub fn gwanggyo_hoops(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if c.line.code != "Kg" {
        return;
    }
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
    let from = at("D18");
    let span = at("D19") - from;
    let [p, q] = HOOPS.map(|r| from + span * r);
    let (u, v) = (js::max(a, js::min(p, q)), js::min(z, js::max(p, q)));
    if v - u < 0.1 {
        return;
    }
    let mid = |d: f64| gap_at(c, d) / 2.;
    let tone = 0xb9ae9f;
    let kerb = [P(-0.42, -0.5), P(-0.42, -0.12), P(0.42, -0.12), P(0.42, -0.5)];
    b.sweep_with(Mat::CEMENT, u, v, &kerb, 0xb0a99b, 2., 2., Sweep { shift: Some(&mid), ..Sweep::default() });
    for d in js::upto(js::ceil(u / 4.5) * 4.5, v, 4.5) {
        let x = mid(d);
        for s in [-1., 1.] {
            b.pole(Mat::STEEL, d, x + s * 0.24, 0.4, 0.034, 1.04, tone);
        }
        b.box_(Mat::STEEL, d, x, 0.93, 0.55, 0.066, 0.066, tone);
        b.box_(Mat::STEEL, d, x, 0.36, 0.46, 0.05, 0.05, tone);
    }
}

/// Full-height windows behind two handrails, between square white posts.
#[allow(clippy::too_many_arguments)]
pub fn gwanggyo_walls(b: &Batch, a: f64, z: f64, lo: f64, hi: f64, f: f64, steel: u32) {
    let n = js::ceil((z - a) / 1.54);
    let pitch = (z - a) / n;
    let frame = 0xd5d8d8;
    for (x, s) in [(lo, -1.), (hi, 1.)] {
        b.sweep(Mat::CEMENT, a, z, &[P(x, 0.9), P(x, f + 0.2), P(x - s * 0.14, f + 0.2), P(x - s * 0.14, f)], 0xb4b2ac, 2., 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(x, f + 0.2), P(x, 5.95)], 0xb9d2d6, 1., 3.2);
        for h in [f + 0.2, f + 1.12, f + 2.62, 5.88] {
            b.sweep(Mat::PAINT, a, z, &[P(x - s * 0.06, h), P(x - s * 0.06, h + 0.07), P(x + s * 0.05, h + 0.07)], frame, 1., 3.2);
        }
        for i in js::range_to(0., n) {
            let (w, l, color) = if i % 4. != 0. { (0.09, 0.07, frame) } else { (0.2, 0.18, steel) };
            b.box_(Mat::PAINT, a + i * pitch, x, (f + 5.95) / 2., w, 5.95 - f, l, color);
        }
        for h in [0.62, 0.92] {
            b.pipe(Mat::STEEL, a, z, x - s * 0.2, f + h, 0.026, 0xc3c7c8);
        }
        for i in js::upto(0., n, 2.) {
            let d = a + i * pitch;
            b.rod(Mat::STEEL, b.coord(d, x, f + 0.92), b.coord(d, x - s * 0.2, f + 0.92), 0.018, 0xa9adae, 0.);
        }
    }
}

/// The name panel on the windows above the handrails: a purple sheet of glass
/// between two sheets of pink flowers (19408, 46509). The next station is
/// written on the side towards it, so to the right on one wall (19408) and to
/// the left on the other (46509). `x` is the plane of the windows and `s` the
/// side they stand on. The sizes are estimates.
pub fn name_panel(b: &Batch, d: f64, x: f64, s: f64, f: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    const WIDE: f64 = 2.5;
    const HIGH: f64 = 0.9;
    // Whether Gwanggyo Jungang lies to the right of a person who faces the wall.
    let o = b.coord(d, x, 0.);
    let (east, front) = (b.coord(d + 1., x, 0.) - o, b.coord(d, x - s * 0.1, 0.) - o);
    let at = |code: &str| b.course.stations.iter().find(|st| st.stop.code == code).map(|st| st.d);
    let ahead = at("D18").zip(at("D19")).is_some_and(|(next, here)| next > here);
    let right = (v3(0., 1., 0.).cross(front).dot(east) > 0.) == ahead;
    let (name, near) = if right { ("Gwanggyo name panel right", 730.) } else { ("Gwanggyo name panel left", 520.) };
    let key = super::nine_desk::sign(b, name, 1250., 450., 0.95, |p| {
        flowers(p, 1250., 450.);
        rect(p, "#8f3a94", 338., 0., 574., 450.);
        for (x, y) in [(358., 20.), (892., 20.), (358., 430.), (892., 430.)] {
            p.set_fill_style(css("#c9cbcc"));
            p.begin_path();
            p.arc(x, y, 8., 0., PI * 2.);
            p.fill();
        }
        write(p, "D19", 400., 70., 36., 90., "#cdb5d2", 500);
        write(p, "광   교", 625., 106., 100., 330., "#fff", 700);
        write(p, "(경기대)", 625., 184., 48., 260., "#fff", 700);
        write(p, "Gwanggyo (Kyonggi Univ.)", 625., 230., 30., 380., "#fff", 500);
        write(p, "光敎 (京畿大)", 625., 266., 26., 260., "#fff", 500);
        write(p, "광교중앙 (아주대)", near, 336., 40., 320., "#fff", 700);
        write(p, "Gwanggyo Jungang (Ajou Univ.)", near, 376., 24., 320., "#fff", 500);
        write(p, "光敎中央 (亞洲大)", near, 410., 22., 260., "#fff", 500);
    });
    let y = f + 1.01 + HIGH / 2.;
    b.box_(Mat::STEEL, d, x - s * 0.112, y, 0.012, HIGH + 0.04, WIDE + 0.04, 0xc3c7c8);
    b.face(key, d, x - s * (0.122 + b.print_gap(d)), y, WIDE, HIGH, -s * HALF, WHITE, 0.);
    true
}

/// Six petals round every point of a lattice of triangles, tip to tip.
fn flowers(p: &Pen, w: f64, h: f64) {
    const LONG: f64 = 45.;
    const ROW: f64 = LONG * 2. * 0.866;
    rect(p, "#8e2a68", 0., 0., w, h);
    let mut j = 0.;
    while j * ROW < h + ROW {
        let mut i = 0.;
        while i * LONG * 2. < w + LONG * 2. {
            let (x, y) = ((i + j % 2. / 2.) * LONG * 2., j * ROW);
            for k in 0..6 {
                let t = PI / 3. * f64::from(k);
                let at = |r: f64, turn: f64| (x + r * js::cos(t + turn), y + r * js::sin(t + turn));
                let ((u, v), (l, m), (q, n)) = (at(LONG, 0.), at(LONG * 0.55, -0.5), at(LONG * 0.55, 0.5));
                p.set_fill_style(css(if k % 2 == 0 { "#c98ab0" } else { "#ad5a8b" }));
                p.begin_path();
                p.move_to(x, y);
                p.quadratic_curve_to(l, m, u, v);
                p.quadratic_curve_to(q, n, x, y);
                p.fill();
            }
            i += 1.;
        }
        j += 1.;
    }
}

/// Steel rib that stands against the windows and bends over into the roof
/// (photographs 46508 and 40747), with hangers for the light trunking.
#[allow(clippy::too_many_arguments)]
pub fn gwanggyo_rib(b: &Batch, d: f64, lo: f64, hi: f64, side: f64, f: f64, trays: &[f64], color: u32) {
    let wall = if side < 0. { lo } else { hi };
    let at = |u: f64| wall - side * u;
    let roof = |x: f64| {
        let t = 2. * (x - lo) / (hi - lo) - 1.;
        5.95 + 2.68 * (1. - t * t)
    };
    let line = [
        [0.3, f],
        [0.3, 4.7],
        [0.38, 5.3],
        [0.62, 5.85],
        [1.05, 6.28],
        [1.75, roof(at(1.75)) - 0.14],
        [2.75, roof(at(2.75)) - 0.14],
    ];
    for (i, w) in line.windows(2).enumerate() {
        let ([u, h], [v, k]) = (w[0], w[1]);
        let (dx, dy) = (at(v) - at(u), k - h);
        let length = js::hypot(&[dx, dy]) + if i > 0 { 0.05 } else { 0. };
        b.box_r(Mat::PAINT, d, (at(u) + at(v)) / 2., (h + k) / 2., 0.32, length, 0.2, color, 0., 0., -js::atan2(dx, dy));
    }
    b.box_(Mat::STEEL, d, at(0.3), f + 0.1, 0.42, 0.2, 0.32, 0xa9adae);
    for &x in trays {
        b.box_(Mat::STEEL, d, x, (5.34 + roof(x) - 0.1) / 2., 0.03, roof(x) - 5.44, 0.03, 0x9a9ea0);
    }
}

/// 역사 바닥에서 계단 위를 비운 자리. 역사 가운데에서 마지막 단의 끝까지와, 오르는 사람의 머리가 바닥판 밑면에
/// 닿기 전까지다.
const WELL: [f64; 2] = [-1.42, 6.2];
/// 비운 폭의 절반. 난간은 계단 가운데에서 1.07 m에 있다.
const WELL_HALF: f64 = 1.3;
/// 역사 안의 바닥. 마지막 단은 7.62 m에 있다.
const UPPER: f64 = 7.6;
/// White panelled ticket hall over both tracks, with a row of small windows. `stairs`: 그 안으로 오르는 계단들의 가운데.
pub fn gwanggyo_house(b: &Batch, d: f64, lo: f64, hi: f64, stairs: &[f64], labels: &Signs) {
    let (l, r) = (lo - 1.6, hi + 6.4);
    let (x, w) = ((l + r) / 2., r - l);
    let (bottom, top, long) = (6.46, 13.4, 14.);
    let (wall, seam) = (0xe9e8e3, 0xbfbeb9);
    // 선로를 가로질러 `from`에서 `to`까지, 계단 위를 뺀 토막들.
    let beside = |from: f64, to: f64| {
        let mut parts = vec![];
        let mut at = from;
        for q in stairs {
            parts.push([at, q - WELL_HALF]);
            at = q + WELL_HALF;
        }
        parts.push([at, to]);
        parts
    };
    if WEB_LOOK {
        b.box_(Mat::CEMENT, d, x, bottom + 0.29, w, 0.58, long, 0x6f6e6b);
        b.box_(Mat::BASE, d, x, (bottom + 0.58 + top) / 2., w - 0.1, top - bottom - 0.58, long - 0.1, wall);
    } else {
        // 속이 찬 상자였을 때는 계단을 오르는 사람의 머리가 바닥판에 걸렸다. 안은 사진이 없어 흰 벽과 바닥만 둔다.
        let floor = |key: Mat, low: f64, high: f64, inset: f64, color: u32| {
            let (from, to, end) = (l + inset, r - inset, long / 2. - inset);
            for ([u, v], parts) in [([-end, WELL[0]], vec![[from, to]]), (WELL, beside(from, to)), ([WELL[1], end], vec![[from, to]])] {
                for [p, q] in parts {
                    b.box_(key, d + (u + v) / 2., (p + q) / 2., (low + high) / 2., q - p, high - low, v - u, color);
                }
            }
        };
        let base = bottom + 0.58;
        floor(Mat::CEMENT, bottom, base, 0., 0x6f6e6b);
        floor(Mat::BASE, base, UPPER, 0.15, 0xb4b6b3);
        let (mid, high) = ((base + top) / 2., top - base);
        for s in [-1., 1.] {
            b.box_(Mat::BASE, d + s * (long / 2. - 0.1), x, mid, w - 0.1, high, 0.1, wall);
            b.box_(Mat::BASE, d, x + s * (w / 2. - 0.1), mid, 0.1, high, long - 0.3, wall);
        }
    }
    b.box_(Mat::BASE, d, x, top + 0.12, w + 0.3, 0.24, long + 0.3, 0xc9c8c3);
    for j in js::range_to(-3., 3.) {
        // 계단 위에서는 보를 끊는다.
        let over = !WEB_LOOK && j * 2.1 > WELL[0];
        for [p, q] in if over { beside(l, r) } else { vec![[l, r]] } {
            b.box_(Mat::BASE, d + j * 2.1, (p + q) / 2., bottom - 0.1, q - p, 0.24, 0.2, 0x5f6062);
        }
    }
    for s in [-1., 1.] {
        let face = d + s * long / 2.;
        for y in js::upto(bottom + 1.55, top, 1.02) {
            b.box_(Mat::BASE, face, x, y, w, 0.02, 0.012, seam);
        }
        for q in js::upto(l + 1.5, r - 0.2, 1.5) {
            b.box_(Mat::BASE, face, q, (bottom + 0.58 + top) / 2., 0.02, top - bottom - 0.6, 0.012, seam);
        }
        // Narrow casements in pairs above the slab.
        for q in js::upto(l + 2.1, r - 1., 3.4) {
            for h in [bottom + 1.5, bottom + 2.1] {
                b.box_(Mat::GLASS, face + s * 0.012, q, h, 0.62, 0.5, 0.02, 0x5b6d74);
                b.box_(Mat::PAINT, face + s * 0.016, q, h - 0.27, 0.7, 0.05, 0.04, 0xd9dad7);
            }
        }
        b.face(labels.exterior, face + s * 0.03, r - 5.6, top - 2.2, 6.4, 1.28, if s > 0. { PI } else { 0. }, WHITE, 0.);
    }
    for (q, s) in [(l, -1.), (r, 1.)] {
        b.sweep(
            Mat::STEEL,
            d - long / 2. + 1.4,
            d + long / 2. - 1.4,
            &[P(q + s * 0.012, bottom + 2.6), P(q + s * 0.012, bottom + 3.9)],
            0x6d8087,
            1.,
            3.2,
        );
        for j in js::range_to(-3., 3.) {
            b.box_(Mat::PAINT, d + j * 1.7, q + s * 0.02, bottom + 3.25, 0.05, 1.3, 0.07, 0xd9dad7);
        }
    }
    // Round steel columns between and beyond the tracks, on concrete feet.
    for q in [lo - 1., (lo + hi) / 2., hi + 1., r - 1.] {
        for t in [-5.6, 0., 5.6] {
            b.pole(Mat::PAINT, d + t, q, (bottom - 0.4) / 2., 0.16, bottom + 0.4, 0xd2d5d4);
            b.box_(Mat::CEMENT, d + t, q, -0.1, 0.5, 0.8, 0.62, 0xb4b2ac);
        }
    }
}
