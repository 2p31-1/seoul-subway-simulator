//! Same-direction platform pairs seen in src/scene/geumjeong.ts
use crate::scene::open_concrete;
use crate::scene::props::placing::platform as fittings;
use super::board_sizes::hang_board;
use super::track_boards::{board_reach, spots};
use super::catenary::{FLIGHT_ROOM, support, support_beside, supports_on};
use super::geometry::{Batch, Sweep, HALF, P, PI, WHITE};
use super::open_station::{Apron, Bench};
use super::signs::Signs;
use super::station_survey::station_survey;
use super::stations::platform_form::{form_materials, Floor};
use super::stations::landing::{Block, STONE, carve, ceiling, keep_room, paving};
use super::other_lines::{dug, mate_pair, mate_roads};
use super::turnout::platform_end as reach_end;
use super::way::gap_at;
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, WEB_LOOK};
use super::ballast::beside;
use crate::seoul::map::l1::open_roads;
const WIDTH: f64 = 7.5;
/// Width of the two islands. Where both lines are on the shared map their roads give it, the
/// same from either line. The lines close up by some 0.3 m along the platforms, whose edges
/// are straight, so the narrowest place counts.
fn width(c: &Course, st: &Platform) -> f64 {
    let room = |d: f64| {
        let ([mut a, mut b], own) = (mate_pair(c, d)?, gap_at(c, d));
        if a > b {
            (a, b) = (b, a);
        }
        Some(js::min(js::abs(a - js::min(0., own)), js::abs(b - js::max(0., own))) - 2. * st.edge)
    };
    let rooms = js::through(st.d - st.half, st.d + st.half, 10.).into_iter().filter_map(room);
    rooms.reduce(js::min).unwrap_or(WIDTH)
}
/// `own`의 두 선로와, `a`에서 `z` 사이를 지나는 두 노선의 선로 가운데 가장 바깥의 둘. 1호선 장면의 4호선은 승강장 끝을 지나
/// 바깥으로 벌어지므로, 승강장 가운데의 간격으로 세운 대합실의 바깥 기둥은 그 열차 안에 섰다.
fn outermost(c: &Course, [a, z]: [f64; 2], own: [f64; 2]) -> [f64; 2] {
    if WEB_LOOK {
        return own;
    }
    let roads = js::through(a, z, 2.).into_iter().flat_map(|d| mate_pair(c, d).into_iter().flatten().chain([0., gap_at(c, d)]));
    roads.fold(own, |[l, r], x| [js::min(l, x), js::max(r, x)])
}
/// Whether either line lays its own roads through the station.
fn shared(c: &Course) -> bool {
    mate_pair(c, c.stations.iter().find(|s| s.stop.name == "금정").map_or(-1., |s| s.d)).is_some()
}
const RUN: f64 = 134.;

pub fn geumjeong_aprons(c: &Course, st: &Platform, gap: f64) -> Vec<Apron> {
    let s = if c.line.code == "K4" { 1. } else { -1. };
    let left = if s > 0. { st.edge } else { -st.edge - width(c, st) };
    let right = left + width(c, st);
    vec![
        Apron {
            left,
            right,
            fence: s,
        },
        Apron {
            left: gap - right,
            right: gap - left,
            fence: -s,
        },
    ]
}

pub fn geumjeong_mapped(c: &Course, x: f64, z: f64) -> bool {
    if (x + 3060.).abs() > 100. || (z - 21495.).abs() > 155. {
        return false;
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.name == "금정") else {
        return false;
    };
    if st.layout.as_deref() != Some("twin") {
        return false;
    }
    let p = c.frame(st.d);
    let (dx, dz) = (x - p.x, z - p.z);
    let side = dz * p.dx - dx * p.dz;
    let offset = if st.side > 0. {
        3.2
    } else {
        width(c, st) + 2. * st.edge + 3.65
    };
    (dx * p.dx + dz * p.dz).abs() < RUN && side > -offset && side < gap_at(c, st.d) + offset
}
// North and south cut nodes in seoul-yards.bin. Physical order looking
// toward Gunpo. Reverse the order for the northbound driving frame.
const THROATS: [[(f64, f64); 6]; 2] = [
    [
        (-3091., 21361.5),
        (-3100., 21371.),
        (-3104.4, 21370.4),
        (-3108.2, 21372.7),
        (-3113.2, 21373.),
        (-3127.7, 21369.1),
    ],
    [
        (-2995.6, 21617.5),
        (-3009.2, 21612.4),
        (-3013.5, 21614.6),
        (-3017.5, 21616.3),
        (-3022.2, 21618.6),
        (-3031.4, 21628.4),
    ],
];

fn project(c: &Course, mut d: f64, x: f64, z: f64) -> (f64, f64, f64) {
    for _ in 0..4 {
        let p = c.frame(d);
        d += (x - p.x) * p.dx + (z - p.z) * p.dz;
    }
    let p = c.frame(d);
    (d, p.flat((z - p.z) * p.dx - (x - p.x) * p.dz), p.y)
}

pub fn geumjeong_level(c: &Course, x: f64, z: f64, y: f64) -> f64 {
    if (x + 3060.).abs() > 125. || (z - 21495.).abs() > 211. {
        return y;
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.name == "금정") else {
        return y;
    };
    if st.layout.as_deref() != Some("twin") {
        return y;
    }
    let (d, q, h) = project(c, st.d, x, z);
    let offset = if st.side > 0. {
        0.
    } else {
        width(c, st) + 2. * st.edge
    };
    if q < -offset - 3.5 || q > gap_at(c, st.d) + offset + 3.5 {
        return y;
    }
    let t = 1. - smoothstep(145., 204., (d - st.d).abs());
    // The tracks between the two pairs keep to the level of the main line.
    let h = gyeongbu_rail(c, x, z).filter(|_| !dug(c).is_empty()).map_or(h, |(rail, _)| rail);
    y + (h - 0.593 - y) * t
}

