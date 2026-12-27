//! `src/scene/guideway.ts`.
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use super::stations::everline::twin_hole;
use super::stations::everline_yard::{crossovers, depot_triangle, walkway_runs};
use super::stations::maglev_switch::clear_of_switch;
use super::turnout::{Axis, rail_centre};
use super::way::gap_at;
use crate::js;
use crate::material::Mat;
use crate::seoul::map::balgok_cross;

/// `for (let d = Math.ceil(a / step) * step; d < z; d += step)`.
pub(super) fn marks(a: f64, z: f64, step: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some((a / step).ceil() * step), move |d| Some(d + step)).take_while(move |d| *d < z)
}

// Rubber-tyred U Line and K-AGT. Dimensions approximate the two cab
// recordings. Both guide faces coincide with the horizontal tyre envelope.
pub fn tyre_guide(b: &Batch, a: f64, z: f64, axis: Axis) {
    tyre_track(b, a, z, axis, &[-1., 1.], 0.);
}
/// 빔이 있는 쪽은 `beams`에만 적는다. `sunk`는 겹쳐 놓이는 건넘선을 그만큼 낮춘 것이다.
fn tyre_track(b: &Batch, a: f64, z: f64, axis: Axis, beams: &[f64], sunk: f64) {
    let val = b.course.line.train.code == "Kj";
    let strip = |material: Mat, profile: &[ProfilePoint], color: u32| {
        let profile: Vec<ProfilePoint> = profile.iter().map(|&p| [p[0], p[1] - sunk, p[2]]).collect();
        b.sweep_with(material, a, z, &profile, color, 1.8, 1.25, Sweep { shift: Some(axis), banked: true, ..Sweep::default() })
    };
    strip(Mat::BED, &[P(-1.47, -0.49), P(-1.47, -0.283), P(1.47, -0.283), P(1.47, -0.49)], 0x585756);
    if !val {
        strip(Mat::CEMENT, &[P(-0.56, -0.27), P(-0.56, -0.126), P(0.56, -0.126), P(0.56, -0.27)], 0x97948c);
    }
    for s in [-1., 1.] {
        let x = 0.83 * s;
        strip(
            if val { Mat::STEEL } else { Mat::CEMENT },
            &[
                P3(x - 0.232, -0.256, 0.3),
                P(x - 0.232, -0.019),
                P(x - 0.218, 0.),
                P(x + 0.218, 0.),
                P(x + 0.232, -0.019),
                P3(x + 0.232, -0.256, 0.3),
            ],
            if val { 0xa5a39c } else { 0xc9c5bf },
        );
        strip(
            Mat::GRIME,
            &[P3(x - 0.165, 0.002, 0.85), P3(x - 0.109, 0.002, 0.55), P3(x + 0.08, 0.002, 0.59), P3(x + 0.165, 0.002, 0.92)],
            if val { 0xafaca0 } else { 0x898783 },
        );
        if val {
            strip(Mat::BASE, &[P(0.42 * s, -0.21), P(0.42 * s, -0.099), P(0.5 * s, -0.099), P(0.5 * s, -0.21)], 0x847f72);
            strip(Mat::STEEL, &[P(0.4 * s, -0.1), P(0.4 * s, -0.068), P(0.53 * s, -0.068), P(0.53 * s, -0.1)], 0xababab);
        }
        let beam = beams.contains(&s);
        let (q, r) = (1.22 * s, 1.36 * s);
        for d in marks(a, z, 1.5) {
            let roll = b.frame(d).roll * b.course.layout_sign(d);
            if beam {
                b.box_r(Mat::BASE, d, axis(d) + r, -0.004 + r * roll, 0.103, 0.596, 0.128, 0x5b5854, 0., 0., roll);
            }
            b.box_r(Mat::STEEL, d, axis(d) + x, -0.22 - sunk + x * roll, 0.832, 0.108, 0.159, 0x716d63, 0., 0., roll);
        }
        if !beam {
            continue;
        }
        strip(
            Mat::STEEL,
            &[
                P(q, 0.127),
                P(q, 0.338),
                P(r, 0.338),
                P(r, 0.307),
                P(q + s * 0.081, 0.307),
                P(q + s * 0.081, 0.156),
                P(r, 0.156),
                P(r, 0.127),
            ],
            0x8a8a89,
        );
        // The Uijeongbu guide beams are painted white (54981).
        if val {
            strip(Mat::PAINT, &[P(js::min(q, r) - 0.004, 0.341), P(js::max(q, r) + 0.004, 0.341)], 0xe2e3e0);
        }
        strip(Mat::CHROME, &[P(q - s * 0.002, 0.18), P(q - s * 0.002, 0.28)], 0xb7b6ae);
        strip(Mat::RUBBER, &[P(q, -0.017), P(q, 0.072), P(r, 0.072), P(r, -0.017)], 0x413935);
        strip(Mat::STEEL, &[P(q - 0.003 * s, 0.033), P(q - 0.003 * s, 0.066)], 0xa3a19e);
    }
}
/// 건넘선을 지나는 열차의 옆 바퀴가 닿는 빔인가. 빔은 선로에서 1.22~1.36 m 옆에 있고, 안내 바퀴의 바깥 면도 1.22 m다.
/// `off`는 빔이 딸린 곧은 선로에서 안쪽으로 잰 건넘선의 거리다.
fn beam_in_the_way(off: f64) -> bool {
    /// 빔의 바깥 면과 바퀴의 바깥 면을 더한 폭에 여유 2 cm.
    const CLEAR: f64 = 1.36 + 1.22 + 0.02;
    off > 0.01 && off < CLEAR
}
/// 의정부 경전철의 곧은 선로 하나. 발곡의 건넘선 옆에서는 안쪽 빔을 끊고, 하행이 그 건넘선도 놓는다(#26457).
/// 건넘선에는 바퀴가 밟는 두 판과 가운데의 급전 궤도만 있고 제 빔은 없다. 끊는 자리는 폭에서 구한 추정이다.
pub fn crossed_guide(b: &Batch, a: f64, z: f64, second: bool, axis: Axis) {
    const STEP: f64 = 0.5;
    let c = &*b.course;
    let cross = |d: f64| balgok_cross(c, d);
    let marked: Vec<f64> = std::iter::once(a).chain(marks(a + 0.01, z - 0.01, STEP)).chain([z]).collect();
    if !marked.windows(2).any(|w| cross((w[0] + w[1]) / 2.).is_some()) {
        return tyre_guide(b, a, z, axis);
    }
    let inward = if second { -js::sign(gap_at(c, a)) } else { js::sign(gap_at(c, a)) };
    let open = |d: f64| cross(d).is_some_and(|x| beam_in_the_way((x - axis(d)) * inward));
    let mut runs: Vec<(f64, f64, bool, bool)> = vec![];
    for w in marked.windows(2) {
        let mid = (w[0] + w[1]) / 2.;
        let here = (open(mid), !second && cross(mid).is_some());
        match runs.last_mut() {
            Some(run) if (run.2, run.3) == here => run.1 = w[1],
            _ => runs.push((w[0], w[1], here.0, here.1)),
        }
    }
    for (from, to, cut, crossing) in runs {
        let both = [-inward, inward];
        tyre_track(b, from, to, axis, if cut { &both[..1] } else { &both }, 0.);
        if crossing {
            // 토막의 끝은 건넘선의 끝을 `STEP`까지 지난다. 거기서는 가장 가까운 자리의 값이다.
            let ends = |d: f64| (0..=30).flat_map(|k| [d - k as f64 * 0.02, d + k as f64 * 0.02]).find_map(cross).unwrap_or_else(|| axis(d));
            tyre_track(b, from, to, &ends, &[], 0.004);
        }
    }
}

