//! Rails, sleepers, track bed, sidings and wayside fittings.
use super::*;

pub(super) const INNER_RAIL: f32 = 1.435 / 2.;
pub(super) const RAIL_HEAD: f32 = 0.07;
pub(super) const TIE_PITCH: f32 = 0.64;

pub(super) fn sidetrack(m: &mut Mesh, land: &Land, row: &[f32; 4]) {
    let Some((a, b)) = yard_track::ends(land, row) else {
        return;
    };
    let len = (a.x - b.x).hypot(a.z - b.z);
    let r = (b - a).cross(Vec3::Y).normalize();
    m.beam(
        a - Vec3::Y * 0.96,
        b - Vec3::Y * 0.96,
        3.42,
        1.26,
        0xc9b097 | BALLAST,
    );
    for sign in [-1., 1.] {
        let l = r * (sign * (INNER_RAIL + RAIL_HEAD * 0.5));
        m.beam(
            a + l - Vec3::Y * 0.09,
            b + l - Vec3::Y * 0.09,
            0.08,
            0.18,
            0x78533f,
        );
    }
    // Turnout timbers reach the sibling branch; see yard_track.
    let turnout = yard_track::Turnout::new(land, row);
    let dir = glam::Vec2::new(b.x - a.x, b.z - a.z) / len;
    let n = (len / 0.71).ceil() as i32;
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) - Vec3::Y * 0.16;
        let Some((left, right)) = turnout.tie(glam::Vec2::new(p.x, p.z), dir) else {
            continue;
        };
        // r points to the right of travel.
        let (lo, hi) = (p - r * left, p + r * right);
        let foot = (b - a) * 0.235 / len;
        m.quad(lo, hi, hi + foot, lo + foot, 0x968b78);
    }
    let h = Vec3::Y * 5.28;
    m.beam(a + h, b + h, 0.04, 0.04, 0x4d422e);
    m.beam(a + h + Vec3::Y, b + h + Vec3::Y, 0.035, 0.035, 0x443d34);
    m.beam(a + h, a + h + Vec3::Y, 0.035, 0.035, 0x514937);
}

// Both running faces are exactly 1435 mm apart. The rail head centre is
// farther out by half its width, including on superelevated curves.
pub(super) fn track(m: &mut Mesh, a: Frame, b: Frame, track: f32, slab: bool, seed: u32) {
    let x = offset(a) * track;
    let u = offset(b) * track;
    // Gravel texture is already warm. Bury most of the tie sides and
    // grade the dusty centre out to lighter broken stone on the shoulder.
    let rock = shade(
        if slab { 0xb2b2ac } else { 0xbac7d9 },
        0.96 + (seed % 9) as f32 * 0.01,
    ) | if slab { SLAB } else { BALLAST };
    let edge = if slab { 1.5 } else { 1.6 };
    let bed = if slab { -0.31 } else { -0.242 };
    let centre = if slab {
        rock
    } else {
        shade(rock, 0.82) | BALLAST
    };
    for sign in [-1., 1.] {
        let rim = edge * sign;
        m.tinted_quad(
            [
                a.at(x, bed, 0.),
                b.at(u, bed, 0.),
                b.at(u + rim, bed, 0.),
                a.at(x + rim, bed, 0.),
            ],
            [centre, centre, rock, rock],
        );
        strip(
            m,
            a,
            b,
            x + edge * sign,
            u + edge * sign,
            bed,
            bed,
            0.49 * sign,
            -0.65 - bed,
            rock,
        );
        let off = sign * (INNER_RAIL + RAIL_HEAD * 0.5);
        let (p, q) = (x + off, u + off);
        // Rolled head, oxidised web and the darker foot of the rail.
        for s in [-1., 1.] {
            strip(
                m,
                a,
                b,
                p + s * 0.023,
                q + s * 0.023,
                -0.147,
                -0.147,
                0.,
                0.119,
                0x664539,
            );
            strip(
                m,
                a,
                b,
                p + s * 0.035,
                q + s * 0.035,
                -0.049,
                -0.049,
                0.,
                0.049,
                0x825847,
            );
        }
        strip(
            m,
            a,
            b,
            p - 0.078,
            q - 0.078,
            -0.145,
            -0.145,
            0.156,
            0.,
            0x694735,
        );
        // The polished running band stops short of the oxidised field edge.
        let gauge = -sign * RAIL_HEAD * 0.5;
        for (left, right, color) in [
            (gauge, sign * 0.016, 0xc2c1bf | REFLECT),
            (sign * 0.016, -gauge, 0x886e5e),
        ] {
            strip(m, a, b, p + left, q + left, 0., 0., right - left, 0., color);
        }
    }
}

