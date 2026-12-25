//! Fittings of the underground stations of Line 2 from Seocho to Sillim, on the platforms
//! and in the ticket halls. Places and sizes are estimates unless a photograph
//! is named for them.
use super::line2_halls::{Picture, Side, Upper};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::way::gap_at;

/// Length of one bay of the platform wall.
const BAY: f64 = 4.7;
/// Pale green bars in the ceilings of Sadang.
const BAR: u32 = 0xb4c8ac;

pub fn platform(b: &Batch, id: &str, side: &Side) {
    match id {
        "224" => {
            for d in joints(side) {
                let off = d - side.centre;
                if js::abs(off) < 25. {
                    pastel_pier(b, d, side);
                } else if off > 60. && off < 75. {
                    purifier(b, [d, side.x + side.sign * 0.33, side.floor], side.sign);
                }
            }
        }
        "225" => {
            if let Some(d) = open_bay(side, b.course.dir) {
                info_wall(b, d, side.x, side.sign, side.floor);
            }
        }
        "226" => {
            platform_bars(b, side);
            for d in joints(side).into_iter().filter(|d| js::abs(d - side.centre) < 25. && *d < side.centre) {
                purifier(b, [d, side.x + side.sign * 0.33, side.floor], side.sign);
            }
        }
        _ => {}
    }
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    let &Upper { hall, top, bare, .. } = upper;
    let &Hall { y, a, z, gate, left, right, .. } = hall;
    if hall.doors || hall.windows.is_some() {
        return;
    }
    let back = Picture { b, at: &|x, h| b.coord(a + 0.018, x, y + h) };
    match id {
        "224" => pastel_waves(&back, [left + 0.05, right - 0.05], top - y),
        // Bars on both sides of every row of lamps (31217, 41878).
        "226" => {
            let sky = Picture { b, at: &|d, x| b.coord(d, x, top - 0.006) };
            for k in js::range_to(-js::floor((gate - a - 1.) / 3.), js::floor((z - gate - 1.) / 3.)) {
                for o in [-0.34, 0.34] {
                    bar(&sky, gate + k * 3. + o, [left, right], 2.);
                }
            }
        }
        "227" => garden_panel(b, &back, hall),
        // Beside the way out (28336), past the network map on the same wall.
        "228" => {
            let d = gate + 13.9;
            if d + 2.4 < z && bare(d, 1.9, 0) {
                info_wall(b, d, left, 1., y);
            }
        }
        _ => {}
    }
}

/// Things on an island, called once for every column of the middle row that
/// stands clear of the stairs. `i` is its number from the start of the platform
/// and `count` that of the column at the middle, `d` and `x` its place. Benches,
/// machines and maps stand after other columns than those chosen here.
pub fn island(b: &Batch, id: &str, [i, count]: [f64; 2], [d, x, floor]: [f64; 3]) {
    let taken = |i: f64| i % 3. == 1. || i % 5. == 0. || i % 4. == 2.;
    // The first free one from the seventh on, on either side of the middle.
    let way = if i < count { -1. } else { 1. };
    let chosen = js::range(7., 12.).map(|k| count + way * k).find(|i| !taken(*i));
    if b.course.line.code != "K2" || chosen != Some(i) {
        return;
    }
    match id {
        "228" if i > count => kiosk(b, d + 3.1, x, floor),
        // Against the column (29960, 747).
        "229" | "230" => purifier(b, [d + 0.86, x, floor], if i > count { 1. } else { -1. }),
        _ => {}
    }
}