/// 경부선이 4호선 옆을 지나는 구간의 [z, 레일 높이]. 1호선 열차가 달리는 선형(`K1S`)의
/// 높이를 옮긴 것이라, 4호선에서 보아도 1호선을 탈 때와 같은 높이에 있다. 그 높이 자체는 추정이다.
const GYEONGBU: [[f64; 2]; 21] = [
    [20303., 38.83],
    [20341., 38.62],
    [20490., 37.57],
    [20621., 36.51],
    [20683., 36.11],
    [20745., 36.49],
    [20807., 37.42],
    [20936., 39.28],
    [21007., 40.06],
    [21080., 40.26],
    [21229., 41.07],
    [21303., 41.47],
    [21378., 41.79],
    [21603., 41.8],
    [21715., 41.99],
    [22126., 42.91],
    [22314., 43.32],
    [22426., 43.5],
    [22538., 44.02],
    [22651., 44.76],
    [22729., 45.26],
];
/// 4호선에서 보는 경부선의 레일 높이와, 그 높이를 따르는 몫(구간의 두 끝에서 0). 4호선은 북쪽에서
/// 그 밑으로, 남쪽에서 고가로 그 위를 지나므로 4호선의 높이를 따르면 안 된다. 두정 남쪽에서는 완행이 고가로 넘는다.
pub fn gyeongbu_rail(c: &Course, x: f64, z: f64) -> Option<(f64, f64)> {
    if let Some(at) = super::dujeong_flyover::rail(c, x, z) {
        return Some(at);
    }
    let last = GYEONGBU.len() - 1;
    if !(-3800. ..-2560.).contains(&x) || z <= GYEONGBU[0][0] || z >= GYEONGBU[last][0] || c.line.code != "K4" && dug(c).is_empty() {
        return None;
    }
    let i = GYEONGBU[1..last].iter().filter(|p| p[0] <= z).count();
    let ([a, p], [b, q]) = (GYEONGBU[i], GYEONGBU[i + 1]);
    let end = js::min(z - GYEONGBU[0][0], GYEONGBU[last][0] - z);
    Some((mix(p, q, (z - a) / (b - a)), smoothstep(0., 60., end)))
}

// Line 1 has the two through tracks between its own. They run into its
// pair on either side of the station, this far from the running road.
fn merged(c: &Course, d: f64, r: f64) -> f64 {
    gap_at(c, d) * (1. - smoothstep(134., 258., r)) / 3.
}
/// Offsets of the through tracks where they join Line 1.
pub fn geumjeong_through(c: &Course, d: f64) -> Option<[f64; 2]> {
    // On the shared map the mains run on between the pair (map/l1.rs).
    if c.line.code == "K4" || open_roads(c, d).is_some() {
        return None;
    }
    let st = c.nearest(d);
    let r = (d - st.d).abs();
    if r > 258. || st.stop.name != "금정" || st.layout.as_deref() != Some("twin") {
        return None;
    }
    let x = merged(c, d, r);
    Some([x, gap_at(c, d) - x])
}

fn transfer_road(b: &Batch, d: f64, roads: &[f64], index: usize) {
    let c = &*b.course;
    let x = roads[index];
    let gap = gap_at(c, d);
    let merge = c.line.code != "K4" && (index == 2 || index == 3);
    let end = |s: f64| {
        if merge {
            return (d + s * 258., 0., 0.);
        }
        let (u, v) =
            THROATS[if s * c.dir < 0. { 0 } else { 1 }][if c.dir > 0. { index } else { 5 - index }];
        project(c, d, u, v)
    };
    let left = end(-1.);
    let right = end(1.);
    let (a, z) = (left.0, right.0);
    let shift = |at: f64| {
        let r = (at - d).abs();
        if r <= 105. {
            return 0.;
        }
        if merge {
            let q = merged(c, at, r);
            return (if x < gap / 2. { q } else { gap_at(c, at) - q }) - x;
        }
        let tip = if at < d { left } else { right };
        (tip.1 - x) * smoothstep(105., (tip.0 - d).abs(), r)
    };
    let opts = || Sweep {
        shift: Some(&shift),
        ..Sweep::default()
    };
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &[
            P(x - 2.16, -9.),
            P(x - 2.02, -0.56),
            P(x + 2.02, -0.56),
            P(x + 2.16, -9.),
        ],
        0x89847c,
        2.,
        2.,
        opts(),
    );
    if !WEB_LOOK {
        let axis = |d: f64| x + shift(d);
        beside::along(b, a, z, &axis, &|_| 0., -0.59, 0xb9b2a4);
        for q in [-0.751, 0.751] {
            super::way::running_rail(b, a, z, q, &axis, true, false);
        }
    } else {
    b.sweep_with(
        Mat::STONE,
        a,
        z,
        &[
            P(x - 1.91, -0.59),
            P(x - 1.39, -0.27),
            P(x + 1.39, -0.27),
            P(x + 1.91, -0.59),
        ],
        0x74685f,
        1.65,
        2.,
        Sweep {
            height: Some(&|at, _, y| {
                y - if merge {
                    0.26 * smoothstep(169., 228., (at - d).abs())
                } else {
                    0.
                }
            }),
            ..opts()
        },
    );
    }
    let (pitch, [level, wide, high, long]) = if WEB_LOOK { (0.72, [-0.191, 2.35, 0.14, 0.22]) } else { (0.625, [-0.251, 2.47, 0.18, 0.26]) };
    let mut t = if WEB_LOOK { a + 0.26 } else { js::ceil(a / pitch) * pitch };
    while t < z {
        let q = x + shift(t);
        if !merge || q.min(gap_at(c, t) - q) >= 1.45 {
            b.box_r(
                Mat::SLEEPER,
                t,
                q,
                level,
                wide,
                high,
                long,
                0x807369,
                js::atan(shift(t - 0.5) - shift(t + 0.5)),
                0.,
                0.,
            );
        }
        t += pitch;
    }
    for offset in if WEB_LOOK { &[-0.751, 0.751][..] } else { &[] } {
        let q = x + offset;
        b.sweep_with(
            Mat::STEEL,
            a,
            z,
            &[
                P(q - 0.046, -0.13),
                P(q - 0.036, 0.),
                P(q + 0.036, 0.),
                P(q + 0.046, -0.13),
            ],
            0xa69992,
            1.,
            1.5,
            opts(),
        );
    }
    for h in [5.19, 5.96] {
        b.sweep_with(
            Mat::STEEL,
            a,
            z,
            &[
                P(x - 0.017, h),
                P(x, h + 0.029),
                P(x + 0.017, h),
                P(x - 0.017, h),
            ],
            0x443d34,
            1.,
            2.,
            Sweep {
                height: Some(&|at, _, y| {
                    y - if merge {
                        0.
                    } else {
                        0.593
                            * smoothstep(
                                105.,
                                ((if at < d { a } else { z }) - d).abs(),
                                (at - d).abs(),
                            )
                    }
                }),
                ..opts()
            },
        );
    }
}

