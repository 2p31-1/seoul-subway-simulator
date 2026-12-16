//! Achasan-ro at the four-track throat. Use the exported junction rather
//! than a circle around the nearest pair: the branch turns away here.
use super::{Atlas, CAST, GRAIN, Mesh, Route, SLAB, WINDOW, hash, shade, tile};
use glam::{Vec2, Vec3, Vec3Swizzles};

// Esri World Imagery, bbox 127.05130317,37.54392594,127.05639367,37.54662889
// (scripts/seoul/buildings.py projection). Roof extents in the gap between
// OSM (6597,2234) and (6670,2269), not cadastral outlines. The six-storey
// blue gable is historical: back-project IMG_6826's near wall (x=285..391,
// y~450) and ridge end (x~347,y~240) along the lane from (6595,2192).
// https://mblogthumb-phinf.pstatic.net/20140111_269/overroad89_1389428741508v1ywI_JPEG/IMG_6826.JPG?type=w800
pub(super) const WORKSHOPS: [[f32; 8]; 4] = [
    [6599., 2211., 35., 15., 354., 21., 3., 6.],
    [6629., 2240., 30., 16., 354., 10., 3., 2.],
    [6629., 2220., 18., 14., 354., 8., 3., 2.],
    [6652., 2254., 16., 14., 354., 10., 3., 2.],
];

pub(super) fn contains(x: f32, z: f32) -> bool {
    (6480.0..=6820.).contains(&x) && (z - 2263. - (x - 6600.) * 0.37).abs() < 65.
}

// seoul-facades.ts: seoulBuildingHeight, including geometry.ts's first LCG draw.
pub(super) fn height(&[x, z, w, l, _, h, kind, _]: &[f32; 8]) -> f32 {
    if h > 0. {
        return h;
    }
    let seed = x as u32 * 7819 ^ z as u32 * 46187;
    let r = seed.wrapping_mul(1664525).wrapping_add(1013904223) as f32 / 4294967296.;
    if kind == 3. {
        8. + r * 4.
    } else {
        (4. + r * (w * l).sqrt() * 0.54).min(38.)
    }
    .round()
}

pub(super) struct Clearance(Vec<(Vec2, f32, f32)>);

impl Clearance {
    pub(super) fn new(route: &Route, lo: Vec3, hi: Vec3) -> Option<Self> {
        let junction = route.seongsu.as_ref()?;
        if hi.x < 6480. - 1210.
            || lo.x > 6820. + 1210.
            || hi.z < 2150. - 1210.
            || lo.z > 2420. + 1210.
        {
            return None;
        }
        let mut points = Vec::new();
        for j in [Some(junction), route.east_yard.as_ref()]
            .into_iter()
            .flatten()
        {
            for &[x, y, z, _] in j.rows.iter().flatten() {
                points.push((Vec2::new(x, z), y + 6.69, 3.85));
            }
        }
        // clearance.ts samples every 3 m. Native exports the outer gap;
        // the player on K2 uses the two inner roads (scripts/routes.mjs).
        let first = ((junction.start - 800.) / 3.).floor() as i32;
        for i in first..first + 535 {
            let d = i as f32 * 3.;
            if d < -180. || d >= route.length + 180. {
                continue;
            }
            let f = route.sample(d);
            let gap = if route.code == "K2" {
                f.gap.min(3.86)
            } else {
                f.gap
            };
            let station = route
                .stops
                .iter()
                .find(|s| (s.d - d).abs() < s.length * 0.5 + 3.);
            let right = f.f.cross(Vec3::Y).normalize().xz() * f.side;
            let mut add = |offset| {
                points.push((
                    f.p.xz() + right * offset,
                    f.p.y + 6.69,
                    if station.is_some() { 3.85 } else { 3.27 },
                ))
            };
            add(0.);
            add(gap);
            if let Some(s) = station {
                add(gap * 0.5);
                if s.side < 0. {
                    add(-3.6);
                    add(gap + 3.6);
                }
            }
        }
        Some(Self(points))
    }

