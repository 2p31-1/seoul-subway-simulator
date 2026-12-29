//! `src/scene/seoul-landmarks.ts`: the buildings of Seoul that are known by
//! shape, and the rules for which of them stay visible from afar.
use super::evening_glow::kindled;
use super::geometry::{Batch, PI, UNITS};
use super::hanyang_seoul::on_hanyang_hill;
use super::land::Surface;
use super::materials::LightMode;
use super::seoul_facades::SeoulBlock;
use crate::canvas::{Align, Font, Gradient, Pen, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Material, Program, Surfaces, mat};
use std::sync::{Arc, LazyLock};

/// Centres from the same OSM footprints as seoul-buildings.bin. Keep these
/// independent of the track direction and the line that streams the tile.
pub const ESTATES: [&str; 4] = ["가 람", "푸른마을", "너른한강", "북한강"];
#[rustfmt::skip]
const ICHON: [(usize, &[(f64, f64)]); 4] = [
    (0, &[(-1950., 4624.), (-2012., 4562.), (-2076., 4499.), (-2124., 4420.)]),
    (1, &[(-1705., 4669.), (-1736., 4683.), (-1745., 4645.), (-1796., 4649.), (-1783., 4694.), (-1741., 4713.)]),
    (2, &[(-1834., 4733.), (-1768., 4762.), (-1684., 4782.), (-1616., 4792.)]),
    (3, &[(-2139., 4339.), (-2144., 4262.)]),
];
pub fn ichon_estate(x: f64, z: f64) -> Option<usize> {
    if x >= -1600. || x <= -2160. || z <= 4200. || z >= 4810. {
        return None;
    }
    ICHON.iter().find(|e| e.1.contains(&(x, z))).map(|e| e.0)
}

/// SeoulLand samples its 64 m DEM on a 4096 m / 128 mesh. Follow the two
/// rendered triangles rather than the bilinear patch above/below their seam.
pub fn pavement(land: &(impl Surface + ?Sized), x: f64, z: f64) -> f64 {
    // SeoulLand already interpolates the finer mesh at the campus. Sampling
    // its 32 m corners again would suspend trees over Wangsimni-ro.
    // The corners beside the paved plaza of Guro Digital Complex lie in the open stream.
    if on_hanyang_hill(x, z) || super::streams::on_guro_plaza(x, z) {
        return land.ground(x, z);
    }
    let (u, v) = ((x / 32.).floor() * 32., (z / 32.).floor() * 32.);
    let (a, b) = ((x - u) / 32., (z - v) / 32.);
    let (p, q) = (land.ground(u + 32., v), land.ground(u, v + 32.));
    if a + b <= 1. {
        land.ground(u, v) * (1. - a - b) + p * a + q * b
    } else {
        land.ground(u + 32., v + 32.) * (a + b - 1.) + p * (1. - b) + q * (1. - a)
    }
}

/// Include the riverfront apartment slabs as well as the office towers.
/// A height cut alone leaves the 63 Building standing on an empty island.
pub fn on_horizon(x: f64, z: f64, height: f64) -> bool {
    height >= 110. || height >= 33. && (-5230. ..=-3170.).contains(&x) && (3950. ..=5540.).contains(&z)
}

/// Over the river the haze keeps some contrast between the towers. The
/// program is translated from `skylineFog`; glass and exterior steel recede
/// together. Both materials share its name, one lit and one not.
const CLADDING: Mat = mat("Tower cladding");
const LUMINAIRES: Mat = mat("Tower luminaires");
fn finish(kit: &Surfaces, lit: bool) -> Mat {
    let key = if lit { LUMINAIRES } else { CLADDING };
    if !kit.has(key) {
        let program = |m: Material| m.with_program(Program("river-skyline"), vec![]);
        if lit {
            kit.set("Tower luminaires", program(Material::basic()));
        } else {
            kit.set("Tower cladding", program(Material { roughness: 0.61, ..Material::standard() }));
        }
    }
    key
}

