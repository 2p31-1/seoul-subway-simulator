//! What carries a head: a concrete post with a ladder, a low steel post, a hanger
//! under a gantry or arms from the wall of a tunnel. The gantry itself belongs to the
//! overhead line.
use super::super::{Kind, Mount, Site};
use super::Stand;
use super::head::BACK;
use super::layout::{Body, Layout};
use crate::geom::Geometry;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::UNITS;
use crate::scene::props::form::{Form, MATTE, Made};
use crate::scene::rail_ground::{AIR, ground_beside};
use crate::scene::wayside::drawn_beside;
use std::sync::{Arc, LazyLock};

/// Pale concrete, white paint, galvanised steel. The last is drawn with `BASE`, as
/// `STEEL` throws the headlamps back like a mirror.
const CONCRETE: u32 = 0xc6c1b3;
const PALE: u32 = 0xd3d5d0;
const CREAM: u32 = 0xcfc7ae;
const ZINC: u32 = 0x858b8b;
const TREAD: u32 = 0x61666a;

/// Radius of the post of a running signal.
const TALL: f64 = 0.065;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Post {
    pub radius: f64,
    /// Round concrete with a ladder and a deck, as the specification of `layout`
    /// asks for within stations, instead of a painted steel tube. 0.13 m across, est.
    pub tall: bool,
}
pub fn post(kind: Kind, mount: Mount) -> Option<Post> {
    let slim = Post { radius: 0.057, tall: false };
    match (mount, kind) {
        (Mount::Shared | Mount::Hung | Mount::Wall, _) => None,
        (Mount::Ground, _) | (_, Kind::Shunt { .. } | Kind::Calling) => Some(slim),
        _ => Some(Post { radius: TALL, tall: true }),
    }
}
/// The pointed plastic cap of the posts, dark in the photographs. A unit is the radius of the post.
static CAP: LazyLock<Made> = LazyLock::new(|| {
    let mut f = Form::default();
    let profile = [(1.14, 0.), (1.14, 0.45), (0.72, 0.8), (0.95, 1.4), (0.62, 2.2), (0.3, 3.), (0.16, 3.4), (0., 3.8)];
    f.turned(MATTE, TIP, [0., 0., 0.], &profile, 10);
    f.done()
});
pub const TIP: u32 = 0x3a322e;
/// The same cap from afar.
pub const CONE: [(f64, f64); 3] = [(1.14, 0.), (0.95, 1.4), (0., POINT)];
/// Offsets of the two stiles of the ladder. It stands beside the post in photographs of
/// Daegok, Hanyang Univ. at Ansan, Cheonan, Oido and Sangbong, a third of the plate of the
/// signal wide, and arms hold it. Here it keeps within the width of the plate, so it is
/// closer to the post than there.
const STILES: [f64; 2] = [0.078, 0.208];
/// The middle of the ladder from the axis of the post.
const BEHIND: f64 = -0.03;
/// Height of the cap.
const POINT: f64 = 3.8;

/// The highest point of the post with its cap.
pub fn summit(site: &Site, shape: &Layout) -> Option<f64> {
    let p = post(site.kind, site.mount)?;
    Some(tip(site, shape, p) + POINT * p.radius)
}
/// Where the cap sits.
fn tip(site: &Site, shape: &Layout, p: Post) -> f64 {
    site.low + shape.body.edges()[2] + super::plate::over(site) + if p.tall { 0.3 } else { 0.1 }
}
/// Height of the cap over the lowest lamp and the radius of its post.
pub fn cap(site: &Site, shape: &Layout) -> Option<[f64; 2]> {
    let p = post(site.kind, site.mount)?;
    Some([tip(site, shape, p) - site.low, p.radius])
}
/// The cream cable box under a running signal and under the route indicator on the
/// same post, and its height with the gap above.
pub const JOINT: f64 = 0.15;
pub fn joint(site: &Site) -> bool {
    matches!(
        (site.kind, site.mount),
        (Kind::Main { .. }, Mount::Post) | (Kind::RouteRows | Kind::RouteText, Mount::Shared)
    )
}

