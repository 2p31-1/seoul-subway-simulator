//! src/scene/stations/incheon1-islands.ts
//!
//! Incheon Line 1 has an island at Jakjeon, Sinyeonsu and Dongmak, and two
//! islands with a turning road between them at Bakchon and Int'l Business
//! District. One row of posts stands along the middle. Stairs, boards, maps
//! and benches keep to that row, and screen doors line both edges.
//! Photographs are listed in docs/seoul-underground-platforms.md. Dimensions
//! and the plan of the stairs are estimates.
use super::canopies::vendors;
use super::fit_out::{Hood, MOUTH, SILVER, Plan, Post, ROOF, Side, Style, Wall, bays};
use super::incheon2::stone;
use super::incheon1_guide::incheon1_guide;
use super::incheon2_underground::{AISLE, Access, Along, above_landing, access, hall_sill, hang, hang_deep, hood, lid};
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_details::platform_details;
use crate::scene::props::placing::platform::ends::bottle;
use crate::scene::props::placing::platform::under_island::Stands;
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;

pub const BLOCK: f64 = 3.3;
const SQUARE_TILE: Mat = mat("square-tile");

#[allow(clippy::too_many_arguments)]
pub fn islands(
    b: &Batch,
    st: &Platform,
    aprons: &[Apron],
    labels: &Signs,
    a: f64,
    z: f64,
    f: f64,
    y: f64,
    plan: &Plan,
    style: &Style,
) -> Stands {
    let mut stands = Stands::default();
    let dir = b.course.dir;
    let bank = style.bank;
    let old = style.hood == Hood::Tubes;
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let detail = platform_details(&b.course.line.code, &st.stop.code, 0.);
    let line = Along::new(st.d, dir);
    let at = |t: f64| line.at(t);
    let end = js::min(st.d - a, z - st.d);
    let roof = f + ROOF;
    let upper = above_landing(f, y);
    let white = tint(0xe9e8e4, 3.1);
    let pale = tint(detail.ceiling.or(survey.ceiling).unwrap_or(0xd0cecb), 0.86);

    // The box around the tracks. Its walls are seen across the outer roads.
    let left = -2.48;
    let right = aprons[0].left + aprons[aprons.len() - 1].right - left;
    let shafts: Vec<_> = aprons.iter().map(|p| [(p.left + p.right - BLOCK) / 2., (p.left + p.right + BLOCK) / 2.]).collect();
    lid(b, [a, z], [left, right], y + 0.16, &[at(-bank), at(bank)], &shafts, 0x454749);
    // The eastern platform of Dongmak is shut and unlit, beyond the track
    // towards Geomdan. That road lies on the near side of the return trip.
    let shut = if st.stop.code == "I132" { dir } else { 0. };
    for (x, inward) in [(left, 0.012), (right, -0.012)] {
        if shut != 0. && (x == right) == (shut > 0.) {
            Shut { b, st, a, z, f, y, plan, line, end, bank }.draw(x, shut);
        } else {
            outer_wall(b, plan, x, x + inward, a, z, f, y);
        }
    }

    for (index, p) in aprons.iter().enumerate() {
        let mid = (p.left + p.right) / 2.;
        let half = (p.right - p.left) / 2.;
        let second = index != 0;
        let across = |u: f64| mid + u;
        let row =
            Side { b, plan, line, x: &across, s: 1., width: half, f, roof, end, bank, bays: bays(end, bank), inner: half - BLOCK / 2. };
        for s in [-1., 1.] {
            let x = |u: f64| mid + s * (half - u);
            // The face towards the turning road belongs to the same direction.
            let inward = aprons.len() > 1 && (s > 0.) != second;
            let far = if aprons.len() > 1 { second } else { s > 0. };
            let face = Side { x: &x, ..row };
            if old {
                hood(b, a, z, &x, f, roof, y, false, tint(SILVER, 1.9), false);
            } else {
                face.flat(a, z, y);
            }
            face.ceiling(style.hood, pale);
            face.pavement();

            // Tall boards on the posts, facing the doors.
            let (w, h, c) = if old { (0.95, 1.9, 1.6) } else { (1.2, 0.882, 1.55) };
            for t in [-58.8, -8.4, 8.4, 58.8] {
                let q = mid + s * 0.6;
                b.box_(Mat::RUBBER, at(t), q, f + c, 0.12, h + 0.08, w + 0.08, style.plaque.back.unwrap_or(0x2a2c2f));
                b.face(labels.name_inside(far, inward), at(t), q + s * (0.066 + b.print_gap(at(t))), f + c, w, h, s * HALF, WHITE, 0.);
            }
            for t in [-12.6, 12.6] {
                b.face(labels.map, at(t), mid + s * 0.034, f + 1.5, 2.4, 0.6, s * HALF, WHITE, 0.);
            }
            let boards = &style.signs;
            let wide = js::min(boards.width, 2.4);
            let guides = [-1., 1.].map(|v| incheon1_guide(b, st, !far, v * s * b.course.layout_sign(st.d) < 0.));
            let tall = wide * boards.tall / boards.width;
            for &t in boards.platform {
                hang_deep(b, at(t), &x, roof, [2., wide, f + 2.68, tall], guides, boards.dark, boards.deep);
            }
            for &t in boards.exit {
                hang(b, at(t), &x, roof, [1.9, 1.8, f + 2.68, 0.38], labels.exit, 0xe9c51d);
            }
            for &t in boards.led {
                hang(b, at(t), &x, roof, [1.95, 2., f + 2.7, 0.57], labels.led, 0x15171a);
            }
        }
        let middle = |u: f64| mid + u - AISLE - BLOCK / 2.;
        for k in [-1., 1.] {
            let cut = if dir * k > 0. && station_hall(&b.course, st).is_some() { hall_sill(f) } else { upper };
            access(b, &middle, AISLE + BLOCK, f, roof, upper, &line.bank(k, bank), white, &Access { open: true, ..Access::new(cut) });
        }
        if let Some(posts) = &plan.posts {
            stands.posts.extend(row.posts(posts, 0.));
        }
        let paint = super::ki1_north::island_paint(&st.stop.code).or_else(|| super::ki1_centre::island_paint(&st.stop.code));
        stands.seats.extend(furniture(b, &line, mid, [f, end], old, st.stop.code == "I132", paint));
        super::ki1_north::island(b, &st.stop.code, &line, mid, f);
        super::ki1_centre::island(b, &st.stop.code, &line, mid, f);
    }
    stands.stairs = [-bank, bank].map(|t| [at(t) - MOUTH, at(t) + MOUTH]).to_vec();
    stands
}