fn transfer_doors(b: &Batch, st: &Platform, labels: &Signs, number: usize, x: f64, s: f64, f: f64) {
    let (a, z) = (st.d - 101., st.d + 101.);
    let color = if number == 2 || number == 3 {
        0x204e9a
    } else {
        0x50a6c1
    };
    let top = f + 2.27;
    let board = labels.geumjeong.as_ref().map(|g| g[number - 1]);
    let slab = x - s * 0.18;
    b.sweep(
        Mat::BASE,
        a,
        z,
        &[
            P(slab - s * 0.12, top),
            P(slab - s * 0.12, top + 0.65),
            P(slab + s * 0.12, top + 0.65),
            P(slab + s * 0.12, top),
            P(slab - s * 0.12, top),
        ],
        0xbcbfc1,
        1.,
        3.2,
    );
    for u in [-1., 1.] {
        let q = slab + u * 0.125;
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(q, top + 0.063), P(q, top + 0.11)],
            color,
            1.,
            3.2,
        );
    }
    b.sweep(
        open_concrete::tactile(b, Mat::BUMPS, true),
        a,
        z,
        &[P(x - s * 0.77, f + 0.0105), P(x - s * 0.47, f + 0.0105)],
        0xffffff,
        0.304,
        2.,
    );
    b.sweep(
        Mat::PAINT,
        a,
        z,
        &[P(x - s * 0.05, f + 0.005), P(x - s * 0.11, f + 0.005)],
        0xf6f1df,
        1.,
        3.2,
    );
    let mut cursor = a;
    let fixed = |lo: f64, hi: f64| {
        let n = ((hi - lo) / 1.76).ceil() as usize;
        let l = (hi - lo) / n as f64;
        for j in 0..n {
            let d = lo + (j as f64 + 0.5) * l;
            b.box_(
                Mat::GLASS,
                d,
                slab,
                f + 1.2,
                0.024,
                2.10,
                l - 0.045,
                0x94a9b3,
            );
            b.box_(
                Mat::STEEL,
                d - l / 2.,
                slab,
                f + 1.13,
                0.12,
                2.26,
                0.07,
                0x999d9e,
            );
            b.box_(Mat::BASE, d, slab, f + 0.09, 0.095, 0.18, l, 0x838582);
            b.box_(
                Mat::PAINT,
                d,
                slab,
                f + 1.02,
                0.032,
                0.046,
                l - 0.05,
                0xc2dbe2,
            );
        }
    };
    for car in 0..10 {
        for offset in [-7.08, -2.36, 2.36, 7.08] {
            let d = st.d - 90. + 20. * car as f64 + offset;
            fixed(cursor, d - 0.93);
            cursor = d + 0.93;
            for o in [-1., 1.] {
                let q = slab - s * 0.066;
                b.box_(
                    Mat::GLASS,
                    d + o * 0.46,
                    q,
                    f + 1.16,
                    0.028,
                    2.13,
                    0.89,
                    0x98b3be,
                );
                b.box_(
                    Mat::RUBBER,
                    d + o * 0.03,
                    q,
                    f + 1.14,
                    0.049,
                    2.22,
                    0.056,
                    0x262628,
                );
                b.box_(
                    Mat::STEEL,
                    d + o * 0.92,
                    slab,
                    f + 1.13,
                    0.215,
                    2.26,
                    0.102,
                    0xb9babb,
                );
                b.box_(
                    Mat::PAINT,
                    d + o * 0.46,
                    q,
                    f + 1.02,
                    0.036,
                    0.053,
                    0.85,
                    0xbcdadd,
                );
            }
            b.box_(
                Mat::LIGHT,
                d,
                slab,
                top + 0.679,
                0.16,
                0.055,
                0.33,
                0x518262,
            );
            if let Some(board) = board {
                b.face(
                    board.header,
                    d,
                    slab - s * 0.129,
                    top + 0.35,
                    2.22,
                    0.37,
                    -s * HALF,
                    WHITE,
                    0.,
                )
            }
        }
    }
    fixed(cursor, z);
    let wide = width(&b.course, st);
    for t in [-1., 1.] {
        let end = st.d + 105. * t;
        for j in 0..5 {
            b.box_(
                Mat::STEEL,
                end,
                x - s * wide / 2.,
                f + 0.14 + j as f64 * 0.28,
                wide,
                0.045,
                0.063,
                0x8d8d85,
            )
        }
        for j in 0..=10 {
            b.box_(
                Mat::STEEL,
                end,
                x - s * wide * j as f64 / 10.,
                f + 0.665,
                0.055,
                1.33,
                0.06,
                0x8a8b87,
            )
        }
        b.box_(
            Mat::STEEL,
            end - t * 2.,
            x,
            f + 0.64,
            0.055,
            1.3,
            4.,
            0x949491,
        );
    }
}

