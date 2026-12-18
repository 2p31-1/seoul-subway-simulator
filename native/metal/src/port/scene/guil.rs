//! src/scene/guil.ts
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::smoothstep;
use crate::scene::geometry::{random, Batch, HALF, P, PI, WHITE};
use crate::scene::materials::canvas_map;
use crate::scene::open_station::station_doors;
use crate::scene::signs::Signs;
use crate::scene::way::{gap_at, siding_at};
use crate::three::{v3, BoxGeometry, BufferGeometry, Float32BufferAttribute, Matrix4, Vector3};
use std::cell::{Cell, RefCell};

// OSM ways 311725617, 311725621, 311725620, 311725670, south to north.
// Indices 0..3 correspond to platforms 4..1, independently of direction.
// The Incheon local crosses over the express pair on the Guro approach.
const CENTRES: [f64; 4] = [0., 5.1, 15.6, 20.4];
const APPROACH: [f64; 4] = [0., -7.5, -2.5, 9.4];
fn index(c: &Course, st: &Platform) -> f64 {
    if st.side == 1. {
        if c.dir == 1. {
            1.
        } else {
            2.
        }
    } else {
        if c.dir == 1. {
            0.
        } else {
            3.
        }
    }
}
#[derive(Clone, Copy)]
pub struct Guil<'a> {
    pub a: f64,
    pub b: f64,
    pub st: &'a Platform,
    pub entry: f64,
    pub active: f64,
}
pub fn guil_limits(c: &Course) -> Option<Guil<'_>> {
    if &*c.line.code != "K1" {
        return None;
    }
    let st = c.stations.iter().find(|p| &*p.stop.code == "142")?;
    let guro = c.stations.iter().find(|p| &*p.stop.code == "141")?;
    let entry = guro.d + c.dir * 1100.;
    let exit = st.d + c.dir * 855.;
    Some(Guil { a: js::min(entry, exit), b: js::max(entry, exit), st, entry, active: index(c, st) })
}

/// Lateral offset and height of a road.
#[derive(Clone, Copy, Debug)]
pub struct Offset {
    pub x: f64,
    pub y: f64,
}
pub fn guil_axis(c: &Course, g: &Guil, d: f64, i: f64) -> Offset {
    let t = (d - g.st.d) * c.dir;
    let fade = smoothstep(105., js::abs(g.st.d - g.entry), -t);
    let level = 8.8 * (1. - smoothstep(500., 855., t));
    let centre = |j: f64| CENTRES[j as usize] + fade * (APPROACH[j as usize] - CENTRES[j as usize]);
    let mut x = c.dir * (centre(i) - centre(g.active));
    if t > 160. {
        let gap = gap_at(c, d);
        let s = siding_at(c, d);
        let other = if c.dir == 1. { i } else { 3. - i };
        let target = if g.active == 0. || g.active == 3. { [0., s, gap - s, gap] } else { [s, 0., gap, gap - s] };
        x += (target[other as usize] - x) * smoothstep(160., 705., t);
    }
    Offset { x, y: ((if i == 0. { 1. } else { 0. }) - (if g.active == 0. { 1. } else { 0. })) * level }
}

// Orient a rectangular cross-section to both the grade and the local
// tangent. The other three roads can have a different grade from the cab.
thread_local!(static BEAM_SHAPE: BufferGeometry = BoxGeometry(&[]));
fn beam(b: &Batch, key: &str, a: Vector3, z: Vector3, width: f64, height: f64, color: u32) {
    let mut axis = *z.clone().sub(a);
    let length = axis.length();
    *axis.normalize();
    let across = *v3(axis.z, 0., -axis.x).normalize();
    let mut basis = *Matrix4::new().make_basis(across, *Vector3::default().cross_vectors(axis, across), axis);
    *basis.scale(v3(width, height, length + 0.02)).set_position(*a.clone().lerp(z, 0.5));
    BEAM_SHAPE.with(|shape| b.add(shape, key, &basis, color));
}

