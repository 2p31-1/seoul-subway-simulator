//! Donghodaegyo_1.jpg (Commons): two lanes, footway and orange Warren frames.
//! https://ipbg1.tistory.com/6882402 shows the separate flared river supports.
//! Pier stations and estimated crown profile follow src/scene/dongho-truss.ts.
use super::{ASPHALT, CONCRETE, Frame, Land, Mesh, STEEL, Vec3, axis, block, offset, strip};

mod details;

const PIERS: [f32; 20] = [
    25., 108., 180., 241., 301., 350., 415., 495., 575., 655., 728., 795., 843., 903., 963., 1023.,
    1084., 1165., 1204., 1264.,
];

// Project the double-track axis onto the north-to-south line in han-crossings.ts.
fn station(p: Vec3) -> f32 {
    (p.x - 3535.37) * 0.483 + (p.z - 2807.03) * 0.87562
}

pub(super) fn contains(code: &str, a: Frame, b: Frame) -> bool {
    if code != "K3" || a.tunnel || b.tunnel {
        return false;
    }
    let p = (axis(a) + axis(b)) * 0.5;
    let lateral = (p.x - 3535.37) * 0.87562 - (p.z - 2807.03) * 0.483;
    lateral.abs() < 10. && (20.0..1267.0).contains(&station(p))
}

pub(super) fn segment(m: &mut Mesh, land: &Land, a: Frame, b: Frame) {
    let start = station(axis(a));
    let end = station(axis(b));
    let span = start.min(end)..start.max(end);
    // Own each joint once, including when running northbound. Panels extend
    // at most eight metres along the straight, constant-grade river section.
    let at = |d: f32| Frame {
        p: a.p.lerp(b.p, (d - start) / (end - start)),
        ..a
    };
    for side in [-1., 1.] {
        roadway(m, a, b, side, (span.start / 5.).floor() as i32);
        // Include one approach span at each end of the truss.
        if (PIERS[4]..PIERS[12]).contains(&((start + end) * 0.5)) {
            details::inspection_path(m, a, b, side);
        }
    }
    for d in PIERS {
        if span.contains(&d) {
            pier(m, land, at(d), d);
        }
    }
    for w in PIERS[5..=11].windows(2) {
        if span.end <= w[0] || span.start >= w[1] {
            continue;
        }
        let joint = |j: usize| w[0] + (w[1] - w[0]) * j as f32 / 10.;
        let crown = |j: usize| {
            let t = j as f32 / 10.;
            let north = if w[0] == PIERS[5] {
                0.
            } else {
                (1. - t).powi(4)
            };
            let south = if w[1] == PIERS[11] { 0. } else { t.powi(4) };
            8.9 + 6.2 * (north + south)
        };
        for j in 0..10 {
            if !span.contains(&joint(j)) {
                continue;
            }
            let entry = joint(j) == PIERS[5];
            let exit = joint(j + 1) == PIERS[11];
            let p = at(joint(j));
            let q = at(joint(j + 1));
            let (h, k) = (crown(j), crown(j + 1));
            let orange = 0xe27e33;
            let shade = 0xbd5622;
            let mid = offset(p) * 0.5;
            // Keep the inside faces outside the 4.58 m deck edges and
            // the lowest transverse ties above the 7.93 m overhead masts.
            let half = 5.06;
            if !entry {
                m.beam(
                    p.at(mid - half, h, 0.),
                    p.at(mid + half, h, 0.),
                    0.45,
                    0.48,
                    orange,
                );
            }
            for x in [-half, half] {
                let low = p.at(mid + x, 0.33, 0.);
                let high = p.at(mid + x, h, 0.);
                let next = q.at(mid + x, 0.33, 0.);
                let top = q.at(mid + x, k, 0.);
                m.beam(low, next, 0.65, 0.49, shade);
                if !entry && !exit {
                    m.beam(high, top, 0.64, 0.64, orange);
                    m.beam(high, q.at(mid - x, k, 0.), 0.19, 0.21, shade);
                    if j % 2 == 0 {
                        m.beam(low, high, 0.36, 0.39, shade);
                    }
                }
                let size = if entry || exit { 0.64 } else { 0.44 };
                let (u, v) = if j % 2 == 0 { (low, top) } else { (high, next) };
                m.beam(u, v, size, size, orange);
                details::gusset(m, p, u, j % 2 != 0, joint(j));
                if exit {
                    details::gusset(m, q, v, false, joint(j + 1));
                }
            }
        }
    }
}

fn roadway(m: &mut Mesh, a: Frame, b: Frame, side: f32, panel: i32) {
    // 11 m central railway, 10.5 m each side. Heights relative to railhead.
    let x = offset(a) * 0.5;
    let u = offset(b) * 0.5;
    let mut band = |r: f32, y, w: f32, h, color| {
        strip(
            m,
            a,
            b,
            x + side * r,
            u + side * r,
            y,
            y,
            side * w,
            h,
            color,
        );
    };
    band(5.5, 0.6, 10.5, 0., ASPHALT | 0x494b50);
    band(5.5, -0.98, 10.5, 0., 0x565b5e);
    for r in [5.5, 16.] {
        band(r, -0.98, 0., 1.58, 0x789eac);
    }
    band(6.08, 0.617, 0.12, 0., 0xeab84c);
    if panel % 2 == 0 {
        band(9.57, 0.617, 0.15, 0., 0xece9dc);
    }
    band(13.03, 0.617, 0.12, 0., 0xece9dc);
    band(13.5, 0.66, 2.5, 0., 0x82817a);
    for (r, y, w, h, c) in [
        (5.72, 1.01, 0.44, 0.86, CONCRETE),
        (13.46, 0.96, 0.31, 0.76, CONCRETE),
        (15.9, 0.79, 0.2, 0.42, CONCRETE),
        (15.9, 1.32, 0.08, 0.08, STEEL),
        (15.9, 1.7, 0.11, 0.11, STEEL),
    ] {
        m.beam(
            a.at(x + side * r, y, 0.),
            b.at(u + side * r, y, 0.),
            w,
            h,
            c,
        );
    }
    block(m, a, [x + side * 15.9, 1.34, 0.], [0.09, 0.8, 0.09], STEEL);
}

fn pier(m: &mut Mesh, land: &Land, f: Frame, d: f32) {
    let mid = offset(f) * 0.5;
    for r in [-10.75, 0., 10.75] {
        let x = mid + r;
        let p = f.at(x, 0., 0.);
        let foot = (land.ground(p.x, p.z) - p.y - 1.).min(-4.);
        // Cantilever the first cap northward rather than add a leg in Ttukseom-ro.
        let extension = if d == PIERS[0] { 3.1 } else { 0. };
        let shift = -f.f.z.signum() * extension * 0.5;
        block(
            m,
            f,
            [x, -2.09, shift],
            [10.4, 1.22, 3.24 + extension],
            0x969080,
        );
        if r != 0. {
            for dx in [-2.9, 2.9] {
                block(m, f, [x + dx, -1.23, 0.], [1.1, 0.52, 1.32], 0x414749);
            }
        }
        let flared = (210.0..1050.).contains(&d);
        let w = if flared { 3.6 } else { 4.4 };
        block(
            m,
            f,
            [x, (foot - 2.64) * 0.5, 0.],
            [w, -2.64 - foot, 3.2],
            0x948f86,
        );
        if flared {
            for dx in [-3.71, 3.71] {
                m.beam(
                    f.at(x, -5.87, 0.),
                    f.at(x + dx, -2.7, 0.),
                    2.9,
                    2.84,
                    CONCRETE,
                );
            }
        }
    }
}
