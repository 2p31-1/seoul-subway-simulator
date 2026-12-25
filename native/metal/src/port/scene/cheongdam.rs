//! src/scene/cheongdam.ts
use super::bridges::cheongdam_roof_end;
use super::geometry::*;
use super::road_network::Road;
use super::street_finish::LED;
use super::ttukseom::ttukseom;
use crate::canvas::{Gradient, Ink, Pen, canvas_map, css};
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, Material, Surfaces, mat};
use crate::model::Model;
use crate::texture::{Filter, Format, Texture};
use std::sync::{Arc, LazyLock};

const MESH: Mat = mat("Cheongdam wire mesh");
const GALLERY: Mat = mat("Ttukseom gallery");
const LEG_LIGHT: Mat = mat("Cheongdam V lighting");
const PIER_LIGHT: Mat = mat("Cheongdam pier lighting");

// OSM 1042090896. The six lanes swing west by Jayang station and east
// before the subway enters the south portal. Keep the road centre lines
// from seoul-streets, including their actual curves and traffic.
pub fn cheongdam_road(c: &Course, road: &Road, x: f64, z: f64, ground: f64) -> Option<f64> {
    if c.line.code != "K7" || !road.bridge || !road.freeway || road.forward != 3. || road.width != 10. {
        return None;
    }
    if x < 7350. || x > 7910. || z < 3650. || z > 5220. {
        return None;
    }
    let water = c.track.water.as_ref()?.first()?;
    let north = if c.dir == 1. { water[0] } else { water[1] };
    let d = north + c.dir * (z - c.frame(north).z) / 0.94;
    // Use an estimated vertical separation above the actual rail profile.
    // Blend the approaches back into the DEM outside the shared structure.
    let level = c.frame(d).y + 8.85;
    let blend = if z < 3950. { smoothstep(7350., 7750., x) } else { 1. - smoothstep(4780., 5220., z) };
    Some(mix(ground, level, blend))
}

