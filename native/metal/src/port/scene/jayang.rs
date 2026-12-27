//! src/scene/jayang.ts
use crate::scene::open_concrete;
use super::board_sizes::hang_board;
use super::platform_details::platform_details;
use super::platform_finish::{Doors, TACTILE_TINT, Wall, doorway_marks};
use super::station_survey::station_survey;
use super::catenary::{cheongdam_suspension, supports_on};
use super::geometry::*;
use super::korean_signs::station_font;
use super::road_network::Road;
use super::signs::Signs;
use super::stations::escalator_gates::prints;
use super::stations::moving_stairs::{self, Rig, Steps};
use super::stations::jayang_mouths::{Stair, broad_mouth, hood_board};
use super::ttukseom::{jayang_ramp_rows, ttukseom_road_level};
use super::verge::verge_land;
use super::way::gap_at;
use crate::canvas::{Align, Baseline, Font, Ink, Pen, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Side, WEB_LOOK, mat};
use crate::texture::{Filter, Format, Texture, Wrap};
use std::sync::{Arc, LazyLock};

const TEAL: u32 = 0x408388;
const WINDOW_BLUE: u32 = 0x476673;
const SILVER: u32 = 0xb8b9af;
const PIPE: u32 = 0xa19c90;
const FASCIA: u32 = 0x51a7be;
const PILLAR: u32 = 0x9cc8b0;
const FOOT: u32 = 0x31bda7;
const HANDRAIL: u32 = 0xbac3bf;
const ROOF_TRUSS: Mat = mat("Jayang roof truss");
/// One bay of a tubular truss seen from the side: two chords and a pair of
/// braces. Clear between them.
fn lattice(b: &Batch) {
    if b.kit.has(ROOF_TRUSS) {
        return;
    }
    const SIZE: usize = 64;
    let size = SIZE as f64;
    let mut rgba = vec![255; SIZE * SIZE * 4];
    for i in 0..SIZE {
        for j in 0..SIZE {
            let (u, v) = ((j as f64 + 0.5) / size, (i as f64 + 0.5) / size);
            let chord = js::min(v, 1. - v) - 0.13;
            let brace = js::abs(js::abs(2. * u - 1.) - v) / js::sqrt(5.) * 2. - 0.1;
            rgba[(i * SIZE + j) * 4 + 3] = (255. * js::max(0., js::min(1., 0.5 - js::min(chord, brace) * size / 2.))) as u8;
        }
    }
    let map = Texture {
        wrap: [Wrap::Repeat, Wrap::Clamp],
        mag: Filter::Linear,
        min: Filter::LinearMipLinear,
        mipmaps: true,
        anisotropy: 4.,
        ..Texture::pixels(rgba, SIZE as u32, SIZE as u32, Format::Rgba8)
    };
    let material = Material { map: Some(Arc::new(map)), alpha_test: 0.36, roughness: 0.7, side: Side::Double, ..Material::standard() };
    b.kit.set("Jayang roof truss", material);
}

// The name and neighbouring stations wrap round the column. Keep the
// lettering UVs uniform along the arc and the backing clear of the sleeve.
fn plate(width: f64, height: f64, radius: f64) -> Arc<Geometry> {
    let bend = |p: &mut Vector3| {
        let a = p.x / radius;
        *p = v3(js::sin(a) * radius, p.y, js::cos(a) * radius);
    };
    Arc::new(PlaneGeometry(&[width, height, 12., 1.]).map(bend).compute_vertex_normals().bound())
}
static NAME_PLATE: LazyLock<Arc<Geometry>> = LazyLock::new(|| plate(0.9, 1.2, 0.701));
static BACK_PLATE: LazyLock<Arc<Geometry>> = LazyLock::new(|| plate(0.945, 1.249, 0.691));
// Turquoise entrance totem with yellow cap from the February 2024
// photograph of exit 1. The park entrances use the same family here.
fn entrance_sign(b: &Batch, n: usize) -> Mat {
    let name = format!("Jayang entrance {n}");
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(128., 704., |p, w, h| totem(p, n, w, h))), 0.85);
    }
    b.own_sign(key);
    key
}
pub(super) fn totem(p: &Pen, n: usize, w: f64, h: f64) {
    const INK: Ink = css("#182637");
    const PALE: Ink = css("#f4efe0");
    p.set_fill_style(css("#14697f"));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css("#ffbe29"));
    p.fill_rect(0., 0., w, 120.);
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    let label = |s: &str, y: f64, size: f64, color: Ink| {
        p.set_fill_style(color);
        p.set_font(Font::new(station_font(false, s), 700, size));
        p.fill_text(s, w / 2., y, w - 12.);
    };
    label(&n.to_string(), 46., 82., INK);
    label("출입구", 98., 23., INK);
    p.set_fill_style(css("#708015"));
    p.begin_path();
    p.arc(64., 186., 39., 0., PI * 2.);
    p.fill();
    label("728", 188., 36., PALE);
    for (i, s) in ["자", "양", "역"].into_iter().enumerate() {
        label(s, 304. + 107. * i as f64, 76., PALE);
    }
    label("Jayang", 610., 30., PALE);
    label("뚝섬한강공원", 662., 21., PALE);
}

/// The brick paving before exit 1: from and to along the line, then across it.
const BRICK: [f64; 4] = [-69., -44., 5., 25.];
/// The same in metres of the course.
pub fn jayang_brick(c: &Course, st: &Platform) -> [f64; 4] {
    let [a, z, u, v] = BRICK;
    let mid = gap_at(c, st.d) / 2.;
    [st.d + c.dir * a, st.d + c.dir * z, mid + c.dir * u, mid + c.dir * v]
}

