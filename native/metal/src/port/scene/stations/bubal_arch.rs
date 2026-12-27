//! src/scene/stations/bubal-arch.ts
//!
//! 부발역 앞 주황색 아치교와 삼동역 앞 굴 오른쪽의 검은 옹벽. 다리의 앞뒤 끝은
//! OpenStreetMap 길 584256465와 589046362에서 읽었다. 아치의 자리와 폭, 높이는
//! 운전실 영상 y1SC3C0GhiI 2262–2271초에서, 옹벽은 552–558초에서 어림했다.
use crate::course::Course;
use crate::geom::{Color, Vector3};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
#[cfg(test)]
use crate::scene::catenary::supports_on;
use crate::scene::geometry::{Batch, tint};
use crate::scene::mountain_tunnel::vault_point;
use crate::scene::rail_ground::{bank_surface, rail_foot};
use crate::scene::way::gap_at;

const SPRING: f64 = 3738.;
const SPAN: f64 = 72.;
const RISE: f64 = 13.4;
const SUNK: f64 = 1.2;
const FOOT: f64 = 4.05;
const TOP: f64 = 1.45;
const WIDE: f64 = 0.62;
const DEEP: f64 = 0.85;
const PARTS: usize = 14;
const ORANGE: u32 = 0xd8693c;

#[derive(Clone, Copy)]
pub struct Site {
    pub a: f64,
    pub z: f64,
}
fn site(c: &Course, code: &str, from: f64, to: f64) -> Option<Site> {
    if c.line.code != "Kh" {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.code == code)?;
    let (p, q) = (st.d + c.dir * from, st.d + c.dir * to);
    Some(Site { a: js::min(p, q), z: js::max(p, q) })
}
pub fn arch_site(c: &Course) -> Option<Site> {
    site(c, "K417", SPRING, SPRING + SPAN)
}
/// The same kind of bridge between Bubal and Sejongdaewangneung, seen at 2499-2508 s.
/// Way 589031156 is the only bridge that fits the seconds of the film between the road
/// box at 2430 s and the viaduct at 2640 s. It has the height and lean of the first,
/// which is an estimate. No ties were seen. The way is 94 m long. The ribs pass in about
/// 3 s of the film like those of the first, so they stand in its middle with the same span.
fn second_arch(c: &Course) -> Option<Site> {
    if WEB_LOOK { None } else { site(c, "K418", 3426. - SPAN / 2., 3426. + SPAN / 2.) }
}
pub fn cut_site(c: &Course) -> Option<Site> {
    site(c, "K412", 199., 245.)
}
/// Outer rail axis on one side.
fn axis(c: &Course, d: f64, side: f64) -> f64 {
    if side < 0. { 0. } else { gap_at(c, d) }
}

/// Height above rail and sideways offset from the outer track of the rib centre.
pub fn rib_at(t: f64) -> [f64; 2] {
    let k = 4. * t * (1. - t);
    [k * (RISE + SUNK) - SUNK, FOOT - (FOOT - TOP) * k]
}

/// From the outer track to the masts of `catenary.rs`.
#[cfg(test)]
const MAST: f64 = 2.41;
/// Half of a mast and of its concrete across and along the track, and a height that
/// neither reaches. The poles on this line are 8.25 m high, for the feeder on their heads.
#[cfg(test)]
const PARTS_OF_MAST: [[f64; 3]; 2] = [[0.17, 0.17, 8.5], [0.3, 0.32, 0.6]];
/// Least room between a rib and a mast.
#[cfg(test)]
const AIR: f64 = 0.1;

