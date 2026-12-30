//! src/scene/stations/ui-gates.ts
//!
//! Solbat Park to Hwagye on the Ui line. The fare gates stand on the level of
//! the platform for Sinseol-dong: the side wall is open for a bay and the
//! screen doors can be seen from outside the gates (photographs 32959, 20217,
//! 32961, 26643, 32963 and 32965). Which bay it is, and the depth of the room,
//! are estimates.
use crate::course::{Course, Platform};
use crate::geom::color;
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK};
use crate::scene::airport_stations::DAYLIGHT;
use crate::scene::concourse::Dress;
use crate::scene::geometry::*;
use super::metro_gates::{Body, Trim, metro_gate_at};
use crate::scene::nine_signs::SignKey;
use crate::scene::platform_finish::{CEILING, CEILING_PITCH, GLINT, PAVING, PAVING_PITCH};
use crate::scene::signs::Signs;

fn ui_level(c: &Course, st: &Platform) -> bool {
    &*c.line.code == "Kl" && matches!(&*st.stop.code, "S111" | "S112" | "S113" | "S114")
}
/// The bay seen along the ride to Sinseol-dong, before the middle.
const BAY: [f64; 2] = [-13., -3.4];
const DEEP: f64 = 9.4;
const LINE: f64 = 1.7;
/// Ends of the opening in the wall whose inner side faces `sign`.
pub fn ui_opening(c: &Course, st: &Platform, sign: f64) -> Option<[f64; 2]> {
    if !ui_level(c, st) || sign != c.dir {
        return None;
    }
    let [p, q] = BAY.map(|v| v * c.dir);
    Some([st.d + js::min(p, q), st.d + js::max(p, q)])
}

/// The platform for Bukhansan Ui has no gates of its own. A plate on its doors
/// at Hwagye points down the stairs to the trains for Sinseol-dong
/// (File:Hwagye_Platform.jpg on Wikimedia Commons), so the way leads below the
/// tracks. The stairs are not in the pictures and their place is an estimate.
/// The other three stations are taken to be alike. See `pit_at`.
pub fn ui_pit(c: &Course, st: &Platform) -> Option<[f64; 3]> {
    ui_level(c, st).then_some([-1., 12.2, -1.])
}

