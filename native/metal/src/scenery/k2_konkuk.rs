//! Konkuk University, Line 2. Proportions estimated from the clockwise platform:
//! https://commons.wikimedia.org/wiki/File:212_KonUniv_Platform_Clockwise.JPG
//! Exterior: https://m.blog.naver.com/valiant_story/220279236067 (2015)
//! Cross-track and along the shed: https://riudonhee.tistory.com/1759 (2014)
use super::{
    Frame, LIT, Land, Mesh, REFLECT, Route, Stop, TILE, Vec3, axis, block, circle_column, offset,
    strip,
};
use crate::mesh::{GLASS, PLATFORM_GLASS};

const STEEL: u32 = 0xb6b6a9;
const RIM: u32 = REFLECT | 0xd2d3d2;
const STREET_DROP: f32 = 12.;
const ALONG: f32 = 260.;
const ACROSS: f32 = 128.;
// Neungdong-ro crosses the east end of the station cut, where the DEM
// starts climbing back up to deck level. Include a 32 m terrain-cell
// diagonal beyond the 60 m approaches, not just the road centrelines.
const JUNCTION: f32 = 106.;
const BLEND: f32 = 272.;

fn junction_distance(x: f32, z: f32) -> f32 {
    (x - 8192.).hypot(z - 2896.)
}

pub(super) fn neungdong(row: &[f32; 16]) -> bool {
    matches!(row[9] as i32, 2685 | 424) && junction_distance(row[0], row[1]) < JUNCTION
}

// The two one-way links flank a third, two-way link under the hall.
// Keep all six lanes and their mapped axes. The nominal 7 m pavements
// overlap in places; model 3 m lanes here to leave room for wall piers.
pub(super) fn achasan(row: &mut [f32; 16]) {
    if (7974. ..=8171.).contains(&row[0])
        && (2805. ..=2892.).contains(&row[1])
        && matches!(row[9] as i32, 7942 | 3694 | 5492)
        && row[4] == 7.
    {
        row[4] = 6.;
    }
}

// Seoul Institute, February 2020: https://data.si.re.kr/photo/06f00510dc30000
// shows protected, striped supports at the intersection. Locations below
// are model fits, not measured pier coordinates: bisect the seoul-streets
// axes normal to the track. At the ends, step past the diagonal connectors
// into the single island between 5090/4437 and 6791/1381 respectively.
pub(super) fn pier(m: &mut Mesh, land: &Land, f: Frame, p: Vec3) -> bool {
    if !(7960. ..8180.).contains(&p.x) || !(2790. ..2895.).contains(&p.z) {
        return false;
    }
    // Match the same 40 m grid from either running track. Do not add
    // a duplicate bent at an arbitrary streaming chunk boundary.
    let bents: [(f32, &[(f32, f32)]); 6] = [
        (7979., &[(7969.53, 2800.87)]),
        (8016., &[(8025.86, 2820.80), (8023.06, 2827.47)]),
        (8053., &[(8054.80, 2833.14), (8052.01, 2839.78)]),
        (8090., &[(8091.57, 2849.21), (8088.87, 2855.64)]),
        (8127., &[(8125.55, 2863.53), (8122.82, 2870.05)]),
        (8164., &[(8172.05, 2887.28)]),
    ];
    let Some((_, seats)) = bents.into_iter().find(|(grid, _)| (p.x - grid).abs() < 2.) else {
        return true;
    };
    let (x, z) = seats[0];
    let shift = (Vec3::new(x, p.y, z) - p).dot(f.f);
    let width = if seats.len() == 1 { 1.8 } else { 0.54 };
    let cap = if x > 8160. { 10. } else { 19.4 };
    block(
        m,
        f,
        [offset(f) * 0.5, -2.04, shift],
        [cap, 1.21, 3.],
        0x96948b,
    );
    for &(x, z) in seats {
        let ground = land.ground(x, z);
        let top = p.y - 2.34;
        let base = ground - 1.;
        m.cuboid(
            Vec3::new(x, (top + base) * 0.5, z),
            f.r,
            f.up,
            f.f,
            Vec3::new(width, top - base, 2.6),
            0xada89c,
        );
        for i in 0..4 {
            m.cuboid(
                Vec3::new(x, ground + 0.36 + i as f32 * 0.23, z),
                f.r,
                f.up,
                f.f,
                Vec3::new(width + 0.02, 0.23, 2.62),
                if i % 2 == 0 { 0x353431 } else { 0xe6b13c },
            );
        }
    }
    true
}