/// From the ribs of a bridge to the nearest mast.
#[cfg(test)]
fn apart(c: &Course, s: Site) -> f64 {
    let span = s.z - s.a;
    // Along the track, above the rail and out from it, on the straight pieces of `arch`.
    let node = |i: usize, e: f64| {
        let t = i as f64 / PARTS as f64;
        let [y, out] = rib_at(t);
        let slope = 4. * (1. - 2. * t) * (RISE + SUNK) / span;
        let n = js::hypot(&[1., slope]);
        [s.a + span * t - slope / n * DEEP * e, y + DEEP / n * e, out]
    };
    let mut points: Vec<[f64; 3]> = vec![];
    for i in 0..PARTS {
        for e in [-1., -0.5, 0., 0.5, 1.] {
            let (p, q) = (node(i, e), node(i + 1, e));
            points.extend((0..12).map(|k| [0, 1, 2].map(|j| p[j] + (q[j] - p[j]) * k as f64 / 12.)));
        }
    }
    let mut best = f64::INFINITY;
    supports_on(c, s.a - 6., s.z + 6., |d, _| {
        for &[at, y, out] in &points {
            for [wide, long, top] in PARTS_OF_MAST {
                if y > -0.5 && y < top {
                    let across = js::max(0., js::abs(out - MAST) - WIDE - wide);
                    best = js::min(best, js::hypot(&[across, js::max(0., js::abs(at - d) - long)]));
                }
            }
        }
    });
    best
}
/// Both bridges. The film has a pair of masts before and after either bridge and none
/// between the ribs (2265 and 2505 s, 60915 and 60937).
pub fn arches(c: &Course) -> [Option<Site>; 2] {
    [arch_site(c), second_arch(c)]
}
/// From the feet of the ribs to the masts before and after them, which is an estimate.
const BEFORE: f64 = 3.;
/// Where the masts on either side of each bridge stand.
pub fn masts_around(c: &Course) -> impl Iterator<Item = [f64; 2]> {
    arches(c).into_iter().flatten().map(|s| [s.a - BEFORE, s.z + BEFORE])
}

/// Two box ribs leaning towards each other, tied by three beams at the crown.
pub fn orange_arch(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    for (s, tied) in arches(c).into_iter().zip([true, false]) {
        if let Some(s) = s.filter(|s| s.a >= a && s.a < z) {
            arch(b, s, tied);
        }
    }
}
fn arch(b: &Batch, s: Site, tied: bool) {
    let c = &*b.course;
    let span = s.z - s.a;
    let at = |t: f64, side: f64, along: f64, across: f64, up: f64| {
        let d = s.a + span * t + along;
        let [y, out] = rib_at(t);
        b.coord(d, axis(c, d, side) + side * (out + across), y + up)
    };
    for side in [-1., 1.] {
        // Corners run round the box: outer foot, inner foot, inner head, outer head.
        let ring = |t: f64| {
            let slope = 4. * (1. - 2. * t) * (RISE + SUNK) / span;
            let n = js::hypot(&[1., slope]);
            let (l, h) = (-slope / n * DEEP, DEEP / n);
            [[WIDE, -1.], [-WIDE, -1.], [-WIDE, 1.], [WIDE, 1.]].map(|[x, e]| at(t, side, l * e, x, h * e))
        };
        let shade = [tint(ORANGE, 0.55), tint(ORANGE, 0.8), Color::of(ORANGE), tint(ORANGE, 0.92)];
        for i in 0..PARTS {
            let p = ring(i as f64 / PARTS as f64);
            let q = ring((i + 1) as f64 / PARTS as f64);
            for j in 0..4 {
                let k = (j + 1) % 4;
                let mut face = [p[j], p[k], q[k], q[j]];
                if side * c.layout_sign(s.a) < 0. {
                    face.reverse();
                }
                let [u, v, w, x] = face;
                b.quad(Mat::PAINT, u, v, w, x, shade[j], 1.);
            }
        }
        for i in js::range_to(2., 7.) {
            let t = i / 9.;
            let [y, _] = rib_at(t);
            let d = s.a + span * t;
            let x = axis(c, d, side) + side * 3.75;
            if tied && y > 4. {
                b.rod(Mat::STEEL, at(t, side, 0., WIDE * 0.6, -DEEP * 0.8), b.coord(d, x, 0.9), 0.045, 0xc9ccca, 0.);
            }
        }
    }
    for t in [0.36, 0.5, 0.64] {
        let d = s.a + span * t;
        let g = gap_at(c, d);
        let [y, out] = rib_at(t);
        let w = g + 2. * out - 2. * WIDE + 0.1;
        b.box_(Mat::PAINT, d, g / 2., y + 0.05, w, 0.9, 1.1, tint(ORANGE, 0.9));
        // Haunches where the beam meets the ribs.
        for side in [-1., 1.] {
            b.box_r(Mat::PAINT, d, g / 2. + side * (w / 2. - 0.55), y - 0.55, 1.7, 0.5, 1., tint(ORANGE, 0.8), 0., 0., side * 0.72);
        }
    }
}

