//! `src/scene/street-trees.ts`.
use super::avenue_trees::{WOOD, stand, usual};
use super::geometry::{Batch, Random};
use super::props::trees_kr::Species;
use super::seoul_facades::tree;
use super::seoul_land::Land;
use super::subway_entrances::entrances_near;
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::{mat, Mat, Material, WEB_LOOK};
use std::sync::{Arc, LazyLock};

/// `Clearance::floor`: the highest train roof under a footprint at
/// (x, z, width, length, rotation), or -∞.
pub type Floor<'a> = dyn Fn(f64, f64, f64, f64, f64) -> f64 + 'a;

/// The verge beside one side of a road segment.
pub struct Verge<'a> {
    /// The point at (t, q, y).
    pub at: &'a dyn Fn(f64, f64, f64) -> Vector3,
    pub edge: f64,
    pub sign: f64,
    pub side: f64,
    pub from: f64,
    pub to: f64,
    pub width: f64,
    pub yaw: f64,
    pub lamp_at: f64,
    pub crossing_at: f64,
    pub blocked: &'a dyn Fn(f64, f64) -> bool,
    pub seed: &'a Random,
    /// Subway entrances on the walk.
    pub taken: Option<&'a dyn Fn(f64, f64, f64) -> bool>,
}

/// A road may run beside a cutting even when its pavement clears the track.
/// Check each crown against both the active line and the mapped sidings.
/// The same 1.26 factor as SeoulLand.root covers the rotated, bent foliage.
pub fn street_tree_base(land: &dyn Land, floor: &Floor, p: Vector3, width: f64) -> Option<f64> {
    let Vector3 { x, z, .. } = p;
    let (y, span) = (land.ground(x, z), 1.26 * width);
    if js::abs(y - p.y) > 2.1 || land.water(x, z) || land.on_track(x, z, span, span, 0.) {
        return None;
    }
    // Keep street trees over deep tunnels where soil is above the clearance.
    if floor(x, z, span, span, 0.) > y {
        return None;
    }
    Some(y)
}

// Station centres in seoul.json. Denser rows near these campuses are an
// estimate, not surveyed tree positions. Small lanes retain a clear footway.
const CAMPUSES: [[f64; 2]; 10] = [
    [5803., 1141.],
    [8156., 2880.],
    [7547., -3289.],
    [6966., -2563.],
    [7432., -6349.],
    [-520., 29489.],
    [-9640., -4025.],
    [-29050., 12987.],
    [-4817., 1040.],
    [-2232., 9409.],
];
fn campus(p: Vector3) -> bool {
    CAMPUSES.iter().any(|[x, z]| (p.x - x) * (p.x - x) + (p.z - z) * (p.z - z) < 510. * 510.)
}

/// Gangbuk-gu cast iron tree pits with four panels and radial drainage slots.
/// https://ecotrail.co.kr/57/?bmode=view&idx=112339077
fn ironwork() -> Geometry {
    let (mut pos, mut rgb, mut idx): (Vec<f64>, Vec<f64>, Vec<usize>) = Default::default();
    let mut quad = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], tone: u32| {
        let (tint, k) = (color(tone), pos.len() / 3);
        for v in [a, b, c, d] {
            pos.extend(v);
            rgb.extend([tint.r, tint.g, tint.b]);
        }
        idx.extend([k, k + 2, k + 1, k, k + 3, k + 2]);
    };
    let circle = |a: f64, r: f64, y: f64| [js::cos(a) * r, y, js::sin(a) * r];
    let edge = |a: f64| circle(a, 0.47 / js::max(js::abs(js::cos(a)), js::abs(js::sin(a))), 0.023);
    quad([-0.5, 0., -0.5], [0.5, 0., -0.5], [0.5, 0., 0.5], [-0.5, 0., 0.5], 0x2b241d);
    // Bevel the frame down to the pavement inside the original pit footprint.
    for s in [-1., 1.] {
        let (o, i) = (0.5 * s, 0.47 * s);
        quad([-0.5 * s, 0., -0.5 * s], [o, 0., -0.5 * s], [i, 0.023, -0.47 * s], [-0.47 * s, 0.023, -0.47 * s], 0x70716b);
        quad([o, 0., -0.5 * s], [o, 0., o], [i, 0.023, i], [i, 0.023, -0.47 * s], 0x70716b);
    }
    for i in 0..16 {
        // Leave a narrow joint between castings and dish the collar into the soil.
        let a = i as f64 * PI / 8.;
        let b = (i + 1) as f64 * PI / 8. - if i % 4 == 3 { 0.035 } else { 0. };
        quad(edge(a), edge(b), circle(b, 0.4, 0.023), circle(a, 0.4, 0.023), if i % 8 < 4 { 0x555655 } else { 0x515250 });
        quad(circle(a, 0.39, 0.023), circle(b - 0.065, 0.39, 0.023), circle(b - 0.065, 0.242, 0.023), circle(a, 0.242, 0.023), 0x464846);
        quad(circle(a, 0.235, 0.023), circle(b, 0.235, 0.023), circle(b, 0.18, 0.), circle(a, 0.18, 0.), 0x696a63);
    }
    Geometry::from_lists(&idx, &pos, None, None, Some(&rgb)).compute_vertex_normals()
}

