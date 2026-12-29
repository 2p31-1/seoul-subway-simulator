//! src/scene/stations/arex-hall-yeongjong.ts
use super::arex_hall_parts::{bar, front, ground, mass, panel, pillar, title};
use super::arex_parts::{Shed, across, along, half_yard};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::open_station::Apron;

// Yeongjong. The concourse crosses above the tracks. Sea-green passages with
// raking ends come down to both islands. The headhouse beside the bus stands
// has a rising roof, a pale frame and yellow-tinted glazing. The plan
// follows OSM 448456918; heights come from the photos.
const GREEN: u32 = 0x83aaa7;
const PALE: u32 = 0xdcdad2;
const FLOOR: f64 = 7.62;
const TOP: f64 = 11.35;
/// 계단의 마지막 단이 끝나는 자리. 통로의 바닥은 여기서 시작한다. 더 앞에서 시작하면 오르는 사람의 머리에 걸린다.
const HEAD: f64 = 6.6;
pub fn yeongjong_hall(s: &Shed) {
    for &Apron { left, right, .. } in s.aprons {
        let m = across(s, (left + right) / 2.);
        let a = -7.4;
        let knee = 2.4;
        let z = 28.6;
        let w = 2.35;
        let low = |t: f64| {
            if t < knee { 5.05 + (FLOOR - 0.45 - 5.05) * js::max(0., (t + 1.5) / (knee + 1.5)) } else { FLOOR - 0.45 }
        };
        let high = |t: f64| {
            if t < knee { 5.3 + (TOP - 5.3) * (t - a) / (knee - a) } else { TOP }
        };
        let cuts = [a, -1.5, knee, 10., 18., z];
        for i in js::range(1., cuts.len() as f64) {
            let t = cuts[(i - 1.) as usize];
            let u = cuts[i as usize];
            for k in [-1., 1.] {
                let q = m + k * w;
                panel(s, Mat::BASE, [t, q, low(t)], [u, q, low(u)], [u, q, high(u)], [t, q, high(t)], GREEN);
                panel(
                    s,
                    Mat::BASE,
                    [t, q - k * 0.1, low(t)],
                    [u, q - k * 0.1, low(u)],
                    [u, q - k * 0.1, high(u) - 0.1],
                    [t, q - k * 0.1, high(t) - 0.1],
                    0xdededa,
                );
            }
            panel(
                s,
                Mat::BASE,
                [t, m - w - 0.15, high(t)],
                [t, m + w + 0.15, high(t)],
                [u, m + w + 0.15, high(u)],
                [u, m - w - 0.15, high(u)],
                0x7b8387,
            );
            panel(
                s,
                Mat::BASE,
                [t, m - w, high(t) - 0.12],
                [t, m + w, high(t) - 0.12],
                [u, m + w, high(u) - 0.12],
                [u, m - w, high(u) - 0.12],
                0xe8e8e4,
            );
            if t >= knee {
                let from = if WEB_LOOK { t } else { js::max(t, HEAD) };
                mass(s, Mat::BASE, (from + u) / 2., m, FLOOR - 0.24, 2. * w, 0.42, u - from, 0xb4b6b3);
            }
        }
        // The concourse floor begins where the stairs arrive.
        for k in [-1., 1.] {
            let n = 11.;
            for i in js::range(0., n) {
                let t = 5.2 + i * 2.05;
                let q = m + k * (w + 0.03);
                mass(s, Mat::BASE, t, q, 9.45, 0.06, 1.36, 1.86, 0x3f565b);
                mass(s, Mat::PAINT, t, q, 9.45, 0.1, 0.06, 1.86, 0xe3e7e6);
                for o in [-0.93, 0., 0.93] {
                    mass(s, Mat::PAINT, t + o, q, 9.45, 0.1, 1.36, 0.06, 0xe3e7e6);
                }
            }
            bar(s, [a + 0.4, m + k * (w + 0.02), 5.5], [knee, m + k * (w + 0.02), TOP - 0.1], 0.05, 0xc7d8d5);
        }
        for t in js::upto(4., z, 4.1) {
            mass(s, Mat::LAMP, t, m, high(t) - 0.2, 0.24, 0.05, 1.5, 0xf1f5f3);
        }
    }
    // Cross concourse from the far island to the headhouse. Its columns keep
    // clear of the platforms and of all four tracks.
    let clear = |q: f64| {
        let x = across(s, q);
        js::abs(x - s.gap / 2.) > half_yard(s) + 3.4
    };
    let back = 33.8;
    let a = 28.6;
    let z = 42.6;
    let q0 = js::min_of(s.aprons.iter().map(|p| across(s, (p.left + p.right) / 2.))) - 2.4;
    let q1 = back;
    let mid = (a + z) / 2.;
    let span = q1 - q0;
    mass(s, Mat::CEMENT, mid, (q0 + q1) / 2., FLOOR - 0.3, span, 0.56, z - a, 0xaeb0ac);
    mass(s, Mat::BASE, mid, (q0 + q1) / 2., TOP + 0.22, span + 0.6, 0.36, z - a + 0.8, 0xaeb5b8);
    for t in [a, z] {
        let step = 3.52;
        let n = js::round(span / step);
        panel(s, Mat::BASE, [t, q0, FLOOR - 0.5], [t, q1, FLOOR - 0.5], [t, q1, FLOOR + 0.95], [t, q0, FLOOR + 0.95], GREEN);
        panel(s, Mat::BASE, [t, q0, TOP - 0.75], [t, q1, TOP - 0.75], [t, q1, TOP + 0.1], [t, q0, TOP + 0.1], GREEN);
        panel(s, Mat::GLASS, [t, q0, FLOOR + 0.95], [t, q1, FLOOR + 0.95], [t, q1, TOP - 0.75], [t, q0, TOP - 0.75], 0x86a2a5);
        for i in js::range_to(0., n) {
            mass(s, Mat::PAINT, t, q0 + span * i / n, FLOOR + 1.95, 0.1, 2.1, 0.12, 0xe3e7e6);
        }
        mass(s, Mat::PAINT, t, (q0 + q1) / 2., FLOOR + 2.2, span, 0.06, 0.12, 0xe3e7e6);
    }
    panel(s, Mat::BASE, [a, q0, FLOOR - 0.5], [z, q0, FLOOR - 0.5], [z, q0, TOP + 0.1], [a, q0, TOP + 0.1], GREEN);
    let mut q = back - 1.;
    while q > q0 + 3. {
        if clear(q) {
            for t in [a + 2., z - 2.] {
                pillar(s, Mat::PAINT, t, q, ground(s, t, q) - 0.4, FLOOR - 0.5, 0.42, 0xb9bab5);
            }
        }
        q -= 11.2;
    }
    let u = 11.;
    let v = 45.;
    let face = 48.4;
    let roof = |t: f64| {
        if t < 39. { 11.6 + 3.4 * (t - u) / (39. - u) } else { 15. - 0.6 * (t - 39.) / (v - 39.) }
    };
    let base = |t: f64| 4.3 + 0.6 * (t - u) / (v - u);
    let cuts = [u, 18., 25., 32., 39., v];
    for i in js::range(1., cuts.len() as f64) {
        let t = cuts[(i - 1.) as usize];
        let o = cuts[i as usize];
        let strip = |q: f64, lo: &dyn Fn(f64) -> f64, hi: &dyn Fn(f64) -> f64, color: u32, key: Mat| {
            panel(s, key, [t, q, lo(t)], [o, q, lo(o)], [o, q, hi(o)], [t, q, hi(t)], color)
        };
        panel(
            s,
            Mat::BASE,
            [t, back - 1., roof(t) + 0.45],
            [t, face + 1.7, roof(t) + 0.45],
            [o, face + 1.7, roof(o) + 0.45],
            [o, back - 1., roof(o) + 0.45],
            0xa9afb1,
        );
        panel(
            s,
            Mat::BASE,
            [t, back - 1., roof(t) - 0.1],
            [t, face + 1.7, roof(t) - 0.1],
            [o, face + 1.7, roof(o) - 0.1],
            [o, back - 1., roof(o) - 0.1],
            0xe3e1da,
        );
        strip(face + 1.7, &|at| roof(at) - 0.1, &|at| roof(at) + 0.45, PALE, Mat::BASE);
        strip(back, &base, &roof, PALE, Mat::BASE);
        panel(s, Mat::BASE, [t, back, base(t)], [t, face, base(t)], [o, face, base(o)], [o, back, base(o)], 0xb8b7b0);
        strip(face, &base, &|_| FLOOR + 0.35, PALE, Mat::BASE);
        strip(face, &|at| roof(at) - 1., &roof, PALE, Mat::BASE);
        strip(face - 0.25, &|_| FLOOR + 0.35, &|at| roof(at) - 1., 0xd3c98b, Mat::GLASS);
        let n = js::round((o - t) / 1.25);
        for j in js::range_to(0., n) {
            let at = t + (o - t) * j / n;
            let h = roof(at) - 1. - FLOOR - 0.35;
            mass(s, Mat::PAINT, at, face - 0.18, FLOOR + 0.35 + h / 2., 0.14, h, 0.07, 0xe9e5d0);
        }
        for f in [0.33, 0.67] {
            bar(
                s,
                [t, face - 0.16, FLOOR + 0.35 + (roof(t) - 1.35 - FLOOR) * f],
                [o, face - 0.16, FLOOR + 0.35 + (roof(o) - 1.35 - FLOOR) * f],
                0.035,
                0xe9e5d0,
            );
        }
    }
    // Raking end frames close the body and lean out at the top.
    for [t, k] in [[u, -1.], [v, 1.]] {
        let lo = base(t);
        let hi = roof(t);
        panel(s, Mat::BASE, [t, back, lo], [t, face, lo], [t + k * 1.6, face + 1.7, hi], [t + k * 1.6, back - 1., hi], PALE);
        panel(s, Mat::BASE, [t, face, lo], [t + k * -1.5, face, lo], [t, face + 1.7, hi], [t + k * 1.6, face + 1.7, hi], PALE);
        for j in (0..5).map(f64::from) {
            mass(s, Mat::BASE, t + k * 1.02, back + 3. + j * 2.4, hi - 2.2, 1.9, 0.62, 0.2, 0x4c5b5f);
        }
    }
    for t in [15., 24., 33., 42.] {
        for q in [back + 2., face - 2.] {
            pillar(s, Mat::PAINT, t, q, ground(s, t, q) - 0.4, base(t), 0.42, 0xc8c7c0);
        }
    }
    // Lift and ticket lobby below, and the long covered stair on the end.
    let y0 = ground(s, 28., 42.);
    mass(s, Mat::BASE, 28., back + 4.5, (y0 + base(28.)) / 2., 7., base(28.) - y0 + 0.3, 15., 0xc9c7bd);
    front(s, 20., 36., face - 6.4, y0, y0 + 3.2, 1.3, 0x5f7a7b, 0x737b7e);
    let foot = [74., 39., ground(s, 74., 39.)];
    let w = 2.6;
    for k in [-1., 1.] {
        let q = foot[1] + k * w;
        panel(s, Mat::BASE, [v, q, FLOOR - 0.6], [foot[0], q, foot[2] - 0.3], [foot[0], q, foot[2] + 1.1], [v, q, FLOOR + 0.9], PALE);
        panel(s, Mat::GLASS, [v, q, FLOOR + 0.9], [foot[0], q, foot[2] + 1.1], [foot[0], q, foot[2] + 2.7], [v, q, FLOOR + 2.7], 0x6d8486);
        for i in (0..=12).map(f64::from) {
            let t = v + (foot[0] - v) * i / 12.;
            let y = FLOOR + (foot[2] - FLOOR) * i / 12.;
            mass(s, Mat::PAINT, t, q, y + 1.85, 0.1, 1.75, 0.08, 0xdedcd2);
        }
    }
    panel(
        s,
        Mat::BASE,
        [v - 1., foot[1] - w - 0.4, FLOOR + 3.1],
        [v - 1., foot[1] + w + 0.4, FLOOR + 3.1],
        [foot[0] + 2., foot[1] + w + 0.4, foot[2] + 2.7],
        [foot[0] + 2., foot[1] - w - 0.4, foot[2] + 2.7],
        0xb7bcbb,
    );
    panel(
        s,
        Mat::CEMENT,
        [v, foot[1] - w, FLOOR - 0.3],
        [v, foot[1] + w, FLOOR - 0.3],
        [foot[0], foot[1] + w, foot[2]],
        [foot[0], foot[1] - w, foot[2]],
        0x969791,
    );
    // Glazed footbridge from the far island across the expressway.
    let west = -70.;
    let mouth = q0;
    mass(s, Mat::BASE, 30.4, (west + mouth) / 2., FLOOR - 0.35, mouth - west, 0.6, 4.6, 0xaeb0ac);
    mass(s, Mat::BASE, 30.4, (west + mouth) / 2., TOP - 0.3, mouth - west, 0.3, 5.2, 0xaeb5b8);
    for t in [28.1, 32.7] {
        panel(s, Mat::BASE, [t, west, FLOOR - 0.65], [t, mouth, FLOOR - 0.65], [t, mouth, FLOOR + 0.95], [t, west, FLOOR + 0.95], GREEN);
        panel(s, Mat::GLASS, [t, west, FLOOR + 0.95], [t, mouth, FLOOR + 0.95], [t, mouth, TOP - 0.4], [t, west, TOP - 0.4], 0x86a2a5);
        let n = js::round((mouth - west) / 3.4);
        for i in js::range_to(0., n) {
            mass(s, Mat::PAINT, t, west + (mouth - west) * i / n, FLOOR + 1.7, 0.1, 3.2, 0.12, 0xe3e7e6);
        }
    }
    for q in [-36.5, -55.5] {
        if clear(q) {
            pillar(s, Mat::PAINT, 30.4, q, ground(s, 30.4, q) - 0.5, FLOOR - 0.6, 0.75, 0xb5b3aa);
        }
    }
    if WEB_LOOK {
        let gate = ground(s, 28., -73.5);
        mass(s, Mat::BASE, 28., -73.5, (gate - 0.4 + TOP + 0.6) / 2., 7., TOP + 1. - gate, 37., PALE);
        for y in [gate + 2.2, FLOOR + 1.6] {
            for t in js::upto(13., 44., 5.) {
                mass(s, Mat::BASE, t, -77.05, y, 0.1, 1.7, 3.6, 0x4f676b);
            }
        }
        mass(s, Mat::BASE, 28., -73.5, TOP + 0.75, 8., 0.3, 38., 0x8f979a);
    } else {
        super::ka_airport::yeongjong_far_exit(s, FLOOR, TOP);
    }
    // Covered walk along the bus stands.
    for t in js::through(8., 48., 8.) {
        let q = face + 4.4;
        let y = ground(s, t, q);
        pillar(s, Mat::PAINT, t, q, y - 0.3, y + 3.1, 0.13, 0x8b8f8e);
        s.b.box_(Mat::PAINT, along(s, t), across(s, q), y + 3.12, 4.6, 0.2, 0.16, 0x8b8f8e);
        if t < 48. {
            panel(
                s,
                Mat::BASE,
                [t, q - 2.4, y + 3.3],
                [t, q + 2.4, y + 3.45],
                [t + 8., q + 2.4, ground(s, t + 8., q) + 3.45],
                [t + 8., q - 2.4, ground(s, t + 8., q) + 3.3],
                0x9a9d99,
            );
        }
    }
    title(s, 34., face + 0.05, 10.9, 7., 1.);
}