pub fn draw(s: &Stand, site: &Site, shape: &Layout) {
    if let Some(p) = post(site.kind, site.mount) {
        stand(s, site, shape, p);
    } else if joint(site) {
        cable_box(s, site, shape, TALL);
    }
    let (wide, bars) = bars(site, shape);
    for y in bars {
        s.block(Mat::BASE, [0., y, BACK - 0.018], [wide, 0.05, 0.036], PALE);
    }
    if site.mount == Mount::Hung {
        hanger(s, site, wide / 2. - 0.03, bars[0] - 0.05, true);
        return;
    }
    if site.mount == Mount::Wall {
        return arms(s, site, bars);
    }
    // A post of another head may be thinner, so the clamps reach well into it.
    let start = post(site.kind, site.mount).map_or(0.04, |p| p.radius - 0.02);
    for y in bars {
        s.block(Mat::BASE, [0., y, (start + BACK - 0.03) / 2.], [0.09, 0.05, BACK - 0.03 - start], 0x74797b);
    }
}
/// Two bars behind the body, held by the post or by the hanger: their width, and
/// the middles over the rails.
fn bars(site: &Site, shape: &Layout) -> (f64, [f64; 2]) {
    let [half, low, high] = shape.body.edges();
    let wide = match shape.body {
        Body::Pill { .. } => half * 0.7,
        Body::Shunt { .. } | Body::Letter | Body::Narrow { .. } => half * 1.2,
        // Inside the round ends at both heights.
        _ => half * 1.3,
    };
    (wide, [0.22, 0.78].map(|share| site.low + low + (high - low) * share))
}
/// The mount from afar: post, foot, cable box, deck and the stiles of the ladder without
/// its rungs, the cap being part of `head::plain`.
pub fn plain(s: &Stand, site: &Site, shape: &Layout) {
    let (wide, bars) = bars(site, shape);
    if site.mount == Mount::Hung {
        // The straps of the hanger hide the bars.
        hanger(s, site, wide / 2. - 0.03, bars[0] - 0.05, false);
        return;
    }
    for y in bars {
        s.block(Mat::BASE, [0., y, BACK - 0.018], [wide, 0.05, 0.036], PALE);
    }
    if site.mount == Mount::Wall {
        return arms(s, site, bars);
    }
    let Some(p) = post(site.kind, site.mount) else {
        if joint(site) {
            cable_box(s, site, shape, TALL);
        }
        return;
    };
    let (foot, top, r) = (site.base - 0.39, tip(site, shape, p), p.radius);
    shaft(s, p, &UNITS.octagon, foot, top);
    footing(s, site, p);
    if joint(site) {
        cable_box(s, site, shape, r);
    }
    if let Some(y) = deck(site, shape, p) {
        s.block(Mat::BASE, [0., y, -r - 0.15], [0.40, 0.03, 0.30], TREAD);
        let [foot, up] = stile(site, shape);
        for x in STILES {
            s.block(Mat::BASE, [site.ladder * x, (foot + up) / 2., BEHIND], [0.024, up - foot, 0.024], ZINC);
        }
    }
}
/// The lower and the upper end of the ladder.
fn stile(site: &Site, shape: &Layout) -> [f64; 2] {
    [site.base + 0.15, site.low + shape.body.edges()[2] - 0.2]
}
fn shaft(s: &Stand, p: Post, round: &Arc<Geometry>, foot: f64, top: f64) {
    let (key, tint) = if p.tall { (Mat::CEMENT, CONCRETE) } else { (Mat::PAINT, PALE) };
    s.shape(round, key, [0., (foot + top) / 2., 0.], [2. * p.radius, top - foot, 2. * p.radius], tint);
}
/// The width of the concrete under a post.
pub fn sole(p: Post) -> f64 {
    if p.tall { 0.42 } else { 0.3 }
}
/// The concrete under a post. Where a lower road beside the bank takes the shoulder
/// away it goes on into the ground, as under the boards (`wayside_boards.rs`). On the
/// viaducts of the fork south of Guro and of Guil it is held by the edge of the deck.
fn footing(s: &Stand, site: &Site, p: Post) {
    /// How far it goes into the ground. An estimate.
    const DEEP: f64 = 0.15;
    let (c, w, usual) = (&*s.b.course, sole(p), site.base - 0.39);
    let ground = if drawn_beside(c, site.d).is_empty() { ground_beside(c, site.d, site.x, w / 2.) } else { None };
    let foot = ground.filter(|y| *y < usual - AIR).map_or(usual, |y| y - DEEP);
    s.block(Mat::CEMENT, [0., (foot + site.base + 0.04) / 2., 0.], [w, site.base + 0.04 - foot, w], 0x858581);
}
fn cable_box(s: &Stand, site: &Site, shape: &Layout, r: f64) {
    s.block(Mat::PAINT, [0., site.low + shape.body.edges()[1] - JOINT / 2., r + 0.01], [0.14, 0.11, 0.08], CREAM);
}
/// The height of the deck of a head that nobody reaches from the ground.
fn deck(site: &Site, shape: &Layout, p: Post) -> Option<f64> {
    let y = site.low + shape.body.edges()[1] - 0.72;
    (p.tall && y >= site.base + 1.).then_some(y)
}
fn stand(s: &Stand, site: &Site, shape: &Layout, p: Post) {
    let foot = site.base - 0.39;
    let top = tip(site, shape, p);
    let r = p.radius;
    shaft(s, p, if p.tall { &UNITS.pillar } else { &UNITS.tube }, foot, top);
    CAP.scaled(s.b, s.at([0., top, 0.]), s.yaw, crate::geom::v3(r, r, r), 0xffffff);
    footing(s, site, p);
    if joint(site) {
        cable_box(s, site, shape, r);
    }
    let Some(deck) = deck(site, shape, p) else { return };
    // Up beside the head.
    let [foot, up] = stile(site, shape);
    let (side, z) = (site.ladder, BEHIND);
    for x in STILES {
        s.shape(&UNITS.tube, Mat::BASE, [side * x, (foot + up) / 2., z], [0.024, up - foot, 0.024], ZINC);
    }
    let [inner, outer] = STILES;
    let rungs = js::floor((up - foot - 0.05) / 0.305) as usize + 1;
    for i in 0..rungs {
        s.block(Mat::BASE, [side * (inner + outer) / 2., foot + 0.05 + i as f64 * 0.305, z], [outer - inner, 0.02, 0.02], ZINC);
    }
    // A small deck behind the post on two brackets.
    s.block(Mat::BASE, [0., deck, -r - 0.15], [0.40, 0.03, 0.30], TREAD);
    for o in [-0.15, 0.15] {
        s.block(Mat::BASE, [o, deck - 0.035, -r - 0.10], [0.03, 0.04, 0.36], ZINC);
    }
    s.block(Mat::BASE, [0., deck - 0.035, -r - 0.012], [0.33, 0.04, 0.03], ZINC);
    for share in [0.12, 0.5, 0.88] {
        let y = site.base + (up - site.base) * share;
        s.shape(&UNITS.tube, Mat::BASE, [0., y, 0.], [2. * r + 0.02, 0.05, 2. * r + 0.02], 0xa4a7a3);
        // The arm from the band to the ladder.
        s.block(Mat::BASE, [side * outer / 2., y, z], [outer, 0.03, 0.03], ZINC);
    }
}
/// Two arms from the wall of a tunnel behind the head, and the plate that they end on.
/// 철도건설공사 전문시방서 (신호편, 2017.7) has brackets on the wall there and no posts.
/// Their shape is est.
fn arms(s: &Stand, site: &Site, bars: [f64; 2]) {
    let (wall, z) = (-site.top, BACK - 0.055);
    for y in bars {
        s.block(Mat::BASE, [(wall - 0.04) / 2. + 0.03, y, z], [0.10 - wall, 0.05, 0.04], ZINC);
    }
    let (y, high) = ((bars[0] + bars[1]) / 2., bars[1] - bars[0]);
    s.block(Mat::BASE, [0., y, z], [0.05, high, 0.036], ZINC);
    s.block(Mat::BASE, [wall + 0.008, y, z], [0.016, high + 0.16, 0.16], ZINC);
}
/// Two flats from the underside of the gantry to the lower bar, joined at the top.
fn hanger(s: &Stand, site: &Site, side: f64, low: f64, near: bool) {
    let side = js::max(0.06, side);
    // Without a height the straps end just over the head.
    let top = js::max(site.top, low + 0.2);
    let z = BACK - 0.05;
    for o in [-side, side] {
        s.block(Mat::BASE, [o, (low + top) / 2., z], [0.05, top - low, 0.03], PALE);
    }
    s.block(Mat::BASE, [0., top - 0.01, z], [side * 2. + 0.05, 0.02, 0.2], ZINC);
    if near {
        s.block(Mat::BASE, [0., top - 0.05, z], [side * 2., 0.05, 0.02], ZINC);
    }
}
