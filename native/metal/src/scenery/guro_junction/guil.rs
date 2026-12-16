//! Guil (K1 142) and its approaches from src/scene/guil.ts: four roads on
//! guilAxis, from the Guro junction exit to +855 m past the station. Only
//! the Incheon-bound local (index 0, platform 4) is upstairs; platforms
//! 3, 2 and 1 share the lower level, both directions alike. Beyond +855 m
//! the roads sit on the native export (gapAt, sidingAt, level 0), where
//! k1_gyeongin.rs continues the middle pair.
//!
//! Field references: the lower canopy colours follow the photo audit in
//! k12_bucheon.rs (Korail_guil_station_platform_1st_floor.jpg: green-teal
//! posts, dark eaves). The upper platform, its canopy accents, platform
//! widths and all heights are web estimates (guil.ts guilStation), not
//! survey values.
use super::super::{GROUND, TIE_PITCH, circle_column, hash, nameplate, sleeper, strip, track};
use super::{CAP, DECK, GREY, GuilData, Junction, Segment, TEAL, WIRE, frame, row, single};
use crate::mesh::{Mesh, PLATFORM_GLASS};
use crate::route::{Frame, Route, Stop};
use glam::Vec3;

pub(super) const FLOOR: f32 = 1.13;
const WIDTH: f32 = 4.75;
pub(super) const ROOF: f32 = 4.03;
pub(super) const SIGN: f32 = FLOOR - 0.5;
pub(super) const POST: f32 = ROOF - FLOOR - 0.12;
// Photo audit, lower level: green-teal posts under dark eaves.
const LOWER_POST: u32 = 0x548081;
const LOWER_EAVE: u32 = 0x37434a;
const LOWER_SOFFIT: u32 = 0x526766;
// guil.ts estimates for the upper (platform 4) canopy.
const UPPER_ROOF: u32 = 0xc2bacb;
const UPPER_ACCENT: u32 = 0xb65045;

fn flat(v: Vec3) -> Vec3 {
    v.with_y(0.).normalize_or(Vec3::X)
}

/// Frame whose gap spans every road and both side platforms, for building
/// clearance around the station.
pub(super) fn span(r0: &[f32; 13], r1: &[f32; 13]) -> Frame {
    let (p0, p3) = (row(r0, 0), row(r0, 3));
    let out = flat(p0 - p3);
    let mut f = frame(p0 + out * 7., row(r1, 0) + out * 7.);
    let across = p0.distance(p3) + 14.;
    f.gap = across;
    f.side = if (p3 - p0).dot(f.r) > 0. { 1. } else { -1. };
    f
}

fn edge(g: &GuilData, k: usize) -> f32 {
    if k == g.active { 1.61 } else { 1.69 }
}

/// One 5 m bay of the four Guil roads.
pub(super) fn bay(j: &Junction, m: &mut Mesh, land: &super::super::Land, route: &Route, i: usize) {
    let g = j.guil.as_ref().unwrap();
    let (r0, r1) = (&g.rows[i], &g.rows[i + 1]);
    let mid = (r0[0] + r1[0]) * 0.5;
    let platform = (mid - g.station).abs() < g.half + 0.5;
    for k in 0..4 {
        let (a, b) = if k == g.active {
            let (p, q) = (r0[0].min(r1[0]), r0[0].max(r1[0]));
            (single(route.sample(p)), single(route.sample(q)))
        } else {
            let (p, q) = (row(r0, k), row(r1, k));
            (frame(p, q), frame(q, q + (q - p)))
        };
        track(m, a, b, 0., false, hash(i as i32, 90 + k as i32));
        let count = (a.p.distance(b.p) / TIE_PITCH).round().max(1.) as i32;
        for n in 0..count {
            let f = Frame {
                p: a.p.lerp(b.p, (n as f32 + 0.5) / count as f32),
                ..a
            };
            sleeper(m, f, n + i as i32 * 8, true);
        }
        let s = Segment {
            id: 100 + k,
            k: i,
            a: a.p,
            b: b.p,
            upper: true,
        };
        body(m, a, b);
        // Parapets only where nothing else continues the deck: both sides
        // of the upper road, the outer side of road 3 and the side of
        // road 1 under the upper road. Platforms replace them.
        let toward = |o: usize| (row(r0, o) - row(r0, k)).dot(a.r).signum();
        let mut sides = Vec::new();
        match k {
            0 => {
                sides.push(toward(1));
                if !platform {
                    sides.push(-toward(1));
                }
            }
            1 => sides.push(toward(0)),
            3 if !platform => sides.push(-toward(2)),
            _ => {}
        }
        for side in sides {
            parapet(m, a, b, side);
        }
        j.bent(m, land, a, &s);
        j.catenary(m, land, a, b, &s);
    }
}