static PAD: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[1., 1., 1., 24.]).bound()));
/// Apart from the unit box of `Batch`, so the roofs keep a draw of their own.
static SLAB: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
static GABLE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let shape = Shape::from_points(&[v2(-0.5, 0.), v2(0.5, 0.), v2(0., 1.)]);
    Arc::new(ShapeGeometry(&shape, 12).bound())
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tower {
    Parc,
    Ifc,
    Conrad,
}
pub fn tower_type(x: f64, z: f64) -> Option<Tower> {
    let at = |list: &[(f64, f64)]| list.contains(&(x, z));
    if at(&[(-4487., 4366.), (-4432., 4323.)]) {
        Some(Tower::Parc)
    } else if at(&[(-4590., 4444.), (-4702., 4531.), (-4611., 4546.)]) {
        Some(Tower::Ifc)
    } else if at(&[(-4540., 4509.)]) {
        Some(Tower::Conrad)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hotel {
    Fins,
    Bridge,
    Bands,
    Podium,
}
/// OSM ways 454119919–921, 610238791 and 639333913. The hotel bridge's
/// min_height is lost in buildings.bin. Retain the void under Sky Kingdom.
/// Cladding rhythm estimated from https://sports.khan.co.kr/article/202503280921013
pub fn dragon_city(x: f64, z: f64) -> Option<Hotel> {
    match (x as i32, z as i32) {
        _ if x.fract() != 0. || z.fract() != 0. => None,
        (-1504, 3756) | (-1425, 3774) => Some(Hotel::Fins),
        (-1463, 3769) => Some(Hotel::Bridge),
        (-1311, 3798) => Some(Hotel::Bands),
        (-1377, 3783) => Some(Hotel::Podium),
        _ => None,
    }
}
pub fn hotel_trim(b: &Batch, row: &SeoulBlock, ground: f64) {
    let SeoulBlock { x, z, w, l, yaw, h, .. } = *row;
    let part = dragon_city(x, z);
    let angle = yaw * 0.001;
    let (c, s) = (js::cos(angle), js::sin(angle));
    let slab = |u: f64, v: f64, y: f64, width: f64, height: f64, depth: f64, color: u32| {
        b.block(Mat::BASE, x + c * u - s * v, ground + y, z + s * u + c * v, width, height, depth, color, -angle)
    };
    let trim = 0xe5dcca;
    let bridge = part == Some(Hotel::Bridge);
    if bridge {
        slab(0., 0., 110.4, w + 0.6, 0.8, l + 0.5, 0x4a5156);
        slab(0., 0., h - 0.28, w + 0.6, 0.56, l + 0.5, 0x61696b);
    }
    for side in [-1., 1.] {
        let v = side * l / 2.;
        if part == Some(Hotel::Bands) {
            for i in 1..20 {
                let width = w - 13. - if i % 4 == 0 { 11. } else { 0. };
                slab((width - w) / 2., v + side * 0.34, i as f64 * h / 20., width, 1.38, 0.88, 0x23333c);
            }
            slab(w / 2. - 6., v, h / 2., 12., h, 0.6, 0x49515a);
            for i in 0..4 {
                slab(w / 2. - 1.6 - 2.9 * i as f64, v + side * 0.36, h / 2., 1.4, h - 0.8, 0.32, 0x92a7b3);
            }
        } else {
            let start = if bridge { 110. } else { 0. };
            let height = if bridge {
                4.
            } else if part == Some(Hotel::Podium) {
                7.
            } else {
                h
            };
            let bays = js::round(w / 3.9);
            for j in 0..=bays as i32 {
                let u = (j as f64 / bays - 0.5) * (w - 1.);
                slab(u, v + side * 0.45, start + height / 2., 1., height, 1.6, trim);
                if bridge {
                    slab(u, v + side * 0.45, h - 2., 1., 4., 1.6, trim);
                }
            }
        }
    }
}

const MARKET_SIGN: Mat = mat("noryangjin-market");

pub(super) fn draw_market_sign(ctx: &Pen, w: f64, h: f64) {
    let mut blue = Gradient::linear(0., 0., 0., h);
    blue.add_color_stop(0., css("#275896"));
    blue.add_color_stop(1., css("#0c255d"));
    ctx.set_fill_style(blue);
    ctx.fill_rect(0., 0., w, h);
    ctx.set_fill_style(css("#fff"));
    ctx.set_text_align(Align::Center);
    ctx.set_font(Font::new(&["Noto Sans KR", "sans-serif"], 700, 92.));
    ctx.fill_text("노량진수산시장", w / 2., 89., None);
    ctx.set_font(Font::new(&["sans-serif"], 700, 19.));
    ctx.fill_text("N O R Y A N G J I N   F I S H E R I E S   W H O L E S A L E   M A R K E T", w / 2., 116., None);
    for x in [26., 853.] {
        ctx.set_stroke_style(css("#87d5ed"));
        ctx.set_line_width(7.);
        ctx.begin_path();
        ctx.move_to(x, 67.);
        ctx.bezier_curve_to(x + 52., 4., x + 86., 84., x + 146., 32.);
        ctx.bezier_curve_to(x + 95., 112., x + 53., 37., x, 85.);
        ctx.stroke();
    }
}
/// The blue end banners are visible along the track, including after dark.
/// https://sjhitec.co.kr/galleryboard/?bmode=view&idx=6644056
/// https://minio.nculture.org/amsweb-opt/multimedia_assets/118/28918/8834/c/28918-full-size.jpg
fn market_lettering(b: &Batch) -> Mat {
    if !b.kit.has(MARKET_SIGN) {
        let map = canvas_map(1024., 128., draw_market_sign);
        b.kit.sign("noryangjin-market", &Arc::new(map), 0.88);
    }
    b.own_sign(MARKET_SIGN);
    MARKET_SIGN
}

/// OSM way 606419988, omitted by the extractor's 190 m limit. Local
/// origin at the southwest corner. Two glazed wings flank the open deck.
/// Heights and raked roof edges estimated from the architects' rail view
/// https://www.spacea.com/renew/works_detail.html?idx=645
pub fn noryangjin_market(b: &Batch, ground: f64, mode: LightMode) {
    let yaw = js::atan(0.199);
    let (c, s) = (js::cos(yaw), js::sin(yaw));
    let day = mode == LightMode::Day;
    let at = |u: f64, v: f64, h: f64| v3(-3693.6 + c * u + s * v, ground + h, 5736.9 - s * u + c * v);
    let part = |u: f64, v: f64, h: f64, w: f64, d: f64, rise: f64, color: u32, key: Mat| {
        let p = at(u, v, h);
        b.block(key, p.x, p.y, p.z, w, rise, d, color, yaw);
    };
    let slab = |u: f64, v: f64, h: f64, w: f64, d: f64, rise: f64, color: u32| part(u, v, h, w, d, rise, color, Mat::BASE);
    // 꺼진 색과 켜진 색.
    let lamp = |u: f64, v: f64, h: f64, w: f64, d: f64, rise: f64, [off, on]: [u32; 2]| {
        let (key, color) = kindled(&b.kit, mode, (Mat::BASE, off), (Mat::LIGHT, on));
        part(u, v, h, w, d, rise, color, key);
    };
    let (white, slate) = (0xe0e1dc, 0x35464e);
    let rim = |a: f64, y: f64, end: f64, top: f64, v: f64, depth: f64| {
        let q = *Quaternion::default().set_from_euler(Euler::ordered(0., yaw, js::atan2(top - y, end - a), Order::YXZ));
        let size = v3(js::hypot(&[end - a, top - y]) + 0.6, 1.28, depth);
        let m = *Matrix4::new().compose(at((a + end) / 2., v, (y + top) / 2.), q, size);
        b.add(&SLAB, Mat::BASE, &m, white);
    };
    for [a, end, front, back] in [[0., 99.7, 0., -51.9], [99.7, 109., 0., -42.7], [109., 281.1, 16.2, -42.7]] {
        let (u, v, w, d) = ((a + end) / 2., (front + back) / 2., end - a, front - back);
        slab(u, v, 1., w, d, 32., slate);
        slab(u, v, -3., w + 0.1, d + 0.55, 19., 0x9c9c96);
        for level in [7., 12., 17.] {
            slab(u, v, level, w + 0.35, d + 1.9, 1.54, white);
        }
        for side in [-1., 1.] {
            let z = v + side * d / 2.;
            let mut j = a + 2.;
            while j < end {
                slab(j, z, 11.8, 0.74, 1.18, 10., white);
                j += 10.;
            }
            slab(u, z, 9.8, w, 0.22, 1.5, 0x82a49f);
            let mut j = a + 5.;
            while j < end - 3. {
                slab(j, z + side * 0.36, 3.6, 6., 0.31, 4.8, 0x465758);
                slab(j, z + side * 1.37, 6.12, 6.5, 3.18, 0.27, 0x83a4a8);
                j += 8.;
            }
            if !day {
                lamp(u, z, 15.8, w, 0.26, 0.18, [slate, 0xffe0a6]);
            }
        }
    }
    // The terrace between the glazed wings is open towards the railway.
    slab(141., -34., 24., 111., 17., 12., 0x52818e);
    slab(141., -34., 30.3, 112., 18., 0.7, white);
    slab(140., -6., 17.96, 91., 20., 0.35, 0x72856b);
    // Low hedge planters along the rail-facing edge of the roof terrace.
    for u in [108., 124., 140., 156., 172.] {
        slab(u, 2., 18.45, 12., 2., 0.66, white);
        slab(u, 2., 19.12, 11.5, 1.6, 0.78, 0x46654e);
    }
    // The sloped vehicle access and covered loading bays break up the long
    // parking decks on the side facing the railway.
    rim(28., 6.8, 88., 12.3, 2.4, 4.8);
    rim(88., 12.3, 114., 12.3, 2.4, 4.8);
    rim(114., 12.3, 159., 17.4, 18.7, 4.8);
    for u in [37., 52., 67., 82., 97., 112., 127., 142., 157.] {
        let top = if u < 112. { 6.8 + js::min(60., u - 28.) * 5.5 / 60. } else { 12.3 + (u - 114.) * 5.1 / 45. };
        slab(u, if u < 112. { 3. } else { 19. }, top / 2. - 2., 1.11, 1.23, top + 4., 0xb6b8b5);
    }
    for i in 0..21 {
        let u = 113. + 8. * i as f64;
        slab(u, 17., 8.7, 7.81, 0.24, 2.86, 0x81a6ae);
        for dx in [-3.8, 0.] {
            slab(u + dx, 17.16, 8.7, 0.12, 0.15, 2.94, white);
        }
        slab(u, 17.23, 13.6, 7.3, 0.33, 0.59, 0x738089);
        if !day && i % 3 != 0 {
            lamp(u, 16.99, 5.35, 4.81, 0.11, 0.19, [slate, 0xffdba6]);
        }
    }
    let sign = market_lettering(b);
    for side in [-1., 1.] {
        let east = side > 0.;
        let (front, depth) = if east { (16.2, 58.9) } else { (0., 51.9) };
        let v = front - depth / 2.;
        let origin = if east { 281.1 } else { 0. };
        let u = |d: f64| origin - side * d;
        let (bays, top) = if east { (25, 34.) } else { (29, 31.) };
        let span = (bays - 5) as f64 * 3.35 + 5.;
        let height = |d: f64| js::min(top, 17. + (span + 17. - d) * (top - 17.) / 17.);
        for j in 0..bays {
            let x = 6. + j as f64 * 3.35;
            let h = height(x);
            slab(u(x), v, (17. + h) / 2., 3.37, depth, h - 17., 0x426879);
            for f in [-1., 1.] {
                let z = v + f * depth / 2.;
                slab(u(x), z, (17. + h) / 2., 1.52, 0.4, h - 17., 0xb9d9d5);
                for k in 0..3 {
                    let y = 19. + k as f64 * (top - 17.) / 3.;
                    if y + 0.7 >= h {
                        continue;
                    }
                    let place = (u(x + 1.65), z + f * 0.13);
                    if (j * 7 + k * 5) % 6 == 0 {
                        lamp(place.0, place.1, y, 1.71, 0.26, 1.29, [0x273e4d, 0xffdfac]);
                    } else {
                        slab(place.0, place.1, y, 1.71, 0.26, 1.29, 0x273e4d);
                    }
                }
            }
        }
        for k in 0..6 {
            let h = 18. + k as f64 * (top - 18.) / 6.;
            let w = span + 12.6 - 17. * (h - 17.) / (top - 17.);
            slab(u(4.4 + w / 2.), front + 0.26, h, w, 0.16, 0.1, slate);
        }
        // Fold the roof around the projecting ends and down to the deck.
        let outline = [
            [9., 17.4], [5.6, 18.1], [1.1, top - 2.35], [1.15, top - 1.3], [2., top - 0.35], [3.5, top], [span - 3., top],
            [span, top - 0.45], [span + 2., top - 1.32], [span + 16., 17.9], [span + 19., 17.4],
        ];
        for pair in outline.windows(2) {
            let ([x0, h0], [x1, h1]) = (pair[0], pair[1]);
            rim(u(x0), h0, u(x1), h1, v, depth + 2.);
        }
        slab(u(-0.21), v, 6.02, 0.48, depth - 1., 1.58, white);
        for i in -3..=3 {
            let z = v + i as f64 * 6.35;
            slab(u(-0.19), z, 2.51, 0.54, 5.64, 5.66, 0x475763);
            slab(u(-0.69), z, 5.29, 1.54, 6.01, 0.2, 0x7899a2);
            slab(u(-0.18), z, 13.8, 0.56, 5.9, 2.55, 0x526b77);
            slab(u(-0.46), z, 9.45, 0.34, 5.9, 1.72, 0x60737e);
            for dx in [-1.48, 1.48] {
                slab(u(-0.53), z + dx, 13.8, 0.14, 0.12, 2.67, white);
            }
            if !day && i % 2 != 0 {
                lamp(u(-0.52), z, 14.34, 0.14, 5.77, 0.34, [0x526b77, 0xc5dbde]);
            }
        }
        let tilt = js::atan2(4.5, top - 20.45);
        let mut matrix = Matrix4::new();
        matrix.make_rotation_y(yaw + side * PI / 2.).multiply(*Matrix4::new().make_rotation_x(tilt));
        matrix.scale(v3(depth + 1.9, 6.26, 1.));
        let p = at(u(1.1 + 3.3 * js::tan(tilt) - 0.82), v, top - 5.65);
        matrix.set_position(p.x, p.y, p.z);
        b.add(&UNITS.plane, sign, &matrix, 0xffffff);
    }
}

/// Keep the actual footprint and windows in the main mesh. Add the exposed
/// red columns of Parc.1 and the lighter folded edges of IFC above it.
/// https://rshp.com/projects/mixed-use/parc-1/
/// https://www.youtube.com/watch?v=BL5W_VNoN0A&t=88s
pub fn office_crown(b: &Batch, row: &SeoulBlock, base: f64, mode: LightMode) {
    let SeoulBlock { x, z, w, l, yaw, h: height, .. } = *row;
    let Some(kind) = tower_type(x, z) else { return };
    let edge = finish(&b.kit, false);
    let top = base + height;
    let parc = kind == Tower::Parc;
    let trim = if parc { 0xbb3c32 } else { 0x95acba };
    let shining = |off: u32, on: u32| kindled(&b.kit, mode, (edge, off), (finish(&b.kit, true), on));
    let (lit, lamp) = shining(trim, if parc { 0xfd6b46 } else { 0xb7d8f4 });
    if let Some(ring) = &row.outline {
        for i in (0..ring.len()).step_by(2) {
            let (a, d) = (x + ring[i], z + ring[i + 1]);
            let (u, v) = (x + ring[(i + 2) % ring.len()], z + ring[(i + 3) % ring.len()]);
            let span = js::hypot(&[u - a, v - d]);
            let angle = -js::atan2(v - d, u - a);
            if parc && span > 20. {
                b.block(lit, a, base + height * 0.5, d, 2.95, height + 2., 2.95, lamp, angle);
                for fraction in [0.32, 0.65, 0.94] {
                    b.block(edge, (a + u) * 0.5, base + height * fraction, (d + v) * 0.5, span, 2.6, 1.8, 0x592d2b, angle);
                }
            } else if parc || span > 19. {
                let size = if parc { 2.75 } else { 1.5 };
                b.block(edge, a, base + height * 0.5, d, size, height + 2., size, trim, angle);
            }
            b.block(lit, (a + u) * 0.5, top + 0.26, (d + v) * 0.5, span + 0.5, 1.23, 1.33, lamp, angle);
        }
    }
    let angle = -yaw * 0.001;
    b.block(edge, x, top - 1., z, w * 0.67, 3.7, l * 0.64, 0x4a606e, angle);
    if parc || height > 250. {
        b.block(edge, x, top + 2.5, z, 19., 5., 14., 0x516272, angle);
        for sign in [-1., 1.] {
            let (a, d) = (x + sign * js::cos(angle) * 8., z - sign * js::sin(angle) * 8.);
            b.block(edge, a, top + 6.3, d, 1., 5., 1., 0x5b6373, 0.);
            let (beacon, red) = shining(0xff4541, 0xff4541);
            b.block(beacon, a, top + 9., d, 1.36, 1.3, 1.36, red, 0.);
        }
        let m = *Matrix4::new().make_scale(15., 1.8, 15.).set_position(x, top + 5., z);
        b.add(&PAD, edge, &m, 0x7d8b96);
    }
}

/// The signed end walls and ridge roofs of the 1994 Daelim slabs.
/// Roof form and rise from OSM ways 651844341–344.
pub fn ridge_roof(b: &Batch, row: &SeoulBlock, top: f64, color: u32, rise: f64) {
    let SeoulBlock { x, z, w, l, yaw, .. } = *row;
    let az = yaw * 0.001;
    for sign in [-1., 1.] {
        let q = *Quaternion::default().set_from_euler(Euler::ordered(sign * js::atan2(rise, l * 0.5), -az, 0., Order::YXZ));
        let d = l * 0.25 * sign;
        let m = *Matrix4::new().compose(
            v3(x - d * js::sin(az), top + rise * 0.5, z + d * js::cos(az)),
            q,
            v3(w + 0.74, 0.41, js::hypot(&[l * 0.5, rise]) + 0.47),
        );
        b.add(&SLAB, Mat::BASE, &m, color);
        let g = sign * w * 0.5;
        let m = *Matrix4::new()
            .make_rotation_y(sign * PI / 2. - az)
            .scale(v3(l, rise, 1.))
            .set_position(x + g * js::cos(az), top, z + g * js::sin(az));
        b.add(&GABLE, Mat::BASE, &m, 0xf6f5ea);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rural {
    pub height: f64,
    pub spans: f64,
    pub shed: bool,
}
/// OSM 1490558348–349 and 1505415011–018 only say building=yes.
/// Estimate low rural forms from span, without assigning a business or
/// assuming that a large floor area implies a tall office building.
pub fn yeoncheon_form(row: &SeoulBlock) -> Option<Rural> {
    let SeoulBlock { x, z, w, l, h: height, kind, floors, .. } = *row;
    if !(8200. ..=8800.).contains(&x)
        || !(-56410. ..=-55600.).contains(&z)
        || height != 0.
        || kind != 0.
        || floors != 0.
        || row.outline.is_some()
    {
        return None;
    }
    Some(if w >= 32. || w > 2. * l {
        Rural { height: if l > 24. { 5.6 } else { 4.1 }, spans: js::max(1., js::round(l / 16.)), shed: true }
    } else {
        Rural { height: if w * l > 420. { 5.9 } else { 3.5 }, spans: 1., shed: false }
    })
}
pub fn rural_roof(b: &Batch, row: &SeoulBlock, top: f64, spans: f64, shed: bool) {
    let SeoulBlock { x, z, w, l, yaw, .. } = *row;
    let (angle, depth) = (yaw * 0.001, l / spans);
    let color = if !shed {
        0x965844
    } else if x % 2. != 0. {
        0x54768a
    } else {
        0x70827f
    };
    for i in 0..spans as i32 {
        let shift = (i as f64 + 0.5) * depth - l * 0.5;
        let (cx, cz) = (x - shift * js::sin(angle), z + shift * js::cos(angle));
        let part = SeoulBlock { x: cx, z: cz, w, l: depth, yaw, ..SeoulBlock::default() };
        ridge_roof(b, &part, top, color, js::min(2.4, depth * 0.13));
        if !shed {
            continue;
        }
        for side in [-1., 1.] {
            let end = (w * 0.5 + 0.12) * side;
            let (u, v) = (cx + end * js::cos(angle), cz + end * js::sin(angle));
            let gate = js::min(5., depth * 0.56);
            b.block(Mat::BASE, u, top - 2.35, v, 0.33, 3.75, gate, 0x677474, -angle);
            b.block(Mat::BASE, u, top - 0.5, v, 1.55, 0.2, gate + 0.6, color, -angle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::WEB_LOOK;
    use crate::scene::evening_glow;
    use crate::scene::evening_lights::Lit;
    use crate::scene::storefronts::testing::batch;

    /// 노량진 시장의 등은 저녁마다 꺼진 채 나타나 창과 함께 밝아진다. 수는 밤과 같다.
    #[test]
    fn the_lamps_of_the_market_start_dark() {
        if WEB_LOOK {
            return;
        }
        let lamps = |mode: LightMode| {
            let b = batch();
            noryangjin_market(&b, 0., mode);
            let kit = b.kit.clone();
            let mut keys = vec![];
            for d in b.finish().draws {
                if d.material == Mat::LIGHT || kit.material(d.material).name.starts_with("Evening ") {
                    keys.extend(vec![d.material; d.instances.len()]);
                }
            }
            (kit, keys)
        };
        assert!(lamps(LightMode::Day).1.is_empty());
        let night = lamps(LightMode::Night).1;
        let (kit, dusk) = lamps(LightMode::Dusk);
        assert!(!night.is_empty() && night.iter().all(|k| *k == Mat::LIGHT));
        assert!(dusk.len() == night.len() && !dusk.contains(&Mat::LIGHT));
        let level = |sun: f64| {
            evening_glow::light(&kit, Lit::at(sun), None, LightMode::Dusk, 0.);
            let now = kit.material(dusk[0]).emissive_intensity;
            assert!(dusk.iter().all(|k| kit.material(*k).emissive_intensity == now));
            now
        };
        let mut last = level(6.);
        assert_eq!(last, 0.);
        for i in 1..=1150 {
            let now = level(6. - 0.01 * f64::from(i));
            assert!(now >= last && now - last < 0.01, "{i}: {last} {now}");
            last = now;
        }
        assert_eq!(last, 1.);
    }
}
