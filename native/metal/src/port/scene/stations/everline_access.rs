//! src/scene/stations/everline-access.ts
use super::forecourt::street;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::verge::verge_land;

/// Street stairs, covered bridges, lift towers and name pylons outside the
/// EverLine halls. Shapes and colours follow photographs of each exit.
/// Positions follow the entrance nodes, steps and footbridges of
/// OpenStreetMap where they are mapped. Widths and heights are estimated.
const FRAME: u32 = 0xaaa9a3;
const ROOF: u32 = 0x8e897f;
const TAN: u32 = 0xc4b495;
const RAIL: u32 = 0xb9bcba;
const PANE: u32 = 0x9fc4c0;
pub struct Access {
    /// Centre of the bridge along the line, from the station centre towards Everland.
    pub at: f64,
    /// 1 is the side of the second track for a train bound for Everland.
    pub side: f64,
    /// Length of the bridge from the wall to the middle of the stairs.
    pub reach: f64,
    /// Direction of the way down along the line. 1 faces Everland.
    pub run: f64,
    /// Lift tower at the end of the bridge.
    pub lift: bool,
    /// Second flight down the opposite way.
    pub twin: bool,
    /// Half the length of the deck along the line.
    pub deck: Option<f64>,
}
const fn way(at: f64, side: f64, reach: f64, run: f64) -> Access {
    Access { at, side, reach, run, lift: false, twin: false, deck: None }
}
/// Offsets come from the map. Reach is the distance to the mapped stairs.
/// Gojin leaves by the end tower and Giheung through the Bundang Line passage.
pub fn accesses(code: &str) -> &'static [Access] {
    match code {
        "Y111" => const { &[
            Access { lift: true, twin: true, deck: Some(7.7), ..way(-4.6, 1., 4.2, -1.) },
            Access { deck: Some(8.), ..way(8., -1., 4.2, 1.) },
        ] },
        "Y112" => const { &[Access { lift: true, ..way(-6., 1., 7.4, 1.) }, Access { twin: true, ..way(-5.3, -1., 20., -1.) }] },
        "Y113" => const { &[Access { lift: true, ..way(-3.4, 1., 11.6, 1.) }, way(-4., -1., 3.2, -1.), way(12., -1., 3.2, 1.)] },
        "Y114" => const { &[Access { lift: true, twin: true, ..way(-6., 1., 3.4, 1.) }, Access { lift: true, ..way(0., -1., 3.2, 1.) }] },
        "Y115" => const { &[way(6., -1., 3.2, 1.)] },
        "Y116" => const { &[Access { lift: true, ..way(-10., 1., 17., -1.) }, way(13., -1., 11., 1.)] },
        "Y117" => const { &[Access { lift: true, ..way(-12., -1., 3.4, -1.) }] },
        "Y118" => const { &[Access { lift: true, ..way(-3., 1., 4.4, -1.) }, way(19., 1., 4.4, 1.)] },
        "Y119" => const { &[way(-13., 1., 4.2, -1.), Access { lift: true, ..way(18., 1., 4.2, 1.) }] },
        "Y120" => const { &[Access { lift: true, ..way(-8., 1., 5.6, -1.) }, way(7., 1., 6.6, 1.), way(-17., -1., 4.2, -1.)] },
        "Y122" => const { &[Access { lift: true, ..way(-6., -1., 3.2, -1.) }] },
        "Y123" => const { &[Access { lift: true, ..way(-19., -1., 3.2, -1.) }, way(4., -1., 3.2, 1.)] },
        "Y124" => const { &[Access { lift: true, twin: true, ..way(0., 1., 4.4, -1.) }, Access { lift: true, ..way(6.4, -1., 75., -1.) }] },
        _ => const { &[] },
    }
}

