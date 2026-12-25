//! src/scene/oksu-park.ts
use super::dumugae::on_dumugae;
use super::geometry::*;
use super::land::Land;
use super::oksu_bank::*;
use super::park_bikes::bike_rack;
use super::rail_ground::bank_surface;
use super::road_network::Road;
use super::seoul_facades::tree;
use super::street_finish::{LED, MARKING};
use crate::canvas::{Align, Font, Ink, Pen, canvas_map, css};
use crate::geom::*;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, Material, Program, Surfaces, mat};
use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::{Arc, LazyLock};

const POOLS: Mat = mat("Street lighting");
const PAVING: Mat = mat("Oksu paving");
const LEVEL: f64 = 8.;
const PIER: &[[f64; 2]] = &[[3472., 2989.], [3524., 3023.]]; // OSM 1419166024
const CYCLE_BRIDGE: &[[f64; 2]] = &[[4641., 2240.], [4738., 2371.]]; // OSM 750018658
const UNDERPASS: &[[f64; 2]] = &[[3555., 2829.], [3579., 2873.]]; // OSM 884200162
const GATE: &[[f64; 2]] = &[[4086., 2449.], [4078., 2436.], [4062., 2380.]]; // OSM 538878489
const HANNAM_PATH: &[[f64; 2]] = &[
    [2850., 4033.],
    [2835., 4042.],
    [2826., 4047.],
    [2811., 4055.],
    [2799., 4061.],
    [2760., 4080.],
    [2741., 4090.],
    [2669., 4131.],
    [2642., 4146.],
    [2626., 4154.],
    [2613., 4163.],
    [2607., 4168.],
    [2591., 4182.],
    [2564., 4207.],
    [2550., 4218.],
    [2521., 4248.],
    [2492., 4279.],
    [2463., 4316.],
    [2454., 4326.],
    [2395., 4381.],
    [2383., 4392.],
    [2343., 4421.],
    [2329., 4430.],
    [2314., 4437.],
];
const EUNGBONG_PATH: &[[f64; 2]] = &[[5123., 1700.], [5136., 1691.], [5149., 1682.], [5195., 1652.], [5245., 1619.]];
const LOWER_TURNS: &[[f64; 2]] = &[[4519., 2599.], [4568., 2557.], [4600., 2530.], [4575., 2561.], [4534., 2598.]];
const WALK: &[[f64; 2]] = &[
    [4161., 2410.],
    [4215., 2417.],
    [4247., 2399.],
    [4269., 2392.],
    [4282., 2376.],
    [4312., 2372.],
    [4336., 2366.],
    [4349., 2359.],
    [4376., 2329.],
    [4406., 2327.],
    [4483., 2285.],
    [4519., 2282.],
    [4531., 2275.],
    [4551., 2256.],
    [4564., 2253.],
    [4599., 2253.],
    [4633., 2237.],
]; // OSM 1506871341
const TRAIL: &[[f64; 2]] = &[
    [4190., 2414.],
    [4231., 2387.],
    [4261., 2382.],
    [4272., 2373.],
    [4304., 2357.],
    [4324., 2352.],
    [4344., 2339.],
    [4355., 2338.],
    [4367., 2325.],
    [4407., 2317.],
    [4446., 2298.],
    [4491., 2275.],
    [4527., 2267.],
    [4552., 2251.],
    [4560., 2248.],
    [4592., 2249.],
    [4617., 2245.],
]; // OSM 1506871347
/// A cross section of the park, `t` metres down the river from the
/// diagonal of the map.
#[derive(Clone, Copy)]
struct Section {
    t: f64,
    edge: f64,
    axis: f64,
}
impl Section {
    /// `q` metres towards the river from the cycle path.
    fn at(&self, q: f64, y: f64) -> Vector3 {
        let across = (self.axis + q) * FRAC_1_SQRT_2;
        v3(self.t * 0.5 + across, y, across - self.t * 0.5)
    }
}
fn cross(t: f64) -> Section {
    Section { t, edge: oksu_width(t), axis: oksu_axis(t) }
}
fn near(line: &[[f64; 2]], x: f64, z: f64) -> f64 {
    let mut r = f64::INFINITY;
    for ends in line.windows(2) {
        let ([a, b], [u, v]) = (ends[0], ends[1]);
        let (dx, dz) = (u - a, v - b);
        let w = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
        let (p, q) = (x - a - w * dx, z - b - w * dz);
        r = js::min(r, p * p + q * q);
    }
    r.sqrt()
}

static WASH: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(PlaneGeometry(&[]).bound()));