// The rail viaduct is shorter than the 1,211 m road bridge. Approximate
// the 660 m main section with eight spans, longest 90 m, and use shorter
// approach spans on the banks. All distances run south from Jayang.
const MAIN: [f64; 9] = [160., 235., 325., 410., 490., 570., 655., 745., 820.];
const MIDDLE: f64 = 1.93;
fn screen(b: &Batch) -> Mat {
    if !b.kit.has(MESH) {
        const SIZE: i32 = 64;
        let wire = |i: i32, j: i32| (i + j) % 32 < 2 || (i - j + SIZE) % 32 < 2;
        let rgba = (0..SIZE * SIZE).flat_map(|n| [255, 255, 255, if wire(n / SIZE, n % SIZE) { 188 } else { 0 }]).collect();
        let map = Texture {
            mag: Filter::Linear,
            min: Filter::LinearMipLinear,
            mipmaps: true,
            ..Texture::pixels(rgba, SIZE as u32, SIZE as u32, Format::Rgba8).repeating()
        };
        let plain = Material::standard();
        b.kit.set(
            "Cheongdam wire mesh",
            Material { map: Some(Arc::new(map)), transparent: true, depth_write: false, roughness: 0.83, ..plain },
        );
    }
    MESH
}
// Jabeolle in Ttukseom Hangang Park. The centreline follows the middle
// of OSM footprint 275617366. Roof radii, windows and Y supports are
// estimates from the carriage view in UM_g4s36ukA, 16–28 s.
static AXIS: LazyLock<CatmullRomCurve3> = LazyLock::new(|| {
    let points = [
        [7799., 3846.],
        [7787., 3880.],
        [7764., 3942.],
        [7750., 3980.],
        [7741., 3994.],
        [7721., 4003.],
        [7705., 3999.],
        [7691., 3984.],
        [7690., 3967.],
        [7695., 3952.],
    ];
    CatmullRomCurve3::new(points.map(|[x, z]| v3(x, 0., z)).into())
});
struct Section {
    p: Vector3,
    normal: Vector3,
    w: f64,
    h: f64,
}
fn section(t: f64) -> Section {
    let mut p = AXIS.get_point_at(t);
    let v = AXIS.get_tangent_at(t);
    let wide = smoothstep(0.4, 0.76, t);
    let k = js::max(0., 1. - t / 0.018);
    let cap = js::sqrt(js::max(0., 1. - js::pow(k, 2.)));
    p.y = 24.3 - 2.1 * t;
    let w = (4.4 + 3.8 * wide - 0.88 * smoothstep(0.9, 1., t)) * cap;
    Section { p, normal: v3(v.z, 0., -v.x), w, h: (3.6 + 3.72 * wide) * cap }
}
struct Shapes {
    shell: Arc<Geometry>,
    collar: Arc<Geometry>,
    glazing: Arc<Geometry>,
    vestibule: Arc<Geometry>,
    rib: Arc<Geometry>,
}
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| {
    let share = |g: Geometry| Arc::new(g.bound());
    Shapes {
        shell: share(shell()),
        collar: share(RingGeometry(&[0.8, 1., 56.])),
        glazing: share(CircleGeometry(&[0.82, 56.])),
        vestibule: share(CylinderGeometry(&[0.8, 0.8, 1., 44., 1., 1.]).rotate_x(PI / 2.)),
        rib: share(TorusGeometry(&[0.783, 0.016, 5., 44.])),
    }
});
fn shell() -> Geometry {
    let mut vertices = Vec::with_capacity(97 * 25);
    let mut indices = Vec::with_capacity(96 * 24 * 6);
    for i in 0..=96u32 {
        let t = i as f64 / 96.;
        let Section { p, normal, w, h } = section(t);
        for j in 0..=24u32 {
            let a = j as f64 * PI / 12.;
            let u = (2048. * t - TERRACE_U) / 88.;
            let v = (j as f64 - 6.) * 16. / 31.;
            let x = w * js::sin(a) - 2.17 * (1. - smoothstep(0.45, 1., u * u + v * v));
            let k = vertices.len() as u32;
            vertices.push(Vertex::at([p.x + x * normal.x, p.y + h * js::cos(a), p.z + x * normal.z], [t, j as f64 / 24.]));
            if i > 0 && j > 0 {
                indices.extend([k - 26, k - 25, k, k - 26, k, k - 1]);
            }
        }
    }
    let has = Has { uv: true, ..Has::default() };
    Geometry { vertices, indices, has, ..Geometry::default() }.compute_vertex_normals()
}

