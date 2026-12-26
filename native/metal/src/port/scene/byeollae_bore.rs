//! Line 8 from Byeollae to Amsa, opened in 2024.
//!
//! Seen in the front view <https://www.youtube.com/watch?v=NNj2ehp9ba8>, 3 to 318 s,
//! read every 3 s (times in docs/seoul-line8-tunnels.md). The film is speeded up.
//! Its times fit a steady run between two stops with 160 m to gain or lose speed,
//! which gives the distances below. Each may be some 50 m out.
//!
//! One vault holds both roads, with a railed walk between them. A short box with
//! piers joins it to the platforms. Under the Han a shield drove one wide bore,
//! parted by a wall up to the crown. The city gives that drive 1.2 km
//! (<https://news.seoul.go.kr/citybuild/archives/523540>). From the south end of
//! the vault to Amsa the tunnel is a box with piers, open for a short way where
//! it meets the tail tracks of the older line.
use super::geometry::{Batch, P, Sweep};
use super::seoul_tunnel::saetgang_portal;
use super::way::{gap_at, proportions};
use crate::course::Course;
use crate::js;
use crate::material::Mat;

/// From one station to the next: where the vault begins, measured from the
/// middle of the first, and how far short of the second it ends.
const VAULTS: [(&str, &str, f64, f64); 5] = [
    ("804", "805", 120., 110.),
    ("805", "806", 80., 75.),
    ("806", "807", 80., 75.),
    ("807", "808", 75., 75.),
    ("808", "809", 100., 190.),
];
/// The drive under the river, from the middle of Jangja Lake Park.
const RIVER: [f64; 2] = [1050., 2250.];
/// South of Amsa History Park: the stretch without piers. The slab ends with it.
const OPEN: [f64; 2] = [800., 925.];
/// Half the thickness of the wall under the river.
const WALL: f64 = 0.105;