fn hillside_wall(b: &Batch, road: &Road, a: f64, c: f64, land: &dyn Land) -> bool {
    let (x, z, u, v, w) = (road.x, road.z, road.u, road.v, road.width);
    let dx = u - x;
    let dz = v - z;
    let len = js::hypot(&[dx, dz]);
    let corner = |s: f64, f: f64| {
        let t = f + (if f != 0. { 1. } else { -1. }) * 0.46 / len;
        return v3(x + t * dx + s * w * 0.455 * dz / len, mix(a, c, t) - 0.54, z + t * dz - s * w * 0.455 * dx / len);
    };
    for s in [1., -1.] {
        let p = corner(s, 0.);
        let q = corner(s, 1.);
        let foot = js::min(js::min(land.ground(p.x, p.z), land.ground(q.x, q.z)), land.ground((x + u) / 2., (z + v) / 2.)) - 1.2;
        if foot >= js::min(p.y, q.y) {
            continue;
        }
        let r = *q.clone().set_y(foot);
        let t = *p.clone().set_y(foot);
        b.quad(Mat::CEMENT, p, q, r, t, 0xa09c90, 4.7);
        for i in js::upto(0., len, 5.4) {
            b.rod(Mat::BASE, *p.clone().lerp(q, i / len), *t.clone().lerp(r, i / len), 0.047, 0x77736a, 0.061);
        }
        let e = corner(-s, 0.);
        b.quad(Mat::CEMENT, p, t, *e.clone().set_y(foot), e, 0x908b80, 4.7);
    }
    true
}
// The hillside side of the split road has room for the supports.
// Project a cantilever over the lower carriageway to carry the upper one.
fn hillside_bridge(b: &Batch, road: &Road, a: f64, c: f64, land: &dyn Land) -> bool {
    let code = &*b.course.line.code;
    let (x, z, u, v, w) = (road.x, road.z, road.u, road.v, road.width);
    let dx = u - x;
    let dz = v - z;
    let len = js::hypot(&[dx, dz]);
    let at = |t: f64, q: f64, h: f64| v3(x + dx * t - dz * q / len, mix(a, c, t) + h, z + dz * t + dx * q / len);
    for s in [-1., 1.] {
        let q = s * w * 0.4;
        b.rod(Mat::BASE, at(0., q, -0.87), at(1., q, -0.87), 0.53, 0x526f64, 0.28);
        b.rod(Mat::BASE, at(0., q, -1.14), at(1., q, -1.14), 0.09, 0x779284, 0.54);
    }
    let offset = (if dz > 0. { 1. } else { -1. })
        * (if x < 3045. {
            11.7
        } else if code == "K3" {
            9.75
        } else {
            6.75
        });
    let span = js::abs(offset) + w * 0.45;
    let p = at(0.5, offset, -1.82);
    let cap = at(0.5, offset - js::sign(offset) * span * 0.5, -1.49);
    let yaw = js::atan2(dx, dz);
    let foot = land.ground(p.x, p.z) - 0.8;
    if foot >= p.y {
        return true;
    }
    b.block(Mat::CEMENT, p.x, (p.y + foot) * 0.5, p.z, 1.55, p.y - foot, 1.74, 0xbcb7ad, yaw);
    b.block(Mat::BASE, cap.x, cap.y, cap.z, span + 1.4, 0.8, 1.8, 0x617c6c, yaw);
    true
}
// Pale green plate girders over the Yongbi bicycle junction. Both road
// directions share the profile generated for Ttukseom-ro. The two arms
// are encoded as chains 4876 and 7189 in the divided street layer.
fn yongbi_deck(b: &Batch, road: &Road, a: f64, c: f64, land: &dyn Land) -> bool {
    let (x, z, u, v, w) = (road.x, road.z, road.u, road.v, road.width);
    let dx = u - x;
    let dz = v - z;
    let l = js::hypot(&[dx, dz]);
    let at = |f: f64, q: f64, y: f64| v3(x + f * dx + dz * q / l, mix(a, c, f) + y, z + f * dz - dx * q / l);
    let half = w * 0.45;
    for s in [1., -1.] {
        let f = if s > 0. { 0. } else { 1. };
        let r = 1. - f;
        let t = s * half;
        b.quad(Mat::BASE, at(f, t, -0.65), at(r, t, -0.65), at(r, t, -2.53), at(f, t, -2.53), 0x8db394, 1.);
        b.rod(Mat::BASE, at(0., t, -2.47), at(1., t, -2.47), 0.074, 0x4b7264, 0.23);
        for k in js::upto(0., l, 5.2) {
            b.rod(Mat::BASE, at(k / l, t, -0.64), at(k / l, t, -2.52), 0.092, 0x6e9183, 0.13);
        }
    }
    b.quad(Mat::BASE, at(0., half, -2.42), at(1., half, -2.42), at(1., -half, -2.42), at(0., -half, -2.42), 0x517062, 1.);
    if l < 16. {
        return true;
    }
    // Leave the circular trail, bridge landing and paved rest area clear.
    let f = if x > 4622. && x < 4624. {
        0.72
    } else if x > 4643. && x < 4645. {
        0.94
    } else {
        0.5
    };
    let p = at(f, 0., -2.86);
    let foot = land.ground(p.x, p.z) - 0.8;
    if p.y <= foot || near(CYCLE_BRIDGE, p.x, p.z) < 4.5 {
        return true;
    }
    b.block(Mat::CEMENT, p.x, p.y, p.z, w * 0.96, 1.13, 2.65, 0xd5ccc1, js::atan2(dx, dz));
    let q = at(f, 0., -3.22);
    b.rod(Mat::CEMENT, q, v3(q.x, foot, q.z), 1.41, 0xc9c3af, 0.);
    if foot < 5.3 {
        b.rod(Mat::CEMENT, v3(q.x, 5.3, q.z), v3(q.x, 7.62, q.z), 1.425, 0xf5f3e9, 0.);
    }
    true
}
// Offset each column within its cap so the path and gangway remain open.
// The deck and moving traffic still use the shared OSM road profile.
pub fn oksu_pier(b: &Batch, road: &Road, a: f64, c: f64, land: &dyn Land) -> bool {
    let code = &*b.course.line.code;
    let (x, z, u, v, w) = (road.x, road.z, road.u, road.v, road.width);
    if x >= 4622.
        && x < 4820.
        && z > 2200.
        && z < 2310.
        && road.bridge
        && (road.salt == 4876. || road.salt == 7189.)
        && (code == "K3" || code == "Kc")
    {
        return yongbi_deck(b, road, a, c, land);
    }
    if !road.freeway {
        if on_dumugae(road) {
            return true;
        }
        if (road.salt == 5232. || road.salt == 1077.) && road.bridge && oksu_road_level(&b.course, road, x, z).is_some() {
            return hillside_bridge(b, road, a, c, land);
        }
        if code == "K3" && road.salt == 4642. && x > 5109. && x < 5110. && z > 1741. && z < 1742. {
            // Leave the same free passage as the active Gyeongwon overpass.
            let px = mix(x, u, 0.18);
            let pz = mix(z, v, 0.18);
            let y = mix(a, c, 0.18);
            let foot = land.ground(px, pz);
            if y > foot + 0.79 {
                b.block(Mat::CEMENT, px, (y + foot - 1.) * 0.5, pz, w * 0.58, y - foot + 0.4, 1.85, 0xa29e95, js::atan2(u - x, v - z));
            }
            return true;
        }
        if (road.salt == 1250. || road.salt == 5232.) && oksu_street_grade(&b.course, road, x, z).is_some() {
            return hillside_wall(b, road, a, c, land);
        }
        return false;
    }
    // West of Hannam Station the motorway keeps the shared grade. Carry
    // its box girders over the cycleway with the same offset supports.
    let west = x >= 2308.
        && x <= 2810.
        && z > 4050.
        && z < 4450.
        && road.bridge
        && w == 14.
        && (road.salt == 1347. || road.salt == 3765.)
        && (code == "Kc" || code == "K3");
    if !west && (oksu_road_level(&b.course, road, x, z).is_none() || oksu_road_level(&b.course, road, u, v).is_none()) {
        return false;
    }
    let l = js::hypot(&[u - x, v - z]);
    let dx = (u - x) / l;
    let dz = (v - z) / l;
    let angle = js::atan2(dx, dz);
    let at = |f: f64, q: f64, y: f64| v3(mix(x, u, f) - q * dz, mix(a, c, f) + y, mix(z, v, f) + q * dx);
    if x == 3064. && z == 3846. && u == 3081. {
        hannam_ramp(b, land, true, a);
    }
    if x == 2830. && z == 4076. && u == 2863. {
        hannam_ramp(b, land, false, a);
    }
    // Haunched concrete boxes, with the darker soffit between them. Lean
    // each end with the longitudinal grade instead of stepping from pier to pier.
    let ends = 0.5 / l;
    for sign in [-1., 1.] {
        let outer = sign * w * 0.46;
        let inner = sign * w * 0.34;
        let hi = |f: f64| at(f, outer, -0.68);
        let lo = |f: f64| at(f, inner, -2.17);
        let p = if sign > 0. { 1. + ends } else { -ends };
        let r = 1. - p;
        b.quad(Mat::CEMENT, hi(p), hi(r), lo(r), lo(p), 0xd1c9bc, 4.);
    }
    let bottom = |f: f64, q: f64| at(f, q * w * 0.34, -2.17);
    b.quad(Mat::CEMENT, bottom(-ends, -1.), bottom(1. + ends, -1.), bottom(1. + ends, 1.), bottom(-ends, 1.), 0x8c8173, 4.);
    let mut best = f64::NEG_INFINITY;
    let mut span = 0.5;
    let mut shift = 0.;
    let choices = [0., -w * 0.19, w * 0.19, -w * 0.28, w * 0.28, -w * 0.36, w * 0.36];
    let choices = &choices[..if x < 2860. { 7 } else { 5 }];
    for f in [0.5, 0.32, 0.68, 0.17, 0.83] {
        for &q in choices {
            let p = at(f, q, 0.);
            let axis = oksu_offset(p.x, p.z);
            let trail = if p.x - p.z < -1183. { near(HANNAM_PATH, p.x, p.z) - 4.6 } else { js::abs(axis - 1.1) - 5. };
            let clear = js::min(
                js::min(
                    js::min(
                        js::min(trail, if x < 4480. { f64::INFINITY } else { near(LOWER_TURNS, p.x, p.z) - 5.3 }),
                        near(PIER, p.x, p.z) - 5.9,
                    ),
                    near(UNDERPASS, p.x, p.z) - 5.,
                ),
                near(GATE, p.x, p.z) - 4.,
            );
            let score = js::min(clear, 1.) - js::abs(f - 0.5) - js::abs(q) * 0.05;
            if score > best {
                span = f;
                shift = q;
                best = score;
            }
        }
    }
    let p = at(span, shift, 0.);
    let bearing = at(span, 0., -2.55);
    let foot = land.ground(p.x, p.z) - 0.7;
    let top = p.y - 2.81;
    if foot >= top {
        return false;
    }
    let cap = js::max(w * 0.65, js::abs(shift) * 2. + 3.7);
    b.block(Mat::SEOUL_PIER, bearing.x, bearing.y, bearing.z, cap, 0.86, 2.54, 0xaea598, angle);
    b.block(Mat::SEOUL_PIER, p.x, (top + foot) / 2., p.z, 3.24, top - foot, 1.94, 0xc5beb1, angle);
    // Dumo's short transverse haunches and the inspection recesses on
    // either side of each column are visible from the riverside bikeway.
    for sign in [-1., 1.] {
        let q = shift + sign * 1.46;
        let r = sign * (cap * 0.5 - 0.22);
        let lo = span - 0.94 / l;
        let hi = span + 0.94 / l;
        for f in [lo, hi] {
            b.quad(Mat::CEMENT, at(f, q, -2.84), at(f, r, -2.84), at(f, q + 0.18 * sign, -4.14), at(f, q, -4.14), 0xc7c1b6, 3.);
        }
        b.quad(
            Mat::CEMENT,
            at(lo, r, -2.84),
            at(hi, r, -2.84),
            at(hi, q + 0.18 * sign, -4.14),
            at(lo, q + 0.18 * sign, -4.14),
            0xb3ab9f,
            3.,
        );
        if foot < 9. {
            let slot = at(span, shift + sign * 1.621, -5.26);
            b.block(Mat::BASE, slot.x, slot.y, slot.z, 0.041, 0.75, 0.49, 0x4d4537, angle);
        }
    }
    if foot < 5.5 {
        b.block(Mat::SEOUL_PIER, p.x, 5.77, p.z, 3.31, 0.93, 2.01, 0x928778, angle);
    }
    // Approximate the city's 2026 golden-sand lighting scheme on the 1 km
    // section by Oksu. Use the existing dusk, night and rain dimmer.
    if x - z > 15. && x - z < 1390. && b.kit.has(LED) {
        let h = top - 5.7;
        for sign in [-1., 1.] {
            let y = -2.17;
            let t = w * 0.34 * sign;
            b.rod(LED, at(0., t, y), at(1., t, y), 0.045, 0xffce8b, 0.071);
            let face = at(span, shift + sign * 1.65, -2.82 - h * 0.38);
            let mut rot = *Matrix4::new().make_rotation_y(angle - sign * PI * 0.5);
            b.add(&WASH, POOLS, rot.scale(v3(2., h * 0.88, 1.)).set_position(face.x, face.y, face.z), 0xffbc6f);
        }
        if oksu_offset(p.x, p.z) < oksu_width(p.x - p.z) - 9. {
            let mut glow = at(span, shift, 0.);
            glow.y = js::max(8.16, foot + 0.8);
            b.add(&MARKING, POOLS, Matrix4::new().make_scale(19., 1., 19.).set_position(glow.x, glow.y, glow.z), 0xffbc70);
        }
    }
    true
}
fn placed(m: &Matrix4, v: Vector3) -> Matrix4 {
    *m.clone().set_position(v.x, v.y, v.z)
}
fn in_tile(x: f64, z: f64, i: i32, j: i32) -> bool {
    js::floor(x / 250.) == i as f64 && js::floor(z / 250.) == j as f64
}
fn plaza(t: f64) -> f64 {
    smoothstep(302., 420., t) * (1. - smoothstep(732., 843., t))
}
fn sidewalk(t: f64) -> f64 {
    1.99 + 2.87 * smoothstep(170., 300., t)
}
fn setts(c: &Pen, _: f64, _: f64) {
    const SETTS: [Ink; 5] = [css("#74787f"), css("#d5d1c8"), css("#aeafaf"), css("#b2a899"), css("#bbbbb9")];
    let rng = random(1419166.);
    c.set_fill_style(css("#78776e"));
    c.fill_rect(0., 0., 512., 512.);
    for i in 0..16 {
        for j in 0..16 {
            let light = rng.next();
            let kind = [0.09, 0.22, 0.53, 0.7].iter().position(|limit| light < *limit).unwrap_or(4);
            c.set_fill_style(SETTS[kind]);
            c.fill_rect((i * 32 + 1) as f64, (j * 32 + 1) as f64, 31., 31.);
        }
    }
    let mut data = c.read(0, 0, 512, 512);
    for pixel in data.chunks_exact_mut(4) {
        let grain = (rng.next() + rng.next() - 1.) * 31.;
        for v in &mut pixel[..3] {
            // Stored as a Uint8ClampedArray does.
            *v = (*v as f64 + grain).clamp(0., 255.).round_ties_even() as u8;
        }
    }
    c.write_pixels(&data, 0, 0, 512);
}
// Speckled warm and cool setts seen by the landing. Sample in projected
// metres to keep the joints aligned across the curved path and tile seams.
fn pavers(b: &Batch) -> Mat {
    if b.kit.has(PAVING) {
        return PAVING;
    }
    let map = canvas_map(512., 512., setts);
    b.kit.set("Oksu paving", Material { map: Some(Arc::new(map.repeating())), roughness: 0.81, ..Material::standard() });
    b.kit.edit(PAVING, true, |m| m.program = Some(Program("Oksu paving")));
    PAVING
}

