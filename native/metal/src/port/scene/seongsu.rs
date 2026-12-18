//! src/scene/seongsu.ts
use super::geometry::*;
use super::verge::verge_land;
use crate::geom::{v3, Vector3};
use crate::js;
use crate::material::Mat;
use crate::seoul::seongsu::{Junction, Link};

// Use world sections, not offsets on the player track: beyond the flyunder
// the adjacent formation turns through almost a right angle.
pub fn junction_tracks(b: &Batch, junction: &Junction, mut a: f64, mut z: f64) {
    let Junction { start, sign, ref rows, .. } = *junction;
    let yard = junction.yard.is_some();
    let buffers = junction.yard.as_ref().map_or(f64::INFINITY, |y| y.buffers as f64);
    // The shuttle terminates at 211: its final cell owns the whole yard,
    // not the extrapolated player tangent beyond the stop.
    if yard && junction.branch {
        if start < a || start >= z {
            return;
        }
        a = -f64::INFINITY;
        z = f64::INFINITY;
    }
    let land = verge_land(&b.course);
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    for k in js::range(0., 4.) {
        let outside = (if k < 2. { -1. } else { 1. }) * (if yard { -1. } else { 1. });
        let last = if yard && (k == 0. || k == 3.) { buffers } else { (rows.len() as f64) - 1. };
        let section = |i: f64| {
            let [x, y, v, roll] = rows[i as usize][k as usize];
            let mut p = rows[(js::max(0., i - 1.)) as usize][k as usize];
            let mut q = rows[(js::min(last, i + 1.)) as usize][k as usize];
            let right = *v3(p[2] - q[2], 0., q[0] - p[0]).normalize();
            move |r: f64, h: f64| {
                let offset = r * js::cos(roll) - h * js::sin(roll);
                return v3(x + right.x * offset, y + h * js::cos(roll) + r * js::sin(roll), v + right.z * offset);
            }
        };
        for i in js::range(0., last) {
            let extension = yard && i >= buffers;
            let outer = if extension { k == 1. || k == 2. } else { k == 0. || k == 3. };
            let d = start + sign * i * 5.;
            // A cell owns an entire bay by midpoint, including at a loop seam.
            if d + sign * 2.5 < a || d + sign * 2.5 >= z {
                continue;
            }
            let mut p = section(i);
            let mut q = section(i + 1.);
            let strip =
                |material: Mat, x: f64, y: f64, u: f64, v: f64, color: u32| b.quad(material, p(x, y), q(x, y), q(u, v), p(u, v), color, 1.);
            if yard && k == (if extension { 1. } else { 0. }) {
                let opposite = |j: f64, h: f64| {
                    let [x, y, z, _] = rows[j as usize][(if extension { 2. } else { 3. }) as usize];
                    return v3(x, y + h, z);
                };
                for h in [-0.45, -1.53] {
                    b.quad(Mat::CEMENT, p(0., h), q(0., h), opposite(i + 1., h), opposite(i, h), 0x928f85, 1.);
                }
            }
            if !yard || outer {
                let inner = if yard { 0. } else { -2.45 * outside };
                strip(Mat::CEMENT, inner, -0.45, 2.45 * outside, -0.45, 0xb5afa0);
                strip(Mat::CEMENT, 2.45 * outside, -1.53, inner, -1.53, 0x817e76);
            }
            strip(Mat::STONE, -1.76, -0.29, 1.76, -0.29, 0xb1a698);
            for s in [-1., 1.] {
                if !yard || (outer && s == outside) {
                    strip(Mat::CEMENT, s * 2.45, -0.45, s * 2.45, -1.53, 0x99978e);
                }
                let r = s * 0.751;
                strip(Mat::RAIL_WEB, r, -0.15, r, -0.025, 0x754a32);
                strip(Mat::CHROME, r - 0.034, 0., r + 0.034, 0., 0xd9cec0);
            }
            let n = js::round(p(0., 0.).distance_to(q(0., 0.)) / 0.625);
            for j in js::range(0., n) {
                let mut tie = |r: f64| *p(r, -0.22).lerp(q(r, -0.22), j / n);
                b.rod(Mat::SLEEPER, tie(-1.24), tie(1.24), 0.07, 0x938c81, 0.24);
            }
            for h in [5.5, 6.26] {
                b.rod(Mat::STEEL, p(0., h), q(0., h), 0.018, 0x70523d, 0.);
            }
            b.rod(Mat::STEEL, p(0., 5.5), p(0., 6.26), 0.015, 0x70523d, 0.);
            if yard && !outer {
                continue;
            }
            if yard && i == buffers - 1. {
                for s in [-1., 1.] {
                    b.rod(Mat::STEEL, p(s * 0.75, 0.), p(s * 0.75, 1.), 0.1, 0x454746, 0.);
                }
                b.rod(Mat::PAINT, p(-1.25, 1.), p(1.25, 1.), 0.17, 0xe7e2db, 0.24);
                for r in [-1., 0., 1.] {
                    b.rod(Mat::PAINT, p(r - 0.2, 1.), p(r + 0.2, 1.), 0.18, 0xaa3029, 0.25);
                }
            }
            let edge = outside * 2.32;
            strip(Mat::CEMENT, edge, -0.45, edge, 0.25, 0x98968b);
            b.rod(Mat::STEEL, p(edge, 0.93), q(edge, 0.93), 0.04, 0x707571, 0.);
            b.rod(Mat::STEEL, p(edge, 0.24), p(edge, 0.93), 0.04, 0x707571, 0.);
            if i % 6. != 0. {
                continue;
            }
            b.rod(Mat::STEEL, p(edge, -0.4), p(edge, 6.7), 0.118, 0x878885, 0.);
            b.rod(Mat::STEEL, p(edge, 6.5), p(0., 6.5), 0.091, 0x878885, 0.);
            if yard && k < 2. {
                let [x, y, v, _] = rows[i as usize][(if extension { 2. } else { 3. }) as usize];
                b.rod(Mat::STEEL, p(edge, 6.65), v3(x, y + 6.65, v), 0.13, 0x878885, 0.);
            }
            b.rod(Mat::STEEL, p(0., 6.5), p(0., 6.26), 0.058, 0x454341, 0.);
            // A clear span over the curved road; no pier through its wire.
            if !yard && (k == 1. || k == 2.) && i >= 54. && i <= 66. {
                continue;
            }
            let cap = p(0., -1.85);
            let mut foot = cap.clone();
            foot.y = ground.map_or_else(|| b.course.surface_level(d), |g| g(cap.x, cap.z)) - 1.;
            b.rod(Mat::CEMENT, cap, foot, 0.86, 0x97958e, 0.);
            b.rod(Mat::CEMENT, p(-2.32, -1.9), p(2.32, -1.9), 0.48, 0xada99f, 2.);
            if yard && k < 2. {
                let [x, y, v, _] = rows[i as usize][(if extension { 2. } else { 3. }) as usize];
                b.rod(Mat::CEMENT, p(0., -1.9), v3(x, y - 1.9, v), 0.48, 0xada99f, 2.);
            }
        }
    }
    if let Some(yard) = &junction.yard {
        for Link { i, path } in &yard.links {
            for j in 1..path.len() {
                let d = start + sign * 5. * ((i + j) as f64 - 0.5);
                if d < a || d >= z {
                    continue;
                }
                let mut p = *Vector3::default().from_array(&path[j - 1], 0);
                let mut q = *Vector3::default().from_array(&path[j], 0);
                let normal = *q.clone().sub(p).cross(v3(0., 1., 0.)).normalize();
                for n in js::range(0., 8.) {
                    let mut tie = *p.clone().lerp(q, n / 8.);
                    tie.y -= 0.22;
                    b.rod(
                        Mat::SLEEPER,
                        *tie.clone().add_scaled_vector(normal, -1.24),
                        *tie.add_scaled_vector(normal, 1.24),
                        0.07,
                        0x938c81,
                        0.24,
                    );
                }
                for r in [-0.751, 0.751] {
                    let mut u = *p.clone().add_scaled_vector(normal, r);
                    let mut v = *q.clone().add_scaled_vector(normal, r);
                    u.y -= 0.07;
                    v.y -= 0.07;
                    b.rod(Mat::RAIL_WEB, u, v, 0.07, 0x76543c, 0.055);
                    u.y += 0.06;
                    v.y += 0.06;
                    b.rod(Mat::CHROME, u, v, 0.012, 0xcdc6b9, 0.067);
                }
                p.y += 5.5;
                q.y += 5.5;
                b.rod(Mat::STEEL, p, q, 0.018, 0x70523d, 0.);
            }
        }
    }
}
