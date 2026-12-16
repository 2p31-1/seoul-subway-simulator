//! K1 Gyeongin twin islands, Gaebong (143) to Dongincheon (160).
//! Web: src/seoul/gyeongin-platforms.ts (measured island widths) and
//! src/scene/gyeongin-station.ts (express faces: screens at the booked
//! express stops, a rail fence elsewhere). Road order from the local cab:
//! local | island | express express | island | local. The native export
//! carries only the two local roads, so scenery adds the middle pair at
//! sidingAt / gap - sidingAt and keeps the space between the islands open.
use super::{
    Frame, INNER_RAIL, Mesh, RAIL_HEAD, REFLECT, Route, Stop, block, hash, level, offset, sleeper,
    strip, track,
};
use crate::route::Gyeongin;

pub(super) const EDGE: f32 = 1.61;
// Below this pitch the express bed overlaps the local one (two 1.6 m
// shoulders); draw only the converging rails, as in a turnout.
const BED: f32 = 3.25;
// Two full sleeper lengths (2 × 1.24 m) before inner ties stop overlapping.
const TIES: f32 = 2.48;
const CANOPY: u32 = 0x77766f;

#[derive(Clone, Copy, Debug)]
pub(super) struct Twin {
    /// Local road to express road at the platform (web sidingAt).
    pub siding: f32,
    /// The express face has a rail fence instead of screen doors.
    pub fenced: bool,
}

impl Twin {
    pub(super) fn at(route: &Route, stop: &Stop) -> Option<Self> {
        if route.code != "K1" {
            return None;
        }
        stop.twin.map(|[siding, fence]| Self {
            siding,
            fenced: fence != 0.,
        })
    }

    /// Half of one island: faces meet on its centreline, like any island.
    pub(super) fn deck(self) -> f32 {
        (self.siding - 2. * EDGE) * 0.5
    }

    /// Faces 0 and 1 board the local roads (as on every island); 2 and 3
    /// are the inner faces on the express roads, each facing its island.
    pub(super) fn face(self, f: Frame, k: i32) -> (f32, f32) {
        let s = f.side;
        match k {
            0 => (s * EDGE, s),
            1 => (offset(f) - s * EDGE, -s),
            2 => (s * (self.siding - EDGE), -s),
            _ => (offset(f) - s * (self.siding - EDGE), s),
        }
    }

    pub(super) fn express_face(k: i32) -> bool {
        k >= 2
    }

    /// Screen doors on this face (screens must already be installed).
    pub(super) fn screened(self, k: i32) -> bool {
        !(self.fenced && Self::express_face(k))
    }

    /// One canopy per island instead of a roof across all four roads.
    /// It stops 0.4 m short of each track centre and leaves the express
    /// pair open to the sky (Songnae, Jungdong and Bupyeong photographs).
    pub(super) fn roof(self, m: &mut Mesh, a: Frame, b: Frame, roof: f32, post: bool) {
        let half = self.deck() + 1.2;
        for centre in [
            a.side * self.siding * 0.5,
            offset(a) - a.side * self.siding * 0.5,
        ] {
            level(m, a, b, centre - half, centre + half, roof, CANOPY);
            if post {
                block(
                    m,
                    a,
                    [centre, roof - 0.24, 0.],
                    [2. * half, 0.49, 0.48],
                    0x868482,
                );
            }
        }
    }
}

// Jungdong platform photo (fnnews 202602140727297882), web expressFence:
// three rails, 2.15 m posts with yellow wraps, set 0.24 m behind the lip so
// the tactile strip stays exposed. Kept clear of the 1.61 m train envelope.
pub(super) fn fence(m: &mut Mesh, a: Frame, b: Frame, edge: f32, s: f32, floor: f32, bay: i32) {
    const STEEL: u32 = 0xa9aaa5;
    let x = edge + s * 0.24;
    for h in [0.28, 0.69, 1.14] {
        m.beam(
            a.at(x, floor + h, 0.),
            b.at(x, floor + h, 0.),
            0.048,
            0.044,
            STEEL,
        );
    }
    let length = (b.p - a.p).length();
    for j in 1..12 {
        let z = length * j as f32 / 12.;
        block(m, a, [x, floor + 0.485, z], [0.017, 0.406, 0.017], STEEL);
    }
    // Alternate one and two posts so the pitch averages 2.5 m per bay.
    let posts: &[f32] = if bay % 2 == 0 { &[0.] } else { &[0., 2.5] };
    for &z in posts {
        block(m, a, [x, floor + 0.034, z], [0.15, 0.035, 0.15], 0x858781);
        block(m, a, [x, floor + 0.58, z], [0.058, 1.15, 0.058], STEEL);
        block(m, a, [x, floor + 0.909, z], [0.086, 0.392, 0.086], 0x212126);
        for h in [0.81, 0.97] {
            block(m, a, [x, floor + h, z], [0.092, 0.074, 0.093], 0xf3c332);
        }
    }
}