static ROCK: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(IcosahedronGeometry(1., 1).bound()));
static BLOSSOM: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(IcosahedronGeometry(1., 0).bound()));
fn section_strip(b: &Batch, land: &dyn Land, a: &Section, c: &Section) {
    let t = (a.t + c.t) * 0.5;
    let west = t < 1550.;
    let quay = plaza(t) > 0.5;
    let rng = random(js::round(t * 884.));
    let grass = bank_surface(b);
    let strip = |mat: Mat, color: u32, y: f64, q0: f64, q1: f64, tile: f64| {
        b.quad(mat, a.at(q0, y), a.at(q1, y), c.at(q1, y), c.at(q0, y), color, tile);
    };
    // Sloped gravel facing and riprap reach into the Han, not a flat patch
    // of the satellite image. Keep the footpath on a continuous bench.
    let toe = |s: &Section| s.at(s.edge + 1.7, 4.9);
    let lip = |s: &Section| s.at(s.edge - 4.5 - 4.5 * smoothstep(1530., 1610., s.t), LEVEL - 0.68);
    let brow = |s: &Section| s.at(s.edge - 7. - 7. * smoothstep(1530., 1610., s.t), LEVEL - 0.23);
    let path = |s: &Section| s.at(sidewalk(s.t) + 0.34 + plaza(s.t) * 10., LEVEL - 0.06);
    let curb = |s: &Section, y: f64| s.at(sidewalk(s.t), y);
    let railway = |s: &Section| {
        let mut p = s.at(-16., LEVEL);
        p.y = land.ground(p.x, p.z) - 0.17;
        return p;
    };
    b.quad(Mat::STONE, lip(a), toe(a), toe(c), lip(c), 0x99baf3, 4.8);
    b.quad(grass, brow(a), lip(a), lip(c), brow(c), 0xf4e7d1, 14.);
    b.quad(grass, path(a), brow(a), brow(c), path(c), 0xeaf2df, 21.);
    b.quad(grass, railway(a), a.at(-4., 7.95), c.at(-4., 7.95), railway(c), 0xecf6e3, 17.);
    let apron = if quay { pavers(b) } else { grass };
    b.quad(apron, curb(a, 7.98), path(a), path(c), curb(c, 7.98), 0xf9f8f0, 17.);
    strip(apron, 0xf2f3ed, 7.98, -4.08, -1.5, 17.);
    strip(Mat::BED, 0x7488a3, 7.99, -1.64, 1.64, 2.6);
    b.quad(
        if quay { apron } else { Mat::CEMENT },
        a.at(1.64, 7.99),
        curb(a, 7.99),
        curb(c, 7.99),
        c.at(1.64, 7.99),
        if quay { 0xebe8df } else { 0xe4d4bb },
        2.2,
    );
    strip(Mat::BASE, 0xf5ecd8, 8.02, -1.53, -1.44, 3.);
    strip(Mat::BASE, 0xf5ecd8, 8.02, 1.44, 1.53, 3.);
    strip(Mat::BASE, 0xf0be51, 8.02, -0.045, 0.045, 3.);
    if js::floor(a.t / 243.) != js::floor(c.t / 243.) && c.t - a.t > 5. {
        for s in [1., -1.] {
            let at = |f: f64, q: f64| cross(t + s * f).at(s * (0.77 + q), 8.031);
            b.quad(Mat::BASE, at(-1.45, -0.066), at(-1.45, 0.066), at(0.39, 0.066), at(0.39, -0.066), 0xeee9de, 1.);
            b.quad(Mat::BASE, at(0.1, -0.36), at(0.1, 0.36), at(1.5, 0.02), at(1.5, -0.02), 0xeee9de, 1.);
        }
    }
    // Avoid bright point lights at noon. Light strips are visible at night.
    let p = a.at(-3.12, LEVEL);
    let angle = js::atan2(c.at(0., 0.).x - a.at(0., 0.).x, c.at(0., 0.).z - a.at(0., 0.).z);
    if js::floor(a.t / 46.) != js::floor(c.t / 46.) && near(PIER, p.x, p.z) > 7. && near(UNDERPASS, p.x, p.z) > 8. {
        b.block(Mat::BASE, p.x, 10.04, p.z, 0.137, 4.23, 0.137, 0x485053, 0.);
        b.block(Mat::BASE, p.x + 0.38, 12.19, p.z + 0.38, 1.28, 0.14, 0.33, 0x464d50, -PI / 4.);
        b.block(if b.kit.has(LED) { LED } else { Mat::LIGHT }, p.x + 0.65, 12.094, p.z + 0.65, 0.57, 0.046, 0.26, 0xf0ebcf, -PI / 4.);
        if b.kit.has(POOLS) {
            let centre = a.at(0., 8.12);
            b.add(&MARKING, POOLS, Matrix4::new().make_scale(12., 1., 12.).set_position(centre.x, centre.y, centre.z), 0xffe7cb);
        }
    }
    let narrow = t < 215.;
    if quay || narrow {
        let barrier = |s: &Section, y: f64| s.at(sidewalk(s.t) + 0.27 + plaza(s.t) * 10., y);
        let u = barrier(a, 8.44);
        if near(PIER, u.x, u.z) > 8. {
            let color = if narrow { 0x999e9e } else { 0x46555a };
            for y in [8.34, 8.66, 8.94] {
                b.rod(Mat::BASE, barrier(a, y), barrier(c, y), 0.035, color, 0.);
            }
            let v = barrier(c, 8.44);
            let count = js::ceil(u.distance_to(v) / 3.35);
            for k in js::range(0., count) {
                let p = *u.clone().lerp(v, k / count);
                b.block(Mat::BASE, p.x, p.y, p.z, 0.097, 1.08, 0.097, color, angle);
            }
        }
    }
    // The natural strip widens towards Geumho. Mix low riverside growth
    // with a second row of taller trees between the walking paths.
    for q in [-8. - rng.next() * 3., a.edge - 6. - rng.next() * 2., a.edge * 0.61] {
        let Vector3 { x, z, .. } = a.at(q, 0.);
        let high = (!west && q > 10. && q < a.edge - 15.) || (q < 0. && t > 850.);
        if (quay && q > 0. && q < 19.) || (west && q > 0. && q < a.edge - 9.) {
            continue;
        }
        if t > 1510. && js::min(js::min(near(WALK, x, z), near(TRAIL, x, z)), near(GATE, x, z)) < 3.5 {
            continue;
        }
        if rng.next() < 0.36 || near(PIER, x, z) < 6. || near(UNDERPASS, x, z) < 5. {
            continue;
        }
        let h = if high { 4.9 + rng.next() * 5.6 } else { 1.02 + rng.next() * 1.97 };
        if high && !land.rail_pier_clear(x, z, 2.3, false) {
            continue;
        }
        let y = if q < 0. {
            js::max(land.ground(x, z), 7.45)
        } else if q > a.edge - 9. {
            7.14
        } else {
            7.64
        };
        tree(b, x, y, z, h, &rng, h * (0.68 + rng.next() * 0.47) + 0.97, !high);
    }
    if !quay && t < 1520. {
        let r = a.at(a.edge - 7.4, 7.57);
        if rng.next() > 0.28 && near(PIER, r.x, r.z) > 5. {
            reeds(b, r.x, r.y, r.z, &rng, false);
        }
        if narrow {
            let p = a.at(4.6 + rng.next() * 0.83, 7.6);
            tree(b, p.x, p.y, p.z, 1. + rng.next() * 1.12, &rng, 2.1 + rng.next() * 1.45, true);
            // Irregular revetment stones and vines along the foot of the
            // railway embankment, behind the row of path lights.
            let n = js::ceil(a.at(0., 0.).distance_to(c.at(0., 0.)) / 1.12);
            for k in js::range(0., n) {
                let stone = cross(mix(a.t, c.t, k / n)).at(-4.33 - rng.next() * 0.54, 7.96);
                let mut m = *Matrix4::new().make_rotation_y(1.1 + rng.next() * 0.91);
                m.scale(v3(0.75 + rng.next() * 0.62, 0.53 + rng.next() * 0.51, 0.55 + rng.next() * 0.46))
                    .set_position(stone.x, stone.y, stone.z);
                b.add(&ROCK, Mat::CEMENT, &m, if rng.next() < 0.5 { 0xacadaa } else { 0xc0bbb0 });
            }
            if rng.next() > 0.21 {
                let vine = a.at(-5.16, 8.06);
                tree(b, vine.x, vine.y, vine.z, 1.8 + rng.next() * 0.93, &rng, 3.3 + rng.next() * 1.2, true);
            }
        }
    }
    if !west {
        // Reed clumps along the water, with small patches of colour on the
        // landscaped side. Leave the pale walking and red-clay paths open.
        let Vector3 { x, z, .. } = a.at(a.edge - 12., 0.);
        reeds(b, x, 7.49, z, &rng, false);
        let q = a.at(7.5 + rng.next() * 3., 7.9);
        if t > 1710. && js::min(near(WALK, q.x, q.z), near(TRAIL, q.x, q.z)) > 3.25 {
            reeds(b, q.x, q.y, q.z, &rng, t > 2450.);
        }
        if t > 1725. && t < 2330. {
            geumho_garden(b, land, a, &rng);
        }
    }
}
// The Geumho garden has two meandering paths. Keep an open view along
// the river and cluster the spring beds against the inland trail instead.
fn geumho_garden(b: &Batch, land: &dyn Land, s: &Section, rng: &Random) {
    let plant = |q: f64| {
        let Vector3 { x, z, .. } = s.at(q, 0.);
        let d = js::min(near(WALK, x, z), near(TRAIL, x, z));
        if d < 3.7 || near(GATE, x, z) < 4.5 {
            return;
        }
        if d < 9.5 {
            reeds(b, x, 7.94, z, &rng, true);
            if rng.next() < 0.47 {
                tree(b, x, 8., z, 1.1 + rng.next() * 0.58, rng, 2.2 + rng.next() * 1.65, true);
            }
        } else if rng.next() < 0.38 && land.rail_pier_clear(x, z, 3., false) {
            let h = 3.1 + rng.next() * 5.8;
            tree(b, x, 7.92, z, h, rng, h * 0.92, false);
        }
    };
    let mut q = 13. + rng.next() * 7.;
    while q < s.edge - 14. {
        plant(q);
        q += 9. + rng.next() * 5.;
    }
}