/// Flight along the line from (d,y) down to the pavement. Returns its foot.
pub fn covered_stairs(b: &Batch, d: f64, x: f64, y: f64, run: f64, width: f64, canopy: u32) -> f64 {
    let pitch = 0.17 / 0.3;
    let guess = street(b, d + run * (y + 9.) / pitch, x);
    let drop = y - guess;
    if drop < 0.6 {
        return d;
    }
    let n = js::ceil(drop / 0.17);
    let rise = drop / n;
    let split = if n > 16. { js::ceil(n / 2.) } else { n };
    let land = if split < n { 1.5 } else { 0. };
    let at = |i: f64| d + run * (i * 0.3 + (if i > split { land } else { 0. }));
    for i in js::range_to(1., n) {
        b.box_(Mat::GRANITE, at(i - 0.5), x, y - i * rise + rise / 2. - 0.09, width - 0.24, 0.18, 0.3, 0x8f8d88);
    }
    if land != 0. {
        b.box_(Mat::GRANITE, at(split) + run * land / 2., x, y - split * rise - 0.12, width - 0.24, 0.24, land, 0x9c9a94);
    }
    // Straight pieces of the slope: upper flight, landing, lower flight.
    let end = at(n);
    let mut parts = vec![[d, y, at(split), y - split * rise]];
    if land != 0. {
        parts.extend([
            [at(split), y - split * rise, at(split) + run * land, y - split * rise],
            [at(split) + run * land, y - split * rise, end, guess],
        ]);
    }
    let slope = |key: Mat, points: &[ProfilePoint], color: u32| {
        for &[u, p, v, q] in &parts {
            let a = js::min(u, v);
            let z = js::max(u, v);
            b.sweep_with(
                key,
                a,
                z,
                points,
                color,
                1.4,
                30.,
                Sweep { height: Some(&|e, _x, h| h + p + (q - p) * (e - u) / (v - u)), ..Sweep::default() },
            );
        }
    };
    let half = width / 2.;
    for s in [-1., 1.] {
        let q = x + s * half;
        slope(Mat::BASE, &[P(q, -0.42), P(q, 0.16), P(q - s * 0.13, 0.16), P(q - s * 0.13, -0.42)], 0xaaa69c);
        slope(Mat::STEEL, &[P(q - s * 0.06, 1.02), P(q - s * 0.06, 1.09), P(q - s * 0.12, 1.09)], RAIL);
        slope(Mat::STEEL, &[P(q - s * 0.06, 0.6), P(q - s * 0.06, 0.65)], RAIL);
        slope(Mat::PAINT, &[P(q + s * 0.22, 2.42), P(q + s * 0.22, 2.72), P(q + s * 0.02, 2.72)], FRAME);
        slope(Mat::BASE, &[P(q + s * 0.22, 2.72), P(x + s * 0.42, 2.86)], canopy);
        for k in [0.3, 0.62] {
            slope(
                Mat::BASE,
                &[
                    P(q + s * (0.22 - k * half), 2.77 + k * 0.09),
                    P(q + s * (0.18 - k * half), 2.84 + k * 0.09),
                    P(q + s * (0.14 - k * half), 2.77 + k * 0.09),
                ],
                canopy,
            );
        }
    }
    slope(Mat::GLASS, &[P(x - 0.42, 2.86), P(x + 0.42, 2.86)], 0xc3dbe0);
    slope(Mat::BASE, &[P(x - half - 0.2, 2.42), P(x + half + 0.2, 2.42)], 0x8c877e);
    // Flat canopy over the first steps from the street.
    let lip = guess + 2.62;
    b.box_(Mat::BASE, end + run * 0.75, x, lip + 0.17, width + 0.62, 0.42, 1.9, 0x9a958b);
    for s in [-1., 1.] {
        b.pole(Mat::PAINT, end + run * 1.35, x + s * (half + 0.06), guess + 1.3, 0.06, 2.62, FRAME);
    }
    for &[u, p, v, q] in &parts {
        let m = js::max(1., js::round(js::abs(v - u) / 2.3));
        for i in js::range(0., m) {
            let t = (i + 0.5) / m;
            let e = u + (v - u) * t;
            let h = p + (q - p) * t;
            for s in [-1., 1.] {
                b.box_(Mat::PAINT, e, x + s * (half - 0.02), h + 1.25, 0.08, 2.6, 0.08, FRAME);
            }
            if t > 0. {
                for s in [-1., 1.] {
                    for g in [-0.25, 0.25] {
                        b.box_(Mat::STEEL, e + (v - u) * g / m, x + s * (half - 0.06), h + (q - p) * g / m + 0.58, 0.035, 0.9, 0.035, RAIL);
                    }
                }
            }
        }
    }
    // Column pair beneath the landing or the top of the flight.
    let site = if land != 0. { at(split) + run * land / 2. } else { d + run * 0.6 };
    let top = if land != 0. { y - split * rise - 0.24 } else { y - 0.5 };
    let foot = street(b, site, x);
    if top - foot > 1. {
        b.box_(Mat::CEMENT, site, x, (top + foot) / 2. - 0.2, 1.1, top - foot + 0.4, 0.6, 0xb3afa6);
    }
    b.box_(Mat::GRANITE, end + run * 0.65, x, guess - 0.14, width + 0.5, 0.32, 1.6, 0xaaa8a1);
    b.box_(Mat::BUMPS, end + run * 1.2, x, guess + 0.032, width - 0.4, 0.02, 0.45, WHITE);
    end + run * 1.6
}
/// Glass lift tower from the street to the deck at height y.
pub fn lift_tower(b: &Batch, d: f64, x: f64, y: f64, tone: u32, s: f64) {
    let foot = street(b, d, x);
    let top = y + 3.7;
    let h = top - foot;
    let l = 1.16;
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            b.box_(Mat::PAINT, d + u * l, x + v * l, (top + foot) / 2. - 0.15, 0.22, h + 0.3, 0.22, FRAME);
        }
    }
    let mut levels = vec![foot + 2.45];
    if y - foot > 5. {
        levels.push((foot + y + 2.45) / 2.);
    }
    levels.extend([y, y + 2.5, top]);
    for &q in &levels {
        for u in [-1., 1.] {
            b.box_(Mat::PAINT, d + u * l, x, q, 2. * l, 0.2, 0.2, FRAME);
            b.box_(Mat::PAINT, d, x + u * l, q, 0.2, 0.2, 2. * l, FRAME);
        }
    }
    for u in [-1., 1.] {
        b.box_(Mat::GLASS, d + u * l, x, (top + foot) / 2., 2. * l - 0.2, h - 0.2, 0.03, PANE);
        b.box_(Mat::GLASS, d, x + u * l, (top + foot) / 2., 0.03, h - 0.2, 2. * l - 0.2, PANE);
        // Printed band in the station colour above the street doors.
        b.box_(Mat::PAINT, d + u * (l + 0.025), x, foot + 2.75, 2. * l - 0.2, 0.4, 0.02, tone);
        b.box_(Mat::PAINT, d, x + u * (l + 0.025), foot + 2.75, 0.02, 0.4, 2. * l - 0.2, tone);
    }
    b.box_(Mat::STEEL, d, x + s * (l + 0.03), foot + 1.08, 0.05, 2.16, 1.1, 0x8b9190);
    b.box_(Mat::RUBBER, d, x + s * (l + 0.06), foot + 1.08, 0.02, 2.1, 0.03, 0x33383a);
    b.box_(Mat::STEEL, d, x, (foot + top) / 2., 0.9, h - 1., 0.1, 0x7d8485);
    b.box_(Mat::BASE, d, x, top + 0.14, 2. * l + 0.5, 0.16, 2. * l + 0.5, ROOF);
    b.box_(Mat::GRANITE, d, x, foot - 0.1, 2. * l + 0.5, 0.32, 2. * l + 0.5, 0xaaa8a1);
}
/// Upright name board in the station colour on a dark post.
pub fn name_pylon(b: &Batch, key: Option<Mat>, d: f64, x: f64, tone: u32) {
    let y = street(b, d, x);
    b.box_(Mat::PAINT, d, x, y + 0.75, 0.3, 1.9, 0.16, 0x3f4241);
    b.box_(Mat::PAINT, d, x, y + 3.95, 0.72, 4.7, 0.2, tone);
    for o in [-1., 1.] {
        if let Some(key) = key {
            b.face(key, d + o * 0.106, x, y + 3.95, 0.7, 4.67, if o > 0. { PI } else { 0. }, WHITE, 0.);
        }
    }
}
/// Covered bridge out of the hall with stairs, lift and pylon at its end.
#[allow(clippy::too_many_arguments)]
pub fn access(b: &Batch, centre: f64, wall: f64, y: f64, o: &Access, dir: f64, key: Option<Mat>, tone: u32) {
    let s = o.side * dir;
    let run = o.run * dir;
    let at = centre + dir * o.at;
    let end = wall + s * o.reach;
    let far = end + s * 1.55;
    let half = 1.7;
    let deck = o.deck.unwrap_or(half);
    // Dark doorway in the cladding, the deck and its shallow roof.
    b.box_(Mat::RUBBER, at, wall + s * 0.03, y + 1.3, 0.05, 2.6, 2. * half - 0.3, 0x394346);
    b.box_(Mat::GLASS, at, wall + s * 0.08, y + 1.3, 0.02, 2.5, 2. * half - 0.5, PANE);
    let slab = |p: f64, q: f64, long: f64| {
        let m = (p + q) / 2.;
        let w = js::abs(q - p);
        b.box_(Mat::BASE, at, m, y - 0.3, w, 0.56, 2. * long, 0xb0aca2);
        b.box_(Mat::GRANITE, at, m, y - 0.012, w - 0.05, 0.03, 2. * long - 0.1, 0x9d9a94);
        b.box_(Mat::BASE, at, m, y + 2.86, w + 0.1, 0.14, 2. * long + 0.5, ROOF);
        b.box_(Mat::BASE, at, m, y + 2.98, w, 0.12, 1.6, ROOF);
    };
    let post = |d: f64, x: f64| b.box_(Mat::PAINT, d, x, y + 1.4, 0.1, 2.84, 0.1, FRAME);
    // Barrier along the bridge (along=0) or along the line.
    let barrier = |d: f64, x: f64, w: f64, l: f64| {
        b.box_(Mat::GLASS, d, x, y + 0.58, js::max(0.03, w), 0.8, js::max(0.03, l), 0x8fb0a9);
        for h in [0.12, 1.1] {
            b.box_(Mat::STEEL, d, x, y + h, js::max(0.06, w), 0.06, js::max(0.06, l), RAIL);
        }
    };
    let inner = end - s * 1.55;
    let long = s * (inner - wall);
    slab(inner, far, deck);
    if long > 0.3 {
        slab(wall, inner, half);
        let n = js::max(1., js::round(long / 2.6));
        for k in [-1., 1.] {
            barrier(at + k * (half - 0.06), (wall + inner) / 2., long, 0.);
            for i in js::range_to(0., n) {
                post(at + k * (half - 0.06), wall + s * (0.1 + (long - 0.1) * i / n));
            }
        }
    }
    let across = js::max(1., js::round(2. * deck / 2.6));
    for i in js::range_to(0., across) {
        post(at - deck + 0.06 + (2. * deck - 0.12) * i / across, far - s * 0.06);
    }
    barrier(at, far - s * 0.06, 0., 2. * deck - 0.1);
    if deck > half {
        for k in [-1., 1.] {
            barrier(at + k * (deck + half) / 2., inner + s * 0.06, 0., deck - half);
        }
    }
    if !o.twin && !o.lift {
        barrier(at - run * (deck - 0.06), end, 2.7, 0.);
    }
    // Columns under the end of the bridge and at intervals below a long one.
    let land = verge_land(&b.course);
    let under = y - 0.58;
    let support = |x: f64| {
        let foot = street(b, at, x);
        let p = b.coord(at, x, 0.);
        if under - foot < 1. || land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_some_and(|clear| !clear(p.x, p.z, 0.9)) {
            return;
        }
        b.box_(Mat::CEMENT, at, x, (under + foot) / 2. - 0.2, 1.2, under - foot + 0.4, 1.2, 0xb3afa6);
    };
    support(end);

    let mut q = o.reach - 18.;
    while q > 5. {
        support(wall + s * q);
        q -= 18.;
    }
    let bottom = covered_stairs(b, at + run * deck, end, y, run, 2.7, TAN);
    if o.twin {
        covered_stairs(b, at - run * deck, end, y, -run, 2.7, TAN);
    }
    if o.lift {
        if o.twin {
            lift_tower(b, at, far + s * 1.3, y, tone, s);
        } else {
            lift_tower(b, at - run * (deck + 1.28), end, y, tone, s);
        }
    }
    name_pylon(b, key, bottom + run * 0.4, end + s * 2.3, tone);
}
/// Wide granite steps from the plaza to a ground-level hall, as at Chodang.
pub fn plaza_steps(b: &Batch, d: f64, wall: f64, y: f64, s: f64) {
    let guess = street(b, d, wall + s * 7.);
    let n = js::max(1., js::round((y - guess) / 0.16));
    let rise = (y - guess) / n;
    if y - guess < 0.4 || n > 24. {
        return;
    }
    for i in js::range(0., n) {
        let out = 2.6 + (n - 1. - i) * 0.36;
        b.box_(
            Mat::GRANITE,
            d,
            wall + s * out / 2.,
            guess + (i + 0.5) * rise - 0.05,
            out,
            rise + 0.1,
            8.4 + (n - 1. - i) * 0.72,
            if i % 2. != 0. { 0xb9b6ae } else { 0xc3c0b8 },
        );
    }
    b.box_(Mat::RUBBER, d, wall + s * 0.03, y + 1.4, 0.05, 2.8, 6.4, 0x394346);
    b.box_(Mat::GLASS, d, wall + s * 0.08, y + 1.4, 0.02, 2.7, 6.2, PANE);
    for i in js::range_to(0., 4.) {
        b.box_(Mat::PAINT, d - 3.2 + i * 1.6, wall + s * 0.1, y + 1.4, 0.08, 2.8, 0.09, FRAME);
    }
    // Shallow arched canopy on two posts.
    for i in js::range(0., 6.) {
        let u = -3.9 + i * 1.3;
        let h = |q: f64| y + 2.95 + 0.75 * (1. - js::pow(q / 3.9, 2.));
        b.quad(
            Mat::BASE,
            b.coord(d + u, wall, h(u)),
            b.coord(d + u + 1.3, wall, h(u + 1.3)),
            b.coord(d + u + 1.3, wall + s * 2.8, h(u + 1.3)),
            b.coord(d + u, wall + s * 2.8, h(u)),
            0xb5b1a8,
            1.,
        );
    }
    for k in [-1., 1.] {
        b.pole(Mat::PAINT, d + k * 3.6, wall + s * 2.5, y + 1.5, 0.07, 3., FRAME);
    }
}
/// Open steel stairs and a glass lift shaft outside the end of a raised hall,
/// between the platform and the ticket hall. Photographs of Jiseok,
/// Gimnyangjang, Gojin, Bopyeong and Dunjeon show them beside the viaduct.
/// `out` points away from the hall and `s` from the wall towards the track.
#[allow(clippy::too_many_arguments)]
pub fn end_stairs(b: &Batch, end: f64, wall: f64, out: f64, s: f64, f: f64, low: f64, eave: f64, ground: Option<f64>) {
    let x = wall + s * 1.4;
    let d = end + out * 1.75;
    let base = ground.unwrap_or(low);
    let l = 1.08;
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            b.box_(Mat::PAINT, d + u * l, x + v * l, (eave + base) / 2., 0.2, eave - base, 0.2, FRAME);
        }
    }
    for y in [low, (low + f) / 2., f, f + 2.7, eave].into_iter().chain(ground.map(|_| (low + base) / 2.)) {
        for u in [-1., 1.] {
            b.box_(Mat::PAINT, d + u * l, x, y, 2. * l, 0.18, 0.18, FRAME);
            b.box_(Mat::PAINT, d, x + u * l, y, 0.18, 0.18, 2. * l, FRAME);
        }
    }
    for u in [-1., 1.] {
        b.box_(Mat::GLASS, d + u * l, x, (eave + base) / 2., 2. * l - 0.2, eave - base, 0.03, PANE);
        b.box_(Mat::GLASS, d, x + u * l, (eave + base) / 2., 0.03, eave - base, 2. * l - 0.2, PANE);
    }
    b.box_(Mat::BASE, d, x, eave + 0.12, 2. * l + 0.4, 0.14, 2. * l + 0.4, ROOF);
    // Flights turn back on themselves beside each other.
    let near = end + out * 3.3;
    let run = 3.3;
    let n = 4.;
    let h = (f - low) / n;
    let at = |t: f64| near + out * (1. + t * run);
    for i in js::range(0., n) {
        let down = i % 2. == 0.;
        let way = |t: f64| at(if down { t } else { 1. - t });
        let lane = x + if down { 0.62 } else { -0.62 };
        let y = f - i * h;
        let to = y - h;
        for k in js::range(0., 8.) {
            b.box_(Mat::STEEL, way((k + 0.5) / 8.), lane, y - h * (k + 1.) / 8. + 0.02, 1.04, 0.045, 0.34, 0xb4b6b3);
        }
        for o in [-0.55, 0.55] {
            let p = |t: f64, q: f64| b.coord(way(t), lane + o, q);
            b.rod(Mat::PAINT, p(0., y - 0.12), p(1., to - 0.12), 0.1, FRAME, 0.05);
            b.rod(Mat::STEEL, p(0., y + 0.98), p(1., to + 0.98), 0.025, RAIL, 0.);
            b.rod(Mat::STEEL, p(0., y + 0.52), p(1., to + 0.52), 0.018, RAIL, 0.);
        }
        let landing = if down { near + out * (1. + run + 0.5) } else { near + out * 0.5 };
        b.box_(Mat::PAINT, landing, x, to - 0.09, 2.4, 0.18, 1.05, FRAME);
        b.box_(Mat::STEEL, landing + (if down { 1. } else { -1. }) * out * 0.5, x, to + 1., 2.4, 0.05, 0.05, RAIL);
    }
    b.box_(Mat::PAINT, near + out * 0.5, x, f - 0.09, 2.4, 0.18, 1.05, FRAME);
    b.box_(Mat::CEMENT, (near + out * (run + 2.) + end) / 2., x, low - 0.2, 2.7, 0.4, run + 5.3, 0xa9a59b);
    for o in [-1.25, 1.25] {
        for q in [near + out * 0.05, near + out * (run + 1.98)] {
            b.box_(Mat::PAINT, q, x + o, (f + 1. + low) / 2., 0.12, f + 1. - low, 0.12, FRAME);
        }
    }
}

