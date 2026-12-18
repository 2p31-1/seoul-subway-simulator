//! Piers, railway bridges and the parallel Han River tracks.
use super::*;

pub(super) fn pier(m: &mut Mesh, land: &Land, f: Frame, river: bool, station: bool) {
    let p = axis(f);
    if land.konkuk.is_some() && k2_konkuk::pier(m, land, f, p) {
        return;
    }
    if k2_seongsu_streets::deck(p) {
        land.atlas.seongsu.support(m, land, &[p], f.f, width(f));
        return;
    }
    let foot = land.ground(p.x, p.z).min(p.y - 3.3) - 1.1;
    let h = p.y - foot;
    let width = if station { 19.4 } else { 2. * width(f) };
    let mid = offset(f) * 0.5;
    block(m, f, [mid, -2.04, 0.], [width, 1.21, 2.73], 0x96948b);
    for s in [-1., 1.] {
        let x = mid + s * 2.93;
        let high = f.at(x, -2.34, 0.);
        let foot = Vec3::new(high.x, foot, high.z);
        m.beam(foot, high, 1.84, 2.14, 0xada89c);
        m.beam(
            high - Vec3::Y * 1.85,
            f.at(x + s * 1.45, -2.39, 0.),
            1.25,
            2.1,
            CONCRETE,
        );
        if river {
            block(m, f, [x, -h + 1.68, 0.], [4.89, 2.65, 4.76], 0x68665f);
        }
    }
}

pub(super) fn railway_bridge(m: &mut Mesh, a: Frame, b: Frame, code: &str, index: i32) {
    let mid = offset(a) * 0.5;
    let end = offset(b) * 0.5;
    match code {
        "K7" | "Ke" => {
            // Road deck above the lower rail level of Cheongdam and Yeongjong.
            let w = if code == "K7" { 12.6 } else { 19. };
            strip(m, a, b, mid - w, end - w, 7.45, 7.45, w * 2., 0., 0x47484b);
            strip(m, a, b, mid - w, end - w, 6.96, 6.96, w * 2., 0., 0x71878b);
            strip(
                m,
                a,
                b,
                mid - 0.18,
                end - 0.18,
                8.22,
                8.22,
                0.36,
                0.,
                CONCRETE,
            );
            strip(m, a, b, mid, end, 7.45, 7.45, 0., 0.77, CONCRETE);
            for s in [-1., 1.] {
                strip(
                    m,
                    a,
                    b,
                    mid + w * s,
                    end + w * s,
                    6.96,
                    6.96,
                    0.,
                    1.29,
                    0x9c9e94,
                );
                for k in 1..=3 {
                    let x = mid + s * (w - 0.5) * k as f32 / 3.;
                    if k == 3 || index % 2 == 0 {
                        strip(m, a, b, x, x, 7.48, 7.48, 0.118, 0., 0xebeadd)
                    }
                }
                let seed = hash(index, s as i32);
                if seed % 6 == 0 {
                    let lane = (seed % 3) as f32;
                    let x = mid + s * (lane + 0.5) * (w - 0.5) / 3.;
                    let c = [0xa7a7a5, 0xe2e0d9, 0x343a47, 0x626879][(seed >> 6) as usize % 4];
                    block(m, a, [x, 8.04, 0.], [1.84, 0.81, 4.46], c);
                    block(m, a, [x, 8.64, 0.], [1.72, 0.58, 2.68], REFLECT | 0x38424f);
                    block(m, a, [x, 8.93, 0.], [1.66, 0.11, 2.5], c);
                }
                if index.rem_euclid(6) == 0 {
                    block(
                        m,
                        a,
                        [mid + s * (w - 0.26), 11.29, 0.],
                        [0.131, 7.6, 0.131],
                        STEEL,
                    );
                    block(
                        m,
                        a,
                        [mid + s * (w - 1.15), 15.03, 0.],
                        [1.94, 0.12, 0.12],
                        STEEL,
                    );
                    block(
                        m,
                        a,
                        [mid + s * (w - 2.), 14.93, 0.],
                        [0.78, 0.15, 0.26],
                        LIT | 0xffebd2,
                    );
                }
                if code == "K7" {
                    continue; // Lower deck and supports belong to cheongdam::segment.
                }
                let x = mid + s * 4.62;
                strip(m, a, b, x, end + s * 4.62, 6.03, 6.03, 0., 0.95, 0x4d686c);
                if index.rem_euclid(8) == 0 {
                    block(m, a, [x, 2.98, 0.], [0.83, 7.8, 1.14], 0x758a88);
                    for k in [-1., 1.] {
                        m.beam(
                            a.at(x, 0.18, 0.),
                            a.at(x + s * 2.15, 6.7, k * 5.18),
                            0.62,
                            1.09,
                            0xb6b5ac,
                        )
                    }
                    block(m, a, [mid, 6.72, 0.], [2. * w, 0.58, 1.14], 0x6c7879);
                }
            }
        }
        "K1" | "K1S" | "K1D" | "K1G" | "Kc" | "K2" | "K2D" | "K2S" => {
            // Riveted through trusses on the Han railway crossing.
            let color = if code == "K2" { 0x729297 } else { 0x628179 };
            for s in [-1., 1.] {
                let x = mid + s * (width(a) + 0.21);
                let u = end + s * (width(b) + 0.21);
                strip(m, a, b, x, u, 7.68, 7.68, 0., 0.48, color);
                let (l, h) = if index & 1 == 0 {
                    (-0.6, 7.94)
                } else {
                    (7.94, -0.6)
                };
                m.beam(a.at(x, l, 0.), b.at(u, h, 0.), 0.265, 0.31, color);
                if index % 2 == 0 {
                    block(m, a, [x, 3.64, 0.], [0.32, 8.60, 0.35], color);
                    m.beam(
                        a.at(x, 5.73, 0.),
                        a.at(x - s * 1.92, 7.88, 0.),
                        0.18,
                        0.19,
                        color,
                    );
                }
            }
            if index % 2 == 0 {
                block(
                    m,
                    a,
                    [mid, 7.9, 0.],
                    [2. * width(a) + 0.87, 0.36, 0.48],
                    color,
                );
            }
        }
        _ => (),
    }
}

