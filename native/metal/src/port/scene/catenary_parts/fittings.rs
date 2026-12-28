//! Terminal fittings and rigid conductor seats. Placement of overlaps,
//! the choice of electrification and the actual wire heights belong to the span.
use super::*;
use crate::geom::{Matrix4, Quaternion, v3};

type Point = [f64; 3]; // chainage, offset, height

fn between(a: Point, b: Point, t: f64) -> Point {
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}

fn distance(a: Point, b: Point) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1]).hypot(b[2] - a[2])
}

// An end fitting can point along the alignment as well as across it. Keep the
// insulator at its nominal length and take up any slack with the two leads.
fn string(s: &Site<'_>, from: Point, to: Point, shape: &Pair, body: f64, tint: u32) -> bool {
    let at = |[d, x, y]: Point| s.b.coord(d, x, y);
    let (a, b) = (at(from), at(to));
    let mut axis = *b.clone().sub(a);
    let len = axis.length();
    if !len.is_finite() || len < body + 0.04 {
        return false;
    }
    let q = *Quaternion::default().set_from_unit_vectors(v3(0., 1., 0.), *axis.normalize());
    let mid = *a.clone().add(b).multiply_scalar(0.5);
    let matrix = *Matrix4::new().compose(mid, q, v3(1., body, 1.));
    s.b.add(shape.mesh(s.lod), Mat::BASE, &matrix, tint);
    for (tip, sign) in [(a, -1.), (b, 1.)] {
        let cap = *mid.clone().add(*axis.clone().multiply_scalar(sign * body * 0.5));
        s.b.rod(Mat::BASE, tip, cap, 0.012, STEEL, 0.024);
        if s.near() {
            let pin = *cap.clone().add(*axis.clone().multiply_scalar(sign * 0.02));
            s.b.rod(Mat::STEEL, cap, pin, 0.035, SHADE, 0.);
        }
    }
    true
}

