//! Konkuk University, Line 2. Proportions estimated from the clockwise platform:
//! https://commons.wikimedia.org/wiki/File:212_KonUniv_Platform_Clockwise.JPG
//! Exterior: https://m.blog.naver.com/valiant_story/220279236067 (2015)
//! Cross-track and along the shed: https://riudonhee.tistory.com/1759 (2014)
use super::{
    Frame, LIT, Land, Mesh, REFLECT, Route, Stop, TILE, Vec3, axis, block, circle_column, offset,
    strip,
};
use crate::mesh::GLASS;

const STEEL: u32 = 0xb6b6a9;
const RIM: u32 = REFLECT | 0xd2d3d2;
const STREET_DROP: f32 = 12.;
const ALONG: f32 = 260.;
const ACROSS: f32 = 128.;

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
    if local.dot(site.f).abs() < ALONG + radius && local.dot(site.r).abs() < ACROSS + radius {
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
    let t = along.max(across).clamp(0., 1.);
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

pub(super) fn screens(m: &mut Mesh, a: Frame, b: Frame, x: f32, floor: f32) {
    let top = floor + HEIGHT;
    strip(m, a, b, x, x, floor, floor, 0., 0.27, WHITE);
    strip(
        m,
        a,
        b,
        x,
        x,
        floor + 0.27,
        floor + 0.27,
        0.,
        HEIGHT - 0.34,
        GLASS | 0x344247,
    );
    m.beam(
        a.at(x, top - 0.035, 0.),
        b.at(x, top - 0.035, 0.),
        0.11,
        0.07,
        WHITE,
    );
}

pub(super) fn door(m: &mut Mesh, f: Frame, x: f32, floor: f32) {
    for z in [-0.88, 0.88] {
        block(
            m,
            f,
            [x, floor + HEIGHT * 0.5, z],
            [0.19, HEIGHT, 0.24],
            WHITE,
        );
        block(m, f, [x, floor + 0.24, z], [0.25, 0.48, 0.38], WHITE);
    }
    for y in [0.29, HEIGHT - 0.04] {
        block(m, f, [x, floor + y, 0.], [0.14, 0.08, 1.52], 0xf6c249);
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
            for delta in [site.f * (ALONG + 1.), site.r * (ACROSS + 1.)] {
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
        circle_column(m, a, column, floor, 0.29, 1.91, REFLECT | 0xa5abb1);
        circle_column(m, a, column, floor + 1.91, 0.3, 0.08, RIM);
        circle_column(m, a, column, floor + 1.99, 0.24, roof - floor - 2.06, STEEL);
        let y = roof - 0.85;
        block(m, a, [column, y, 0.], [0.51, 0.29, 0.51], 0x99998f);
        for side in [-1., 1.] {
            let x = column + side * 0.44;
            block(m, a, [x, y, 0.], [0.39, 0.2, 0.32], 0x545457);
            block(m, a, [x, y - 0.11, 0.], [0.35, 0.025, 0.28], LIT | 0xeae7dd);
        }
    }
}