    pub(super) fn clear(
        &self,
        atlas: &Atlas,
        &[x, z, w, l, yaw, ..]: &[f32; 8],
        datum: f32,
    ) -> bool {
        let centre = Vec2::new(x, z);
        let axis = Vec2::from_angle(yaw * 0.001);
        let local =
            |p: Vec2| Vec2::new((p - centre).dot(axis), (p - centre).dot(axis.perp())).abs();
        let half = Vec2::new(w, l) * 0.5;
        // cityscape.ts tests the original rectangle and roof overhang
        // BEFORE trimming against streets. Never trim through the railway.
        if self.0.iter().any(|&(p, roof, r)| {
            roof > datum
                && local(p)
                    .cmple(half + Vec2::new(0.1, 0.115) + Vec2::splat(r))
                    .all()
        }) {
            return false;
        }
        let r = (w + l) * 0.5 + 14.;
        let (i, j) = tile(x - r, z - r);
        let (u, v) = tile(x + r, z + r);
        for a in i..=u {
            for b in j..=v {
                for row in atlas.yards.get(&(a, b)).into_iter().flatten() {
                    let [x, z, u, v] = row.0;
                    if local(Vec2::new(x + u, z + v) * 0.5)
                        .cmplt(half + Vec2::splat(1.7))
                        .all()
                    {
                        return false;
                    }
                }
            }
        }
        true
    }
}

fn clip(p: &[Vec2], n: Vec2, h: f32) -> Vec<Vec2> {
    let mut result = Vec::new();
    let Some(mut prev) = p.last().copied() else {
        return result;
    };
    for &point in p {
        let a = prev.dot(n) - h;
        let b = point.dot(n) - h;
        if a * b < 0. {
            result.push(prev.lerp(point, a / (a - b)));
        }
        if b >= 0. {
            result.push(point);
        }
        prev = point;
    }
    result
}

fn area(p: &[Vec2]) -> f32 {
    p.iter()
        .zip(p.iter().cycle().skip(1))
        .map(|(a, b)| a.perp_dot(*b))
        .sum::<f32>()
        .abs()
        * 0.5
}

// building-clearance.ts, non-campus branch. These atlas rectangles and
// their half-plane intersections are convex, so a cut cannot split a wing.
fn fit_streets(atlas: &Atlas, &[x, z, w, l, yaw, h, kind, _]: &[f32; 8]) -> Vec<Vec2> {
    let axis = Vec2::from_angle(yaw * 0.001);
    let a = axis * w * 0.5;
    let b = axis.perp() * l * 0.5;
    let mut p = vec![-a - b, a - b, a + b, -a + b];
    let radius = w.hypot(l) * 0.5 + 1.;
    let reach = radius + 44.;
    let (i, j) = tile(x - reach, z - reach);
    let (u, v) = tile(x + reach, z + reach);
    for m in i..=u {
        for n in j..=v {
            for row in atlas.roads.get(&(m, n)).into_iter().flatten() {
                let mut street = row.0;
                super::k2_seongsu_streets::survey(&mut street);
                let [a, b, c, d, width, bridge, fwd, back, ..] = street;
                if bridge != 0. || fwd == 0. && back == 0. {
                    continue;
                }
                let edge = width * 0.5 + if kind == 1. && h > 18. { 1.6 } else { 0.65 };
                let delta = Vec2::new(c - a, d - b);
                let len = delta.length();
                if len < 0.1 {
                    continue;
                }
                let dir = delta / len;
                let start = Vec2::new(a - x, b - z);
                let from = start.dot(dir);
                let to = from + len;
                let lateral = start.perp_dot(dir);
                if from >= radius || to <= -radius || lateral.abs() >= radius + edge {
                    continue;
                }
                let normal = dir.perp() * lateral.signum();
                let cut = edge - lateral.abs();
                let span = clip(&clip(&p, dir, from), -dir, -to);
                if area(&clip(&clip(&span, -normal, -cut), normal, cut - 2. * edge)) < 0.01 {
                    continue;
                }
                let mut best = clip(&p, normal, cut);
                if (from > 0. || to < 0.)
                    && (dir.dot(axis).abs() < 0.96 || area(&best) < area(&p) * 0.35)
                {
                    let end = if from > 0. {
                        clip(&p, -dir, -from + 0.1)
                    } else {
                        clip(&p, dir, to + 0.1)
                    };
                    if area(&end) > area(&best) {
                        best = end;
                    }
                }
                if area(&best) >= (w * l * 0.23).max(12.) {
                    p = best;
                }
            }
        }
    }
    p
}