fn platform_end(b: &Batch, at: f64, mid: f64, f: f64, t: f64, down: bool) {
    let d = at - t * 1.65;
    b.box_(
        Mat::BASE,
        d,
        mid,
        f + 1.16,
        3.42,
        2.32,
        2.68,
        if down { 0xc6c8ca } else { 0x666b70 },
    );
    b.box_(Mat::STEEL, d, mid, f + 2.34, 3.6, 0.11, 2.84, 0x999c9c);
    for u in [-1., 1.] {
        let q = mid + u * 1.73;
        if down {
            b.box_(Mat::STEEL, d, q, f + 1.72, 0.06, 0.68, 1.09, 0x444749);
            for j in 0..7 {
                b.box_(
                    Mat::STEEL,
                    d,
                    q + u * 0.032,
                    f + 1.45 + j as f64 * 0.087,
                    0.044,
                    0.034,
                    1.05,
                    0x909197,
                );
            }
        } else {
            b.box_(
                Mat::PAINT,
                d - t * 1.35,
                mid + u * 1.47,
                f + 1.14,
                0.17,
                2.28,
                0.036,
                0xf6853b,
            );
            let (x, p) = (mid + u * 0.539, d - t * 2.02);
            b.box_(
                Mat::BASE,
                d - t * 1.68,
                x,
                f + 0.987,
                1.04,
                1.974,
                0.67,
                0xb9bec2,
            );
            b.box_(Mat::RUBBER, p, x, f + 0.367, 0.71, 0.205, 0.032, 0x353739);
            b.box_(
                Mat::BASE,
                p,
                x,
                f + 1.39,
                0.896,
                0.9,
                0.042,
                if u > 0. { 0x634035 } else { 0x394b4b },
            );
            b.box_(
                Mat::LIGHT,
                p,
                x + 0.263,
                f + 0.771,
                0.225,
                0.078,
                0.065,
                0xacf171,
            );
            if u > 0. {
                b.box_(
                    Mat::LAMP,
                    p - t * 0.024,
                    x - 0.094,
                    f + 1.393,
                    0.478,
                    0.59,
                    0.036,
                    0xbfddec,
                );
            } else {
                for i in 0..7 {
                    for j in 0..3 {
                        b.box_(
                            Mat::PAINT,
                            p - t * 0.031,
                            x - 0.37 + i as f64 * 0.123,
                            f + 1.142 + j as f64 * 0.25,
                            0.086,
                            0.144,
                            0.03,
                            [0x88c097, 0x5998bd, 0xe6a67e][(i + j) % 3],
                        );
                    }
                }
            }
        }
    }
}

fn communication(b: &Batch, labels: &Signs, d: f64, x: f64, s: f64, f: f64) {
    let side = x + s * 0.422;
    b.box_(Mat::PAINT, d, side, 3.845, 0.491, 0.491, 0.068, 0x862121);
    for k in [-1., 1.] {
        b.box_(
            Mat::PAINT,
            d + k * 0.214,
            x,
            f + 1.33,
            0.286,
            0.446,
            0.102,
            0xedbd36,
        );
        b.box_(
            Mat::BASE,
            d + k * 0.271,
            x,
            f + 1.294,
            0.214,
            0.305,
            0.02,
            0x4f5761,
        );
        if let Some(sos) = labels.geumjeong_sos {
            b.face(
                sos,
                d + k * (0.037 + b.print_gap(d)),
                side,
                3.845,
                0.484,
                0.484,
                if k > 0. { PI } else { 0. },
                WHITE,
                0.,
            );
        }
    }
}