fn body(m: &mut Mesh, a: Frame, b: Frame) {
    strip(m, a, b, -2.04, -2.04, -0.41, -0.41, 4.08, 0., DECK);
    strip(m, a, b, -2.04, -2.04, -0.9, -0.9, 4.08, 0., 0x77766f);
    for side in [-1., 1.] {
        strip(
            m,
            a,
            b,
            side * 2.04,
            side * 2.04,
            -0.9,
            -0.9,
            0.,
            0.49,
            0xa3a29a,
        );
        strip(
            m,
            a,
            b,
            side * 1.35,
            side * 1.35,
            -1.95,
            -1.95,
            0.,
            1.05,
            GREY,
        );
    }
    strip(m, a, b, -1.35, -1.35, -1.95, -1.95, 2.7, 0., 0x6f6e68);
    for h in [5.5, 6.26] {
        m.beam(a.at(0., h, 0.), b.at(0., h, 0.), 0.034, 0.034, WIRE);
    }
}

// Pale teal bars on the river crossing, as on the junction decks.
fn parapet(m: &mut Mesh, a: Frame, b: Frame, side: f32) {
    let x = side * 2.0;
    m.beam(a.at(x, 0.96, 0.), b.at(x, 0.96, 0.), 0.07, 0.06, TEAL);
    m.beam(a.at(x, 0.12, 0.), b.at(x, 0.12, 0.), 0.07, 0.05, TEAL);
    let n = (a.p.distance(b.p) / 0.42).round().max(1.) as i32;
    for j in 0..n {
        let p = a.p.lerp(b.p, (j as f32 + 0.5) / n as f32) + a.r * x;
        m.beam(p + Vec3::Y * 0.1, p + Vec3::Y * 0.96, 0.03, 0.03, TEAL);
    }
}

struct Face {
    // Boarding edge and back edge (or the other boarding edge) at a row.
    near: Vec3,
    far: Vec3,
    // Boarding on both long edges (the island).
    island: bool,
    upper: bool,
    road: usize,
}

fn faces(g: &GuilData, r: &[f32; 13]) -> [Face; 3] {
    let p = |k| row(r, k);
    let out0 = flat(p(0) - p(1));
    let across = flat(p(2) - p(1));
    let out3 = flat(p(3) - p(2));
    let a = p(0) + out0 * edge(g, 0);
    let b = p(3) + out3 * edge(g, 3);
    [
        Face {
            near: a,
            far: a + out0 * WIDTH,
            island: false,
            upper: true,
            road: 0,
        },
        Face {
            near: p(1) + across * edge(g, 1),
            far: p(2) - across * edge(g, 2),
            island: true,
            upper: false,
            road: 1,
        },
        Face {
            near: b,
            far: b + out3 * WIDTH,
            island: false,
            upper: false,
            road: 3,
        },
    ]
}

/// Three platforms: the upper side platform of the Incheon local, the
/// lower island between the express roads and the lower side platform.
pub(super) fn station(j: &Junction, m: &mut Mesh, route: &Route, stop: &Stop) {
    let g = j.guil.as_ref().unwrap();
    stream(m);
    let rows: Vec<usize> = (0..g.rows.len() - 1)
        .filter(|&i| {
            let mid = (g.rows[i][0] + g.rows[i + 1][0]) * 0.5;
            (mid - g.station).abs() < g.half
        })
        .collect();
    for &i in &rows {
        let (r0, r1) = (&g.rows[i], &g.rows[i + 1]);
        let (f0, f1) = (faces(g, r0), faces(g, r1));
        for (u, v) in f0.iter().zip(&f1) {
            slab(m, g, u, v, i);
        }
    }
    // Nameplates under each canopy, a quarter in from each end and at the
    // centre, facing the boarding roads.
    for t in [-0.5, 0., 0.5] {
        let d = g.station + t * g.half;
        let i = rows
            .iter()
            .copied()
            .min_by(|&a, &b| {
                (g.rows[a][0] - d)
                    .abs()
                    .partial_cmp(&(g.rows[b][0] - d).abs())
                    .unwrap()
            })
            .unwrap();
        let (r0, r1) = (&g.rows[i], &g.rows[i + 1]);
        for (face, next) in faces(g, r0).iter().zip(faces(g, r1).iter()) {
            let p = row(r0, face.road);
            let mut f = frame(p, row(r1, face.road));
            // nameplate() hangs the sign 2.89 m over the frame; keep its
            // top (+0.45) under the roof sheet and its bottom 1.9 m clear.
            f.p += Vec3::Y * SIGN;
            let centre = (face.near + face.far) * 0.5;
            let x = (centre - p).dot(f.r);
            let side = (p - centre).dot(f.r).signum();
            let _ = next;
            nameplate(m, route, stop, f, x, side, false);
        }
    }
}

