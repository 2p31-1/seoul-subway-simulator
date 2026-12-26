//! The raised bed next to the Sinseol-dong platform at Sindap.
//! Photos 139, 140 and 2053 show four risers with stone returns.
//! 2054 shows the path bending along the platform. Dimensions, the
//! short turn into the garden and the distance from the hall are estimates.
use super::ground_houses::{Gate, ground_station};
use crate::geom::Vector3;
use crate::material::{Mat, WEB_LOOK};
use crate::model::Range;
use crate::scene::catenary::supports_on;
use crate::scene::geometry::{Batch, Random};
use crate::scene::props::placing::platform::uneven;
use crate::scene::road_rail::off_the_road;
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::verge::verge_land;

mod path;
mod steps;

const HALF: f64 = 0.85;
const RUN: f64 = 0.72;
const N: usize = 4;
const RISE: f64 = 0.16;
const TOP: f64 = RISE * N as f64;
const DEPTH: f64 = 3.20;
const ENTRY: f64 = 20.80;
const MAST: f64 = 0.56;
const RETURN: f64 = HALF + 0.36;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Detail {
    Near,
    Mid,
    Far,
}

// Keep the steps and the whole path visible in the outer band.
const BANDS: [(Detail, f64, f64); 3] = [(Detail::Near, 0., 16.), (Detail::Mid, 16., 40.), (Detail::Far, 40., f64::INFINITY)];

/// The existing outer edge x and fence sign s. Bounds in track metres
/// after clipping the old bed against the station building.
#[derive(Clone, Copy)]
pub struct Bed {
    pub bounds: [f64; 2],
    pub x: f64,
    pub s: f64,
    pub f: f64,
    pub k: f64,
}

#[derive(Clone, Copy)]
struct Site {
    mid: f64,
    entry: f64,
    x0: f64,
    f: f64,
    dir: f64,
    s: f64,
    lo: f64,
    hi: f64,
    turn: f64,
}

impl Bed {
    fn site(self, mid: f64, dir: f64, house: Gate) -> Option<Site> {
        let Self { bounds: [a, z], x, s, f, k } = self;
        if ![a, z, x, s, f, k, mid, dir, house.d, house.half].into_iter().all(f64::is_finite)
            || a >= z
            || k != 1.
            || s.abs() != 1.
            || dir.abs() != 1.
            || s != house.town
            || house.half <= 0.
        {
            return None;
        }
        // Use the physical +27 bed whichever way the train runs.
        let [start, end] = if dir > 0. { [a, z] } else { [z, a] };
        let first = (start - mid) * dir;
        let last = (end - mid) * dir;
        if first < 11. - 1e-6 || last > 43. + 1e-6 {
            return None;
        }
        // The last rail upright at +11 extends 30 mm past its centre.
        let lo = first.max(11.06).max((house.d - mid) * dir + house.half + 0.2) - ENTRY;
        let hi = last - ENTRY;
        if lo > -3. || hi < 6. {
            return None;
        }
        Some(Site { mid, entry: mid + ENTRY * dir, x0: x, s, dir, f, lo, hi, turn: 1. })
    }
}

impl Site {
    // t points along the platform to Sinseol-dong, u out into the bed.
    fn d(self, t: f64) -> f64 {
        self.entry + t * self.dir
    }
    fn x(self, u: f64) -> f64 {
        self.x0 + u * self.s
    }
    fn point(self, b: &Batch, t: f64, u: f64, y: f64) -> Vector3 {
        b.coord(self.d(t), self.x(u), self.f + y)
    }

    fn room(self, b: &Batch) -> bool {
        // Keep the approach free too. The existing edge of the floor
        // and its fascia are below this test.
        if !b.clear(self.entry, self.x0, self.s, HALF + 0.1, [-1.20, RUN], [self.f + 0.025, self.f + TOP + 2.10]) {
            return false;
        }
        let land = verge_land(&b.course);
        let n = ((self.hi - self.lo) / 0.5).ceil() as usize;
        for i in 0..=n {
            let t = self.lo + (self.hi - self.lo) * i as f64 / n as f64;
            if i < n && i % 8 == 0 {
                // Short tangents along the bed, including the cut beside the hall.
                let len = ((self.hi - self.lo) * 8. / n as f64).min(self.hi - t);
                if !b.clear(self.d(t + len / 2.), self.x0, self.s, len / 2., [0., DEPTH], [self.f + 0.025, self.f + TOP + 2.10]) {
                    return false;
                }
            }
            if let Some(land) = &land {
                for u in [1.3, 1.78, 2.25, 2.73, DEPTH] {
                    let p = self.point(b, t, u, 0.);
                    if land.street.as_ref().is_some_and(|at| at(p.x, p.z))
                        || land.yard.as_ref().is_some_and(|at| at(p.x, p.z))
                        || land.roof_at.as_ref().is_some_and(|at| at(p.x, p.z) > p.y)
                        || land.ground.as_ref().is_some_and(|at| at(p.x, p.z) >= p.y + TOP - 0.05)
                    {
                        return false;
                    }
                }
            }
        }
        true
    }
}