/// Reuse the two upright broadleaf trees in riverside-trees.png. The bottom
/// of the cards is cropped above the printed roots. Three curved planes
/// join the solid trunk and fork, leaving the footway visible underneath.
fn leaves(taper: [f64; 3]) -> Geometry {
    let (mut xyz, mut uv, mut colors, mut normals): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = Default::default();
    let mut idx = vec![];
    for i in 0..3 {
        let a = PI * i as f64 / 3.;
        let (c, s) = (js::cos(a), js::sin(a));
        for (v, taper) in [0., 0.48, 1.].into_iter().zip(taper) {
            for u in [-1., 0., 1.] {
                let x = u * if i == 1 { 0.45 } else { 0.5 } * taper;
                let z = x * x * if i == 2 { -0.53 } else { 0.46 };
                xyz.extend([c * x - s * z, v + if v == 0. && u != 0. { 0.074 } else { 0. }, s * x + c * z]);
                normals.extend([c * x, 0.9, s * x]);
                uv.extend([
                    if i == 1 { 0.763 + u * 0.207 } else { 0.263 + u * 0.229 },
                    if i == 1 { 0.578 + v * 0.28 } else { 0.572 + v * 0.428 },
                ]);
                let light = 0.53 + 0.66 * v;
                colors.extend([light, light, light * 0.96]);
                if u != -1. && v != 0. {
                    let k = xyz.len() / 3 - 1;
                    idx.extend([k - 4, k - 3, k, k - 4, k, k - 1]);
                }
            }
        }
    }
    Geometry::from_lists(&idx, &xyz, Some(&normals), Some(&uv), Some(&colors))
}
static GRATE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(ironwork().bound()));
static CROWN: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(leaves([0.81, 1., 1.]).bound()));
static SPIRE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(leaves([1., 0.68, 0.13]).bound()));
const STREET_GRATE: Mat = mat("Street grate");
const FOLIAGE: Mat = mat("Seoul foliage");
const BARK: Mat = mat("Seoul bark");
const UP: Vector3 = v3(0., 1., 0.);

/// Trees along the wide streets near a station. Metres, all sizes are read by
/// eye against people, buses and lamp posts in the photographs.
#[derive(Debug, PartialEq)]
pub struct Kind {
    /// Least, and what chance adds.
    height: [f64; 2],
    width: [f64; 2],
    /// Height of the lowest leaves over the pavement.
    foot: f64,
    /// The crown tapers to a point.
    spire: bool,
    leaf: [u32; 2],
    bark: u32,
    trunk: f64,
    /// Depth of the crown over its width.
    depth: f64,
    /// The solid model, if the photographs show which tree it is.
    species: Option<Species>,
}
const BROAD: Kind = Kind {
    height: [7.6, 2.8],
    width: [4.3, 0.9],
    foot: 3.4,
    spire: false,
    leaf: [0x8a9e76, 0xabc19a],
    bark: 0x584c3d,
    trunk: 1.,
    depth: 0.91,
    species: None,
};
static PLAIN: Kind = Kind { depth: 0.76, ..BROAD };
static CAMPUS: Kind = Kind { height: [8.6, 2.6], width: [4.8, 0.9], leaf: [0x99ac80, 0xa8b56d], ..BROAD };
static METASEQUOIA: Kind =
    Kind { height: [12.5, 3.5], width: [4.2, 0.8], foot: 2.7, spire: true, leaf: [0x6f8a5c, 0x7f9a68], bark: 0x6b4c3a, trunk: 1.35, species: Some(Species::Redwood), ..BROAD };
