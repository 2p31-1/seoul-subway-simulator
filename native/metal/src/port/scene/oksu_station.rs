//! src/scene/oksu-station.ts
use super::board_sizes::hang_board;
use super::platform_details::platform_details;
use super::station_survey::station_survey;
use super::catenary::{supports, suspension};
use super::geometry::*;
use super::open_station::{Apron, Bench};
use super::platform_access::{STAIR_HALF, Well, apron_holes, pierce, underpass_end, underpass_steps};
use super::props::korail_sites;
use super::stations::line_sheds::waiting_booth;
use super::stations::line34_props::{wall_locker, wall_locker_color};
use super::stations::oksu_rooms::{oksu_rooms, oksu_taken};
use super::signs::Signs;
use super::verge::verge_land;
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::js;
use crate::lines::smoothstep;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::texture::{Filter, Format, Texture};
use std::sync::{Arc, LazyLock};

const ORANGE: u32 = 0xca642e;
const RED: u32 = 0xa53a2b;
const GREEN: u32 = 0x659147;
const IVORY: u32 = 0xe4e1d8;
const METAL: u32 = 0x929b9d;
const PALE: u32 = 0xdfe2e2;
const DARK: u32 = 0x3c4b51;
const SMOKE: u32 = 0x587278;
const BLUE: u32 = 0x426979;
const SIDES: [f64; 2] = [-1., 1.];
const POLYCARBONATE: Mat = mat("oksu-polycarbonate");
const MILK: Mat = mat("oksu-milk");
const MOSAIC: Mat = mat("oksu-mosaic");
const WEB: Mat = mat("oksu-web");
// Small ceramic tiles on 335 and pierced, riveted webs on K114.
// KRIC station photo essay 4099 (2026), frames 113, 114, 119, 121, 124.
// Keep one map per surface kit. No downloaded imagery in the renderer.
fn finishes(b: &Batch, metro: bool) {
    let kit = &b.kit;
    let plain = |roughness, metalness| Material { roughness, metalness, ..Material::standard() };
    if !kit.has(POLYCARBONATE) {
        kit.set("oksu-polycarbonate", Material { transparent: true, depth_write: false, opacity: 0.71, ..plain(0.42, 0.04) });
    }
    // The rounded aisle vaults of 335 pass light but no view.
    if metro && !kit.has(MILK) {
        kit.set("oksu-milk", Material { transparent: true, depth_write: false, opacity: 0.95, ..plain(0.55, 0.02) });
    }
    if kit.has(if metro { MOSAIC } else { WEB }) {
        return;
    }
    let (w, h) = (256, if metro { 256 } else { 48 });
    let mut data = Vec::with_capacity(w * h * 4);
    const PALETTE: [u32; 16] = [
        0x324e72, 0x3277ad, 0x54a6bc, 0xb3bc75, 0x5081aa, 0xdb6337, 0xf3d48a, 0x293b5e, 0x37495c, 0x9ca86d, 0xca4b39, 0xf6d15d, 0x305080,
        0x1094a4, 0xb9cbad, 0x448c7f,
    ];
    for y in 0..h {
        for x in 0..w {
            let grain = ((x * 129 + y * 31 + x * y * 23) % 37) as f64 / 37.;
            let grout = x % 16 < 1 || y % 16 < 1;
            let tile = (x >> 4) * 7 + (y >> 4) * 13;
            let tone = if !metro {
                0xffffff
            } else if grout {
                0xc8c7b7
            } else {
                PALETTE[((x >> 4) + usize::from(tile % 23 == 0)) % 16]
            };
            let shade = if metro { 0.84 + grain * 0.06 + (tile % 11) as f64 * 0.01 } else { 0.79 + grain * 0.17 };
            for n in 0..3 {
                data.push(js::min(255., (tone >> (16 - 8 * n) & 255) as f64 * shade) as u8);
            }
            let hole = !metro && js::hypot(&[(x % 64) as f64 - 32., y as f64 - 24.]) < 11.;
            data.push(if hole { 0 } else { 255 });
        }
    }
    let map = Texture {
        srgb: true,
        mipmaps: true,
        min: Filter::LinearMipLinear,
        mag: Filter::Linear,
        anisotropy: 4.,
        ..Texture::pixels(data, w as u32, h as u32, Format::Rgba8).repeating()
    };
    let map = Some(Arc::new(map));
    if metro {
        kit.set("oksu-mosaic", Material { map, ..plain(0.42, 0.08) });
    } else {
        kit.set("oksu-web", Material { map, alpha_test: 0.4, ..plain(0.68, 0.27) });
    }
}