/// Dark sprayed face held back by the hill to the right of the first tunnel.
pub fn dark_cut(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(s) = cut_site(c) else { return };
    let (u, v) = (js::max(a, s.a), js::min(z, s.z));
    if v - u < 0.05 {
        return;
    }
    let side = c.dir;
    let height = |d: f64| {
        let t = if c.dir > 0. { (d - s.a) / (s.z - s.a) } else { (s.z - d) / (s.z - s.a) };
        1.6 + 4.6 * js::min(1., t * 1.5)
    };
    let at = |d: f64, y: f64, back: f64| b.coord(d, axis(c, d, side) + side * (4.3 + y * 0.16 + back), y);
    let n = js::max(1., js::ceil((v - u) / 4.));
    for i in js::range(0., n) {
        let p = u + (v - u) * i / n;
        let q = u + (v - u) * (i + 1.) / n;
        type Height<'a> = &'a dyn Fn(f64) -> f64;
        let face = |y0: Height, y1: Height, b0: f64, b1: f64, color: u32, key: Mat| {
            let mut four = [at(p, y0(p), b0), at(q, y0(q), b0), at(q, y1(q), b1), at(p, y1(p), b1)];
            if side * c.layout_sign(p) < 0. {
                four.reverse();
            }
            let [e, f, g, h] = four;
            b.quad(key, e, f, g, h, color, if key == Mat::CEMENT { 2.5 } else { 23. });
        };
        face(&|_| -0.6, &height, 0., 0., 0x5a5e61, Mat::CEMENT);
        face(&height, &|d| height(d) + 0.05, 0., 0.5, 0xa39d8f, Mat::CEMENT);
        face(&|d| height(d) + 0.05, &|_| -1.5, 0.5, 15., 0xffffff, bank_surface(b));
    }
}