static GINKGO: Kind = Kind { height: [8.8, 3.], width: [3.9, 0.8], foot: 3.2, leaf: [0xa3b566, 0xb9c274], bark: 0x6a6156, trunk: 1.1, species: Some(Species::Ginkgo), ..BROAD };
static PLANE: Kind = Kind { height: [10.6, 3.], width: [5.4, 0.8], foot: 4.1, leaf: [0x8fa36c, 0xa2b37e], bark: 0x9a9484, trunk: 1.6, species: Some(Species::Plane), ..BROAD };
static PINE: Kind = Kind { height: [7., 2.4], width: [4., 1.], foot: 4.3, leaf: [0x4f694f, 0x5c765e], bark: 0x6e4d3b, trunk: 0.95, species: Some(Species::Pine), ..BROAD };
static ZELKOVA: Kind = Kind { height: [9.4, 2.4], width: [5.8, 0.7], foot: 3.6, leaf: [0x86a068, 0x9cb27a], bark: 0x5f5245, trunk: 1.35, species: Some(Species::Zelkova), ..BROAD };
/// Only stations whose photographs show the row. See docs/seoul-subway-entrances.md.
/// Lines 3 and 4 by #19915, #41561, #708, #3088, #30006, #1384, #22519, #30019 and #26209.
fn planted(station: &str) -> Option<&'static Kind> {
    Some(match station {
        "주엽" | "경마공원" | "둔촌오륜" | "새말" | "노원" => &METASEQUOIA,
        "구파발" | "잠원" | "쌍문" | "미아사거리" | "샛강" | "가오리" | "삼양사거리" | "불광" | "홍제" | "가락시장" | "경찰병원" | "상계" => &GINKGO,
        "신사" | "혜화" | "남태령" | "정부과천청사" | "수리산" | "등촌" | "신목동" | "종로3가" => &PLANE,
        "약수" | "수유" | "미아" => &PINE,
        "여의도" | "송산" | "평촌" | "초지" => &ZELKOVA,
        _ => return None,
    })
}
/// The kind of tree on a street: that of the nearest exit within 170 m.
pub fn street_tree(x: f64, z: f64) -> Option<&'static Kind> {
    let (mut near, mut kind) = (170. * 170., None);
    for e in entrances_near(x, z) {
        let d = (e.x - x) * (e.x - x) + (e.z - z) * (e.z - z);
        if d < near {
            near = d;
            kind = planted(e.station);
        }
    }
    kind
}
/// A pointed conifer with branches down to the ground, as in hedges. It keeps
/// its dull dark green all winter (#6692). `chance` turns and shades it.
pub fn conifer(b: &Batch, p: Vector3, [width, height]: [f64; 2], chance: [f64; 2]) {
    let mut matrix = Matrix4::new();
    matrix.make_rotation_y(chance[0] * PI);
    matrix.scale(v3(width, height + 0.2, width));
    matrix.set_position(p.x, p.y - 0.2, p.z);
    b.add(&SPIRE, FOLIAGE, &matrix, if chance[1] < 0.5 { 0x86958a } else { 0x76877c });
}
fn avenue(b: &Batch, p: Vector3, o: &Verge, d: f64, width: f64, height: f64, kind: &Kind) {
    let Verge { at, edge, yaw, seed, .. } = *o;
    let up = |p: Vector3, y: f64| *p.clone().add_scaled_vector(UP, y);
    if !b.kit.has(STREET_GRATE) {
        b.kit.set("Street grate", Material { vertex_colors: true, roughness: 0.78, ..Material::standard() });
    }
    let mut along = *at(d + 0.5, edge, 0.).sub(at(d - 0.5, edge, 0.));
    let mut across = v3(along.z, 0., -along.x);
    // makeBasis scales `along` in place, and the side branches reuse it.
    let mut matrix = *Matrix4::new().make_basis(*across.multiply_scalar(0.93), UP, *along.multiply_scalar(1.13));
    matrix.set_position(p.x, p.y, p.z);
    b.add(&GRATE, STREET_GRATE, &matrix, 0xffffff);
    let n = js::floor(js::abs(p.x * 5.1 + p.z * 8.7)) as usize;
    if n % 5 == 0 {
        // 보호판 둘레의 틈에서 잡초가 난다. 다섯 그루에 하나쯤이다.
        let foot = *p.clone().add_scaled_vector(along, if n % 2 == 0 { 0.55 } else { -0.52 });
        super::flora::weed(b, if n % 3 == 0 { "dandelion" } else { "weed" }, up(foot, 0.012), 0.75, n as f64, n / 5);
    }
    if b.kit.has(WOOD) {
        // As many numbers as the cards below take, so the rest of the street stays.
        let chance: [f64; 6] = std::array::from_fn(|_| seed.next());
        let species = kind.species.unwrap_or_else(|| usual(p, *kind == CAMPUS));
        if kind.spire {
            super::props::street_sites::at_tree(b, p, o, (0.085 + width * 0.013) * kind.trunk);
        }
        stand(b, species, p, [width, height, js::max(kind.depth, 0.85)], [chance[4], chance[5]]);
        return;
    }
    let radius = (0.085 + width * 0.013) * kind.trunk;
    super::props::street_sites::at_tree(b, p, o, radius);
    let rise = kind.foot - 3.4;
    let base = up(p, -0.12);
    let fork = up(p, 2.48 + rise + seed.next() * 0.41);
    let key = if b.kit.has(BARK) { BARK } else { Mat::BASE };
    b.rod(key, base, fork, radius, kind.bark, 0.);
    b.rod(key, fork, up(p, 4.62 + rise), radius * 0.8, kind.bark, 0.);
    for sign in [-1., 1.] {
        let end = up(*p.clone().add_scaled_vector(along, sign * width * 0.146), 4.21 + rise + seed.next() * 0.45);
        b.rod(key, fork, end, radius * 0.49, kind.bark, 0.);
    }
    let y = kind.foot + seed.next() * 0.26;
    matrix.make_rotation_y(yaw + seed.next() * PI);
    matrix.scale(v3(width, height - y, width * kind.depth));
    matrix.set_position(p.x, p.y + y, p.z);
    let tone = kind.leaf[usize::from(seed.next() >= 0.5)];
    b.add(if kind.spire { &SPIRE } else { &CROWN }, FOLIAGE, &matrix, tone);
}

