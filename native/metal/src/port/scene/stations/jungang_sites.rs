//! What sets the ticket halls of the Gyeongui-Jungang Line east of Cheongnyangni
//! apart. The common finish is in rail_halls.rs and concourse.json. Colours and
//! kinds of things are read off the photographs named at each piece. Where a
//! piece stands and how large it is are estimates, and the pictures on the
//! walls are our own.
use super::canopies::vendors;
use super::line2_halls::Upper;
use super::nine_desk::sign;
use crate::js;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::{Hall, MOUTH_WIDTH, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{GLOSS_PAVING, PAVING_PITCH, Wall};

/// The Gyeongchun Line shares the halls of Jungnang and Sangbong.
fn ours(b: &Batch, id: &str) -> bool {
    let code = &*b.course.line.code;
    !WEB_LOOK && (code.starts_with("Kc") || code.starts_with("Kf") && matches!(id, "K119" | "K120"))
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b, id) {
        return;
    }
    let hall = upper.hall;
    let &Hall { y, gate, z, left, .. } = hall;
    // Beside the gates on the paid side (39921, 37839, 37017, 38015, 38005, 37997,
    // 37984, 37974, 37963, 37956, 37949, 37940, 37928, 40341, 37917).
    if matches!(
        id,
        "K119" | "K124" | "K126" | "K127" | "K128" | "K129" | "K130" | "K131" | "K132" | "K133" | "K134" | "K135" | "K136" | "K137" | "K138"
    ) && (upper.bare)(gate - 1.4, 0.4, 0)
    {
        adjuster(b, gate - 1.4, left, y);
    }
    // 38011, 37990, 37969, 37960, 37954, 37947, 53974, 37924, 54045, 37909.
    if matches!(id, "K127" | "K129" | "K131" | "K132" | "K133" | "K134" | "K135" | "K136" | "K137" | "K138") {
        map_stand(b, hall);
    }
    match id {
        // 39920, 37828, 37996, 37948. The halls over the tracks have windows there.
        "K119" | "K125" | "K129" | "K134" if hall.windows.is_none() && z - gate > 15. => {
            vendors(b, gate + 13.3, left + 0.41, y, 1., &[0xd9dcdc, 0xb9bfc2], false);
        }
        _ => {}
    }
    match id {
        // 38006, 31788, 6050.
        "K128" | "K132" => runner(b, upper, gate - 2.75, 0xa52a26),
        "K129" => runner(b, upper, gate - 1.2, 0xa52a26),
        // 31781, 37975 and 31770, 37950.
        "K131" => runner(b, upper, gate - 1.2, 0x35573a),
        "K134" => runner(b, upper, gate - 2.75, 0x35573a),
        // Two-toned columns: 26877, 28017.
        "K120" => feet(b, upper, 1., 0x8b8379),
        "K122" => yangwon(b, upper),
        "K124" => donong(b, hall),
        // A long bench under the windows (34981).
        "K133" => bench(b, hall, [gate + 8., z - 1.]),
        // 37924, 37926, 37928.
        "K136" => handrails(b, hall),
        "K137" => {
            // 40336.
            handrails(b, hall);
            dark_bands(b, hall);
        }
        "K138" => jipyeong(b, upper),
        _ => {}
    }
}