// The park end is an open cross section with a recessed dark window and
// a flight of stairs beneath it. Seoul photo 2013835, March 2025.
fn gallery_entrance(b: &Batch) {
    let Section { p, normal, w, h } = section(1.);
    let out = AXIS.get_tangent_at(1.);
    let point =
        |side: f64, forward: f64, level: f64| *p.clone().add_scaled_vector(normal, side).add_scaled_vector(out, forward).set_y(level);
    let heading = js::atan2(out.x, out.z);
    let ring = *Matrix4::new().make_rotation_y(heading).scale(v3(w, h, 1.));
    let placed = |shape: &Arc<Geometry>, key: Mat, m: Matrix4, v: Vector3, color: u32| {
        b.add(shape, key, m.clone().set_position(v.x, v.y, v.z), color);
    };
    placed(&SHAPES.collar, Mat::BASE, ring, p, 0xe3ded2);
    let tunnel = *ring.clone().scale(v3(1., 1., 5.72));
    placed(&SHAPES.vestibule, Mat::BASE, tunnel, point(0., -2.86, p.y), 0x606864);
    placed(&SHAPES.glazing, Mat::PAINT, ring, point(0., -5.64, p.y), 0x4e6365);
    placed(&SHAPES.glazing, Mat::GLASS, ring, point(0., -0.13, p.y), 0xccd9db);
    for t in [-0.13, -2.75, -5.45] {
        placed(&SHAPES.rib, Mat::BASE, ring, point(0., t, p.y), 0xc1beb3);
    }
    let panel = |x: f64, d: f64, y: f64, width: f64, height: f64, l: f64, color: u32| {
        let q = point(x, d, y);
        b.block(Mat::BASE, q.x, q.y, q.z, width, height, l, color, heading);
    };
    for n in js::range_to(-4., 4.) {
        let a = n * 0.21;
        panel(w * a * 0.78, -0.09, p.y, 0.048, h * 1.59 * js::sqrt(1. - a * a), 0.1, 0x455154);
    }
    let lit = if b.kit.has(LED) { LED } else { Mat::DIM };
    for s in [-1., 1.] {
        for t in [-1.42, -4.03] {
            let q = point(s * 1.46, t, p.y + 5.45);
            b.block(lit, q.x, q.y, q.z, 0.53, 0.14, 1.07, 0xdae9e5, heading);
        }
        panel(s * 3.52, -4.61, p.y - 2.65, 0.21, 4.77, 0.32, 0xdcded4);
        panel(s * 3.6, -3.22, p.y - 3.54, 0.11, 0.11, 4.01, 0x81898a);
    }
    panel(0., -2.85, p.y - 4.77, 7.23, 0.26, 5.63, 0xa59a88);
    for i in js::range_to(-6., 6.) {
        panel(i * 0.54, -0.2, p.y - 3.81, 0.063, 1.23, 0.1, 0x566061);
    }
    panel(0., -0.2, p.y - 3.22, 7.18, 0.11, 0.16, 0xadb0a7);
    panel(0., 0., p.y - 0.48, w * 1.62, 0.64, 0.46, 0xd1cabb);
    panel(0., 0., p.y - 4.32, w * 1.1, 0.98, 0.4, 0x758387);
    let start = 10.04;
    let rise = 0.17;
    let centre = 5.8;
    for [i, run, steps] in [[0., 16., 31.], [31., 2., 23.]] {
        let y = start + rise * i;
        for j in js::range(0., steps) {
            let d = run - (j + 0.5) * 0.41;
            panel(centre, d, y + rise * (j + 1.) - 0.29, 3.69, 0.58, 0.43, 0xb4b1a7);
        }
        for q in [centre - 1.85, centre + 1.85] {
            let foot = point(q, run, y);
            let top = point(q, run - steps * 0.41, y + rise * steps);
            b.rod(Mat::CEMENT, foot, top, 0.21, 0xc3c3b8, 0.71);
            for j in js::range_to(0., 8.) {
                let v = *foot.clone().lerp(top, j / 8.);
                b.rod(Mat::BASE, v, *v.clone().set_y(v.y + 1.07), 0.05, 0x757a79, 0.);
            }
            for height in [0.57, 1.06] {
                b.rod(Mat::STEEL, *foot.clone().set_y(foot.y + height), *top.clone().set_y(top.y + height), 0.057, 0xb6b7b2, 0.);
            }
        }
        panel(centre, run - steps * 0.41 - 0.64, y + rise * steps - 0.27, 3.69, 0.54, 1.32, 0xb2b2a7);
    }
    panel(centre, 2.8, 12.4, 0.69, 5.42, 1.19, 0xa6a395);
    for q in [centre - 1.85, centre + 1.85] {
        panel(q, 2.64, 15.82, 0.16, 1.21, 1.36, 0x969692);
        panel(q, -8.35, 19.69, 0.12, 1.18, 2.3, 0x73807c);
    }
}
// Seoul Metropolitan Government, J-Bug photographs 01, 03, 05 and 14.
// The bends have portholes and staggered roof lights, while the river
// side opens into a taller glazed terrace. Keep the cladding unlit.
pub(super) fn gallery_panels(ctx: &Pen, w: f64, h: f64, light: bool) {
    ctx.set_fill_style(if light { css("#000") } else { css("#c4c5bf") });
    ctx.fill_rect(0., 0., w, h);
    if light {
        for i in js::range(4., 11.) {
            let x = (i + 0.5) * w / 11.;
            let mut g = Gradient::radial(x, h * 0.5, 0., x, h * 0.5, 84.);
            g.add_color_stop(0., css("#f6bc83"));
            g.add_color_stop(0.5, css("#a66c43"));
            g.add_color_stop(1., css("#000"));
            ctx.save();
            ctx.translate(x, h * 0.5);
            ctx.scale(1., 0.38);
            ctx.translate(-x, -h * 0.5);
            ctx.set_fill_style(&g);
            ctx.fill_rect(x - 84., h * 0.5 - 84., 168., 168.);
            ctx.restore();
        }
    } else {
        ctx.set_fill_style(css("#969992"));
        for y in js::upto(0., h, 4.) {
            ctx.fill_rect(0., y, w, 1.);
        }
        ctx.set_fill_style(css("#5d615f"));
        for x in js::upto(0., w, 111.) {
            ctx.fill_rect(x, 0., 1.8, h);
        }
        ctx.fill_rect(0., 0., w, 1.3);
        ctx.fill_rect(0., h - 1.3, w, 1.3);
    }
    let pane = |x: f64, y: f64, rx: f64, ry: f64| {
        ctx.save();
        ctx.translate(x, y);
        ctx.begin_path();
        ctx.ellipse(0., 0., rx, ry, 0., 0., PI * 2.);
        if !light {
            ctx.set_stroke_style(css("#737573"));
            ctx.set_line_width(4.);
            ctx.stroke();
            ctx.set_stroke_style(css("#eeece3"));
            ctx.set_line_width(1.8);
            ctx.stroke();
        }
        ctx.clip();
        ctx.set_fill_style(match (light, rx < 10.) {
            (true, true) => css("#fffafa"),
            (true, false) => css("#405f64"),
            _ => css("#47636b"),
        });
        ctx.fill_rect(-rx, -ry, 2. * rx, 2. * ry);
        if rx > 10. {
            ctx.set_fill_style(if light { css("#8faaa8") } else { css("#82979a") });
            ctx.fill_rect(-rx, -ry, 2. * rx, ry * 0.74);
            if light {
                ctx.set_fill_style(css("#ededda"));
                for u in js::upto(-rx + 3., rx - 7., 26.) {
                    ctx.fill_rect(u, -ry * 0.5, 7., 1.8);
                }
            }
            ctx.set_fill_style(if light { css("#1c272c") } else { css("#273335") });
            for u in js::upto(-rx, rx, 13.) {
                ctx.fill_rect(u, -ry, 1.7, 2. * ry);
            }
            ctx.fill_rect(-rx, -ry * 0.26, 2. * rx, 1.9);
            if rx >= 48. {
                for u in js::upto(-rx, rx, 26.) {
                    ctx.begin_path();
                    ctx.move_to(u, ry);
                    ctx.line_to(u + 13., -ry * 0.26);
                    ctx.line_to(u + 26., ry);
                    ctx.set_line_width(1.5);
                    ctx.set_stroke_style(css("#293331"));
                    ctx.stroke();
                }
            }
        }
        ctx.restore();
    };
    for y in [96., 288.] {
        for x in js::upto(88., 1080., 135.) {
            pane(x, y, 26., 15.);
            pane(x + 56., y - 7., 4.4, 5.2);
        }
    }
    for [x, y, rx, ry] in [
        [1150., 106., 34., 17.],
        [1370., 94., 47., 21.],
        [1640., 88., 49., 18.],
        [1890., 96., 42., 22.],
        [1175., 286., 48., 17.],
        [1323., 310., 56., 19.],
        [TERRACE_U, 288., 88., 31.],
        [1702., 291., 52., 22.],
        [1870., 324., 57., 18.],
        [2000., 279., 28., 21.],
    ] {
        pane(x, y, rx, ry);
    }
    for x in [1260., 1378., 1396., 1806., 1829., 1944.] {
        pane(x, 271., 4.9, 4.8);
        pane(x - 24., 108., 5.1, 5.2);
    }
}
// Seoul landscape archive 05F01301Ba1000, 05F01306Ba4000 and
// 05F01310Ba2000. The recessed river terrace faces out from the bend.
const TERRACE_U: f64 = 2048. * 70. / 96.;
fn gallery_terrace(b: &Batch) {
    let floor = 20.93;
    let sections: [Section; 17] = std::array::from_fn(|i| section((66. + i as f64 * 0.5) / 96.));
    let point = |step: i32, offset: f64, y: f64| {
        let q = &sections[(step + 8) as usize];
        *q.p.clone().add_scaled_vector(q.normal, q.w + offset).set_y(y)
    };
    for i in -7..=7 {
        b.rod(Mat::STEEL, point(i, -0.18, floor), point(i, -0.18, floor + 1.14), 0.037, 0xdeddd1, 0.);
        if i == 7 {
            continue;
        }
        let a = point(i, -1.4, floor);
        let z = point(i + 1, -1.4, floor);
        let angle = js::atan2(z.x - a.x, z.z - a.z);
        let span = js::hypot(&[z.x - a.x, z.z - a.z]);
        b.block(Mat::BASE, (a.x + z.x) / 2., floor - 0.11, (a.z + z.z) / 2., 2.72, 0.22, span + 0.15, 0x846d5b, angle);
        b.rod(Mat::PAINT, point(i, -0.05, floor - 0.09), point(i + 1, -0.05, floor - 0.09), 0.119, 0xe3dfcb, 0.);
        for rise in [0.28, 0.56, 0.84, 1.14] {
            let r = if rise > 1. { 0.042 } else { 0.021 };
            b.rod(Mat::STEEL, point(i, -0.18, floor + rise), point(i + 1, -0.18, floor + rise), r, 0xe3e2d8, 0.);
        }
        b.rod(Mat::PAINT, point(i, 0.03, 23.55), point(i + 1, 0.03, 23.55), 0.19, 0xe7e3d4, 0.);
    }
    for s in [-1, 1] {
        b.rod(Mat::PAINT, point(7 * s, -0.09, floor - 0.13), point(4 * s, -0.09, 23.55), 0.145, 0xe1ddcd, 0.);
        b.rod(Mat::PAINT, point(7 * s, -0.09, 23.55), point(8 * s, -0.09, 23.55), 0.19, 0xe7e3d4, 0.);
    }
}
fn jabeolle(b: &Batch) {
    if !b.kit.has(GALLERY) {
        let maps = |light: bool| Some(Arc::new(canvas_map(2048., 384., |ctx, w, h| gallery_panels(ctx, w, h, light))));
        let mut material = Material { map: maps(false), roughness: 0.57, metalness: 0.24, ..Material::standard() };
        if b.kit.has(LED) {
            material.emissive = b.kit.material(LED).color;
            material.emissive_map = maps(true);
            material.emissive_intensity = 0.18;
        }
        b.kit.set("Ttukseom gallery", material);
    }
    b.add(&SHAPES.shell, GALLERY, &Matrix4::new(), 0xffffff);
    gallery_entrance(b);
    gallery_terrace(b);
    // Longitudinal and transverse forks under the tube (05F01305Ba5000, 05F01309Ba3000).
    for i in js::range(0., 11.) {
        let t = (i + 0.5) / 11.;
        let Section { p, normal, w, h } = section(t);
        let foot = v3(p.x, p.y - h - 3.18, p.z);
        b.rod(Mat::CEMENT, v3(p.x, 5., p.z), foot, 0.83, 0xbdbab1, 0.);
        for s in [-1., 1.] {
            let mut side = *p.clone().add_scaled_vector(normal, w * s * 0.57);
            side.y -= h * 0.77;
            let mut next = section(t + s * 0.019);
            next.p.y -= next.h - 0.27;
            for top in [side, next.p] {
                let joint = *foot.clone().lerp(top, 0.24);
                b.rod(Mat::CEMENT, foot, joint, 0.47, 0xbdbab1, 0.);
                b.rod(Mat::PAINT, joint, top, 0.35, 0xe2e2d8, 0.);
            }
        }
    }
}
// Seoul's J-Bug night view, photograph 06. White wash up each V leg,
// amber down the exposed ends of the channel piers. Reuse the street
// lighting fade, with one gradient per finish instead of point lights.
fn floodlit(b: &Batch, leg: bool) -> Mat {
    let key = if leg { LEG_LIGHT } else { PIER_LIGHT };
    if !b.kit.has(LED) {
        return if leg { Mat::PAINT } else { Mat::BASE };
    }
    if !b.kit.has(key) {
        let map = canvas_map(16., 96., |ctx, w, h| wash(ctx, w, h, leg));
        let name = if leg { "Cheongdam V lighting" } else { "Cheongdam pier lighting" };
        let emissive_intensity = flood(b.kit.material(LED).color, leg);
        let material = Material::standard();
        b.kit.set(
            name,
            Material { emissive_map: Some(Arc::new(map)), emissive: color(0xffffff), roughness: 0.65, emissive_intensity, ..material },
        );
    }
    key
}
pub(super) fn wash(ctx: &Pen, w: f64, h: f64, leg: bool) {
    const LEG: &[(f64, Ink)] = &[(0., css("#f6a34c")), (0.31, css("#fdb667")), (0.64, css("#fae7bc")), (1., css("#feffff"))];
    const PIER: &[(f64, Ink)] = &[(0., css("#ffb052")), (0.39, css("#a66a31")), (1., css("#301e12"))];
    let mut g = Gradient::linear(0., 0., 0., h);
    for &(at, color) in if leg { LEG } else { PIER } {
        g.add_color_stop(at, color);
    }
    ctx.set_fill_style(&g);
    ctx.fill_rect(0., 0., w, h);
}
fn flood(led: Color, leg: bool) -> f64 {
    js::max(0., led.r - 0.6) * (if leg { 0.42 } else { 0.27 })
}
/// The gallery and the flood lights follow the street lighting. Call it
/// after the colour of the street lamps changes.
pub fn cheongdam_lighting(kit: &Surfaces) {
    if !kit.has(LED) {
        return;
    }
    let led = kit.material(LED).color;
    // Without the lamps the gallery was made unlit and stays so.
    if kit.has(GALLERY) && kit.material(GALLERY).emissive_map.is_some() {
        kit.edit(GALLERY, false, |m| m.emissive = led);
    }
    for (key, leg) in [(LEG_LIGHT, true), (PIER_LIGHT, false)] {
        if kit.has(key) {
            kit.edit(key, false, |m| m.emissive_intensity = flood(led, leg));
        }
    }
}