pub fn guil_track(b: &Batch, a: f64, z: f64, g: &Guil) {
    let c = &b.course;
    let n = js::ceil((z - a) / 5.);
    for i in (0..4).map(f64::from) {
        let at = |d: f64, x: f64, y: f64| {
            let q = guil_axis(c, g, d, i);
            b.coord(d, q.x + x, q.y + y)
        };
        let elevated = i == 0.;
        for j in js::range(0., n) {
            let s = a + (z - a) * j / n;
            let t = a + (z - a) * (j + 1.) / n;
            let slab =
                |key: &str, x: f64, y: f64, w: f64, h: f64, color: u32| beam(b, key, at(s, x, y), at(t, x, y), w, h, color);
            slab("cement", 0., -0.85, 4.08, 1.02, 0x92918e);
            slab("paint", 0., -1.56, 3.6, 0.47, if elevated { 0x729394 } else { 0x6d7379 });
            if i == g.active {
                continue;
            }
            slab("stone", 0., -0.37, 3.38, 0.19, 0x817971);
            for side in [-1., 1.] {
                let x = side * (c.line.train.gauge + 0.067) * 0.5;
                slab("grime", x, -0.095, 0.079, 0.135, 0x6c4531);
                slab("chrome", x, -0.02, 0.067, 0.04, 0xdadada);
            }
            for y in [5.2, 6.02] {
                slab("steel", 0., y, 0.024, 0.028, 0x57585a);
            }
        }
        if i == 0. || i == 3. {
            let x = |d: f64| guil_axis(c, g, d, i).x + c.dir * (if i == 0. { -2.03 } else { 2.03 });
            let y = |d: f64| guil_axis(c, g, d, i).y;
            for sign in [-1., 1.] {
                let s = js::max(a, g.st.d + (if sign > 0. { g.st.half } else { f64::NEG_INFINITY }));
                let t = js::min(z, g.st.d + (if sign < 0. { -g.st.half } else { f64::INFINITY }));
                if t <= s {
                    continue;
                }
                let upper_wall = i == 0. && (s - g.st.d) * c.dir < 0.;
                let offset = |d: f64, h: f64| b.coord(d, x(d), y(d) + h);
                let steps = js::ceil((t - s) / 4.);
                for k in js::range(0., steps) {
                    let p = s + (t - s) * k / steps;
                    let r = s + (t - s) * (k + 1.) / steps;
                    beam(b, "cement", offset(p, -0.45), offset(r, -0.45), 0.19, 1.26, 0xb1afa5);
                    beam(b, "steel", offset(p, 1.16), offset(r, 1.16), 0.073, 0.066, 0xa3b3b1);
                    if !upper_wall {
                        beam(b, "paint", offset(p, 0.63), offset(r, 0.63), 0.096, 1.01, 0x7da29b);
                    }
                    for m in js::range(0., if upper_wall { 8. } else { 2. }) {
                        let u = p + (r - p) * m / (if upper_wall { 8. } else { 2. });
                        b.box_("steel", u, x(u), y(u) + 0.64, 0.046, 1.11, 0.053, 0x91a197);
                    }
                }
            }
        }
        if i != g.active {
            {
                let mut d = js::ceil(a / 0.625) * 0.625;
                while d < z {
                    let d = std::mem::replace(&mut d, d + 0.625);
                    let q = guil_axis(c, g, d, i);
                    b.box_("sleeper", d, q.x, q.y - 0.21, 2.45, 0.126, 0.236, 0x998f80);
                }
            }
        }
    }
    // East abutment, Kakao Roadview 1212851820 (2026-07). Chamfered
    // openings face the highway on the south side. Span the crossing
    // wherever an express track is too close for another column.
    {
        let mut d = g.st.d + js::ceil((a - g.st.d) / 8.) * 8.;
        while d < z {
            let d = std::mem::replace(&mut d, d + 8.);
            let t = (d - g.st.d) * c.dir;
            if t > -112. {
                continue;
            }
            let top = guil_axis(c, g, d, 0.);
            let loc = top.x - 1.42 * c.dir;
            if [1., 2., 3.].into_iter().any(|i| js::abs(guil_axis(c, g, d, i).x - loc) < 3.45) {
                continue;
            }
            b.box_("cement", d, loc, top.y - 9.21, 1.91, 1.59, 8.45, 0xadaba4);
            b.box_("cement", d, loc, top.y - 4.92, 1.21, 7.42, 2.03, 0xc1b59e);
            for sign in [-1., 1.] {
                b.box_r("cement", d + sign * 1.1, loc, top.y - 1.74, 1.21, 1.64, 1.64, 0xc1b59e, 0., PI / 4., 0.);
            }
        }
    }
    // Columns on the upper road straddle the express crossover. Never put
    // a pier under the upper centre line while a lower track passes below.
    {
        let mut d = g.st.d + js::ceil((a - g.st.d - 15.) / 30.) * 30. + 15.;
        while d < z {
            let d = std::mem::replace(&mut d, d + 30.);
            let t = (d - g.st.d) * c.dir;
            let tracks = [0., 1., 2., 3.].map(|i| guil_axis(c, g, d, i));
            let lower = tracks[1].y;
            let upper = tracks[0].y;
            let bed = (if js::abs(t) < 118. { 6.2 } else { js::min(c.surface_level(d) - 1., c.frame(d).y + lower - 3.5) })
                - c.frame(d).y;
            let pier = |x: f64, y: f64, w: f64| {
                let h = y - 1.92 - bed;
                if h <= 0. {
                    return;
                }
                b.box_("cement", d, x, y - 2.1, w + 0.95, 0.74, 2.46, 0xb4b2a8);
                b.box_("column", d, x, bed + h / 2., w, h, 1.7, 0xa9a9a0);
                if js::abs(t) < 118. {
                    b.box_("cement", d, x, bed + 2.96, w + 0.75, 1.15, 2.43, 0x6c706b);
                }
            };
            for q in &tracks[1..] {
                pier(q.x, lower, 1.91);
            }
            if js::abs(t) <= 105. {
                for [i, drift] in [[0., -4.05], [1., 5.25], [3., 4.05]] {
                    let q = tracks[i as usize];
                    let x = q.x + drift * c.dir;
                    pier(x, q.y, 1.58);
                    b.box_("cement", d, x, q.y - 1.16, 5.65, 1.29, 1.72, 0xaba9a1);
                }
            }
            let suspended = upper - lower > 7.;
            if suspended && t < -105. {
                let lo = js::min_of(tracks.map(|q| q.x)) - 3.85;
                let hi = js::max_of(tracks.map(|q| q.x)) + 3.85;
                for x in [lo, hi] {
                    pier(x, upper, 1.36);
                }
                b.box_("cement", d, (lo + hi) / 2., upper - 2.04, hi - lo + 0.9, 0.71, 1.88, 0xb3b1a9);
            } else {
                pier(tracks[0].x, upper, 1.82);
            }
            for (i, q) in tracks.iter().enumerate() {
                let i = i as f64;
                let sign = if i == 0. || i == 1. { -c.dir } else { c.dir };
                let near = js::abs(t) <= 105.;
                if i == 1. || i == 2. {
                    let x = (tracks[1].x + tracks[2].x) / 2.;
                    if i == 1. {
                        b.pole("steel", d, x, lower + 3.56, 0.14, 7.24, 0x5f7278);
                    }
                    b.box_("steel", d, (q.x + x) / 2., lower + 6.33, js::abs(q.x - x) + 0.24, 0.12, 0.17, 0x53646a);
                } else {
                    let x = q.x + sign * (if near { 4.13 } else { 2.46 });
                    b.pole("steel", d, x, q.y + 3.46, 0.14, 7.16, 0x65757a);
                    b.box_("steel", d, (q.x + x) / 2., q.y + 6.4, js::abs(q.x - x) + 0.3, 0.12, 0.15, 0x6c7777);
                    b.rod("steel", b.coord(d, x, q.y + 5.1), b.coord(d, q.x + sign * 0.64, q.y + 6.36), 0.056, 0x6d7c80, 0.);
                }
                b.pole("steel", d, q.x, q.y + 5.77, 0.036, 1.18, 0x535553);
            }
        }
    }
}