/// Number of the first bay of the wall, counted from the middle.
fn first_bay(side: &Side) -> f64 {
    js::floor((side.half - 3.) / BAY)
}
/// Joints between two bays without a name board. Every third bay has one, and
/// so does the middle. The large map fills its bay to the joint.
fn joints(side: &Side) -> Vec<f64> {
    let end = first_bay(side);
    js::range(0., 2. * end)
        .filter(|i| i % 3. == 2. && i % 10. != 2. && (i + 1.) % 10. != 2.)
        .map(|i| side.centre + (i - end + 0.5) * BAY)
        .filter(|d| {
            let off = d - side.centre;
            let clear = side.boards.iter().all(|at| js::abs(at - d) > 3.);
            clear && (off < -11. || off > 3.) && *d > side.a + 1. && *d < side.z - 1.
        })
        .collect()
}
/// A bay without posters or a map, clear of the benches, the stairs and the
/// brick on the wall of Bangbae.
fn open_bay(side: &Side, dir: f64) -> Option<f64> {
    let end = first_bay(side);
    js::range(0., 2. * end)
        .filter(|i| i % 10. == 7. && i % 3. != 1.)
        .map(|i| (i - end) * BAY)
        .find(|&off| {
            let brick = (off * dir - BAY) / 14.1;
            let bench = [18.8, 37.6].iter().any(|at| js::abs(js::abs(off) - at) < 2.9);
            let d = side.centre + off;
            (14. ..45.).contains(&js::abs(off)) && !bench && js::abs(brick - js::round(brick)) * 14.1 > 2.5 && d - 2. > side.a && d + 2. < side.z
        })
        .map(|off| side.centre + off)
}

/// A pier in front of the wall of Seocho in narrow stripes, each tier shifted
/// against the one below (28762, 27811, 11).
fn pastel_pier(b: &Batch, d: f64, side: &Side) {
    const HALF_WIDTH: f64 = 0.65;
    const DEPTH: f64 = 0.5;
    const TONES: [u32; 9] = [0x9b9186, 0xc3b8a9, 0x8b8178, 0xbdb765, 0x9b9186, 0xb98f8c, 0xc3b8a9, 0x8b8178, 0xaaa094];
    let &Side { x, sign, floor, ceiling, .. } = side;
    b.box_(Mat::PAINT, d, x + sign * DEPTH / 2., floor + ceiling / 2., DEPTH - 0.01, ceiling, HALF_WIDTH * 2. - 0.01, 0x9b9186);
    b.box_(Mat::BASE, d, x + sign * (DEPTH + 0.01) / 2., floor + 0.07, DEPTH + 0.01, 0.14, HALF_WIDTH * 2. + 0.02, 0x2a2829);
    let tiers = [0.14, ceiling * 0.36, ceiling * 0.7, ceiling];
    let stripes = |p: &Picture, [from, to]: [f64; 2], turn: usize| {
        let n = js::round((to - from) / 0.1);
        let wide = (to - from) / n;
        for (j, tier) in tiers.windows(2).enumerate() {
            for i in js::range(0., n) {
                let l = from + i * wide;
                p.rect([l, l + wide], [tier[0], tier[1]], TONES[(i as usize * 2 + j * 4 + turn) % 9]);
            }
        }
    };
    let front = Picture { b, at: &|u, h| b.coord(d + u, x + sign * DEPTH, floor + h) };
    stripes(&front, [-HALF_WIDTH, HALF_WIDTH], 0);
    for (turn, e) in [(3, -HALF_WIDTH), (5, HALF_WIDTH)] {
        let flank = Picture { b, at: &|u, h| b.coord(d + e, x + sign * u, floor + h) };
        stripes(&flank, [0.02, DEPTH], turn);
    }
}

/// Broad pastel waves on a wall of the hall at Seocho (32177, 38840). Their
/// course is our own.
fn pastel_waves(p: &Picture, [left, right]: [f64; 2], high: f64) {
    const TONES: [u32; 7] = [0xb9b8b5, 0xd9d3a0, 0xd8b3ae, 0xe6e2da, 0xcfa9b4, 0xdcd68a, 0xc4bccb];
    let n = js::ceil((right - left) / 0.3);
    // Lower edge of a layer at `u`. The first lies on the skirting.
    let edge = |k: usize, u: f64| {
        let t = k as f64;
        if k == 0 {
            return 0.14;
        }
        let swell = js::sin(u * (0.5 + 0.06 * t) + t * 1.9) * 0.26 + js::sin(u * 1.1 + t * 0.8) * 0.09;
        js::min(high - 0.02, js::max(0.14, 0.14 + (high - 0.3) * t / 7. + swell))
    };
    for i in js::range(0., n) {
        let (l, r) = (left + (right - left) * i / n, left + (right - left) * (i + 1.) / n);
        let mut low = [0.14, 0.14];
        for (k, &color) in TONES.iter().enumerate() {
            let next = if k + 1 < TONES.len() { [edge(k + 1, l), edge(k + 1, r)] } else { [high; 2] };
            // A wave never dips below the one under it.
            let next = [js::max(low[0], next[0]), js::max(low[1], next[1])];
            if next[0] - low[0] > 0.002 || next[1] - low[1] > 0.002 {
                p.quad([[l, low[0]], [r, low[1]], [r, next[1]], [l, next[0]]], color, 1.);
            }
            low = next;
        }
    }
}