pub(super) fn foundation(site: Frame, base: super::Vec3, radius: f32) -> f32 {
    let local = base - axis(site);
    if (local.dot(site.f).abs() < ALONG + radius && local.dot(site.r).abs() < ACROSS + radius)
        || junction_distance(base.x, base.z) < BLEND + radius
    {
        (base.y - site.p.y + STREET_DROP + 1.).max(2.)
    } else {
        2.
    }
}

// The coarse DEM samples the elevated structure at rail height. Restore
// street clearance under the station and blend back to the mapped grade.
// Both roads and building bases share this surface with the terrain mesh.
pub(super) fn street(site: Frame, x: f32, z: f32, grade: f32) -> f32 {
    let delta = super::Vec3::new(x, site.p.y, z) - axis(site);
    let along = (delta.dot(site.f).abs() - 150.) / (ALONG - 150.);
    let across = (delta.dot(site.r).abs() - 44.) / (ACROSS - 44.);
    let junction = (junction_distance(x, z) - JUNCTION) / (BLEND - JUNCTION);
    let t = along.max(across).min(junction).clamp(0., 1.);
    grade - (grade - (site.p.y - STREET_DROP)).max(0.) * (1. - t * t * (3. - 2. * t))
}

// Seoul Metro station guide 212 (2026-08-31), https://www.data.go.kr/data/15004974/fileData.do
// 1F street, 2F ticket halls joined below the tracks, 3F side platforms.
// Dimensions are estimates; leave the viaduct open beyond the two wider ends.
pub(super) fn concourse(m: &mut Mesh, route: &Route, stop: &Stop) {
    for i in -15_i32..15 {
        let f = route.sample(stop.d + (i as f32 + 0.5) * 5.);
        let mid = offset(f) * 0.5;
        let half = if (-8..8).contains(&i) { 6.4 } else { 9.3 };
        block(m, f, [mid, -3.8, 0.], [2. * half, 4.8, 5.04], 0xc6c1b7);
        block(
            m,
            f,
            [mid, -6.4, 0.],
            [2. * half + 0.3, 0.5, 5.04],
            0x858681,
        );
        for side in [-1., 1.] {
            let x = mid + side * (half + 0.04);
            block(m, f, [x, -3.45, 0.], [0.09, 1.42, 5.], REFLECT | 0x526364);
            for z in [-2.5, 0.] {
                block(m, f, [x, -3.45, z], [0.14, 1.52, 0.09], STEEL);
            }
        }
    }
    // The access bridges meet the wider pads above the two carriageways.
    // Approximate their street stairs, not the underground transfer passage.
    for end in [-1., 1.] {
        let f = route.sample(stop.d + end * 62.);
        let mid = offset(f) * 0.5;
        for side in [-1., 1.] {
            let x = mid + side * 16.;
            block(m, f, [mid + side * 12.6, -5.96, 0.], [6.8, 0.56, 3.], STEEL);
            for z in [-1.42, 1.42] {
                block(
                    m,
                    f,
                    [mid + side * 12.6, -5.1, z],
                    [6.8, 1.25, 0.15],
                    0xbebcb2,
                );
            }
            block(m, f, [x, -6., 0.], [2.6, 0.64, 3.], STEEL);
            block(m, f, [x, -9.3, 0.], [1.1, 6.5, 1.1], 0xb7b2a7);
            for j in 0..36 {
                let z = end * (1.5 + (j as f32 + 0.5) * 0.31);
                let y = -5.68 - (j + 1) as f32 * (6.32 / 36.);
                block(m, f, [x, y - 0.24, z], [2.48, 0.48, 0.32], 0xbdbab4);
            }
            for u in [-1.21, 1.21] {
                m.beam(
                    f.at(x + u, -5.19, end * 1.5),
                    f.at(x + u, -11.51, end * 12.66),
                    0.14,
                    1.24,
                    0xafaead,
                );
            }
        }
    }
}