// WorldCover 16 m water cells either side of the bridge.
pub fn anyang_x(z: f64) -> f64 {
    -9579. + js::max(0., 7540. - z) * 0.36 + js::max(0., z - 7750.) * 0.23
}
// The land-cover mask records the station footprint across the stream.
// Match the cut in SeoulLand and carry both towpaths under the bridge.
thread_local!(static CHANNEL: RefCell<Vec<BufferGeometry>> = const { RefCell::new(vec![]) });
fn anyangcheon(b: &Batch) {
    let matrix = Matrix4::new();
    // A point is the offset, the height and the drift with the bank.
    let index = Cell::new(0);
    let ribbon = |side: f64, profile: &[[f64; 3]], key: &str, color: u32| {
        let stored = CHANNEL.with_borrow(|c| c.get(index.get()).cloned());
        index.set(index.get() + 1);
        let geo = stored.unwrap_or_else(|| {
            let mut pos: Vec<f64> = vec![];
            let mut uv: Vec<f64> = vec![];
            let mut tri: Vec<usize> = vec![];
            let seed = random(142. + side);
            let n = profile.len() as f64;
            for j in (0..=150).map(f64::from) {
                let z = 7450. + j * 4.;
                let x = anyang_x(z);
                let r = 0.86 * js::sin(z * 0.15) + 0.88 * js::sin(z * 0.05) + seed.next() * 0.41;
                for i in js::range(0., n) {
                    let [u, h, drift] = profile[i as usize];
                    let k = j * n + i;
                    pos.extend([x + side * (u + r * drift), h, z]);
                    uv.extend([u / 3., z / 3.]);
                    if i > 0. && j > 0. {
                        if side > 0. {
                            tri.extend([k - n - 1., k - 1., k, k - n - 1., k, k - n].map(|i| i as usize));
                        } else {
                            tri.extend([k - n - 1., k, k - 1., k - n - 1., k - n, k].map(|i| i as usize));
                        }
                    }
                }
            }
            let geo = BufferGeometry::new()
                .set_attribute("position", Float32BufferAttribute(&pos, 3))
                .set_attribute("uv", Float32BufferAttribute(&uv, 2))
                .set_index(&tri);
            geo.compute_vertex_normals();
            CHANNEL.with_borrow_mut(|c| c.push(geo.clone()));
            geo
        });
        b.add(&geo, key, &matrix, color);
    };
    ribbon(1., &[[-36., 9.33, 0.], [36., 9.33, 0.]], "paint", 0x466373);
    for side in [-1., 1.] {
        ribbon(
            side,
            &[[30., 9.1, 1.], [33., 9.68, 1.], [35., 9.84, 0.7], [39., 10., 0.], [46., 10., 0.], [67., 7.4, 0.]],
            "stone",
            0x8baa67,
        );
        ribbon(side, &[[39., 10.03, 0.], [43.4, 10.03, 0.]], "rubber", 0x758682);
        for u in [39.1, 43.2] {
            ribbon(side, &[[u, 10.05, 0.], [u + 0.12, 10.05, 0.]], "paint", 0xd2ccba);
        }
    }
}