pub fn linear_motor(b: &Batch, a: f64, z: f64, axis: Axis) {
    b.sweep_with(
        Mat::BASE,
        a,
        z,
        &[P(-0.234, -0.169), P(-0.234, -0.068), P(0.234, -0.068), P(0.234, -0.169)],
        0x4c4542,
        1.,
        1.5,
        Sweep { shift: Some(axis), banked: true, ..Sweep::default() },
    );
    b.sweep_with(
        Mat::STEEL,
        a,
        z,
        &[P(-0.24, -0.072), P(-0.24, -0.036), P(0.24, -0.036), P(0.24, -0.072)],
        0xd2cfc9,
        0.8,
        1.5,
        Sweep { shift: Some(axis), banked: true, ..Sweep::default() },
    );
    for d in marks(a, z, 3.) {
        let roll = b.frame(d).roll * b.course.layout_sign(d);
        b.box_r(Mat::RUBBER, d, axis(d), -0.033, 0.48, 0.007, 0.019, 0x474039, 0., 0., roll);
        for x in [-0.19, 0.19] {
            b.box_r(Mat::BASE, d + 0.09, axis(d) + x, -0.031 + x * roll, 0.023, 0.012, 0.028, 0x726d5d, 0., 0., roll);
        }
    }
}

// Airport maglev, cab video 8790 to 8860 and photos 43232 to 44085: pale
// levitation rails on two side beams, open cross ties above a dark void, a
// white strip along the middle and a railed walkway between the tracks.
pub fn maglev_guide(b: &Batch, a: f64, z: f64, axis: Axis, walk: Option<Axis>) {
    let sweep = |key: Mat, profile: &[ProfilePoint], color: u32, tile: f64, axis: Axis| {
        b.sweep_with(key, a, z, profile, color, tile, 5., Sweep { shift: Some(axis), ..Sweep::default() })
    };
    sweep(Mat::BASE, &[P(-0.74, -0.62), P(0.74, -0.62)], 0x34373a, 2., axis);
    for s in [-1., 1.] {
        let x = 0.88 * s;
        sweep(Mat::CEMENT, &[P(x - 0.17, -0.67), P(x - 0.17, -0.15), P(x + 0.17, -0.15), P(x + 0.17, -0.67)], 0xb4b6b5, 2., axis);
        sweep(Mat::STEEL, &[P(x - 0.2, -0.15), P(x - 0.2, 0.), P(x + 0.2, 0.), P(x + 0.2, -0.15)], 0xb9bfc2, 1., axis);
        sweep(Mat::BASE, &[P(x - 0.05, 0.002), P(x + 0.05, 0.002)], 0x8d9294, 1., axis);
    }
    sweep(Mat::BASE, &[P(-0.13, -0.2), P(-0.13, -0.1), P(0.13, -0.1), P(0.13, -0.2)], 0xe3e7e8, 1., axis);
    for d in marks(a, z, 1.4) {
        b.box_(Mat::CEMENT, d, axis(d), -0.27, 1.46, 0.14, 0.2, 0x9a9d9d);
    }
    let Some(walk) = walk else { return };
    let mid = |d: f64| (axis(d) + walk(d)) / 2.;
    let clear = clear_of_switch(&b.course, a, z);
    let rail = |p: f64, q: f64, profile: &[ProfilePoint], color: u32| {
        b.sweep_with(Mat::STEEL, p, q, profile, color, 0.8, 5., Sweep { shift: Some(&mid), ..Sweep::default() })
    };
    for &[p, q] in &clear {
        rail(p, q, &[P(-0.42, -0.24), P(-0.42, -0.12), P(0.42, -0.12), P(0.42, -0.24)], 0xa9afb1);
        for d in marks(p, q, 4.8) {
            b.box_(Mat::STEEL, d, mid(d), -0.117, 0.8, 0.008, 0.05, 0x6c7274);
        }
    }
    // The platforms have no walkway rails.
    if js::abs((a + z) / 2. - b.course.nearest((a + z) / 2.).d) < 34. {
        return;
    }
    for &[p, q] in &clear {
        for s in [-1., 1.] {
            for y in [0.12, 0.5, 0.88] {
                rail(p, q, &[P(0.4 * s, y - 0.025), P(0.4 * s, y + 0.025), P(0.36 * s, y + 0.025)], 0xb4babd);
            }
            for d in marks(p, q, 3.) {
                b.box_(Mat::STEEL, d, mid(d) + 0.42 * s, 0.36, 0.05, 1.06, 0.07, 0xaab0b3);
            }
        }
    }
}