fn bar(sky: &Picture, d: f64, [left, right]: [f64; 2], light: f64) {
    sky.quad([[d - 0.05, left], [d + 0.05, left], [d + 0.05, right], [d - 0.05, right]], BAR, light);
}
/// Pale green bars across the platform of Sadang on both sides of every lamp
/// (31219, 41881, 41882, 4890). They end before the lamps along the doors.
fn platform_bars(b: &Batch, side: &Side) {
    let &Side { a, z, x, sign, floor, ceiling, centre, .. } = side;
    let Some(st) = b.course.stations.iter().find(|st| js::abs(st.d - centre) < 0.5) else { return };
    let depth = if sign > 0. { -x } else { x - gap_at(&b.course, centre) } - st.edge;
    let sky = Picture { b, at: &|d, x| b.coord(d, x, floor + ceiling - 0.014) };
    const PITCH: f64 = 2.8;
    for k in js::range_to(js::ceil((a - centre) / PITCH), js::floor((z - centre) / PITCH)) {
        for o in [-0.3, 0.3] {
            let d = centre + k * PITCH + o;
            // The stairs climb through the ceiling along the wall.
            let from = if d > centre - 10.4 && d < centre + 1.5 { 3.6 } else { 0.02 };
            if d > a + 0.1 && d < z - 0.1 && depth - 1.1 - from > 0.3 {
                bar(&sky, d, [x + sign * from, x + sign * (depth - 1.1)], 1.5);
            }
        }
    }
}

/// A green glass panel in five panes over a low wooden fence (37752).
fn garden_panel(b: &Batch, back: &Picture, hall: &Hall) {
    const WOOD: u32 = 0x4b3a33;
    let &Hall { y, a, left, right, .. } = hall;
    let mid = (left + right) / 2.;
    let half = js::min(2.75, (right - left) / 2. - 0.4);
    back.rect([mid - half - 0.05, mid + half + 0.05], [1.2, 2.2], 0x8d9694);
    let wide = half * 2. / 5.;
    for i in js::range(0., 5.) {
        let l = mid - half + i * wide;
        // Set off from the frame.
        let pane = Picture { b, at: &|x, h| b.coord(a + 0.024, x, y + h) };
        pane.rect([l + 0.012, l + wide - 0.012], [1.25, 2.15], if i % 2. == 0. { 0x1f7266 } else { 0x23796c });
    }
    let d = a + 0.55;
    for h in [0.3, 0.62] {
        b.box_(Mat::PAINT, d, mid, y + h, half * 2., 0.07, 0.05, WOOD);
    }
    let n = js::round(half * 2. / 0.28);
    for i in js::range_to(0., n) {
        let x = mid - half + half * 2. * i / n;
        let post = i % 5. == 0.;
        let (tall, thick) = if post { (0.82, 0.11) } else { (0.62, 0.045) };
        b.box_(Mat::PAINT, d, x, y + tall / 2., thick, tall, thick, WOOD);
    }
}