/// The middle pair as a frame whose two roads are the express axes.
fn inner(f: Frame, siding: f32) -> Frame {
    Frame {
        p: f.at(f.side * siding, 0., 0.),
        gap: (f.gap - 2. * siding).max(0.),
        ..f
    }
}

fn siding(route: &Route, d: f32) -> Option<(&Gyeongin, f32)> {
    let g = route.gyeongin.as_ref()?;
    let s = g.siding(d);
    (s > 0.02).then_some((g, s))
}

/// Express-road axes (cab x) at `d`, if the middle pair is present.
#[cfg(test)]
pub(super) fn axes(route: &Route, f: Frame, d: f32) -> Option<[f32; 2]> {
    let (_, s) = siding(route, d)?;
    Some([f.side * s, offset(f) - f.side * s])
}

// Running rails of one road from axis x (at a) to axis u (at b).
fn road(m: &mut Mesh, a: Frame, b: Frame, x: f32, u: f32) {
    for sign in [-1., 1.] {
        let off = sign * (INNER_RAIL + RAIL_HEAD * 0.5);
        let (p, q) = (x + off, u + off);
        strip(
            m,
            a,
            b,
            p - 0.035,
            q - 0.035,
            -0.147,
            -0.147,
            0.07,
            0.,
            0x694735,
        );
        for s in [-1., 1.] {
            strip(
                m,
                a,
                b,
                p + s * 0.035,
                q + s * 0.035,
                -0.147,
                -0.147,
                0.,
                0.147,
                0x664539,
            );
        }
        strip(
            m,
            a,
            b,
            p - 0.035,
            q - 0.035,
            0.,
            0.,
            0.07,
            0.,
            0xc2c1bf | REFLECT,
        );
    }
}

fn rails(m: &mut Mesh, a: Frame, b: Frame) {
    for k in [0., 1.] {
        road(m, a, b, offset(a) * k, offset(b) * k);
    }
}