fn reeds(b: &Batch, x: f64, y: f64, z: f64, rng: &Random, flowers: bool) {
    let bloom = if flowers { [0xf2cb66, 0xda7984, 0xf3e4cd, 0xd65a67, 0xe88545][(rng.next() * 5.) as usize] } else { 0 };
    for _ in 0..4 {
        let u = x + rng.next() * 2.9 - 1.45;
        let v = z + rng.next() * 2.7 - 1.35;
        let h = if flowers { 0.37 + rng.next() * 0.17 } else { 0.47 + rng.next() * 0.61 };
        let color = if flowers {
            0x769642
        } else if rng.next() < 0.57 {
            0x929358
        } else {
            0x797c4b
        };
        for m in js::range(0., 5.) {
            let a = m * 1.257 + rng.next() * 0.52;
            let dx = js::cos(a);
            let dz = js::sin(a);
            let tip = v3(u + dx * h * 0.47, y + h * (0.68 + rng.next() * 0.39), v + dz * h * 0.47);
            b.quad(
                Mat::BASE,
                v3(u - dz * 0.086, y - 0.17, v + dx * 0.086),
                v3(u + dz * 0.086, y - 0.17, v - dx * 0.086),
                *tip.clone().add(v3(dz * 0.023, 0., -dx * 0.023)),
                tip,
                color,
                1.,
            );
            if flowers && m % 2. == 0. {
                let flower = *Matrix4::new().make_rotation_y(a).scale(v3(0.072, 0.103, 0.065)).set_position(tip.x, tip.y, tip.z);
                b.add(&BLOSSOM, Mat::BASE, &flower, bloom);
            }
        }
    }
}
// Route a continuous ribbon through mitred joints. The shape is shared
// by both sides of the station, independent of the player's train and yaw.
struct Node {
    x: f64,
    z: f64,
    h: f64,
    /// Sideways along the mitre, per metre.
    side: [f64; 2],
}
impl Node {
    fn at(&self, q: f64, y: f64) -> Vector3 {
        v3(self.x + self.side[0] * q, self.h + y, self.z + self.side[1] * q)
    }
}
fn ribbon(points: &[[f64; 2]], height: impl Fn(f64) -> f64) -> Vec<Node> {
    let mut total = 0.;
    let mut headings = Vec::with_capacity(points.len());
    let mut lengths = Vec::with_capacity(points.len());
    lengths.push(0.);
    for ends in points.windows(2) {
        let ([x, z], [u, v]) = (ends[0], ends[1]);
        total += js::hypot(&[u - x, v - z]);
        headings.push(js::atan2(u - x, v - z));
        lengths.push(total);
    }
    let node = |(n, &[x, z]): (usize, &[f64; 2])| {
        let a = headings[n.saturating_sub(1)];
        let b = headings[n.min(headings.len() - 1)];
        let dx = js::cos(a) + js::cos(b);
        let dz = -js::sin(a) - js::sin(b);
        let scale = 1. / js::max(0.84, 1. + js::cos(b - a));
        Node { x, z, h: height(lengths[n] / total), side: [dx * scale, dz * scale] }
    };
    points.iter().enumerate().map(node).collect()
}