/// Two lift towers with a blue-roofed passage and stair on the left of the
/// bank past Samdong (y1SC3C0GhiI 537-552 s). The first tower stands where the
/// clear screen begins. Sizes and the run of the stair are estimated from the
/// angle of view, and the far tower from the time the train takes to reach it.
pub fn lift_site(c: &Course) -> Option<Site> {
    site(c, "K412", 117.4, 120.)
}
const FAR_LIFT: f64 = 38.;
pub fn hill_lift(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(s) = lift_site(c).filter(|s| s.a >= a && s.a < z) else { return };
    let side = -c.dir;
    let d = (s.a + s.z) / 2.;
    let x = |q: f64, out: f64| axis(c, q, side) + side * out;
    let (frame, blue, rib) = (0xa9b2b4, 0x31578c, 0x7d9cc9);
    let tower = |q: f64| {
        let low = js::min(-3.6, rail_foot(c, q, x(q, 8.), -6., 3., 3.)) - 0.6;
        let top = 3.5;
        let mid = (low + top) / 2.;
        let tall = top - low;
        b.box_(Mat::GLASS, q, x(q, 7.4), mid, 2.3, tall - 0.4, 2.3, 0x5f8f8a);
        for o in [-1., 1.] {
            for e in [-1., 1.] {
                b.box_(Mat::PAINT, q + o * 1.2, x(q, 7.4 + e * 1.2), mid, 0.2, tall, 0.2, frame);
            }
        }
        let mut y = top - 0.1;
        while y > low {
            for o in [-1., 1.] {
                b.box_(Mat::PAINT, q + o * 1.2, x(q, 7.4), y, 2.4, 0.14, 0.14, frame);
                b.box_(Mat::PAINT, q, x(q, 7.4 + o * 1.2), y, 0.14, 0.14, 2.4, frame);
            }
            y -= 1.55;
        }
        b.box_(Mat::BASE, q, x(q, 7.4), top + 0.1, 2.9, 0.24, 2.9, 0xd5d9d9);
    };
    tower(d);
    tower(d + c.dir * FAR_LIFT);
    // One bay of deck, rails and arched blue sheet between two cross sections.
    type At<'a> = &'a dyn Fn(f64, f64) -> Vector3;
    let arch = [[-1.5, 2.2], [-0.95, 2.62], [0., 2.8], [0.95, 2.62], [1.5, 2.2]];
    let bay = |p: At, n: At| {
        b.quad(Mat::CEMENT, p(-1.2, 0.), n(-1.2, 0.), n(1.2, 0.), p(1.2, 0.), 0xb7b9b4, 2.);
        for q in [-1.2, 1.2] {
            b.quad(Mat::CEMENT, p(q, -0.45), n(q, -0.45), n(q, 0.), p(q, 0.), 0xa5a9a7, 2.);
            for y in [0.45, 0.75, 1.05] {
                b.rod(Mat::STEEL, p(q, y), n(q, y), 0.03, 0xc6cccd, 0.);
            }
            b.rod(Mat::PAINT, p(q, -0.2), p(q, 2.4), 0.055, rib, 0.);
        }
        for w in arch.windows(2) {
            let ([q, y], [r, w]) = (w[0], w[1]);
            b.quad(Mat::PAINT, p(q, y), n(q, y), n(r, w), p(r, w), blue, 1.);
            b.rod(Mat::PAINT, p(q, y + 0.02), p(r, w + 0.02), 0.045, rib, 0.);
        }
    };
    // The stair leaves the tower towards the station and drifts away from the bank.
    let run = 27.;
    let n = 9.;
    let end = js::min(-3.6, rail_foot(c, d - c.dir * run, x(d - c.dir * run, 13.), -6., 3., 3.) + 0.2);
    let stair = |i: f64| {
        move |q: f64, y: f64| {
            let t = i / n;
            let e = d - c.dir * (1.3 + run * t);
            b.coord(e, x(e, 9. + 4.4 * t + q), -1.6 + (end + 1.6) * t + y)
        }
    };
    for i in js::range(0., n) {
        bay(&stair(i), &stair(i + 1.));
    }
    // The level passage runs on between the towers, its roof just under the eye.
    let m = 12.;
    let level = |i: f64| {
        move |q: f64, y: f64| {
            let e = d + c.dir * (1.3 + (FAR_LIFT - 2.6) * i / m);
            b.coord(e, x(e, 7.6 + q), -2.3 + y)
        }
    };
    for i in js::range(0., m) {
        bay(&level(i), &level(i + 1.));
    }
}

/// Mouth of the first bore past Samdong, on the course's own chainage: its
/// distance and the direction into it.
pub fn headwall_site(c: &Course) -> Option<[f64; 2]> {
    let s = site(c, "K412", 200., 300.)?;
    let zone = c.track.zones.iter().find(|[d, ..]| *d > s.a && *d < s.z)?;
    Some([zone[0], if js::truthy(zone[1]) { 1. } else { -1. }])
}