/// Insert in the raised end of one outgoing wire at an air section.
/// Leave a gap from `from` to `to` in that wire. Do not bridge the parallel
/// conductors with a jumper here. The side view near Seodongtan shows an
/// elongated, ribbed fitting. Its size, function and material are estimates.
pub fn section_insulator(s: &Site<'_>, from: Point, to: Point, running_height: f64) -> bool {
    static SHEDS: LazyLock<Pair> = LazyLock::new(|| long_rod(Glaze::Polymer, 11));
    let clear = running_height + 0.20 + Glaze::Polymer.radius();
    running_height.is_finite()
        && from[2] >= clear
        && to[2] >= clear
        && (1.05..=3.5).contains(&distance(from, to))
        && string(s, from, to, &SHEDS, 0.96, 0x615249)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tension {
    /// A common termination for the contact wire and messenger.
    /// The weight plates are obscured in the photographs. Supply a site
    /// estimate independently of the profile of the drum.
    Wheel { plates: u8 },
    /// Enclosed cylinder on a mast or suspended from a beam.
    Spring,
}

// The outer wheel and the small winding drum share an axle. The hanging
// rope leaves on the mast side. OTKCRK230856 p.110, 570/190 mm variant.
const RIM: f64 = 0.285;
const DRUM: f64 = 0.095;
const HANG: f64 = 0.48;
const HUB: f64 = HANG + RIM;
const PLATE: f64 = 0.019;
const OUTER_GUIDE: f64 = 0.27;

#[derive(Clone, Copy)]
struct Anchor {
    d: f64,
    post: f64,
    level: f64,
    sign: f64,
}

impl Anchor {
    fn new(d: f64, post: f64, level: f64, yoke: Point) -> Option<Self> {
        let [at, x, y] = yoke;
        // The caller's yoke is normally 3.4 m from the support. Do not
        // squeeze the cylinder or string into a much shorter free end.
        if !(3.2..=4.5).contains(&(at - d).abs()) || !((x - post).abs() <= 1. && (y - level).abs() <= 1.) {
            return None;
        }
        Some(Self { d, post, level, sign: (at - d).signum() })
    }

    fn at(self, along: f64, up: f64) -> Point {
        [self.d + self.sign * along, self.post, self.level + up]
    }

    fn tie(self, s: &Site<'_>, reach: f64, height: f64, width: f64) {
        s.b.box_(Mat::BASE, self.at(reach * 0.5, 0.)[0], self.post, height, width, 0.055, reach + 0.08, SHADE);
    }
}

fn eye(s: &Site<'_>, yoke: Point, root: Point, tint: u32) -> bool {
    let length = distance(root, yoke);
    let back = |m: f64| between(yoke, root, m / length);
    if length < 1.02 || !string(s, back(0.24), back(0.91), &STRINGS[3], 4. * PITCH, tint) {
        return false;
    }
    s.rod(yoke, back(0.24), 0.025, STEEL);
    s.rod(back(0.91), root, 0.011, SHADE);
    if s.near() {
        let [d, x, y] = yoke;
        s.b.box_(Mat::BASE, d, x, y, 0.054, 0.27, 0.04, SHADE);
        for sign in [-1., 1.] {
            s.rod([d, x, y + sign * 0.114], back(0.18), 0.011, ZINC);
        }
    }
    true
}

const CASE: f64 = 1.89;

fn spring(s: &Site<'_>, a: Anchor, tip: Point) {
    // Cylindrical case and piston visible at Sanggye and between Guro
    // Digital Complex and Sindaebang. Dimensions estimated.
    let at = |m| between(a.at(0., 0.), tip, m / CASE);
    s.rod(at(0.), at(0.49), 0.026, SHADE);
    s.rod(at(0.49), tip, 0.10, 0x969c9c);
    if s.near() {
        for d in [0.49, 1.84] {
            s.rod(at(d), at(d + 0.05), 0.112, SHADE);
        }
        s.rod(tip, at(2.10), 0.032, ZINC);
    }
}

fn wheel(s: &Site<'_>, a: Anchor, plates: u8) {
    let hub = a.at(HUB, -DRUM);
    let [d, x, y] = hub;
    let rim = |i, n| {
        let t = std::f64::consts::TAU * f64::from(i) / f64::from(n);
        a.at(HUB + (RIM - 0.014) * t.cos(), -DRUM + (RIM - 0.014) * t.sin())
    };
    let count = if s.near() { 18 } else { 12 };
    for i in 0..count {
        s.rod(rim(i, count), rim(i + 1, count), 0.014, SHADE);
    }
    for i in 0..3 {
        s.rod(rim(i, 6), rim(i + 3, 6), 0.014, STEEL);
    }
    s.rod([d, x - 0.077, y], [d, x + 0.077, y], DRUM, 0x505652);
    // Fork plates sit on opposite sides of the moving rim.
    for side in [-1., 1.] {
        let x = x + side * 0.077;
        s.rod([d, x, y], [a.d, x, y], 0.025, STEEL);
        s.rod([d, x, y], [a.d, x, y - 0.52], 0.014, ZINC);
    }
    let hang = a.at(HANG, 0.)[0];
    let upper = y - RIM - 0.08;
    let top = upper - 1.70;
    let stack = f64::from(plates) * PLATE;
    let foot = top - stack;
    let lower = (foot - 2.908).max(0.15);
    s.rod([hang, x, y], [hang, x, foot], 0.011, SHADE);
    for y in [upper, lower] {
        a.tie(s, HANG, y, 0.60);
    }
    for edge in [-OUTER_GUIDE, OUTER_GUIDE] {
        s.rod([hang, x + edge, lower], [hang, x + edge, upper], 0.014, ZINC);
        if s.near() {
            s.b.box_(Mat::BASE, hang, x + edge * 0.95, top - 0.01, 0.084, 0.023, 0.064, SHADE);
        }
    }
    // 400 × 500 × 19 mm steel plates. The mass is obscured in the
    // reference frames. Preserve the whole stack silhouette at distance.
    if s.near() {
        for i in 0..plates {
            let y = foot + (f64::from(i) + 0.5) * PLATE;
            s.b.box_(Mat::STEEL, hang, x, y, 0.50, PLATE, 0.40, if i % 2 == 0 { 0x747775 } else { 0x5e615e });
        }
        s.b.box_(Mat::BASE, hang, x, top + 0.017, 0.10, 0.035, 0.11, SHADE);
    } else {
        s.b.box_(Mat::STEEL, hang, x, top - stack * 0.5, 0.50, stack, 0.40, 0x686a67);
    }
}

/// Replace the hardware from the post or beam to the end yoke in
/// `anchored`. Keep the two incoming lines and the guy on the far side.
/// Pass the yoke's `[chainage, offset, height]` before converting to world space.
pub fn tensioner(s: &Site<'_>, end: f64, level: f64, yoke: Point, kind: Tension) -> bool {
    let Some(a) = Anchor::new(s.d, end, level, yoke) else { return false };
    let (root, tint) = match kind {
        Tension::Wheel { plates } => {
            if level < 3.5 || !(1..=30).contains(&plates) {
                return false;
            }
            (a.at(HUB, 0.), 0x684936)
        }
        Tension::Spring => {
            let face = a.at(0., 0.);
            (between(face, yoke, CASE / distance(face, yoke)), 0xd1c6ae)
        }
    };
    if !eye(s, yoke, root, tint) {
        return false;
    }
    s.block([end, level], [0.42, 0.13, 0.42], SHADE);
    match kind {
        Tension::Wheel { plates } => wheel(s, a, plates),
        Tension::Spring => spring(s, a, root),
    }
    true
}

// High-speed test line, fig. 5.4.18 of the original system engineering
// report. Contact and messenger have independent tackles. The separate
// development proposal in fig. 5.4.19 has a different plate count.
const IRON: f64 = 0.085;
const LOADS: [(f64, i32); 2] = [(0.94, 10), (0.44, 7)];
const RAIL: f64 = 0.22;
const GUIDE: f64 = 0.17;

// The nearer weight, cable and guides pass between both cheeks of the
// lower bracket. Keep each crossbar at the outboard end of the fork.
fn fork(s: &Site<'_>, a: Anchor, reach: f64, y: f64) {
    for dx in [-RAIL, RAIL] {
        s.b.box_(Mat::BASE, a.at(reach * 0.5, 0.)[0], a.post + dx, y, 0.042, 0.052, reach, STEEL);
    }
    s.b.box_(Mat::BASE, a.at(reach, 0.)[0], a.post, y, RAIL * 2. + 0.042, 0.052, 0.044, SHADE);
}

fn tackle(s: &Site<'_>, a: Anchor, yoke: Point, (reach, plates): (f64, i32), foot: f64) {
    // Positions of sheaves and guide brackets are estimates. Only the
    // links to the outgoing lines follow their varying pitch and yaw.
    let r = 0.125;
    let fixed = reach + r;
    let moving = fixed + 0.81;
    let start = a.at(moving, 0.);
    s.rod(start, yoke, 0.012, STEEL);
    let upper = reach == LOADS[1].0;
    if upper {
        s.rod(a.at(0., 0.), a.at(fixed, 0.), 0.026, SHADE);
        a.tie(s, reach, a.level - 0.25, 0.405);
    } else {
        fork(s, a, fixed, a.level);
        fork(s, a, reach, a.level - 0.25);
    }
    s.block([a.post, a.level], [0.50, 0.10, 0.41], STEEL);
    for at in [fixed, moving] {
        let [d, x, y] = a.at(at, 0.);
        s.rod([d, x - 0.068, y], [d, x + 0.068, y], r, 0x646968);
        if s.near() {
            s.rod([d, x - 0.092, y], [d, x + 0.092, y], 0.042, ZINC);
        }
    }
    // Five lines between blocks, with the free end on the post side.
    for i in 0..5 {
        if !s.near() && i != 0 && i != 3 {
            continue;
        }
        let [d, x, y] = a.at(fixed, if i % 2 == 0 { r } else { -r });
        let x = x + (f64::from(i) - 2.) * 0.026;
        s.rod([d, x, y], [start[0], x, y], 0.007, SHADE);
    }
    let [d, x, y] = a.at(reach, 0.);
    s.rod([d, x, y], [d, x, foot], 0.010, SHADE);
    for side in [-1., 1.] {
        let x = x + side * GUIDE;
        s.rod([d, x, foot - 0.8], [d, x, y - 0.25], 0.012, STEEL);
    }
    if s.near() {
        for i in 0..plates {
            let y = foot + (f64::from(i) + 0.5) * IRON;
            let tint = if i % 2 == 0 { 0x646866 } else { 0x575b5b };
            s.b.pole(Mat::STEEL, d, x, y, 0.15, IRON, tint);
            // Shadow at the radial slit of each cast-iron disc.
            s.b.box_(Mat::BASE, d, x + 0.148, y, 0.006, IRON - 0.009, 0.03, 0x383c3c);
        }
    } else {
        let h = f64::from(plates) * IRON;
        s.b.pole(Mat::STEEL, d, x, foot + 0.5 * h, 0.15, h, 0x5e6261);
    }
}

/// KTX test-line variant only. Pass contact first and messenger second.
/// Both sets of pulleys face the same span. The inner load hangs from the
/// upper set. Do not also draw a common yoke or generic wheel at this post.
pub fn high_speed_tensioners(s: &Site<'_>, end: f64, levels: [f64; 2], yokes: [Point; 2]) -> bool {
    let Some(low) = Anchor::new(s.d, end, levels[0], yokes[0]) else { return false };
    let Some(high) = Anchor::new(s.d, end, levels[1], yokes[1]) else { return false };
    if low.sign != high.sign || high.level - low.level < 0.4 || low.level < 3.8 {
        return false;
    }
    let foot = low.level - 2.7;
    tackle(s, low, yokes[0], LOADS[0], foot);
    tackle(s, high, yokes[1], LOADS[1], foot);
    low.tie(s, LOADS[0].0, foot - 0.8, 0.405);
    true
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rigid {
    /// Short vertical porcelain on the T-section.
    T,
    /// Side-mounted long rod. Supply the centre x of the H-shaped drop.
    R { post: f64 },
    /// Alternating sheds on the 2016 test specimen, not a route default.
    RPrototype { post: f64 },
}

fn fits([x, y]: [f64; 2], top: f64, roll: f64, kind: Rigid) -> bool {
    if !x.is_finite() || !y.is_finite() || !top.is_finite() || !roll.is_finite() {
        return false;
    }
    match kind {
        Rigid::T => top - y > 0.36,
        Rigid::R { post } | Rigid::RPrototype { post } => top - y > 0.32 && (1.2..=2.9).contains(&(post - x).abs()),
    }
}

fn t_seat(s: &Site<'_>, [x, y]: [f64; 2], top: f64) {
    // T-section support in the Line 6 tunnel. The 254 mm porcelain
    // diameter is secondary-source data, the profile is estimated.
    let base = y + 0.027;
    let cap = base + 0.196;
    let head = top - 0.112;
    s.block([x, top - 0.056], [1.24, 0.112, 0.13], STEEL);
    s.block([x, (head + cap) * 0.5], [0.062, head - cap, 0.079], SHADE);
    s.b.pole(Mat::BASE, s.d, x, (base + cap) * 0.5, 0.066, cap - base, 0x978872);
    s.b.pole(Mat::BASE, s.d, x, base + 0.052, 0.127, 0.036, 0xcbbea6);
    if s.near() {
        s.b.pole(Mat::BASE, s.d, x, base + 0.118, 0.100, 0.028, 0xb4a78d);
        s.block([x, cap], [0.15, 0.034, 0.114], ZINC);
        for dx in [-0.48, 0.48] {
            s.block([x + dx, top - 0.018], [0.19, 0.036, 0.20], SHADE);
        }
    }
}

// KSR2016A087, fig. 2. Seventeen alternating skirts. Diameters scaled
// from the illustrated ratios, with the existing 0.70 m arm allowance.
static R_TEST: LazyLock<Pair> = LazyLock::new(|| {
    let radius = |px: f64| px * 0.5 * Glaze::Ac.length(false) / 864.;
    let (big, small) = (radius(242.), radius(201.));
    let mut profile = vec![v2(0.045, -0.5)];
    for i in 0..17 {
        let at = |t: f64| (f64::from(i) + t) * 0.90 / 17. - 0.45;
        profile.extend([v2(0.039, at(0.)), v2(if i % 2 == 0 { big } else { small }, at(0.40)), v2(0.039, at(0.66))]);
    }
    profile.push(v2(0.045, 0.5));
    let far = [v2(0.045, -0.5), v2(big, -0.41), v2(small, 0.), v2(big, 0.41), v2(0.045, 0.5)];
    Pair { near: Arc::new(LatheGeometry(&profile, &[7.]).bound()), mid: Arc::new(LatheGeometry(&far, &[5.]).bound()) }
});

fn r_seat(s: &Site<'_>, [x, y]: [f64; 2], top: f64, post: f64, prototype: bool) {
    let side = (post - x).signum();
    let axis = y + 0.109;
    let foot = axis - 0.13;
    let cap = top - 0.09;
    let center = (cap + foot) * 0.5;
    s.block([post, top - 0.045], [0.43, 0.09, 0.34], ZINC);
    if s.near() {
        for dx in [-0.077, 0.077] {
            s.block([post + dx, center], [0.025, cap - foot, 0.15], ZINC);
        }
        s.block([post, center], [0.149, cap - foot, 0.033], SHADE);
    } else {
        s.block([post, center], [0.17, cap - foot, 0.15], STEEL);
    }
    // Maintain a fixed insulator length. Only the arm between the front
    // ferrule and the sliding clamp changes length with the roof offset.
    let tail = post - side * 0.22;
    let nose = tail - side * Glaze::Ac.length(false);
    s.block([post - side * 0.15, axis], [0.15, 0.19, 0.18], SHADE);
    if prototype {
        s.spindle(&R_TEST, [nose, axis], [tail, axis], Glaze::Ac.length(false), 0x888d8c);
    } else {
        s.insulator([nose, axis], [tail, axis], Glaze::Ac);
    }
    let end = nose - side * 0.12;
    s.block([nose - side * 0.06, axis], [0.12, 0.18, 0.17], ZINC);
    let tip = x - side * 0.16;
    s.block([(tip + end) * 0.5, axis], [(end - tip).abs(), 0.072, 0.12], STEEL);
    s.block([x, y + 0.045], [0.10, 0.098, 0.13], SHADE);
}

/// Replace one roof suspension in the rigid conductor's seat loop. `seat`
/// is the banked clamp centre already computed there, not the bare copper.
/// Measure `top` at the suspension (T) or the side post (R).
pub fn rigid_support(s: &Site<'_>, seat: [f64; 2], top: f64, roll: f64, kind: Rigid) -> bool {
    if !s.d.is_finite() || !fits(seat, top, roll, kind) {
        return false;
    }
    let [w, h, l] = match kind {
        Rigid::T => [0.23, 0.055, 0.126],
        Rigid::R { .. } | Rigid::RPrototype { .. } => [0.168, 0.049, 0.202],
    };
    s.b.box_r(Mat::STEEL, s.d, seat[0], seat[1], w, h, l, ZINC, 0., 0., roll);
    match kind {
        Rigid::T => t_seat(s, seat, top),
        Rigid::R { post } => r_seat(s, seat, top, post, false),
        Rigid::RPrototype { post } => r_seat(s, seat, top, post, true),
    }
    true
}

/// R-bar test specimen only (KSR2016A087, figs. 1, 4 and 6).
/// No location on an in-service route is implied. Widths and lengths
/// are estimates from proportions. Leave a 2.4 m gap in the straight bar
/// centred on this site. `height` is the underside of the running copper.
pub fn rigid_separator(s: &Site<'_>, x: f64, height: f64) -> bool {
    if !s.d.is_finite() || !x.is_finite() || !height.is_finite() {
        return false;
    }
    let at = |d, dx, up| [s.d + d, x + dx, height + up];
    // Upper and lower pale insulating rods between the two metal heads.
    for up in [0.054, 0.155] {
        s.rod(at(-0.60, 0., up), at(0.60, 0., up), 0.025, 0xe3e1d9);
    }
    for end in [-1., 1.] {
        let d = s.d + end * 0.625;
        s.b.box_(Mat::BASE, d, x, height + 0.104, 0.108, 0.184, 0.13, ZINC);
        s.b.box_(Mat::BASE, s.d + end * 0.94, x, height + 0.083, 0.063, 0.10, 0.52, STEEL);
        s.rod(at(end * 1.20, 0., 0.014), at(end * 0.60, 0., 0.014), 0.014, 0x946345);
        if s.near() {
            for up in [0.054, 0.155] {
                s.rod(at(end * 0.50, 0., up), at(end * 0.57, 0., up), 0.036, STEEL);
            }
        }
        for side in [-1., 1.] {
            // The long and short skids swap sides at opposite ends. Their
            // upturned tips stand apart across the central insulating gap.
            let long = side == end;
            let dx = side * 0.111;
            let (tip, horn) = if long { (-0.061, -0.154) } else { (0.287, 0.396) };
            let p = |u, dx, up| at(end * u, dx, up);
            let copper = 0xaa714c;
            s.rod(p(0.82, 0., 0.014), p(0.62, dx, 0.014), 0.014, copper);
            s.rod(p(0.62, dx, 0.014), p(tip, dx, 0.014), 0.014, copper);
            s.rod(p(tip, dx, 0.014), p(horn, side * 0.20, 0.12), 0.014, copper);
            if s.near() {
                s.rod(p(0.59, 0., 0.13), p(0.53, dx, 0.022), 0.013, SHADE);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn rejected_mounts_leave_the_old_span_free_to_draw() {
        let b = batch();
        let s = Site { b: &b, d: 370., lod: Lod::Near };
        let yoke = [373.4, 3., 5.7];
        for plates in [0, 31] {
            assert!(!tensioner(&s, 3., 5.7, yoke, Tension::Wheel { plates }));
        }
        assert!(!tensioner(&s, 3., 5.7, [372., 3., 5.7], Tension::Spring));
        assert!(!high_speed_tensioners(&s, 3., [5.7, 7.1], [yoke, [366.6, 3., 7.1]]));
        assert!(!high_speed_tensioners(&s, 3., [5.7, 5.8], [yoke, [373.4, 3., 5.8]]));
        assert!(!section_insulator(&s, [369., 0., 5.5], [371., 0., 5.46], 5.2));
        assert!(!section_insulator(&s, [369., 0., 5.5], [369.7, 0., 5.5], 5.2));
        assert!(!rigid_support(&s, [0., 4.9], 5.21, 0., Rigid::T));
        assert!(!rigid_support(&s, [0., 4.9], 5.86, 0., Rigid::R { post: 0.9 }));
        assert!(!rigid_separator(&s, 0., f64::NAN));
        assert!(b.finish().draws.is_empty());
    }

    #[test]
    fn guide_rods_clear_the_loads_and_the_lower_fork() {
        for sign in [-1., 1.] {
            let anchor = Anchor::new(370., sign * 3., 5.91, [370. + sign * 3.4, sign * 2.6, 5.89]).unwrap();
            let hub = anchor.at(HUB, -DRUM);
            let cable = anchor.at(HANG, -DRUM);
            assert!(((hub[0] - cable[0]).abs() - RIM).abs() < 1e-8);
            assert!((hub[2] + DRUM - anchor.level).abs() < 1e-8);
            let [(far, contact), (near, messenger)] = LOADS;
            assert!(far - near > 0.30);
            assert_eq!((contact, messenger), (10, 7));
            for x in [0.15, GUIDE + 0.012] {
                assert!(x < RAIL - 0.021);
            }
            assert!(OUTER_GUIDE - 0.014 > 0.25);
        }
    }

    #[test]
    fn prototype_has_nine_broad_and_eight_narrow_sheds() {
        let peaks = |px: f64| {
            let r = px * Glaze::Ac.length(false) / (864. * 2.);
            R_TEST.near.vertices.iter().filter(|v| (v.p().z - r).abs() < 1e-6).count()
        };
        // Each ring has two coincident vertices at azimuth zero.
        assert_eq!((peaks(242.), peaks(201.)), (18, 16));
    }

    #[test]
    fn a_longer_air_gap_moves_the_links_but_keeps_the_insulator_length() {
        let scene = batch();
        for turn in [None, Some([400., 3.8])] {
            for (gap, h) in [(1.20, 5.08), (1.85, 5.20)] {
                let b = Batch::new(&scene.course, &scene.kit, "section").turned(turn);
                let s = Site { b: &b, d: 370., lod: Lod::Near };
                let a = [370., -0.03, h + 0.34];
                let z = [370. + gap, 0.02, h + 0.31];
                assert!(section_insulator(&s, a, z, h));
                let mut found = false;
                for draw in b.finish().draws {
                    let Shape::Standard(g) = &draw.shape else { panic!() };
                    if g.triangles() == 14 * (3 * 11 + 3) {
                        let matrix = draw.instances[0].matrix();
                        let p = *v3(0., -0.5, 0.).apply_matrix4(matrix);
                        let q = *v3(0., 0.5, 0.).apply_matrix4(matrix);
                        assert!((p.distance_to(q) - 0.96).abs() < 0.0002);
                        found = true;
                    }
                }
                assert!(found);
            }
        }
    }

    #[test]
    fn fittings_mirror_and_keep_their_mid_distance_profiles() {
        let scene = batch();
        for side in [-1., 1.] {
            let mut last = usize::MAX;
            for lod in [Lod::Near, Lod::Mid] {
                let b = Batch::new(&scene.course, &scene.kit, "end fittings");
                let s = Site { b: &b, d: 370., lod };
                let post = 3. * side;
                let low = [370. + 3.4 * side, post - side * 0.32, 5.78];
                let high = [low[0], low[1], low[2] + 1.4];
                assert!(tensioner(&s, post, 5.8, low, Tension::Wheel { plates: 17 }));
                assert!(tensioner(&s, post, 5.8, low, Tension::Spring));
                assert!(high_speed_tensioners(&s, post, [5.8, 7.2], [low, high]));
                for kind in [Rigid::T, Rigid::R { post: 1.34 * side }, Rigid::RPrototype { post: 2.9 * side }] {
                    assert!(rigid_support(&s, [0., 4.89], 5.86, side * 0.04, kind));
                }
                assert!(rigid_separator(&s, 0., 4.75));
                let mut triangles = 0;
                for draw in b.finish().draws {
                    let Shape::Standard(g) = &draw.shape else { panic!() };
                    triangles += g.triangles() * draw.instances.len().max(1);
                    for instance in &draw.instances {
                        assert!(instance.matrix().elements.iter().all(|x| x.is_finite()));
                    }
                }
                assert!(triangles > 0 && triangles < last);
                last = triangles;
            }
        }
    }
}