/// The wall across an outer road.
#[allow(clippy::too_many_arguments)]
fn outer_wall(b: &Batch, plan: &Plan, x: f64, skin: f64, a: f64, z: f64, f: f64, y: f64) {
    let (back, repeat) = if plan.wall == Wall::Tile { (SQUARE_TILE, 0.69) } else { (Mat::PAINT, 1.8) };
    let shade = tint(plan.color.unwrap_or(0xb8bab4), 0.62);
    let points = [P3(x, -0.36, 0.3), P3(x, 1.3, 0.75), P(x, 2.7), P3(x, y + 0.16, 0.55)];
    b.sweep(back, a, z, &points, shade, repeat, 2.4);
    for &(h, k, c) in plan.stripes {
        b.sweep(back, a, z, &[P(skin, f + h), P(skin, f + h + k)], tint(c, 0.62), repeat, 2.4);
    }
    if plan.wall == Wall::Tile {
        return;
    }
    // Large panels in courses of .75 m.
    for h in [0.2, 0.95, 1.7, 2.45, 3.2] {
        b.sweep(Mat::BASE, a, z, &[P(skin, h), P(skin, h + 0.014)], 0x4c524d, 1., 3.2);
    }
    for d in js::upto(a + 1.2, z, 2.4) {
        let p = |o: f64, h: f64| b.coord(d + o, skin, h);
        b.quad(Mat::BASE, p(-0.007, -0.3), p(0.007, -0.3), p(0.007, 3.9), p(-0.007, 3.9), 0x4c524d, 1.);
    }
}