/// A dark case with screens along a wall, with a yellow corner (18749, 28336).
/// The screens show plain fields only.
fn info_wall(b: &Batch, d: f64, x: f64, s: f64, y: f64) {
    let yaw = s * HALF;
    b.box_(Mat::PAINT, d, x + s * 0.1, y + 1.17, 0.2, 2.1, 3.5, 0x34383c);
    b.box_(Mat::PAINT, d + 1.67, x + s * 0.105, y + 2.08, 0.214, 0.3, 0.18, 0xe0a81e);
    let out = x + s * 0.206;
    b.face(Mat::RUBBER, d, out, y + 1.42, 3.1, 0.98, yaw, 0x14171a, 0.);
    let glow = x + s * 0.21;
    b.face(Mat::LIGHT, d + 0.55, glow, y + 1.42, 1.86, 0.9, yaw, 0xa9c4c8, 0.);
    for (at, color) in [(-1.32, 0x3d5561), (-0.8, 0x56707a)] {
        b.face(Mat::LIGHT, d + at, glow, y + 1.42, 0.46, 0.9, yaw, color, 0.);
    }
    for at in [-1., 0.9] {
        b.face(Mat::LIGHT, d + at, glow, y + 2.06, 1.1, 0.16, yaw, 0x3f9f97, 0.);
    }
    // Louvres along the foot.
    for i in js::range(0., 5.) {
        b.box_(Mat::BASE, d, x + s * 0.2, y + 0.3 + i * 0.09, 0.02, 0.03, 3.2, 0x1b1d1f);
    }
}

/// A tall pale cabinet that cleans the air, with a grille below. It faces the
/// side `s` (3150, 5605, 29960, 747).
fn purifier(b: &Batch, [d, x, floor]: [f64; 3], s: f64) {
    b.box_(Mat::PAINT, d, x, floor + 0.96, 0.46, 1.86, 0.58, 0xd2d4d3);
    b.box_(Mat::RUBBER, d, x, floor + 0.02, 0.42, 0.04, 0.54, 0x2b2d2f);
    let front = x + s * 0.232;
    b.box_(Mat::BASE, d, front, floor + 0.55, 0.008, 0.86, 0.48, 0x9b9e9e);
    for i in js::range(0., 9.) {
        b.box_(Mat::BASE, d, front + s * 0.004, floor + 0.17 + i * 0.095, 0.008, 0.03, 0.46, 0xc6c9c8);
    }
    for h in [1.08, 1.6] {
        b.box_(Mat::BASE, d, front, floor + h, 0.006, 0.01, 0.56, 0x8a8d8d);
    }
    b.box_(Mat::RUBBER, d, front, floor + 1.72, 0.008, 0.07, 0.16, 0x25282b);
}

/// A dark case with eight sides, screens on four of them and yellow corners
/// under its head (773).
fn kiosk(b: &Batch, d: f64, x: f64, floor: f64) {
    const R: f64 = 0.62;
    b.octagon(Mat::PAINT, d, x, floor + 1.05, R, 2.1, 0x3a3e42);
    b.octagon(Mat::BASE, d, x, floor + 0.05, R + 0.03, 0.1, 0x212427);
    for i in js::range(0., 4.) {
        let t = i * HALF;
        let at = |r: f64| (d + js::cos(t) * r, x + js::sin(t) * r);
        // A face looks back along the track at PI / 2 more than its angle.
        let yaw = if i == 0. { PI } else if i == 2. { 0. } else { js::sin(t) * HALF };
        let (p, q) = at(R + 0.006);
        b.face(Mat::RUBBER, p, q, floor + 1.18, 0.44, 1.3, yaw, 0x15181b, 0.);
        let (p, q) = at(R + 0.012);
        for h in [0.78, 1.18, 1.58] {
            b.face(Mat::LIGHT, p, q, floor + h, 0.38, 0.34, yaw, 0x5fa9cf, 0.);
        }
    }
    b.octagon(Mat::PAINT, d, x, floor + 2.04, R + 0.008, 0.12, 0xd9a21d);
    b.octagon(Mat::PAINT, d, x, floor + 2.12, R + 0.01, 0.05, 0x2b2e31);
    b.face(Mat::SHADOW, d, x, floor + 0.024, 2., 2., 0., WHITE, -HALF);
}