pub fn street_trees(b: &Batch, land: &dyn Land, floor: &Floor, o: &Verge) {
    if !b.kit.has(FOLIAGE) {
        return;
    }
    let Verge { at, edge, side, sign, from, to, seed, .. } = *o;
    let school = campus(at((from + to) / 2., edge, 0.));
    let urban = side > 2. && o.width >= 10.;
    let spacing = if urban {
        if school {
            7.9
        } else {
            9.1
        }
    } else {
        11.2
    };
    let count = js::floor((to - from) / spacing);
    let mut i = -1.;
    while i + 1. < count {
        i += 1.;
        let d = from + (i + 0.5) * (to - from) / count + (seed.next() - 0.5) * 0.94;
        if js::abs(d - o.lamp_at) < 2.34 || js::abs(d - o.crossing_at) < 4.1 || (o.blocked)(d, 2.6) {
            continue;
        }
        // At 0.85 m from the kerb the 0.93 m pit leaves the tactile strip
        // (1.475–1.745 m) and the pedestrian side of the walk unobstructed.
        let p = at(d, edge + sign * if urban { 0.85 } else { side + 0.85 }, if urban { 0.146 } else { 0. });
        if b.on_street(p.x, p.z, if urban { 0.73 } else { 2.1 }) {
            continue;
        }
        if o.taken.is_some_and(|taken| taken(p.x, p.z, if urban { 0.9 } else { 1.3 })) {
            continue;
        }
        if !WEB_LOOK && super::cityscape::beside_building(p.x, p.z, if urban { 0.9 } else { 1.6 }) {
            continue;
        }
        let kind = if urban { street_tree(p.x, p.z) } else { None }.unwrap_or(if school { &CAMPUS } else { &PLAIN });
        let height = if urban { kind.height[0] + seed.next() * kind.height[1] } else { 4.7 + seed.next() * 4.1 };
        let width = if urban { kind.width[0] + seed.next() * kind.width[1] } else { height };
        let Some(y) = street_tree_base(land, floor, p, width) else { continue };
        if urban {
            // The pit is in the paving, which carries its own fill down to the soil.
            if y > p.y - 0.01 {
                continue;
            }
            avenue(b, p, o, d, width, height, kind);
        } else {
            tree(b, p.x, y, p.z, height, seed, height, false);
            if seed.next() > 0.53 {
                let other = at(d + 1.76, edge + sign * (side + 0.64), 0.);
                if b.on_street(other.x, other.z, 1.43) || o.taken.is_some_and(|taken| taken(other.x, other.z, 1.3)) {
                    continue;
                }
                if let Some(base) = street_tree_base(land, floor, other, 3.6) {
                    tree(b, other.x, base, other.z, 1.32 + seed.next() * 0.74, seed, 3.6, true);
                }
            }
        }
    }
}