/// Map frames, benches, machines and fire cabinets along the row of posts. Gives
/// the middles of the benches.
fn furniture(b: &Batch, line: &Along, mid: f64, [f, end]: [f64; 2], old: bool, dongmak: bool, paint: Option<u32>) -> Vec<[f64; 2]> {
    let mut seats = vec![];
    let at = |t: f64| line.at(t);
    for t in [-12.6, 12.6] {
        for o in [-1.32, 1.32] {
            b.box_(Mat::STEEL, at(t) + o, mid, f + 1.08, 0.07, 2.16, 0.07, 0x8b8e92);
        }
        b.box_(Mat::RUBBER, at(t), mid, f + 1.62, 0.06, 1.1, 2.57, 0x2a2c2f);
    }
    // Slatted planks on two blocks of granite; Songdo has steel legs.
    for t in [-63., -54.6, -4.2, 4.2, 54.6, 63.] {
        if js::abs(t) >= end - 3. {
            continue;
        }
        seats.push([at(t), mid]);
        b.box_(Mat::PAINT, at(t), mid, f + 0.44, 0.42, 0.08, 1.9, if old { 0x8a5f45 } else { 0xa9622f });
        for o in [-0.78, 0.78] {
            if old {
                b.box_(Mat::GRANITE, at(t) + o, mid, f + 0.2, 0.44, 0.4, 0.34, stone(0xb0aca6, 6.));
            } else {
                b.box_(Mat::STEEL, at(t) + o, mid, f + 0.2, 0.44, 0.4, 0.08, 0x8f9294);
            }
        }
    }
    for t in [-18.25, 65.75] {
        // No machine is on the photographs of Dongmak (590, 28445, 29128).
        if js::abs(t) >= end - 2. || dongmak {
            continue;
        }
        // A single machine stands .62 m before the place it is given.
        vendors(b, at(t) + 0.62, mid, f, line.at(1.) - line.at(0.), &[paint.unwrap_or(if old { 0x2f6f45 } else { 0x2f5fa8 })], false);
    }
    for t in [-0.67, 17.47] {
        if dongmak {
            // Red extinguishers on the floor beside the posts (28445).
            bottle(b, at(t + js::sign(t) * 0.14), mid, f);
            continue;
        }
        b.box_(Mat::STEEL, at(t), mid, f + 1.05, 0.5, 0.72, 0.12, 0xb9bbb9);
        // On the face away from the post behind it.
        b.box_(Mat::RED, at(t + if t < 0. { -0.066 } else { 0.066 }), mid, f + 1.22, 0.18, 0.18, 0.014, tint(0xb02020, 0.8));
    }
    seats
}

/// A platform out of use, seen without its lights.
struct Shut<'a> {
    b: &'a Batch,
    st: &'a Platform,
    a: f64,
    z: f64,
    f: f64,
    y: f64,
    plan: &'a Plan,
    line: Along,
    end: f64,
    bank: f64,
}
impl Shut<'_> {
    /// `q` points away from the platform in use.
    fn draw(&self, wall: f64, q: f64) {
        let &Self { b, st, a, z, f, y, plan, line, end, bank } = self;
        let near = wall - q * (2.48 - st.edge);
        let far = near + q * 9.;
        let back = far + q * (st.edge + 2.48);
        let mid = (near + far) / 2.;
        let roof = f + ROOF;
        let shade = tint(plan.color.unwrap_or(0xa3b39f), 0.3);
        let floor = tint(0x8c857d, 0.42);
        let grey = 0x3a3b39;
        let (l, r) = (js::min(near, far), js::max(near, far));
        let (o, e) = (js::min(wall, back), js::max(wall, back));
        b.sweep(Mat::BED, a, z, &[P(o, -0.41), P(e, -0.41)], 0x4f4e4c, 2.8, 3.2);
        let base = [P(l, -0.41), P(l, 0.37), P(l + 0.135, f - 0.15), P(r - 0.135, f - 0.15), P(r, 0.37), P(r, -0.41)];
        b.sweep(Mat::CEMENT, a, z, &base, 0x6d6c67, 2., 3.2);
        b.sweep(Mat::GRANITE, a, z, &[P(l, f - 0.16), P(l, f), P(r, f), P(r, f - 0.16)], floor, 2.12, 1.55);
        for u in [near + q * 0.79, far - q * 0.79] {
            b.sweep(Mat::BUMPS, a, z, &[P(u - 0.152, f + 0.0105), P(u + 0.152, f + 0.0105)], tint(0xcdb573, 0.42), 0.304, 2.);
        }
        b.sweep(Mat::LIGHT, a, z, &[P(l, roof), P(r, roof)], tint(0xb9bcb2, 0.16), 1., 2.1);
        for u in [l, r] {
            b.sweep(Mat::CEMENT, a, z, &[P(u, roof), P(u, y + 0.16)], grey, 2., 3.2);
        }
        b.sweep(Mat::CEMENT, a, z, &[P(o, y + 0.16), P(e, y + 0.16)], grey, 2., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(back, -0.41), P(back, y + 0.16)], shade, 1.8, 2.4);
        let skin = back - q * 0.012;
        for h in [0.95, 1.7, 2.45, 3.2] {
            b.sweep(Mat::BASE, a, z, &[P(skin, h), P(skin, h + 0.014)], 0x2c302d, 1., 3.2);
        }
        for d in [a, z] {
            b.box_(Mat::CEMENT, d, (near + back) / 2., (y - 0.41) / 2., js::abs(back - near), y + 0.41, 0.28, 0x5c5d5a);
        }
        if let Some(posts) = plan.posts {
            let x = |u: f64| mid + u;
            let side = Side { b, plan, line, x: &x, s: 1., width: 9., f, roof, end, bank, bays: bays(end, bank), inner: AISLE };
            side.posts(&Post { dim: 0.32, ..posts }, 0.);
        }
        let middle = |u: f64| mid + u - AISLE - BLOCK / 2.;
        for k in [-1., 1.] {
            let line = line.bank(k, bank);
            let kind = Access { open: true, unlit: true, ..Access::new(roof + 0.6) };
            access(b, &middle, AISLE + BLOCK, f, roof, roof + 0.6, &line, tint(0xb9b8b3, 0.4), &kind);
        }
    }
}