pub(super) fn fit(atlas: &Atlas, row: &[f32; 8]) -> Vec<Vec2> {
    let mut p = fit_streets(atlas, row);
    let [x, z, w, l, yaw, ..] = *row;
    let axis = Vec2::from_angle(yaw * 0.001);
    // Three pairs of exported enclosing rectangles overlap even after
    // fitBuilding. Keep both heights, splitting the overlap parallel to
    // a mapped facade. Do not move either centre.
    for (left, right) in [
        ((6554, 2285), (6572, 2290)),
        ((6572, 2290), (6599, 2301)),
        ((6797, 2293), (6818, 2303)),
    ] {
        let key = (x as i32, z as i32);
        if key != left && key != right {
            continue;
        }
        let peer = if key == left { right } else { left };
        let (u, v) = (peer.0 as f32, peer.1 as f32);
        let Some(other) = atlas
            .buildings
            .get(&tile(u, v))
            .into_iter()
            .flatten()
            .find(|r| r.0[..2] == [u, v])
        else {
            continue;
        };
        let [_, _, width, length, angle, ..] = other.0;
        let other_axis = Vec2::from_angle(angle * 0.001);
        let along = if key == left { axis } else { other_axis };
        let delta = Vec2::new(x - u, z - v);
        let normal = if along.dot(delta).abs() > along.perp_dot(delta).abs() {
            along
        } else {
            along.perp()
        };
        let inward = normal * normal.dot(delta).signum();
        let extent = |dir: Vec2, w: f32, l: f32| {
            (dir.dot(inward).abs() * w + dir.perp_dot(inward).abs() * l) * 0.5
        };
        let far = extent(other_axis, width, length) - delta.dot(inward);
        let near = -extent(axis, w, l);
        if far > near {
            p = clip(&p, inward, (near + far) * 0.5 + 0.15);
        }
    }
    p
}

// The web renderer adds a stair core and condensers to rectangular roofs.
// Here streets can cut through the original centre. Keep the whole group
// inside the circle inscribed about the fitted convex ring's vertex mean.
fn roof_plant(m: &mut Mesh, ring: &[Vec2], roof: impl Fn(Vec2) -> Vec3, seed: usize) {
    let centre = ring.iter().sum::<Vec2>() / ring.len() as f32;
    let mut radius = f32::INFINITY;
    let mut longest = Vec2::ZERO;
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let edge = b - a;
        if let Some(dir) = edge.try_normalize() {
            radius = radius.min(dir.perp_dot(centre - a));
            if edge.length_squared() > longest.length_squared() {
                longest = edge;
            }
        }
    }
    if radius < 3.2 {
        return;
    }
    let axis = Vec3::new(longest.x, 0., longest.y).normalize();
    let side = axis.cross(Vec3::Y);
    let bank = radius > 5.4;
    let core = if bank { -1.9 } else { 0. };
    let mut block = |u, y, v, w, h, d, color| {
        let p = roof(centre) + axis * u + Vec3::Y * y + side * v;
        m.cuboid(p, axis, Vec3::Y, side, Vec3::new(w, h, d), color);
    };
    block(core, 1.2, 0., 3.6, 2.4, 4., CAST | 0xc7c4ba);
    block(core, 2.45, 0., 3.96, 0.16, 4.36, 0xd5d2cb);
    block(core, 1.02, 2.04, 1.1, 2.04, 0.1, 0x515c61);
    if bank {
        let count = 2 + seed % 2;
        block(2.6, 0.13, 0., 2.4, 0.26, count as f32 * 1.9, 0x535d5e);
        for i in 0..count {
            let v = (i as f32 - (count - 1) as f32 * 0.5) * 1.9;
            block(2.6, 0.85, v, 2., 1.2, 1.6, 0xbfc2bb);
            block(2.6, 1.48, v, 1.25, 0.08, 1.14, 0x414e52);
        }
    }
}