// B, A, D (local pair), C (main pair). Same OSM cross sections as
// src/scene/han.ts. Do not place the player's local on the main girders.
const HAN: [[f32; 7]; 13] = [
    [-300., -8.3, -3.9, 0., 4., 8.6, 13.1],
    [-200., -9., -4.5, 0., 4.4, 9., 13.5],
    [-100., -12.5, -8.5, 0., 4.2, 13.5, 17.6],
    [0., -14.8, -10.3, 0., 4.4, 17.1, 21.1],
    [150., -16.7, -12.6, 0., 4.4, 19.3, 23.4],
    [340., -33.8, -15.7, 0., 4.4, 21.9, 26.2],
    [475., -44.2, -17.8, 0., 4.4, 23.8, 28.2],
    [750., -53.7, -22.2, 0., 4.4, 27.6, 32.3],
    [1111., -57.5, -28.2, 0., 4.4, 32.3, 37.4],
    [1211., -58.2, -33.6, 0., 4.6, 28.7, 34.2],
    [1311., -45.4, -30.9, 0., 4.1, 19.5, 24.4],
    [1411., -29.9, -22.5, 0., 4.6, 17., 21.7],
    [1511., -24.4, -14.9, 0., 4.5, 16.7, 21.2],
];
fn local_axis(m: f32, road: usize, dir: f32) -> f32 {
    let k = HAN.partition_point(|p| p[0] < m).clamp(1, HAN.len() - 1);
    let (a, b) = (HAN[k - 1], HAN[k]);
    let u = ((m - a[0]) / (b[0] - a[0])).clamp(0., 1.);
    let row = |i: usize| a[i + 1] + (b[i + 1] - a[i + 1]) * u;
    (row(road) - row(if dir > 0. { 2 } else { 3 })) * dir
}