// Web gaebongJunction: each link eases from its express road to the local
// road between `start` and `end`; the blade is trimmed 2.1 m at each end.
fn crossovers(m: &mut Mesh, route: &Route, d: f32, a: Frame, b: Frame) {
    let Some(g) = route.gyeongin.as_ref() else {
        return;
    };
    let Some([start, end]) = g.cross else { return };
    let (lo, hi) = (start.min(end) + 2.1, start.max(end) - 2.1);
    if d + 5. <= lo || d >= hi {
        return;
    }
    let turn = |d: f32| {
        let t = ((d - start) / (end - start)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let (p, q) = (d.max(lo), (d + 5.).min(hi));
    let frame = |t: f32| {
        let w = (t - d) / 5.;
        Frame {
            p: a.p.lerp(b.p, w),
            gap: a.gap + (b.gap - a.gap) * w,
            ..a
        }
    };
    let (u, v) = (frame(p), frame(q));
    let reach = |t: f32| g.siding(t) * (1. - turn(t));
    road(m, u, v, u.side * reach(p), v.side * reach(q));
    road(
        m,
        u,
        v,
        offset(u) - u.side * reach(p),
        offset(v) - v.side * reach(q),
    );
}

/// Middle pair for one 5 m segment: bed, rails and contact wires.
pub(super) fn tracks(m: &mut Mesh, route: &Route, d: f32, a: Frame, b: Frame, slab: bool, i: i32) {
    let (sa, sb) = match (siding(route, d), siding(route, d + 5.)) {
        (Some((_, p)), Some((_, q))) => (p, q),
        (Some((_, p)), None) => (p, 0.),
        (None, Some((_, q))) => (0., q),
        (None, None) => return,
    };
    let (u, v) = (inner(a, sa), inner(b, sb));
    if sa.min(sb) >= BED {
        track(m, u, v, 0., slab, hash(i, 5));
        track(m, u, v, 1., slab, hash(i, 6));
    } else {
        rails(m, u, v);
    }
    crossovers(m, route, d, a, b);
    if a.wire > 0. && b.wire > 0. {
        for road in [0., 1.] {
            m.beam(
                u.at(offset(u) * road, a.wire, 0.),
                v.at(offset(v) * road, b.wire, 0.),
                0.036,
                0.031,
                0x725035,
            );
        }
    }
}

/// Inner sleepers once they no longer overlap the local ties.
pub(super) fn ties(m: &mut Mesh, route: &Route, f: Frame, d: f32, i: i32, near: bool) {
    if let Some((_, s)) = siding(route, d) {
        if s > TIES {
            sleeper(m, inner(f, s), i, near);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::Route;

    const EXPRESS: [&str; 9] = [
        "143", "146", "148", "150", "152", "154", "156", "158", "160",
    ];

    #[test]
    fn twin_stations_have_two_islands_and_open_express_pair() {
        let mut seen = 0;
        for route in Route::catalog().into_iter().filter(|r| r.code == "K1") {
            let g = route.gyeongin.as_ref().expect("gyeongin rows");
            for stop in &route.stops {
                let n: i32 = stop.code.parse().unwrap_or(0);
                let twin = Twin::at(&route, stop);
                assert_eq!(twin.is_some(), (143..=160).contains(&n), "{}", stop.code);
                let Some(t) = twin else { continue };
                seen += 1;
                let f = route.sample(stop.d);
                // Islands: measured width (± native edge) and equal pairs.
                assert!(
                    t.deck() > 1.2 && t.deck() < 5.6,
                    "{} {}",
                    stop.code,
                    t.deck()
                );
                assert!((g.siding(stop.d) - t.siding).abs() < 0.05, "{}", stop.code);
                let [p, q] = axes(&route, f, stop.d).unwrap();
                let pitch = (q - p).abs();
                assert!((4.1..4.5).contains(&pitch), "{} pitch {pitch}", stop.code);
                // Faces: half-decks meet on each island centreline and
                // neither island reaches the express clearance (1.61 m).
                let faces: Vec<_> = (0..4).map(|k| t.face(f, k)).collect();
                for (l, r) in [(0, 2), (1, 3)] {
                    let (el, sl) = faces[l];
                    let (er, sr) = faces[r];
                    assert!((el + sl * t.deck() - (er + sr * t.deck())).abs() < 1e-3);
                    assert_eq!(sl, -sr);
                }
                assert!((faces[2].0 - p).abs() >= EDGE - 1e-3);
                assert!((faces[3].0 - q).abs() >= EDGE - 1e-3);
                // Express face: screens only at booked express stops.
                assert_eq!(
                    t.fenced,
                    !EXPRESS.contains(&stop.code.as_str()),
                    "{}",
                    stop.code
                );
            }
            // The pair is continuous from Guil through Gaebong to
            // Dongincheon, then converges toward Incheon.
            let first = route.stops.iter().find(|s| s.code == "143").unwrap();
            let last = route.stops.iter().find(|s| s.code == "160").unwrap();
            let (lo, hi) = (first.d.min(last.d), first.d.max(last.d));
            let mut d = lo;
            while d <= hi {
                assert!(g.siding(d) >= TIES, "gap in middle pair at {d}");
                d += 5.;
            }
            let incheon = route.stops.iter().find(|s| s.code == "161").unwrap();
            assert!(g.siding(incheon.d) < 0.02);
        }
        assert_eq!(seen, 36);
    }

    #[test]
    fn photo_checked_express_faces() {
        // Yeokgok (Seoul-bound) and Dongam (Incheon 3/4): screens on both
        // faces. Ganseok and Dohwa: local screens only, inner metal fence.
        for route in Route::catalog().into_iter().filter(|r| r.code == "K1") {
            for (code, fenced) in [("146", false), ("154", false), ("155", true), ("157", true)] {
                let stop = route.stops.iter().find(|s| s.code == code).unwrap();
                let t = Twin::at(&route, stop).unwrap();
                assert_eq!(t.fenced, fenced, "{code}");
                assert!(t.screened(0) && t.screened(1));
                assert_eq!(t.screened(2), !fenced);
                assert_eq!(t.screened(3), !fenced);
            }
        }
    }
}