// Western glass footbridge, connecting the end of all three platforms.
fn west_exit(b: &Batch, g: &Guil, f: f64) {
    let dir = b.course.dir;
    let d = g.st.d + dir * 95.;
    let origin = guil_axis(&b.course, g, g.st.d, 0.);
    let x = |u: f64| origin.x + u * dir;
    let floor = origin.y + 7.9;
    let white = 0xe0dfd9;
    let frame = 0x929fa4;
    b.box_("cement", d, x(10.5), floor - 0.31, 34.4, 0.62, 6.4, white);
    b.box_("paint", d, x(10.5), floor + 3.47, 35.2, 0.33, 7., white);
    for side in [-1., 1.] {
        let u = d + 3.08 * side;
        b.box_("paint", u, x(10.5), floor + 0.54, 34.4, 1.08, 0.23, white);
        b.box_("glass", u, x(10.5), floor + 2.19, 34.4, 2.22, 0.19, 0xb4d7df);
        b.box_("paint", u, x(10.5), floor + 0.95, 34.4, 0.26, 0.32, 0x285187);
        b.box_("steel", u, x(10.5), floor + 2.84, 34.4, 0.092, 0.25, frame);
        for j in (0..25).map(f64::from) {
            let post = -6.55 + j * 1.42;
            b.box_("steel", u, x(post), floor + 2.2, 0.09, 2.35, 0.24, frame);
            // One pair of diagonal braces per four glazing bays, outside the glass.
            if j % 4. == 2. {
                for k in [-1., 1.] {
                    b.box_r(
                        "steel",
                        u + side * 0.17,
                        x(post + k * 1.42),
                        floor + 2.19,
                        js::hypot(&[2.84, 2.22]),
                        0.15,
                        0.12,
                        white,
                        0.,
                        0.,
                        k * dir * js::atan2(2.22, 2.84),
                    );
                }
            }
        }
    }
    for [u, h] in [[-4.62, 0.], [10.35, -8.8], [24.9, -8.8]] {
        let y = origin.y + f + h;
        let height = floor - y;
        b.box_("base", d, x(u), y + height / 2., 2.73, height, 4.33, white);
        for s in [-1., 1.] {
            b.box_("paint", d + 2.19 * s, x(u), y + height / 2., 2.42, height, 0.11, 0x729098);
            for k in [-1., 1.] {
                b.box_("steel", d + 2.23 * s, x(u + k * 1.16), y + height / 2., 0.11, height, 0.11, frame);
            }
            {
                let mut j = 0.;
                while j < height {
                    let j = std::mem::replace(&mut j, j + 1.3);
                    b.box_("steel", d + 2.23 * s, x(u), y + j, 2.43, 0.065, 0.13, frame);
                }
            }
        }
        b.box_("paint", d, x(u), floor + 3.83, 3.78, 0.63, 4.84, white);
    }
}