fn stone(b: &Batch, site: Site, i: f64) -> (u32, [f64; 4]) {
    let own = uneven::place(b, site.mid, site.x0, 1., i);
    (own.grey, own.stone)
}

// A closed skirt on the old platform edge, recessed behind the rocks.
// Segments follow the line. The top surface belongs to path throughout.
fn skirt(b: &Batch, site: Site) {
    let p = |t, u, y| site.point(b, t, u, y);
    let soil = 0x716353;
    let bottom = -site.f - 0.9;
    let lip = TOP - 0.03;
    let a = HALF + 0.10;
    let inset = 0.12;
    let wall = |[t, u]: [f64; 2], [q, v]: [f64; 2], base, top| {
        let [l, r] = if site.dir * site.s * b.layout_sign(site.entry) > 0. { [(t, u), (q, v)] } else { [(q, v), (t, u)] };
        b.quad(Mat::STONE, p(l.0, l.1, base), p(l.0, l.1, top), p(r.0, r.1, top), p(r.0, r.1, base), soil, 1.);
    };
    let ledge = |t, q, u, v, y| {
        b.floor_quad(Mat::STONE, [p(t, u, y), p(q, u, y), p(q, v, y), p(t, v, y)], soil, 1.);
    };
    ledge(-a, a, 0., RUN, 0.);
    wall([-a, 0.], [a, 0.], bottom, 0.);
    ledge(-a, a, DEPTH - 0.03, DEPTH, lip);
    // Along the front, around the U-shaped notch, back along the rear.
    for [l, r] in [[site.lo, -a], [a, site.hi]] {
        let n = ((r - l) / 1.6).ceil() as usize;
        let at = |i: usize| l + (r - l) * i as f64 / n as f64;
        for i in 0..n {
            let (t, q) = (at(i), at(i + 1));
            ledge(t, q, 0., inset, 0.);
            ledge(t, q, DEPTH - 0.03, DEPTH, lip);
            wall([t, 0.], [q, 0.], bottom, 0.);
            wall([t, inset], [q, inset], 0., lip);
            wall([t, 0.], [q, 0.], lip, TOP);
            wall([q, DEPTH], [t, DEPTH], bottom, TOP);
            b.quad(Mat::STONE, p(t, 0., lip), p(q, 0., lip), p(q, inset, lip), p(t, inset, lip), soil, 1.);
        }
    }
    wall([-a, inset], [-a, RUN], bottom, lip);
    wall([a, RUN], [a, inset], bottom, lip);
    wall([-a, RUN], [-HALF, RUN], bottom, lip);
    wall([HALF, RUN], [a, RUN], bottom, lip);
    wall([-HALF, RUN], [HALF, RUN], bottom, TOP - RISE);
    wall([a, DEPTH], [-a, DEPTH], bottom, TOP);
    for side in [-1., 1.] {
        let (inner, outer) = if side < 0. { (-a, -HALF) } else { (HALF, a) };
        wall([inner, 0.], [outer, 0.], lip, TOP);
        let (u, v) = if side < 0. { (0., RUN) } else { (RUN, 0.) };
        wall([side * HALF, u], [side * HALF, v], lip, TOP);
        b.quad(Mat::STONE, p(inner, 0., lip), p(outer, 0., lip), p(outer, RUN, lip), p(inner, RUN, lip), soil, 1.);
        let t = if side < 0. { site.lo } else { site.hi };
        let end = |near, base, top| {
            let (u, v) = if side < 0. { (DEPTH, near) } else { (near, DEPTH) };
            wall([t, u], [t, v], base, top);
        };
        end(0., bottom, 0.);
        end(inset, 0., lip);
        end(0., lip, TOP);
    }
}