// The photographed railings were 1.65 m above the platform, not full-height
// doors: https://www.segye.com/newsView/20260619510619 (before replacement).
const HEIGHT: f32 = 1.65;
const WHITE: u32 = 0xe6e4dc;
const GASKET: u32 = 0x292729;
const BRASS: u32 = REFLECT | 0xd8b366;

pub(super) fn screens(m: &mut Mesh, a: Frame, b: Frame, x: f32, floor: f32) {
    // Fixed glass and sill stop at the drive pockets, not at the 5 m bays.
    m.beam(
        a.at(x, floor + 0.04, 0.),
        b.at(x, floor + 0.04, 0.),
        0.14,
        0.08,
        RIM,
    );
    strip(
        m,
        a,
        b,
        x,
        x,
        floor + 0.08,
        floor + 0.08,
        0.,
        HEIGHT - 0.18,
        PLATFORM_GLASS | 0x413e40,
    );
    m.beam(
        a.at(x, floor + HEIGHT - 0.12, 0.),
        b.at(x, floor + HEIGHT - 0.12, 0.),
        0.068,
        0.045,
        RIM,
    );
}

pub(super) fn leaves(m: &mut Mesh, f: Frame, floor: f32, opening: f32) {
    for sign in [-1., 1.] {
        let edge = sign * 0.8 * opening;
        let pane = |z, h| f.at(0., floor + h, edge + sign * z);
        m.quad(
            pane(0., 0.08),
            pane(0.8, 0.08),
            pane(0.8, 1.55),
            pane(0., 1.55),
            PLATFORM_GLASS | 0x413e40,
        );
        let mut part = |z, h, width, height, length, color| {
            block(
                m,
                f,
                [0., floor + h, edge + z],
                [width, height, length],
                color,
            );
        };
        // Paired sliding leaves, with a rubber meeting edge and brass shoes.
        part(sign * 0.4, 0.18, 0.11, 0.17, 0.79, BRASS);
        part(sign * 0.4, 1.53, 0.092, 0.055, 0.79, BRASS);
        part(sign * 0.036, 0.88, 0.082, 1.25, 0.042, BRASS);
        part(sign * 0.011, 0.88, 0.09, 1.25, 0.022, GASKET);
        part(sign * 0.04, 0.91, 0.11, 0.22, 0.055, GASKET);
    }
}