pub fn cheongdam_bridge(b: Batch, start: f64, end: f64) -> Model {
    let c = &*b.course;
    let north = if c.dir == 1. { start } else { end };
    let length = end - start;
    let at = |m: f64| north + c.dir * m;
    let roof = cheongdam_roof_end(c, start, end);
    let covered = js::abs(roof - north);
    let lo = js::min(north, roof);
    let hi = js::max(north, roof);
    let mesh = screen(&b);
    jabeolle(&b);
    ttukseom(&b);
    let leg = floodlit(&b, true);
    let pier = floodlit(&b, false);
    let led = if b.kit.has(LED) { LED } else { Mat::DIM };
    // Leave the independent railway portals clear beneath the road girders.
    // The curved upper carriageways themselves belong to the road tiles.
    b.sweep_with(
        Mat::PAINT,
        lo,
        hi,
        &[P(-5.6, 7.21), P(-5.6, 6.84), P(5.6, 6.84), P(5.6, 7.21)],
        0x6c7470,
        2.,
        3.,
        Sweep { shift: Some(&|_| MIDDLE), ..Default::default() },
    );
    // The OSM road midpoint lies 3.7–5.2 m west of the rail pair. Keep
    // the structural plate even when street fixtures and cars are hidden.
    let centre = |m: f64| MIDDLE - c.dir * (3.7 + 1.5 * smoothstep(300., 800., m));
    let from = at(100.);
    let to = at(850.);
    b.sweep_with(
        Mat::PAINT,
        js::min(from, to),
        js::max(from, to),
        &[P(-11.7, 7.42), P(-11.7, 7.), P(11.7, 7.), P(11.7, 7.42)],
        0x5d706c,
        2.,
        3.,
        Sweep { shift: Some(&|d| centre(js::abs(d - north))), ..Default::default() },
    );
    for side in [-1., 1.] {
        let wall = MIDDLE + side * 4.54;
        let beam = MIDDLE + side * 4.95;
        b.sweep_with(
            Mat::PAINT,
            start,
            end,
            &[P(-0.23, -1.94), P(-0.23, -0.29), P(0.23, -0.29), P(0.23, -1.94)],
            0x617671,
            2.,
            2.,
            Sweep { shift: Some(&|_| wall), ..Default::default() },
        );
        b.sweep_with(
            Mat::STEEL,
            start,
            end,
            &[P(-0.35, -2.), P(-0.35, -1.88), P(0.35, -1.88), P(0.35, -2.)],
            0x6b7975,
            2.,
            2.,
            Sweep { shift: Some(&|_| wall), ..Default::default() },
        );
        b.sweep_with(
            Mat::PAINT,
            lo,
            hi,
            &[P(-0.38, 6.87), P(-0.38, 6.1), P(0.38, 6.1), P(0.38, 6.87)],
            0x505e5f,
            2.,
            3.,
            Sweep { shift: Some(&|_| beam), ..Default::default() },
        );
        b.sweep_with(
            Mat::STEEL,
            lo,
            hi,
            &[P(-0.62, 6.14), P(-0.62, 5.88), P(0.62, 5.88), P(0.62, 6.14)],
            0x727f79,
            2.,
            3.,
            Sweep { shift: Some(&|_| beam), ..Default::default() },
        );
        // Short mesh panels leave the river visible from the passenger seats.
        // See UM_g4s36ukA at 4–12 s. Existing cable trays are in way.ts.
        b.sweep_with(
            mesh,
            start,
            end,
            &[P(0., 0.61), P(0., 1.36)],
            0x464b47,
            0.2,
            2.,
            Sweep { shift: Some(&|_| wall), ..Default::default() },
        );
        b.sweep_with(
            Mat::STEEL,
            start,
            end,
            &[P(-0.032, 1.33), P(-0.032, 1.4), P(0.032, 1.4), P(0.032, 1.33)],
            0x5f6662,
            1.,
            2.,
            Sweep { shift: Some(&|_| wall), ..Default::default() },
        );
        for m in js::upto(0., length, 2.56) {
            b.box_(Mat::STEEL, at(m), wall, 0.99, 0.081, 0.83, 0.094, 0x454f4b);
        }
    }
    let stations: Vec<f64> = [0., 40., 80., 120.].into_iter().chain(MAIN).chain([862., covered, (covered + length) / 2., length]).collect();
    let [first, .., last] = MAIN;
    for (i, &m) in stations.iter().enumerate() {
        let d = at(m);
        let base = 5.7 - b.frame(d).y;
        let river = m >= first && m <= last;
        let w = if river { 12.8 } else { 11.5 };
        b.box_(Mat::CEMENT, d, MIDDLE, -2.56, w, 1.32, 4.1, 0xaaa497);
        if river {
            b.box_(Mat::COLUMN, d, MIDDLE, (base - 2.42) / 2., 11.2, -base - 3.42, 3.47, 0xaca795);
            for s in [-1., 1.] {
                b.box_(pier, d, MIDDLE + s * 5.603, (base - 2.42) / 2., 0.041, -base - 3.42, 3.46, 0xaca795);
                b.box_(led, d, MIDDLE + s * 6.28, -2.17, 0.32, 0.17, 1.64, 0xffb052);
            }
            b.box_(Mat::CEMENT, d, MIDDLE, base - 0.2, 12.5, 2.6, 4.86, 0x737069);
            b.box_(Mat::CEMENT, d, MIDDLE, base, 12.6, 0.68, 4.94, 0x534f45);
        } else if m > first || !super::props::placing::arch(&b, d, MIDDLE, base) {
            for s in [-1., 1.] {
                b.pole(Mat::COLUMN, d, MIDDLE + s * 3., (base - 3.) / 2., 1.14, -base - 3., 0xa5a196);
            }
        }
        if m > covered {
            continue;
        }
        // The channel piers split into splayed V legs. Use straight supports
        // at the park and portal, where the upper deck leaves the railway.
        for s in [-1., 1.] {
            let foot = MIDDLE + s * 5.48;
            b.box_(Mat::CEMENT, d, foot, -0.52, 1.54, 3.1, 3.39, 0x928e83);
            if river {
                for sign in [-1., 1.] {
                    let top = at(m + sign * 8.2);
                    b.rod(leg, b.coord(d, foot, 0.21), b.coord(top, foot, 6.48), 0.72, 0x838f8a, 1.38);
                    b.box_(Mat::STEEL, top, foot, 6.61, 1.74, 0.72, 2.07, 0x596865);
                    b.box_(led, d + sign * 1.38, foot, 0.94, 0.67, 0.08, 0.22, 0xf6d6a5);
                }
            } else {
                b.box_(Mat::COLUMN, d, foot, 3.56, 1.17, 6.91, 1.57, 0xa7a59e);
            }
        }
        if i == 0 {
            continue;
        }
        let previous = stations[i - 1];
        let count = js::round((m - previous) / 5.4);
        for j in js::range_to(1., count) {
            let n = mix(previous, m, j / count);
            let p = at(n);
            let wide = n > 100. && n < 850.;
            let width = if wide { 22.4 } else { 12. };
            let x = if wide { centre(n) } else { MIDDLE };
            // The railway beam tops out at 6.454 m. Keep the lower bridge
            // flange above it, including at coincident transverse frames.
            b.box_(Mat::PAINT, p, x, 6.81, width, 0.48, 0.33, 0x566560);
            b.box_(Mat::STEEL, p, x, 6.54, width, 0.098, 0.59, 0x627471);
        }
        if river && previous >= first {
            let mid = at((previous + m) / 2.);
            for s in [-1., 1.] {
                let x = MIDDLE + s * 5.16;
                b.box_(Mat::PAINT, mid, x, 2.74, 0.49, 7.88, 0.69, 0x63746f);
                // Flanges face approaching trains and tuck into the end collars.
                for face in [-1., 1.] {
                    b.box_(Mat::STEEL, mid + face * 0.38, x, 2.76, 0.75, 6.32, 0.1, 0x84938d);
                }
                for y in [-0.74, 6.27] {
                    b.box_(Mat::STEEL, mid, x, y, 0.81, 0.82, 1.28, 0x445651);
                }
            }
            b.box_(Mat::PAINT, mid, MIDDLE, -1.37, 11., 0.91, 0.83, 0x596a67);
        }
    }
    // Only the last few metres are cut into the bank. Keep daylight over
    // the curved approach where the road has already turned east.
    for side in [-1., 1.] {
        let portal = at(length);
        let tip = at(length - 37.);
        let shift = |d: f64| MIDDLE + side * (4.93 + js::abs(d - portal) * 0.024);
        b.sweep_with(
            Mat::CEMENT,
            js::min(tip, portal),
            js::max(tip, portal),
            &[P(-0.19, -2.4), P(-0.19, 0.06), P(0.19, 0.06), P(0.19, -2.4)],
            0x908b81,
            2.5,
            1.5,
            Sweep { shift: Some(&shift), ..Default::default() },
        );
        for n in js::range(0., 18.) {
            let d = at(length - 1. - 2. * n);
            let h = 1.16 + 5.28 * smoothstep(0., 17., 17. - n);
            b.box_(Mat::CEMENT, d, shift(d), h / 2. - 0.34, 0.42, h, 2.09, 0x938f85);
        }
    }
    b.finish()
}
