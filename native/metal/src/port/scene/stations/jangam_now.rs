//! 2026년 10월 31일부터의 장암. 새 승강장과 육교, 1번 출구는 `jangam_model`이 짓고, 여기서는 그것을 선로에
//! 잇는다. 옛 승강장은 지붕과 안전문까지 비어 있는 채로, 그 앞의 선로는 레일을 걷고 침목만 남아 있다
//! (44959~44961, 44969~44972). 분홍 대합실과 초록 육교도 남았다(44952, 44979~44982).
use super::jangam_hall::{JANGAM_HALL_SPAN, JANGAM_MOVED, jangam_hall};
use super::jangam_model::{Placement, Sign, SignFace};
use super::jangam_yard::jangam_yard;
use super::lot::{Lot, WALK, door_board};
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::course::Platform;
use crate::geom::{Vector3, v3};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::catenary::{lone_mast, support, supports_on};
use crate::scene::concourse::arrow;
use crate::scene::dobong::workshops;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use crate::scene::open_station::Apron;
use crate::scene::seoul_facades::tree;
use crate::scene::signs::Signs;
use std::sync::Arc;

/// 뒤 울타리가 육교의 계단 앞에서 트이는 자리. 정차점에서 도봉산 쪽으로 잰다. 추정(44959).
pub const OPENING: [f64; 2] = [-79.5, -56.5];
/// 육교의 가운데. 승강장에서 나가는 길도 여기다.
pub const CROSSING: f64 = (OPENING[0] + OPENING[1]) / 2. + 3.5;
const STEEL: u32 = 0xaeb4b5;

pub fn jangam_now(b: &Batch, st: &Platform, apron: &Apron, labels: &Signs, f: f64) {
    let c = &*b.course;
    let s = c.dir;
    let w = js::sign(apron.left + apron.right);
    let back = if w > 0. { apron.right } else { apron.left };
    let (a, z) = (st.d - st.half, st.d + st.half);
    let ground = c.surface_level(st.d) - c.frame(st.d).y;
    workshops(b, c.surface_level(st.d));
    let (start, end) = if w > 0. { (-2.55, back + 0.27) } else { (back - 0.27, 2.55) };
    b.sweep(Mat::CEMENT, a, z, &[P(start, ground - 0.17), P(start, -0.42), P(end, -0.42), P(end, ground - 0.17)], 0x94958e, 2., 3.2);
    // The wall across the end by the buffers has a door and two panes (6833). The other end has rails.
    let mid = (apron.left + apron.right) / 2.;
    let far = st.d + st.half * s;
    for y in [0.24, 0.7, 1.2] {
        b.box_(Mat::STEEL, far, mid, f + y, apron.right - apron.left, 0.055, 0.055, STEEL);
    }
    for j in js::range_to(-2., 2.) {
        b.pole(Mat::STEEL, far, mid + j * (apron.right - apron.left) * 0.24, f + 0.61, 0.043, 1.22, STEEL);
    }
    let axis = b.frame(st.d);
    let along = |p: Vector3| ((p.x - axis.x) * axis.dx + (p.z - axis.z) * axis.dz) * s;
    let plan = Placement { end_walls: [true, false], ..Placement::new(OPENING) };
    // The floor of the hall and its walk is flush with the paving before the entrance.
    let door = b.coord(st.d - 30. * s, s * 48.6, 0.);
    let paved = Lot::new(b).map_or(ground, |lot| lot.level([door.x, door.z]) + WALK + 0.01 - axis.y);
    plan.draw_with(b, st, w * st.edge, back, f, paved, |b, face| letter(b, st, labels, &face, along(face.plane.center)));
    jangam_hall(b, st, st.edge + 3.2, f, ground, true);
    old_platform(b, axis.y, f, ground);
    if b.kit.has(mat("Seoul foliage")) {
        let rng = random(709.);
        let [along, aside] = JANGAM_MOVED;
        // The red bridge now stands where the last of the trees were.
        for (l, r) in [(-66., JANGAM_HALL_SPAN[0] - 4.), (JANGAM_HALL_SPAN[1] + 4., 70.)] {
            let mut t = l;
            while t <= r {
                let p = b.coord(st.d + (t + along) * s, s * (aside + st.edge + 6.2 + rng.next() * 0.7), ground);
                tree(b, p.x, p.y, p.z, 8.2 + rng.next() * 2.2, &rng, 4.4, false);
                t += 6.2 + rng.next() * 2.6;
            }
        }
    }
    jangam_yard(b, st);
    // 승강장 맞은편의 외기둥(44960). 승강장 쪽에는 기둥이 없다.
    supports_on(c, a, z, |d, _| if WEB_LOOK { support(b, d, &[0.], start, end) } else { lone_mast(b, d, 0., if w > 0. { start } else { end }) });
}