fn placard(b: &Batch, n: f64) -> String {
    let key = format!("Guil platform {}", js::string(n));
    if !b.kit.has(&key) {
        b.kit.sign(
            &key,
            canvas_map(768., 160., |p, w, h| {
                p.set_fill_style("#143878");
                p.fill_rect(0., 0., w, h);
                p.set_fill_style("#f9f8f2");
                p.fill_rect(12., 14., 118., 132.);
                p.set_fill_style("#142d5c");
                p.set_text_align("center");
                p.set_font("bold 103px sans-serif");
                p.fill_text(&js::string(n), 71., 119.);
                let text = ["", "구로 · 서울역 방면", "구로 · 용산 방면", "부평 · 동인천 방면", "개봉 · 인천 방면"];
                p.set_fill_style("white");
                p.set_font("bold 51px sans-serif");
                p.fill_text(text[n as usize], 448., 77.);
                p.set_fill_style(if n == 2. || n == 3. { "#ffdc77" } else { "#d9e8ff" });
                p.set_font("bold 28px sans-serif");
                p.fill_text(
                    if n == 2. || n == 3. {
                        "급행 통과선  ·  Express bypass"
                    } else {
                        if n == 4. {
                            "Gaebong  ·  Incheon"
                        } else {
                            "Guro  ·  Seoul Station"
                        }
                    },
                    448.,
                    129.,
                );
            }),
            0.92,
        );
    }
    b.own_sign(&key);
    key
}