// EverLine deck. A pale slab carries the rails on separate concrete seats.
// The cable walkway between the tracks stands above the rails like a low wall
// and has yellow edge lines (RPyeaOIIqRE 66 to 87 s).
// Widths follow the front views at Eojeong and Dunjeon and are estimates.
pub fn guideway_deck(b: &Batch, a: f64, z: f64, axis: Axis, second: bool) {
    let slab = [P3(-1.77, -0.3, 0.72), P(-1.2, -0.29), P(0., -0.29), P(1.2, -0.29), P3(1.77, -0.3, 0.72)];
    b.sweep_with(Mat::CEMENT, a, z, &slab, 0xcad0d8, 2.4, 2.5, Sweep { shift: Some(axis), ..Sweep::default() });
    if second {
        return;
    }
    let mid = |d: f64| gap_at(&b.course, d) / 2.;
    // The stairs and the belts of the island there go down through the slab and the walkway.
    let hole = twin_hole(&b.course, a, z);
    let beside = |p: f64, q: f64| {
        let parts = hole.map_or(vec![[p, q]], |([u, v], _)| vec![[p, js::min(q, u)], [js::max(p, v), q]]);
        parts.into_iter().filter(|[p, q]| q - p > 0.01)
    };
    // At Giheung the tracks part around the island. The slab fills the
    // space between them and the walkway follows its centre.
    if gap_at(&b.course, a) > 4.3 || gap_at(&b.course, z) > 4.3 {
        let fill = |d: f64| js::max(0.1, mid(d) - 1.7);
        let lay = |p: f64, q: f64, shift: Axis, stretch: Axis| {
            let o = Sweep { shift: Some(shift), stretch: Some(stretch), ..Sweep::default() };
            b.sweep_with(Mat::CEMENT, p, q, &[P(-1., -0.31), P(1., -0.31)], 0xc4cad2, 2.4, 2.5, o);
        };
        for [p, q] in beside(a, z) {
            lay(p, q, &mid, &fill);
        }
        if let Some(([u, v], half)) = hole {
            let strip = |d: f64| js::max(0.05, (fill(d) - half) / 2.);
            for s in [-1., 1.] {
                lay(u, v, &|d| mid(d) + s * (half + strip(d)), &strip);
            }
        }
    }
    let walkway = [P3(-0.36, -0.31, 0.6), P(-0.36, 0.5), P(0.36, 0.5), P3(0.36, -0.31, 0.6)];
    // The coaches need more room on a bend, where the walkway gets narrower
    // (Jt-wJk5vgaQ shows such a step between Jiseok and Eojeong).
    let c = &b.course;
    let pivot = c.length_of_car * 0.348;
    let sweep = (js::pow(c.length_of_car / 2., 2.) - js::pow(pivot, 2.)) / 2.;
    let bend = |d: f64| js::max_of([-4., 0., 4.].map(|o| js::abs(c.curvature(js::min(c.length, js::max(0., d + o))))));
    let half = |d: f64| js::min(0.36, js::max(0.1, mid(d) - c.line.train.width / 2. - 0.045 - sweep * bend(d)));
    let wide = |d: f64| half(d) / 0.36;
    let along = || Sweep { shift: Some(&mid), stretch: Some(&wide), ..Sweep::default() };
    for [p, q] in walkway_runs(&b.course, a, z).into_iter().flat_map(|[p, q]| beside(p, q)) {
        b.sweep_with(Mat::CEMENT, p, q, &walkway, 0xc6ccd0, 2., 2.5, along());
        for d in [p, q] {
            if d > a && d < z {
                b.box_(Mat::CEMENT, d, mid(d), 0.095, half(d) * 2., 0.81, 0.05, 0xc6ccd0);
            }
        }
        for s in [-1., 1.] {
            let line = [P(s * 0.3 - 0.025, 0.504), P(s * 0.3 + 0.025, 0.504)];
            b.sweep_with(Mat::PAINT, p, q, &line, 0xcdb95e, 1., 2.5, along());
        }
    }
    crossovers(b, a, z, rail_centre(b.course.line.train.gauge));
    depot_triangle(b, a, z, rail_centre(b.course.line.train.gauge));
}
/// EverLine supply rail under a pale cover. Between stations it runs beside the
/// parapet (Jt-wJk5vgaQ and RPyeaOIIqRE). The 1.5 m offset is an estimate.
pub fn power_rail(b: &Batch, a: f64, z: f64, x: f64, axis: Axis) {
    let along = || Sweep { shift: Some(axis), ..Sweep::default() };
    b.sweep_with(Mat::PAINT, a, z, &[P(x - 0.09, 0.1), P(x - 0.09, 0.2), P(x + 0.09, 0.2), P(x + 0.09, 0.1)], 0xd3d5d3, 1., 2., along());
    b.sweep_with(Mat::STEEL, a, z, &[P(x - 0.04, 0.06), P(x - 0.04, 0.11), P(x + 0.04, 0.11), P(x + 0.04, 0.06)], 0x847661, 1., 2., along());
    for d in marks(a, z, 2.5) {
        b.box_(Mat::BASE, d, axis(d) + x, -0.09, 0.1, 0.38, 0.09, 0x4c3c36);
    }
}
pub fn plinth(b: &Batch, d: f64, x: f64, g: f64, roll: f64, detail: bool) {
    for s in [-1., 1.] {
        let y = s * g * js::sin(roll);
        b.box_r(Mat::CEMENT, d, x + s * g, y - 0.225, 0.44, 0.13, 0.36, 0xb9b4a8, 0., 0., roll);
        b.box_r(Mat::STEEL, d, x + s * g, y - 0.15, 0.3, 0.02, 0.17, 0x54473d, 0., 0., roll);
        if detail {
            for k in [-1., 1.] {
                b.box_r(Mat::BASE, d, x + s * g + k * 0.092, y - 0.122, 0.05, 0.044, 0.075, 0x594336, 0., 0.14, roll);
            }
        }
    }
}