fn concourse(b: &Batch, stairs: &[f64], foot: f64, d: f64, x: f64, span: f64, north: bool) {
    let r = if north { 2.56 } else { 12. };
    let doors: Vec<Block> = stairs.iter().map(|q| [[foot - 0.9, foot + 0.9], [q - 1.42, q + 1.42], [7.57, 10.05]]).collect();
    let open = |key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, color: u32| {
        for [[a, z], [p, q], [low, high]] in carve([[d - l / 2., d + l / 2.], [x - w / 2., x + w / 2.], [y - h / 2., y + h / 2.]], &doors) {
            b.box_(key, (a + z) / 2., (p + q) / 2., (low + high) / 2., q - p, high - low, z - a, color);
        }
    };
    let wide = span - 1.6;
    keep_room(b, [d - r, d + r], [x - wide / 2., x + wide / 2.], 7.64);
    paving(b, [d - r + 0.05, d + r - 0.05], [x - wide / 2., x + wide / 2.], 7.64, STONE);
    for t in if north { &[0.][..] } else { &[-0.6, -0.2, 0.2, 0.6][..] } {
        for u in js::upto(x - wide / 2. + 1.6, x + wide / 2. - 0.8, 3.) {
            b.box_(Mat::LAMP, d + t * r, u, 10.36, 1.3, 0.05, 0.22, 0xf4f8ff);
        }
    }
    if !north {
        b.box_(Mat::BASE, d, x, 10.42, wide, 0.06, 2. * r - 0.3, 0xe2e1dc);
        ceiling(b, [d - r + 0.15, d + r - 0.15], [x - wide / 2., x + wide / 2.], 10.39);
    }
    b.box_(Mat::CEMENT, d, x, 7.15, span, 0.94, r * 2., 0x929190);
    for k in [-1., 1.] {
        let q = d + k * r;
        b.box_(Mat::STEEL, q, x, 6.73, span, 0.24, 0.23, 0x6e7477);
        open(
            Mat::GLASS,
            q,
            x,
            if north { 8.31 } else { 9.06 },
            span,
            if north { 1.38 } else { 2.88 },
            0.081,
            0x69969b,
        );
        open(
            Mat::PAINT,
            q,
            x,
            7.97,
            span,
            0.28,
            0.13,
            if north { 0x508ca6 } else { 0xb28365 },
        );
        let end = x + k * (span / 2. - 0.46);
        for o in [-1., 1.] {
            b.box_(
                Mat::CEMENT,
                d + o * r * 0.8,
                end,
                3.28,
                0.84,
                6.95,
                0.84,
                0xb8b7b2,
            );
        }
        if !north {
            open(Mat::BASE, q, x, 10.07, span, 1.26, 0.25, 0x914f40);
            open(Mat::BASE, q, x, 8.03, span, 0.84, 0.25, 0xa4614c);
            b.box_(Mat::BASE, d, end, 9.02, 0.62, 3.12, r * 2., 0x915848);
            for j in -2i32..=2 {
                let (at, h, u) = (
                    d + j as f64 * 4.25,
                    3.55 - j.abs() as f64 * 0.74,
                    end + k * 0.44,
                );
                b.box_(Mat::STEEL, at, u, 7.56 + h / 2., 0.19, h, 4.22, 0x475763);
                b.box_(
                    Mat::PAINT,
                    at,
                    u + k * 0.14,
                    7.56 + h,
                    0.35,
                    0.18,
                    4.42,
                    0xe4e3d7,
                );
                for o in [-1., 1.] {
                    b.box_(
                        Mat::PAINT,
                        at + o * 2.04,
                        u + k * 0.14,
                        7.56 + h / 2.,
                        0.29,
                        h,
                        0.16,
                        0xe4e3d7,
                    );
                }
                b.box_(
                    Mat::STEEL,
                    at,
                    u + k * 0.13,
                    7.56 + h / 2.,
                    0.12,
                    h,
                    0.07,
                    0xbac0bf,
                );
            }
        }
        for j in -10..=10 {
            open(
                Mat::STEEL,
                q,
                x + j as f64 * span / 20.,
                if north { 8.31 } else { 9.06 },
                0.109,
                if north { 1.38 } else { 2.88 },
                0.153,
                0xb0b2ac,
            );
        }
    }
    if north {
        for j in -6..6 {
            let angle = (j as f64 + 0.5) * PI / 12.;
            let (at, y) = (d + r * js::sin(angle), 9. + r * js::cos(angle));
            // The lowest sheet is open above the doors.
            let gaps = if js::abs(js::sin(angle)) > 0.98 && (at - d) * (foot - d) > 0. { stairs } else { &[] };
            let mut from = x - span / 2.;
            let mut gaps: Vec<f64> = gaps.to_vec();
            js::sort_by(&mut gaps, |p, q| p - q);
            for [l, z] in gaps.iter().map(|q| [q - 1.42, q + 1.42]).chain([[x + span / 2.; 2]]) {
                b.box_r(Mat::PAINT, at, (from + l) / 2., y, l - from, 0.129, 0.704, 0x388c83, 0., -angle, 0.);
                from = z;
            }
            for i in -10..=10 {
                if gaps.iter().any(|q| js::abs(x + i as f64 * span / 20. - q) < 1.5) {
                    continue;
                }
                b.box_r(
                    Mat::STEEL,
                    at,
                    x + i as f64 * span / 20.,
                    y,
                    0.103,
                    0.164,
                    0.708,
                    0x939691,
                    0.,
                    -angle,
                    0.,
                );
            }
        }
    } else {
        b.box_(Mat::BASE, d, x, 10.61, span, 0.34, 2. * r + 0.14, 0x8f6556);
        b.box_(
            Mat::PAINT,
            d,
            x,
            10.92,
            span + 0.48,
            0.32,
            2. * r + 0.62,
            0xc0c4c4,
        );
        b.box_(
            Mat::PAINT,
            d - b.course.dir * 10.,
            x,
            11.24,
            span + 0.52,
            0.38,
            4.28,
            0x416b9d,
        );
        crate::scene::stations::k1s_anyang::geumjeong(b, [d, x, 7.64], r, wide);
    }
}
fn stair_flight(b: &Batch, at: f64, x: f64, t: f64, f: f64, labels: &Signs) {
    let w = 2.71;
    #[cfg(test)]
    fittings::clear::flight([at, at + t * 15.52], x, 0.56 + 0.28 / 2.);
    for i in 0..40 {
        let d = at + t * (i as f64 + 0.5) * 0.388;
        let h = (7.62 - f) * (i as f64 + 1.) / 40.;
        b.box_(Mat::CEMENT, d, x, f + h / 2., w, h, 0.39, 0x868785);
        b.box_(
            Mat::STEEL,
            d - t * 0.16,
            x,
            f + h,
            w,
            0.016,
            0.053,
            0xbec1be,
        );
    }
    for u in [-1., 1.] {
        let q = x + u * 1.38;
        b.rod(
            Mat::STEEL,
            b.coord(at, q, f + 0.96),
            b.coord(at + t * 15.52, q, 8.58),
            0.045,
            0xc5c6c3,
            0.,
        );
        for j in 0..=10 {
            let d = at + t * j as f64 * 1.552;
            let y = f + (7.62 - f) * j as f64 / 10.;
            b.box_(Mat::STEEL, d, q, y + 1.43, 0.082, 2.86, 0.082, 0x878c90);
        }
        b.box_r(
            Mat::GLASS,
            at + t * 7.76,
            q,
            (7.62 + f) / 2. + 1.43,
            0.058,
            2.64,
            16.81,
            0x619b9b,
            0.,
            t * 0.394,
            0.,
        );
    }
    b.box_r(
        Mat::BASE,
        at + t * 7.76,
        x,
        (7.62 + f) / 2. + 2.86,
        2.93,
        0.159,
        16.81,
        0x348677,
        0.,
        t * 0.394,
        0.,
    );
    b.box_(
        Mat::RUBBER,
        at - t * 0.19,
        x,
        f + 2.54,
        2.79,
        0.63,
        0.18,
        0x1e3449,
    );
    b.face(
        labels.exit,
        at - t * 0.29,
        x,
        f + 2.54,
        2.65,
        0.56,
        if t > 0. { 0. } else { PI },
        WHITE,
        0.,
    );
    b.box_(
        Mat::BUMPS,
        at - t * 0.56,
        x,
        f + 0.0105,
        5.63,
        0.022,
        0.28,
        WHITE,
    );
}