// 16R3CetB4Sg, 00:12, 00:37 and 05:18. The outer faces have screen
// doors. The middle island has open steel barriers with boarding gaps.
pub fn guil_station(b: &Batch, st: &Platform, labels: &Signs, f: f64) {
    let c = &b.course;
    let Some(g) = guil_limits(c) else { return };
    anyangcheon(b);
    let g = &g;
    west_exit(b, g, f);
    let a = st.d - st.half;
    let z = st.d + st.half;
    let train = &c.line.train;
    let mut positions: Vec<f64> = js::range(0., train.count as f64)
        .flat_map(|j| train.doors.iter().map(move |d| st.d + c.half_train - (j + 0.5) * train.length - d))
        .collect();
    js::sort_by(&mut positions, |x, y| x - y);
    for i in [0., 1., 3.] {
        let q = guil_axis(c, g, st.d, i);
        let s = if i == 0. { -c.dir } else { c.dir };
        let edge = if i == g.active { st.edge } else { 1.69 };
        let width = if i == 1. { CENTRES[2] - CENTRES[1] - edge - (if g.active == 2. { st.edge } else { 1.69 }) } else { 4.75 };
        let near = q.x + s * edge;
        let centre = near + s * width / 2.;
        let y = f + q.y;
        let l = centre - width / 2.;
        let r = centre + width / 2.;
        b.sweep(
            "cement",
            a,
            z,
            &[P(l, q.y - 0.6), P(l, y - 0.12), P(r, y - 0.12), P(r, q.y - 0.6), P(l, q.y - 0.6)],
            0xaaa598,
            1.,
            3.2,
        );
        b.sweep("granite", a, z, &[P(l, y - 0.13), P(l, y), P(r, y), P(r, y - 0.13)], 0xdad8ce, 1., 3.2);
        for &side in if i == 1. { &[-1., 1.][..] } else { &[-s] } {
            let x = centre + side * (width / 2. - 0.63);
            b.sweep("bumps", a, z, &[P(x - 0.155, y + 0.012), P(x + 0.155, y + 0.012)], 0xffffff, 0.31, 3.2);
            // End posts follow their own platform elevation, even when the
            // player is on the opposite level.
            let pole = x + side * 0.27;
            for d in [a + 0.5, z - 0.5] {
                b.pole("base", d, pole, y + 1.32, 0.054, 2.62, 0x777875);
                for j in (0..5).map(f64::from) {
                    b.pole("paint", d, pole, y + 0.5 + j * 0.34, 0.061, 0.16, 0xffb535);
                }
            }
        }
        if i != 1. && g.active != i {
            station_doors(
                b,
                labels,
                &positions,
                near,
                s,
                y,
                js::max(1.96, train.door_width + 0.44),
                f64::from(0x285187),
                a,
                z,
                None,
            );
        }
        let island = i == 1.;
        let back = centre + s * width / 2.;
        let roof = y + 4.03;
        let accent = if i == 0. {
            0xb65045
        } else {
            if island {
                0x3b65a6
            } else {
                0x65b3bb
            }
        };
        let outer = if i == 0. { 0xc2bacb } else { 0xabb2c2 };
        let boards: Vec<String> = (if island { vec![3., 2.] } else { vec![4. - i] }).into_iter().map(|n| placard(b, n)).collect();
        let edge_roof = width / 2. + 0.32;
        b.sweep(
            "paint",
            a,
            z,
            &[
                P(centre - edge_roof, roof - 0.19),
                P(centre, roof + 0.17),
                P(centre + edge_roof, roof - 0.19),
                P(centre + edge_roof, roof),
                P(centre, roof + 0.36),
                P(centre - edge_roof, roof),
                P(centre - edge_roof, roof - 0.19),
            ],
            outer,
            1.,
            3.2,
        );
        // Return the coloured fascia across the ends, below a pale pitched cap.
        for d in [a, z] {
            b.box_("paint", d, centre, roof - 0.29, edge_roof * 2., 0.2, 0.18, accent);
            for k in [-1., 1.] {
                b.box_r(
                    "paint",
                    d,
                    centre + k * edge_roof / 2.,
                    roof + 0.08,
                    js::hypot(&[edge_roof, 0.36]),
                    0.26,
                    0.14,
                    0xe4e1d4,
                    0.,
                    0.,
                    -k * js::atan2(0.36, edge_roof),
                );
            }
        }
        for sign in [-1., 1.] {
            let x = centre + sign * edge_roof;
            b.sweep(
                "paint",
                a,
                z,
                &[P(x, roof - 0.39), P(x, roof + 0.025), P(x + 0.05, roof + 0.025), P(x + 0.05, roof - 0.39)],
                accent,
                1.,
                3.2,
            );
            if island {
                let edge = centre + sign * (width / 2. - 0.41);
                // Guro short workings use the island. Centre each fixed railing
                // between doors, including the wider gap across the car ends.
                for j in js::range_to(0., positions.len() as f64) {
                    let d = if j == 0. {
                        positions[0] - 3.
                    } else {
                        if j == positions.len() as f64 {
                            positions[(j - 1.) as usize] + 3.
                        } else {
                            (positions[(j - 1.) as usize] + positions[j as usize]) / 2.
                        }
                    };
                    for h in [0.13, 1.06] {
                        b.box_("steel", d, edge, y + h, 0.049, 0.055, 2.42, 0xb2b5ae);
                    }
                    for k in (-4..=4).map(f64::from) {
                        b.box_("steel", d + k * 0.295, edge, y + 0.54, 0.034, 1.05, 0.037, 0xa6aca9);
                    }
                    if j % 4. == 0. {
                        b.box_("paint", d, edge, y + 0.49, 0.045, 0.64, 2.29, 0x466cad);
                    }
                }
            }
        }
        if !island {
            b.sweep(
                "tile",
                a,
                z,
                &[P(back, q.y - 0.72), P(back, y + 1.03), P(back + s * 0.14, y + 1.03), P(back + s * 0.14, q.y - 0.72)],
                0xd4d1c6,
                2.,
                3.2,
            );
            for [h, w] in [[q.y - 0.13, 0.17], [y + 0.77, 0.27], [y + 3.12, 0.11]] {
                b.sweep("paint", a, z, &[P(back + s * 0.15, h), P(back + s * 0.15, h + w)], accent, 1., 3.2);
            }
            b.sweep("glass", a, z, &[P(back, y + 1.), P(back, y + 3.68)], 0x83a8b1, 1., 3.2);
            b.sweep("paint", a, z, &[P(back, y + 3.04), P(back, y + 4.04)], 0xe4e1d4, 1., 3.2);
            {
                let mut u = a;
                while u < z {
                    let u = std::mem::replace(&mut u, u + 1.56);
                    b.box_("steel", u, back, y + 2., 0.09, 2.12, 0.062, 0x777e80);
                }
            }
            for h in [1.03, 2.88, 3.61] {
                b.sweep("steel", a, z, &[P(back - s * 0.04, y + h), P(back - s * 0.04, y + h + 0.067)], 0x90999b, 1., 3.2);
            }
            for offset in [-64., 0., 64.] {
                let d = st.d + offset;
                b.box_("paint", d, back, y + 2.4, 0.31, 1.17, 7.36, 0xd7ddd8);
                b.face(&labels.exterior, d, back + s * 0.17, y + 2.4, 7.1, 0.88, s * HALF, WHITE, 0.);
                b.face(&labels.name_for(i != g.active), d, back - s * 0.17, y + 2.4, 5.03, 0.94, -s * HALF, WHITE, 0.);
            }
        }
        for j in (0..34).map(f64::from) {
            let d = a + (j + 0.5) * (z - a) / 34.;
            let col = if island { centre } else { back - s * 0.19 };
            b.box_("paint", d, col, y + 1.95, 0.24, 4.02, 0.27, if island { 0x8c989b } else { accent });
            b.box_("steel", d, centre, roof - 0.31, width + 0.36, 0.21, 0.17, 0x858b87);
            if !island {
                b.rod("steel", b.coord(d, col, roof - 1.56), b.coord(d, centre, roof - 0.31), 0.071, 0xabc1be, 0.12);
            }
            for &sign in if island { &[-1., 1.][..] } else { &[-s] } {
                let x = centre + sign * (width / 2. - 1.28);
                b.box_("base", d, x, roof - 0.48, 0.26, 0.094, 2.96, 0x96978e);
                b.box_("strip", d, x, roof - 0.54, 0.18, 0.035, 2.87, 0xfff3d2);
                if j % 7. == 2. {
                    let board = &boards[(if island && sign == c.dir { 1. } else { 0. }) as usize];
                    let at = x - sign * 0.51;
                    b.box_("paint", d, at, y + 2.98, 2.6, 0.64, 0.135, 0x303f59);
                    for k in [-1., 1.] {
                        b.face(board, d + k * 0.075, at, y + 2.98, 2.52, 0.54, if k < 0. { 0. } else { PI }, WHITE, 0.);
                    }
                }
            }
            if j % 5. == 3. {
                b.box_("paint", d, col - (if island { 0. } else { s * 0.53 }), y + 0.46, 0.52, 0.11, 2.54, 0x4779a7);
                for k in [-0.91, 0.91] {
                    b.box_("steel", d + k, col - (if island { 0. } else { s * 0.53 }), y + 0.24, 0.26, 0.43, 0.12, 0x777e7e);
                }
            }
        }
    }
}
