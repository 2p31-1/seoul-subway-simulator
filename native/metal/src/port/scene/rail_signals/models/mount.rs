//! What carries a head: a concrete post with a ladder, a low steel post, or a
//! hanger under a gantry. The gantry itself belongs to the overhead line.
use super::super::{Kind, Mount, Site};
use super::Stand;
use super::head::BACK;
use super::layout::{Body, Layout};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::UNITS;
use crate::scene::props::form::{Form, MATTE, Made};
use std::sync::LazyLock;

/// Pale concrete, white paint, galvanised steel.
const CONCRETE: u32 = 0xc6c1b3;
const PALE: u32 = 0xd3d5d0;
const CREAM: u32 = 0xcfc7ae;
const ZINC: u32 = 0x858b8b;
const TREAD: u32 = 0x61666a;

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
        (Mount::Shared | Mount::Hung, _) => None,
        (Mount::Ground, _) | (_, Kind::Shunt { .. } | Kind::Calling) => Some(slim),
        _ => Some(Post { radius: 0.065, tall: true }),
    }
}
/// The pointed plastic cap of the posts, dark in the photographs. A unit is the radius of the post.
static CAP: LazyLock<Made> = LazyLock::new(|| {
    let mut f = Form::default();
    let profile = [(1.14, 0.), (1.14, 0.45), (0.72, 0.8), (0.95, 1.4), (0.62, 2.2), (0.3, 3.), (0.16, 3.4), (0., 3.8)];
    f.turned(MATTE, 0x3a322e, [0., 0., 0.], &profile, 10);
    f.done()
});
/// Offset of the stile of the ladder.
const STILE: f64 = 0.205;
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
/// The cream cable box under a running signal, and its height with the gap above.
pub const JOINT: f64 = 0.15;
pub fn joint(site: &Site) -> bool {
    matches!((site.kind, site.mount), (Kind::Main { .. }, Mount::Post))
}

pub fn draw(s: &Stand, site: &Site, shape: &Layout) {
    if let Some(p) = post(site.kind, site.mount) {
        stand(s, site, shape, p);
    }
    let [half, low, high] = shape.body.edges();
    let [low, high] = [low + site.low, high + site.low];
    // Two bars behind the body, held by the post or by the hanger.
    let bars = [low + (high - low) * 0.22, low + (high - low) * 0.78];
    let wide = match shape.body {
        Body::Pill { .. } => half * 0.7,
        Body::Shunt { .. } | Body::Letter | Body::Narrow { .. } => half * 1.2,
        // Inside the round ends at both heights.
        _ => half * 1.3,
    };
    for y in bars {
        s.block(Mat::STEEL, [0., y, BACK - 0.018], [wide, 0.05, 0.036], PALE);
    }
    if site.mount == Mount::Hung {
        hanger(s, site, wide / 2. - 0.03, bars[0] - 0.05);
        return;
    }
    // A post of another head may be thinner, so the clamps reach well into it.
    let start = post(site.kind, site.mount).map_or(0.04, |p| p.radius - 0.02);
    for y in bars {
        s.block(Mat::STEEL, [0., y, (start + BACK - 0.03) / 2.], [0.09, 0.05, BACK - 0.03 - start], 0x74797b);
    }
}
fn stand(s: &Stand, site: &Site, shape: &Layout, p: Post) {
    let [_, edge, high] = shape.body.edges();
    let foot = site.base - 0.39;
    let top = tip(site, shape, p);
    let r = p.radius;
    let (key, tint) = if p.tall { (Mat::CEMENT, CONCRETE) } else { (Mat::PAINT, PALE) };
    let round = if p.tall { &UNITS.pillar } else { &UNITS.tube };
    s.shape(round, key, [0., (foot + top) / 2., 0.], [2. * r, top - foot, 2. * r], tint);
    CAP.scaled(s.b, s.at([0., top, 0.]), s.yaw, crate::geom::v3(r, r, r), 0xffffff);
    let w = if p.tall { 0.42 } else { 0.3 };
    s.block(Mat::CEMENT, [0., (foot + site.base + 0.04) / 2., 0.], [w, site.base + 0.04 - foot, w], 0x858581);
    if joint(site) {
        s.block(Mat::PAINT, [0., site.low + edge - JOINT / 2., r + 0.01], [0.14, 0.11, 0.08], CREAM);
    }
    // The rest is for heads that nobody reaches from the ground.
    let deck = site.low + edge - 0.72;
    if !p.tall || deck < site.base + 1. {
        return;
    }
    // Rungs from the post to a single stile on its right, up beside the head. Est.
    let up = site.low + high - 0.2;
    let foot = site.base + 0.15;
    let z = -0.03;
    s.shape(&UNITS.tube, Mat::STEEL, [STILE, (foot + up) / 2., z], [0.024, up - foot, 0.024], ZINC);
    let rungs = js::floor((up - foot - 0.05) / 0.305) as usize + 1;
    for i in 0..rungs {
        s.block(Mat::STEEL, [(r + STILE) / 2. - 0.01, foot + 0.05 + i as f64 * 0.305, z], [STILE - r + 0.02, 0.02, 0.02], ZINC);
    }
    // A small deck behind the post on two brackets.
    s.block(Mat::STEEL, [0., deck, -r - 0.15], [0.40, 0.03, 0.30], TREAD);
    for o in [-0.15, 0.15] {
        s.block(Mat::STEEL, [o, deck - 0.035, -r - 0.10], [0.03, 0.04, 0.36], ZINC);
    }
    s.block(Mat::STEEL, [0., deck - 0.035, -r - 0.012], [0.33, 0.04, 0.03], ZINC);
    for share in [0.12, 0.5, 0.88] {
        let y = site.base + (up - site.base) * share;
        s.shape(&UNITS.tube, Mat::STEEL, [0., y, 0.], [2. * r + 0.02, 0.05, 2. * r + 0.02], 0xa4a7a3);
    }
}
/// Two flats from the underside of the gantry to the lower bar, joined at the top.
fn hanger(s: &Stand, site: &Site, side: f64, low: f64) {
    let side = js::max(0.06, side);
    // Without a height the straps end just over the head.
    let top = js::max(site.top, low + 0.2);
    let z = BACK - 0.05;
    for o in [-side, side] {
        s.block(Mat::STEEL, [o, (low + top) / 2., z], [0.05, top - low, 0.03], PALE);
    }
    s.block(Mat::STEEL, [0., top - 0.01, z], [side * 2. + 0.05, 0.02, 0.2], ZINC);
    s.block(Mat::STEEL, [0., top - 0.05, z], [side * 2., 0.05, 0.02], ZINC);
}