/// 옛 선로(OSM 201236013과 321131946). 넷째 점이 옛 정차점이고 뒤로 갈수록 도봉산에 가깝다.
const OLD: [[f64; 2]; 9] = [
    [6763.4, -15046.8],
    [6737.2, -15013.9],
    [6699.8, -14969.6],
    [6636.6, -14892.6],
    [6578.5, -14823.2],
    [6569.3, -14811.3],
    [6566.7, -14807.6],
    [6556.1, -14792.0],
    [6538.5, -14766.0],
];
fn old_point(u: f64) -> [f64; 2] {
    let far = |i: usize| (OLD[i + 1][0] - OLD[i][0]).hypot(OLD[i + 1][1] - OLD[i][1]);
    let mut left = u + far(0) + far(1) + far(2);
    let mut i = 0;
    while i < OLD.len() - 2 && left > far(i) {
        left -= far(i);
        i += 1;
    }
    let k = left / far(i);
    [0, 1].map(|n| OLD[i][n] + (OLD[i + 1][n] - OLD[i][n]) * k)
}
/// The road of the map turns at its points. A mean over 24 m gives it back its curve.
fn old_axis(u: f64) -> [f64; 2] {
    let points = (-6..=6).map(|k| old_point(u + 2. * f64::from(k)));
    points.fold([0.; 2], |sum, p| [sum[0] + p[0] / 13., sum[1] + p[1] / 13.])
}
/// `x` runs from the old road to the platform, away from the depot.
fn old_place(u: f64, x: f64, y: f64) -> Vector3 {
    let ([px, pz], [ax, az], [bx, bz]) = (old_axis(u), old_axis(u - 1.), old_axis(u + 1.));
    let (dx, dz) = (bx - ax, bz - az);
    let n = dx.hypot(dz);
    v3(px + x * dz / n, y, pz - x * dx / n)
}
/// 옛 승강장과 그 앞의 침목 자리를 `room`까지 차지하는가. 지도에서 선로가 빠져 나무가 설 수 있던 자리다.
pub fn on_old_road(x: f64, z: f64, room: f64) -> bool {
    if (x - 6636.6).hypot(z + 14892.6) > 130. {
        return false;
    }
    (-86..=92).step_by(2).any(|u| {
        let u = f64::from(u);
        let (p, q) = (old_place(u, 0., 0.), old_place(u, 1., 0.));
        let (sx, sz) = (q.x - p.x, q.z - p.z);
        let (dx, dz) = (x - p.x, z - p.z);
        let across = dx * sx + dz * sz;
        (dz * sx - dx * sz).abs() <= 1. + room && across > -1.6 - room && across < 5.2 + room
    })
}
/// The platform left behind, with its shed and its closed gates. Sizes are those the model of the
/// old station had, the height of the gates and their colours follow 44970.
fn old_platform(b: &Batch, rail: f64, f: f64, ground: f64) {
    const HALF: f64 = 83.;
    const EDGE: f64 = 1.6;
    const BACK: f64 = EDGE + 3.2;
    let at = |u: f64, x: f64, y: f64| old_place(u, x, rail + y);
    let part = |key: Mat, [u, v]: [f64; 2], [l, r]: [f64; 2], [low, high]: [f64; 2], color: u32| {
        let (p, q) = (at(u, (l + r) / 2., (low + high) / 2.), at(v, (l + r) / 2., (low + high) / 2.));
        let (dx, dz) = (q.x - p.x, q.z - p.z);
        b.block(key, (p.x + q.x) / 2., p.y, (p.z + q.z) / 2., r - l, high - low, dx.hypot(dz) + 0.01, color, dx.atan2(dz));
    };
    let post = |u: f64, x: f64, size: f64, y: [f64; 2], color: u32| part(Mat::BASE, [u - size / 2., u + size / 2.], [x - size / 2., x + size / 2.], y, color);
    const PIECES: usize = 32;
    let pitch = 2. * HALF / PIECES as f64;
    for i in 0..PIECES {
        let run = [i, i + 1].map(|k| -HALF + pitch * k as f64);
        part(Mat::CEMENT, run, [EDGE + 0.25, BACK + 0.4], [ground - 0.4, f - 0.2], 0x8f8c84);
        part(Mat::CEMENT, run, [EDGE, BACK + 0.4], [f - 0.2, f], 0xb4b0a6);
        // Gates: a pale rusty beam over green panes in white frames.
        part(Mat::BASE, run, [EDGE + 0.1, EDGE + 0.34], [f, f + 0.12], 0xd6d3ca);
        part(Mat::BASE, run, [EDGE + 0.06, EDGE + 0.42], [f + 2.12, f + 2.66], 0xd3cbbd);
        let x = EDGE + 0.22;
        b.quad(Mat::GLASS, at(run[0], x, f + 0.12), at(run[1], x, f + 0.12), at(run[1], x, f + 2.12), at(run[0], x, f + 2.12), 0x4f9a89, 1.);
        for k in [0., 0.5] {
            post(run[0] + pitch * k, x, 0.15, [f, f + 2.2], 0xe2e0d8);
        }
        part(Mat::BASE, [run[0] + pitch * 0.12, run[0] + pitch * 0.38], [x - 0.03, x + 0.03], [f + 1.16, f + 1.24], 0xd9c23c);
        // The shed over it, whose front stands on the beam.
        let (front, rear) = (EDGE - 0.54, BACK + 0.48);
        for (y, color, over) in [(0.05, 0x8d877d, true), (0., 0xc3c0b4, false)] {
            let [p, q] = run.map(|u| at(u, front, 4.89 + y));
            let [k, l] = run.map(|u| at(u, rear, 4.64 + y));
            if over { b.quad(Mat::BASE, p, q, l, k, color, 1.) } else { b.quad(Mat::BASE, p, k, l, q, color, 1.) }
        }
        for (x, y) in [(front, 4.73), (rear, 4.5)] {
            part(Mat::PAINT, run, [x, x + 0.06], [y, y + 0.3], 0xa9a69c);
        }
        if i % 2 == 0 {
            post(run[0], x, 0.12, [f + 2.6, 4.85], 0xdedcd3);
            post(run[0], BACK - 0.21, 0.165, [f, 4.66], 0xdedcd3);
            b.rod(Mat::BASE, at(run[0], front, 4.78), at(run[0], rear, 4.55), 0.07, 0xb9b6ac, 0.1);
        }
        // Hand rails behind it, but for the way into the pink hall.
        let middle = (run[0] + run[1]) / 2.;
        if !(JANGAM_HALL_SPAN[0]..JANGAM_HALL_SPAN[1]).contains(&middle) {
            for y in [0.24, 0.7, 1.2] {
                part(Mat::STEEL, run, [BACK - 0.03, BACK + 0.03], [f + y - 0.025, f + y + 0.025], STEEL);
            }
            for k in [0., 1. / 3., 2. / 3.] {
                post(run[0] + pitch * k, BACK, 0.05, [f, f + 1.2], STEEL);
            }
        }
        // Bed of the lifted road.
        part(Mat::GRIME, run, [-1.75, EDGE + 0.25], [js::min(ground, -0.6) - 0.2, -0.3], 0x77695a);
    }
    // Sleepers, as far as the roads of today leave them room.
    for i in 0..290 {
        let u = -84. + 0.6 * f64::from(i);
        part(Mat::CEMENT, [u - 0.12, u + 0.12], [-1.25, 1.25], [-0.32, -0.2], 0x6a5c4e);
    }
}

