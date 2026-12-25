//! The two-lamp signals at the end of Gyeyang on Incheon Line 1 towards Ara, the only
//! ones of this kind that photographs place. `wayside.rs` draws them.
//!
//! One stands outside the road for Ara (Naver blog gtree5115 224476542325). Another is
//! outside the road for Songdo and faces the same way (digmon2001 223925333863, with the
//! mouth of the tunnel ahead). Red is the lower lamp of both. Est.: the distance from
//! the platform, and the sizes, which go by the gauge of the road beside the first one.
use super::places::{fit, level, mast, rails};
use crate::course::Course;
use crate::scene::turnout::platform_end;
use crate::scene::way::gap_at;
use crate::scene::wayside_plan::{Signal, SignalRole, WaysidePlan, WaysideSite};

/// The lower lamp over the rails, and from there to the upper one.
pub const LOW: f64 = 2.4;
pub const PITCH: f64 = 0.22;
/// Width of the box under the lamps, the widest part.
pub const BOX: f64 = 0.50;
/// Room to either side of the post, and up to the top of the head.
const HALF: f64 = BOX / 2. + 0.01;
const TOP: f64 = LOW + PITCH + 0.2;
/// Beyond the end of the platform, and steps to get clear of a mast.
const FIRST: f64 = 6.;
const STEP: f64 = 1.4;

#[derive(Clone, Copy, Debug)]
pub struct Head {
    /// The signal of the plan that starts there, at the place of this head.
    pub signal: Signal,
    /// The same where the plan has it. The equipment in the cab knows it by that place.
    pub start: Signal,
    pub x: f64,
    /// The rails of its road over those of the course.
    pub up: f64,
    /// On the road of the trains that come in. Nothing leaves that way here.
    pub rest: bool,
}

pub fn heads(c: &Course) -> Vec<Head> {
    if c.line.code != "Ka" {
        return vec![];
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "I110" && !s.absent) else { return vec![] };
    // Ara is before Gyeyang along the line.
    let side = -c.dir;
    let end = platform_end(c, st, side);
    let reverse = side < 0.;
    let plan = WaysidePlan::of(c);
    let starts = plan.sites.iter().filter_map(|s| match s {
        WaysideSite::Signal(h) if h.reverse == reverse && h.station == st.index && (h.d - end) * side > 0. => Some(*h),
        _ => None,
    });
    let Some(start) = starts.min_by(|a, b| (a.d - end).abs().total_cmp(&(b.d - end).abs())) else { return vec![] };
    let Some(d) = (0..8).map(|i| end + side * (FIRST + i as f64 * STEP)).find(|d| !mast(c, *d)) else { return vec![] };
    let gap = gap_at(c, d);
    let rails = rails(c, d);
    // Left of the course are its own trains, and beyond the gap those the other way. The
    // roads are 3.4 m apart here, too close for `post_position` to look for the far one.
    let head = |far: bool| {
        let (road, dir) = if far { (gap, -1.) } else { (0., 1.) };
        let x = fit(c, d, road, dir, HALF, TOP, &rails)?;
        let up = if far { level(c, d, gap) } else { 0. };
        Some(Head { signal: Signal { d, role: SignalRole::Route, ..start }, start, x, up, rest: far != reverse })
    };
    [reverse, !reverse].into_iter().filter_map(head).collect()
}

/// Incheon Line 1 there and back.
#[cfg(test)]
pub(crate) fn courses() -> [std::sync::Arc<Course>; 2] {
    use crate::seoul::network::{Database, departure, seoul_network};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let network = seoul_network(&db);
    let line = network.iter().find(|l| l.code == "Ka").unwrap();
    [1., -1.].map(|dir| {
        let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
        let (plan, tracks) = departure(&db, "Ka", start, dir, None, None);
        std::sync::Arc::new(Course::new(&plan.line, dir, &tracks))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::js;
    use crate::scene::turnout::platform_reach;

    #[test]
    fn both_ways_see_two_heads_clear_of_the_trains() {
        let [down, up] = courses();
        let world = |c: &Course| -> Vec<([f64; 2], bool)> {
            let place = |h: &Head| {
                let p = c.place(h.signal.d, h.x * c.layout_sign(h.signal.d), 0.);
                ([p.x, p.z], h.rest)
            };
            heads(c).iter().map(place).collect()
        };
        for c in [&down, &up] {
            for h in heads(c) {
                println!("{:+} {h:?}", c.dir);
                let d = h.signal.d;
                let room = c.line.train.width / 2. + HALF;
                assert!(rails(c, d).iter().all(|x| (x - h.x).abs() >= room), "{h:?}");
                let st = c.nearest(d);
                assert_eq!(st.stop.code, "I110");
                assert!((d - st.d).abs() > platform_reach(c, st, d - st.d) + 1.2);
                // Trains towards Ara read both.
                assert_eq!(h.signal.reverse, c.dir > 0.);
                // The boards stand on the same side of the road.
                for s in &WaysidePlan::of(c).sites {
                    if let WaysideSite::Marker(m) = s {
                        assert!(h.x > 0. || (m.post.unwrap_or(m.d) - d).abs() > 0.8, "{m:?}");
                    }
                }
            }
        }
        let (a, b) = (world(&down), world(&up));
        assert_eq!([a.len(), b.len()], [2, 2]);
        for (p, rest) in &a {
            let same = |(q, r): &([f64; 2], bool)| r == rest && js::hypot(&[q[0] - p[0], q[1] - p[1]]) < 0.3;
            assert!(b.iter().any(same), "{a:?} {b:?}");
        }
    }
}