/// Flat stained headwall with a railing on top, in front of the vault ring.
pub fn flat_headwall(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some([mouth, into]) = headwall_site(c).filter(|[d, _]| *d >= a && *d < z) else { return };
    let mid = gap_at(c, mouth) / 2.;
    let half = mid + 3.45 + 4.;
    let crown = 9.7;
    let pale = 0xc6cccf;
    let n = 20.;
    let out = 0.85;
    let rim = |i: f64| {
        let p = vault_point(2. * mid, i * 28. / n);
        [p.x, p.y]
    };
    let at = |x: f64, y: f64, t: f64| b.coord(mouth + into * t, x, y);
    let turned = into * c.layout_sign(mouth) < 0.;
    let face = |mut p: [Vector3; 4], color: Color| {
        if turned {
            p.reverse();
        }
        b.quad(Mat::CEMENT, p[0], p[1], p[2], p[3], color, 2.5);
    };
    for i in js::range(0., n) {
        let ([x, y], [u, v]) = (rim(i), rim(i + 1.));
        face([at(x, y, -out), at(u, v, -out), at(u, crown, -out), at(x, crown, -out)], Color::of(pale));
        // Soffit back to the lining.
        let soffit = if turned {
            [at(u, v, -out), at(x, y, -out), at(x, y, 0.1), at(u, v, 0.1)]
        } else {
            [at(x, y, -out), at(u, v, -out), at(u, v, 0.1), at(x, y, 0.1)]
        };
        let [e, f, g, h] = soffit;
        b.quad(Mat::CEMENT, e, f, g, h, tint(pale, 0.6), 2.5);
    }
    let d = mouth - into * out;
    for side in [-1., 1.] {
        let x0 = mid + side * (mid + 3.45);
        let x1 = mid + side * half;
        b.box_(Mat::CEMENT, d + into * 0.45, (x0 + x1) / 2., (crown - 0.6) / 2., js::abs(x1 - x0), crown + 0.6, 0.9, pale);
    }
    b.box_(Mat::CEMENT, d + into * 0.3, mid, crown + 0.15, 2. * half + 0.5, 0.3, 1.2, tint(pale, 1.08));
    for y in [0.75, 1.45] {
        b.box_(Mat::STEEL, d + into * 0.3, mid, crown + 0.3 + y, 2. * half, 0.05, 0.05, 0xaab3b2);
    }
    for i in js::range_to(0., 9.) {
        b.box_(Mat::STEEL, d + into * 0.3, mid - half + 2. * half * i / 9., crown + 1.03, 0.06, 1.46, 0.06, 0xaab3b2);
    }
}