fn slab(m: &mut Mesh, g: &GuilData, u: &Face, v: &Face, i: usize) {
    let road = u.road;
    let y0 = u.near.y + FLOOR;
    let y1 = v.near.y + FLOOR;
    let at = |p: Vec3, y: f32| p.with_y(y);
    // Deck, coping and fascia down to the track bed.
    m.quad(
        at(u.near, y0),
        at(v.near, y1),
        at(v.far, y1),
        at(u.far, y0),
        0xdad8ce,
    );
    for (p, q) in [(u.near, v.near), (u.far, v.far)] {
        m.quad(
            at(p, p.y - 0.55),
            at(q, q.y - 0.55),
            at(q, q.y + FLOOR - 0.13),
            at(p, p.y + FLOOR - 0.13),
            0xaaa598,
        );
        m.quad(
            at(p, p.y + FLOOR - 0.13),
            at(q, q.y + FLOOR - 0.13),
            at(q, q.y + FLOOR),
            at(p, p.y + FLOOR),
            0xc9c5b8,
        );
    }
    // Warning tiles 0.63 m in from each boarding edge.
    let lanes: &[(Vec3, Vec3, Vec3, Vec3)] = &[
        (u.near, u.far, v.near, v.far),
        (u.far, u.near, v.far, v.near),
    ];
    for &(p, pf, q, qf) in lanes.iter().take(if u.island { 2 } else { 1 }) {
        let (dp, dq) = (flat(pf - p), flat(qf - q));
        let (a, b) = (p + dp * 0.48, q + dq * 0.48);
        let (c, d) = (p + dp * 0.79, q + dq * 0.79);
        m.quad(
            at(a, y0 + 0.012),
            at(b, y1 + 0.012),
            at(d, y1 + 0.012),
            at(c, y0 + 0.012),
            0xe2b53a,
        );
    }
    // Canopy: lower level after the photo audit, upper per guil.ts.
    let (roof, soffit, post) = if u.upper {
        (UPPER_ROOF, 0xa3a2a8, 0x9da3ac)
    } else {
        (LOWER_EAVE, LOWER_SOFFIT, LOWER_POST)
    };
    let (n0, n1) = (flat(u.far - u.near), flat(v.far - v.near));
    let lip = 0.32;
    let (a, b) = (u.near - n0 * lip, v.near - n1 * lip);
    let (c, d) = (u.far + n0 * lip, v.far + n1 * lip);
    let h0 = y0 + ROOF - FLOOR;
    let h1 = y1 + ROOF - FLOOR;
    m.quad(at(a, h0), at(b, h1), at(d, h1), at(c, h0), roof);
    m.quad(
        at(c, h0 - 0.12),
        at(d, h1 - 0.12),
        at(b, h1 - 0.12),
        at(a, h0 - 0.12),
        soffit,
    );
    for (p, q) in [(a, b), (c, d)] {
        m.quad(
            at(p, p.y.min(h0) * 0. + h0 - 0.29),
            at(q, h1 - 0.29),
            at(q, h1),
            at(p, h0),
            if u.upper { UPPER_ACCENT } else { LOWER_EAVE },
        );
    }
    // Posts every 10 m on the platform centre line (island) or near the
    // back of the side platforms.
    if i % 2 == 0 {
        let base = if u.island {
            (u.near + u.far) * 0.5
        } else {
            u.near + n0 * (WIDTH - 0.9)
        };
        let f = frame(base.with_y(y0), (base + (v.near - u.near)).with_y(y1));
        // From the floor to the soffit (circle_column takes its base).
        circle_column(m, f, 0., 0., 0.13, POST, post);
    }
    // The upper deck carries its platform on a row of columns.
    if u.upper && i % 2 == 0 {
        let p = u.near + n0 * (WIDTH * 0.5);
        let top = y0 - 0.55;
        let bottom = u.near.y - 9.5;
        m.box_at(
            p.with_y((top + bottom) * 0.5),
            Vec3::new(0.8, top - bottom, 0.8),
            0x93928b,
        );
        m.box_at(p.with_y(top - 0.3), Vec3::new(1.4, 0.5, 1.4), CAP);
    }
    // Screen doors line the side platforms; the island keeps open
    // barriers. The moving leaves on the player's face come from
    // platform_doors::leaves, so that face gets only sill and casing.
    let (p, q) = (u.near + n0 * 0.16, v.near + n1 * 0.16);
    if u.island {
        for (p, q) in [(p, q), (u.far - n0 * 0.16, v.far - n1 * 0.16)] {
            m.beam(at(p, y0 + 1.0), at(q, y1 + 1.0), 0.05, 0.05, 0x8c9696);
            if i % 2 == 0 {
                m.beam(at(p, y0), at(p, y0 + 1.0), 0.06, 0.06, 0x8c9696);
            }
        }
        return;
    }
    m.beam(at(p, y0 + 0.1), at(q, y1 + 0.1), 0.12, 0.2, 0x959e9e);
    m.beam(at(p, y0 + 2.15), at(q, y1 + 2.15), 0.18, 0.28, 0xc4c8c8);
    if road != g.active {
        m.quad(
            at(p, y0 + 0.2),
            at(q, y1 + 0.2),
            at(q, y1 + 2.0),
            at(p, y0 + 2.0),
            PLATFORM_GLASS | 0xb8cfd0,
        );
    }
    for k in 0..3 {
        let w = p.lerp(q, k as f32 / 3.);
        m.beam(at(w, y0 + 0.2), at(w, y0 + 2.0), 0.06, 0.06, 0xb0b6b6);
    }
}