// OSM 1204649561 (335) and 407871381 (K114). In the 2020 transfer walk
// 4KhuCJnTf4k the green ribs and the red mezzanine are visible at 0:16,
// the enclosed passage at 1:07 and the orange upper platform at 3:03.
// Heights above the rail, roof sections and member sizes are estimates.
pub fn oksu_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64, bench: Bench) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let metro = st.stop.code == "335";
    finishes(b, metro);
    let a = st.d - st.half;
    let z = st.d + st.half;
    let mid = gap / 2.;
    let out = mid - aprons[0].left;
    let paint = if metro { ORANGE } else { survey.beam.unwrap_or(GREEN) };
    let shoulder = if metro { 5.26 } else { 3.8 };
    let width = if metro { out - 2.15 } else { out };
    let rise = if metro { 5.01 } else { 4.55 };
    let ridge = rise + shoulder;
    let deck = if metro { -1.45 } else { -1.73 };
    let slab = [P(mid - out, deck), P(mid - out, -0.39), P(mid + out, -0.39), P(mid + out, deck), P(mid - out, deck)];
    if metro {
        // Keep the openings of the steps clear through the slab.
        b.sweep(Mat::CEMENT, a, st.d - 7., &slab, 0x888780, 2., 3.2);
        b.sweep(Mat::CEMENT, st.d + 7., z, &slab, 0x888780, 2., 3.2);
        let mut from = mid - out;
        for [l, r] in apron_holes(aprons).into_iter().chain([[mid + out, mid + out]]) {
            let piece = [P(from, deck), P(from, -0.39), P(l, -0.39), P(l, deck), P(from, deck)];
            b.sweep(Mat::CEMENT, st.d - 7., st.d + 7., &piece, 0x888780, 2., 3.2);
            from = r;
        }
    } else {
        b.sweep(Mat::CEMENT, a, z, &slab, 0x888780, 2., 3.2);
    }
    let bays = if metro { 60. } else { 44. };
    let arc = |i: f64, shrink: f64| {
        let r = i * PI / 16.;
        P(mid + (width - shrink) * js::cos(r), shoulder + (rise - shrink) * js::sin(r))
    };
    let on = |d: f64, [x, y, _]: ProfilePoint| b.coord(d, x, y);
    // Leave the middle of the lower roof open for the upper ticket hall.
    let sections = if metro { vec![[a, z]] } else { vec![[a, st.d - 20.], [st.d + 20., z]] };
    for &[lo, hi] in &sections {
        let shell: [ProfilePoint; 17] = std::array::from_fn(|i| arc(i as f64, 0.));
        for i in js::range(0., 16.) {
            let skylight = if metro { i == 7. || i == 8. } else { i == 6. || i == 9. };
            let clear = metro || i < 4. || i >= 12.;
            b.sweep(
                if skylight {
                    Mat::GLASS
                } else if clear {
                    POLYCARBONATE
                } else {
                    Mat::BASE
                },
                lo,
                hi,
                &[shell[i as usize], shell[(i + 1.) as usize]],
                if skylight {
                    0xc7e8de
                } else if metro {
                    0xbfcfd2
                } else if clear {
                    0xaddec0
                } else {
                    0x939e97
                },
                1.,
                3.2,
            );
        }
        for i in js::upto(1., 16., 2.) {
            let [x, y, _] = arc(i, 0.066);
            b.sweep(
                Mat::STEEL,
                lo,
                hi,
                &[P(x - 0.052, y + 0.062), P(x - 0.052, y - 0.06), P(x + 0.052, y - 0.06), P(x + 0.052, y + 0.062)],
                if metro { 0x755147 } else { paint },
                1.,
                3.2,
            );
        }
        b.sweep(
            Mat::PAINT,
            lo,
            hi,
            &[P(mid - 0.085, ridge - 0.1), P(mid - 0.08, ridge + 0.08), P(mid + 0.08, ridge + 0.08), P(mid + 0.085, ridge - 0.1)],
            METAL,
            1.,
            3.2,
        );
    }
    let step = (z - a) / bays;
    for j in js::range_to(0., bays) {
        let d = a + j * step;
        if !metro && js::abs(d - st.d) < 19.9 {
            continue;
        }
        let end = j == 0. || j == bays;
        let truss = metro && (end || j % 3. == 0.);
        for i in js::range(0., 16.) {
            let p = on(d, arc(i, 0.));
            let q = on(d, arc(i + 1., 0.));
            b.rod(Mat::PAINT, p, q, if end { 0.152 } else { 0.073 }, paint, 0.14);
            if !metro {
                let [x0, y0, _] = arc(i, 0.19);
                let [x1, y1, _] = arc(i + 1., 0.19);
                b.box_r(
                    WEB,
                    d,
                    (x0 + x1) / 2.,
                    (y0 + y1) / 2.,
                    js::hypot(&[x1 - x0, y1 - y0]) + 0.033,
                    0.394,
                    0.105,
                    paint,
                    0.,
                    0.,
                    js::atan2(y1 - y0, x1 - x0),
                );
                b.rod(Mat::PAINT, on(d, arc(i, 0.394)), on(d, arc(i + 1., 0.394)), 0.044, paint, 0.19);
            }
            if truss {
                let inner = on(d, arc(i, 0.49));
                let next = on(d, arc(i + 1., 0.49));
                b.rod(Mat::PAINT, inner, next, 0.061, ORANGE, 0.09);
                // Alternate diagonals between the chords and close both springings.
                b.rod(Mat::PAINT, if i % 2. != 0. { inner } else { next }, if i % 2. != 0. { q } else { p }, 0.038, ORANGE, 0.061);
                if i == 0. {
                    b.rod(Mat::PAINT, inner, p, 0.061, ORANGE, 0.09);
                }
                if i == 15. {
                    b.rod(Mat::PAINT, next, q, 0.061, ORANGE, 0.09);
                }
            }
        }
    }
    for &Apron { left, right, fence: s } in aprons {
        let wall = if s < 0. { left } else { right };
        let edge = if s < 0. { right } else { left };
        let detail = platform_details(&b.course.line.code, &st.stop.code, -s * b.course.dir);
        let base_height = detail.base_height.unwrap_or(0.28);
        let column = mid + s * width;
        let side_roof = if metro { shoulder } else { 5.52 };
        let pillar = if metro { column } else { wall - s * 1.23 };
        let sil = if metro { f + 1.09 } else { f + 0.63 };
        let base = if metro { 0xddc397 } else { 0xbecabe };
        // Springing of the glazing above the window band. On 335 the band is two
        // rows of small panes, about .9 m tall against the 1.09 m tile wall.
        let eaves = if metro { sil + 0.92 } else { shoulder };
        // The concrete apron already ends at wall. Project the tile cladding
        // beyond it and wrap the soffit, keeping paint off the tile plane.
        let fascia = wall + s * 0.061;
        b.sweep(
            Mat::TILE,
            a,
            z,
            &[P(wall, -0.41), P(fascia, -0.41), P(fascia, sil), P(wall - s * 0.13, sil), P(wall - s * 0.13, f)],
            base,
            1.34,
            3.2,
        );
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(fascia + s * 0.019, f + 0.1), P(fascia + s * 0.019, sil - 0.06)],
            if metro { ORANGE } else { GREEN },
            1.,
            3.2,
        );
        if metro {
            let x = wall - s * 0.149;
            if s == b.course.dir {
                for i in 0..10 {
                    let y = f + 1.09 * i as f64 / 10.;
                    let color = if i == 0 { 0x302e2a } else if i % 4 == 0 { 0xac7658 } else { survey.tile.unwrap_or(0xd9c7a9) };
                    b.sweep(Mat::TILE, a, z, &[P(x, y), P(x, y + 0.109)], color, 1.09, 3.2);
                }
            } else {
                b.sweep(MOSAIC, a, z, &[P(x, f), P(x, sil)], 0xffffff, 1.09, 3.2);
            }
        }
        b.sweep(
            if !metro && s == -b.course.dir { POLYCARBONATE } else { Mat::GLASS },
            a,
            z,
            &[P(wall, sil), P(wall, eaves)],
            if metro { 0xc4d3d6 } else { 0x9ed5b5 },
            1.,
            3.2,
        );
        if !metro {
            for h in [sil, sil + 0.91] {
                b.sweep(Mat::BASE, a, z, &[P(wall - s * 0.155, h), P(wall - s * 0.155, h + 0.063), P(wall, h + 0.063)], METAL, 1., 3.2);
            }
        }
        if metro {
            // Line 3 has a high central barrel and two much lower rounded
            // shoulders. The tiled side parapets are visible from Dongho-ro.
            let x = wall - s * 0.075;
            for (low, high) in [(0., 0.09), (0.39, 0.54), (0.83, 0.92)] {
                let band = [P(wall, sil + low), P(x, sil + low), P(x, sil + high), P(wall, sil + high)];
                b.sweep(Mat::PAINT, a, z, &band, PALE, 1., 3.2);
            }
            let sill = [P(wall - s * 0.17, sil - 0.03), P(wall - s * 0.17, sil + 0.02), P(wall, sil + 0.02)];
            b.sweep(Mat::BASE, a, z, &sill, PALE, 1., 3.2);
            let mut hood = vec![P(wall, eaves)];
            for i in js::range_to(1., 6.) {
                let u = i * HALF / 6.;
                hood.push(P(wall - s * 2.15 * (1. - js::cos(u)), shoulder - (shoulder - eaves) * (1. - js::sin(u))));
            }
            // Daylight comes through the milky hood. A plain white would turn
            // grey on its shaded inner face.
            b.sweep(MILK, a, z, &hood, tint(0xf7f6ed, 2.1), 1., 3.2);
            // One pale rib to every window, three to a bay of the main trusses.
            for j in js::range_to(0., bays * 3.) {
                let d = a + j * step / 3.;
                for i in js::range(1., hood.len() as f64) {
                    b.rod(Mat::PAINT, on(d, hood[(i - 1.) as usize]), on(d, hood[i as usize]), 0.035, PALE, 0.07);
                }
                b.box_(Mat::PAINT, d, wall - s * 0.045, sil + 0.46, 0.09, 0.92, 0.2, PALE);
            }
        }
        let inner = edge + s * 0.29;
        // Open joists, with the lower central stair bay left unobstructed.
        for &[lo, hi] in &sections {
            let height = side_roof - 0.47;
            let chord = |u: f64| {
                b.sweep(
                    Mat::PAINT,
                    lo,
                    hi,
                    &[P(u - 0.068, height), P(u - 0.068, side_roof), P(u + 0.068, side_roof), P(u + 0.068, height), P(u - 0.068, height)],
                    paint,
                    1.,
                    3.2,
                );
            };
            if !metro {
                chord(inner);
                chord(pillar);
                chord((inner + pillar) / 2.);
            } else {
                b.sweep(Mat::GRIME, lo, hi, &[P(inner, side_roof), P(pillar, side_roof)], survey.ceiling.unwrap_or(0x51555a), 1., 3.2);
            }
        }
        for j in js::range_to(0., bays) {
            let d = a + j * step;
            let near = js::abs(d - st.d);
            if !metro {
                b.box_(Mat::STEEL, d, wall, (shoulder + sil) / 2., 0.096, shoulder - sil, 0.11, GREEN);
            }
            let post = if metro { j % 3. == 0. } else { j % 2. == 0. };
            if post && (if metro { near > 8. } else { near > 19.9 }) {
                b.pole(Mat::PAINT, d, pillar, (side_roof + f) / 2., if metro { 0.212 } else { 0.149 }, side_roof - f, detail.post_color.unwrap_or(paint));
                b.pole(Mat::BASE, d, pillar, f + base_height / 2., if metro { 0.224 } else { 0.162 }, base_height, detail.base.unwrap_or(DARK));
                if let (false, Some(band)) = (metro, detail.band) {
                    b.pole(Mat::PAINT, d, pillar, f + 1.36, 0.152, 0.134, band);
                }
                let truss_width = js::abs(pillar - inner);
                b.box_(
                    if metro { Mat::PAINT } else { WEB },
                    d,
                    (inner + pillar) / 2.,
                    side_roof - 0.34,
                    truss_width + 0.24,
                    0.38,
                    0.14,
                    paint,
                );
                if metro {
                    for k in SIDES {
                        let q = (inner + pillar) / 2.;
                        b.rod(
                            Mat::PAINT,
                            b.coord(d, q, side_roof - 0.61),
                            b.coord(d, q + k * truss_width / 2., side_roof),
                            0.049,
                            ORANGE,
                            0.,
                        );
                    }
                }
                if !metro && j % 4. == 2. && j < bays {
                    let q = pillar - s * 0.18;
                    b.box_(Mat::STEEL, d, q, f + 1.81, 0.077, 2.24, 0.51, METAL);
                    b.face(labels.pole, d, q - s * 0.041, f + 2.14, 0.446, 1.58, -s * HALF, WHITE, 0.);
                    if labels.yongsan_transfer.is_some() {
                        b.face(labels.yongsan_transfer.unwrap(), d, q - s * 0.041, f + 0.99, 0.446, 0.678, -s * HALF, WHITE, 0.);
                    }
                }
                if metro && j > 0. && j < bays && j % 9. == 0. {
                    b.box_(Mat::PAINT, d, pillar - s * 0.206, f + 1.76, 0.059, 0.87, 0.43, DARK);
                    b.face(labels.pole, d, pillar - s * 0.238, f + 1.76, 0.39, 0.82, -s * HALF, WHITE, 0.);
                }
            }
            if j == bays {
                continue;
            }
            let m = d + step / 2.;
            let light = edge + s * 1.01;
            if metro {
                // Exposed orange pipe truss, metal cable runs and pendant
                // luminaires under the opaque strip. KRIC photos 111–115.
                for x in [inner, pillar] {
                    b.pipe(Mat::PAINT, d, d + step, x, side_roof - 0.55, 0.087, ORANGE);
                    b.pipe(Mat::PAINT, d, d + step, x, side_roof - 0.049, 0.057, ORANGE);
                    for k in js::range(0., 3.) {
                        let t = d + k * step / 3.;
                        let rising = (j + k) % 2. != 0.;
                        b.rod(
                            Mat::PAINT,
                            b.coord(t, x, side_roof - (if rising { 0.55 } else { 0.049 })),
                            b.coord(t + step / 3., x, side_roof - (if rising { 0.049 } else { 0.55 })),
                            0.032,
                            ORANGE,
                            0.,
                        );
                    }
                }
                for k in js::range(0., 5.) {
                    b.pipe(
                        Mat::STEEL,
                        d,
                        d + step,
                        pillar - s * (0.25 + k * 0.096),
                        side_roof - 0.21,
                        0.038,
                        if k % 2. != 0. { DARK } else { METAL },
                    );
                }
                b.box_(Mat::STEEL, m, light, side_roof - 0.29, 1.28, 0.041, 0.07, METAL);
                if j % 2. == 0. {
                    b.pole(Mat::STEEL, m, light, side_roof - 0.44, 0.059, 0.34, DARK);
                    b.pole(Mat::STEEL, m, light, side_roof - 0.59, 0.254, 0.122, METAL);
                    b.pole(Mat::STRIP, m, light, side_roof - 0.666, 0.209, 0.046, 0xfffaea);
                }
            } else {
                for k in SIDES {
                    b.box_(Mat::STEEL, m + k * 1.03, light, 6.25, 0.041, 2.44, 0.048, METAL);
                }
                if near >= 20. {
                    b.box_(WEB, d, (inner + pillar) / 2., side_roof - 0.26, js::abs(pillar - inner), 0.41, 0.096, paint);
                }
                b.box_(Mat::BASE, m, light, side_roof - 0.61, 0.225, 0.147, step - 0.08, DARK);
                b.box_(Mat::STRIP, m, light, side_roof - 0.69, 0.135, 0.042, step - 0.42, 0xf5f7eb);
            }
            if js::abs(m - st.d) < (if metro { 12. } else { 21. }) || (metro && js::abs(m - st.d - b.course.dir * 42.) < 5.5) {
                continue;
            }
            let bay = if b.course.dir > 0. { j } else { bays - 1. - j };
            if !metro && oksu_taken((m - st.d) * b.course.dir) {
                continue;
            }
            if metro && bay == 8. {
                waiting_booth(b, m, wall - s * 0.3, s, f, (0xb4b7b9, 0x4b47a4));
                continue;
            }
            if bay % 6. == 2. {
                let x = wall - s * 0.69;
                if let (true, Some(seat)) = (metro, detail.bench) {
                    let colors = [0x315b95, 0x315b95, seat, seat, 0xb03632, 0xb03632];
                    b.box_(Mat::STEEL, m, x, f + 0.363, 0.192, 0.091, 2.89, METAL);
                    for k in [-1.16, 0., 1.16] {
                        b.box_(Mat::STEEL, m + k, x, f + 0.174, 0.21, 0.348, 0.064, METAL);
                    }
                    for (i, color) in colors.into_iter().enumerate() {
                        let d = m + b.course.dir * (i as f64 - 2.5) * 0.48;
                        b.box_(Mat::PAINT, d, x, f + 0.438, 0.434, 0.063, 0.448, color);
                        b.box_r(Mat::PAINT, d, x + s * 0.21, f + 0.641, 0.068, 0.438, 0.448, color, 0., 0., -s * 0.14);
                    }
                } else {
                    bench(m, x, s);
                }
            }
            if metro
                && bay == 21.
                && let Some(color) = wall_locker_color("K3", "335")
            {
                wall_locker(b, m, wall - s * 0.44, s, f, color);
            }
            if metro && j % 6. == 4. {
                let x = wall - s * 0.2;
                b.box_(Mat::PAINT, m, x, f + 1.64, 0.058, 0.088, 5.18, ORANGE);
                b.face(labels.name_for(s != st.side), m, x - s * 0.043, f + 1.64, 4.86, 0.81, -s * HALF, WHITE, 0.);
            }
            if j % 7. == 1. {
                let x = (wall + edge) * 0.5;
                let near = s == st.side;
                if j % 2. == 0. && (near || labels.both()) {
                    hang_board(b, st, labels.led_at(near), m, x, f, side_roof - 0.1, 0.);
                    continue;
                }
                let key = if near {
                    labels.platform
                } else {
                    labels.far_platform.unwrap_or(labels.platform)
                };
                // The board marks the side of the train, so its faces are a pair.
                let faces = match labels.hubs_at(near) {
                    Some([left, right]) if s * b.course.layout_sign(m) > 0. => [left, right],
                    Some([left, right]) => [right, left],
                    None => [key; 2],
                };
                let down = near == (b.course.dir > 0.);
                let faces = if metro { faces } else { korail_sites::faces(b, &st.stop.code, down, -s, m).unwrap_or(faces) };
                panel(b, m, x, f + 2.77, side_roof - 0.1, 2.25, 0.45, faces);
            }
        }
        for d in [a, z] {
            let x = (left + right) / 2.;
            let w = right - left;
            b.box_(Mat::CEMENT, d, x, (f - 0.44) / 2., w, f + 0.44, 0.15, 0x8d8f8a);
            b.box_(Mat::GLASS, d, x, (f + shoulder) * 0.5, w, shoulder - f, 0.083, 0x86acb5);
            b.box_(Mat::PAINT, d, x, shoulder - 0.14, w, 0.27, 0.21, paint);
            for i in js::range_to(0., 4.) {
                b.box_(Mat::STEEL, d, left + 0.06 + (w - 0.12) * i / 4., (shoulder + f) / 2., 0.092, shoulder - f, 0.12, METAL);
            }
            for h in [f + 0.56, f + 1.15] {
                b.box_(Mat::STEEL, d, x, h, w, 0.053, 0.084, METAL);
            }
        }
        if metro {
            downstairs(b, st, (left + right) / 2., f, labels);
            waiting_room(b, st, wall, s, f, labels);
        } else {
            let stair = wall - s * 2.42;
            upstairs(b, st, stair, f, labels);
            oksu_rooms(b, st, wall, s, f);
            if s == -b.course.dir && labels.office.is_some() {
                let q = stair - s * 1.56;
                b.box_(Mat::BASE, st.d, stair, f + 1.7, 3.08, 3.4, 19.3, IVORY);
                b.box_(Mat::PAINT, st.d, q, f + 2.41, 0.082, 0.12, 19.3, ORANGE);
                b.box_(Mat::STEEL, st.d, q, f + 1.17, 0.097, 2.32, 1.33, METAL);
                b.box_(Mat::PAINT, st.d, q - s * 0.064, f + 1.27, 0.06, 1.98, 1.17, BLUE);
                for k in SIDES {
                    b.box_(Mat::LIGHT, st.d + 3.48 * k, q - s * 0.061, f + 1.67, 0.08, 1.04, 2.56, 0x9ba3a0);
                    for j in js::range_to(-1., 1.) {
                        b.box_(Mat::PAINT, st.d + 3.48 * k + j * 0.837, q - s * 0.11, f + 1.68, 0.046, 0.94, 0.787, IVORY);
                    }
                }
                panel(b, st.d, q - s * 0.72, f + 2.79, 5.51, 1.31, 0.327, [labels.office.unwrap(); 2]);
            }
        }
    }
    // No independent portal penetrates the shed. Hang the registers off a
    // portal beam attached to each roof, on the player's existing span grid.
    supports(a, z, |d, _| {
        let top = 6.55;
        let x = gap / 2.;
        b.box_(Mat::STEEL, d, x, top, gap + 4.32, 0.14, 0.216, METAL);
        for s in SIDES {
            let hanger = if metro {
                9.72
            } else if js::abs(d - st.d) < 5.1 {
                7.38
            } else if js::abs(d - st.d) < 20. {
                11.14
            } else {
                8.28
            };
            b.box_(Mat::STEEL, d, x + s * 2.78, (top + hanger) / 2., 0.109, hanger - top, 0.137, METAL);
            suspension(b, d, x + s * x, s, top, None);
        }
    });
    if !metro {
        lower_hall(b, st, mid, out);
    }
    for j in js::range(0., if metro { 10. } else { 11. }) {
        let mut d = a + (j + 0.5) * (z - a) / (if metro { 10. } else { 11. });
        // Leave a full span across the 14 m road under the station (519099452).
        if metro && js::abs((d - st.d) * b.course.dir - 31.5) < 1. {
            d += 12. * b.course.dir;
        }
        let base_y = if metro { -5.65 } else { deck };
        // Bury both footing corners below the lowest flood terrace (7.5 m),
        // as on the lower-detail crossing seen from the other line.
        let foot = 7. - b.course.frame(d).y;
        b.box_(Mat::CEMENT, d, mid, base_y - 0.32, 2. * out, 0.66, 1.8, 0x8c8b81);
        for s in SIDES {
            // Keep the entrance side open at the shopfront; the orange
            // centre post is visible beside the sign in KRIC photo 105.
            let entry = metro && js::abs((d - st.d) * b.course.dir + 10.5) < 1. && s == -b.course.dir;
            let x = mid + (if entry { 1.34 * b.course.dir } else { s * out * 0.72 });
            b.box_(Mat::COLUMN, d, x, (base_y + foot) / 2., 1.44, base_y - foot, 1.43, if entry { ORANGE } else { 0xb7b5a9 });
        }
    }
    upper_hall(b, labels);
    interchange(b);
    other_line(b, !metro);
}
fn panel(b: &Batch, d: f64, x: f64, y: f64, h: f64, w: f64, t: f64, faces: [Mat; 2]) {
    b.box_(Mat::RUBBER, d, x, y, w + 0.072, t + 0.062, 0.149, DARK);
    for s in SIDES {
        b.box_(Mat::STEEL, d, x + s * w * 0.33, (h + y) / 2., 0.035, h - y, 0.053, METAL);
        b.face(faces[if s > 0. { 1 } else { 0 }], d + s * 0.078, x, y, w, t, if s > 0. { PI } else { 0. }, WHITE, 0.);
    }
}
fn waiting_room(b: &Batch, st: &Platform, wall: f64, s: f64, f: f64, labels: &Signs) {
    let d = st.d + b.course.dir * 42.;
    let x = wall - s * 0.99;
    b.box_(Mat::STEEL, d, x, f + 2.79, 1.94, 0.219, 7.24, 0xc1c4be);
    b.box_(Mat::BASE, d, x, f + 3.13, 1.11, 0.55, 1.83, IVORY);
    b.box_(Mat::GLASS, d, x - s * 0.93, f + 1.33, 0.083, 2.68, 7.17, 0x9ab4bd);
    for j in js::range_to(-2., 2.) {
        b.box_(Mat::STEEL, d + j * 1.78, x - s * 0.94, f + 1.35, 0.091, 2.76, 0.11, METAL);
    }
    for k in SIDES {
        b.box_(Mat::GLASS, d + k * 3.56, x, f + 1.33, 1.91, 2.66, 0.073, 0x89a9b2);
        b.box_(Mat::STEEL, d + k * 3.59, x, f + 2.41, 1.93, 0.51, 0.099, METAL);
        b.box_(Mat::PAINT, d + k * 3.59, x, f + 1.22, 1.89, 0.053, 0.097, BLUE);
        b.box_(Mat::STEEL, d + k * 3.53, x + s * 0.91, f + 1.33, 0.112, 2.72, 0.13, METAL);
        if labels.waiting.is_some() {
            b.face(labels.waiting.unwrap(), d + k * 3.647, x, f + 2.4, 1.82, 0.228, if k > 0. { PI } else { 0. }, WHITE, 0.);
        }
        for j in js::range(0., 3.) {
            let u = d + k * (0.89 + j * 0.71);
            b.box_(Mat::PAINT, u, x + s * 0.47, f + 0.49, 0.55, 0.112, 0.58, 0xad6841);
            b.box_(Mat::STEEL, u, x + s * 0.51, f + 0.23, 0.23, 0.46, 0.11, METAL);
            b.box_(Mat::PAINT, u, x + s * 0.76, f + 0.73, 0.083, 0.47, 0.58, 0xad6841);
        }
    }
}
fn downstairs(b: &Batch, st: &Platform, x: f64, f: f64, labels: &Signs) {
    let d = st.d;
    if WEB_LOOK {
        underpass_steps(b, d, x, f);
        underpass_end(b, d, x, f, false);
    } else {
        hall_steps(f, HALL_FLOOR - b.course.frame(d).y, |key, t, u, y, [w, h, l], c| b.box_(key, d + t, x + u, y, w, h, l, c));
        // The cut face of the platform and the deck above the foot.
        b.box_(Mat::CEMENT, d + 7.05, x, (f - 1.6) / 2., 2.21, f + 1.3, 0.1, 0xa9adab);
    }
    b.box_(Mat::BUMPS, d - 7.24, x, f + 0.011, 2.14, 0.025, 0.37, WHITE);
    for s in SIDES {
        let q = x + s * 1.09;
        b.box_(Mat::PORCELAIN, d, q, f + 0.48, 0.12, 0.96, 14.11, IVORY);
        b.sweep(MOSAIC, d - 7., d + 7., &[P(q + s * 0.067, f), P(q + s * 0.067, f + 0.97)], 0xffffff, 1.02, 3.2);
        b.pipe(Mat::STEEL, d - 7., d + 7., q, f + 1.02, 0.059, METAL);
    }
    b.box_(Mat::STEEL, d + 7., x, f + 0.49, 2.25, 0.98, 0.09, METAL);
    panel(b, d - 7.1, x, f + 2.49, 5.13, 2.39, 0.6, [labels.exit; 2]);
}
/// Floor of the Line 3 hall, level with the walkway. Photo 30441.
const HALL_FLOOR: f64 = 23.75;
/// Steps from a platform of Line 3 to the hall, in an opening 14 m long. `lay`
/// takes the distance from its middle, the offset, the height, the size and the colour.
fn hall_steps(top: f64, floor: f64, lay: impl Fn(Mat, f64, f64, f64, [f64; 3], u32)) {
    let rise = (top - floor) / 33.;
    for i in js::range(0., 32.) {
        let landing = if i == 18. { 1.14 } else { 0. };
        let t = -7. + (i + 0.5) * 0.32 + (if i > 18. { 1.14 } else { 0. }) + landing / 2.;
        let y = top - (i + 1.) * rise;
        lay(Mat::GRANITE, t, 0., y - 0.115, [2. * STAIR_HALF - 0.04, 0.23, 0.322 + landing], 0xb7b7b2);
        lay(Mat::STEEL, t - 0.137 - landing / 2., 0., y + 0.002, [2. * STAIR_HALF - 0.06, 0.008, 0.04], 0xd6d4d0);
    }
    for s in SIDES {
        lay(Mat::CEMENT, 0., s * STAIR_HALF, (top + floor) / 2., [0.052, top - floor, 14.], 0xa9adab);
    }
}
const LANDING: f64 = 7.66;
fn upstairs(b: &Batch, st: &Platform, x: f64, f: f64, labels: &Signs) {
    let at = |t: f64| st.d + t * b.course.dir;
    for s in SIDES {
        let low = at(s * 18.2);
        let high = at(s * 5.);
        let start = js::min(low, high);
        let end = js::max(low, high);
        for j in js::range(0., 40.) {
            let h = (LANDING - f) * (j + 1.) / 40.;
            let t = 18.2 - 0.33 * (j + 0.5);
            let d = at(s * t);
            b.box_(Mat::GRANITE, d, x, f + h / 2., 3.06, h, 0.34, 0x93b0a4);
            b.box_(Mat::STEEL, at(s * (t + 0.14)), x, f + h, 3.06, 0.022, 0.049, METAL);
        }
        for offset in [0., -1.52, 1.52] {
            let q = x + offset;
            if offset != 0. {
                b.box_(Mat::BASE, (start + end) / 2., q, f + 0.42, 0.087, 0.84, end - start, GREEN);
            }
            for height in [0.64, 1.04] {
                b.rod(Mat::STEEL, b.coord(low, q, f + height), b.coord(high, q, LANDING + height), 0.047, IVORY, 0.);
            }
            for i in js::range_to(0., 10.) {
                b.box_(Mat::STEEL, low + (high - low) * i / 10., q, f + 0.54 + i * (LANDING - f) / 10., 0.057, 1.08, 0.063, METAL);
            }
        }
        panel(b, at(s * 18.55), x, f + 2.78, 5.46, 3.1, 0.775, [labels.exit; 2]);
    }
}
fn lower_hall(b: &Batch, st: &Platform, mid: f64, out: f64) {
    // Red cross-girders above both tracks, with a clear opening over
    // the two flights of stairs. Its glazing meets the walkway on the north.
    b.box_(Mat::BASE, st.d, mid, LANDING - 0.19, 2. * out + 0.42, 0.38, 10.18, IVORY);
    b.box_(Mat::PAINT, st.d, mid, 11.21, 2. * out + 0.62, 0.34, 40.3, 0xa5acaa);
    for s in SIDES {
        let face = st.d + s * 5.;
        b.box_(Mat::PAINT, face, mid, LANDING - 0.55, 2. * out + 0.5, 0.51, 0.26, RED);
        b.box_(Mat::STEEL, face, mid, LANDING - 0.79, 2. * out + 0.52, 0.083, 0.47, 0xb93c24);
        b.box_(Mat::GLASS, face, mid, LANDING + 1.52, 2. * out - 8., 3.07, 0.062, 0x78a29a);
        for h in [0.2, 1.13, 2.85] {
            b.box_(Mat::STEEL, face, mid, LANDING + h, 2. * out - 8., 0.061, 0.072, METAL);
        }
        let axis = mid + s * out;
        for h in [3.8, 7.51, 10.67] {
            b.box_(Mat::PAINT, st.d, axis, h, 0.26, 0.22, 40., GREEN);
        }
        for is in SIDES {
            b.box_(Mat::GLASS, st.d + is * 12.55, axis, 7.31, 0.051, 7.05, 14.99, 0x95c3aa);
            b.box_(Mat::BASE, st.d + is * 12.55, axis, 9.48, 0.122, 2.89, 14.98, SMOKE);
        }
        for j in js::range_to(-4., 4.) {
            let d = st.d + j * 5.;
            b.box_(Mat::PAINT, d, axis, 6.1, 0.22, 9.96, 0.26, GREEN);
            if s == 1. {
                b.box_(Mat::BASE, d, mid, 10.86, 2. * out, 0.36, 0.216, GREEN);
            }
        }
        if WEB_LOOK || s != -b.course.dir {
            b.box_(Mat::GLASS, st.d, axis, 7.32, 0.058, 7.11, 10., 0x7baca0);
        } else {
            // The walkway comes in between two posts, beside the head of the stairs.
            for [from, to, low, high] in [[-5., 5., 3.765, 7.28], [-0.7, 5., 7.28, 9.8], [-5., 5., 9.8, 10.875]] {
                let d = st.d + b.course.dir * (from + to) / 2.;
                b.box_(Mat::GLASS, d, axis, (low + high) / 2., 0.058, high - low, to - from, 0x7baca0);
            }
        }
        // The glazed end above the train entrance follows the barrel profile.
        let end = st.d + s * 20.;
        for i in js::range_to(-15., 15.) {
            let x = i * out / 15.5;
            let w = out / 15.5;
            let h = 7.3 - 4.55 * js::sqrt(1. - js::pow(x / out, 2.));
            b.box_(POLYCARBONATE, end, mid + x, 11. - h / 2., w + 0.01, h, 0.069, 0xb7cec5);
            b.box_(Mat::PAINT, end, mid + x - w / 2., 11. - h / 2., 0.051, h, 0.105, GREEN);
        }
    }
}
// In plan, the walkway bends once between 335 and K114. Use the same world
// coordinates in both scenes, following OSM 381944638. Keep the soffit of
// the adjacent road at Dongho-ro free above the low, glazed shoulders.
struct Shapes {
    unit: Arc<Geometry>,
    drum: Arc<Geometry>,
    cap: Arc<Geometry>,
}
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| Shapes {
    unit: Arc::new(BoxGeometry(&[]).bound()),
    drum: Arc::new(CylinderGeometry(&[1., 1., 1., 24.]).bound()),
    cap: Arc::new(CylinderGeometry(&[0.79, 1., 1., 24.]).bound()),
});
/// Placement of a box with its pitch, yaw and roll.
fn pose(at: Vector3, pitch: f64, yaw: f64, roll: f64, size: Vector3) -> Matrix4 {
    let q = *Quaternion::default().set_from_euler(Euler::ordered(pitch, yaw, roll, Order::YXZ));
    *Matrix4::new().compose(at, q, size)
}
/// A straight piece between two points of the plan. Boxes take their
/// lateral offset, height and size; `t` is the distance along the piece.
struct Section<'a> {
    b: &'a Batch,
    x: f64,
    z: f64,
    dx: f64,
    dz: f64,
    yaw: f64,
    len: f64,
}
fn section(b: &Batch, p: [f64; 2], q: [f64; 2]) -> Section<'_> {
    let [x, z] = p;
    let (dx, dz) = (q[0] - x, q[1] - z);
    Section { b, x, z, dx, dz, yaw: js::atan2(dx, dz), len: js::hypot(&[dx, dz]) }
}
impl Section<'_> {
    /// As long as the piece.
    fn run(&self, key: Mat, u: f64, y: f64, w: f64, h: f64, color: u32) {
        self.long(key, u, y, w, h, color, self.len);
    }
    /// In the middle of the piece.
    fn long(&self, key: Mat, u: f64, y: f64, w: f64, h: f64, color: u32, length: f64) {
        self.at(key, u, y, w, h, color, length, self.len / 2.);
    }
    fn at(&self, key: Mat, u: f64, y: f64, w: f64, h: f64, color: u32, length: f64, t: f64) {
        self.part(key, u, y, w, h, color, length, t, 0., 0.);
    }
    fn part(&self, key: Mat, u: f64, y: f64, w: f64, h: f64, color: u32, length: f64, t: f64, angle: f64, pitch: f64) {
        let Self { x, z, dx, dz, len, .. } = *self;
        let at = v3(x + (t * dx + u * dz) / len, y, z + (t * dz - u * dx) / len);
        self.b.add(&SHAPES.unit, key, &pose(at, pitch, self.yaw, angle, v3(w, h, length)), color);
    }
    fn arc_long(&self, path: &[[f64; 2]], color: u32, thickness: f64, length: f64) {
        self.arc_at(&path, color, thickness, length, self.len / 2.);
    }
    fn arc_at(&self, path: &[[f64; 2]], color: u32, thickness: f64, length: f64, t: f64) {
        for i in 1..path.len() {
            let ([l, a], [r, z]) = (path[i - 1], path[i]);
            let width = js::hypot(&[r - l, z - a]) + 0.028;
            self.part(Mat::PAINT, (l + r) / 2., (a + z) / 2., width, thickness, color, length, t, js::atan2(z - a, r - l), 0.);
        }
    }
}