pub(super) fn draw(
    m: &mut Mesh,
    &[x, z, _, _, _, _, kind, levels]: &[f32; 8],
    ring: &[Vec2],
    ground: f32,
    h: f32,
) {
    let roof = |p: Vec2| Vec3::new(x + p.x, ground + h, z + p.y);
    let seed = hash(x as i32, z as i32) as usize;
    let factory = kind == 3.;
    let gable = factory && levels == 6. && ring.len() == 4;
    let office = kind == 2. || h >= 27.;
    let paint = if gable {
        0x68bacc
    } else if office {
        [0x73777d, 0x7e8187, 0x858781][seed % 3]
    } else {
        [0x507c70, 0x767e7a, 0x648d83][seed % 3]
    };
    let floors = if levels > 0. {
        levels
    } else {
        (h / 3.5).round().max(1.)
    };
    let rise = Vec3::Y * (h / floors);
    if gable {
        let [a, b, c, d] = std::array::from_fn(|i| roof(ring[i]));
        let left = (a + d) * 0.5 + Vec3::Y * 1.35;
        let right = (b + c) * 0.5 + Vec3::Y * 1.35;
        m.quad(a, left, right, b, paint | GRAIN);
        m.quad(left, d, c, right, paint | GRAIN);
        m.beam(left, right, 0.22, 0.12, 0x90cad5);
        m.quad(a, d, left, left, CAST | 0xd5d2c8);
        m.quad(c, b, right, right, CAST | 0xd5d2c8);
        let axis = (b - a).normalize();
        let core = right.lerp(left, 0.3) + (c - b) * 0.25;
        m.cuboid(
            core,
            axis,
            Vec3::Y,
            axis.cross(Vec3::Y),
            Vec3::new(5., 3.6, 5.),
            CAST | 0xd5d2c8,
        );
        m.cuboid(
            core + Vec3::Y * 1.83,
            axis,
            Vec3::Y,
            axis.cross(Vec3::Y),
            Vec3::new(5.22, 0.14, 5.22),
            0xd5d2c8,
        );
        for sign in [-1., 1.] {
            let p = core + axis * (sign * 2.53) + Vec3::Y * 0.8;
            let u = axis.cross(Vec3::Y) * 0.5;
            m.quad(
                p - u,
                p + u,
                p + u + Vec3::Y * 0.72,
                p - u + Vec3::Y * 0.72,
                WINDOW | 0x344751,
            );
        }
    } else {
        for i in 1..ring.len() - 1 {
            let a = roof(ring[i + 1]);
            m.quad(roof(ring[0]), a, roof(ring[i]), roof(ring[i]), paint | SLAB);
        }
        roof_plant(m, ring, roof, seed);
    }
    let tone = if factory {
        0xd5d2c8
    } else if office {
        [0x77888e, 0x90999a, 0x687b82][seed % 3]
    } else {
        [0xb79881, 0xa67e6f, 0xd5d2c8][seed % 3]
    };
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let (a, b) = (roof(a), roof(b));
        let down = Vec3::Y * (h + 2.);
        let foot = Vec3::Y * (h - 0.55);
        let low = CAST | shade(tone, 0.78);
        m.tinted_quad(
            [a, a - foot, b - foot, b],
            [CAST | tone, low, low, CAST | tone],
        );
        m.quad(a - foot, a - down, b - down, b - foot, CAST | 0x706d68);
        if a.distance(b) < 0.1 {
            continue;
        }
        m.beam(a, b, 0.25, 0.3, 0xd3cec3);
        let bays = (a.distance(b) / 4.).round() as i32;
        if bays == 0 {
            continue;
        }
        let axis = (b - a).normalize();
        let out = Vec3::Y.cross(axis);
        // IMG_6826: four small paired sashes beside a blind service strip
        // on the gable end. Leave the full wall behind the strip.
        let end = gable && a.distance(b) < 18.;
        let start = if end { a.lerp(b, 0.31) } else { a };
        let step = (b - start) / bays as f32;
        let panel = |m: &mut Mesh, p: Vec3, half: Vec3, drop: Vec3, color| {
            m.quad(p - half, p - half - drop, p + half - drop, p + half, color);
        };
        let centre = (a + b) * 0.5;
        let half = (b - a) * 0.5;
        if factory {
            for j in (if end { 0 } else { 1 })..bays {
                let p = start + step * j as f32;
                panel(m, p + out * 0.03, axis * 0.045, foot, 0x929490);
            }
        }
        let (width, depth, lintel) = if end {
            (0.28, 0.30, 0.28)
        } else if factory {
            (0.39, 0.30, 0.28)
        } else if office {
            (0.47, 0.64, 0.21)
        } else {
            (0.39, 0.51, 0.21)
        };
        let w = step * width;
        let drop = rise * depth;
        for floor in 0..floors as i32 {
            let top = centre - rise * floor as f32;
            let ground_floor = floor + 1 == floors as i32;
            let gap = if ground_floor && !factory {
                0.17
            } else {
                lintel
            };
            let y = top - rise * gap;
            let trim = if office { 0x394a50 } else { shade(tone, 0.72) };
            panel(
                m,
                top + out * 0.035,
                half,
                Vec3::Y * if factory { 0.075 } else { 0.19 },
                trim,
            );
            if office {
                panel(m, y + out * 0.025, half, drop, 0x293b42);
            }
            for j in 0..bays {
                let p = start + (y - centre) + step * (j as f32 + 0.5);
                let tint =
                    [0x445967, 0x617986, 0x374956, 0x829395][(hash(j, floor) as usize ^ seed) % 4];
                if !office {
                    panel(
                        m,
                        p + out * 0.025 + Vec3::Y * 0.10,
                        w + axis * 0.09,
                        drop + Vec3::Y * 0.22,
                        0x394042,
                    );
                }
                let glass = p + out * 0.05;
                let dark = WINDOW | shade(tint, 0.62);
                m.tinted_quad(
                    [glass - w, glass - w - drop, glass + w - drop, glass + w],
                    [WINDOW | tint, dark, dark, WINDOW | tint],
                );
                let frame = if factory { 0xb2b5ae } else { 0x354246 };
                panel(m, p + out * 0.08, axis * 0.04, drop, frame);
                if factory {
                    panel(m, p + out * 0.085 - drop * 0.37, w, Vec3::Y * 0.065, frame);
                    let sill = p - drop + out * 0.095;
                    panel(m, sill, w + axis * 0.10, Vec3::Y * 0.11, 0xb8b9b1);
                    m.quad(
                        sill - w,
                        sill + w,
                        sill + w - out * 0.095,
                        sill - w - out * 0.095,
                        0xd6d5cd,
                    );
                }
            }
        }
    }
}