// OSM 919400907, 925101287 and 729984712. Follow the upper terrace to
// Hannam underpass and the path beyond Eungbong Bridge.
fn tie_in(b: &Batch, land: &dyn Land, west: bool, i: i32, j: i32) {
    let points = if west { HANNAM_PATH } else { EUNGBONG_PATH };
    let first = cross(if west { -1183. } else { 3423. });
    let mut dense = vec![points[0]];
    for ends in points.windows(2) {
        let ([x, z], [u, v]) = (ends[0], ends[1]);
        let count = js::ceil(js::hypot(&[u - x, v - z]) / 5.5);
        dense.extend(js::range_to(1., count).map(|k| [mix(x, u, k / count), mix(z, v, k / count)]));
    }
    let nodes = ribbon(&dense, |_| 7.99);
    let at = |i: usize, q: f64| {
        if i == 0 {
            return first.at(q, 7.99);
        }
        let v = nodes[i].at(if west { q } else { -q }, 0.);
        v3(v.x, land.ground(v.x, v.z) + 0.105, v.z)
    };
    let ends = [-4., if west { 2.33 } else { 5.2 }];
    for n in 1..nodes.len() {
        let (p, q) = (&nodes[n - 1], &nodes[n]);
        if !in_tile(0.5 * (p.x + q.x), 0.5 * (p.z + q.z), i, j) {
            continue;
        }
        for (lo, hi, mat, tint, h) in [
            (ends[0], -1.64, bank_surface(b), 0xeaf2df, 0.),
            (-1.64, 1.64, Mat::BED, 0x7488a3, 0.),
            (1.64, ends[1], Mat::CEMENT, 0xe4d4bb, 0.),
            (-1.53, -1.44, Mat::BASE, 0xf5ecd8, 0.027),
            (1.44, 1.53, Mat::BASE, 0xf5ecd8, 0.027),
            (-0.045, 0.045, Mat::BASE, 0xeebc51, 0.027),
        ] {
            let [p, q, r, s] = [at(n - 1, lo), at(n - 1, hi), at(n, hi), at(n, lo)].map(|v| v3(v.x, v.y + h, v.z));
            b.quad(mat, p, q, r, s, tint, 2.6);
        }
        // Continue the low path lamps below the highway. The banks narrow
        // towards the underpass, so place shrubs only on open shoulders.
        if n % 8 == 4 {
            let s = at(n, -2.85);
            let e = at(n, -1.84);
            b.block(Mat::BASE, s.x, s.y + 1.78, s.z, 0.13, 3.69, 0.13, 0x485053, 0.);
            let head = *s.clone().lerp(e, 0.5);
            let yaw = js::atan2(s.z - e.z, e.x - s.x);
            b.block(Mat::BASE, head.x, s.y + 3.58, head.z, 1.21, 0.16, 0.28, 0x464d50, yaw);
            b.block(if b.kit.has(LED) { LED } else { Mat::LIGHT }, head.x, s.y + 3.48, head.z, 0.68, 0.055, 0.22, 0xf0ebcf, yaw);
            if b.kit.has(POOLS) {
                let center = at(n, 0.);
                b.add(&MARKING, POOLS, Matrix4::new().make_scale(10., 1., 10.).set_position(center.x, center.y + 0.12, center.z), 0xffe7cb);
            }
        }
        if west && n % 3 == 1 {
            let rng = random(925101287. + n as f64);
            let q = at(n, 4.8 + rng.next() * 1.3);
            if land.rail_pier_clear(q.x, q.z, 1.9, false) {
                tree(b, q.x, q.y - 0.12, q.z, 1.4 + rng.next(), &rng, 2.8 + rng.next(), true);
            }
        }
    }
    if !in_tile(points[0][0], points[0][1], i, j) {
        return;
    }
    for q in ends {
        let a = at(0, q);
        let c = at(1, q);
        b.quad(Mat::CEMENT, a, c, *c.clone().set_y(c.y - 0.1), *a.clone().set_y(land.ground(a.x, a.z) - 0.17), 0xb9b3a7, 3.);
    }
}
// OSM 183272715 + 1029225681 and 1029225682. The one-lane links were
// excluded from the streets layer. Join at the outside lane edges and
// carry the deck down to the Dumo level in one continuous grade.
fn hannam_ramp(b: &Batch, land: &dyn Land, north: bool, road: f64) {
    let points: &[[f64; 2]] = if north {
        &[
            [3012., 4175.],
            [2989., 4136.],
            [2963., 4088.],
            [2952., 4065.],
            [2947., 4042.],
            [2950., 4022.],
            [2963., 3999.],
            [2989., 3967.],
            [3019., 3927.],
            [3048., 3881.],
            [3066., 3850.],
        ]
    } else {
        &[
            [2989., 4204.],
            [2956., 4164.],
            [2927., 4133.],
            [2908., 4112.],
            [2890., 4100.],
            [2878., 4094.],
            [2861., 4091.],
            [2849., 4091.],
            [2834., 4081.],
        ]
    };
    let [x, z] = points[0];
    let top = 30.4 - 7.4 * ((x - 2835.) * 582. + (z - 3963.) * 787.) / (582. * 582. + 787. * 787.);
    ramp(b, land, &ribbon(points, |t| mix(top, road, t)), None, false);
}
// Single-lane links omitted by the road width cutoff. Fit the short
// loop to the divided road edges, keeping the lower cycle deck clear.
// OSM 59079272, 59059292 and 59059279.
pub fn oksu_ramps(b: &Batch, land: &dyn Land, i: i32, j: i32) {
    if !matches!(&*b.course.line.code, "Kc" | "K3") {
        return;
    }
    if i == 15 && j == 9 {
        // OSM 83339292 bridges the gap where the two carriageways divide.
        let points = &[[3968., 2495.], [3979., 2489.], [3990.6, 2482.5]];
        let a = ttukseom_link_level(&b.course, 3968.);
        let c = ttukseom_link_level(&b.course, 3990.6);
        ramp(b, land, &ribbon(points, |f| mix(a, c, f)), None, false);
    }
    if !(17..=20).contains(&i) || !(9..=11).contains(&j) {
        return;
    }
    const LOOP: &[[f64; 2]] = &[
        [4797., 2341.],
        [4774., 2356.],
        [4761., 2365.],
        [4750., 2373.],
        [4738., 2381.],
        [4727., 2385.],
        [4719., 2387.],
        [4712., 2387.],
        [4705., 2387.],
        [4699., 2385.],
        [4693., 2382.],
        [4683., 2376.],
        [4675., 2366.],
        [4669., 2356.],
        [4667., 2344.],
        [4667., 2332.],
        [4670., 2321.],
        [4677., 2310.],
        [4687., 2301.],
        [4699., 2294.],
        [4714., 2289.],
        [4730., 2287.],
        [4745., 2288.],
        [4762., 2292.],
        [4772., 2295.],
        [4795., 2304.],
        [4817., 2313.],
    ];
    const LINK: &[[f64; 2]] = &[
        [4778., 2366.],
        [4762., 2375.],
        [4740., 2394.],
        [4723., 2410.],
        [4693., 2438.],
        [4673., 2456.],
        [4652., 2475.],
        [4632., 2491.],
        [4609., 2509.],
        [4601., 2514.],
        [4588., 2520.],
        [4574., 2524.],
        [4561., 2527.],
        [4546., 2527.],
        [4534., 2527.],
        [4520., 2524.],
        [4496., 2517.],
        [4455., 2505.],
        [4420., 2494.],
        [4383., 2484.],
        [4346., 2477.],
    ];
    let tile = |x: f64, z: f64| in_tile(x, z, i, j);
    ramp(b, land, &ribbon(LOOP, |t| mix(12.34, 16.13, t) + 1.27 * js::sin(t * PI)), Some(&tile), true);
    ramp(b, land, &ribbon(LINK, |t| mix(12.01, 18.95, smoothstep(0., 0.86, t))), Some(&tile), false);
    // Both arms of Dongbu arterial (OSM 59059278 and 59059264) form
    // nested loops beneath the doubled highway. 769547608 is the direct
    // turn from the east. All three grades are visual estimates.
    const INNER: &[[f64; 2]] = &[
        [4530., 2577.],
        [4557., 2598.],
        [4581., 2611.],
        [4592., 2620.],
        [4604., 2635.],
        [4609., 2652.],
        [4608., 2670.],
        [4601., 2684.],
        [4586., 2695.],
        [4568., 2700.],
        [4556., 2700.],
        [4544., 2696.],
        [4533., 2687.],
        [4522., 2673.],
        [4516., 2653.],
        [4515., 2639.],
        [4518., 2621.],
        [4524., 2609.],
        [4534., 2598.],
        [4552., 2581.],
        [4575., 2561.],
        [4604., 2537.],
        [4638., 2509.],
        [4674., 2480.],
        [4708., 2449.],
        [4732., 2433.],
    ];
    const OUTER: &[[f64; 2]] = &[
        [4778., 2366.],
        [4768., 2381.],
        [4737., 2411.],
        [4703., 2443.],
        [4654., 2485.],
        [4611., 2521.],
        [4568., 2557.],
        [4530., 2589.],
        [4519., 2599.],
        [4509., 2618.],
        [4505., 2639.],
        [4507., 2661.],
        [4516., 2682.],
        [4525., 2694.],
        [4537., 2702.],
        [4551., 2708.],
        [4564., 2709.],
        [4578., 2707.],
        [4609., 2697.],
        [4630., 2690.],
        [4646., 2686.],
        [4674., 2685.],
        [4703., 2690.],
        [4729., 2701.],
        [4768., 2722.],
        [4810., 2745.],
        [4852., 2760.],
        [4896., 2775.],
        [4931., 2787.],
        [4994., 2814.],
        [5014., 2817.],
    ];
    const TURN: &[[f64; 2]] = &[
        [4889., 2718.],
        [4848., 2683.],
        [4812., 2663.],
        [4776., 2645.],
        [4727., 2622.],
        [4693., 2604.],
        [4683., 2598.],
        [4668., 2580.],
        [4662., 2569.],
        [4656., 2543.],
        [4657., 2530.],
        [4664., 2507.],
        [4679., 2486.],
        [4714., 2454.],
        [4732., 2433.],
    ];
    ramp(b, land, &ribbon(INNER, |t| mix(18.95, 11.88, smoothstep(0., 0.53, t))), Some(&tile), false);
    ramp(b, land, &ribbon(OUTER, |t| mix(12.01, 18.38, smoothstep(0.46, 0.78, t))), Some(&tile), false);
    ramp(b, land, &ribbon(TURN, |t| mix(20.78, 11.88, smoothstep(0.28, 0.88, t))), Some(&tile), false);
}
fn ramp(b: &Batch, land: &dyn Land, nodes: &[Node], tile: Option<&dyn Fn(f64, f64) -> bool>, green: bool) {
    let mut distance = 0.;
    for k in 1..nodes.len() {
        let (p, q) = (&nodes[k - 1], &nodes[k]);
        let w = 2.54;
        distance += js::hypot(&[q.x - p.x, q.z - p.z]);
        let support = distance >= 26. && k < nodes.len() - 1 && (!green || near(CYCLE_BRIDGE, q.x, q.z) > 5.2);
        if support {
            distance = 0.;
        }
        if tile.is_some_and(|inside| !inside((p.x + q.x) / 2., (p.z + q.z) / 2.)) {
            continue;
        }
        b.quad(Mat::BED, p.at(w, 0.), p.at(-w, 0.), q.at(-w, 0.), q.at(w, 0.), 0x8199b4, 3.);
        b.quad(Mat::CEMENT, p.at(-w, -1.51), p.at(w, -1.51), q.at(w, -1.51), q.at(-w, -1.51), if green { 0x4b766a } else { 0x6b7877 }, 2.8);
        for s in [-1., 1.] {
            let a = if s > 0. { p } else { q };
            let c = if s > 0. { q } else { p };
            let parapet = if k > 1 && k < nodes.len() - 1 { 0.62 } else { 0. };
            b.quad(Mat::CEMENT, a.at(w * s, parapet), c.at(w * s, parapet), c.at(w * s, -0.4), a.at(w * s, -0.4), 0xd1d1ca, 3.);
            b.quad(
                Mat::BASE,
                a.at(w * s, -0.4),
                c.at(w * s, -0.4),
                c.at(w * s, -1.51),
                a.at(w * s, -1.51),
                if green { 0x609381 } else { 0xb2aea4 },
                1.,
            );
            if green {
                b.rod(Mat::BASE, a.at(w * s, -0.38), a.at(w * s, -1.51), 0.075, 0x498373, 0.13);
            }
            if parapet > 0. {
                b.rod(Mat::BASE, p.at(w * s, 0.66), q.at(w * s, 0.66), 0.057, 0x99a09c, 0.19);
            }
            b.rod(Mat::BASE, p.at(1.98 * s, 0.032), q.at(1.98 * s, 0.032), 0.025, 0xefe9da, 0.12);
        }
        if !support {
            continue;
        }
        let foot = land.ground(q.x, q.z) - 0.6;
        let y = q.h - 1.46;
        if y <= foot + 0.1 {
            continue;
        }
        if green {
            b.rod(Mat::CEMENT, q.at(0., -1.46), v3(q.x, foot, q.z), 1.1, 0xd2ccbb, 0.);
            if foot < 5.3 {
                b.rod(Mat::CEMENT, v3(q.x, 5.3, q.z), v3(q.x, 7.52, q.z), 1.11, 0xf8f8ea, 0.);
            }
        } else {
            b.block(Mat::SEOUL_PIER, q.x, (y + foot) / 2., q.z, 2.38, y - foot, 1.68, 0xb4aea3, js::atan2(q.x - p.x, q.z - p.z));
        }
    }
}
fn walkways(b: &Batch, i: i32, j: i32) {
    // The Geumho opening leads to a loop of dirt paths upstream from
    // Dumo. The sidewalk over Jungnangcheon is separate from the road.
    let path = |line: &[[f64; 2]], width: f64, color: u32, y: f64, bridge: bool, paving: Mat| {
        let nodes = ribbon(line, |t| y + (if bridge { js::sin(t * PI) * 1.1 } else { 0. }));
        for n in 1..nodes.len() {
            let (a, c) = (&nodes[n - 1], &nodes[n]);
            if !in_tile((a.x + c.x) / 2., (a.z + c.z) / 2., i, j) {
                continue;
            }
            let w = width / 2.;
            let deck = bridge && width == 5.3;
            let lane = |lo: f64, hi: f64, h: f64, tint: u32, mat: Mat| {
                b.quad(mat, a.at(hi, h), a.at(lo, h), c.at(lo, h), c.at(hi, h), tint, 2.5);
            };
            if deck {
                // The footway is on the downstream side when crossing south.
                lane(-w, -0.76, 0., 0xead5bd, Mat::CEMENT);
                lane(-0.76, w, 0., 0x747880, Mat::BED);
                lane(-0.93, -0.85, 0.021, 0xf7f4e8, Mat::BASE);
                lane(-0.69, -0.61, 0.021, 0xf7f4e8, Mat::BASE);
                lane(0.85, 0.94, 0.021, 0xf6bc46, Mat::BASE);
                lane(2.45, 2.54, 0.021, 0xf7f4e8, Mat::BASE);
                b.quad(Mat::CEMENT, a.at(-w, -0.6), a.at(w, -0.6), c.at(w, -0.6), c.at(-w, -0.6), 0xb2aa9b, 1.);
            } else {
                lane(-w, w, 0., color, if paving == PAVING { pavers(b) } else { paving });
            }
            if !bridge {
                continue;
            }
            for s in [w, -w] {
                let u = if s > 0. { a } else { c };
                let v = if s > 0. { c } else { a };
                b.quad(Mat::CEMENT, u.at(s, 0.), v.at(s, 0.), v.at(s, -0.6), u.at(s, -0.6), 0xb3ab9e, 3.);
                b.rod(Mat::BASE, a.at(s, 1.12), c.at(s, 1.12), 0.061, if deck { 0x9f6e50 } else { 0x657174 }, 0.);
                for h in [0.16, 0.94] {
                    b.rod(Mat::BASE, a.at(s, h), c.at(s, h), 0.04, 0x465257, 0.);
                }
                let count = js::ceil(js::hypot(&[a.x - c.x, a.z - c.z]) / (if deck { 0.58 } else { 2.9 }));
                for r in js::range(0., count) {
                    let p = *a.at(s, 0.).lerp(c.at(s, 0.), r / count);
                    let size = if deck && r % 4. != 0. { 0.031 } else { 0.085 };
                    b.block(Mat::BASE, p.x, p.y + 0.54, p.z, size, 1.13, size, 0x465257, 0.);
                }
            }
            if n > 1 {
                b.block(Mat::CEMENT, a.x, (a.h + 3.6) / 2., a.z, 1.5, a.h - 4.5, 1.55, 0xb8ada0, 0.);
            }
        }
    };
    path(WALK, 2.75, 0xe1d2c3, 8.01, false, Mat::BED);
    path(TRAIL, 2.33, 0xba855a, 8.018, false, Mat::BED);
    path(
        &[[4102., 2469.], [4121., 2467.], [4144., 2438.], [4166., 2423.], [4185., 2421.], [4190., 2414.]],
        2.,
        0xc8a784,
        8.032,
        false,
        Mat::BED,
    );
    path(&[[4150., 2463.], [4165., 2457.], [4192., 2437.], [4198., 2415.]], 2., 0xc8a784, 8.024, false, Mat::BED);
    path(
        &[[4566., 2240.], [4603., 2231.], [4609., 2232.], [4610., 2238.], [4585., 2245.], [4567., 2244.], [4566., 2240.]],
        2.3,
        0xcd8750,
        8.04,
        false,
        Mat::BED,
    );
    path(&[[3555., 2829.], [3579., 2873.]], 3.2, 0xeae9df, 8.03, false, PAVING);
    path(&[[3472., 2989.], [3485.5, 2997.9]], 4.8, 0xfafaf5, 8.05, false, PAVING);
    path(&[[4086., 2449.], [4078., 2436.], [4062., 2380.]], 3., 0x948474, 8.03, true, Mat::BED);
    path(&[[4086., 2449.], [4102., 2469.]], 3., 0x948474, 8.03, false, Mat::BED);
    // OSM 851205267, circular trail junction beneath Yongbi Bridge.
    let loop_ = std::array::from_fn::<_, 21, _>(|i| {
        let a = i as f64 * PI / 10.;
        [4635.5 + 9. * js::cos(a), 2223. + 9. * js::sin(a)]
    });
    path(&loop_, 3.1, 0x928373, 8.024, false, Mat::BED);
    path(&[[4638., 2232.], [4641., 2240.]], 4.6, 0x998573, 8.04, false, Mat::BED);
    let spans = std::array::from_fn::<_, 7, _>(|k| {
        let k = k as f64;
        [mix(CYCLE_BRIDGE[0][0], CYCLE_BRIDGE[1][0], k / 6.), mix(CYCLE_BRIDGE[0][1], CYCLE_BRIDGE[1][1], k / 6.)]
    });
    path(&spans, 5.3, 0xa89f8f, 8.05, true, Mat::BED);
    path(&[[4738., 2371.], [4757., 2394.], [4784., 2436.]], 4.8, 0x96836a, 8.04, false, Mat::BED);
}
fn to_the_pier(ctx: &Pen, w: f64, h: f64) {
    ctx.set_fill_style(css("#0c385c"));
    ctx.fill_rect(0., 0., w, h);
    ctx.set_fill_style(css("#52d0cf"));
    ctx.fill_rect(0., 0., w, 15.);
    ctx.set_fill_style(css("#fff"));
    ctx.set_text_align(Align::Center);
    ctx.set_font(Font::new(&["sans-serif"], 700, 41.));
    ctx.fill_text("한강버스", w / 2., 77., None);
    ctx.set_font(Font::new(&["sans-serif"], 700, 37.));
    ctx.fill_text("옥수선착장", w / 2., 136., None);
    ctx.set_font(Font::new(&["sans-serif"], 400, 24.));
    ctx.fill_text("Oksu Pier", w / 2., 177., None);
    ctx.fill_rect(93., 242., 70., 30.);
    ctx.fill_rect(111., 231., 34., 11.);
    ctx.begin_path();
    ctx.move_to(61., 278.);
    ctx.line_to(194., 278.);
    ctx.line_to(163., 318.);
    ctx.line_to(92., 318.);
    ctx.fill();
    ctx.fill_rect(55., 327., 146., 5.);
    ctx.set_font(Font::new(&["sans-serif"], 700, 98.));
    ctx.fill_text("↑", w / 2., 459., None);
}
fn to_the_station(ctx: &Pen, w: f64, h: f64) {
    ctx.set_fill_style(css("#0c385c"));
    ctx.fill_rect(0., 0., w, h);
    ctx.set_fill_style(css("#52d0cf"));
    ctx.fill_rect(0., 0., w, 15.);
    ctx.set_fill_style(css("#fff"));
    ctx.set_text_align(Align::Center);
    ctx.set_font(Font::new(&["sans-serif"], 700, 51.));
    ctx.fill_text("옥수역", w / 2., 106., None);
    ctx.set_font(Font::new(&["sans-serif"], 400, 26.));
    ctx.fill_text("Oksu Station", w / 2., 152., None);
    ctx.set_fill_style(css("#ec6d1f"));
    ctx.begin_path();
    ctx.arc(60., 245., 37., 0., PI * 2.);
    ctx.fill();
    ctx.set_fill_style(css("#70c2a9"));
    ctx.fill_rect(107., 209., 128., 72.);
    ctx.set_fill_style(css("#fff"));
    ctx.set_font(Font::new(&["sans-serif"], 700, 44.));
    ctx.fill_text("3", 60., 261., None);
    ctx.set_fill_style(css("#132e3b"));
    ctx.set_font(Font::new(&["sans-serif"], 700, 23.));
    ctx.fill_text("경의중앙", 171., 254., None);
    ctx.set_fill_style(css("#fff"));
    ctx.set_font(Font::new(&["sans-serif"], 700, 122.));
    ctx.fill_text("→", w / 2., 446., None);
}
fn pier_guide(b: &Batch) {
    // Small sign on the dry side of the floating bridge.
    let x = 3479.;
    let z = 2989.6;
    const KEY: Mat = mat("Oksu pier guide");
    let yaw = js::atan2(-52., -34.);
    b.block(Mat::BASE, x, 9.37, z, 0.98, 2.79, 0.18, 0x164267, yaw);
    if !b.kit.has(KEY) {
        b.kit.sign("Oksu pier guide", &Arc::new(canvas_map(256., 512., to_the_pier)), 0.92);
    }
    b.own_sign(KEY);
    let mut m = *Matrix4::new().make_rotation_y(yaw).scale(v3(0.94, 1.88, 1.));
    b.add(&WASH, KEY, m.set_position(x + 0.098 * js::sin(yaw), 9.78, z + 0.098 * js::cos(yaw)), 0xffffff);
    // Approximate wayfinding face for passengers leaving the ferry.
    const BACK: Mat = mat("Oksu station transfer");
    if !b.kit.has(BACK) {
        b.kit.sign("Oksu station transfer", &Arc::new(canvas_map(256., 512., to_the_station)), 0.92);
    }
    b.own_sign(BACK);
    let mut face = *Matrix4::new().make_rotation_y(yaw + PI).scale(v3(0.94, 1.88, 1.));
    b.add(&WASH, BACK, face.set_position(x - 0.098 * js::sin(yaw), 9.78, z - 0.098 * js::cos(yaw)), 0xffffff);
}
fn waypost(c: &Pen, s: f64) {
    let rows = ["군자교 6.5㎞", "보광지하보도 3.3㎞", "살곶이체육공원 3.6㎞", "한남대교 1.3㎞", "서울숲 2.3㎞"];

    c.set_fill_style(css("#edeae2"));
    for [x, r] in [[284., 24.], [319., 38.], [354., 24.]] {
        c.begin_path();
        c.arc(x, 42., r, PI, 2. * PI);
        c.fill();
    }
    c.fill_rect(260., 42., 118., 9.);
    for (i, label) in rows.into_iter().enumerate() {
        let y = 69. + 81. * i as f64;
        let d = if i % 2 == 0 { s } else { -s };
        c.set_fill_style(css("#145c98"));
        c.set_stroke_style(css("#273a4a"));
        c.set_line_width(4.);
        c.begin_path();
        c.move_to(320., y);
        c.line_to(320. + 264. * d, y);
        c.line_to(320. + 295. * d, y + 31.);
        c.line_to(320. + 264. * d, y + 62.);
        c.line_to(320., y + 62.);
        c.close_path();
        c.fill();
        c.stroke();
        c.set_fill_style(css("#f8faf8"));
        c.set_font(Font::new(&["Seoul", "sans-serif"], 500, 34.));
        c.set_text_align(Align::Center);
        c.fill_text(label, 320. + 143. * d, y + 44., 233.);
    }
}
/// The arrows are thin painted boards. `s` is the side they are read from.
pub(super) fn trail_board(kit: &Surfaces, s: f64) -> Mat {
    let name = if s < 0. { "Oksu trails -1" } else { "Oksu trails 1" };
    let key = mat(name);
    if !kit.has(key) {
        super::painted::painted(kit, name, canvas_map(640., 480., |c, _, _| waypost(c, s)), 0.72);
        kit.edit(key, false, |m| m.alpha_test = 0.48);
    }
    key
}
// Distances on the Oksu riverside waypost in the June 2026 cycling
// photos (ipbg1.tistory.com/6882402). Face each arrow along the route.
fn trail_guide(b: &Batch) {
    let p = cross(696.).at(5.76, 7.96);
    let yaw = 0.56;
    b.rod(Mat::BASE, p, *p.clone().add(v3(0., 3.39, 0.)), 0.075, 0x30363d, 0.);
    b.rod(Mat::BASE, *p.clone().add(v3(0., 0.55, 0.)), *p.clone().add(v3(0., 0.63, 0.)), 0.082, 0xd6b55d, 0.);
    for s in [-1., 1.] {
        let key = trail_board(&b.kit, s);
        b.own_sign(key);
        let mut face = *Matrix4::new().make_rotation_y(if s > 0. { yaw } else { yaw + PI }).scale(v3(2.16, 1.62, 1.));
        b.add(&WASH, key, face.set_position(p.x + s * 0.082 * js::sin(yaw), 10.64, p.z + s * 0.082 * js::cos(yaw)), 0xffffff);
    }
}
// OSM 729373006 and benches 7876362057–61 at Yongbi Rest Area.
fn yongbi(b: &Batch) {
    b.quad(Mat::GRANITE, v3(4645., 8.01, 2213.), v3(4643., 8.01, 2228.), v3(4663., 8.01, 2241.), v3(4684., 8.01, 2230.), 0xc1b29d, 2.3);
    for [x, z] in [[4677., 2232.], [4674., 2234.], [4670., 2236.], [4667., 2237.], [4664., 2239.]] {
        b.block(Mat::BASE, x, 8.5, z, 1.95, 0.15, 0.59, 0x937158, 0.47);
        b.block(Mat::BASE, x - 0.16, 8.77, z, 1.95, 0.41, 0.095, 0xa28166, 0.47);
        for s in [-1., 1.] {
            b.block(Mat::BASE, x + s * 0.71, 8.22, z - s * 0.36, 0.081, 0.47, 0.54, 0x3a4445, 0.47);
        }
    }
}
// Benches, open steel shelters and green rental bicycles at Oksu.
// Object dimensions and exact intervals are estimates from park photos.
fn furniture(b: &Batch, t: f64, shade: bool, bikes: bool) {
    let p = cross(t).at(9.4, 7.95);
    let d = *cross(t + 1.).at(9.4, 0.).sub(p);
    let yaw = js::atan2(d.x, d.z);
    if bikes {
        // The paving falls 4 cm from the kerb to the outer edge of the path.
        let near = sidewalk(t);
        let far = near + 0.34 + plaza(t) * 10.;
        let y = 7.98 + (LEVEL - 0.06 - 7.98) * (9.4 - near) / (far - near);
        return bike_rack(b, v3(p.x, y, p.z), yaw + PI);
    }
    let u = js::sin(yaw);
    let v = js::cos(yaw);
    let at = |w: f64, h: f64, l: f64| v3(p.x - v * w + u * l, p.y + h, p.z + u * w + v * l);
    let box_ = |w: f64, h: f64, l: f64, width: f64, height: f64, length: f64, color: u32| {
        let q = at(w, h, l);
        b.block(Mat::BASE, q.x, q.y, q.z, width, height, length, color, yaw);
    };
    let slate = 0x343e42;
    let bench = 0x965b3c;
    if shade {
        for s in [-1., 1.] {
            for h in [-1.45, 1.45] {
                box_(h, 1.46, s * 3., 0.16, 2.97, 0.18, slate);
            }
            for k in js::range(0., 6.) {
                box_(s * (1.25 - k * 0.17), 1.46, s * 3., 0.071, 2.88, 0.112, slate);
            }
            box_(s * 0.91, 0.12, s * 3., 1.07, 0.13, 0.14, slate);
            box_(0., 2.88, s * 3., 3.1, 0.27, 0.22, slate);
            box_(s * 1.45, 2.9, 0., 0.17, 0.24, 6.15, slate);
            // Mount flower boxes on the inside of the slatted end screens.
            box_(s * 0.83, 1.31, s * 2.77, 1.06, 0.26, 0.36, bench);
            for k in js::range_to(-2., 2.) {
                let w = s * (0.83 + k * 0.17);
                b.add(&BLOSSOM, Mat::BASE, &placed(Matrix4::new().make_scale(0.19, 0.16, 0.17), at(w, 1.48, s * 2.77)), 0x769642);
                b.add(
                    &BLOSSOM,
                    Mat::BASE,
                    &placed(Matrix4::new().make_scale(0.11, 0.09, 0.11), at(w, 1.62, s * 2.77)),
                    if k % 2. != 0. { 0xf2cb66 } else { 0xd65a67 },
                );
            }
        }
        for i in js::range_to(-11., 11.) {
            box_(0., 2.9, i * 0.25, 2.9, 0.13, 0.112, 0x6e4a38);
        }
    }
    for l in [-1.33, 1.33] {
        let rows: &[f64] = if shade { &[-0.71, 0.68] } else { &[0.] };
        for &w in rows {
            for s in [-1., 1.] {
                box_(w - 0.13, 0.22, l + s * 0.84, 0.56, 0.47, 0.081, slate);
            }
            for n in js::range(0., 4.) {
                box_(w - 0.4 + n * 0.16, 0.48, l, 0.146, 0.061, 2.13, bench);
            }
            if w < 0. {
                continue;
            }
            for n in js::range(0., 3.) {
                box_(w + 0.21, 0.6 + n * 0.12, l, 0.075, 0.11, 2.13, bench);
            }
            for s in [-1., 1.] {
                box_(w + 0.26, 0.65, l + s * 0.84, 0.075, 0.52, 0.076, slate);
            }
        }
    }
}