pub(super) fn door(m: &mut Mesh, f: Frame, x: f32, floor: f32, side: f32) {
    let mut part = |z, h, width, height, length, color| {
        block(m, f, [x, floor + h, z], [width, height, length], color);
    };
    for sign in [-1., 1.] {
        let z = sign * 1.24;
        part(z, 0.19, 0.29, 0.32, 0.9, WHITE);
        part(z, 0.055, 0.31, 0.07, 0.93, RIM);
        part(z, 1.58, 0.30, 0.14, 0.9, WHITE);
        part(z, 1.49, 0.19, 0.04, 0.86, GASKET);
        for u in [0.84, 1.64] {
            part(sign * u, 0.92, 0.18, 1.2, 0.094, WHITE);
        }
        for h in [0.64, 0.95, 1.26] {
            part(sign * 1.7, h, 0.135, 0.054, 0.14, RIM);
        }
    }
    for sign in [-1., 1.] {
        // The smoked pocket has a reflective back behind the clear leaf.
        let pane = |u, h| f.at(x - side * 0.055, floor + h, sign * u);
        m.quad(
            pane(0.88, 0.34),
            pane(1.6, 0.34),
            pane(1.6, 1.48),
            pane(0.88, 1.48),
            REFLECT | 0x342f33,
        );
        for h in [0.36, 1.46] {
            block(
                m,
                f,
                [x, floor + h, sign * 1.24],
                [0.16, 0.04, 0.74],
                GASKET,
            );
        }
        block(
            m,
            f,
            [x + side * 0.11, floor + 0.93, sign * 1.53],
            [0.09, 1.13, 0.21],
            WHITE,
        );
        block(
            m,
            f,
            [x + side * 0.16, floor + 1.35, sign * 1.53],
            [0.014, 0.095, 0.14],
            GASKET,
        );
    }
}

#[test]
fn railing_drives_stay_on_the_deck_and_below_the_open_sightline() {
    for route in Route::catalog().iter().filter(|r| r.code == "K2") {
        let stop = route.stops.iter().find(|s| s.code == "212").unwrap();
        let f = route.sample(stop.d);
        for side in [-1., 1.] {
            let track = if side == f.side { offset(f) } else { 0. };
            let edge = track + side * 1.61;
            let mut mesh = Mesh::default();
            let panel = edge + side * 0.16;
            screens(&mut mesh, f, route.sample(stop.d + 5.), panel, 1.13);
            door(&mut mesh, f, panel, 1.13, side);
            assert!(!mesh.glazing.is_empty());
            for v in &mesh.vertices {
                let xyz = bytemuck::cast_slice(std::slice::from_ref(v));
                let local = Vec3::from_slice(xyz) - f.at(edge, 1.13, 0.);
                assert!(local.dot(f.r) * side >= 0.);
                assert!((-0.001..=1.651).contains(&local.dot(f.up)));
            }
        }
    }
}

pub(super) fn end(m: &mut Mesh, f: Frame, panel: f32, back: f32, deck: f32, floor: f32) {
    block(
        m,
        f,
        [panel, floor + HEIGHT * 0.5, 0.],
        [0.2, HEIGHT, 0.24],
        WHITE,
    );
    let outside = 2. * back - panel;
    let side = (outside - panel).signum();
    block(
        m,
        f,
        [back - side * 0.08, (floor - 1.45) * 0.5, 0.],
        [deck, floor + 1.45, 0.19],
        STEEL,
    );
    for j in 1..=5 {
        let x = panel + (outside - panel) * j as f32 / 5.;
        block(m, f, [x, floor + 0.68, 0.], [0.076, 1.41, 0.082], STEEL);
    }
    for h in [0.19, 0.72, 1.36] {
        block(
            m,
            f,
            [back, floor + h, 0.],
            [deck - 0.16, 0.073, 0.068],
            STEEL,
        );
    }
}

pub(super) fn pitch(roof: f32, gap: f32, inset: f32) -> f32 {
    roof + 0.50 * (3.37 - inset) / (gap * 0.5 + 1.61 + 3.37)
}

#[test]
fn hall_stays_below_the_tracks_and_street_blends_back_in_both_directions() {
    let mut directions = 0;
    for route in Route::catalog().iter().filter(|r| r.code == "K2") {
        let stop = route.stops.iter().find(|s| s.code == "212").unwrap();
        let site = route.sample(stop.d);
        let centre = axis(site);
        let mut mesh = Mesh::default();
        concourse(&mut mesh, route, stop);
        assert!(!mesh.vertices.is_empty());
        for vertex in &mesh.vertices {
            let xyz = bytemuck::cast_slice::<_, f32>(std::slice::from_ref(vertex));
            assert!(xyz[1] <= site.p.y - 1.39);
        }
        for side in [-1., 1.] {
            let p = centre + site.f * (side * 105.);
            assert!((street(site, p.x, p.z, 25.) - (site.p.y - STREET_DROP)).abs() < 0.001);
            for delta in [site.f * (ALONG + BLEND), site.r * (ACROSS + BLEND)] {
                let p = centre + delta * side;
                assert_eq!(street(site, p.x, p.z, 25.), 25.);
                assert_eq!(foundation(site, p, 0.), 2.);
            }
        }
        directions += 1;
    }
    assert_eq!(directions, 2);
}