const RISER: f64 = 0.157;
const TREAD: f64 = 0.292;
const STEPS: f64 = 13.;
/// 계단 끝의 평평한 자리. 끝 벽이 마지막 단에 붙으면 두 단을 남기고 거리로 나간다. 가오리만 이 길이로 막힌다. 거기는
/// 계단 끝이 보이는 사진이 없다.
const LANDING: f64 = if WEB_LOOK { 0. } else { 1.4 };
/// 솔밭공원, 4.19민주묘지, 화계의 계단은 막힌 참이 아니라 위층의 트인 방에 닿는다(35452, 35454, 35457). 나가는 문은 건물
/// 1층의 유리문이다(30628, 30631, 30634). 방의 길이와 승강장 쪽으로 더 넓은 폭, 문이 계단과 마주 보는 것은 추정이다.
const UPPER: [f64; 2] = [7., 4.];
/// 유리문의 높이. 추정이다.
const DOOR: f64 = 2.2;
fn upstairs(id: &str) -> bool {
    !WEB_LOOK && matches!(id, "S111" | "S112" | "S114")
}
const LIME: u32 = 0xa3c62f;
const DARK: u32 = 0x2a2d2f;
#[allow(clippy::too_many_arguments)]
pub fn ui_gates(b: &Batch, opening: [f64; 2], wall: f64, s: f64, f: f64, y: f64, dress: &Dress, labels: &Signs, id: &str) {
    let pillar = id == "S111";
    let dir = b.course.dir;
    let [a, z] = opening;
    let mid = (a + z) / 2.;
    let top = y + 0.043;
    let (key, pitch) = (dress.finish.wall.material(), dress.finish.wall.pitch());
    // `u` runs outwards from the platform wall, `v` along the ride to Sinseol-dong.
    let x = |u: f64| wall - s * u;
    let d = |v: f64| mid + dir * v;
    let half = (z - a) / 2.;
    let rear = x(DEEP);
    let span = |p: f64, q: f64| [js::min(p, q), js::max(p, q)];
    let flat = |k: Mat, [d0, d1]: [f64; 2], [u0, u1]: [f64; 2], h: f64, color: u32, tile: f64, lum: f64| {
        let [p, q] = span(d0, d1);
        let [l, r] = span(x(u0), x(u1));
        b.sweep(k, p, q, &[P3(l, h, lum), P3(r, h, lum)], color, tile, 3.2);
    };
    let sheet = |k: Mat, [d0, x0]: [f64; 2], [d1, x1]: [f64; 2], low: f64, high: f64, color: u32, tile: f64| {
        b.quad(k, b.coord(d0, x0, low), b.coord(d0, x0, high), b.coord(d1, x1, high), b.coord(d1, x1, low), color, tile)
    };
    flat(PAVING, [a, z], [0., DEEP], f, dress.floor, PAVING_PITCH, 1.);
    flat(CEILING, [a, z], [0., DEEP], top, dress.ceiling, CEILING_PITCH, dress.finish.ceiling);
    let skirt = |from: [f64; 2], to: [f64; 2]| sheet(key, from, to, f, top, dress.wall, pitch);
    // The way up to the street leaves through the end wall, outside the gates.
    let wide = 2.4;
    let near = DEEP - 0.25 - wide;
    let far = DEEP - 0.25;
    let mouth = d(half);
    skirt([d(-half), wall], [d(-half), rear]);
    skirt([d(-half), rear], [d(half), rear]);
    skirt([mouth, wall], [mouth, x(near)]);
    skirt([mouth, x(far)], [mouth, rear]);
    for [at, u0, u1] in [[d(-half + 0.012), 0., DEEP], [d(half - 0.012), 0., near]] {
        sheet(Mat::BASE, [at, x(u0)], [at, x(u1)], f, f + 0.12, DARK, 1.);
    }
    sheet(Mat::BASE, [d(-half), rear + s * 0.012], [d(half), rear + s * 0.012], f, f + 0.12, DARK, 1.);
    let stair = x((near + far) / 2.);
    let end = d(half + STEPS * TREAD);
    let rise = STEPS * RISER;
    for j in js::range(0., STEPS) {
        let h = (j + 1.) * RISER;
        let t = js::min(h, 0.34);
        b.box_(Mat::BASE, d(half + (j + 0.5) * TREAD), stair, f + h - t / 2., wide, t, TREAD + 0.002, 0x9f9e9b);
        b.box_(Mat::BASE, d(half + (j + 0.05) * TREAD), stair, f + h - 0.012, wide + 0.004, 0.03, 0.05, 0xb7b6b2);
    }
    for u in [near, far] {
        b.quad(
            key,
            b.coord(mouth, x(u), f),
            b.coord(mouth, x(u), top),
            b.coord(end, x(u), top + rise),
            b.coord(end, x(u), f + rise),
            dress.wall,
            pitch,
        );
        b.rod(
            Mat::STEEL,
            b.coord(mouth, x(u + (if u == near { 0.09 } else { -0.09 })), f + 0.9),
            b.coord(end, x(u + (if u == near { 0.09 } else { -0.09 })), f + rise + 0.9),
            0.022,
            0xd3d6d7,
            0.,
        );
    }
    b.quad(
        Mat::BASE,
        b.coord(mouth, x(near), top),
        b.coord(mouth, x(far), top),
        b.coord(end, x(far), top + rise),
        b.coord(end, x(near), top + rise),
        0xd5d6d5,
        1.,
    );
    let back = d(half + STEPS * TREAD + LANDING);
    if upstairs(id) {
        upper_room(b, half + STEPS * TREAD, [near, far], [f + rise, top + rise], &d, &x, dress, labels);
    } else if LANDING > 0. {
        flat(PAVING, [end, back], [near, far], f + rise, dress.floor, PAVING_PITCH, 1.);
        flat(Mat::BASE, [end, back], [near, far], top + rise, 0xd5d6d5, 1., 1.);
        for u in [near, far] {
            sheet(key, [end, x(u)], [back, x(u)], f + rise, top + rise, dress.wall, pitch);
        }
    }
    // 계단 위의 벽도 옆벽과 같은 흰 판이다(35452, 35454, 35457).
    let (end_key, end_color, end_pitch) = if LANDING > 0. { (key, dress.wall, pitch) } else { (Mat::BASE, 0x9ea3a5, 1.) };
    if !upstairs(id) {
        sheet(end_key, [back, x(near)], [back, x(far)], f + rise, top + rise, end_color, end_pitch);
    }
    let tile = |k: Mat, along: [f64; 2], across: [f64; 2]| flat(k, along, across, f + 0.014, 0xf4e2b4, 0.3, 1.);
    tile(Mat::BUMPS, [d(half - 0.75), d(half - 0.15)], [near, far]);
    // Six housings leave five ways, the last one wide. They stand across the
    // room, with lime ends under dark rounded tops.
    // At Solbat Park a square pillar behind glass parts the line, four housings
    // on one side and three on the other (26642, 32959).
    let lane = 0.92;
    let mut posts = vec![-3.94, -3.02, -2.1, -1.18, 1.18, 2.1, 3.4];
    if !pillar {
        posts = js::range(0., 5.).map(|i| -half + 1.5 + i * lane).collect();
        posts.push(posts[4] + 1.3);
    }
    let last = posts.len() - 1;
    for (i, &v) in posts.iter().enumerate() {
        let at = d(v);
        let open = |o: f64| i == last || if i % 3 == 0 { o < 0. } else { o > 0. };
        metro_gate_at(b, &|u, o, h| b.coord(at + o, x(LINE + u), f + h), Body::Trim(Trim::Lime), i + 1 >= last, open);
        b.face(Mat::SHADOW, at, x(LINE), f + 0.012, 1.7, 0.7, 0., WHITE, -HALF);
    }
    // Tubes and glass close the rest of the line.
    let fence = |p: f64, q: f64| {
        let n = js::max(1., js::round((q - p) / 1.35));
        let l = (q - p) / n;
        for i in js::range(0., n) {
            let m = d(p + (i + 0.5) * l);
            let w = l - 0.09;
            for o in [-1., 1.] {
                b.pole(Mat::STEEL, m + o * w / 2., x(LINE), f + 0.54, 0.024, 1.08, 0xc3c8c9);
            }
            for [h, t] in [[1.08, 0.045], [0.2, 0.035]] {
                b.box_(Mat::STEEL, m, x(LINE), f + h, t, t, w, 0xc3c8c9);
            }
            b.box_(Mat::GLASS, m, x(LINE), f + 0.62, 0.014, 0.7, w - 0.14, 0xa9d3cd);
        }
    };
    fence(-half + 0.08, posts[0] - 0.16);
    fence(posts[last] + 0.16, half - 0.08);
    if pillar {
        // White sheets on all four sides, the glass stands in front of its foot.
        let w = 0.88;
        let x = x(LINE);
        for o in [-1., 1.] {
            skirt([d(-w / 2.), x + o * w / 2.], [d(w / 2.), x + o * w / 2.]);
            skirt([d(o * w / 2.), x - w / 2.], [d(o * w / 2.), x + w / 2.]);
            for q in [-1., 1.] {
                b.pole(Mat::STEEL, d(q * 0.98), x + o * 0.56, f + 0.54, 0.024, 1.08, 0xc3c8c9);
            }
            b.box_(Mat::STEEL, d(0.), x + o * 0.56, f + 1.08, 0.045, 0.045, 1.96, 0xc3c8c9);
            b.box_(Mat::STEEL, d(o * 0.98), x, f + 1.08, 1.12, 0.045, 0.045, 0xc3c8c9);
            b.box_(Mat::STEEL, d(0.), x + o * 0.56, f + 0.2, 0.035, 0.035, 1.96, 0xc3c8c9);
            b.box_(Mat::GLASS, d(0.), x + o * 0.56, f + 0.62, 0.014, 0.7, 1.82, 0xa9d3cd);
        }
        b.box_(Mat::BASE, d(0.), x, f + 0.06, w + 0.02, 0.12, w + 0.02, DARK);
    }
    // The guide leads from the doors through the wide way to the stairs.
    let way = d((posts[last - 1] + posts[last]) / 2.);
    let turn = (near + far) / 2.;
    tile(Mat::RIBS, [way - 0.15, way + 0.15], [-1.2, LINE - 0.75]);
    tile(Mat::RIBS, [way - 0.15, way + 0.15], [LINE + 0.75, turn + 0.15]);
    tile(Mat::RIBS, [way, d(half - 0.75)], [turn - 0.15, turn + 0.15]);
    // Black signs over both sides of the gates.
    let board = |u: f64, o: f64, label: SignKey| {
        let at = d(if pillar { 2.3 } else { (posts[0] + posts[last]) / 2. });
        let h = f + 2.52;
        b.box_(Mat::RUBBER, at, x(u), h, 0.1, 0.42, 2.5, 0x24282b);
        b.face(label, at, x(u) + o * s * 0.056, h, 2.4, 0.38, o * s * HALF, WHITE, 0.);
        for q in [-0.9, 0.9] {
            b.box_(Mat::STEEL, at + q, x(u), (h + 0.2 + top) / 2., 0.03, top - h - 0.2, 0.03, 0x7f888b);
        }
    };
    board(LINE - 0.5, 1., labels.exit);
    board(LINE + 0.9, -1., labels.platform);
    // Square panels in rows and a line of round lamps over the gates.
    for u in [4.2, 7.2] {
        for v in [-3., 0., 3.] {
            b.box_(Mat::STEEL, d(v), x(u), top - 0.02, 0.66, 0.045, 0.66, 0xc6c9c8);
            b.box_(Mat::LAMP, d(v), x(u), top - 0.046, 0.56, 0.02, 0.56, 0xe8f0ff);
            b.face(GLINT, d(v), x(u), f + 0.02, 1.6, 1.6, 0., 0xe8f0ff, -HALF);
        }
    }
    for v in [-3.6, -1.2, 1.2, 3.6] {
        b.pole(Mat::LAMP, d(v), x(LINE + 0.1), top - 0.012, 0.1, 0.02, 0xe8f0ff);
    }
    // Two ticket machines with lime panels by the end wall, a map beside them.
    for u in [4.1, 5.1] {
        let at = d(-half + 0.4);
        b.box_(Mat::BASE, at, x(u), f + 0.98, 0.9, 1.96, 0.76, 0x44494c);
        b.box_(Mat::PAINT, at + dir * 0.385, x(u), f + 1.12, 0.72, 0.42, 0.012, LIME);
        b.box_(Mat::LIGHT, at + dir * 0.39, x(u), f + 1.5, 0.46, 0.26, 0.014, 0x5d8ea8);
        b.box_(Mat::RUBBER, at + dir * 0.386, x(u), f + 0.62, 0.5, 0.34, 0.014, DARK);
    }
    b.face(labels.map, d(0.), rear + s * 0.03, f + 1.55, 3.6, 0.9, s * HALF, WHITE, 0.);
}
/// 계단 위의 방. `head`는 마지막 단의 `v`이고, `near`와 `far`는 계단 양옆의 `u`다. 계단과 마주 보는 벽에 거리로 나가는
/// 유리문이 있고, 점자블록이 계단에서 그리로 곧게 간다. 문에 닿으면 거리로 나간다(`Passages::up`).
#[allow(clippy::too_many_arguments)]
fn upper_room(b: &Batch, head: f64, [near, far]: [f64; 2], [low, high]: [f64; 2], d: &dyn Fn(f64) -> f64, x: &dyn Fn(f64) -> f64, dress: &Dress, labels: &Signs) {
    const FRAME: u32 = 0x4c5054;
    let dir = b.course.dir;
    let (key, pitch) = (dress.finish.wall.material(), dress.finish.wall.pitch());
    let [long, more] = UPPER;
    let (side, last) = (near - more, head + long);
    let span = |p: f64, q: f64| [js::min(p, q), js::max(p, q)];
    let flat = |k: Mat, [v0, v1]: [f64; 2], [u0, u1]: [f64; 2], h: f64, color: u32, tile: f64, lum: f64| {
        let [p, q] = span(d(v0), d(v1));
        let [l, r] = span(x(u0), x(u1));
        b.sweep(k, p, q, &[P3(l, h, lum), P3(r, h, lum)], color, tile, 3.2);
    };
    let sheet = |k: Mat, [v0, u0]: [f64; 2], [v1, u1]: [f64; 2], [from, to]: [f64; 2], color: u32, tile: f64| {
        let ([d0, x0], [d1, x1]) = ([d(v0), x(u0)], [d(v1), x(u1)]);
        b.quad(k, b.coord(d0, x0, from), b.coord(d0, x0, to), b.coord(d1, x1, to), b.coord(d1, x1, from), color, tile);
    };
    flat(PAVING, [head, last], [side, far], low, dress.floor, PAVING_PITCH, 1.);
    flat(CEILING, [head, last], [side, far], high, dress.ceiling, CEILING_PITCH, dress.finish.ceiling);
    // 계단 옆의 벽, 양 옆벽, 문 옆의 벽. 저마다 짙은 걸레받이가 방 쪽에 붙는다.
    for (from, to, [v, u]) in [
        ([head, side], [head, near], [0.012, 0.]),
        ([head, side], [last, side], [0., 0.012]),
        ([head, far], [last, far], [0., -0.012]),
        ([last, side], [last, near], [-0.012, 0.]),
    ] {
        sheet(key, from, to, [low, high], dress.wall, pitch);
        sheet(Mat::BASE, [from[0] + v, from[1] + u], [to[0] + v, to[1] + u], [low, low + 0.12], DARK, 1.);
    }
    // 유리문 두 짝과 그 위의 벽. 유리 너머는 바깥의 빛이다. 비스듬히 보아도 가장자리가 비지 않게 문보다 넓다.
    sheet(key, [last, near], [last, far], [low + DOOR, high], dress.wall, pitch);
    if !b.kit.has(DAYLIGHT) {
        b.kit.set("arex-skylight", Material { color: color(0xc5e7ff), ..Material::basic() });
    }
    sheet(DAYLIGHT, [last + 0.12, near - 0.3], [last + 0.12, far + 0.3], [low - 0.1, low + DOOR + 0.2], 0xffffff, 1.);
    let (middle, wide) = ((near + far) / 2., far - near);
    b.box_(Mat::GLASS, d(last), x(middle), low + DOOR / 2., wide, DOOR, 0.014, 0xa9d3cd);
    for u in [near + 0.04, middle, far - 0.04] {
        b.box_(Mat::PAINT, d(last), x(u), low + DOOR / 2., 0.08, DOOR, 0.1, FRAME);
    }
    for h in [0.05, DOOR - 0.05] {
        b.box_(Mat::PAINT, d(last), x(middle), low + h, wide, 0.1, 0.1, FRAME);
    }
    for o in [-0.14, 0.14] {
        b.box_(Mat::STEEL, d(last - 0.08), x(middle + o), low + 1.05, 0.03, 0.5, 0.03, 0xc3c8c9);
    }
    // 아래층의 판과 같은 것을 문 위에 붙인다.
    b.box_(Mat::RUBBER, d(last - 0.05), x(middle), low + DOOR + 0.28, 2.3, 0.42, 0.1, 0x24282b);
    b.face(labels.exit, d(last - 0.106), x(middle), low + DOOR + 0.28, 2.2, 0.38, if dir > 0. { 0. } else { PI }, WHITE, 0.);
    for (k, along, across) in [
        (Mat::BUMPS, [head + 0.15, head + 0.75], [near, far]),
        (Mat::RIBS, [head + 0.75, last - 0.75], [middle - 0.15, middle + 0.15]),
        (Mat::BUMPS, [last - 0.75, last - 0.15], [near, far]),
    ] {
        flat(k, along, across, low + 0.014, 0xf4e2b4, 0.3, 1.);
    }
    // 네모난 등(35454). 줄의 수와 자리는 추정이다.
    for u in [middle, side + 1.8] {
        for v in [head + 1.8, head + long - 1.8] {
            b.box_(Mat::STEEL, d(v), x(u), high - 0.02, 0.66, 0.045, 0.66, 0xc6c9c8);
            b.box_(Mat::LAMP, d(v), x(u), high - 0.046, 0.56, 0.02, 0.56, 0xe8f0ff);
            b.face(GLINT, d(v), x(u), low + 0.02, 1.6, 1.6, 0., 0xe8f0ff, -HALF);
        }
    }
}