/// Screens along the turning road, which stay shut. The leaves and panes
/// share plain sheets of glass; the outer screens have the full detail.
#[allow(clippy::too_many_arguments)]
pub fn shut_screens(b: &Batch, a: f64, z: f64, positions: &[f64], edge: f64, s: f64, f: f64, width: f64) {
    let x = edge + s * 0.18;
    let top = f + 2.27;
    let frame = 0xe2e5e7;
    let q = x - s * 0.045;
    let line = u32::from_str_radix(&b.course.line.color[1..], 16).unwrap();
    let case = [P3(x - 0.12, top, 0.57), P(x - 0.12, top + 0.65), P(x + 0.12, top + 0.65), P(x + 0.12, top), P3(x - 0.12, top, 0.57)];
    b.sweep(Mat::BASE, a, z, &case, frame, 1., 3.2);
    for (h, k, c) in [(0., 0.19, 0x93989c), (2.19, 0.07, 0x222528)] {
        let rail = [P(q - 0.046, f + h), P(q - 0.046, f + h + k), P(q + 0.046, f + h + k), P(q + 0.046, f + h)];
        b.sweep(Mat::BASE, a, z, &rail, c, 1., 3.2);
    }
    b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.124, top + 0.068), P(x + s * 0.124, top + 0.099)], line, 1., 3.2);
    b.sweep(Mat::GLASS, a, z, &[P(q, f + 0.19), P(q, top - 0.07)], 0x95abb0, 1., 3.2);
    for k in [-1., 1.] {
        b.sweep(Mat::PAINT, a, z, &[P(q + k * 0.022, f + 1.003), P(q + k * 0.022, f + 1.043)], 0x9ebec3, 1., 3.2);
    }
    let post = |d: f64, w: f64, c: u32| {
        for k in [-1., 1.] {
            let p = |d: f64, h: f64| b.coord(d, q + k * 0.062, h);
            let (lo, hi) = (d - w / 2., d + w / 2.);
            b.quad(Mat::BASE, p(lo, f), p(hi, f), p(hi, top), p(lo, top), c, 1.);
        }
    };
    for (i, &d) in positions.iter().enumerate() {
        for o in [-1., 1.] {
            b.box_(Mat::BASE, d + o * (width * 0.5 + 0.023), x, f + 1.137, 0.235, 2.274, 0.111, frame);
        }
        post(d, 0.13, 0x1d2226);
        if let Some(&next) = positions.get(i + 1).filter(|&&next| js::truthy(next)) {
            for k in [0., 1. / 3., 2. / 3., 1.] {
                post(d + width / 2. + 0.12 + (next - d - width - 0.24) * k, 0.08, 0x9a9fa3);
            }
        }
    }
}