pub(super) fn sleeper(m: &mut Mesh, f: Frame, idx: i32, near: bool) {
    for (road, track) in [0., offset(f)]
        .into_iter()
        .take(if f.gap < 0.1 { 1 } else { 2 })
        .enumerate()
    {
        let noise = hash(idx, 341 + road as i32);
        let tone = shade(
            if f.tunnel { 0x827a70 } else { 0xa39a8f },
            0.83 + (noise % 26) as f32 * 0.01,
        );
        if near {
            track_detail::draw(m, f, track, tone, noise);
            continue;
        }
        let p = |x: f32, y: f32, z: f32| f.at(track + x, y, z);
        let top = -0.167;
        m.quad(
            p(-1.21, top, -0.116),
            p(1.21, top, -0.116),
            p(1.21, top, 0.116),
            p(-1.21, top, 0.116),
            tone | GRAIN,
        );
        for dir in [-1., 1.] {
            let z = dir * 0.116;
            m.quad(
                p(-1.21, top, z),
                p(-1.24, -0.325, z * 1.16),
                p(1.24, -0.325, z * 1.16),
                p(1.21, top, z),
                shade(tone, 0.75),
            );
        }
    }
}

// Plant on the shoulder triangles themselves. Keep the walkway and
// maintenance clearance empty, including on steeply canted curves.
pub(super) fn verge(m: &mut Mesh, a: Frame, b: Frame, land: &Land<'_>) {
    for side in [-1., 1.] {
        let rim = |f: Frame| f.at(offset(f) * 0.5 + side * width(f), -0.65, 0.);
        let (p, q) = (rim(a), rim(b));
        let mid = (p + q) * 0.5;
        if land.water(mid.x, mid.z) || land.near_siding(mid, 5.8) {
            continue;
        }
        let seed = hash(mid.x.floor() as i32, mid.z.floor() as i32);
        let urban = land.atlas.cover(mid.x, mid.z) == 5;
        if seed % 100 < if urban { 48 } else { 20 } {
            continue;
        }
        let grass = [0x75783e, 0x8b824b, 0x808549, 0x526d35, 0x5d733d];
        let clusters = if urban { 2 } else { 4 };
        if !urban && seed % 9 < 3 {
            let bank = mid + a.r * side * 1.75;
            if matches!(land.atlas.cover(bank.x, bank.z), 2..=4) && !land.water(bank.x, bank.z) {
                let base = bank.with_y(land.ground(bank.x, bank.z) - 0.18);
                tree(m, base, 1.8 + (seed % 23) as f32 * 0.055, seed, true);
            }
        }
        for k in 0..clusters {
            let salt = hash(seed as i32, k);
            let t = 0.07 + 0.86 * ((salt >> 8) % 1000) as f32 * 0.001;
            let out = 0.13 + 0.56 * ((salt >> 18) % 500) as f32 * 0.002;
            let slope = |f: Frame| rim(f) + out * (f.r * side - f.up * (2.25 / 3.15));
            let root = slope(a).lerp(slope(b), t) - Vec3::Y * 0.053;
            let hue = grass[salt as usize % grass.len()];
            if !urban && salt.is_multiple_of(9) {
                tree(m, root, 0.76 + (salt % 37) as f32 * 0.017, salt, false);
            }
            for j in 0..9 {
                let bud = hash(salt as i32, j);
                let stem = root + a.f * ((bud % 101) as f32 - 50.) * 0.006;
                let dir = a.r * side;
                let h = 0.33 + ((bud >> 12) % 55) as f32 * 0.012;
                let tip = stem
                    + Vec3::Y * h
                    + dir * ((bud >> 20) % 32) as f32 * 0.007
                    + a.f * ((bud >> 7) % 48) as f32 * 0.002;
                let blade =
                    (a.f + dir * if bud & 1 == 0 { 0.91 } else { -0.8 }) * (0.011 + h * 0.039);
                m.quad(
                    stem - blade,
                    tip - blade * 0.07,
                    tip + blade * 0.05,
                    stem + blade,
                    LEAVES | shade(hue, 0.84 + 0.011 * (bud % 40) as f32),
                );
            }
        }
    }
}