/// Tangent of half the turn of the walkway. Its inner sides meet this much
/// before the bend for every metre from the middle.
const MITRE: f64 = 0.7855;
fn interchange(b: &Batch) {
    // The way ends at the wall of K114, 10.7 m from the middle of its tracks.
    // Three metres further its floor would hang over the stairs there.
    let end = if WEB_LOOK { [3594.4, 2825.8] } else { [3592.5, 2823.4] };
    let route = [[3519.2, 2778.9], [3548., 2766.], end];
    let floor = 23.76;
    let roof = [[-3.5, 25.31], [-3.25, 25.98], [-2.66, 26.36], [2.66, 26.36], [3.25, 25.98], [3.5, 25.31]];
    for j in js::range(1., route.len() as f64) {
        let part = section(b, route[(j - 1.) as usize], route[j as usize]);
        let len = part.len;
        let bays = js::ceil(len / 2.3);
        // The way begins at the wall of the Line 3 hall. Its inner sides stop at the bend.
        let (lo, hi) = (if WEB_LOOK || j != 1. { 0. } else { 8.3 }, len);
        let span = |u: f64| {
            let cut = if WEB_LOOK { 0. } else { js::max(0., -u) * MITRE };
            if j == 1. { (lo, hi - cut) } else { (lo + cut, hi) }
        };
        if WEB_LOOK {
            part.long(Mat::CEMENT, 0., floor - 0.31, 7.34, 0.62, 0xb3b1a2, len + 0.44);
            part.arc_long(&roof, 0xb5cdca, 0.128, len + 0.25);
        } else {
            let (from, to) = if j == 1. { (lo - 0.2, hi + 0.22) } else { (lo - 0.22, hi - 0.3) };
            part.at(Mat::CEMENT, 0., floor - 0.31, 7.34, 0.62, 0xb3b1a2, to - from, (from + to) / 2.);
            for pair in roof.windows(2) {
                let middle = (pair[0][0] + pair[1][0]) / 2.;
                let (from, to) = span(middle);
                part.arc_at(pair, 0xb5cdca, 0.128, to - from + 0.1, (from + to) / 2.);
            }
        }
        for s in SIDES {
            let (from, to) = span(s * 3.54);
            let (l, m) = (to - from, (from + to) / 2.);
            part.at(Mat::BASE, s * 3.54, floor + 0.42, 0.17, 0.85, IVORY, l, m);
            part.at(Mat::PAINT, s * 3.55, floor - 0.17, 0.25, 0.37, GREEN, l, m);
            part.at(Mat::GLASS, s * 3.52, 24.92, 0.05, 0.82, 0x92c4ad, l, m);
            part.at(Mat::STRIP, s * 3.46, 25.2, 0.041, 0.044, 0xb4e2ca, l, m);
        }
        for i in js::range_to(0., bays) {
            let t = i * len / bays;
            let within = |u: f64| WEB_LOOK || t > span(u).0 - 0.01 && t < span(u).1 + 0.01;
            for s in SIDES {
                if within(s * 3.54) {
                    part.at(Mat::PAINT, s * 3.52, 24.57, 0.14, 1.71, GREEN, 0.109, t);
                }
            }
            if within(-3.54) {
                part.arc_at(&roof, GREEN, 0.181, 0.106, t);
            }
            // Pass above both arms of Ttukseom-ro (519060515 / 921827549).
            if if j == 1. { i == 9. } else { i == 4. || i == 19. || i == 27. } {
                part.at(Mat::CEMENT, 0., 22.76, 7.46, 0.88, 0x9f9a8e, 1.34, t);
                part.at(Mat::COLUMN, 0., 15.15, 1.63, 14.42, 0xb0ada0, 1.32, t);
            }
        }
    }
    // The turn is oblique. Round the outside to the same width as the
    // passage, with a continuous sill and cornice around the corner.
    let corner = |shape: &Arc<Geometry>, key: Mat, y: f64, r: f64, h: f64, color: u32| {
        b.add(shape, key, &pose(v3(3548., y, 2766.), 0., 0., 0., v3(r, h, r)), color);
    };
    let (drum, cap) = (&SHAPES.drum, &SHAPES.cap);
    if WEB_LOOK {
        corner(drum, Mat::CEMENT, 23.46, 3.73, 0.65, 0xa8a99b);
        corner(drum, Mat::PAINT, 23.59, 3.71, 0.39, GREEN);
        corner(drum, Mat::BASE, 24.21, 3.66, 0.89, IVORY);
        corner(drum, Mat::GLASS, 24.99, 3.56, 0.92, 0x8fbfa7);
        corner(drum, Mat::PAINT, 25.32, 3.64, 0.15, GREEN);
        corner(cap, Mat::PAINT, 25.87, 3.58, 1., 0xb5cdca);
    } else {
        // Only the outside of the turn has a wall, so that people can walk through.
        corner(drum, Mat::CEMENT, 23.43, 3.73, 0.65, 0xb3b1a2);
        corner(drum, Mat::PAINT, 26.355, 2.7, 0.128, 0xb5cdca);
        // Angles of the outer normals of the two pieces.
        let [first, last] = [0, 1].map(|j| js::atan2(route[j][0] - route[j + 1][0], route[j + 1][1] - route[j][1]));
        let at = |k: f64| {
            let angle = first + (last - first) * k / 6.;
            [3548. + 3.54 * js::cos(angle), 2766. + 3.54 * js::sin(angle)]
        };
        for k in js::range(0., 6.) {
            let side = section(b, at(k), at(k + 1.));
            let len = side.len + 0.03;
            side.long(Mat::BASE, 0.02, floor + 0.42, 0.17, 0.85, IVORY, len);
            side.long(Mat::PAINT, 0.11, floor - 0.17, 0.25, 0.37, GREEN, len);
            side.long(Mat::GLASS, 0., 24.92, 0.05, 0.82, 0x92c4ad, len);
            side.long(Mat::STRIP, -0.06, 25.2, 0.041, 0.044, 0xb4e2ca, len);
            side.arc_long(&[[-0.86, 26.36], [-0.27, 25.98], [-0.02, 25.31]], 0xb5cdca, 0.128, len);
            if k == 2. || k == 4. {
                side.at(Mat::PAINT, 0., 24.57, 0.14, 1.71, GREEN, 0.109, 0.);
            }
        }
    }
    b.block(Mat::COLUMN, 3548., 15.51, 2766., 1.78, 15.31, 1.78, 0xafae9d, 0.);
}
// Centre points sampled from the two running alignments. The outer
// approaches blend into background tracks. Dongho Bridge takes over
// at [3535.4,2807]. The active route always uses its own profile.
const UPPER: &[[f64; 3]] = &[
    [3420., 2367.8, 24.98],
    [3421.6, 2388.8, 25.28],
    [3424.8, 2428.6, 25.85],
    [3428., 2468.5, 26.42],
    [3431.5, 2508.3, 26.99],
    [3435.7, 2543., 27.47],
    [3440.7, 2572.4, 27.72],
    [3446.8, 2601.7, 27.79],
    [3453.8, 2625.5, 27.79],
    [3459.8, 2644.6, 27.79],
    [3466.2, 2663.4, 27.79],
    [3473.2, 2682.1, 27.79],
    [3480.4, 2700.8, 27.79],
    [3488.4, 2718.9, 27.79],
    [3497.5, 2736.6, 27.79],
    [3506.8, 2754.3, 27.79],
    [3516.1, 2772., 27.79],
    [3528., 2794., 27.79],
    [3535.4, 2807., 27.78],
];
const LOWER: &[[f64; 3]] = &[
    [3314., 3227.65, 10.8],
    [3340.7, 3173., 12.1],
    [3375.9, 3101.2, 14.25],
    [3393.8, 3065.5, 15.18],
    [3412.5, 3030.2, 15.85],
    [3432.6, 2995.8, 16.08],
    [3455.7, 2963.5, 16.17],
    [3475.3, 2941.1, 16.13],
    [3495.9, 2919.4, 16.11],
    [3517.4, 2898.7, 16.1],
    [3532.5, 2885.6, 16.1],
    [3551.7, 2869.7, 16.1],
    [3571.3, 2854.2, 16.1],
    [3586.9, 2841.7, 16.1],
    [3618.2, 2816.7, 16.1],
    [3641.6, 2798., 16.1],
    [3665.1, 2779.3, 16.1],
    [3688.5, 2760.6, 16.1],
    [3711.9, 2741.8, 16.1],
    [3743.2, 2716.8, 16.11],
    [3774.3, 2691.8, 16.12],
    [3805.4, 2666.5, 16.14],
    [3835.8, 2640.5, 16.26],
    [3865.9, 2614.1, 16.49],
    [3895.4, 2587., 16.85],
    [3953.9, 2532.4, 17.46],
    [4012.3, 2477.7, 17.96],
    [4048.35, 2444., 18.1],
];