struct Spans {
    vaults: Vec<[f64; 2]>,
    river: Option<[f64; 2]>,
    open: Option<[f64; 2]>,
    slab: Option<[f64; 2]>,
}
fn spans(c: &Course) -> &Spans {
    let find = || {
        let stop = |code: &str| c.stations.iter().find(|s| s.stop.code == code).filter(|_| c.line.code == "K8");
        // Metres from the first station towards the second, in either direction of travel.
        let span = |from: &str, to: &str, ends: &dyn Fn(f64) -> [f64; 2]| {
            let (p, q) = (stop(from)?, stop(to)?);
            let way = js::sign(q.d - p.d);
            let [u, v] = ends(js::abs(q.d - p.d)).map(|m| p.d + way * m);
            Some([js::min(u, v), js::max(u, v)])
        };
        Spans {
            vaults: VAULTS
                .iter()
                .filter_map(|&(from, to, near, far)| {
                    // The platforms keep their own boxes, with a short end wall.
                    let least = |code: &str| stop(code).map(|s| s.half + 14.);
                    let (near, far) = (js::max(near, least(from)?), js::max(far, least(to)?));
                    span(from, to, &|run| [near, run - far])
                })
                .collect(),
            river: span("808", "809", &|_| RIVER),
            open: span("809", "810", &|_| OPEN),
            // Past the buffers of Byeollae as well.
            slab: stop("804").zip(span("809", "810", &|_| [0., OPEN[1]])).map(|(p, [u, v])| {
                if p.d < u { [f64::NEG_INFINITY, v] } else { [u, f64::INFINITY] }
            }),
        }
    };
    c.memo.peek(find)
}
fn within(span: Option<[f64; 2]>, d: f64) -> bool {
    span.is_some_and(|[a, z]| d >= a && d < z)
}
/// One vault over both roads, the river drive included.
pub fn vaulted(c: &Course, d: f64) -> bool {
    spans(c).vaults.iter().any(|&s| within(Some(s), d))
}
/// The drive under the river, with a wall between the roads.
pub fn walled(c: &Course, d: f64) -> bool {
    within(spans(c).river, d)
}
/// The box without piers.
pub fn open_box(c: &Course, d: f64) -> bool {
    within(spans(c).open, d)
}
/// Blocks cast into a level slab instead of sleepers.
pub fn slab(c: &Course, d: f64) -> bool {
    within(spans(c).slab, d)
}
/// Distances where the section changes.
pub fn cuts(c: &Course) -> impl Iterator<Item = f64> {
    let s = spans(c);
    let rest = [s.river, s.open, s.slab].into_iter().flatten();
    s.vaults.iter().copied().chain(rest).flatten().filter(|d| d.is_finite())
}
/// The end walls of the vaults, and the bare ends of the wall under the river.
pub fn fronts(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let here = |d: &f64| *d >= a && *d < z;
    for d in spans(c).vaults.iter().copied().flatten().filter(here) {
        saetgang_portal(b, d, 1.);
    }
    for d in spans(c).river.into_iter().flatten().filter(here) {
        let roof = proportions(c).roof;
        b.box_(Mat::CEMENT, d, gap_at(c, d) / 2., roof / 2. - 0.2, 2. * WALL, roof + 0.4, 0.03, 0xa8a59c);
    }
}
/// The foot of the wall is a narrow ledge with a pale line along its edge, and
/// one cable runs along the wall at the height of the windows.
pub fn wall_ledges(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let mid = |d: f64| gap_at(c, d) / 2.;
    let along = || Sweep { shift: Some(&mid), ..Default::default() };
    for s in [-1., 1.] {
        let ledge = [P(s * WALL, 0.02), P(s * 0.34, 0.02), P(s * 0.34, -0.39)];
        b.sweep_with(Mat::CEMENT, a, z, &ledge, 0x77756e, 2.4, 2.5, along());
        b.sweep_with(Mat::BASE, a, z, &[P(s * 0.29, 0.026), P(s * 0.335, 0.026)], 0xc9c49a, 1., 3., along());
        let x = s * (WALL + 0.03);
        let cable = [P(x - 0.025, 2.1), P(x, 2.125), P(x + 0.025, 2.1), P(x, 2.075), P(x - 0.025, 2.1)];
        b.sweep_with(Mat::RUBBER, a, z, &cable, 0x2d2d2e, 1., 3., along());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::seoul_tunnel::shared_arch;
    use crate::scene::way::is_tube;
    use crate::lines::Journey;
    use crate::seoul::network::{Database, departure};

    fn course(key: &str, dir: f64) -> Course {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks): (Journey, _) = departure(&db, key, 0, dir, None, None);
        Course::new(&plan.line, plan.dir, &tracks)
    }

    #[test]
    fn both_directions_see_the_same_sections() {
        for dir in [1., -1.] {
            let c = course("K8", dir);
            let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let from = |code: &str, next: &str, m: f64| at(code) + js::sign(at(next) - at(code)) * m;
            let river = from("808", "809", 1600.);
            assert!(vaulted(&c, river) && walled(&c, river) && shared_arch(&c, river) && !is_tube(&c, river));
            let before = from("808", "809", 600.);
            assert!(vaulted(&c, before) && !walled(&c, before) && slab(&c, before));
            assert!(!vaulted(&c, from("809", "810", 400.)) && slab(&c, from("809", "810", 400.)));
            assert!(open_box(&c, from("809", "810", 860.)) && !slab(&c, from("809", "810", 1000.)));
            // The platforms keep their boxes.
            for s in c.stations.iter().filter(|s| ("804"..="810").contains(&&*s.stop.code)) {
                assert!([-1., 0., 1.].iter().all(|k| !vaulted(&c, s.d + k * (s.half + 10.))), "{}", s.stop.code);
            }
        }
        let other = course("K7", 1.);
        assert_eq!(cuts(&other).count(), 0);
        assert!(!slab(&other, 1000.));
    }
}
