//! Fittings of the underground stations of Line 2 from City Hall to Wangsimni, on the platforms
//! and in the ticket halls. Places and sizes are estimates unless a photograph
//! is named for them.
use super::line2_halls::{Picture, Side, Upper};
use crate::geom::*;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, wall_light};

/// Pitch of the bays of a platform wall.
const BAY: f64 = 4.7;
/// Height of the tunnel over the rails at these stations, where the light on
/// the walls ends.
const ROOF: f64 = 6.04;
const GREEN: u32 = 0x2f7a3f;
const LIME: u32 = 0x7dbb55;

/// A tiled sheet. `at` turns metres along it, up it and off it into the world.
struct Sheet<'a> {
    b: &'a Batch,
    at: &'a dyn Fn(f64, f64, f64) -> Vector3,
    /// Brightness at a place along it and a height.
    light: &'a dyn Fn(f64, f64) -> f64,
    wall: Wall,
}
impl Sheet<'_> {
    /// Corners are `[along, up, off]`. `across` is the axis the courses are cut by.
    fn quad(&self, p: [[f64; 3]; 4], across: usize, color: u32, shade: f64) {
        let pitch = self.wall.pitch();
        let middle = |i: usize| p.iter().map(|q| q[i]).sum::<f64>() / 4.;
        let tone = *Color::of(color).multiply_scalar((self.light)(middle(0), middle(1)) * shade);
        let [q, r, s, t] = p.map(|q| ((self.at)(q[0], q[1], q[2]), [q[1] / pitch, q[across] / pitch]));
        // Both sides, as the reader may come from either.
        self.b.quad_uv(self.wall.material(), [q, r, s, t], tone);
        self.b.quad_uv(self.wall.material(), [t, s, r, q], tone);
    }
    fn flat(&self, p: [[f64; 2]; 4], off: f64, color: u32) {
        self.quad(p.map(|[u, h]| [u, h, off]), 0, color, 1.);
    }
    fn rect(&self, [l, r]: [f64; 2], [low, high]: [f64; 2], off: f64, color: u32) {
        if r - l > 0.01 && high - low > 0.01 {
            self.flat([[l, low], [r, low], [r, high], [l, high]], off, color);
        }
    }
}

/// Offsets from the stopping place of the joints between two bays, without
/// those beside a route map, those by the stairs and the two with a locker.
/// `lone` leaves out the joints beside a name board as well.
fn joints(side: &Side, lone: bool) -> Vec<f64> {
    let end = js::floor((side.half - 3.) / BAY);
    let label = |n: f64| n == 0. || (n + end) % 3. == 1.;
    let map = |n: f64| !label(n) && (n + end) % 5. == 2.;
    let poster = |n: f64| !label(n) && !map(n);
    let all: Vec<f64> = js::range(-end, end).collect();
    let locker = |near: f64| {
        let mut best = near;
        let mut least = f64::INFINITY;
        for &n in all.iter().filter(|n| poster(**n) && poster(**n + 1.)) {
            let o = (n + 0.5) * BAY;
            if js::abs(o - near) < least {
                (best, least) = (o, js::abs(o - near));
            }
        }
        best
    };
    let taken = [locker(-25.85), locker(30.55)];
    let free = |n: f64| {
        let o = (n + 0.5) * BAY;
        let d = side.centre + o;
        !map(n) && !map(n + 1.)
            && !(lone && (label(n) || label(n + 1.)))
            && !(-14.4..4.2).contains(&o)
            && taken.iter().all(|t| js::abs(o - t) > 1.)
            && d > side.a + 1.6 && d < side.z - 1.6
    };
    all.iter().copied().filter(|n| free(*n)).map(|n| (n + 0.5) * BAY).collect()
}
/// The light on the wall behind, by the distance along the line and the height
/// over the platform.
fn wall_glow(b: &Batch, side: &Side, d: f64, h: f64) -> f64 {
    let at = wall_light(&b.course.line.code, ROOF);
    let y = side.floor + h;
    let i = (1..at.len()).find(|&i| y <= at[i].0).unwrap_or(at.len() - 1);
    let ((p, k), (q, l)) = (at[i - 1], at[i]);
    let pool = js::pow(js::cos((d - side.centre) * PI / 5.8), 2.);
    (k + (l - k) * js::min(1., js::max(0., (y - p) / (q - p)))) * (0.91 + (0.35 + 0.5 * pool) * 0.39)
}