/// A steel cabinet that settles fares, `x` is the face of the left wall.
fn adjuster(b: &Batch, d: f64, x: f64, y: f64) {
    const DEEP: f64 = 0.34;
    let head = sign(b, "Jungang adjuster", 512., 128., 1.05, |p| {
        rect(p, "#24519c", 0., 0., 512., 128.);
        write(p, "교통카드 정산기", 256., 66., 60., 470., "#fff", 700);
    });
    let front = x + DEEP;
    b.box_(Mat::STEEL, d, x + DEEP / 2., y + 0.975, DEEP, 1.95, 0.75, 0xb9bdbe);
    b.face(head, d, front + 0.006, y + 1.83, 0.7, 0.175, HALF, WHITE, 0.);
    let part = |key: Mat, u: f64, h: f64, wide: f64, tall: f64, color: u32| {
        b.box_(key, d + u, front, y + h, 0.02, tall, wide, color);
    };
    part(Mat::RUBBER, 0., 1.45, 0.48, 0.42, 0x17191b);
    b.face(Mat::LIGHT, d, front + 0.013, y + 1.45, 0.4, 0.32, HALF, 0xd9d3cc, 0.);
    part(Mat::PAINT, 0.2, 1.1, 0.2, 0.13, 0x2c5fa8);
    part(Mat::PAINT, -0.18, 0.96, 0.22, 0.13, 0xb8322a);
    part(Mat::PAINT, -0.16, 0.8, 0.26, 0.14, 0xe6e4dc);
    part(Mat::RUBBER, 0.2, 0.84, 0.16, 0.1, 0x2a2d30);
}
/// A slanted map for the fingers, against the wall between both ways out.
fn map_stand(b: &Batch, hall: &Hall) {
    let &Hall { y, z, mouths: [p, q], .. } = hall;
    if q - p < MOUTH_WIDTH + 1.4 {
        return;
    }
    let (d, x) = (z - 0.5, (p + q) / 2.);
    b.box_(Mat::PAINT, d, x, y + 0.02, 0.36, 0.04, 0.36, 0xbdb9ac);
    b.pole(Mat::PAINT, d, x, y + 0.45, 0.055, 0.86, 0xc6c2b5);
    // The lower edge is towards the reader, who looks along the hall.
    let plate = |half: f64, long: f64, lift: f64, color: u32| {
        let at = |o: f64, s: f64| b.coord(d + s * long, x + o * half, y + 0.95 + s * long * 0.55 + lift);
        let [e, f, g, h] = [at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)];
        b.quad(Mat::PAINT, e, f, g, h, color, 1.);
        b.quad(Mat::PAINT, h, g, f, e, color, 1.);
    };
    plate(0.4, 0.23, -0.02, 0xc6c2b5);
    plate(0.4, 0.23, 0., 0xc6c2b5);
    plate(0.36, 0.2, 0.004, 0x2455a4);
    for i in 0..4 {
        let s = -0.12 + 0.075 * f64::from(i);
        let wide = if i % 2 == 0 { 0.5 } else { 0.34 };
        b.rod(Mat::PAINT, b.coord(d + s, x - wide / 2., y + 0.956 + s * 0.55), b.coord(d + s, x + wide / 2., y + 0.956 + s * 0.55), 0.004, 0xd9dde0, 0.);
    }
}
/// A runner beside the tactile path from the stairs to the gates, up to `end`.
fn runner(b: &Batch, upper: &Upper, end: f64, color: u32) {
    let &Hall { y, gate, left, well: [_, head], .. } = upper.hall;
    let Some(r) = path(b, upper.hall).map(|lane| lane - 0.25) else { return };
    let from = js::max(head + 2.9, gate - 9.);
    let mut l = js::max(left + 1.4, r - 1.5);
    for &[d, x, radius, _] in upper.posts {
        if d + radius > from && d - radius < end && x - radius < r && x + radius > l {
            l = x + radius + 0.08;
        }
    }
    if r - l > 0.6 && end - from > 1. {
        b.sweep(Mat::BASE, from, end, &[P(l, y + 0.009), P(r, y + 0.009)], color, 1., 3.2);
    }
}
/// The tactile path through the wide gate, as `build_hall` lays it.
fn path(b: &Batch, hall: &Hall) -> Option<f64> {
    let c = &*b.course;
    let st = c.nearest(hall.track_d(hall.gate));
    let lane = crate::scene::concourse::gate_span(c, st, hall)[1] - 0.68;
    (lane > hall.left && lane < hall.right).then_some(lane)
}
/// The lower part of the columns in another colour.
fn feet(b: &Batch, upper: &Upper, high: f64, color: u32) {
    let y = upper.hall.y;
    for &[d, x, radius, _] in upper.posts {
        b.pole(Mat::BASE, d, x, y + high / 2. + 0.06, radius + 0.008, high - 0.12, color);
        b.hoop(Mat::BASE, d, x, y + high, radius + 0.01, 0.025, 0x77756f);
    }
}
/// Yangwon: cream below a grey joint, paler above (37844, 37847, 37848).
fn yangwon(b: &Batch, upper: &Upper) {
    const CREAM: u32 = 0xd8cbb2;
    let &Hall { y, a, gate, z, left, right, windows, .. } = upper.hall;
    let runs = windows.unwrap_or([[z, z]; 2]);
    for ((x, s), [u, v]) in [(left, 1.), (right, -1.)].into_iter().zip(runs) {
        // The sills are lower than the joint.
        for [from, to, high] in [[a, u, 1.], [u, v, 0.8], [v, z, 1.]] {
            if to - from < 0.05 {
                continue;
            }
            b.sweep(Wall::Sheet.material(), from, to, &[P(x + s * 0.006, y + 0.13), P(x + s * 0.006, y + high)], CREAM, Wall::Sheet.pitch(), 3.2);
            if high == 1. {
                b.sweep(Mat::BASE, from, to, &[P(x + s * 0.009, y + 0.988), P(x + s * 0.009, y + 1.012)], 0x8a8780, 1., 3.2);
            }
        }
    }
    feet(b, upper, 1., CREAM);
    // 37847.
    bench(b, upper.hall, [gate + 8.2, gate + 10.2]);
}
/// A wooden bench on steel legs along the left wall.
fn bench(b: &Batch, hall: &Hall, [from, to]: [f64; 2]) {
    let &Hall { y, left, .. } = hall;
    let (mid, long, x) = ((from + to) / 2., to - from, left + 0.36);
    for o in [-0.105, 0.105] {
        b.box_(Mat::PAINT, mid, x + o, y + 0.43, 0.2, 0.05, long, 0x9a5a2e);
    }
    let n = js::max(1., js::round((long - 0.4) / 1.3));
    for i in js::range_to(0., n) {
        let d = from + 0.2 + (long - 0.4) * i / n;
        b.box_(Mat::STEEL, d, x, y + 0.39, 0.36, 0.03, 0.06, 0xa9aeb0);
        for o in [-0.14, 0.14] {
            b.box_(Mat::STEEL, d, x + o, y + 0.19, 0.05, 0.38, 0.05, 0xa9aeb0);
        }
    }
}
/// Two steel rails along both walls, clear of the machines and the windows.
fn handrails(b: &Batch, hall: &Hall) {
    let &Hall { y, gate, z, left, right, well: [_, head], .. } = hall;
    let runs = [(left, 1., [head + 0.4, gate - 2.5]), (left, 1., [gate + 8.1, z - 0.8]), (right, -1., [head + 0.4, gate - 2.5]), (right, -1., [gate + 2., z - 5.1])];
    for (x, s, [from, to]) in runs {
        if to - from < 1. {
            continue;
        }
        for h in [0.58, 0.76] {
            b.pipe(Mat::STEEL, from, to, x + s * 0.09, y + h, 0.019, 0xc9cdce);
        }
        let n = js::max(1., js::round((to - from) / 1.4));
        for i in js::range_to(0., n) {
            let d = from + 0.08 + (to - from - 0.16) * i / n;
            b.box_(Mat::STEEL, d, x + s * 0.045, y + 0.67, 0.09, 0.022, 0.022, 0xb3b8ba);
            b.box_(Mat::STEEL, d, x + s * 0.09, y + 0.67, 0.016, 0.2, 0.03, 0xb3b8ba);
        }
    }
}
/// Yongmun: broad black bands both ways in pale stone (32909, 40336, 40339).
fn dark_bands(b: &Batch, hall: &Hall) {
    let &Hall { y, gate, z, left, right, well: [_, head], .. } = hall;
    let band = |u: f64, v: f64, l: f64, r: f64| {
        if v > u && r > l {
            b.sweep(GLOSS_PAVING, u, v, &[P(l, y + 0.004), P(r, y + 0.004)], 0x3a3a3d, PAVING_PITCH, 3.2);
        }
    };
    let x = left + (right - left) * 0.3;
    let rows = [head + 3.1, gate + 2.2, gate + 7.4];
    for d in rows {
        band(d, d + 0.6, left, right);
    }
    // Between the bands across, so that no two lie in one place.
    for [u, v] in [[rows[0] + 0.6, gate - 1.], [gate + 1., rows[1]], [rows[1] + 0.6, rows[2]], [rows[2] + 0.6, z - 0.8]] {
        band(u, v, x - 0.3, x + 0.3);
    }
}
/// Donong: torn layers of brown on cream tiles over a red strip (37833). The
/// shapes are our own.
fn donong(b: &Batch, hall: &Hall) {
    let &Hall { y, gate, left, .. } = hall;
    const HIGH: f64 = 2.4;
    let (from, to) = (gate - 6.2, gate - 2.4);
    let long = to - from;
    let quad = |p: [[f64; 2]; 4], out: f64, color: u32| {
        let [e, f, g, h] = p.map(|[u, h]| b.coord(from + u, left + out, y + h));
        b.quad(Mat::PAINT, e, f, g, h, color, 1.);
        b.quad(Mat::PAINT, h, g, f, e, color, 1.);
    };
    let flat = |u: f64, v: f64, low: f64, high: f64, out: f64, color: u32| quad([[u, low], [v, low], [v, high], [u, high]], out, color);
    flat(0., long, 0.13, HIGH, 0.012, 0xe0d6b8);
    let rng = random(124.);
    // Each layer is a row of upright strips with ragged ends that meet.
    for (i, (color, base, tall)) in [(0xb8894f, 0.95, 1.4), (0x8a5a38, 1.15, 1.05), (0xe6dcc6, 1.35, 0.75), (0x54301f, 1.5, 0.5)].into_iter().enumerate() {
        let n = 16;
        let edge: Vec<[f64; 2]> = (0..=n).map(|_| [base + rng.next() * 0.35, base + tall * (0.45 + rng.next() * 0.55)]).collect();
        for k in 0..n {
            // Gaps let the layer below show.
            if (k * 5 + i * 3) % 7 == 0 {
                continue;
            }
            let [u, v] = [k, k + 1].map(|k| long * k as f64 / n as f64);
            let ([l0, h0], [l1, h1]) = (edge[k], edge[k + 1]);
            quad([[u, l0], [v, l1], [v, js::min(h1, HIGH)], [u, js::min(h0, HIGH)]], 0.015 + 0.003 * i as f64, color);
        }
    }
    flat(0., long, 0.7, 0.8, 0.028, 0xa8322b);
    for u in js::upto(0.3, long - 0.05, 0.3) {
        flat(u - 0.004, u + 0.004, 0.13, HIGH, 0.03, 0x9c9484);
    }
    for h in js::upto(0.43, HIGH - 0.05, 0.3) {
        flat(0., long, h - 0.004, h + 0.004, 0.03, 0x9c9484);
    }
}
/// Jipyeong: bricks above pale stone (34970, 47172), a shut ticket window with
/// a counter of black granite (37914) and a bench (37913, 37916).
fn jipyeong(b: &Batch, upper: &Upper) {
    let &Hall { y, gate, z, left, right, well: [_, head], .. } = upper.hall;
    let brick = [P(right - 0.008, y + 1.1), P(right - 0.008, upper.top - 0.42)];
    b.sweep(mat("wall-brick"), head + 0.4, gate - 1.2, &brick, 0x9a5f45, Wall::Brick.pitch(), 3.2);
    bench(b, upper.hall, [gate + 8., z - 1.]);

    // Between the ticket machines and the windows.
    const WIDE: f64 = 1.7;
    let d = gate + 5.45;
    let shut = sign(b, "Jipyeong window", 768., 512., 0.9, |p| {
        rect(p, "#e6dcd2", 0., 0., 768., 512.);
        write(p, "창구 폐쇄", 384., 190., 110., 560., "#2b3f8c", 700);
        write(p, "승차권을 발매하지 않습니다", 384., 310., 48., 640., "#2b3f8c", 500);
    });
    b.box_(Mat::STEEL, d, left + 0.02, y + 1.52, 0.04, 1.2, WIDE, 0xa9aeb0);
    b.face(shut, d, left + 0.043, y + 1.52, WIDE - 0.12, 1.12, HALF, WHITE, 0.);
    b.box_(Mat::PAINT, d, left + 0.08, y + 2.28, 0.16, 0.32, WIDE + 0.1, 0x2455a4);
    b.box_(Mat::GRANITE, d, left + 0.17, y + 0.9, 0.34, 0.06, WIDE + 0.1, 0x232427);
    b.box_(Mat::GRANITE, d, left + 0.03, y + 0.75, 0.06, 0.24, WIDE + 0.1, 0x232427);
}