// Anyangcheon under Guil, after guil.ts anyangcheon() and seoul-land.ts:
// the stream centre line, a ±35 m water channel and a lowered bed that
// eases back to the DEM by 114 m across and 316 m along. Outside this
// window nothing changes.
const STREAM: f32 = 7750.;

pub(super) fn anyang_x(z: f32) -> f32 {
    -9579. + (7540. - z).max(0.) * 0.36 + (z - 7750.).max(0.) * 0.23
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Some(in channel) inside the Guil window, where the stream replaces the
/// 16 m cover cells; None elsewhere.
pub(super) fn water(x: f32, z: f32) -> Option<bool> {
    let across = (x - anyang_x(z)).abs();
    ((z - STREAM).abs() < 224. && across < 114.).then_some(across < 35.)
}

pub(super) fn bed(x: f32, z: f32, grade: f32) -> f32 {
    let across = (x - anyang_x(z)).abs();
    let along = (z - STREAM).abs();
    if across >= 114. || along >= 316. {
        return grade;
    }
    let edge = smooth(57., 114., across).max(smooth(212., 316., along));
    // The web cuts 64 m DEM nodes to 7.5 + 8·edge and lets bilinear
    // sampling hide the rim. Sampled continuously, ease the cut back to
    // the DEM with the same weight so high banks meet without a step.
    let cut = grade.min(7.5 + edge * 8.);
    cut + (grade - cut) * edge
}

// Water surface, grassed banks and the towpaths with their edge lines.
pub(super) fn stream(m: &mut Mesh) {
    let water: &[[f32; 3]] = &[[-36., 9.33, 0.], [36., 9.33, 0.]];
    let bank: &[[f32; 3]] = &[
        [30., 9.1, 1.],
        [33., 9.68, 1.],
        [35., 9.84, 0.7],
        [39., 10., 0.],
        [46., 10., 0.],
        [67., 7.4, 0.],
    ];
    let path: &[[f32; 3]] = &[[39., 10.03, 0.], [43.4, 10.03, 0.]];
    ribbon(m, 1., water, 0x084a7889);
    for side in [-1., 1.] {
        // guil.ts tints its stone texture 0x8baa67; matched to the terrain.
        ribbon(m, side, bank, GROUND | 0x76824f);
        ribbon(m, side, path, 0x758682);
        for u in [39.1, 43.2] {
            ribbon(m, side, &[[u, 10.05, 0.], [u + 0.12, 10.05, 0.]], 0xd2ccba);
        }
    }
}

fn ribbon(m: &mut Mesh, side: f32, profile: &[[f32; 3]], color: u32) {
    let point = |j: usize, i: usize| {
        let z = 7450. + j as f32 * 4.;
        let jitter = (hash(j as i32, (side * 7.) as i32) % 100) as f32 * 0.0041;
        let r = 0.86 * (z * 0.15).sin() + 0.88 * (z * 0.05).sin() + jitter;
        let [u, h, drift] = profile[i];
        Vec3::new(anyang_x(z) + side * (u + r * drift), h, z)
    };
    for j in 0..150 {
        for i in 1..profile.len() {
            let q = [
                point(j, i - 1),
                point(j + 1, i - 1),
                point(j + 1, i),
                point(j, i),
            ];
            // Face up on both banks.
            let up = (q[1] - q[0]).cross(q[2] - q[0]).y > 0.;
            if up {
                m.quad(q[0], q[1], q[2], q[3], color);
            } else {
                m.quad(q[0], q[3], q[2], q[1], color);
            }
        }
    }
}