// Broken tree cover between the houses above Seobinggo-ro. Test the
// source footprints, so the same gaps remain at every drawing distance.
fn hillside_trees(b: &Batch, land: &dyn Land, i: i32, j: i32) {
    if i > 13 || j < 11 {
        return;
    }
    let rng = random((i * 34137 + j * 317) as f64);
    let towers: Vec<&[f64; 6]> =
        (i - 1..=i + 1).flat_map(|u| (j - 1..=j + 1).map(move |v| (u, v))).flat_map(|cell| land.background_towers(cell)).collect();
    let clear = |x: f64, z: f64, r: f64| {
        land.planting_clear(x, z, r * 2.)
            && !towers.iter().any(|&&[a, d, w, l, yaw, _]| {
                let (dx, dz) = (x - a, z - d);
                let reach = w + l + 2. * r;
                if dx * dx + dz * dz > reach * reach {
                    return false;
                }
                let (c, s) = (js::cos(yaw * 0.001), js::sin(yaw * 0.001));
                js::abs(dx * c + dz * s) < w * 0.5 + r && js::abs(dz * c - dx * s) < l * 0.5 + r
            })
    };
    for u in js::range(0., 25.) {
        for v in js::range(0., 25.) {
            let x = i as f64 * 250. + 10. * (u + rng.next());
            let z = j as f64 * 250. + 10. * (v + rng.next());
            if x - z < -880. || x - z > 110. {
                continue;
            }
            let q = oksu_offset(x, z);
            if q < -157. || q > -59. || rng.next() < 0.21 {
                continue;
            }
            let h = 3.4 + rng.next() * 6.1;
            let w = h * 0.94;
            if clear(x, z, w * 0.58) {
                tree(b, x, land.ground(x, z), z, h, &rng, w, h < 5.7);
            }
        }
    }
}