const DARK: &str = "#303036";
const YELLOW: &str = "#e2a42e";
const PALE: &str = "#f3f2ee";
/// What the boards of the model say. `t` is how far the board hangs towards Dobongsan from the stop.
fn letter(b: &Batch, st: &Platform, labels: &Signs, face: &SignFace, t: f64) {
    let plane = &face.plane;
    let axis = b.frame(st.d);
    let away = (face.normal.x * axis.dx + face.normal.z * axis.dz) * b.course.dir;
    let text = |p: &Pen, t: &str, x: f64, y: f64, size: f64, width: f64, color: &str| {
        p.set_fill_style(css(color));
        p.set_font(Font::new(station_font(false, t), 700, size));
        p.fill_text(t, x, y, Some(width));
    };
    let badge = |p: &Pen, x: f64, y: f64, r: f64| {
        p.set_fill_style(css("#747f28"));
        p.begin_path();
        p.arc(x, y, r, 0., PI * 2.);
        p.fill();
        text(p, "7", x, y + r * 0.08, r * 1.5, r * 1.5, PALE);
    };
    let paint = |name: &str, w: f64, h: f64, ground: &str, draw: &dyn Fn(&Pen)| {
        let name = format!("Jangam {name}");
        let key = mat(&name);
        if !b.kit.has(key) {
            let map = canvas_map(w, h, |p, w, h| {
                p.set_fill_style(css(ground));
                p.fill_rect(0., 0., w, h);
                p.set_text_align(Align::Center);
                p.set_text_baseline(Baseline::Middle);
                draw(p);
            });
            b.kit.sign(&name, &Arc::new(map), 0.92);
        }
        b.own_sign(key);
        key
    };
    let key = match face.kind {
        Sign::Station => labels.name_for(false),
        Sign::Entrance => door_board(b, &st.stop.name, &st.stop.en, "1", "#747f28"),
        // The post in the forecourt (41920) is taller than the boards on the fence (6829).
        Sign::ExitNumber if plane.height > 2. * plane.width => paint("post", 128., 560., "#393737", &|p| {
            text(p, "1", 64., 90., 92., 80., YELLOW);
            text(p, "장", 64., 230., 70., 80., PALE);
            text(p, "암", 64., 312., 70., 80., PALE);
            badge(p, 64., 470., 38.);
        }),
        Sign::ExitNumber => {
            // The bridge is on the right of whoever faces the fence south of it.
            let right = t > CROSSING;
            paint(if right { "exit right" } else { "exit left" }, 330., 510., DARK, &|p| {
                text(p, "1", 165., 150., 190., 200., YELLOW);
                arrow(p, 165., 370., 84., if right { PI / 2. } else { -PI / 2. }, PALE);
            })
        }
        Sign::Exit if plane.width < 2. * plane.height => paint("way out", 690., 510., YELLOW, &|p| {
            text(p, "나가는 곳", 345., 205., 118., 600., DARK);
            text(p, "Way out", 345., 330., 62., 500., DARK);
        }),
        Sign::Exit => {
            // Only who walks towards the bridge is told to go on.
            let on = (t - CROSSING) * away > 0.;
            paint(if on { "way out ahead" } else { "way out back" }, 1280., 146., YELLOW, &|p| {
                text(p, "나가는 곳", 400., 76., 84., 360., DARK);
                text(p, "Way out", 720., 80., 46., 220., DARK);
                text(p, "1", 960., 78., 100., 80., DARK);
                if on {
                    arrow(p, 1130., 73., 48., 0., DARK);
                }
            })
        }
        Sign::Direction => paint("tracks", 1280., 146., DARK, &|p| {
            badge(p, 110., 73., 48.);
            text(p, "석남 · 도봉산", 480., 74., 82., 560., PALE);
            text(p, "Seongnam · Dobongsan", 990., 78., 44., 440., PALE);
        }),
        Sign::Boarding => paint("boarding", 1470., 128., DARK, &|p| {
            text(p, "타는 곳", 190., 66., 78., 280., PALE);
            text(p, "Tracks", 450., 69., 48., 180., PALE);
            text(p, "석남 · 도봉산", 900., 66., 66., 440., PALE);
            badge(p, 1210., 64., 42.);
            arrow(p, 1360., 64., 42., 0., PALE);
        }),
        // No times: the board is not part of the running displays.
        Sign::Monitor => paint("monitor", 640., 440., "#111722", &|p| {
            p.set_fill_style(css("#2f8a4c"));
            p.fill_rect(20., 24., 600., 74.);
            text(p, "장암  Jangam", 320., 62., 46., 560., PALE);
            text(p, "석남행  Seongnam", 320., 230., 60., 580., PALE);
        }),
        Sign::Directory => paint("directory", 1280., 74., "#292e50", &|p| {
            text(p, "종합안내도   Information", 640., 39., 44., 1100., PALE);
        }),
        // Neither the maps nor the plate on the red pillar can be read in the pictures.
        Sign::Map(_) | Sign::Emergency => return,
    };
    let p = plane.center;
    b.solid(&UNITS.plane, key, p.x, p.y, p.z, plane.width, plane.height, 1., 0xffffff, plane.yaw);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::seoul::network::Database;

    /// 나무는 옛 침목과 승강장 위에 서지 않고, 그 너머에는 설 수 있다.
    #[test]
    fn nothing_grows_on_the_old_road() {
        for u in [-80.0_f64, -31.0, 0.0, 45.0, 84.0] {
            for x in [-1.2_f64, 0.0, 1.2, 4.0] {
                let p = old_place(u, x, 0.0);
                assert!(on_old_road(p.x, p.z, 0.0), "{u} {x}");
            }
            for x in [-4.0_f64, 8.0] {
                let p = old_place(u, x, 0.0);
                assert!(!on_old_road(p.x, p.z, 0.0), "{u} {x}");
            }
        }
    }
    /// 옛 승강장과 침목이 새 선로를 달리는 열차에서 떨어져 있고, 옛 정차점은 자료의 자리에 있다.
    #[test]
    fn the_old_platform_keeps_clear_of_the_new_road() {
        let p = old_place(0., 0., 0.);
        assert!((p.x - 6636.6).hypot(p.z + 14892.6) < 0.3, "{p:?}");
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in db.trunk("K7") {
            let st = c.stations.iter().find(|s| s.stop.code == "709").unwrap();
            let b = Batch::new(&c, &Surfaces::open(), "Jangam");
            let road: Vec<_> = (-140..=140).map(|i| b.frame(st.d + f64::from(i))).collect();
            let gap = |p: Vector3| road.iter().map(|q| (p.x - q.x).hypot(p.z - q.z)).fold(f64::INFINITY, f64::min);
            let platform = (-83..=83).map(|u| gap(old_place(f64::from(u), 1.6, 0.))).fold(f64::INFINITY, f64::min);
            let sleepers = (-84..=90).map(|u| gap(old_place(f64::from(u), -1.25, 0.))).fold(f64::INFINITY, f64::min);
            println!("{} 옛 승강장까지 {platform:.1} m, 침목 끝까지 {sleepers:.1} m", c.dir);
            assert!(platform > 4.5 && sleepers > 2.6, "{platform} {sleepers}");
        }
    }
}