pub(super) fn bay(
    m: &mut Mesh,
    a: Frame,
    b: Frame,
    edge: f32,
    s: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    post: bool,
) {
    let column = edge + s * 3.37;
    let wall = edge + s * deck;
    let eave = roof - 0.62;
    let sill = floor + 1.37;
    let head = eave - 1.18;

    // Tiled parapet inside, green belt course and projecting blue fascia outside.
    let inner = wall - s * 0.035;
    strip(
        m,
        a,
        b,
        inner,
        inner,
        floor,
        floor,
        0.,
        sill - floor,
        TILE | 0xe2cfac,
    );
    let outer = wall + s * 0.035;
    strip(
        m,
        a,
        b,
        outer,
        outer,
        floor + 0.73,
        floor + 0.73,
        0.,
        0.64,
        0x438460,
    );
    strip(m, a, b, wall, wall, eave, eave, 0.45 * s, -0.10, 0x365478);
    let lip = wall + 0.45 * s;
    strip(
        m,
        a,
        b,
        lip,
        lip,
        eave - 0.42,
        eave - 0.42,
        0.,
        0.32,
        0x365478,
    );
    strip(
        m,
        a,
        b,
        wall,
        wall,
        sill,
        sill,
        0.,
        head - sill,
        GLASS | 0xc6d2d1,
    );
    strip(m, a, b, wall, wall, head, head, 0., eave - head, 0x484847);
    for (y, width, height, color) in [
        (floor + 0.055, 0.17, 0.11, GASKET),
        (sill, 0.31, 0.085, REFLECT | 0x505763),
        (sill + 0.19, 0.12, 0.06, RIM),
        (head, 0.17, 0.11, 0x706b63),
    ] {
        m.beam(a.at(wall, y, 0.), b.at(wall, y, 0.), width, height, color);
    }
    if !post {
        seats(m, a, wall, s, floor);
    }
    for i in 0..4 {
        block(
            m,
            a,
            [wall, (sill + eave) * 0.5, i as f32 * 1.25],
            [0.14, eave - sill, 0.085],
            0x77746e,
        );
    }
    for i in 0..6 {
        let y = head + i as f32 * 0.13;
        m.beam(a.at(wall, y, 0.), b.at(wall, y, 0.), 0.09, 0.045, 0x88867e);
    }

    // Shallow corrugated planes meet at a narrow light seam. No gable
    // wall or enclosed storey above either track.
    let mid = offset(a) * 0.5;
    let plane = |f: Frame, t: f32| {
        let mid = offset(f) * 0.5;
        f.at(column + (mid - column) * t, roof + 0.5 * t, 0.)
    };
    for i in 0..12 {
        let t = i as f32 / 12.;
        let u = (i + 1) as f32 / 12.;
        let sheet = if i == 11 { GLASS | 0xd7dede } else { 0x41413e };
        m.quad(plane(a, t), plane(b, t), plane(b, u), plane(a, u), sheet);
        if i > 0 {
            let drop = if i % 3 == 0 { 0.06 } else { 0.012 };
            let color = if i % 3 == 0 { STEEL } else { 0x56595b };
            m.beam(
                plane(a, t) - a.up * drop,
                plane(b, t) - b.up * drop,
                0.055,
                2. * drop,
                color,
            );
        }
    }
    strip(
        m,
        a,
        b,
        column,
        column,
        roof,
        roof,
        wall - column,
        eave - roof,
        0x41413e,
    );
    for i in 0..=3 {
        let t = i as f32 / 3.;
        let x = column + t * (wall - column);
        let y = roof + t * (eave - roof) - 0.075;
        m.beam(a.at(x, y, 0.), b.at(x, y, 0.), 0.11, 0.15, STEEL);
    }
    m.beam(
        a.at(column, roof - 0.25, 0.),
        a.at(wall, eave - 0.25, 0.),
        0.18,
        0.24,
        STEEL,
    );

    // Open triangular steelwork over the tracks and a continuous light row.
    let node = |i: i32, drop: f32| {
        let t = i as f32 / 6.;
        let rise = if drop < 0.1 { 0.5 * t } else { 0. };
        a.at(column + (mid - column) * t, roof + rise - drop, 0.)
    };
    for drop in [0.07, 0.49] {
        m.beam(node(0, drop), node(6, drop), 0.14, 0.11, STEEL);
    }
    for i in 0..6 {
        let (p, q) = if i % 2 == 0 {
            (0.49, 0.07)
        } else {
            (0.07, 0.49)
        };
        m.beam(node(i, p), node(i + 1, q), 0.065, 0.065, STEEL);
    }
    services(m, a, b, edge, s, roof, post);
    let light = edge + s * 1.52;
    block(
        m,
        a,
        [light, roof - 0.61, 2.5],
        [0.26, 0.12, 4.9],
        LIT | 0xfffcf5,
    );

    if post {
        // Round painted shafts, stainless lower sleeves and paired floodlights.
        circle_column(m, a, column, floor, 0.29, 0.32, REFLECT | 0xa5abb1);
        circle_column(m, a, column, floor + 0.32, 0.3, 0.035, RIM);
        circle_column(
            m,
            a,
            column,
            floor + 0.355,
            0.24,
            roof - floor - 0.425,
            WHITE,
        );
        let conduit = column + s * 0.245;
        block(m, a, [conduit, floor + 0.73, 0.], [0.09, 0.15, 0.11], STEEL);
        m.beam(
            a.at(conduit, floor + 0.8, 0.),
            a.at(conduit, roof - 0.85, 0.),
            0.027,
            0.027,
            RIM,
        );
        let y = roof - 0.85;
        block(m, a, [column, y, 0.], [0.51, 0.29, 0.51], 0x99998f);
        for side in [-1., 1.] {
            let x = column + side * 0.44;
            block(m, a, [x, y, 0.], [0.39, 0.2, 0.32], 0x545457);
            block(m, a, [x, y - 0.11, 0.], [0.35, 0.025, 0.28], LIT | 0xeae7dd);
        }
    }
}