pub(super) fn base(m: &mut Mesh, a: Frame, b: Frame, raised: bool, station: bool) {
    let ya = if raised { -1.53 } else { -2.9 };
    let edge = |f: Frame, s: f32| offset(f) * 0.5 + s * width(f);
    m.quad(
        a.at(edge(a, -1.), -0.65, 0.),
        a.at(edge(a, 1.), -0.65, 0.),
        b.at(edge(b, 1.), -0.65, 0.),
        b.at(edge(b, -1.), -0.65, 0.),
        if raised { 0x87847a } else { 0x665d50 },
    );
    for s in [-1., 1.] {
        let x = edge(a, s);
        let u = edge(b, s);
        let extent = if raised { 0. } else { 3.15 * s };
        strip(
            m,
            a,
            b,
            x,
            u,
            -0.65,
            -0.65,
            extent,
            ya + 0.65,
            if raised { 0xa09787 } else { GROUND | 0x796a55 },
        );
        if station {
            continue;
        }
        strip(
            m,
            a,
            b,
            x - 0.84 * s,
            u - 0.84 * s,
            -0.49,
            -0.49,
            0.84 * s,
            0.,
            CONCRETE,
        );
        strip(
            m,
            a,
            b,
            x - 0.84 * s,
            u - 0.84 * s,
            -0.65,
            -0.65,
            0.,
            0.16,
            STEEL,
        );
        if raised {
            strip(m, a, b, x, u, -0.61, -0.61, 0., 0.83, 0x8a8980);
            for y in [0.51, 0.94] {
                strip(m, a, b, x, u, y, y, 0., 0.055, 0x6a766e)
            }
            m.beam(a.at(x, 0.19, 0.), a.at(x, 0.99, 0.), 0.077, 0.07, STEEL);
        } else {
            strip(
                m,
                a,
                b,
                x - 0.38 * s,
                u - 0.38 * s,
                -0.482,
                -0.482,
                0.046 * s,
                0.,
                0x524f4c,
            );
        }
    }
    if raised {
        m.quad(
            a.at(edge(a, -1.), ya, 0.),
            a.at(edge(a, 1.), ya, 0.),
            b.at(edge(b, 1.), ya, 0.),
            b.at(edge(b, -1.), ya, 0.),
            0x565951,
        );
    }
}

pub(super) fn buffer_stop(m: &mut Mesh, f: Frame) {
    for side in [-1., 1.] {
        block(
            m,
            f,
            [side * 0.754, 0.54, 0.],
            [0.165, 1.32, 0.208],
            0x4d4d48,
        );
        m.beam(
            f.at(side * 0.754, 1., 0.),
            f.at(side * 0.754, 0.12, 1.46),
            0.19,
            0.17,
            0x584739,
        );
    }
    block(m, f, [0., 1., 0.], [2.56, 0.3, 0.22], 0xeee7da);
    for i in [-2, 0, 2] {
        block(
            m,
            f,
            [i as f32 * 0.487, 1., -0.14],
            [0.47, 0.3, 0.068],
            0xaa3029,
        )
    }
    block(m, f, [0., 1.42, 0.], [0.30, 0.36, 0.26], 0x323336);
    block(m, f, [0., 1.42, -0.16], [0.18, 0.19, 0.062], LIT | 0xff2d24);
}

pub(super) fn third_rail(m: &mut Mesh, a: Frame, b: Frame, index: i32) {
    for k in 0..if a.gap > 0.5 { 2 } else { 1 } {
        let x = offset(a) * k as f32 + a.side * (1. - 2. * k as f32) * 1.22;
        let u = offset(b) * k as f32 + b.side * (1. - 2. * k as f32) * 1.22;
        strip(m, a, b, x - 0.09, u - 0.09, 0.22, 0.22, 0.18, 0., 0x997d49);
        strip(
            m,
            a,
            b,
            x - 0.085,
            u - 0.085,
            0.21,
            0.21,
            0.,
            -0.14,
            0x585954,
        );
        if index % 2 == 0 {
            block(m, a, [x, -0.035, 0.], [0.14, 0.46, 0.19], 0x6b4b35)
        }
    }
}

pub(super) fn marker(m: &mut Mesh, f: Frame, code: &str) {
    let x = if f.gap < 2. { 2.38 } else { -f.side * 2.39 };
    block(m, f, [x, 1.29, 0.], [0.114, 3.66, 0.12], 0x717778);
    block(m, f, [x, 0.13, 0.], [0.39, 0.91, 0.39], CONCRETE);
    block(m, f, [x, 3.34, 0.], [0.443, 1.24, 0.27], 0x22282a);
    for i in 0..3 {
        let y = 3.72 - i as f32 * 0.39;
        block(
            m,
            f,
            [x, y, -0.16],
            [0.295, 0.266, 0.078],
            if i == 0 {
                LIT | if code == "K1D" { 0x4ceab4 } else { 0x74ee85 }
            } else {
                0x211e1b
            },
        );
        block(m, f, [x, y + 0.16, -0.235], [0.33, 0.046, 0.24], 0x292a2a);
    }
    block(m, f, [x, 2.48, 0.], [0.38, 0.28, 0.14], 0xe1dfce);
}