#[test]
fn fitted_walls_clear_rendered_carriageways() {
    use super::{Land, road};
    let atlas = Atlas::load();
    for route in Route::catalog().into_iter().filter(|r| r.code == "K2") {
        let j = route.seongsu.as_ref().unwrap();
        let mut samples = Vec::new();
        j.clearance(&mut samples, 0., route.length);
        let land = Land {
            atlas: &atlas,
            samples,
            campus: None,
            konkuk: None,
        };
        let centre = Vec3::new(6625., 0., 2243.);
        let clearance = Clearance::new(&route, centre, centre).unwrap();
        let mut lanes = Vec::new();
        for row in atlas.roads.values().flatten() {
            let [x, z, _, _, _, bridge, fwd, back, ..] = row.0;
            if !(6380. ..6920.).contains(&x)
                || !(2050. ..2520.).contains(&z)
                || bridge != 0.
                || fwd + back == 0.
            {
                continue;
            }
            let mut mesh = Mesh::default();
            road(&mut mesh, &land, &row.0);
            if mesh.vertices.is_empty() {
                continue;
            }
            // The first quad includes the rendered segment-end overlap.
            let points: [Vec2; 4] = std::array::from_fn(|i| {
                Vec3::from_slice(bytemuck::cast_slice(std::slice::from_ref(
                    &mesh.vertices[i],
                )))
                .xz()
            });
            lanes.push(points);
        }
        let mut count = 0;
        let mut collisions = Vec::new();
        let mut blocks: Vec<(Vec2, Vec<Vec2>)> = Vec::new();
        for row in atlas
            .buildings
            .values()
            .flatten()
            .map(|r| &r.0)
            .chain(&WORKSHOPS)
        {
            let [x, z, ..] = *row;
            if !contains(x, z) || !clearance.clear(&atlas, row, land.ground(x, z)) {
                continue;
            }
            count += 1;
            let p = fit(&atlas, row);
            let centre = Vec2::new(x, z);
            assert!(area(&p) > 12.);
            // Include every rendered detail, not just the footprint. The
            // original parapet is the outer limit (half of a 25 cm beam).
            let mut mesh = Mesh::default();
            draw(&mut mesh, row, &p, land.ground(x, z), height(row));
            for v in &mesh.vertices {
                let point = Vec3::from_array(v.position);
                assert!(point.is_finite());
                for (&a, &b) in p.iter().zip(p.iter().cycle().skip(1)) {
                    let dir = (b - a).normalize_or_zero();
                    assert!(
                        dir.perp_dot(point.xz() - centre - a) >= -0.126,
                        "{row:?}: {point:?}"
                    );
                }
            }
            for (other, ring) in &blocks {
                let mut span = p.clone();
                for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                    let normal = (b - a).perp().normalize();
                    span = clip(&span, normal, normal.dot(*other - centre + a));
                }
                assert!(area(&span) < 0.01, "{centre:?} vs {other:?}");
            }
            for lane in &lanes {
                let mut span = p.clone();
                for i in 0..4 {
                    let a = lane[i];
                    let normal = (lane[(i + 1) % 4] - a).perp().normalize();
                    span = clip(&span, normal, normal.dot(a - Vec2::new(x, z)));
                    if span.is_empty() {
                        break;
                    }
                }
                if area(&span) > 0.01 {
                    collisions.push((x, z, lane[0], area(&span)));
                }
            }
            blocks.push((centre, p));
        }
        eprintln!("K2 {}: {count} buildings, {} lanes", route.dir, lanes.len());
        assert!(count >= 25 && lanes.len() >= 30);
        assert!(collisions.is_empty(), "{collisions:?}");
    }
}