/// Footbridges with bends, from OpenStreetMap: distance along the line towards
/// Everland, and out from the line on the side of the second track. The first
/// distance out is from the wall instead. The last leg comes down to the street.
/// Bopyeong: way 408516807, across the Gyeongan stream to exit 1.
/// Jiseok: way 1307357196, the ramp from the lift to exit 1.
pub fn footbridges(code: &str) -> Option<&'static [[f64; 2]]> {
    match code {
        "Y112" => Some(&[[-6.2, 8.9], [-55.4, 37.1]]),
        "Y122" => Some(&[[3.2, 0.], [0.9, 49.1], [2.6, 81.8], [6.8, 93.2], [34.3, 123.5]]),
        _ => None,
    }
}
#[allow(clippy::too_many_arguments)]
pub fn footbridge(b: &Batch, centre: f64, axis: f64, wall: f64, y: f64, route: &[[f64; 2]], dir: f64, key: Option<Mat>, tone: u32) {
    let half = 1.6;
    let plan: Vec<_> =
        route.iter().enumerate().map(|(i, &[t, q])| [centre + dir * t, if i > 0 { axis } else { wall } + dir * q]).collect();
    let last = plan.len() - 1;
    let end = plan[last];
    let ground = js::min(y, street(b, end[0], end[1]) + 0.12);
    let level = |i: usize| if i == last { ground } else { y };
    let land = verge_land(&b.course);
    for (i, leg) in plan.windows(2).enumerate() {
        let (p, q) = (leg[0], leg[1]);
        let l = js::hypot(&[q[0] - p[0], q[1] - p[1]]);
        let u = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
        let height = |t: f64| level(i) + (level(i + 1) - level(i)) * t / l;
        let at = |t: f64, o: f64, h: f64| b.coord(p[0] + u[0] * t - u[1] * o, p[1] + u[1] * t + u[0] * o, height(t) + h);
        // Both windings, because the plan is mirrored for trains to Giheung.
        let plate = |mat: Mat, corners: [[f64; 3]; 4], paint: u32| {
            let [e, f, g, h] = corners.map(|[t, o, h]| at(t, o, h));
            b.quad(mat, e, f, g, h, paint, 1.);
            b.quad(mat, h, g, f, e, paint, 1.);
        };
        plate(Mat::GRANITE, [[0., -half, 0.], [l, -half, 0.], [l, half, 0.], [0., half, 0.]], 0xa8a49b);
        plate(Mat::CEMENT, [[0., -half, -0.62], [l, -half, -0.62], [l, half, -0.62], [0., half, -0.62]], 0x96938b);
        let n = js::max(1., js::round(l / 2.4));
        for o in [-half, half] {
            plate(Mat::BASE, [[0., o, -0.62], [l, o, -0.62], [l, o, 0.06], [0., o, 0.06]], 0xb5b1a7);
            for h in [0.14, 0.62, 1.16] {
                b.rod(Mat::STEEL, at(0., o, h), at(l, o, h), 0.028, RAIL, 0.);
            }
            for k in js::range_to(0., n) {
                b.rod(Mat::STEEL, at(l * k / n, o, 0.), at(l * k / n, o, 1.16), 0.032, RAIL, 0.);
            }
        }
        // Piers every 30 m and at the bends, none under the end of the ramp.
        let mut t = if i > 0 { l } else { js::min(l, 30.) };
        while t <= l + 0.1 && (i + 1 < last || last == 1 && t < l - 9.) {
            let s = js::min(t, l);
            t += 30.;
            let (d, x) = (p[0] + u[0] * s, p[1] + u[1] * s);
            let foot = street(b, d, x);
            let c = b.coord(d, x, 0.);
            let top = height(s);
            if top - foot < 1.4 || land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_some_and(|clear| !clear(c.x, c.z, 1.)) {
                continue;
            }
            b.pole(Mat::CEMENT, d, x, (top - 0.7 + foot) / 2. - 0.6, 0.62, top - 0.7 - foot + 1.2, 0xaaa69c);
            b.box_(Mat::CEMENT, d, x, top - 0.86, 3.1, 0.5, 1.3, 0xaaa69c);
        }
    }
    name_pylon(b, key, end[0], end[1] + dir * 2.6, tone);
}