pub fn oksu_park(b: &Batch, land: &dyn Land, i: i32, j: i32) {
    if !(9..=20).contains(&i) || !(6..=17).contains(&j) || !matches!(&*b.course.line.code, "K3" | "Kc") {
        return;
    }
    if i <= 11 && j >= 16 {
        tie_in(b, land, true, i, j);
    }
    if i < 11 || j > 16 {
        return;
    }
    hillside_trees(b, land, i, j);
    for ends in OKSU_KNOTS.windows(2) {
        let (left, right) = (ends[0], ends[1]);
        if left > ((i - j + 1) * 250 + 8) as f64 || right < ((i - j - 1) * 250 - 8) as f64 {
            continue;
        }
        let parts = js::ceil((right - left) / 11.);
        let mut a = cross(left);
        for k in js::range_to(1., parts) {
            let c = cross(mix(left, right, k / parts));
            let p = *a.at(0., 0.).lerp(c.at(0., 0.), 0.5);
            if in_tile(p.x, p.z, i, j) {
                section_strip(b, land, &a, &c);
            }
            a = c;
        }
    }
    walkways(b, i, j);
    if in_tile(5123., 1700., i, j) {
        tie_in(b, land, false, i, j);
    }
    if in_tile(3479., 2989., i, j) {
        pier_guide(b);
    }
    if in_tile(3577., 2881., i, j) {
        trail_guide(b);
    }
    if in_tile(4664., 2239., i, j) {
        yongbi(b);
    }
    for t in [438., 457., 525., 554., 680., 718.] {
        let p = cross(t).at(9.4, LEVEL);
        if in_tile(p.x, p.z, i, j) {
            furniture(b, t, t == 457. || t == 554., t == 680.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check, course, model};
    use crate::scene::cheongdam::*;
    use crate::scene::hanyang_seoul::hanyang_roads;
    use crate::scene::land::{Cell, Surface};
    use crate::scene::oksu_station::tests::cost;
    use crate::scene::road_network::RoadNetwork;
    use crate::scene::road_network::tests::{MAP, columns};
    use crate::scene::ttukseom::*;
    use crate::scene::verge::{VergeLand, set_verge_land};

    /// The same as in scripts/port/cases/scene/east-park.mjs.
    struct Ground(Vec<(Cell, Vec<[f64; 6]>)>);
    impl Ground {
        fn new() -> Self {
            let tower =
                |i: i32, j: i32, k: i32| [i * 250 + k * 71 % 250, j * 250 + k * 113 % 250, 9 + k, 7 + k % 5, k * 211, 12].map(f64::from);
            let cell = |i, j| ((i, j), (0..14).map(|k| tower(i, j, k)).collect());
            Self((8..15).flat_map(|i| (10..19).map(move |j| cell(i, j))).collect())
        }
    }
    impl Surface for Ground {
        fn ground(&self, x: f64, z: f64) -> f64 {
            14. + js::floor(x / 64.) % 7. * 0.83 + js::floor(z / 96.) % 5. * 1.17 + 0.001 * (x % 64.)
        }
    }
    impl Land for Ground {
        fn planting_clear(&self, x: f64, _: f64, w: f64) -> bool {
            js::floor((x - w) / 45.) % 4. != 1.
        }
        fn rail_pier_clear(&self, x: f64, _: f64, _: f64, paths: bool) -> bool {
            js::floor((x + if paths { 9. } else { 0. }) / 60.) % 6. != 2.
        }
        fn background_towers(&self, cell: Cell) -> &[[f64; 6]] {
            self.0.iter().find(|c| c.0 == cell).map_or(&[], |c| &c.1)
        }
    }
    fn kit_with(lamps: bool) -> Arc<Surfaces> {
        let kit = Surfaces::open();
        kit.set("Seoul foliage", kit.material(Mat::BASE).plain_copy());
        if lamps {
            for key in ["Street LEDs", "Street lighting"] {
                kit.set(key, Material { color: rgb(0.83, 0.83, 0.83), ..Material::basic() });
            }
        }
        kit
    }
    fn made(kit: &Surfaces) -> Value {
        cheongdam_lighting(kit);
        let own = [
            "Cheongdam wire mesh",
            "Ttukseom gallery",
            "Cheongdam V lighting",
            "Cheongdam pier lighting",
            "Ttukseom pools",
            "Ttukseom paths",
            "Ttukseom pool entry",
            "Jabeolle cycleway",
            "Oksu paving",
            "Oksu pier guide",
            "Oksu station transfer",
            "Oksu trails -1",
            "Oksu trails 1",
        ];
        let one = |name: &str| {
            let key = mat(name);
            let vertex = (key == PAVING).then(|| Value::from(&*kit.vertex_material(key)));
            Value::List(vec![(&*kit.material(key)).into(), vertex.into()])
        };
        Value::List(own.into_iter().filter(|n| kit.has(mat(n))).map(one).collect())
    }

    #[test]
    fn pictures_are_the_same_as_the_web() {
        use crate::scene::{cheongdam, jayang, ttukseom};
        let web = seoul_canvas::trace::Web::run("east");
        web.check("park 14.0", setts);
        web.check("park 14.1", |p, _, _| waypost(p, -1.));
        web.check("park 14.2", |p, _, _| waypost(p, 1.));
        web.check("park 13.0", to_the_pier);
        web.check("park 13.1", to_the_station);
        web.check("bridge.0", |p, w, h| cheongdam::gallery_panels(p, w, h, false));
        web.check("bridge.1", |p, w, h| cheongdam::gallery_panels(p, w, h, true));
        web.check("bridge.2", ttukseom::park_map);
        web.check("bridge.4", ttukseom::entry_banner);
        web.check("bridge.5", ttukseom::lane_marks);
        web.check("bridge.6", |p, w, h| cheongdam::wash(p, w, h, true));
        web.check("bridge.7", |p, w, h| cheongdam::wash(p, w, h, false));
        for n in 1..=4 {
            web.check(&format!("jayang.{}", n - 1), |p, w, h| jayang::totem(p, n, w, h));
        }
        assert_eq!(web.drawings.len(), 17);
        if std::env::var_os("PORT_COST").is_some() {
            use crate::canvas::canvas_map;
            use crate::scene::oksu_station::tests::spent;
            println!("park map {:.1} ms", spent(|| canvas_map(3072., 960., ttukseom::park_map)));
            println!("lane marks {:.1} ms", spent(|| canvas_map(180., 3072., ttukseom::lane_marks)));
            println!("gallery {:.1} ms", spent(|| canvas_map(2048., 384., |p, w, h| cheongdam::gallery_panels(p, w, h, false))));
            println!("setts {:.1} ms", spent(|| canvas_map(512., 512., setts)));
        }
    }

    #[test]
    fn same_as_web() {
        let land = Ground::new();
        let cells = || (8..=21).flat_map(|i| (5..=18).map(move |j| (i, j)));
        check("scene/east-park", |case, input| {
            if case == "hanyang" {
                let mut roads = RoadNetwork::new(MAP.clone());
                hanyang_roads(&mut roads);
                let rows = |cell| roads.cell(cell).map(|id| columns(&roads[id])[..17].to_vec()).collect::<Vec<_>>();
                return (16..=23).flat_map(|i| (0..=6).map(move |j| (i, j))).map(rows).collect::<Vec<_>>().into();
            }
            let c = course(input);
            let kit = kit_with(input["lamps"].some().is_none_or(|v| v.bool()));
            if case.starts_with("park") {
                let tile = |(i, j)| {
                    let b = Batch::new(&c, &kit, "");
                    oksu_park(&b, &land, i, j);
                    oksu_ramps(&b, &land, i, j);
                    b.finish()
                };
                cost(&format!("{case}, densest tile"), || tile((14, 11)));
                let draws = Value::List(cells().map(|cell| model(&tile(cell), &kit)).collect());
                return Value::object([("draws", draws), ("made", made(&kit))]);
            }
            if case.starts_with("bridge") {
                let land = VergeLand {
                    roof_at: None,
                    street: None,
                    yard: None,
                    planting_clear: Box::new(|_, _, _| true),
                    ground: Some(Box::new(|x, z| Ground(vec![]).ground(x, z))),
                    rail_pier_clear: None,
                    water: None,
                    joins: None,
                };
                set_verge_land(&c, land);
                let bridge = |s: &Value| {
                    let build = || cheongdam_bridge(Batch::new(&c, &kit, ""), s[0].num(), s[1].num());
                    model(&cost(case, build), &kit)
                };
                let draws = Value::List(input["spans"].list().iter().map(bridge).collect());
                return Value::object([("draws", draws), ("made", made(&kit))]);
            }
            let b = Batch::new(&c, &kit, "");
            let mut roads = RoadNetwork::new(MAP.clone());
            if case.starts_with("pier") {
                let row = |id| {
                    let r: &Road = &roads[id];
                    let (a, z) = (oksu_road_level(&c, r, r.x, r.z), oksu_road_level(&c, r, r.u, r.v));
                    let y = |level: Option<f64>, x, z| level.unwrap_or_else(|| land.ground(x, z) + 9.);
                    let drawn = oksu_pier(&b, r, y(a, r.x, r.z), y(z, r.u, r.v), &land);
                    Value::List(vec![a.into(), z.into(), oksu_street_grade(&c, r, r.x, r.z).into(), drawn.into()])
                };
                let on = Value::List(cells().flat_map(|cell| roads.cell(cell)).map(row).collect());
                return Value::object([("on", on), ("draws", model(&b.finish(), &kit))]);
            }
            ttukseom_roads(&mut roads);
            let row = |id| {
                let r: &Road = &roads[id];
                let mut gaps = vec![];
                for s in [-1., 1.] {
                    ttukseom_barrier(r, s, 0.3, js::hypot(&[r.u - r.x, r.v - r.z]) - 0.2, |a, z| gaps.extend([a, z]));
                }
                let top = land.ground(r.x, r.z) + 11.;
                Value::List(vec![
                    columns(r)[..17].to_vec().into(),
                    ttukseom_road_level(&c, r, r.x, r.z).into(),
                    ttukseom_road_level(&c, r, r.u, r.v).into(),
                    cheongdam_road(&c, r, r.x, r.z, top).into(),
                    gaps.into(),
                    ttukseom_ramp_pier(&b, r, &land, ((r.salt + r.chain) % 3. != 0.).then_some(top)).into(),
                ])
            };
            let cells = (27..=34).flat_map(|i| (14..=21).map(move |j| (i, j)));
            let rows = Value::List(cells.flat_map(|cell| roads.cell(cell)).map(row).collect());
            Value::object([("rows", rows), ("draws", model(&b.finish(), &kit))])
        });
    }
}