#[test]
fn west_throat_matches_web_clearance_and_fitted_wall() {
    let atlas = Atlas::load();
    let mut runs = 0;
    for route in Route::catalog().into_iter().filter(|r| r.code == "K2") {
        runs += 1;
        let site = Vec3::new(6625., 0., 2243.);
        let envelope = Clearance::new(&route, site, site).unwrap();
        for row in WORKSHOPS {
            assert!(
                contains(row[0], row[1]) && envelope.clear(&atlas, &row, 0.),
                "{row:?}"
            );
        }
        // Web Clearance.floor in both directions: the short blocks fit,
        // the larger rectangle at 6568 overlaps the north branch.
        for (x, z, expected) in [
            (6597., 2234., true),
            (6670., 2269., true),
            (6648., 2309., true),
            (6568., 2219., false),
            (6745., 2292., false),
        ] {
            let row = &atlas.buildings[&tile(x, z)]
                .iter()
                .find(|r| r.0[..2] == [x, z])
                .unwrap()
                .0;
            assert_eq!(envelope.clear(&atlas, row, 0.), expected, "{row:?}");
        }
    }
    assert_eq!(runs, 2);
    let ring = fit_streets(&atlas, &[6599., 2301., 43., 40., 1972., 0., 2., 0.]);
    assert_eq!(ring.len(), 5);
    assert!(
        ring.iter()
            .any(|p| p.distance(Vec2::new(-24.66412, 6.92803)) < 0.002)
    );
}