// The photographed seats sit against the tiled parapet, behind the post line.
// Keep the adjacent bay clear for circulation and the existing island benches.
fn seats(m: &mut Mesh, f: Frame, wall: f32, s: f32, floor: f32) {
    let x = wall - s * 0.48;
    let pitch = 0.49;
    let top = floor + 0.48;
    for z in [1.64, 3.36] {
        block(m, f, [x, floor + 0.18, z], [0.12, 0.36, 0.09], 0x4a4d50);
        block(m, f, [x, floor + 0.04, z], [0.43, 0.08, 0.13], RIM);
    }
    block(m, f, [x, floor + 0.35, 2.5], [0.38, 0.12, 2.46], 0x9e502c);
    for i in -2..=2 {
        let z = 2.5 + i as f32 * pitch;
        let green = if i % 2 == 0 { 0x276859 } else { 0x3e8471 };
        block(m, f, [x, top - 0.04, z], [0.46, 0.08, 0.46], green);
        m.beam(
            f.at(x + s * 0.19, floor + 0.44, z),
            f.at(x + s * 0.29, floor + 0.89, z),
            0.46,
            0.08,
            green,
        );
        block(
            m,
            f,
            [x + s * 0.29, floor + 0.89, z],
            [0.09, 0.035, 0.46],
            RIM,
        );
    }
    for z in [1.27, 3.73] {
        block(m, f, [x, floor + 0.5, z], [0.066, 0.32, 0.046], STEEL);
        block(m, f, [x, floor + 0.65, z], [0.43, 0.055, 0.055], RIM);
    }
    super::seated::bench(m, f, s, [x, top, 2.5], floor, pitch);
}