// Use the existing locations and colour variation for the two courses.
// Check a rotated stone's outer corners, not just the middle of its bay.
fn clear_of_posts(t: f64, radius: f64, posts: &[f64]) -> bool {
    posts.iter().all(|p| (t - p).abs() >= MAST + radius)
}
fn fits(site: Site, t: f64, radius: f64, posts: &[f64]) -> bool {
    t - radius >= site.lo && t + radius <= site.hi && t.abs() >= RETURN + radius && clear_of_posts(t, radius, posts)
}

fn border(b: &Batch, site: Site, [a, z]: [f64; 2], rng: &Random, posts: &[f64]) {
    for j in -19..=19 {
        let i = j as f64;
        // Keep the original sample window even where the raised bed
        // is shorter to clear the last guard post.
        let at = site.mid + 27. * site.dir + i * 0.82 * site.dir;
        if at < a + 0.40 || at > z - 0.40 {
            continue;
        }
        let t = (at - site.entry) * site.dir;
        let own = uneven::place(b, site.mid, site.x0, 1., i);
        let [h, length, yaw, _] = own.stone;
        let (sin, cos) = yaw.sin_cos();
        let half = (length * cos + 0.39 * sin.abs()) / 2.;
        if fits(site, t, half, posts) {
            let u = (0.39 * cos + length * sin.abs()) / 2. + 0.01;
            let seam = 0.32 + (h - 0.34) * 0.42;
            let crest = TOP + 0.04 + (h - 0.24) * 0.31;
            for (base, high, angle) in [(0., seam, yaw), (seam, crest, -yaw)] {
                b.box_r(Mat::GRANITE, site.d(t), site.x(u), site.f + (base + high) / 2., 0.39, high - base, length, own.grey, angle, 0., 0.);
            }
        }
        let trunk = j % 4 == 0;
        if !b.kit.has(FOLIAGE) || (!trunk && own.bare) {
            continue;
        }
        let t = t + own.along * site.dir;
        let radius = if trunk { 1.10 } else { 0.80 };
        if !fits(site, t, radius, posts) || (t > 0. && t - radius < path::END) {
            // tree() consumes exactly five samples, including when culled.
            for _ in 0..5 {
                rng.next();
            }
            continue;
        }
        let u = 0.62;
        let q = site.x(u);
        let p = site.point(b, t, u, TOP);
        let f = site.f + TOP;
        if trunk {
            let h = 2.26 * own.tall;
            b.pole(Mat::BASE, site.d(t), q, f + h / 2., 0.086, h, 0x5a4737);
            for side in [-1., 1.] {
                b.rod(Mat::BASE, site.point(b, t, u, TOP + 1.3 * own.tall), site.point(b, t + side * 0.53 * own.wide, u, TOP + h), 0.039, 0x615041, 0.);
            }
        }
        let [height, width] = if trunk { [3.98, 1.92] } else { [1.32, 1.22] };
        tree(b, p.x, p.y, p.z, height * own.tall, rng, width * own.wide, !trunk);
    }
}

fn steps_and_path(b: &Batch, site: Site) {
    let center = site.point(b, 0., RUN, TOP);
    for (detail, near, far) in BANDS {
        let part = Batch::new(&b.course, &b.kit, "Sindap garden entrance");
        part.at_height_of(b);
        steps::draw(&part, site, detail);
        path::draw(&part, site, detail);
        let mut model = part.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center, near, far, hysteresis: 0. });
        }
        b.append(model);
    }
}

/// At the end of furnishing the Sinseol-dong platform, before catenary.
/// Return true to skip both the original low slab and its planting loop.
/// On rejection keep that bed intact, including the random stream.
pub fn replace(b: &Batch, st: &crate::course::Platform, bed: Bed, house: Option<&Gate>, rng: &Random) -> bool {
    #[cfg(test)]
    if crate::scene::props::BARE.get() {
        return false;
    }
    let c = &b.course;
    if WEB_LOOK || !ground_station(&c.line.code, &st.stop.code) || !st.outside {
        return false;
    }
    let Some(site) = house.and_then(|gate| bed.site(st.d, c.dir, *gate)) else {
        return false;
    };
    let mut posts = Vec::new();
    // A level crossing can move a post by seven metres.
    supports_on(c, bed.bounds[0] - 8., bed.bounds[1] + 8., |d, _| {
        posts.push((off_the_road(c, d) - site.entry) * site.dir);
    });
    if !clear_of_posts(0., RETURN, &posts) || !site.room(b) {
        return false;
    }
    skirt(b, site);
    steps_and_path(b, site);
    border(b, site, bed.bounds, rng, &posts);
    true
}