pub fn platform(b: &Batch, id: &str, side: &Side) {
    match id {
        "202" => {
            slopes(b, side);
            steel_piers(b, side);
        }
        "206" => broad_piers(b, side),
        _ => {}
    }
}
/// Behind the name boards of Euljiro 1-ga a dark and a pale green stripe run
/// down to the right, from the upper band to the lower one (2732, 28258).
fn slopes(b: &Batch, side: &Side) {
    let &Side { x, sign, floor, .. } = side;
    let sheet = Sheet { b, at: &|d, h, out| b.coord(d, x + sign * out, floor + h), light: &|d, h| wall_glow(b, side, d, h), wall: Wall::Square };
    let foot = b.coord(side.centre, x, 0.);
    let (east, front) = (b.coord(side.centre + 1., x, 0.) - foot, b.coord(side.centre, x + sign, 0.) - foot);
    // Whether the reader's right hand points along the line.
    let right = if v3(0., 1., 0.).cross(front).dot(east) > 0. { 1. } else { -1. };
    let (low, high) = (0.6, 2.2);
    for d in side.boards.iter().filter(|d| **d > side.a + 2.6 && **d < side.z - 2.6) {
        for (from, wide, color) in [(-1.5, 0.6, GREEN), (-1.9, 0.4, LIME)] {
            // Lifts follow the falloff of the lamps.
            for j in js::range(0., 4.) {
                let [u, v] = [j, j + 1.].map(|j| low + (high - low) * j / 4.);
                let at = |h: f64, o: f64| [d + right * (from + high - h + o), h];
                sheet.flat([at(u, 0.), at(u, wide), at(v, wide), at(v, 0.)], 0.0195, color);
            }
        }
    }
}
/// Piers in fluted steel stand along the walls of Euljiro 1-ga (2629, 25572,
/// 26070).
fn steel_piers(b: &Batch, side: &Side) {
    let &Side { x, sign, floor, ceiling, centre, .. } = side;
    const WIDE: f64 = 0.54;
    const DEEP: f64 = 0.22;
    for o in joints(side, false) {
        let d = centre + o;
        b.box_(Mat::STEEL, d, x + sign * DEEP / 2., floor + ceiling / 2., DEEP, ceiling, WIDE, 0xa3a7a8);
        b.box_(Mat::BASE, d, x + sign * (DEEP + 0.012) / 2., floor + 0.06, DEEP + 0.012, 0.12, WIDE + 0.024, 0x2a2829);
        for k in js::range(1., 8.) {
            b.box_(Mat::BASE, d + (k / 8. - 0.5) * WIDE, x + sign * (DEEP + 0.001), floor + ceiling / 2. + 0.06, 0.006, ceiling - 0.12, 0.012, 0x54585a);
        }
    }
}
/// Broad piers in cream panels at Sindang, whose upper corners slope out to the
/// ceiling (248, 25344, 26694). The real ones stand free of the wall, with a
/// passage behind them.
fn broad_piers(b: &Batch, side: &Side) {
    let &Side { x, sign, floor, ceiling, centre, .. } = side;
    const HALF_WIDE: f64 = 0.6;
    const DEEP: f64 = 0.42;
    const CREAM: u32 = 0xe9dfc6;
    /// Where the corners start and how far they reach.
    const SPRING: f64 = 2.6;
    const REACH: f64 = 0.55;
    for o in joints(side, true) {
        let d = centre + o;
        let sheet = Sheet { b, at: &|u, h, out| b.coord(d + u, x + sign * out, floor + h), light: &|u, h| wall_glow(b, side, d + u, h), wall: Wall::Panel };
        for [low, high] in [[0.12, 1.2], [1.2, SPRING], [SPRING, ceiling]] {
            sheet.rect([-HALF_WIDE, HALF_WIDE], [low, high], DEEP, CREAM);
            for s in [-1., 1.].into_iter().filter(|_| high <= SPRING) {
                let u = s * HALF_WIDE;
                sheet.quad([[u, low, 0.], [u, low, DEEP], [u, high, DEEP], [u, high, 0.]], 2, CREAM, 0.82);
            }
        }
        for s in [-1., 1.] {
            let (u, v) = (s * HALF_WIDE, s * (HALF_WIDE + REACH));
            sheet.flat([[u, SPRING], [v, ceiling], [v, ceiling], [u, ceiling]], DEEP, CREAM);
            sheet.quad([[u, SPRING, 0.], [u, SPRING, DEEP], [v, ceiling, DEEP], [v, ceiling, 0.]], 2, CREAM, 0.7);
        }
        b.box_(Mat::BASE, d, x + sign * (DEEP + 0.01) / 2., floor + 0.06, DEEP + 0.01, 0.12, HALF_WIDE * 2. + 0.02, 0x2a2829);
    }
}

pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    let &Hall { y, a, left, right, doors, .. } = upper.hall;
    if doors {
        return;
    }
    let high = upper.top - y;
    let mid = (left + right) / 2.;
    // The wall behind the stairs, in its own tiles.
    let at = |x: f64, h: f64, out: f64| b.coord(a + out, x, y + h);
    let light = |_: f64, h: f64| 0.82 + 0.18 * js::min(1., h / 1.2);
    let sheet = |wall: Wall| Sheet { b, at: &at, light: &light, wall };
    // The wall itself, and what lies on it.
    let (skin, over, front) = (0.016, 0.02, 0.024);
    match id {
        "202" => {
            let sheet = sheet(Wall::Square);
            sheet.rect([left, right], [0.13, high], skin, 0xe6e2da);
            sheet.rect([left, right], [1., 1.2], over, 0x6aa648);
            sheet.rect([left, right], [1.2, 1.4], over, GREEN);
            // Short slanting bars in blue and green (31649). Their order is our own.
            let count = js::min(9., js::floor((right - left - 1.6) / 0.6));
            for k in js::range(0., count) {
                let i = k as usize;
                let (foot, tall) = (1.6 + 0.2 * (i * 2 % 3) as f64, 0.35 + 0.25 * (i % 3) as f64);
                let lean = if i / 3 % 2 == 0 { tall } else { -tall };
                let u = mid + (k - (count - 1.) / 2.) * 0.6 - lean / 2.;
                let head = js::min(high - 0.05, foot + tall);
                let color = [0x4f93b5, 0x5aa79a, 0x2f6f9f][i * 2 % 3];
                sheet.flat([[u - 0.09, foot], [u + 0.09, foot], [u + lean + 0.09, head], [u + lean - 0.09, head]], front, color);
            }
        }
        // Blue and pale blocks below a stepped green line (29691, 31642).
        "203" => {
            let sheet = sheet(Wall::Brick);
            sheet.rect([left, right], [0.13, high], skin, 0xe6d7b9);
            const WIDE: f64 = 0.6;
            const TALL: f64 = 0.3;
            const ROWS: [f64; 16] = [8., 8., 8., 7., 7., 6., 6., 5., 5., 5., 4., 4., 3., 3., 2., 2.];
            let count = js::min(16., js::floor((right - left - 0.4) / WIDE)) as usize;
            for (i, rows) in ROWS.into_iter().enumerate().take(count) {
                let l = left + 0.2 + i as f64 * WIDE;
                for j in js::range(0., rows) {
                    let low = 0.2 + j * TALL;
                    let color = if (i + j as usize) % 2 == 0 { 0x6f9cc0 } else { 0xc9d4da };
                    sheet.rect([l, l + WIDE], [low, js::min(high, low + TALL)], over, color);
                }
                let top = 0.2 + rows * TALL;
                sheet.rect([l, l + WIDE], [top, js::min(high, top + 0.1)], over, 0x4f9a72);
                // The line steps down to the next file.
                let next = ROWS.get(i + 1).filter(|_| i + 1 < count).map_or(0.2, |rows| 0.3 + rows * TALL);
                sheet.rect([l + WIDE - 0.1, l + WIDE], [next, top], front, 0x4f9a72);
            }
        }
        // A wedge and a fret in terracotta on cream bricks (32830, 32831).
        "204" => {
            const CLAY: u32 = 0xb5603c;
            let sheet = sheet(Wall::Brick);
            sheet.rect([left, right], [0.13, high], skin, 0xe0d8c4);
            if right - left < 5.4 {
                return;
            }
            sheet.flat([[mid - 0.5, 0.8], [mid - 0.5, 0.8], [mid - 0.5, high], [mid - 2.5, high]], over, CLAY);
            let (u, h) = (mid + 1., (0.5 + high) / 2.);
            let tall = high - 0.7;
            // Nested lines, open in turn at the top and the foot.
            for (j, k) in [0.5, 0.36, 0.22, 0.08].into_iter().enumerate() {
                let (w, v, t) = (2.2 * k, tall * k, 0.05);
                let up = if j % 2 == 0 { 1. } else { -1. };
                for s in [-1., 1.] {
                    sheet.rect([u + s * w - t, u + s * w + t], [h - v, h + v], over, CLAY);
                }
                sheet.rect([u - w, u + w], [h + up * v - t, h + up * v + t], front, CLAY);
                sheet.rect([u - w, u - w * 0.3], [h - up * v - t, h - up * v + t], front, CLAY);
            }
        }
        // The brown strips of the side walls go on behind the stairs (40200, 40202).
        "205" => {
            let picture = Picture { b, at: &|x, h| b.coord(a + 0.018, x, y + h) };
            for s in [-1., 1.] {
                let x = mid + s * (right - left) / 4.;
                picture.rect([x - 0.15, x + 0.15], [0.14, high], 0x5f3a2c);
            }
        }
        _ => {}
    }
}
