//! src/scene/stations/arex-hall-cheongna.ts
use super::arex_hall_parts::{bar, front, ground, mass, panel, pillar, title};
use super::arex_parts::{Seat, Shed, across, along, turn_of};
use crate::course::{Course, Platform};
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::open_station::Apron;

// Cheongna International City. A long passage with moving walkways crosses
// Gyeongmyeong-daero to a glass wedge on the far side. Its silver roof starts
// at a raking prow and falls to a covered walk. Seen from the square the prow is
// on the left, towards Yeongjong (photos 27322, 27508 and 42748), and the walk
// leaves exit 1 at right angles to the line (26625, 27300). The place and length
// follow the outline 289176177, exit 1 (node 3408263980) and the footways of
// OpenStreetMap; the height is adapted to the raised track of the game.
const SILVER: u32 = 0xc9cccb;
const GLASS: u32 = 0x4f8580;
const FRAME: u32 = 0x9fb1b0;
const FLOOR: f64 = 7.62;
const TOP: f64 = 11.2;
/// 가운데 계단의 마지막 단이 끝나는 자리. 통로의 바닥은 여기서 시작한다. 더 앞에서 시작하면 오르는 사람의 머리에 걸린다.
const HEAD: f64 = 6.42;
/// 옆 통로의 양옆 벽(선로를 따라 잰 자리)과, 통로가 역사의 유리벽에 닿는 끝(선로를 가로질러 잰 자리).
const PASSAGE: [f64; 2] = [8.4, 19.];
const BACK: f64 = -131.;
/// 돌아오는 방향에서 가로 자리를 뒤집는 값.
pub const ANCHOR: f64 = 13.6;
/// 옆 통로의 끝과 그 10 m 앞, 선로를 따라 잰 거리. 실제 통로는 역사 위층으로 이어져 계단으로 개찰구와 1번 출구에
/// 내려간다(역 안내도 54089, 통로 26311과 30752, 계단 33105와 23516). 앱의 역사는 속이 없어 여기가 길의 끝이다.
pub fn passage_end(c: &Course, st: &Platform) -> Option<([Vector3; 2], f64)> {
    if WEB_LOOK || c.line.code != "Ke" || st.stop.code != "A071" {
        return None;
    }
    let d = st.d + (PASSAGE[0] + PASSAGE[1]) / 2. * c.dir;
    let at = |q: f64| {
        let x = if c.dir > 0. { q } else { ANCHOR - q };
        let p = c.place(d, x * c.layout_sign(d), FLOOR - 0.03);
        v3(p.x, p.y, p.z)
    };
    Some(([at(BACK + 10.), at(BACK)], d))
}
/// 통로 끝의 벽 앞에서 역사 쪽으로 걷는지. `wish`는 걷는 방향이다.
pub fn at_the_house([inner, end]: [Vector3; 2], [x, feet, z]: [f64; 3], wish: (f64, f64)) -> bool {
    let (dx, dz) = (end.x - inner.x, end.z - inner.z);
    let run = js::hypot(&[dx, dz]);
    let (u, v) = (dx / run, dz / run);
    let on = (x - end.x) * u + (z - end.z) * v;
    let off = (x - end.x) * v - (z - end.z) * u;
    on > -1.5 && on < 1. && off.abs() < (PASSAGE[1] - PASSAGE[0]) / 2. && (feet - end.y).abs() < 1. && wish.0 * u + wish.1 * v > 0.5
}
/// Middle of the same outline among the records of the city, which has no height
/// there and would put up a block of flats around the hall.
const RECORD: [f64; 2] = [-31169., 1205.];
/// Whether the record of a building is that of the hall.
pub fn cheongna_site(x: f64, z: f64) -> bool {
    !WEB_LOOK && [x, z] == RECORD
}
const RIDGE: [[f64; 2]; 6] = [[-46., 13.6], [-22., 13.4], [8., 8.3], [27., 3.6], [46., -0.6], [76., -2.9]];
fn roof(t: f64) -> f64 {
    let i = RIDGE.iter().position(|p| p[0] >= t).unwrap_or(1).max(1);
    let ([a, h], [b, k]) = (RIDGE[i - 1], RIDGE[i]);
    h + (k - h) * (t - a) / (b - a)
}
pub fn cheongna_hall(s: &Shed, lo: f64) {
    let Apron { left, right, .. } = s.aprons[0];
    let m = across(s, (left + right) / 2.);
    let shed = js::min(across(s, lo), across(s, s.gap - lo));
    let back = BACK;
    let face = -163.;
    // Enclosed landing over the stairs, open towards the platform below.
    let a = -7.4;
    let knee = 2.4;
    let z = PASSAGE[1];
    let w = 2.5;
    let low = |t: f64| {
        if t < knee { 4.9 + (FLOOR - 5.35) * js::max(0., (t + 1.5) / (knee + 1.5)) } else { FLOOR - 0.45 }
    };
    let high = |t: f64| {
        if t < knee { 5.2 + (TOP - 5.2) * (t - a) / (knee - a) } else { TOP }
    };
    let cuts = [a, -1.5, knee, 8.4, z];
    for i in js::range(1., cuts.len() as f64) {
        let t = cuts[(i - 1.) as usize];
        let u = cuts[i as usize];
        for k in [-1., 1.] {
            let q = m + k * w;
            if k < 0. && t == 8.4 {
                continue;
            }
            panel(s, Mat::BASE, [t, q, low(t)], [u, q, low(u)], [u, q, high(u)], [t, q, high(t)], 0xd9dcda);
            if t < knee {
                continue;
            }
            let n = js::max(1., js::round((u - t) / 2.6));
            for j in js::range(0., n) {
                let at = t + (j + 0.5) * (u - t) / n;
                mass(s, Mat::BASE, at, q, 9.45, 0.07, 1.5, 1.9, 0x5b777a);
                for o in [-0.97, 0., 0.97] {
                    mass(s, Mat::PAINT, at + o, q, 9.45, 0.11, 1.5, 0.07, 0xe8eae8);
                }
            }
        }
        panel(
            s,
            Mat::BASE,
            [t, m - w - 0.15, high(t)],
            [t, m + w + 0.15, high(t)],
            [u, m + w + 0.15, high(u)],
            [u, m - w - 0.15, high(u)],
            0x9da4a5,
        );
        panel(
            s,
            Mat::BASE,
            [t, m - w, high(t) - 0.12],
            [t, m + w, high(t) - 0.12],
            [u, m + w, high(u) - 0.12],
            [u, m - w, high(u) - 0.12],
            0xe8e8e2,
        );
        if t >= knee {
            let from = if WEB_LOOK { t } else { js::max(t, HEAD) };
            mass(s, Mat::BASE, (from + u) / 2., m, FLOOR - 0.24, 2. * w, 0.42, u - from, 0xb4b6b3);
        }
    }
    panel(s, Mat::BASE, [z, m - w, FLOOR - 0.45], [z, m + w, FLOOR - 0.45], [z, m + w, TOP], [z, m - w, TOP], 0xd9dcda);
    // Passage across the southern track, with rounded cream window frames.
    let span = m - w - back;
    let centre = (m - w + back) / 2.;
    let wide = z - PASSAGE[0];
    let axis = (z + PASSAGE[0]) / 2.;
    mass(s, Mat::CEMENT, axis, centre, FLOOR - 0.28, span, 0.5, wide, 0xb2b4b0);
    mass(s, Mat::BASE, axis, centre, TOP + 0.12, span, 0.3, wide + 0.5, 0xaab0b1);
    for t in [8.4, z] {
        panel(s, Mat::BASE, [t, m - w, FLOOR - 0.5], [t, back, FLOOR - 0.5], [t, back, FLOOR + 0.8], [t, m - w, FLOOR + 0.8], 0xe5e2d6);
        panel(s, Mat::BASE, [t, m - w, TOP - 0.7], [t, back, TOP - 0.7], [t, back, TOP], [t, m - w, TOP], 0xe5e2d6);
        panel(s, Mat::GLASS, [t, m - w, FLOOR + 0.8], [t, back, FLOOR + 0.8], [t, back, TOP - 0.7], [t, m - w, TOP - 0.7], 0x9db8b8);
        let n = js::max(2., js::round(span / 4.2));
        for i in js::range_to(0., n) {
            mass(s, Mat::BASE, t, m - w - span * i / n, FLOOR + 1.85, 0.7, 2.2, 0.16, 0xe5e2d6);
        }
    }
    for q in [shed - 4.4, shed - 24., -46.5, -90., -112., back + 1.4] {
        for t in [9.4, z - 1.] {
            pillar(s, Mat::PAINT, t, q, ground(s, t, q) - 0.4, FLOOR - 0.5, 0.4, 0xb9bab5);
        }
    }
    // The hall runs towards Seoul from its prow, 34 m past the platform centre.
    let seat = Seat { d: along(s, -12.), run: -s.b.course.dir, x: across(s, 0.), turn: turn_of(s) };
    let s = &Shed { seat: Some(seat), ..*s };
    let y0 = ground(s, 0., face);
    // Folded roof with a deep silver edge towards the plaza.
    for i in js::range(1., RIDGE.len() as f64) {
        let [t, h] = RIDGE[(i - 1.) as usize];
        let [u, k] = RIDGE[i as usize];
        let over = face - 2.2;
        panel(s, Mat::BASE, [t, over, h + 0.75], [t, back + 1.4, h + 0.75], [u, back + 1.4, k + 0.75], [u, over, k + 0.75], SILVER);
        panel(s, Mat::BASE, [t, over, h], [t, back + 1.4, h], [u, back + 1.4, k], [u, over, k], 0xd9dad5);
        for q in [over, back + 1.4] {
            panel(s, Mat::BASE, [t, q, h], [u, q, k], [u, q, k + 0.75], [t, q, h + 0.75], 0xdcddd8);
        }
        let n = js::round((u - t) / 1.4);
        for j in js::range(0., n) {
            let at = t + j * (u - t) / n;
            let y = roof(at) + 0.78;
            bar(s, [at, over, y], [at, back + 1.4, y], 0.03, 0xa3aaac);
        }
    }
    for [t, h] in [RIDGE[0], RIDGE[RIDGE.len() - 1]] {
        panel(s, Mat::BASE, [t, face - 2.2, h], [t, back + 1.4, h], [t, back + 1.4, h + 0.75], [t, face - 2.2, h + 0.75], 0xdcddd8);
    }
    // The glass leans out below the prow, so its foot starts further along.
    let foot = |y: f64| -20. - 21. * js::max(0., (y - y0) / (13.4 - y0));
    let edge = 27.;
    let low0 = y0 + 0.35;
    for q in [face, back] {
        let cuts = [-20., -8., 8., 18., edge];
        panel(s, Mat::GLASS, [foot(13.4), q, roof(foot(13.4))], [-20., q, low0], [-20., q, roof(-20.)], [-20., q, roof(-20.)], GLASS);
        for i in js::range(1., cuts.len() as f64) {
            panel(
                s,
                Mat::GLASS,
                [cuts[(i - 1.) as usize], q, low0],
                [cuts[i as usize], q, low0],
                [cuts[i as usize], q, roof(cuts[i as usize])],
                [cuts[(i - 1.) as usize], q, roof(cuts[(i - 1.) as usize])],
                GLASS,
            );
        }
        for t in js::through(-20., edge, 2.35) {
            mass(s, Mat::PAINT, t, q, (low0 + roof(t)) / 2., 0.1, roof(t) - low0, 0.08, FRAME);
        }
        for t in js::upto(-38., -20., 2.35) {
            let y = y0 + (-20. - t) / 21. * (13.4 - y0);
            if y < roof(t) {
                mass(s, Mat::PAINT, t, q, (y + roof(t)) / 2., 0.1, roof(t) - y, 0.08, FRAME);
            }
        }
        for y in js::upto(y0 + 2.4, 13., 2.2) {
            let mut u = edge;
            while u > foot(y) && roof(u) < y {
                u -= 0.5;
            }
            if u > foot(y) + 1. {
                mass(s, Mat::PAINT, (foot(y) + u) / 2., q, y, 0.1, 0.08, u - foot(y), FRAME);
            }
        }
        bar(s, [-20., q, low0], [foot(13.4), q, 13.2], 0.16, SILVER);
        // Pale diagonals of the stair and escalator behind the glass.
        if q == face {
            for o in [0., 7.5] {
                let from = [14. - o, q + 1.2, y0 + 0.8];
                let to = [-20. - o, q + 1.2, 7.7];
                bar(s, from, to, 0.22, 0xc4d0d0);
            }
        }
    }
    panel(s, Mat::GLASS, [-20., face, low0], [-20., back, low0], [foot(13.4), back, 13.2], [foot(13.4), face, 13.2], GLASS);
    // The upper floor ends where the roof comes down to it.
    mass(s, Mat::BASE, -14., (face + back) / 2., FLOOR - 0.3, back - face - 0.6, 0.5, 38., 0xb9bbb7);
    // Tapered metal wall that carries the station name.
    let sign = face - 0.5;
    panel(s, Mat::BASE, [15.8, sign, y0], [20.4, sign, y0], [25., sign - 1.4, roof(25.) + 0.1], [11., sign - 1.4, roof(11.) + 0.1], SILVER);
    panel(s, Mat::BASE, [15.8, sign, y0], [11., sign - 1.4, roof(11.) + 0.1], [11., face, roof(11.)], [15.8, face, y0], 0xb6bab9);
    panel(s, Mat::BASE, [20.4, sign, y0], [25., sign - 1.4, roof(25.) + 0.1], [25., face, roof(25.)], [20.4, face, y0], 0xb6bab9);
    for i in (1..9).map(f64::from) {
        let u = i / 9.;
        let at = 11. + 14. * u;
        bar(s, [15.8 + 4.6 * u, sign - 0.03, y0], [at, sign - 1.43, roof(at)], 0.03, 0x959c9d);
    }
    title(s, 17.7, sign - 1.15, y0 + (roof(18.) - y0) * 0.62, 7.4, -1.);
    // The low end is glazed on both sides of the doors.
    front(s, edge, 72., face + 1., y0, y0 + 3., 1.4, GLASS, FRAME);
    front(s, edge, 72., back - 1., y0, y0 + 3., 1.4, GLASS, FRAME);
    for q in [face + 1., back - 1.] {
        for [t, u] in [[edge, 46.], [46., 72.]] {
            panel(s, Mat::BASE, [t, q, y0 + 3.], [u, q, y0 + 3.], [u, q, roof(u)], [t, q, roof(t)], SILVER);
        }
    }
    panel(s, Mat::BASE, [72., back - 1., y0], [72., face + 1., y0], [72., face + 1., roof(72.)], [72., back - 1., roof(72.)], SILVER);
    // Covered walk of dark steel from the doors to the bus stops and the square.
    // The two bus roads (300536452 and 556739664) stay open to the sky.
    let door = 34.;
    mass(s, Mat::BASE, door, face + 0.92, y0 + 1.4, 0.1, 2.8, 7.2, 0x2b3638);
    for [from, to] in [[face - 2.4, -177.5], [-184.5, -194.5], [-202., -213.]] {
        let y = |q: f64| ground(s, door, q);
        let n = js::max(1., js::round((from - to) / 4.6));
        let step = (to - from) / n;
        for i in js::range_to(0., n) {
            let q = from + step * i;
            for o in [-3.6, 3.6] {
                mass(s, Mat::PAINT, door + o, q, y(q) + 1.75, 0.34, 4.1, 0.34, 0x4d5355);
                bar(s, [door + o, q, y(q) + 3.8], [door + o * 1.3, q, y(q) + 4.75], 0.1, 0x4d5355);
            }
            mass(s, Mat::PAINT, door, q, y(q) + 3.8, 0.3, 0.42, 7.5, 0x4d5355);
            if i == n {
                continue;
            }
            // Panes between dark ribs, dished towards the middle.
            let g = q + step;
            for k in [-1., 1.] {
                let row = |o: f64, h: f64| ([door + k * o, q, y(q) + h], [door + k * o, g, y(g) + h]);
                let ((a, b), (c, d)) = (row(0., 4.3), row(4.7, 4.85));
                panel(s, Mat::GLASS, a, b, d, c, 0x6f8288);
                for (o, h) in [(0., 4.3), (1.57, 4.48), (3.13, 4.67), (4.7, 4.85)] {
                    let (a, b) = row(o, h);
                    bar(s, a, b, 0.07, 0x4d5355);
                }
                for e in [0., 0.25, 0.5, 0.75] {
                    let at = |o: f64, h: f64| [door + k * o, q + step * e, y(q + step * e) + h];
                    bar(s, at(0., 4.3), at(4.7, 4.85), 0.05, 0x4d5355);
                }
            }
        }
    }
    mass(s, Mat::GRANITE, 24., face - 1.4, y0 - 0.14, 3.6, 0.3, 98., 0xb6b2aa);
    mass(s, Mat::CEMENT, 24., (face + back) / 2., y0 - 0.2, back - face, 0.5, 96., 0x9fa09c);
}