/// Space frame under the corrugated deck: tubes along and across the platform
/// with slanting webs up to the roof. Photographs of both islands show about
/// three cross tubes to a column bay. Spacings are estimates.
fn roof_frame(b: &Batch, lo: f64, hi: f64, mid: f64, roof: f64, color: u32) {
    let low = roof - 0.34;
    let half = 3.7;
    let cell = half / 2.;
    let light = 0xd2c9b6;
    let under = |u: f64| roof + 0.6 * (1. - js::abs(u) / 3.87);
    for u in [-half, -cell, 0., cell, half] {
        let (l, r) = (mid + u - 0.045, mid + u + 0.045);
        let tube = [P(l, low + 0.05), P(l, low - 0.04), P(r, low - 0.04), P(r, low + 0.05)];
        b.sweep(Mat::STEEL, lo, hi, &tube, if u != 0. { light } else { color }, 1., 3.2);
    }
    // Thin plates stand in for the slanting tubes, which are seen from below
    // against the dark deck only.
    let web = |[d, x, y]: [f64; 3], [e, q, h]: [f64; 3]| {
        let t = 0.032;
        let (aside, over) = if e == d { (0., t * 2.) } else { (t * 2., 0.) };
        let (p, r) = (b.coord(d, mid + x, y), b.coord(e, mid + q, h));
        let (n, m) = (b.coord(d, mid + x + aside, y + over), b.coord(e, mid + q + aside, h + over));
        b.quad(Mat::STEEL, p, r, m, n, light, 1.);
    };
    let n = js::max(1., js::round((hi - lo) / 2.67));
    let step = (hi - lo) / n;
    for i in js::range_to(0., n) {
        let d = lo + i * step;
        b.box_(Mat::STEEL, d, mid, low, half * 2., 0.08, 0.08, light);
        for o in [-1., 1.] {
            web([d, 0., low], [d, o * cell / 2., under(cell / 2.)]);
            web([d, o * cell / 2., under(cell / 2.)], [d, o * cell, low]);
            web([d, o * cell, low], [d, o * cell * 1.5, under(cell * 1.5)]);
            web([d, o * cell * 1.5, under(cell * 1.5)], [d, o * half, low]);
        }
        if i < n {
            for u in [-cell, 0., cell] {
                web([d, u, low], [d + step / 2., u, under(u)]);
                web([d + step / 2., u, under(u)], [d + step, u, low]);
            }
        }
    }
}

/// Player's line first, transfer across the same island second. The two
/// tracks on each island run in the same direction (photos 982 and 983).
fn platform_pair(four: bool, down: bool) -> (usize, usize) {
    match (four, down) {
        (true, false) => (1, 2),
        (false, false) => (2, 1),
        (true, true) => (4, 3),
        (false, true) => (3, 4),
    }
}

/// The course only supplies arrivals for its own line. The other edge
/// shares neither the service nor the next stop, even on the same island.
fn arrival_board(labels: &Signs, active: bool, (main, other): (usize, usize), transfer: bool) -> Option<Mat> {
    if !transfer {
        if active || labels.both() {
            return Some(labels.led_at(active));
        }
        if let Some(led) = labels.far_led {
            return Some(led);
        }
    }
    let number = if transfer { other } else { main };
    Some(labels.geumjeong.as_ref()?[number - 1].local_led)
}