/// Banks without the usual wire fence: the whole Gyeonggang Line
/// (y1SC3C0GhiI) and the Suin Line from Omokcheon to Handaeap (9Ea7jFvnkZQ).
/// The Gyeongchun Line has none on some thirty frames of its banks (xd6NO3G6Lh8 333-2655 s)
/// and between Kwangwoon University and Sangbong (DRWXtPhUCZU 180-420 s). Where it runs on the
/// rails of the Jungang Line, from Cheongnyangni to Mangu, the fence of that line stays.
pub fn open_shoulder(c: &Course, d: f64) -> bool {
    if !WEB_LOOK && c.line.code.starts_with("Kf") {
        let p = c.before(d);
        let jungang = |code: &str| matches!(code, "K117" | "K118" | "K119" | "K120" | "K121");
        return !(jungang(&p.stop.code) && c.stations.get(p.index + 1).is_some_and(|s| jungang(&s.stop.code)));
    }
    if c.line.code != "Kd" {
        return c.line.code == "Kh";
    }
    let p = c.before(d);
    let plain = |code: &str| matches!(code, "K247" | "K248" | "K249" | "K250" | "K251");
    plain(&p.stop.code) && c.stations.get(p.index + 1).is_some_and(|s| plain(&s.stop.code))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::catenary::support;
    use crate::scene::rail_ground::rail_decks;
    use crate::scene::way::track_beside;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// Both orange bridges stand on a deck of the map, whichever way the train runs.
    #[test]
    fn two_orange_arches_stand_on_their_decks() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        for dir in [1.0_f64, -1.0_f64] {
            let start: usize = if dir > 0.0_f64 { 0 } else { data.route("Kh").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kh", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for s in arches(&c).map(Option::unwrap) {
                let near: Vec<[f64; 2]> = rail_decks(&c).iter().filter(|r| r.a < s.z && r.z > s.a).map(|r| [r.a, r.z]).collect();
                assert!(near.iter().any(|r| r[0] < s.a + 12.0_f64 && r[1] > s.z - 12.0_f64), "{dir}: {:.0} {:.0} {near:?}", s.a, s.z);
                let made = |a: f64, z: f64| {
                    let b = Batch::new(&c, &kit, "");
                    orange_arch(&b, a, z);
                    b.finish().draws.iter().filter(|r| r.material == Mat::PAINT).count()
                };
                assert!(made(s.a - 1.0_f64, s.a + 1.0_f64) > 0_usize, "{dir}: no arch");
                assert_eq!(made(s.a + 1.0_f64, s.z + 1.0_f64), 0_usize, "{dir}: twice");
            }
        }
    }

    /// No mast stands between the ribs, and the ribs keep off those before and after them.
    #[test]
    fn no_mast_stands_between_the_ribs() {
        // Only the app has the wider row of masts.
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start: usize = if dir > 0.0_f64 { 0 } else { data.route("Kh").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kh", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for s in arches(&c).map(Option::unwrap) {
                let room: f64 = apart(&c, s);
                let mut row: Vec<f64> = vec![];
                supports_on(&c, s.a - 300.0_f64, s.z + 300.0_f64, |d, _| row.push(d));
                println!("{dir:+} {:.1}: {room:.2} m from a mast, row {row:.1?}", s.a);
                if room <= AIR || row.iter().any(|d| (s.a..s.z).contains(d)) {
                    wrong.push(format!("{dir:+} {:.1}: {room:.2} m", s.a));
                }
                // The masts beyond make up for the wide span little by little.
                for w in row.windows(2) {
                    let long: f64 = w[1] - w[0];
                    if !(24.0_f64..62.0_f64).contains(&long) && !(w[0] < s.a && w[1] > s.z) {
                        wrong.push(format!("{dir:+} {:.1}: a span of {long:.1} m", w[0]));
                    }
                }
                let masts: Vec<f64> = row.into_iter().filter(|d| (s.a - 5.0_f64..s.z + 5.0_f64).contains(d)).collect();
                assert_eq!(masts.len(), 2, "{dir:+} {:.1}: {masts:.1?}", s.a);
                for d in masts {
                    let b = Batch::new(&c, &kit, "");
                    let gap: f64 = gap_at(&c, d);
                    support(&b, d, &[0.0_f64, gap], -MAST, gap + MAST);
                    let mut high: f64 = 0.0_f64;
                    for i in b.finish().draws.iter().filter(|r| r.material == Mat::BASE).flat_map(|r| r.instances.iter()) {
                        // The poles are drawn one unit high around their middle.
                        let tall = f64::from(i.columns[1][1]).abs();
                        if tall > 5.0_f64 {
                            high = high.max(f64::from(i.columns[3][1]) - c.frame(d).y + tall / 2.0_f64);
                        }
                    }
                    if !(6.0_f64..PARTS_OF_MAST[0][2]).contains(&high) {
                        wrong.push(format!("{dir:+} {d:.1}: a mast {high:.2} m high"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// The posts of the wire fence as drawn: none on the banks of the Gyeongchun Line in either
    /// direction, and still some on the Jungang Line.
    #[test]
    fn no_wire_fence_stands_on_the_gyeongchun_banks() {
        // Only the app leaves them out.
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        for (line, from, to, stands) in [("Kf", "사릉", "금곡", false), ("Kf", "김유정", "남춘천", false), ("Kc", "양평", "원덕", true)] {
            for dir in [1.0_f64, -1.0_f64] {
                let start: usize = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
                let (a, z) = (js::min(at(from), at(to)), js::max(at(from), at(to)));
                let mut posts = 0_usize;
                for d in js::through(js::ceil(a / 60.0_f64) * 60.0_f64, z - 60.0_f64, 60.0_f64) {
                    let model = track_beside(&c, &kit, d, d + 60.0_f64, None).model;
                    let steel = model.draws.iter().filter(|r| r.material == Mat::STEEL).flat_map(|r| r.instances.iter());
                    // They are 2.11 m high and 7 cm wide.
                    posts += steel.filter(|i| (f64::from(i.columns[1][1]).abs() - 2.11_f64).abs() < 0.001_f64).count();
                }
                println!("{line} {dir:+} {from} to {to}: {posts} posts");
                assert_eq!(posts > 0_usize, stands, "{line} {dir:+} {from} to {to}: {posts} posts");
            }
        }
    }
}