pub(super) fn adjacent_bridges(m: &mut Mesh, r: &Route, north: f32, start: f32, end: f32) {
    let dir = r.dir as f32;
    // The first 45 percent is a girder bridge. The southern ten spans
    // have seven panels on A/B and eight on C/D.
    for (i, j) in [(0, 0), (1, 1), (4, 5)] {
        let single = i == j;
        let h = if single { 7.22 } else { 8.04 };
        let half = if single { 2.77 } else { 5.16 };
        let panels = if single { 7 } else { 8 };
        let chain = |k: i32| {
            if k <= 40 {
                1111. * 0.45 * k as f32 / 40.
            } else {
                1111. * (0.45 + 0.55 * (k - 40) as f32 / (10 * panels) as f32)
            }
        };
        for k in -29..40 + 10 * panels + 49 {
            let t = chain(k);
            let v = chain(k + 1);
            let da = north + t * dir;
            if da < start - 32. || da > end + 32. {
                continue;
            }
            let a = r.sample(da);
            let b = r.sample(north + v * dir);
            let u = (local_axis(t, i, dir) + local_axis(t, j, dir)) * 0.5;
            let q = (local_axis(v, i, dir) + local_axis(v, j, dir)) * 0.5;
            let bridge = k >= 0 && k < 40 + 10 * panels;
            let truss = bridge && k >= 40;
            let w = if single { 2.26 } else { 4.78 };
            strip(
                m,
                a,
                b,
                u - w,
                q - w,
                -0.33,
                -0.33,
                w * 2.,
                0.,
                GRAIN | 0x615549,
            );
            for road in i..=j {
                let x = local_axis(t, road, dir);
                let y = local_axis(v, road, dir);
                for s in [-1., 1.] {
                    let z = s * 0.7525;
                    strip(
                        m,
                        a,
                        b,
                        x + z - 0.05,
                        y + z - 0.05,
                        0.,
                        0.,
                        0.1,
                        0.,
                        REFLECT | 0x988475,
                    );
                }
                strip(m, a, b, x, y, 5.5, 5.5, 0.047, 0., 0x433933);
                strip(m, a, b, x, y, 6.19, 6.19, 0.041, 0., 0x52473b);
                m.quad(
                    a.at(x, 5.5, 0.),
                    a.at(x, 6.19, 0.),
                    a.at(x + 0.037, 6.19, 0.),
                    a.at(x + 0.037, 5.5, 0.),
                    0x433933,
                );
                let n = ((v - t) / 0.72).round() as i32;
                for l in 0..n {
                    let f = (l as f32 + 0.5) / n as f32;
                    let p = a.at(x, -0.149, 0.).lerp(b.at(y, -0.149, 0.), f);
                    let edge = a.r * 1.21;
                    let dz = a.f * 0.244;
                    m.quad(
                        p - edge,
                        p + edge,
                        p + edge + dz,
                        p - edge + dz,
                        GRAIN | 0x908177,
                    );
                }
            }
            let pole = if truss {
                (k - 40) % panels == 0
            } else {
                k % 3 == 0
            };
            if pole {
                for s in [-1., 1.] {
                    let x = u + s * half;
                    if x.abs() < 2.2 || (offset(a) - x).abs() < 2.2 {
                        continue;
                    }
                    block(m, a, [x, 3.38, 0.], [0.191, 7.51, 0.206], STEEL);
                }
                block(m, a, [u, 6.98, 0.], [half * 2., 0.18, 0.21], STEEL);
            }
            if !bridge {
                for s in [-1., 1.] {
                    strip(
                        m,
                        a,
                        b,
                        u + w * s,
                        q + w * s,
                        -0.33,
                        -0.33,
                        s * 1.01,
                        -2.63,
                        0x746456,
                    );
                }
                continue;
            }
            for s in [-1., 1.] {
                let x = u + half * s;
                let y = q + half * s;
                strip(
                    m,
                    a,
                    b,
                    u + w * s,
                    q + w * s,
                    -0.33,
                    -0.33,
                    0.,
                    -1.65,
                    0x487464,
                );
                // A and B share one walkway between their inner faces.
                if single
                    && s * dir == (if i == 0 { 1. } else { -1. })
                    && (local_axis(t, 0, dir) - local_axis(t, 1, dir)).abs() < 6.4
                {
                    continue;
                }
                han_rail::adjacent(m, a, b, x, y, s, h, k, truss);
            }
            if truss {
                block(
                    m,
                    a,
                    [u, han_rail::height(h, k), 0.],
                    [half * 2., 0.29, 0.31],
                    0x337659,
                )
            }
            if pole {
                let p = a.at(u, -2.1, 0.);
                let bottom = Vec3::new(p.x, 4.35, p.z);
                m.beam(p, bottom, 2. * w - 0.47, 2.72, 0xaaa494);
                block(m, a, [u, -2.16, 0.], [2. * w + 0.45, 0.89, 3.26], 0x97927f);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hangang_keeps_local_tracks_on_the_d_bridge_in_both_directions() {
        for t in (0..=1111).step_by(5) {
            let m = t as f32;
            assert_eq!(local_axis(m, 2, 1.), 0.);
            assert_eq!(local_axis(m, 3, -1.), 0.);
            assert!((local_axis(m, 3, 1.) - 4.4).abs() < 0.001);
            assert!((local_axis(m, 2, -1.) - 4.4).abs() < 0.001);
            for i in 0..5 {
                let span = local_axis(m, i + 1, 1.) - local_axis(m, i, 1.);
                let reverse = local_axis(m, i, -1.) - local_axis(m, i + 1, -1.);
                assert!(span > 3.9 && (span - reverse).abs() < 0.001);
            }
        }
    }
}