pub fn geumjeong_station(
    b: &Batch,
    st: &Platform,
    aprons: &[Apron],
    labels: &Signs,
    f: f64,
    gap: f64,
    bench: Bench,
) {
    let c = &*b.course;
    let (a, z, roof) = (st.d - 105., st.d + 105., 5.07);
    let survey = station_survey(&c.line.code, &st.stop.code);
    let wide = width(c, st);
    let pitch = st.edge + wide + st.edge;
    let reach = if st.side > 0. { 0. } else { pitch };
    let local = pitch - reach;
    let through = (gap - 2. * local) / 3.;
    let roads = [
        -reach,
        local,
        local + through,
        gap - local - through,
        gap - local,
        gap + reach,
    ];
    for index in if st.side > 0. {
        [1, 2, 3, 4]
    } else {
        [0, 2, 3, 5]
    } {
        if shared(c) || matches!(index, 2 | 3) && c.line.code != "K4" && open_roads(c, st.d).is_some() {
            continue;
        }
        transfer_road(b, st.d, &roads, index);
    }
    if shared(c) {
        // Both lines lay their own ways up to the platforms from either scene. Between
        // the platforms the ground under the four middle tracks belongs to Line 1.
        let own = [[0.; 2], [gap_at(c, st.d), 0.]];
        let pair = |at: f64| if st.side < 0. { [own[0], [gap_at(c, at), 0.]] } else { mate_roads(c, at).unwrap_or(own) };
        let centre = |at: f64| (pair(at)[0][0] + pair(at)[1][0]) / 2.;
        b.sweep_with(
            Mat::STONE,
            reach_end(c, st, -1.),
            reach_end(c, st, 1.),
            &[P(-0.5, -0.58), P(0.5, -0.58)],
            0x796c5e,
            0.5,
            2.,
            Sweep {
                shift: Some(&centre),
                stretch: Some(&|at| pair(at)[1][0] - pair(at)[0][0]),
                height: Some(&|at, _, y| y + pair(at)[0][1]),
                ..Sweep::default()
            },
        );
    } else if st.side < 0. {
        b.sweep_with(
            Mat::STONE,
            st.d - 259.,
            st.d + 259.,
            &[P(0., -0.58), P(1., -0.58)],
            0x796c5e,
            0.5,
            2.,
            Sweep {
                stretch: Some(&|at| gap_at(c, at)),
                height: Some(&|at, _, y| y - 7. * smoothstep(214., 259., (at - st.d).abs())),
                ..Sweep::default()
            },
        );
    }
    b.sweep(
        Mat::CEMENT,
        a,
        z,
        &[
            P(-reach, -1.46),
            P(-reach, -0.42),
            P(gap + reach, -0.42),
            P(gap + reach, -1.46),
        ],
        0x747475,
        2.,
        3.2,
    );
    for &Apron {
        left,
        right,
        fence: s,
    } in aprons
    {
        let start = if s < 0. { right } else { left };
        let edge = start + s * wide;
        let mid = (start + edge) / 2.;
        let active = s == st.side;
        let toward = if active { 1. } else { -1. };
        let down = toward * c.dir > 0.;
        let (main, other) = platform_pair(c.line.code == "K4", down);
        let facing = labels.geumjeong.as_ref().map(|g| g[other - 1]);
        for t in [-1., 1.] {
            let end = st.d + 105. * t;
            b.box_(
                Mat::CEMENT,
                end - t * 0.058,
                mid,
                (f - 0.54) / 2.,
                wide,
                f + 0.53,
                0.114,
                0x93938e,
            );
        }
        platform_end(b, st.d + 105. * toward, mid, f, toward, down);
        // The edge of Line 1, whichever line the train is on.
        let first = if c.line.code == "K4" { edge } else { start };
        fittings::ends_more::danger(b, st.d + 105. * toward, toward, mid + js::sign(first - mid) * 1.8, first, f);
        if down {
            // Jade tiles with octagons cut into them (#2325, #983).
            form_materials(&b.kit, Floor::Octagon);
            b.sweep(Floor::Octagon.material(), a, z, &[P(mid - 2.76, f + 0.006), P(mid + 2.76, f + 0.006)], 0x8cc8b2, Floor::Octagon.pitch(), 3.2);
        }
        transfer_doors(b, st, labels, other, edge, s, f);
        for t in [-1., 1.] {
            stair_flight(b, st.d + t * 43., mid, t, f, labels);
            for o in [-1., 1.] {
                b.box_(
                    Mat::BASE,
                    st.d + t * 52.5,
                    mid + o * 2.7,
                    roof,
                    2.4,
                    0.16,
                    21.,
                    0x54739c,
                );
            }
        }
        for (lo, hi) in [(a, st.d - 63.), (st.d - 42., st.d + 42.), (st.d + 63., z)] {
            b.sweep(Mat::BASE, lo, hi, &[P(mid - 3.87, roof), P(mid, roof + 0.61), P(mid + 3.87, roof)], 0x8a847c, 1., 3.2);
            b.sweep(
                open_concrete::roof(b),
                lo,
                hi,
                &[P(mid + 3.87, roof), P(mid + 3.87, roof + 0.14), P(mid, roof + 0.75), P(mid - 3.87, roof + 0.14), P(mid - 3.87, roof)],
                0x79766f,
                1.,
                3.2,
            );
            roof_frame(b, lo, hi, mid, roof, survey.beam.unwrap_or(0x958980));
            // The rows of tubes hang low, just inside the screen doors.
            for o in [-1., 1.] {
                let q = mid + o * 2.95;
                b.sweep(
                    Mat::STEEL,
                    lo,
                    hi,
                    &[
                        P(q - 0.12, roof - 0.55),
                        P(q - 0.12, roof - 0.66),
                        P(q + 0.12, roof - 0.66),
                        P(q + 0.12, roof - 0.55),
                    ],
                    0x837f76,
                    1.,
                    3.2,
                );
                b.sweep(
                    Mat::LAMP,
                    lo,
                    hi,
                    &[P(q - 0.07, roof - 0.68), P(q + 0.07, roof - 0.68)],
                    0xe1ecf2,
                    1.,
                    3.2,
                );
            }
        }
        let eaves = fittings::Edges { from: a, to: z, left: mid - WIDTH / 2., right: mid + WIDTH / 2., fence: 0., access: st.d, floor: f };
        fittings::cameras(b, &st.stop.code, &eaves, |_| roof - 0.1);
        // Beyond the stairs, where no bench stands. The place is an estimate.
        fittings::machine_row_along(b, &st.stop.code, st.d + 84. * c.dir, mid, c.dir, f, c.dir);
        for i in -12i32..=12 {
            if (5..=8).contains(&i.abs()) {
                continue;
            }
            let d = st.d + 8. * i as f64;
            let color = survey.beam.unwrap_or(0x958980);
            b.box_(Mat::STEEL, d, mid, roof - 0.28, 7.42, 0.107, 0.112, color);
            if down {
                b.box_(
                    Mat::PAINT,
                    d,
                    mid,
                    (roof + f) / 2.,
                    0.34,
                    roof - f,
                    0.34,
                    survey.post_color.unwrap_or(0x4397b7),
                )
            } else {
                b.pole(
                    Mat::PAINT,
                    d,
                    mid,
                    (roof + f) / 2.,
                    0.187,
                    roof - f,
                    0x7bbdd6,
                );
                b.pole(
                    Mat::PAINT,
                    d,
                    mid,
                    f + 0.83,
                    0.19,
                    1.66,
                    survey.post_color.unwrap_or(0x4397b7),
                );
            }
            b.box_(Mat::STEEL, d, mid, f + 0.122, 0.416, 0.244, 0.416, 0x737875);
            b.upright(d, mid, 0.2, f);
            for o in [-1., 1.] {
                b.rod(
                    Mat::PAINT,
                    b.coord(d, mid, roof - 1.01),
                    b.coord(d, mid + o * 1.55, roof - 0.30),
                    0.079,
                    color,
                    0.092,
                );
            }
            if i.abs() % 6 == 2 {
                communication(b, labels, d, mid, s, f);
            }
            if matches!(i.abs(), 2 | 11) {
                for spot in spots(mid - wide / 2., mid + wide / 2., 0., board_reach(st)) {
                    if let Some(led) = arrival_board(labels, active, (main, other), spot.way == s) {
                        hang_board(b, st, led, d + 1.12 * c.dir, spot.x, f, 5.405, 0.);
                    }
                }
            }
            if i.abs() % 3 == 0 {
                // The same side of the column from trains of either direction.
                let at = d + 2.58 * c.dir;
                for u in [-1., 1.] {
                    let q = mid + u * 1.54;
                    let board = labels
                        .geumjeong
                        .as_ref()
                        .map(|g| g[(if u == s { other } else { main }) - 1]);
                    b.box_(Mat::BASE, at, q, 3.87, 2.68, 0.54, 0.111, 0x152b55);
                    for k in [-1., 1.] {
                        b.box_(
                            Mat::STEEL,
                            at,
                            q + k * 0.88,
                            4.816,
                            0.034,
                            1.352,
                            0.036,
                            0x7a7a78,
                        );
                        if let Some(board) = board {
                            b.face(
                                if u * k < 0. { board.right } else { board.left },
                                at + k * 0.064,
                                q,
                                3.87,
                                2.65,
                                0.51,
                                if k > 0. { PI } else { 0. },
                                WHITE,
                                0.,
                            )
                        }
                    }
                }
            } else if i.abs() % 3 == 1 {
                let at = d + 2.98 * c.dir;
                b.box_(Mat::BASE, at, mid, 3.93, 0.119, 0.876, 2.51, 0x3d4a59);
                for o in [-1., 1.] {
                    b.box_(
                        Mat::STEEL,
                        at + o * 0.9,
                        mid,
                        4.995,
                        0.054,
                        1.41,
                        0.046,
                        0x969a9d,
                    )
                }
                b.face(
                    labels.name_for(!active),
                    at,
                    mid - s * 0.068,
                    3.93,
                    2.4,
                    0.8,
                    -s * HALF,
                    WHITE,
                    0.,
                );
                if let Some(facing) = facing {
                    b.face(
                        facing.name,
                        at,
                        mid + s * 0.068,
                        3.93,
                        2.4,
                        0.8,
                        s * HALF,
                        WHITE,
                        0.,
                    )
                }
            } else if i.abs() < 10 {
                bench(d + 3.45 * c.dir, mid, s)
            }
        }
    }
    let mids: Vec<f64> = aprons.iter().map(|p| if p.fence < 0. { p.right - WIDTH / 2. } else { p.left + WIDTH / 2. }).collect();
    for t in [-1., 1.] {
        // The stairs end inside the first wall.
        let foot = st.d + t * 58.52;
        let (out, half) = if t * c.dir < 0. { (61., 2.56) } else { (70., 12.) };
        let d = st.d + t * out;
        let [left, right] = outermost(c, [d - half, d + half], [-reach, gap + reach]);
        concourse(b, &mids, foot, d, (left + right) / 2., right - left + 6.4, t * c.dir < 0.);
    }
    supports_on(&b.course, a, z, |d, _| {
        let u = (d - st.d) * c.dir;
        if (u + 61.).abs() > 5. && (u - 70.).abs() > 13. {
            let (left, right) = (-reach - 2.38, gap + reach + 2.38);
            if js::abs(js::abs(u) - 51.) < 9.5 {
                support_beside(b, d, &roads, left, right, &mids, FLIGHT_ROOM);
            } else {
                support(b, d, &roads, left, right);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;

    #[test]
    fn geumjeong_arrivals_belong_to_one_line_on_each_island() {
        let kit = Surfaces::open();
        let mut labels = Signs::stand_in(&kit, false);
        let signs = labels.geumjeong.unwrap();
        for (four, down, main, other) in [(true, false, 1, 2), (true, true, 4, 3), (false, false, 2, 1), (false, true, 3, 4)] {
            let pair = platform_pair(four, down);
            assert_eq!(pair, (main, other));
            labels.far_led = Some(labels.stop);
            for active in [true, false] {
                let led = if active { labels.led } else { labels.stop };
                assert_eq!(arrival_board(&labels, active, pair, false), Some(led));
                assert_eq!(arrival_board(&labels, active, pair, true), Some(signs[other - 1].local_led));
                assert_ne!(signs[other - 1].local_led, led);
            }
            labels.far_led = None;
            assert_eq!(arrival_board(&labels, false, pair, false), Some(signs[main - 1].local_led));
        }
    }

    #[test]
    fn geumjeong_reverse_lane_does_not_supply_the_transfer_board() {
        let kit = Surfaces::open();
        let mut labels = Signs::stand_in(&kit, false);
        let original = labels.led;
        let mut lane = labels.clone();
        lane.led = labels.name;
        labels.far_led = Some(labels.stop);
        labels.board_lane(&lane);
        assert_eq!(arrival_board(&labels, true, (1, 2), false), Some(original));
        assert_eq!(arrival_board(&labels, false, (4, 3), false), Some(lane.led));
        assert_eq!(arrival_board(&labels, false, (4, 3), true), Some(labels.geumjeong.unwrap()[2].local_led));
    }
}