#[cfg(test)]
fn fixture() -> Site {
    Site { mid: 100., entry: 115., x0: 4., f: 1.1, dir: 1., s: 1., lo: -4., hi: 28., turn: 1. }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;

    fn pair(sign: f64) -> (Bed, Gate) {
        let start = 100. + sign * 27.;
        let bed = Bed { bounds: [start - 16., start + 16.], x: sign * 6., s: sign, f: 1.1, k: 1. };
        (bed, Gate { d: 100. - sign * 8., town: sign, half: 11.5 })
    }

    #[test]
    fn only_one_bed_and_the_same_physical_entry_both_ways() {
        for sign in [1., -1.] {
            let (bed, gate) = pair(sign);
            let p = bed.site(100., sign, gate).unwrap();
            assert!(((p.d(0.) - 100.) * sign - ENTRY).abs() < 1e-8);
            assert!((p.x(DEPTH) - bed.x) * sign > 3.19);
            assert!(Bed { k: -1., ..bed }.site(100., sign, gate).is_none());
            assert!(Bed { s: -sign, ..bed }.site(100., sign, gate).is_none());
            assert!(Bed { x: f64::NAN, ..bed }.site(100., sign, gate).is_none());
            assert!(bed.site(100., sign, Gate { d: p.entry, ..gate }).is_none());
        }
    }

    #[test]
    fn reject_masts_near_the_returns_and_each_rock_or_tree() {
        for sign in [1., -1.] {
            assert!(!clear_of_posts(0., RETURN, &[sign * 1.76]));
            assert!(clear_of_posts(0., RETURN, &[sign * 1.78]));
            assert!(!fits(fixture(), sign * 1.5, 0.47, &[]));
            assert!(!fits(fixture(), sign * 2.5, 0.47, &[sign * 3.5]));
            assert!(!fits(fixture(), sign * 2.5, 1.10, &[sign * 4.]));
            assert!(fits(fixture(), sign * 2.5, 0.47, &[sign * 4.]));
        }
    }

    #[test]
    fn approach_and_outer_strip_must_both_be_empty() {
        let p = fixture();
        for (t, u) in [(0., -0.26), (0., 0.4), (12., DEPTH - 0.1)] {
            let b = batch();
            b.box_(Mat::STEEL, p.d(t), p.x(u), p.f + 0.65, 0.14, 1.3, 0.18, 0x777777);
            assert!(!p.room(&b));
        }
    }

    #[test]
    fn both_frames_keep_the_last_guard_post_and_reject_a_second_bed() {
        for sign in [1., -1.] {
            let (bed, gate) = pair(sign);
            let p = bed.site(100., sign, gate).unwrap();
            let b = batch();
            b.box_(Mat::STEEL, p.d(11. - ENTRY), p.x0, p.f + 0.58, 0.07, 1.16, 0.06, 0x9aa3a4);
            assert!(p.room(&b));
            skirt(&b, p);
            assert!(!p.room(&b));
        }
    }

    #[test]
    fn skipping_a_plant_does_not_move_later_random_samples() {
        use crate::scene::geometry::random;
        // Suppress every plant, including the -19 bay in the original
        // length but outside the new upright setback.
        for sign in [1., -1.] {
            let b = batch();
            let (bed, gate) = pair(sign);
            let p = bed.site(100., sign, gate).unwrap();
            b.kit.set("Seoul foliage", crate::material::Material::standard());
            assert!(b.kit.has(FOLIAGE));
            let (actual, expected) = (random(2112.), random(2112.));
            let mut posts = Vec::new();
            for j in -19..=19 {
                let i = f64::from(j);
                let own = uneven::place(&b, p.mid, p.x0, 1., i);
                posts.push(27. + 0.82 * i - ENTRY);
                if j % 4 == 0 || !own.bare {
                    for _ in 0..5 {
                        expected.next();
                    }
                }
            }
            border(&b, p, bed.bounds, &actual, &posts);
            assert_eq!(actual.next(), expected.next());
            assert!(b.finish().draws.is_empty());
        }
    }

    #[test]
    fn steps_and_path_switch_together_and_do_not_vanish() {
        let b = batch();
        steps_and_path(&b, fixture());
        let out = b.finish();
        let mut counts = [0; 3];
        for d in out.draws {
            let r = d.range.unwrap();
            let band = BANDS.iter().position(|&(_, a, z)| r.near == a && r.far == z).unwrap();
            counts[band] += 1;
        }
        assert!(counts.into_iter().all(|n| n > 0));
        assert!(BANDS[2].2.is_infinite());
    }
}
