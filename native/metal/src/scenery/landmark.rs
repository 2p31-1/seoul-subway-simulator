//! Station-specific massing outside the platforms.
use super::*;

// Station-specific massing uses the same relative chainages as the web
// models. Dimensions below are photographic estimates, not survey data.
pub(super) fn landmark(m: &mut Mesh, route: &Route, s: &Stop, land: &Land) {
    let dir = route.dir as f32;
    let at = |t: f32| route.sample(s.d + t * dir);
    let f = at(0.);
    let key = route.code.as_str();
    if f.tunnel {
        return;
    }
    if k3_wondang::matches(route, s) {
        k3_wondang::entrances(m, route, s, land);
        return;
    }
    if key == "K2" && s.code == "212" {
        k2_konkuk::concourse(m, route, s);
        return;
    }
    icheon::landmark(m, route, s, land);
    sinchon::landmark(m, route, s, land);
    geomdan::station(m, route, s, land);
    oksu_exterior::station(m, route, s, land);
    light_rail_halls::foundation(m, route, s, land);
    if key == "K7" && s.code == "728" {
        // Two blue concourses either side of Gangbyeonbuk-ro.
        for t in [-54., 55.] {
            let f = at(t);
            let mid = offset(f) * 0.5;
            block(m, f, [mid, -3.78, 0.], [24.9, 5.38, 60.1], 0x449cb5);
            block(m, f, [mid, -6.78, 0.], [25.32, 0.72, 60.36], 0x8d9da0);
            for side in [-1., 1.] {
                let x = mid + side * 12.5;
                block(m, f, [x, -4.86, 0.], [0.11, 1.61, 60.], REFLECT | 0x385368);
                for j in -15..=15 {
                    block(
                        m,
                        f,
                        [x + side * 0.06, -4.86, j as f32 * 1.95],
                        [0.053, 1.66, 0.064],
                        0xa0aba9,
                    );
                }
                inscription(
                    m,
                    "⑦ 자양역 (뚝섬한강공원)",
                    f.at(x + side * 0.12, -2.65, 0.),
                    f.f * side,
                    f.up,
                    22.,
                    1.44,
                    0x1c3557,
                );
                for k in [-20., 0., 20.] {
                    let p = f.at(mid + side * 8.95, -6.99, k);
                    let ground = land.ground(p.x, p.z) - 0.94;
                    m.beam(
                        p,
                        Vec3::new(p.x, ground.min(p.y - 0.2), p.z),
                        1.91,
                        1.91,
                        0xaca99e,
                    );
                }
            }
        }
        // The station is below the turnaround. Each carriageway has its
        // own curve and supports as it climbs out over the park.
        for i in -8..=8 {
            let a = at(i as f32 * 10.);
            let b = at(i as f32 * 10. + 10.);
            for s in [1., -1.] {
                let x = offset(a) * 0.5 + dir * (3.3 * s - 2.68);
                let z = offset(b) * 0.5 + dir * (3.3 * s - 2.68);
                let y = if s > 0. { 10.3 } else { 11.5 + i as f32 * 0.17 };
                let end = if s > 0. { 10.3 } else { y + 0.17 };
                strip(m, a, b, x - 3.25, z - 3.25, y, end, 6.5, 0., 0x454749);
                strip(
                    m,
                    a,
                    b,
                    x - 3.25,
                    z - 3.25,
                    y - 0.71,
                    end - 0.71,
                    6.5,
                    0.,
                    0x65716e,
                );
                for e in [-1., 1.] {
                    strip(
                        m,
                        a,
                        b,
                        x + e * 3.25,
                        z + e * 3.25,
                        y - 0.72,
                        end - 0.72,
                        0.,
                        1.64,
                        CONCRETE,
                    );
                }
                if i % 2 == 0 {
                    block(
                        m,
                        a,
                        [x, (y + 6.16) * 0.5, 0.],
                        [1.64, y - 6.81, 1.86],
                        CONCRETE,
                    )
                }
            }
        }
    }
    if !key.starts_with("K1") {
        return;
    }
    if s.code == "135" {
        // I'Park Mall straddles the tracks. Keep the southern throat open.
        let mid = offset(f) * 0.5 + dir * 11.;
        block(m, f, [mid, 9.91, -dir * 29.], [131., 4.8, 106.], 0xb9bab9);
        block(m, f, [mid, 17.18, -dir * 39.], [128., 10.37, 83.], 0xc7ccce);
        for y in [14.36, 18.72] {
            block(
                m,
                f,
                [mid, y, -dir * 39.],
                [128.2, 2.58, 83.19],
                REFLECT | 0x617884,
            );
        }
        for dx in [-58., -41., 39., 58.] {
            for z in [-65., -24., 16.] {
                block(
                    m,
                    f,
                    [mid + dir * dx, 2.51, dir * z],
                    [1.48, 10.07, 1.58],
                    0xaca99e,
                )
            }
        }
        for sign in [-1., 1.] {
            let p = f.at(mid, 10.04, -dir * 29. + sign * 53.16);
            crate::fonts::lettering(
                m,
                crate::fonts::station("K1", false),
                "용산역    I'PARK mall",
                p,
                f.r * sign,
                f.up,
                27.,
                2.51,
                0x1a324d,
                24.,
            );
        }
    }
    if s.code == "136" {
        // Disused conventional platform, kept bare. West of the entrance
        // the passenger bridge occupies only a short length of the station.
        for i in -9..9 {
            let a = at(i as f32 * 10.);
            let b = at((i + 1) as f32 * 10.);
            let x = offset(a) * 0.5 + dir * 22.;
            let z = offset(b) * 0.5 + dir * 22.;
            strip(m, a, b, x, z, 0.46, 0.46, 5.28 * dir, 0., 0x918b7e);
            for end in [0., 5.28] {
                strip(
                    m,
                    a,
                    b,
                    x + end * dir,
                    z + end * dir,
                    0.46,
                    0.46,
                    0.,
                    -1.72,
                    0x777267,
                )
            }
        }
        let f = at(-41.);
        block(
            m,
            f,
            [offset(f) * 0.5, 9.14, 0.],
            [54., 4.35, 14.46],
            0xaaa9a3,
        );
        block(
            m,
            f,
            [offset(f) * 0.5, 9.58, 0.],
            [54.1, 1.93, 14.61],
            REFLECT | 0x50687b,
        );
        block(
            m,
            f,
            [offset(f) * 0.5, 11.43, 0.],
            [55., 0.37, 15.2],
            0x53788c,
        );
    }
}