#[test]
fn seated_riders_align_with_wall_seats_only_between_posts() {
    for route in Route::catalog().iter().filter(|r| r.code == "K2") {
        let stop = route.stops.iter().find(|s| s.code == "212").unwrap();
        let f = route.sample(stop.d);
        for s in [-1., 1.] {
            let track = if s == f.side { offset(f) } else { 0. };
            let edge = track + s * 1.61;
            let origin = f.at(edge + s * (6.01 - 0.48), 1.13, 2.5);
            for post in [true, false] {
                let mut m = Mesh::default();
                bay(
                    &mut m,
                    f,
                    route.sample(stop.d + 5.),
                    edge,
                    s,
                    6.01,
                    1.13,
                    7.3,
                    post,
                );
                assert_eq!(m.seated.len(), if post { 0 } else { 4 });
                for (_, t) in m.seated {
                    let p = t.transform_point3(Vec3::Y * 0.46) - origin;
                    let z = p.dot(f.f);
                    assert!((p.dot(f.up) - 0.48).abs() < 0.002);
                    assert!((p.dot(f.r) * s + 0.05).abs() < 0.002);
                    assert!((z - (z / 0.49).round() * 0.49).abs() < 0.002);
                    assert!(z.abs() + t.x_axis.length() * 0.26 < 1.23 - 0.0275);
                }
            }
        }
    }
}

fn services(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, roof: f32, post: bool) {
    // Paired conduit runs on a suspended cable tray, below the lower chord.
    let tray = edge + s * 0.78;
    let y = roof - 0.78;
    for (u, w, c) in [
        (-0.17, 0.055, 0x805340),
        (0., 0.18, 0x50565b),
        (0.17, 0.065, 0x858788),
    ] {
        let x = tray + u * s;
        m.beam(a.at(x, y, 0.), b.at(x, y, 0.), w, 0.072, c);
    }
    for u in [-0.24, 0.24] {
        block(m, a, [tray + u, y + 0.12, 0.], [0.025, 0.36, 0.03], STEEL);
    }
    block(m, a, [tray, y - 0.055, 0.], [0.54, 0.04, 0.06], STEEL);
    for (x, u) in [(0., 3.), (3., 0.)] {
        m.beam(
            a.at(edge + x * s, roof - 0.56, 0.),
            b.at(edge + u * s, roof - 0.56, 0.),
            0.032,
            0.032,
            0x858789,
        );
    }
    if post {
        let column = edge + s * 3.37;
        for sign in [-1., 1.] {
            m.beam(
                a.at(column, roof - 1.49, 0.),
                a.at(column, roof - 0.12, sign * 1.68),
                0.11,
                0.13,
                STEEL,
            );
        }
        // Pendant camera with stepped white housing and smoked dome.
        let x = edge + s * 0.28;
        let base = roof - 2.91;
        circle_column(m, a, x, base + 0.16, 0.027, 2.29, STEEL);
        for (h, r, height, color) in [
            (0.10, 0.08, 0.1, WHITE),
            (0., 0.15, 0.12, WHITE),
            (-0.04, 0.164, 0.04, RIM),
            (-0.11, 0.115, 0.07, 0x282938),
            (-0.155, 0.085, 0.045, 0x131724),
        ] {
            circle_column(m, a, x, base + h, r, height, color);
        }
        block(m, a, [x, base - 0.155, 0.], [0.11, 0.02, 0.11], 0x131724);
    }
}