// The inactive railway replaces the two coarse background tracks only
// between matching OSM nodes. On Line 3 the outer ends descend/rise to
// the existing scenery grade, without changing the playable alignment.
struct Near {
    offset: f64,
    level: f64,
}
fn nearest(c: &Course, x: f64, z: f64) -> Option<Near> {
    let main = c.line.code == "K3";
    if if main {
        x < 3240. || x > 4110. || z < 2380. || z > 3290.
    } else {
        c.line.code != "Kc" || x < 3360. || x > 3600. || z < 2310. || z > 2860.
    } {
        return None;
    }
    let path = if main { LOWER } else { UPPER };
    let mut best = 60. * 60.;
    let mut level = 0.;
    for i in 1..path.len() {
        let [a, b, y] = path[i - 1];
        let [v, w, h] = path[i];
        let (dx, dz) = (v - a, w - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
        let r = js::pow(a + t * dx - x, 2.) + js::pow(b + t * dz - z, 2.);
        if r < best {
            best = r;
            level = y + t * (h - y);
        }
    }
    (level != 0.).then(|| Near { offset: best.sqrt(), level })
}

pub fn oksu_mapped(c: &Course, x: f64, z: f64) -> bool {
    nearest(c, x, z).is_some_and(|p| p.offset < 5.)
}

// The DEM contains roofs, highway decks and the hill above the Line 3
// tunnel portal. Trim only the protruding part of the adjacent slope.
pub fn oksu_cut(c: &Course, x: f64, z: f64, mut y: f64) -> f64 {
    let main = c.line.code == "K3";
    // Under the stacked viaducts the 32 m raster picks up Dongho-ro on
    // one course and the railway cutting on the other. Tie the six nodes
    // below the exposed stairs to the shared Hallimmal-gil pavement.
    if (main || c.line.code == "Kc") && x > 3432. && x < 3512. && z > 2680. && z < 2776. {
        let weight = (1. - smoothstep(16., 40., js::abs(x - 3472.))) * smoothstep(2680., 2688., z) * (1. - smoothstep(2752., 2776., z));
        y += (13.14 - y) * weight;
    }
    let Some(p) = nearest(c, x, z) else { return y };
    let end = if main {
        js::min(smoothstep(0., 90., 3228. - z), smoothstep(0., 90., 4048. - x))
    } else {
        js::min(smoothstep(2365., 2415., z), smoothstep(2645., 2550., z))
    };
    let blend = end * (1. - smoothstep(22., 58., p.offset));
    y - js::max(0., y - p.level + 1.74) * blend
}

// Match both pairs of yard nodes individually. The raster at the foot
// of the embankment puts them 0.78 m apart vertically at the west joint.
// Their contact wire is referenced to the formation, 593 mm below rail.
fn scenery_track(b: &Batch, a: [f64; 3], p: [f64; 3], s: f64, metro: bool, i: f64, station: bool) {
    let [x, z, y] = a;
    let [v, w, h] = p;
    let west = !metro && i == 1.;
    let east = !metro && i == (LOWER.len() as f64) - 1.;
    let along = js::hypot(&[v - x, w - z]);
    let ux = s * 1.99 * (w - z) / along;
    let uz = -s * 1.99 * (v - x) / along;
    let [x0, z0, y0] = if west { if s > 0. { [3311.9, 3226.2, 11.158] } else { [3316., 3229.1, 10.378] } } else { [x + ux, z + uz, y] };
    let [x1, z1, y1] = if east { if s > 0. { [4046.8, 2442.5, 18.239] } else { [4049.9, 2445.5, 17.966] } } else { [v + ux, w + uz, h] };
    let part = section(b, [x0, z0], [x1, z1]);
    let len = part.len;
    let level = |f: f64| y0 + (y1 - y0) * f;
    let length = js::hypot(&[len, y1 - y0]);
    let pitch = -js::atan2(y1 - y0, len);
    let bed = if west || east { 0.94 } else { 0.34 };
    part.part(
        Mat::STONE,
        0.,
        level(0.5) - 0.235 - bed / 2.,
        4.,
        bed,
        if metro { 0x635e52 } else { 0x887465 },
        length + 0.18,
        len / 2.,
        0.,
        pitch,
    );
    // 72 mm heads, 1435 mm between the gauge faces.
    for k in SIDES {
        part.part(Mat::STEEL, k * 0.7535, level(0.5) - 0.0835, 0.072, 0.167, 0x847365, length + 0.23, len / 2., 0., pitch);
    }
    let wire = |base: f64, yard: f64| {
        let start = y0 + (if west { yard - 0.593 } else { base });
        let end = y1 + (if east { yard - 0.593 } else { base });
        part.part(
            Mat::STEEL,
            0.,
            (start + end) / 2.,
            0.039,
            0.039,
            DARK,
            js::hypot(&[len, end - start]) + 0.15,
            len / 2.,
            0.,
            -js::atan2(end - start, len),
        );
        move |f: f64| start + (end - start) * f
    };
    let contact = wire(5.2, 5.19);
    if station {
        return;
    }
    let messenger = wire(6.09, 5.98);
    let sleepers = js::round(len / 0.65);
    for j in js::range(0., sleepers) {
        let f = (j + 0.5) / sleepers;
        let tone = [0x84786a, 0x8d8174, 0x807468, 0x948677][((i * 3. + j * 7.) % 4.) as usize];
        part.part(Mat::SLEEPER, 0., level(f) - 0.224, 2.54, 0.121, tone, 0.246, len * f, 0., pitch);
    }
    let wires = js::ceil(len / 5.);
    for j in js::range(0., wires) {
        let f = (j + 0.5) / wires;
        part.at(Mat::STEEL, 0., (contact(f) + messenger(f)) / 2., 0.021, messenger(f) - contact(f), METAL, 0.026, len * f);
    }
}
/// The middle of the stairs of the inactive Line 3 on their piece of the platform.
const WELL: f64 = 9.;
const WELL_AXIS: f64 = 5.74;
/// The four flights of `upstairs` for the inactive K114, and the glazing across
/// the hall between them.
fn overhead_stairs(part: &Section, foot: f64, top: f64, outer: f64) {
    let (middle, rise) = (part.len / 2., top - foot);
    let slope = js::atan2(rise, 13.2);
    for e in SIDES {
        part.at(Mat::GLASS, 0., top + 1.52, 2. * outer - 8., 3.07, 0x78a29a, 0.062, middle + e * 5.);
        for s in SIDES {
            let x = s * (outer - 2.42);
            for j in js::range(0., 40.) {
                let h = rise * (j + 1.) / 40.;
                part.at(Mat::GRANITE, x, foot + h / 2., 3.06, h, 0x93b0a4, 0.34, middle + e * (18.2 - 0.33 * (j + 0.5)));
            }
            for k in SIDES {
                for height in [0.64, 1.04] {
                    let y = foot + rise / 2. + height;
                    part.part(Mat::STEEL, x + k * 1.52, y, 0.047, 0.047, IVORY, js::hypot(&[13.2, rise]), middle + e * 11.6, 0., e * slope);
                }
            }
        }
    }
}
fn other_line(b: &Batch, metro: bool) {
    let path = if metro { UPPER } else { LOWER };
    let frame = if metro { ORANGE } else { GREEN };
    let outer = if metro { 7.78 } else { 10.71 };
    let roof = if metro { 5.26 } else { 3.8 };
    let cols = if metro { 5.64 } else { outer };
    for i in js::range(1., path.len() as f64) {
        let [x, z, y] = path[(i - 1.) as usize];
        let [v, w, h] = path[i as usize];
        let part = section(b, [x, z], [v, w]);
        let len = part.len;
        let station = if metro { i >= 8. && i <= 17. } else { i >= 10. && i <= 17. };
        let hall = !metro && i == 14.;
        let width = if station { outer } else { 4.52 };
        let deck = (h + y) / 2.;
        let pitched = |u: f64, top: f64, span: f64, height: f64, material: Mat, color: u32| {
            let at = v3((x + v) / 2. + u * (w - z) / len, deck + top, (z + w) / 2. - u * (v - x) / len);
            let size = v3(span, height, len + js::min(0.94, js::abs(u) * 0.146 + 0.17));
            b.add(&SHAPES.unit, material, &pose(at, -js::atan2(h - y, len), js::atan2(v - x, w - z), 0., size), color);
        };
        let joint = !metro && (i == 1. || i == (path.len() as f64) - 1.);
        // Line 3 has stairs to its hall here as well, a little south of the middle.
        let well = !WEB_LOOK && metro && i == 13.;
        let pierced = |over: f64, l: f64, r: f64, y: f64, h: f64, key: Mat, color: u32| {
            pierce(-over / 2., len + over / 2., l, r, &[Well::new(WELL, STAIR_HALF)], &[-WELL_AXIS, WELL_AXIS], |from, to, l, r| {
                part.at(key, (l + r) / 2., y, r - l, h, color, to - from, (from + to) / 2.);
            });
        };
        if well {
            pierced(0.17, -width, width, deck - 1.03, 1.28, Mat::CEMENT, 0x8e8983);
        } else {
            pitched(0., if joint { -1.29 } else { -1.03 }, width * 2., if joint { 0.76 } else { 1.28 }, Mat::CEMENT, 0x8e8983);
        }
        let count = js::ceil(len / 26.);
        for j in js::range(0., count) {
            let t = len * (j + 0.5) / count;
            // The short southern link is borne by Dongho Bridge. Keep the
            // parallel approach to Hannam clear of the road on the uphill side.
            if metro && (i == 14. || i == (path.len() as f64) - 1.) {
                continue;
            }
            let foot = if station && metro { 22.3 } else { y + (h - y) * t / len - 1.55 };
            let entry = metro && i == 12.;
            let offset = if !metro && x < 3433. {
                -3.48
            } else if entry {
                1.34
            } else {
                0.
            };
            part.at(
                Mat::COLUMN,
                offset,
                foot / 2.,
                if offset != 0. { 2.05 } else { 3.26 },
                foot,
                if entry { ORANGE } else { 0xa49e93 },
                1.99,
                t,
            );
            part.at(Mat::CEMENT, 0., foot - 0.33, width * 1.9, 0.74, METAL, 2.01, t);
        }
        for s in SIDES {
            scenery_track(b, path[(i - 1.) as usize], path[i as usize], s, metro, i, station);
            if !station {
                pitched(s * 4.46, if joint { -0.44 } else { -0.18 }, 0.17, if joint { 1.25 } else { 0.73 }, Mat::CEMENT, 0x888a89);
                pitched(s * 4.46, 0.99, 0.058, 0.061, Mat::STEEL, METAL);
                let n = js::ceil(len / 5.);
                for j in js::range(0., n) {
                    part.at(Mat::STEEL, s * 4.46, y + (h - y) * j / n + 0.47, 0.061, 1.12, METAL, 0.073, len * j / n);
                }
                continue;
            }
            if well {
                let (l, r) = if s < 0. { (-outer, -3.7) } else { (3.7, outer) };
                pierced(0.61, l, r, deck + 0.39, 1.51, Mat::BASE, IVORY);
                let (x, top) = (s * WELL_AXIS, deck + 1.145);
                hall_steps(top, HALL_FLOOR, |key, t, u, y, [w, h, l], c| part.at(key, x + u, y, w, h, c, l, WELL + t));
                for k in SIDES {
                    part.at(Mat::BASE, x + k * 1.09, top + 0.48, 0.12, 0.96, IVORY, 14.11, WELL);
                }
                part.at(Mat::STEEL, x, top + 0.49, 2.25, 0.98, METAL, 0.09, WELL + 7.);
            } else {
                part.long(Mat::BASE, s * (outer + 3.7) / 2., deck + 0.39, outer - 3.7, 1.51, IVORY, len + 0.61);
            }
            part.long(Mat::GLASS, s * 3.84, deck + 2.43, 0.079, 2.63, 0x79acbc, len + 0.26);
            part.long(Mat::BASE, s * 3.84, deck + 3.74, 0.22, 0.47, IVORY, len + 0.26);
            part.long(Mat::PAINT, s * outer, deck + 1.64, 0.22, 1., frame, len + 0.8);
            part.long(Mat::GLASS, s * outer, deck + 3.03, 0.128, 2.12, 0x76999d, len + 0.77);
            let n = js::ceil(len / 3.6);
            for j in js::range(0., n) {
                part.at(Mat::STEEL, s * outer, deck + 2.73, 0.107, 2.95, METAL, 0.09, j * len / n);
            }
            if metro {
                part.long(Mat::BASE, s * (outer + cols) / 2., deck + 4.79, outer - cols + 0.25, 0.92, 0xb7bab3, len + 0.82);
            }
        }
        if !station {
            let n = js::ceil(len / 45.);
            for j in js::range(0., n) {
                let t = len * (j + 0.5) / n;
                let at = y + (h - y) * t / len;
                for s in SIDES {
                    part.at(Mat::STEEL, s * 3.45, at + 3.1, 0.17, 6.56, METAL, 0.23, t);
                }
                part.at(Mat::STEEL, 0., at + 6.32, 7.46, 0.19, METAL, 0.21, t);
                for s in SIDES {
                    part.at(Mat::BASE, s * 1.99, at + 5.77, 0.05, 1.17, DARK, 0.05, t);
                }
            }
        } else if hall {
            part.long(Mat::BASE, 0., deck + 11.2, 22.24, 0.38, 0xb4bcb8, len + 0.37);
            part.long(Mat::PAINT, 0., deck + 7.36, 22., 0.66, RED, 10.);
            if !WEB_LOOK {
                overhead_stairs(&part, deck + 1.145, deck + 7.69, outer);
            }
            for s in SIDES {
                if WEB_LOOK || s < 0. {
                    part.long(Mat::GLASS, s * outer, deck + 7.15, 0.15, 7.76, 0x579280, len + 0.34);
                    part.long(Mat::PAINT, s * outer, deck + 9.79, 0.23, 2.24, SMOKE, len + 0.34);
                } else {
                    // The walkway comes in between a post and the pane beside it.
                    let (a, z) = (-0.17, len + 0.17);
                    let wall = |key: Mat, w: f64, color: u32, [from, to, low, high]: [f64; 4]| {
                        part.at(key, outer, deck + (low + high) / 2., w, high - low, color, to - from, (from + to) / 2.);
                    };
                    for pane in [[a, z, 3.27, 7.03], [a, 15.1, 7.03, 9.75], [19.35, z, 7.03, 9.75], [a, z, 9.75, 11.03]] {
                        wall(Mat::GLASS, 0.15, 0x579280, pane);
                    }
                    for band in [[a, 15.1, 8.67, 10.91], [15.1, 19.35, 9.75, 10.91], [19.35, z, 8.67, 10.91]] {
                        wall(Mat::PAINT, 0.23, SMOKE, band);
                    }
                }
                part.at(Mat::GLASS, 0., deck + 9.41, 2. * outer, 3.2, 0x8fadb7, 0.17, if s < 0. { 0. } else { len });
                for j in js::range_to(0., 8.) {
                    part.at(Mat::PAINT, s * outer, deck + 7.1, 0.27, 8.1, GREEN, 0.22, len * j / 8.);
                }
            }
        } else {
            let path: [[f64; 2]; 11] = std::array::from_fn(|k| {
                let angle = k as f64 * PI / 10.;
                [cols * js::cos(angle), deck + roof + (if metro { 5.01 } else { 4.55 }) * js::sin(angle)]
            });
            part.arc_long(&path, if metro { 0xaababc } else { 0xadafae }, 0.157, len + 0.67);
            let n = js::ceil(len / (if metro { 3.5 } else { 5. }));
            for j in js::range(0., n) {
                part.arc_at(&path, frame, 0.26, 0.138, len * j / n);
            }
            // Close the platform ends, leaving a full-height opening over
            // both tracks. Keep the same exposed edge truss in the far view.
            let first = if metro { 8. } else { 10. };
            if i == first || i == 17. {
                let t = if i == first { -0.36 } else { len + 0.36 };
                part.arc_at(&path, frame, 0.27, 0.18, t);
                for s in SIDES {
                    part.at(Mat::GLASS, s * (outer + 3.7) / 2., deck + 2.68, outer - 3.7, 2.97, 0x81aeb2, 0.11, t);
                    part.at(Mat::PAINT, s * (outer + 3.7) / 2., deck + 3.81, outer - 3.7, 0.23, frame, 0.18, t);
                    part.at(Mat::PAINT, s * cols, deck + roof / 2., 0.24, roof, frame, 0.22, t);
                    if metro {
                        part.at(Mat::PAINT, s * (outer + cols) / 2., deck + 4.75, outer - cols + 0.25, 0.98, IVORY, 0.12, t);
                    }
                }
            }
        }
    }
}
/// The walkable part of the Line 3 hall on piece `i` of `UPPER`.
fn open_hall(part: &Section, i: f64, labels: &Signs) {
    let end = part.len + 0.36;
    let from = if i == 12. { part.len - 4. } else { -0.36 };
    if i == 12. {
        part.at(Mat::BASE, 0., 24.52, 15.39, 4.32, 0xb9b6ac, from + 0.36, (from - 0.36) / 2.);
    }
    part.at(Mat::BASE, 0., (22.3 + HALL_FLOOR) / 2., 15.39, HALL_FLOOR - 22.3, 0xb9b6ac, end - from, (from + end) / 2.);
    for s in SIDES {
        part.run(Mat::STRIP, s * 3.5, 26.06, 0.09, 0.05, 0xf5f7eb);
        // The way out ends at a screen straight ahead of the stairs. The way
        // to the other line runs on between the two.
        if i == 14. {
            part.at(Mat::GLASS, s * 4.85, HALL_FLOOR + 1.05, 5.69, 2.1, 0x9ab4bd, 0.06, 2.);
            part.at(Mat::STEEL, s * 4.85, HALL_FLOOR + 2.13, 5.69, 0.07, METAL, 0.1, 2.);
            part.at(Mat::STEEL, s * 2.03, HALL_FLOOR + 1.08, 0.08, 2.16, METAL, 0.1, 2.);
            part.at(labels.exit, s * 4.85, HALL_FLOOR + 1.7, 2.39, 0.6, 0xffffff, 0.12, 2.);
        }
    }
    if i == 17. {
        part.at(Mat::TILE, 0., 25.05, 15.7, 2.7, 0xd2c6b2, 0.16, part.len + 0.28);
    }
}
fn upper_hall(b: &Batch, labels: &Signs) {
    let land = verge_land(&b.course);
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    // The concourse is tucked under the curved platforms. Vertical cores and
    // access stairs follow OSM 154828/154933-series footways and exit nodes.
    for i in js::range_to(8., 17.) {
        let [x, z, _] = UPPER[(i - 1.) as usize];
        let [u, v, _] = UPPER[i as usize];
        let part = section(b, [x, z], [u, v]);
        let len = part.len;
        part.long(Mat::CEMENT, 0., 22.02, 16.49, 0.57, 0xa7a397, len + 0.76);
        // The hall is open from the stairs to the walkway to K114.
        if WEB_LOOK || i < 12. {
            part.long(Mat::BASE, 0., 24.52, 15.39, 4.32, 0xb9b6ac, len + 0.72);
        } else {
            open_hall(&part, i, labels);
        }
        for s in SIDES {
            let mouth = !WEB_LOOK && i == 17. && s > 0.;
            if mouth {
                let (a, z) = (-0.36, len + 0.36);
                for [from, to, low, high] in
                    [[a, 4.6, 22.37, 26.39], [11.75, z, 22.37, 26.39], [4.6, 11.75, 22.37, 23.7], [4.6, 11.75, 25.85, 26.39]]
                {
                    part.at(Mat::TILE, s * 7.84, (low + high) / 2., 0.26, high - low, 0xd2c6b2, to - from, (from + to) / 2.);
                }
                for [from, to] in [[a, 4.6], [11.75, z]] {
                    part.at(Mat::PAINT, s * 7.99, 24.94, 0.14, 1.21, 0x394d57, to - from, (from + to) / 2.);
                }
            } else {
                part.long(Mat::TILE, s * 7.84, 24.38, 0.26, 4.02, 0xd2c6b2, len + 0.72);
                part.long(Mat::PAINT, s * 7.99, 24.94, 0.14, 1.21, 0x394d57, len + 0.71);
            }
            for h in [22.23, 22.42] {
                part.long(Mat::PAINT, s * 8., h, 0.14, 0.14, if h > 22.3 { BLUE } else { ORANGE }, len + 0.74);
            }
            let n = js::ceil(len / 2.04);
            for j in js::range(0., n) {
                if mouth && j * len / n > 4.5 && j * len / n < 11.85 {
                    continue;
                }
                part.at(Mat::BASE, s * 8.04, 24.94, 0.123, 1.25, METAL, 0.136, j * len / n);
            }
        }
    }
    // The shop under the station by the subway stairs. KRIC 4099, photo 105.
    let shop = section(b, [3473.5, 2698.], [3480.7, 2716.5]);
    shop.at(Mat::COLUMN, -5.82, 14.8, 0.82, 13.6, ORANGE, 0.87, -5.43);
    shop.run(Mat::TILE, 0., 17.61, 9.64, 8.72, 0xc9b9ad);
    for s in SIDES {
        shop.run(Mat::PAINT, s * 4.86, 15.71, 0.156, 4.66, SMOKE);
        for j in js::range(0., 13.) {
            shop.at(Mat::STEEL, s * 5., 15.61, 0.157, 4.41, IVORY, 0.093, j * shop.len / 13.);
        }
        shop.run(Mat::BASE, s * 5., 18.19, 0.18, 0.99, 0xdbd9d1);
        for j in js::range(0., 3.) {
            shop.run(Mat::STRIP, s * 4.99, 14.91 + 0.65 * j, 0.1, 0.061, IVORY);
        }
    }
    shop.at(Mat::STEEL, 0., 18.17, 9.91, 1.82, IVORY, 0.18, -0.12);
    if labels.daiso.is_some() {
        shop.at(labels.daiso.unwrap(), 0., 18.09, 8.87, 1.55, 0xffffff, 0.074, -0.24);
    }
    shop.at(Mat::PAINT, 0., 15.12, 9.77, 4.21, 0x334856, 0.14, -0.08);
    for j in js::range_to(-3., 3.) {
        let u = 1.34 * j;
        shop.at(Mat::STEEL, u - 0.64, 15.17, 0.063, 4.21, METAL, 0.165, -0.17);
        for i in js::range(0., 5.) {
            let y = 14.18 + i * 0.43;
            if js::abs(u) < 0.1 {
                continue;
            }
            shop.at(Mat::BASE, u, y, 1.24, 0.053, IVORY, 0.129, -0.182);
            for k in js::range_to(-2., 2.) {
                let tone = [0xb0bd9d, 0xb16146, 0xd5b973, 0x67adcb, 0xe3d8aa][((i + j + k + 5.) % 5.) as usize];
                shop.at(Mat::DIM, u + k * 0.223, y + 0.179, 0.165, 0.298, tone, 0.094, -0.19);
            }
        }
        shop.at(Mat::GLASS, u, 15.45, 1.24, 3.54, 0xbfd7db, 0.036, -0.287);
        shop.at(Mat::STRIP, u, 16.79, 1.24, 0.078, IVORY, 0.048, -0.302);
    }
    // The ground mesh has a dip next to the road cut. Carry the whole
    // forecourt down to grade, including its return under the shopfront.
    let floor = |x: f64, z: f64| js::max(11., js::min(16., ground.map_or(13.2, |g| g(x, z)) + 0.14));
    let apron = js::max(13.34, floor(3473., 2697.));
    shop.run(Mat::CEMENT, 0., 4. + apron / 2., 10.2, apron - 8., 0x999890);
    for i in js::range(0., 11.) {
        shop.at(
            Mat::CEMENT,
            0.,
            4. + apron / 2. - i * 0.085,
            11.7,
            apron - 8. - i * 0.17,
            if i != 0. { 0x989285 } else { 0xb3ac9d },
            4.86 + i * 0.325,
            -2.36 - i * 0.1625,
        );
    }
    shop.at(Mat::BUMPS, 0., apron + 0.015, 0.38, 0.03, 0xe6b531, 4.21, -2.45);
    // Footbridges to the two split stairs at exits 1/2 and 5/6. The last one
    // stops at the wall of the open hall.
    let south = if WEB_LOOK { [3510., 2765.] } else { [3504.4, 2766.7] };
    for [a, p] in [[[3479., 2692.], [3494., 2687.]], [[3475., 2693.], [3460., 2697.5]], [south, [3493., 2770.]]] {
        let part = section(b, a, p);
        let len = part.len;
        part.long(Mat::CEMENT, 0., 21.83, 4.26, 0.76, 0x9f9686, len + 0.43);
        part.long(Mat::BASE, 0., 25.35, 4.46, 0.2, 0xadb2b4, len + 0.35);
        for s in SIDES {
            part.at(Mat::GLASS, s * 2., 23.69, 0.11, 3.21, SMOKE, len - 2., (len - 2.) / 2.);
            part.run(Mat::PAINT, s * 2.1, 21.63, 0.25, 0.71, ORANGE);
            for j in js::range_to(0., 5.) {
                part.at(Mat::STEEL, s * 2., 23.69, 0.15, 3.19, METAL, 0.156, len * j / 5.);
            }
            part.at(Mat::PAINT, s * 1.45, 16.65, 0.56, 10.1, ORANGE, 0.64, len - 1.3);
        }
    }
    // Keep the two flights to exits 5 and 6 just east of the service lane.
    // The centre of that lane overlaps the original entrance nodes in the
    // lower-resolution streets layer. Preserve the shared top landing
    // and leave space beside the utility span from (3449.5,2680.8).
    for [a, p] in [
        [[3460., 2697.5], [3453.4, 2680.]],
        [[3460., 2697.5], [3467.1, 2717.]],
        [[3494., 2687.], [3486., 2654.]],
        [[3493., 2770.], [3479., 2742.]],
    ] {
        let part = section(b, a, p);
        let len = part.len;
        let walk = js::max(0., len - 16.64);
        let pause = 1.12;
        let run = (len - walk - 2. * pause) / 3.;
        let street = p[1] >= 2717.;
        let level = if street { 13.36 } else { floor(p[0], p[1]) };
        let fall = (22.21 - level) / 3.;
        let n = js::ceil(fall / 0.172);
        let rail = |start: f64, y: f64, l: f64, drop: f64| {
            let tilt = js::atan2(drop, l);
            let length = js::hypot(&[l, drop]) + 0.056;
            let count = js::ceil(l / 1.4);
            for s in SIDES {
                for (offset, h, key, c) in
                    [(-0.19, 0.53, Mat::PAINT, 0xb95936), (0.54, 0.047, Mat::STEEL, METAL), (1.06, 0.072, Mat::STEEL, IVORY)]
                {
                    part.part(key, s * 1.86, y + offset - drop / 2., 0.118, h, c, length, start + l / 2., 0., tilt);
                }
                for i in js::range(0., count) {
                    part.at(Mat::STEEL, s * 1.86, y + 0.51 - i * drop / count, 0.066, 1.12, METAL, 0.066, start + i * l / count);
                }
            }
        };
        if walk != 0. {
            part.at(Mat::CEMENT, 0., 21.83, 3.72, 0.76, IVORY, walk + 0.03, walk / 2.);
            for t in js::upto(11., walk, 15.) {
                part.at(Mat::COLUMN, 0., 16.18, 1.34, 10.9, METAL, 1.43, t);
            }
            rail(0., 22.21, walk, 0.);
        }
        for flight in js::range(0., 3.) {
            let start = walk + (run + pause) * flight;
            let y = 22.21 - fall * flight;
            rail(start, y, run, fall);
            for i in js::range(0., n) {
                let top = y - fall * (i + 1.) / n;
                let t = start + (i + 0.5) * run / n;
                part.at(Mat::CEMENT, 0., top - 0.24, 3.69, 0.48, 0x918f87, run / n + 0.017, t);
                part.at(Mat::BASE, 0., top - 0.008, 3.66, 0.038, 0x655f55, 0.043, t + run / (2. * n) - 0.009);
            }
            if flight < 2. {
                let h = y - fall;
                part.at(Mat::CEMENT, 0., h - 0.24, 3.69, 0.48, 0xa09c94, pause + 0.033, start + run + pause / 2.);
                part.at(Mat::COLUMN, 0., (h + 8.) / 2., 1.1, h - 8., METAL, 0.96, start + run + pause / 2.);
                rail(start + run, h, pause, 0.);
            }
        }
        part.at(Mat::BUMPS, 0., level + 0.012, 3.71, 0.024, 0xf0c05a, 0.37, len + 0.35);
        for i in js::range(0., if street { 1. } else { 3. }) {
            part.at(
                Mat::CEMENT,
                0.,
                4. + level / 2. - i * 0.085,
                3.82,
                level - 8. - i * 0.17,
                0xafa99d,
                1.78 + i * 0.29,
                len + 0.44 + i * 0.145,
            );
        }
    }
    // Join the two landings to the edge of the mapped pavement. Neither
    // extension reaches into the traffic lanes or the Dongho-ro supports.
    for [p, q] in [[[3467.68, 2717.9], [3464.57, 2719.71]], [[3478.7, 2742.], [3477.03, 2737.35]]] {
        let part = section(b, p, q);
        let len = part.len;
        part.long(Mat::CEMENT, 0., 10.66, 2.73, 5.32, 0x99968e, len + 0.23);
        part.run(Mat::GRANITE, 0., 13.326, 2.72, 0.022, 0xbab8ad);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Model;
    use crate::oracle::{Value, check, course, model};
    use crate::scene::dobong::jangam_station;
    use crate::scene::stations::dobongsan::dobongsan_station;
    use crate::scene::hanyang_platform::hanyang_platform;
    use crate::scene::hanyang_seoul::hanyang_seoul;
    use crate::scene::hanyang_yard::{Overlay, hanyang_overlay, hanyang_side};
    use crate::scene::jayang::jayang_station;
    use crate::scene::konkuk::konkuk_hall;
    use crate::scene::seongsu::junction_tracks;
    use crate::scene::verge::{VergeLand, set_verge_land};
    use crate::seoul::seongsu::{Roads, seongsu_cell, yard_cell};
    use std::sync::Arc;

    /// `ground` of scripts/port/cases/scene/roads.mjs.
    fn ground(x: f64, z: f64) -> f64 {
        14. + js::floor(x / 64.) % 7. * 0.83 + js::floor(z / 96.) % 5. * 1.17 + 0.001 * (x % 64.)
    }
    fn set_land(c: &Course) {
        let land = VergeLand { roof_at: None, street: None, yard: None, planting_clear: Box::new(|_, _, _| true), ground: Some(Box::new(ground)), rail_pier_clear: None, water: None, joins: None };
        set_verge_land(c, land);
    }

    /// With `PORT_COST` set, print the time of the first build and
    /// the median of nine more.
    ///
    /// ```sh
    /// PORT_COST=1 cargo test -p seoul-port --release --lib -- oksu_ --nocapture
    /// ```
    pub(crate) fn cost(name: &str, build: impl Fn() -> Model) -> Model {
        if std::env::var_os("PORT_COST").is_some() {
            let first = spent(&build);
            let mut times = [(); 9].map(|_| spent(&build));
            times.sort_by(f64::total_cmp);
            println!("{name}: first {first:.2} ms, then median {:.2} ms, worst {:.2} ms", times[4], times[8]);
        }
        build()
    }
    /// Processor time of this thread in milliseconds, which other programs
    /// hardly change.
    pub(crate) fn spent<T>(work: impl FnOnce() -> T) -> f64 {
        #[repr(C)]
        struct Time {
            seconds: i64,
            nanoseconds: i64,
        }
        unsafe extern "C" {
            fn clock_gettime(clock: i32, out: *mut Time) -> i32;
        }
        let now = || {
            let mut t = Time { seconds: 0, nanoseconds: 0 };
            // SAFETY: `t` has the layout of `struct timespec` on 64-bit
            // Apple systems, where 16 is CLOCK_THREAD_CPUTIME_ID.
            assert_eq!(unsafe { clock_gettime(16, &mut t) }, 0);
            t.seconds as f64 * 1e3 + t.nanoseconds as f64 / 1e6
        };
        let start = now();
        std::hint::black_box(work());
        now() - start
    }

    /// Every station module of the eastern lines.
    #[test]
    fn same_as_web() {
        check("scene/east-stations", |case, input| {
            let kit = Surfaces::open();
            // Jayang draws its walls with the tiles of the finishes.
            crate::scene::platform_finish::finish_materials(&kit);
            if case.starts_with("junction") {
                let pair = [0, 1, 2, 3].map(|i| course(&input["roads"][i]));
                let mut c = Arc::into_inner(course(input)).unwrap();
                Arc::make_mut(&mut c.track).seongsu = Some(Roads::new(move || pair.each_ref().map(Arc::clone)));
                let c = Arc::new(c);
                set_land(&c);
                let mut out = vec![];
                for a in js::upto(-480., c.length + 400., 60.) {
                    let b = Batch::new(&c, &kit, "");
                    let cells = [seongsu_cell(&c, a, a + 60.), yard_cell(&c, a, a + 60.)];
                    let cells: Vec<_> = cells.into_iter().flatten().collect();
                    for j in &cells {
                        junction_tracks(&b, j, a, a + 60.);
                    }
                    if !cells.is_empty() {
                        out.push(Value::List(vec![a.into(), model(&b.finish(), &kit)]));
                    }
                }
                return Value::List(out);
            }
            let c = course(input);
            let st = &c.stations[input["index"].num() as usize];
            if case.starts_with("overlay") {
                let row = |r: &[f64]| match hanyang_overlay(&c, [r[0], r[1], r[2], r[3]], &ground) {
                    Overlay::Keep => Value::from("mapped"),
                    Overlay::Remove => Value::Null,
                    Overlay::Lead { row: [x, z, u, v], y, h } => [x, z, u, v, y, h].into(),
                };
                let rows = input["rows"].nums().chunks_exact(4).map(row).collect();
                let side = js::upto(-300., 450., 3.7).flat_map(|t| [-1., 1.].map(|s| hanyang_side(&c, st.d + t * c.dir, s)));
                return Value::object([("side", Value::F64(side.collect())), ("rows", Value::List(rows))]);
            }
            if input["land"].bool() {
                set_land(&c);
            }
            let labels = &Signs::stand_in(&kit, false);
            let n = |k: &str| input[k].num();
            let (f, gap, lo, hi) = (n("f"), n("gap"), n("lo"), n("hi"));
            let aprons: Vec<_> = input["aprons"].nums().chunks_exact(3).map(|p| Apron { left: p[0], right: p[1], fence: p[2] }).collect();
            let build = || {
                let batch = Batch::new(&c, &kit, "");
                let b = &batch;
                let bench = |d: f64, x: f64, s: f64| b.box_(Mat::BASE, d, x, s, 1., 2., 3., 0x123456);
                match case.split(" out").next().unwrap().split(" back").next().unwrap() {
                    "jayang" => jayang_station(b, st, labels, f, gap),
                    "oksu" | "oksu Gyeongui" => oksu_station(b, st, &aprons, labels, f, gap, &bench),
                    "hanyang Seoul" => hanyang_seoul(b, st, lo, hi, f),
                    "hanyang Ansan" | "hanyang Suin" => hanyang_platform(b, st, n("a"), n("z"), lo, hi, &aprons),
                    "konkuk" => konkuk_hall(b, st, lo, hi, f),
                    "dobongsan" => dobongsan_station(b, st, &aprons, labels, f, &|x| b.box_(Mat::BASE, st.d, x, 4., 1., 2., 3., 0x123456)),
                    "jangam" => jangam_station(b, st, &aprons[0], labels, f),
                    name => panic!("{name}"),
                }
                batch.finish()
            };
            model(&cost(case, build), &kit)
        });
    }
}