// OSM 946455007, 946455008/9. Along the line, positive t points toward
// Cheongdam Bridge. Across the line, positive u points toward exit 2.
// The two navigable axes diverge slightly, so anchor the platform to the
// active rails and the riverside link to its surveyed footprint instead.
pub fn jayang_station(b: &Batch, st: &Platform, labels: &Signs, f: f64, gap: f64) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let dir = b.course.dir;
    let h = st.half;
    let edge = gap / 2. + st.edge;
    let at = |t: f64| st.d + dir * t;
    let q = |u: f64| gap / 2. + dir * u;
    let point = |t: f64, u: f64, y: f64| b.coord(at(t), q(u), y);
    let land = verge_land(&b.course);
    let surface = land.as_ref().and_then(|l| l.ground.as_ref());
    let ground = |t: f64, u: f64| {
        let p = point(t, u, 0.);
        surface.map_or_else(|| st.ground.unwrap_or(14.), |g| g(p.x, p.z)) - p.y
    };
    let box_ = |mat: Mat, t: f64, u: f64, y: f64, w: f64, height: f64, l: f64, color: u32| b.box_(mat, at(t), q(u), y, w, height, l, color);
    let post = |mat: Mat, t: f64, u: f64, lo: f64, hi: f64, r: f64, color: u32| b.pole(mat, at(t), q(u), (hi + lo) / 2., r, hi - lo, color);
    let strip = |mat: Mat, t0: f64, t1: f64, profile: &[ProfilePoint], color: Shade, tile: f64, step: f64| {
        let mut pts: Vec<_> = profile.iter().map(|&[x, y, v]| [q(x), y, v]).collect();
        if dir < 0. {
            pts.reverse();
        }
        b.sweep(mat, js::min(at(t0), at(t1)), js::max(at(t0), at(t1)), &pts, color, tile, step);
    };
    // The transverse beams carry two separate decks over Gangbyeonbuk-ro.
    // Leave the full width of the road clear between the north and south halls.
    let slab = |a: f64, z: f64, left: f64, right: f64, y: f64, height: f64| {
        strip(Mat::CEMENT, a, z, &[P(left, y), P(left, y - height), P(right, y - height), P(right, y)], 0xa7a396.into(), 2.3, 4.);
        strip(Mat::CEMENT, a, z, &[P(left, y), P(right, y)], 0x99978e.into(), 2.3, 4.);
    };
    slab(-h, h, -edge, edge, -0.416, 1.2);
    let stair_openings = [[-65., -50.], [48., 63.]];
    let hall_floor = 22. - b.frame(st.d).y;
    for side in [-1., 1.] {
        let x = |r: f64| side * r;
        let limit = if side == 1. { 10.47 } else { 13.87 };
        let outside = if side == 1. { 10.83 } else { 13.96 };
        let back = limit - 0.09;
        let column = x(7.35);
        let active = side * dir == st.side;
        let stair = if side == 1. { 9.18 } else { 10.2 };
        let toe = stair - 1.12;
        let heel = stair + 1.12;
        let pave = |a: f64, z: f64, l: f64, r: f64| {
            let lo = if side < 0. { -r } else { l };
            let hi = if side < 0. { -l } else { r };
            slab(a, z, lo, hi, f - 0.155, f + 1.385);
            strip(Mat::GRANITE, a, z, &[P(lo, f - 0.16), P(lo, f), P(hi, f), P(hi, f - 0.16)], tint(survey.floor.unwrap_or(0xe8ecf5), 4.25).into(), 1.89, 4.);
        };
        // A separate staircase at each end of each platform. The two pairs
        // descend into independent concourses, with no room above the wires.
        let mut t0 = -h;
        for [a, z] in stair_openings {
            pave(t0, a, edge, outside);
            pave(a, z, edge, toe);
            pave(a, z, heel, outside);
            // The south west stair runs back over the exit 3 flight, landing
            // on the solid concourse north of the opening in its floor.
            let down = if a < 0. || side < 0. { -1. } else { 1. };
            let start = if down < 0. { z } else { a };
            box_(Mat::RIBS, start - down * 0.34, x((edge + 2.04 + stair) / 2.), f + 0.0045, stair - edge - 2.04, 0.009, 0.31, 0xe7bd61);
            let count = 42.;
            let rise = (f - hall_floor) / count;
            for i in js::range(0., count) {
                let t = start + down * ((i + 0.5) * 0.31 + js::floor(i / 14.) * 0.99);
                let y = f - (i + 1.) * rise;
                let extra = if i % 14. == 13. && i < count - 1. { 0.99 } else { 0. };
                box_(Mat::BASE, t + down * extra / 2., x(stair), y - 0.155, 2.25, 0.31, 0.318 + extra, 0xbcb9b1);
            }
            for xx in [toe, heel] {
                box_(Mat::GLASS, (a + z) / 2., x(xx), f + 0.55, 0.052, 1.04, z - a, 0x8ac5b9);
                box_(Mat::STEEL, (a + z) / 2., x(xx), f + 1.09, 0.073, 0.07, z - a, HANDRAIL);
                for i in js::range_to(0., 10.) {
                    box_(Mat::STEEL, a + i * 1.5, x(xx), f + 0.54, 0.052, 1.08, 0.052, HANDRAIL);
                }
                let rail = x(xx + (if xx == toe { 0.075 } else { -0.075 }));
                for flight in js::range(0., 3.) {
                    let a = start + down * flight * 5.33;
                    let y = f + 0.9 - flight * 14. * rise;
                    let z = a + down * 4.34;
                    let low = point(z, rail, y - 14. * rise);
                    let wall = |t: f64, h: f64| point(t, x(xx), h);
                    b.quad(Mat::TILE, wall(a, f), wall(z, f), wall(z, y - 14. * rise - 1.4), wall(a, y - 1.4), 0xadc8c3, 1.);
                    b.rod(Mat::STEEL, point(a, rail, y), low, 0.033, HANDRAIL, 0.);
                    if flight != 2. {
                        b.rod(Mat::STEEL, low, point(z + down * 0.99, rail, y - 14. * rise), 0.033, HANDRAIL, 0.);
                        let height = f - y + 14. * rise + 1.4;
                        box_(Mat::TILE, z + down * 0.495, x(xx), f - height / 2., 0.074, height, 0.99, 0xadc8c3);
                    }
                }
            }
            let end = start + down * 15.;
            box_(Mat::STEEL, end, x(stair), f + 1.09, 2.31, 0.07, 0.073, HANDRAIL);
            box_(Mat::GLASS, end, x(stair), f + 0.55, 2.22, 1.04, 0.052, 0x83c0bc);
            t0 = z;
        }
        pave(t0, h, edge, outside);
        // The yellow tactile path turns to each stair head. Short red boarding
        // tiles mark the actual door positions rather than a regular metre grid.
        let tactile = |u: f64, w: f64, mat: Mat, color: Shade, y: f64| {
            let centre = x(u);
            strip(mat, -h, h, &[P(centre - w / 2., y), P(centre + w / 2., y)], color, 0.3, 4.);
        };
        tactile(edge + 0.62, 0.30, open_concrete::tactile(b, Mat::BUMPS, true), tint(0xdceaff, 1.27).into(), f + 0.0105);
        tactile(edge + 2.04, 0.31, open_concrete::tactile(b, Mat::RIBS, true), tint(0xdceaff, 1.24).into(), f + 0.0105);
        tactile(edge + 0.12, 0.22, Mat::BASE, 0x55585c.into(), f + 0.008);
        let reflection = x(edge + 1.36);
        strip(Mat::REFLECTION, -h, h, &[P(reflection - 0.53, f + 0.024), P(reflection + 0.53, f + 0.024)], 0xe5fffa.into(), 1.06, 4.);
        let train = &b.course.line.train;
        if !WEB_LOOK {
            // Red studs with a dark arrow at both ends and one in the middle (36482, 28567).
            let doors: Vec<f64> = js::range(0., train.count)
                .flat_map(|j| train.doors.iter().map(move |door| at(dir * (b.course.half_train - (j + 0.5) * train.length - door))))
                .collect();
            doorway_marks(b, &doors, q(x(edge)), side * dir, f, js::max(1.96, train.door_width + 0.44), f + 4.5, Doors::Studs, false, color(TACTILE_TINT), false, None, None, true);
        }
        for j in js::range(0., if WEB_LOOK { train.count } else { 0. }) {
            for &door in &train.doors {
                let t = dir * (b.course.half_train - (j + 0.5) * train.length - door);
                let base = x(edge + 0.62);
                strip(
                    Mat::BUMPS,
                    t - 0.68,
                    t + 0.68,
                    &[P(base - 0.15, f + 0.018), P(base + 0.15, f + 0.018)],
                    tint(0x582bff, 5.).into(),
                    0.3,
                    4.,
                );
                let mark = |dt: f64, lateral: f64| point(t + dt, base + x(lateral), f + 0.023);
                b.quad(Mat::BASE, mark(-0.107, 0.123), mark(0.107, 0.123), mark(0.009, -0.079), mark(-0.009, -0.079), 0x36363a, 1.);
            }
        }
        for t in [-h, h] {
            let mid = x((edge + limit) / 2.);
            box_(Mat::PAINT, t, mid, f + 0.51, limit - edge, 0.98, 0.136, 0xb0d4ca);
            box_(Mat::GLASS, t, mid, f + 1.96, limit - edge, 1.91, 0.026, 0x78a6b8);
            for y in [f + 0.98, f + 2.92] {
                box_(Mat::PAINT, t, mid, y, limit - edge, 0.091, 0.09, TEAL);
            }
            for r in js::upto(edge, limit + 0.12, 1.27) {
                box_(Mat::PAINT, t, x(r), f + 1.97, 0.079, 2.05, 0.12, TEAL);
            }
        }
        // White ribbed barrel roof above a teal double-chord lattice, as in
        // the 2020 and February 2024 views of the Jangam platform.
        let girder = survey.beam.unwrap_or(TEAL);
        let roof = platform_details(&b.course.line.code, &st.stop.code, -side);
        let rib = |i: f64| [x(6.86 + (limit - 6.86) * js::sin(i * HALF / 6.)), 4.54 + 2.19 * js::cos(i * HALF / 6.)];
        let mut vault = vec![P(x(3.55), 6.73)];
        for i in js::range_to(0., 6.) {
            let [u, y] = rib(i);
            vault.push(P(u, y));
            strip(
                Mat::PAINT,
                -h,
                h,
                &[P(u - 0.058, y - 0.09), P(u - 0.058, y + 0.05), P(u + 0.058, y + 0.05), P(u + 0.058, y - 0.09)],
                girder.into(),
                1.,
                4.,
            );
        }
        strip(Mat::PAINT, -h, h, &vault, roof.ceiling.or(survey.ceiling).unwrap_or(0x729fa0).into(), 1., 4.);
        strip(Mat::BASE, -h, h, &vault.iter().map(|&[u, y, _]| P(u, y + 0.08)).collect::<Vec<_>>(), 0xd2d3cc.into(), 1., 4.);
        for t in js::upto(-h, h, 2.9) {
            let seam = |i: usize, offset: f64| point(t + offset, vault[i][0], vault[i][1] + 0.094);
            for i in 1..vault.len() {
                b.quad(Mat::PAINT, seam(i - 1, 0.), seam(i, 0.), seam(i, 0.054), seam(i - 1, 0.054), 0xa1acac, 1.);
            }
        }
        // Orange skylights alternate between two rows of the vault.
        for j in js::range_to(0., 2. * h / 2.5 - 1.) {
            let t = -h + 2.5 * j;
            let i = if j % 2. == 0. { 3 } else { 4 };
            let ([u, y, _], [v, z, _]) = (vault[i], vault[i + 1]);
            let corners = [point(t + 0.3, u, y - 0.03), point(t + 2.2, u, y - 0.03), point(t + 2.2, v, z - 0.03), point(t + 0.3, v, z - 0.03)];
            b.quad(Mat::PAINT, corners[0], corners[1], corners[2], corners[3], 0xffa566, 1.);
        }
        for u in [3.75, 5.88] {
            box_(Mat::PAINT, 0., x(u), 6.44, 0.18, 0.46, 2. * h, girder);
        }
        // Light trusses 2.5 m apart carry the vault. Chords and web are a
        // cut-out strip, so that the close spacing does not cost triangles.
        // The thin lower flange gives them a width from below.
        lattice(b);
        let frames = js::round(2. * h / 2.5);
        let mut line = vec![[x(3.55), 6.73, x(3.55), 6.42]];
        for i in js::range_to(0., 6.) {
            let [u, y] = rib(i);
            line.push([u, y, u - x(0.31 * i / 6.), y - 0.31]);
        }
        for j in js::range_to(0., frames) {
            let t = -h + 2. * h * j / frames;
            for pair in line.windows(2) {
                let ([u0, y0, v0, z0], [u1, y1, v1, z1]) = (pair[0], pair[1]);
                b.quad(ROOF_TRUSS, point(t, v0, z0), point(t, v1, z1), point(t, u1, y1), point(t, u0, y0), girder, 0.31);
                let flange = |e: f64, v: f64, z: f64| point(t + e, v, z);
                b.quad(Mat::PAINT, flange(-0.045, v0, z0), flange(-0.045, v1, z1), flange(0.045, v1, z1), flange(0.045, v0, z0), girder, 1.);
            }
        }
        // Blue spandrel panels, transoms and the continuous clerestory.
        box_(Mat::BASE, 0., x(back), f + 0.51, 0.12, 1.02, 2. * h, 0xb4d2d3);
        let tiles = [P(x(back - 0.066), f + 0.02), P(x(back - 0.066), f + 1.02)];
        strip(Wall::Square.material(), -h, h, &tiles, 0xc4e0e0.into(), Wall::Square.pitch(), 10.);
        box_(Mat::GLASS, 0., x(back), 3.21, 0.042, 2.14, 2. * h, 0x7eb0b5);
        for y in [2.13, 3.68, 4.32] {
            box_(Mat::PAINT, 0., x(back), y, 0.188, 0.088, 2. * h, TEAL);
        }
        box_(Mat::PAINT, 0., x(back), 4.47, 0.18, 0.26, 2. * h, TEAL);
        for i in js::through(-85., 85., 2.) {
            box_(Mat::PAINT, i, x(back), 3.21, 0.166, 2.23, 0.058, TEAL);
        }
        // Longitudinal roof girder with paired braces at the end columns.
        box_(Mat::PAINT, 0., column, 6.29, 0.23, 0.22, 2. * h, TEAL);
        for i in js::range_to(-8., 8.) {
            let t = i * 10.;
            let d = at(t);
            // Rounded column, darker lower sleeve and the pale stripe between.
            post(Mat::PAINT, t, column, f, 5.91, 0.666, survey.post_color.unwrap_or(PILLAR));
            post(Mat::BASE, t, column, f, f + 0.065, 0.683, 0x293439);
            post(Mat::PAINT, t, column, f + 0.06, f + 0.93, 0.675, survey.base.unwrap_or(FOOT));
            post(Mat::BASE, t, column, f + 0.93, f + 1.044, 0.674, 0xd6dbcb);
            post(Mat::BASE, t, column, 5.76, 6.21, 0.84, survey.post_color.unwrap_or(PILLAR));
            box_(Mat::BASE, t, x(5.32), 6.11, 5.01, 0.47, 0.51, 0x979892);
            box_(Mat::PAINT, t, x(6.31), 5.16, 0.159, 0.155, 8.76, 0x354846);
            box_(Mat::LAMP, t, x(6.31), 5.074, 0.125, 0.027, 8.72, 0xe3fff1);
            // Drop lights on the column collars, plus the short transverse
            // shades and conduits visible in the platform photographs.
            for k in [-1., 1.] {
                if js::abs(i) == 8. {
                    b.rod(Mat::PAINT, point(t + k * 0.25, column, 5.19), point(t + k * 2.1, column, 6.24), 0.081, TEAL, 0.15);
                }
                box_(Mat::BASE, t + k * 0.66, column, 4.73, 0.24, 0.153, 0.432, 0x56605d);
                box_(Mat::LAMP, t + k * 0.66, column, 4.65, 0.187, 0.024, 0.34, 0xffecd6);
            }
            box_(Mat::PAINT, t, x(6.79), 5.393, 1.16, 0.115, 0.24, 0x446966);
            box_(Mat::BASE, t, x(6.31), 5.259, 0.146, 0.39, 0.139, TEAL);
            if i % 2. == 0. {
                let yaw = -side * dir * HALF;
                let sign = if active { labels.pole } else { labels.far_pole };
                b.place_r(&BACK_PLATE, Mat::RUBBER, d, q(column), f + 1.55, 1., 1., 1., 0x292f2f, yaw, 0., 0.);
                b.place_r(&NAME_PLATE, sign, d, q(column), f + 1.55, 1., 1., 1., 0xffffff, yaw, 0., 0.);
                box_(Mat::BASE, t, x(6.743), 4.39, 0.27, 0.35, 0.18, 0x435154);
                box_(Mat::RUBBER, t, x(6.596), 4.39, 0.04, 0.29, 0.126, 0x1f292e);
            }
            if js::abs(i) > 4. && js::abs(i) < 7. {
                continue;
            }
            if i == -3. || i == 3. {
                box_(Mat::BASE, t - 2.5, x(back - 0.1), f + 1.48, 0.123, 1.62, 2.62, 0x405050);
                b.face(labels.map, at(t - 2.5), q(x(back - 0.173)), f + 1.48, 2.54, 0.635, -side * dir * HALF, WHITE, 0.);
                box_(Mat::PAINT, t - 2.5, x(back - 0.21), f + 0.457, 0.197, 0.914, 0.467, 0xa63a30);
                box_(Mat::BASE, t - 2.5, x(back - 0.32), f + 0.607, 0.024, 0.148, 0.257, 0xeae9dc);
            }
            if i % 3. == 0. {
                for y in [f + 0.47, f + 0.78] {
                    box_(Mat::BASE, t + 3., x(back - 0.415), y, if y == f + 0.47 { 0.506 } else { 0.075 }, 0.142, 2.68, 0xb38057);
                }
                for k in [-1., 1.] {
                    box_(Mat::STEEL, t + 3. + k * 0.97, x(back - 0.42), f + 0.201, 0.42, 0.41, 0.092, SILVER);
                }
            }
            let exit = js::abs(i) == 4.;
            let led = i == -2. || i == 2.;
            if !exit && !led && i % 3. != 0. {
                continue;
            }
            if led {
                hang_board(b, st, labels.led, at(t + 1.7), q(x(5.44)), f, 6.7, 0.);
                continue;
            }
            let panel = if exit {
                if t > 0. { labels.far_exit } else { labels.exit }
            } else if active {
                labels.platform
            } else {
                labels.far_platform.unwrap_or(labels.platform)
            };
            let u = x(5.44);
            let y = 4.095;
            let w = 2.71;
            let height = if exit { 0.655 } else { 0.544 };
            box_(Mat::BASE, t + 1.7, u, y, w + 0.096, height + 0.077, 0.14, 0x344343);
            for k in [-1., 1.] {
                box_(Mat::STEEL, t + 1.7, u + k * 0.99, (y + 6.7) / 2., 0.042, 6.7 - y, 0.042, SILVER);
                b.face(panel, at(t + 1.7) + k * 0.073, q(u), y, w, height, if k > 0. { PI } else { 0. }, WHITE, 0.);
            }
        }
    }
    // Continuous shadowed ceiling over both tracks, suspended catenary.
    box_(Mat::BASE, 0., 0., 6.949, 8.37, 0.414, 2. * h, 0x646862);
    ramp_girders(b, st, gap);
    for t in js::through(-h, h, 5.) {
        box_(Mat::PAINT, t, 0., 6.59, 7.51, 0.235, 0.23, 0x48615f);
        if t % 10. == 0. {
            box_(Mat::BASE, t, 0., 6.197, 6.36, 0.32, 0.56, 0x959794);
        }
    }
    supports_on(&b.course, st.d - h, st.d + h, |d, _| {
        b.box_(Mat::STEEL, d, gap / 2., 6.419, 7.46, 0.19, 0.29, 0x859695);
        for axis in [0., gap] {
            b.box_(Mat::PAINT, d, axis, 6.593, 0.143, 0.36, 0.149, 0x768780);
            cheongdam_suspension(b, d, axis, if axis == 0. { -1. } else { 1. }, 6.407);
        }
    });
    // The two short blue-glazed buildings are below the tracks, not above
    // them. Their intermediate floor meets the gallery deck at about 22 m.
    // Building setbacks, mullions and landings are estimated from the April
    // 2024 east entrance and April 2026 plaza photographs.
    for north in [true, false] {
        let a = if north { -h } else { 24. };
        let z = if north { -21. } else { h };
        let t = (a + z) / 2.;
        let l = z - a;
        let left = -14.;
        let right = if north { 14.73 } else { 10.87 };
        let mid = (left + right) / 2.;
        let concourse = |start: f64, end: f64, lo: f64, hi: f64| {
            slab(start, end, lo, hi, hall_floor, 0.83);
            strip(Mat::BASE, start, end, &[P(lo, hall_floor + 0.012), P(hi, hall_floor + 0.012)], 0xc2c0b1.into(), 1., 4.);
        };
        if north {
            concourse(a, z, left, right);
        } else {
            // Exit 3 climbs beneath the west platform. Its flight passes
            // through this floor, between the outer wall and the pier row.
            concourse(a, 55., left, right);
            concourse(55., 76.4, left, -13.37);
            concourse(55., 76.4, -9.03, right);
            concourse(76.4, z, left, right);
            for u in [-13.37, -9.03] {
                box_(Mat::GLASS, 65.7, u, hall_floor + 0.54, 0.06, 1.08, 21.4, 0x82b4be);
                box_(Mat::STEEL, 65.7, u, hall_floor + 1.09, 0.08, 0.08, 21.4, HANDRAIL);
            }
        }
        for s in [-1., 1.] {
            let wall = if s < 0. { left } else { right };
            let face = q(wall + s * 0.226);
            let window_y = hall_floor + 1.56;
            // The final metres of the south hall already lie on the curve.
            // Follow the deck there, or the slab breaks through the facade.
            let skin = |mat: Mat, y: f64, depth: f64, height: f64, color: u32| {
                let lo = wall - s * depth * 0.5;
                let hi = wall + s * depth * 0.5;
                let top = y + height * 0.5;
                let bottom = y - height * 0.5;
                strip(mat, a, z, &[P(lo, bottom), P(hi, bottom), P(hi, top), P(lo, top), P(lo, bottom)], color.into(), 1., 7.);
            };
            skin(Mat::PAINT, window_y, 0.183, 1.93, WINDOW_BLUE);
            skin(Mat::PAINT, hall_floor - 0.159, 0.218, 1.50, FASCIA);
            skin(Mat::PAINT, 0.02, 0.228, 7.22, FASCIA);
            skin(Mat::BASE, 3.961, 0.224, 0.65, WINDOW_BLUE);
            // Recessed upper windows and the aluminium mullion courses.
            for j in js::upto(0., l, 1.79) {
                box_(Mat::PAINT, a + j, wall + s * 0.119, 3.961, 0.069, 0.652, 0.049, 0x8fabb5);
            }
            for y in [hall_floor - 0.94, hall_floor + 0.632, hall_floor + 2.48, -1.63, 0.48, 3.64, 4.29] {
                // Round pipes stand off the panels (#23811, #24673).
                let (r, x) = (0.15, wall + s * 0.2);
                let ring: Vec<_> = (0..=10).map(|i| f64::from(i) * PI / 5.).map(|t| P(x + r * js::cos(t), y + r * js::sin(t))).collect();
                strip(Mat::STEEL, a, z, &ring, PIPE.into(), 1., 7.);
            }
            let n = js::ceil(l / 1.79);
            for j in js::range(0., n) {
                let m = a + j * l / n;
                box_(Mat::BASE, m, wall + s * 0.105, window_y, 0.049, 1.84, 0.056, SILVER);
                box_(Mat::BASE, m, wall + s * 0.102, 0.02, 0.027, 7.1, 0.025, 0x4e8999);
                if j % 3. == 0. {
                    box_(Mat::PAINT, m, wall + s * 0.107, window_y + 0.73, 0.033, 0.189, 1.626, 0x96b5c9);
                }
            }
            // The sign is mounted on the plaza-facing outer wall.
            let centre = if north { -49. } else { 62.4 };
            b.face(labels.exterior, at(centre), face, -0.576, 23.7, 4.74, s * dir * HALF, WHITE, 0.);
            let outer = if s < 0. { -13.78 } else { 10.52 };
            if js::abs(wall - outer) > 0.27 {
                let overhang = (wall + outer) / 2.;
                let width = js::abs(wall - outer);
                box_(Mat::PAINT, t, overhang, 4.45, width + 0.33, 0.143, l, 0xb8d3cf);
                box_(Mat::BASE, t, overhang, hall_floor + 3.43, width + 0.18, 0.46, l, SILVER);
                for j in js::upto(0., l, 5.) {
                    box_(Mat::PAINT, a + j, overhang, 4.194, width, 0.35, 0.28, 0x94adae);
                }
            }
        }
        for tt in [a, z] {
            box_(Mat::PAINT, tt, mid, hall_floor + 1.56, right - left, 1.91, 0.177, WINDOW_BLUE);
            box_(Mat::PAINT, tt, mid, hall_floor - 0.158, right - left, 1.50, 0.211, FASCIA);
            box_(Mat::PAINT, tt, mid, (hall_floor + 1.21) / 2., right - left, -1.27 - hall_floor - 2.49, 0.168, FASCIA);
            for u in js::upto(left, right, 1.86) {
                box_(Mat::STEEL, tt, u, hall_floor + 1.6, 0.052, 1.96, 0.21, SILVER);
            }
            for y in [hall_floor - 0.93, hall_floor + 0.58, hall_floor + 2.49, -1.45] {
                box_(Mat::BASE, tt, mid, y, right - left, 0.13, 0.26, SILVER);
            }
        }
        // The park access road crosses under the south hall at t=38–42.
        for tt in if north { [-79., -57., -35., -21.] } else { [24., 47., 65., 82.] } {
            let beam_start = if tt == 65. { -9.03 } else { left + 0.4 };
            box_(Mat::CEMENT, tt, (beam_start + right - 0.4) / 2., hall_floor - 1.27, right - beam_start - 0.4, 1.12, 2.01, 0x929187);
            for u in [if tt == 65. { -7.75 } else { -9.24 }, 7.92] {
                let y = ground(tt, u);
                post(Mat::COLUMN, tt, u, y - 0.72, hall_floor - 1.47, 0.914, 0xc0c0b8);
                post(Mat::CEMENT, tt, u, hall_floor - 2.2, hall_floor - 1.58, 1.045, 0xbcb7ac);
                // Support the rail beams above the concourse between stair openings.
                if js::abs(tt) < 48. || js::abs(tt) > 65. {
                    post(Mat::COLUMN, tt, u, hall_floor, -1.3, 0.61, 0xc1c4be);
                }
            }
        }
    }
    super::stations::k7_river::jayang(b, st, f, gap, hall_floor);
    // Exposed gap over the expressway, with beams bearing on the halls.
    for u in [-10.1, -6.27, -2.1, 2.1, 6.27, 9.87] {
        box_(Mat::BASE, 1.5, u, -2.34, 0.47, 1.68, 45.3, 0x6c746f);
        box_(Mat::PAINT, 1.5, u, -3.12, 0.88, 0.152, 45.32, 0x626e68);
    }
    // OSM entrance nodes 3401325743–46. Different gradients on the park
    // and street sides follow the sampled terrain beneath the first tread.
    let stairs = |n: f64, start: f64, u: f64, end: f64, v: f64, width: f64| {
        let elevation = ground(start, u) + 0.12;
        let dx = v - u;
        let dt = end - start;
        let run = js::hypot(&[dx, dt]);
        let rise = hall_floor - elevation;
        let count = js::max(4., js::ceil(rise / 0.175));
        let flights = if n == 1. { 2. } else { 4. };
        let clear = 1.28;
        let step = (run - (flights - 1.) * clear) / count;
        let landing = if n == 1. || n == 2. { 4.4 } else { 0. };
        let at_point = |l: f64, q: f64, y: f64| point(start + (dt * l - dx * q) / run, u + (dx * l + dt * q) / run, y);
        let yaw = -js::atan2(dx, dt);
        let block = |mat: Mat, l: f64, lateral: f64, y: f64, w: f64, h: f64, len: f64, color: u32| {
            let t = start + (dt * l - dx * lateral) / run;
            let u0 = u + (dx * l + dt * lateral) / run;
            b.box_r(mat, at(t), q(u0), y, w, h, len, color, yaw, 0., 0.);
        };
        let flight = |i: f64| js::floor(i * flights / count);
        let offset = |i: f64| step * i + js::min(flights - 1., flight(i)) * clear;
        let level = |i: f64| elevation + rise * i / count;
        for i in js::range(0., count) {
            let l = offset(i);
            let len = offset(i + 1.) - l;
            let centre = if n == 1. { 2.08 } else { width };
            block(Mat::BASE, l + len / 2., 0., level(i + 1.) - 0.238, centre, 0.478, len + 0.03, 0x908f87);
            block(Mat::BASE, l + 0.035, 0., level(i + 1.), centre, 0.025, 0.053, 0xd0c9ba);
            if n == 1. {
                for s in [-1., 1.] {
                    block(Mat::BASE, run * (i + 0.5) / count, s * 1.867, level(i + 1.) - 0.5, 1.66, 0.478, run / count + 0.04, 0x454847);
                }
            }
        }
        // The boards face down the stairs.
        let turn = -js::atan2(dx * dir, dt * dir);
        let board = |key: Mat, l: f64, lateral: f64, y: f64, w: f64, h: f64| {
            let t = start + (dt * l - dx * lateral) / run;
            b.face(key, at(t), q(u + (dx * l + dt * lateral) / run), y, w, h, turn, WHITE, 0.);
        };
        let mouth = Stair { at: &at_point, block: &block, board: &board, width };
        if n == 1. {
            broad_mouth(b, &mouth, elevation);
        }
        let sides = [-1., 1.];
        let frame = |l: f64, y: f64, j: f64| {
            let angle = j * PI / 8.;
            at_point(l, js::cos(angle) * width * 0.54, y + 3.18 + js::sin(angle) * 0.91)
        };
        for k in js::range(0., flights) {
            let i = js::ceil(k * count / flights);
            let j = js::ceil((k + 1.) * count / flights);
            let p = offset(i);
            let d = offset(j);
            let e = d - (if k == flights - 1. { 0. } else { clear });
            for s in sides {
                let side = s * (width / 2. - 0.05);
                let start = at_point(p, side, level(i));
                let finish = at_point(e, side, level(j));
                for h in [-0.19, 0.49] {
                    let height = v3(0., h, 0.);
                    b.rod(Mat::PAINT, *start.clone().add(height), *finish.clone().add(height), 0.133, 0xaac8d4, 0.185);
                }
                let y0 = level(i);
                let y1 = level(j);
                b.quad(
                    Mat::BASE,
                    at_point(p, side, y0 - 0.46),
                    at_point(e, side, y1 - 0.46),
                    at_point(e, side, y1 + 1.04),
                    at_point(p, side, y0 + 1.04),
                    0xb2d4de,
                    1.,
                );
                b.rod(Mat::STEEL, at_point(p, side, y0 + 1.084), at_point(e, side, y1 + 1.084), 0.051, HANDRAIL, 0.);
                if e < d {
                    block(Mat::PAINT, (d + e) / 2., side, y1 + 0.278, 0.143, 1.52, d - e, 0xa9cdd7);
                }
                if n == 1. {
                    // The neighbourhood entrance has a central staircase flanked
                    // by two escalators. The balustrades follow a continuous slope.
                    let x = s * 1.04;
                    if k == 0. {
                        let climb = |t: f64, q: f64, h: f64| at_point(t, q, elevation + h);
                        let edges = [s * 1.21, s * 2.49];
                        Rig { b, at: &climb }.escalators(&Steps::over(run, rise, false), &[s * 1.85], 1.14, &edges, moving_stairs::Side::Tint(0x2f6a5c));
                        prints(&Rig { b, at: &climb }, &[s * 1.85], 1.4);
                        {
                            let r = x;
                            b.quad(
                                Mat::GLASS,
                                at_point(0., r, elevation),
                                at_point(run, r, hall_floor),
                                at_point(run, r, hall_floor + 0.98),
                                at_point(0., r, elevation + 0.98),
                                0x052425,
                                1.,
                            );
                            b.rod(Mat::RUBBER, at_point(0., r, elevation + 1.), at_point(run, r, hall_floor + 1.), 0.076, 0x172226, 0.);
                        }
                    }
                }
            }
            if e < d {
                let t = start + dt * e / run;
                let x = u + dx * e / run;
                post(Mat::COLUMN, t, x, ground(t, x) - 0.59, level(j) - 0.28, 0.51, 0xb9b7b0);
            }
            if n == 3. || (n != 1. && k == 0.) {
                continue;
            }
            if n != 1. && k == 1. {
                hood_board(b, &mouth, &js::string(n), p, level(i));
            }
            // Blue curved hoods, independent of the passenger doors.
            for arc in js::range(0., 8.) {
                b.quad(
                    Mat::PAINT,
                    frame(p, level(i), arc),
                    frame(e, level(j), arc),
                    frame(e, level(j), arc + 1.),
                    frame(p, level(i), arc + 1.),
                    0x69a7b5,
                    1.,
                );
                b.rod(Mat::BASE, frame(p, level(i), arc), frame(p, level(i), arc + 1.), 0.071, 0xa1cccd, 0.);
                if e < d {
                    b.quad(
                        Mat::PAINT,
                        frame(e, level(j), arc),
                        frame(d, level(j), arc),
                        frame(d, level(j), arc + 1.),
                        frame(e, level(j), arc + 1.),
                        0x69a7b5,
                        1.,
                    );
                }
            }
            for s in sides {
                let side = s * width * 0.509;
                b.rod(Mat::PAINT, at_point(p, side, level(i) + 0.89), at_point(p, side, level(i) + 3.27), 0.074, TEAL, 0.);
                b.rod(Mat::STEEL, at_point(p, side, level(i) + 3.17), at_point(e, side, level(j) + 3.17), 0.102, SILVER, 0.);
                if e < d {
                    block(Mat::STEEL, (e + d) / 2., side, level(j) + 3.17, 0.204, 0.204, d - e, SILVER);
                }
            }
            b.rod(Mat::LAMP, at_point(p, 0., level(i) + 3.8), at_point(e, 0., level(j) + 3.8), 0.055, 0xfff9c7, 0.14);
        }
        block(Mat::CEMENT, run, 0., hall_floor - 0.354, width + 0.1, 0.693, 0.38, SILVER);
        if landing == 0. {
            return;
        }
        // A right-angle turn on a level landing joins the east-side stairs
        // to the entrances. The open side faces the curtain wall.
        let wall = if n == 1. { 14.73 } else { 10.87 };
        let outside = u + width / 2. + 0.15;
        let t = end + js::sign(dt) * landing / 2.;
        box_(Mat::CEMENT, t, (wall + outside) / 2., hall_floor - 0.319, outside - wall + 0.15, 0.638, landing + 0.09, 0xb7b6aa);
        for arc in js::range(0., 8.) {
            b.quad(
                Mat::PAINT,
                frame(run, hall_floor, arc),
                frame(run + landing, hall_floor, arc),
                frame(run + landing, hall_floor, arc + 1.),
                frame(run, hall_floor, arc + 1.),
                0x69a7b5,
                1.,
            );
        }
        box_(Mat::PAINT, t, (wall + u - width / 2.) / 2., hall_floor + 3.18, u - width / 2. - wall + 0.1, 0.15, landing, TEAL);
        box_(Mat::GLASS, t, outside - 0.18, hall_floor + 1.57, 0.06, 3.12, landing, 0x83bec8);
        block(Mat::GLASS, run + landing, 0., hall_floor + 1.57, width, 3.12, 0.06, 0x83bec8);
        for l in [run, run + landing / 2., run + landing] {
            for s in sides {
                block(Mat::PAINT, l, s * width / 2., hall_floor + 1.61, 0.14, 3.22, 0.14, TEAL);
            }
            block(Mat::BASE, l, 0., hall_floor + 3.16, width, 0.144, 0.16, SILVER);
        }
        for h in [0.22, 1.1, 3.14] {
            block(Mat::PAINT, run + landing, 0., hall_floor + h, width, 0.094, 0.134, TEAL);
            box_(Mat::PAINT, t, outside - 0.18, hall_floor + h, 0.134, 0.094, landing, TEAL);
        }
    };
    stairs(1., -52.3, 17.95, -31.5, 17.95, 5.43);
    stairs(2., 77.7, 14.1, 53.2, 14.1, 4.3);
    stairs(3., 76.2, -11.2, 55., -11.2, 4.08);
    stairs(4., -18.6, -39.3, -23.5, -14.09, 3.78);
    // Paved approaches tie the end of each staircase to the uneven park.
    // Exit 1 has brick paving and bicycle racks on the neighbourhood side.
    let forecourt = |a: f64, z: f64, u: f64, v: f64, color: u32| {
        let corners = |t: f64, x: f64| point(t, x, ground(t, x) + 0.111);
        for t in js::upto(a, z, 3.) {
            let end = js::min(t + 3., z);
            b.quad(Mat::GRANITE, corners(t, u), corners(end, u), corners(end, v), corners(t, v), tint(color, 2.15), 1.49);
        }
    };
    let [a, z, u, v] = BRICK;
    forecourt(a, z, u, v, 0xe1a88d);
    forecourt(68., 90., -18., 20., 0xd4d2cd);
    forecourt(-21.9, -15.45, -44., -38., 0xcbc9bd);
    for [t, u] in [[-53., 13.27], [68., 16.89]] {
        for j in js::range(0., 8.) {
            let x = t + j * 0.87;
            let y = ground(x, u) + 0.12;
            for s in [-1., 1.] {
                box_(Mat::STEEL, x, u + s * 0.416, y + 0.345, 0.052, 0.751, 0.055, HANDRAIL);
            }
            box_(Mat::STEEL, x, u, y + 0.702, 0.054, 0.054, 0.88, HANDRAIL);
        }
    }
    for (n, t, u) in [(1, -54., 14.57), (2, 78.1, 16.86), (3, 76.9, -13.75), (4, -21.46, -39.7)] {
        let y = ground(t, u);
        let key = entrance_sign(b, n);
        post(Mat::STEEL, t, u, y - 0.25, y + 3., 0.145, HANDRAIL);
        box_(Mat::BASE, t, u, y + 3.99, 0.462, 2.42, 0.462, 0xb4c3ba);
        for s in [-1., 1.] {
            b.face(key, at(t) + s * 0.233, q(u), y + 3.99, 0.429, 2.36, if s > 0. { PI } else { 0. }, WHITE, 0.);
            b.face(key, at(t), q(u) + s * 0.233, y + 3.99, 0.429, 2.36, s * HALF, WHITE, 0.);
        }
    }
    // Landings reach both the curtain wall and the top tread. Metal
    // frames give the park level entrances a threshold behind the hoods.
    for [t, u] in [[51., 10.87], [-29.3, 14.73], [39.5, -14.], [-23.5, -14.]] {
        let side = js::sign(u);
        box_(Mat::RUBBER, t, u + side * 0.135, hall_floor + 1.57, 0.083, 3.26, 4.29, 0x394747);
        box_(Mat::PAINT, t, u + side * 0.191, hall_floor + 1.48, 0.052, 2.94, 4.06, 0x253c43);
        for shift in [-1.99, -0.65, 0.65, 1.99] {
            box_(Mat::STEEL, t + shift, u + side * 0.237, hall_floor + 1.47, 0.044, 2.88, 0.057, HANDRAIL);
        }
        box_(Mat::LAMP, t, u + side * 0.264, hall_floor + 2.87, 0.047, 0.046, 3.89, 0xffffdb);
    }
    // A covered footbridge joins exit 3 to the north cap of the J-Bug.
    let p0 = point(39.5, -13.75, hall_floor);
    let p1 = v3(7797.6, 22., 3849.9);
    let l = *Vector3::default().sub_vectors(p1, p0).normalize();
    let normal = v3(l.z, 0., -l.x);
    let bridge = |t: f64, w: f64, y: f64| *p0.clone().lerp(p1, t).add_scaled_vector(normal, w).add(v3(0., y, 0.));
    // Span between the building faces without a post in the driveway.
    for i in js::range_to(0., 5.) {
        b.rod(Mat::STEEL, bridge(i / 5., -1.72, -0.79), bridge(i / 5., 1.72, -0.79), 0.096, 0x576c72, 0.47);
    }
    for h in [-0.54, 0.03] {
        b.quad(Mat::BASE, bridge(0., -2.16, h), bridge(1., -2.16, h), bridge(1., 2.16, h), bridge(0., 2.16, h), 0xcdcfc3, 1.);
    }
    for side in [-1., 1.] {
        let u = side * 2.16;
        b.quad(Mat::BASE, bridge(0., u, -0.54), bridge(1., u, -0.54), bridge(1., u, 0.03), bridge(0., u, 0.03), 0xc1c5ba, 1.);
        for dy in [-0.54, -1.27] {
            b.quad(
                Mat::PAINT,
                bridge(0., u * 0.72, dy),
                bridge(1., u * 0.72, dy),
                bridge(1., u * 0.85, dy),
                bridge(0., u * 0.85, dy),
                0x51656c,
                1.,
            );
        }
        b.quad(
            Mat::PAINT,
            bridge(0., u * 0.79, -1.27),
            bridge(1., u * 0.79, -1.27),
            bridge(1., u * 0.79, -0.54),
            bridge(0., u * 0.79, -0.54),
            0x637c83,
            1.,
        );
        b.quad(
            Mat::GLASS,
            bridge(0., side * 1.95, 0.03),
            bridge(1., side * 1.95, 0.03),
            bridge(1., side * 1.95, 3.31),
            bridge(0., side * 1.95, 3.31),
            0x79bebe,
            1.,
        );
        for h in [0.051, 1.22, 3.27] {
            b.rod(Mat::PAINT, bridge(0., side * 1.95, h), bridge(1., side * 1.95, h), 0.081, TEAL, 0.);
        }
        for i in js::range_to(0., 10.) {
            b.rod(Mat::PAINT, bridge(i / 10., side * 1.95, 0.03), bridge(i / 10., side * 1.95, 3.38), 0.054, TEAL, 0.);
        }
    }
    b.quad(Mat::BASE, bridge(0., -2.15, 3.31), bridge(1., -2.15, 3.31), bridge(1., 2.15, 3.31), bridge(0., 2.15, 3.31), 0xe1e0ca, 1.);
}
// Above the two platform canopies, the Neungdong-ro turnaround (OSM
// 1590343352, 202271436 and 202271437) carries regular scene traffic.
// Interpolate supports from the actual paved lane instead of duplicating
// its alignment and leaving a seam at the top of the climbing ramp.
fn ramp_girders(b: &Batch, st: &Platform, gap: f64) {
    let c = &*b.course;
    let land = verge_land(c);
    let surface = land.as_ref().and_then(|l| l.ground.as_ref());
    let mid = b.coord(st.d, gap / 2., 0.);
    let (dx, dz) = (c.frame(st.d).dx, c.frame(st.d).dz);
    let yaw = b.frame(st.d).yaw;
    let spans = [-80., -54., -24., 6., 36., 64., 82., 114.];
    let height = |road: &Road, x: f64, z: f64| ttukseom_road_level(c, road, x, z).expect("a ramp of line 7");
    let mut path: Vec<_> = jayang_ramp_rows().map(|r| v3(r.x, height(r, r.x, r.z), r.z)).collect();
    let end = jayang_ramp_rows().last().expect("the ramp has rows");
    path.push(v3(end.u, height(end, end.u, end.v), end.v));
    let along = |p: Vector3| c.dir * ((p.x - mid.x) * dx + (p.z - mid.z) * dz);
    let cross = |p: Vector3| c.dir * ((p.x - mid.x) * dz - (p.z - mid.z) * dx);
    let section = |i: usize| {
        let p = path[i];
        let tangent = *path[(i + 1).min(path.len() - 1)].clone().sub(path[i.saturating_sub(1)]);
        let n = *v3(tangent.z, 0., -tangent.x).normalize();
        move |x: f64, depth: f64| v3(p.x + n.x * x, p.y - depth, p.z + n.z * x)
    };
    for i in 1..path.len() {
        let a = section(i - 1);
        let z = section(i);
        for s in [-1., 1.] {
            b.quad(Mat::BASE, a(s * 1.69, 0.668), z(s * 1.69, 0.668), z(s * 1.69, 1.57), a(s * 1.69, 1.57), 0x4c605b, 1.);
            b.quad(Mat::PAINT, a(s * 1.73, 1.50), z(s * 1.73, 1.50), z(s * 1.73, 1.62), a(s * 1.73, 1.62), 0x82908d, 1.);
        }
        b.quad(Mat::BASE, a(-1.73, 1.62), z(-1.73, 1.62), z(1.73, 1.62), a(1.73, 1.62), 0x596766, 1.);
        let r = path[i - 1];
        let p = path[i];
        let t0 = along(r);
        let t1 = along(p);
        // Jayang Station 20260416.jpg, east elevation. The maintenance
        // gallery follows the outside of the ramp, including the U turn.
        if t1 < 85. {
            b.quad(Mat::BASE, a(-1.69, 1.55), z(-1.69, 1.55), z(-3.39, 1.55), a(-3.39, 1.55), 0x8b9390, 1.);
            b.quad(Mat::STEEL, a(-3.4, 1.55), z(-3.4, 1.55), z(-3.4, 1.42), a(-3.4, 1.42), 0x848680, 1.);
            for depth in [0.46, 0.8, 1.15] {
                b.quad(Mat::PAINT, a(-3.35, depth), z(-3.35, depth), z(-3.35, depth + 0.05), a(-3.35, depth + 0.05), SILVER, 1.);
            }
            b.rod(Mat::PAINT, a(-3.35, 1.52), a(-3.35, 0.44), 0.028, SILVER, 0.056);
            if i % 2 == 0 {
                b.rod(Mat::STEEL, a(-3.39, 1.51), a(-1.65, 1.51), 0.078, SILVER, 0.14);
            }
            if i % 12 == 0 {
                b.rod(Mat::PAINT, a(-3.03, -0.85), a(-3.03, -6.6), 0.073, 0x858780, 0.14);
                b.rod(Mat::PAINT, a(-3.03, -6.6), a(-1.63, -6.92), 0.051, SILVER, 0.116);
                b.rod(Mat::PAINT, a(-1.65, -6.92), a(-0.77, -6.92), 0.088, SILVER, 0.3);
                b.rod(Mat::LAMP, a(-1.54, -6.83), a(-0.88, -6.83), 0.023, 0xffecd3, 0.224);
            }
            if t1 < t0 && i % 8 == 0 && js::abs(t0) < 78. {
                let upper = a(-3.43, 0.52);
                let lower = *upper.clone().set_y(mid.y + 6.78);
                let rung = |s: f64, f: f64| *lower.clone().lerp(upper, f).add(v3(dx * 0.32 * s, 0., dz * 0.32 * s));
                for s in [-1., 1.] {
                    b.rod(Mat::PAINT, rung(s, 0.), rung(s, 1.), 0.034, SILVER, 0.068);
                }
                for j in js::range(1., 11.) {
                    b.rod(Mat::PAINT, rung(-1., j / 11.), rung(1., j / 11.), 0.029, SILVER, 0.051);
                }
            }
        }
        for t in spans {
            if js::min(t0, t1) > t || js::max(t0, t1) <= t {
                continue;
            }
            let cap = *r.clone().lerp(p, (t - t0) / (t1 - t0));
            let u = cross(cap);
            let top = cap.y - 1.49;
            if t == 114. {
                // Cantilever from the east side, clear of both electrified lines.
                let pier = b.coord(st.d + t * c.dir, gap / 2. + c.dir * 7.6, 0.);
                let base = surface.map_or(10., |g| g(pier.x, pier.z));
                b.pole(
                    Mat::COLUMN,
                    st.d + t * c.dir,
                    gap / 2. + c.dir * 7.6,
                    (base + top) / 2. - pier.y - 0.65,
                    0.97,
                    top - base - 0.3,
                    0xabb0a9,
                );
                b.box_(
                    Mat::CEMENT,
                    st.d + t * c.dir,
                    gap / 2. + c.dir * (u + 7.6) / 2.,
                    top - pier.y - 0.57,
                    7.6 - u + 3.64,
                    1.19,
                    2.12,
                    0x8f948d,
                );
            } else {
                let y = mid.y + 6.44;
                b.block(Mat::COLUMN, cap.x, (y + top) / 2., cap.z, 1.58, top - y, 1.69, 0xb3b5a9, yaw);
                b.block(Mat::CEMENT, cap.x, y + 0.33, cap.z, 2.12, 0.76, 2.2, 0x999d98, yaw);
                b.block(Mat::CEMENT, cap.x, top - 0.52, cap.z, 4.28, 0.76, 2.12, 0x9fa19b, yaw);
                b.block(Mat::RUBBER, cap.x, top - 0.076, cap.z, 2.97, 0.236, 1.27, 0x363d3d, yaw);
            }
        }
    }
}
