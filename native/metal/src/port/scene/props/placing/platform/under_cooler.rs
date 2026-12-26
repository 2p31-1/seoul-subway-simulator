//! White cooler for the air of a platform, wider than the tower of `Thing::Tower`: a plain
//! top with the outlet, a door with a slim display at its right edge and a perforated
//! panel over the lower half. Seen from the front on Line 8 (27549) and beside the machines
//! of Lines 2 to 4 (38327, 38831, 39543, 36580, 38766, 27579). The shares of the front are
//! measured in 27549, the height is an estimate. The maker's plate and the stickers are
//! left out.
use super::super::add_detail;
use super::lamps::{ALARM, GOODS};
use super::under::{Piece, Thing};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, WHITE};
use crate::scene::props::Lod;
use crate::scene::stations::tower_cooler::tower_cooler;

/// `false` puts the narrow tower in its places.
const WIDE_COOLERS: bool = true;
pub(super) const COOLER: Thing = Thing::Own(&Piece { name: "under cooler", half: 0.45, out: 0.29, draw: cooler });

const HIGH: f64 = 1.76;
const WIDE: f64 = 0.77;
const DEEP: f64 = 0.46;
const TONE: u32 = 0xe9ebee;

fn cooler(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    if !WIDE_COOLERS {
        return tower_cooler(b, d, x + s * 0.26, s, f, 0xe6e7e4);
    }
    let q = x + s * 0.29;
    b.box_(Mat::RUBBER, d, q, f + 0.02, DEEP - 0.04, 0.04, WIDE - 0.04, 0x2b2e31);
    b.box_(Mat::PAINT, d, q, f + 0.04 + (HIGH - 0.04) / 2., DEEP, HIGH - 0.04, WIDE, TONE);
    // The outlet rises towards the wall.
    for i in 0..3 {
        let back = f64::from(i) * 0.14;
        b.box_(Mat::PAINT, d, q - s * back / 2., f + HIGH + 0.0125 + 0.025 * f64::from(i), DEEP - back, 0.025, WIDE, 0xc9cdd1);
    }
    // `u` is metres to the right for somebody before it.
    let part = |b: &Batch, mat: Mat, out: f64, [u, y]: [f64; 2], [wide, high]: [f64; 2], color: u32| {
        b.box_(mat, d + s * u, q + s * (DEEP / 2. + out), f + y, 0.01, high, wide, color);
    };
    let (panel, at) = ([0.64, 0.8], [0., 0.475]);
    part(b, Mat::PAINT, 0., at, panel, 0xa4a9ad);
    b.face(Mat::SHADOW, d, q, f + 0.026, 0.96, 1.28, 0., WHITE, -js::PI / 2.);
    add_detail(b, b.coord(d, q, f + 0.93), "Platform machine", |b, lod| {
        // The edges of the door, the display and its row of lamps.
        for y in [1.49, 0.985] {
            part(b, Mat::RUBBER, 0.001, [0., y], [WIDE - 0.02, 0.01], 0x6f757a);
        }
        part(b, Mat::RUBBER, 0.004, [0.3, 1.27], [0.055, 0.25], 0x3a4046);
        part(b, GOODS, 0.006, [0.3, 1.22], [0.022, 0.07], ALARM);
        if lod != Lod::Near {
            return;
        }
        part(b, Mat::RUBBER, 0.004, [0., 0.925], [0.03, 0.018], 0x43484c);
        // Bars in both directions leave the holes dark.
        part(b, Mat::RUBBER, 0.002, at, panel, 0x555b60);
        for i in 0..21 {
            part(b, Mat::PAINT, 0.004, [0., 0.085 + 0.039 * f64::from(i)], [panel[0], 0.017], 0xdcdfe2);
        }
        for i in 0..17 {
            part(b, Mat::PAINT, 0.004, [-0.312 + 0.039 * f64::from(i), at[1]], [0.015, panel[1]], 0xdcdfe2);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::seated::triangles_of;
    use super::super::under::{draw, no_posters, things};
    use super::*;
    use crate::course::Course;
    use crate::material::{Surfaces, WEB_LOOK};
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// The photographed stations have it, it keeps to its place at either wall, and its
    /// small parts go with the distance.
    #[test]
    fn the_wide_cooler_stands_where_it_was_seen() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K2", 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, 1., &tracks));
        let kit = Surfaces::open();
        let d = c.stations[3].d;
        for (line, stop) in [("K2", "223"), ("K2", "225"), ("K3", "336"), ("K3", "339"), ("K3", "347"), ("K4", "414"), ("K8", "814")] {
            let coolers: Vec<Thing> =
                things(line, stop).iter().map(|row| row.0).filter(|t| matches!(t, Thing::Own(p) if p.name == "under cooler")).collect();
            assert_eq!(coolers.len(), 1, "{line} {stop}");
            assert!(line == "K8" || no_posters(line, stop), "{line} {stop}: a cooler among posters");
            for s in [1_f64, -1_f64] {
                let b = Batch::new(&c, &kit, "Cooler");
                b.boxes.replace(Some(vec![]));
                draw(&b, coolers[0], d, 0., s, 1., false);
                let boxes = b.boxes.take().unwrap_or_default();
                assert!(!boxes.is_empty(), "{line} {stop}: nothing is drawn");
                for q in &boxes {
                    let (from, to) = (q.x * s - js::abs(q.w) / 2., q.x * s + js::abs(q.w) / 2.);
                    assert!(from > 0.02 && to < 0.6, "{line} {stop}: {from:.2} to {to:.2} m from the wall");
                    assert!(js::abs(q.d - d) + js::abs(q.l) / 2. <= coolers[0].half(), "{line} {stop} is wider than its place");
                }
                let model = b.finish();
                let count = |near: Option<f64>| {
                    let mut n = 0;
                    triangles_of(&model, |draw| draw.range.as_ref().map(|r| r.near) == near, |_, _| n += 1);
                    n
                };
                let [always, near, mid] = [None, Some(0.), Some(25.)].map(count);
                assert!(always > 0 && always <= 100, "{always} always");
                assert!(!WIDE_COOLERS || near > mid && near <= 620 && mid > 0 && mid <= 130, "{near} nearby, {mid} further off");
            }
        }
    }
    /// Every station named in `no_posters` is one of its line.
    #[test]
    fn the_bare_walls_belong_to_stations() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let count = |line: &str| db.route(line).stops.iter().filter(|stop| no_posters(line, &stop.code)).count();
        assert_eq!(["K2", "K3", "K4", "K5", "K6", "K7", "K8"].map(count), COUNTS);
        assert!(no_posters("K5M", "P549") && !no_posters("K5", "511") && !no_posters("K7", "733"));
    }
    const COUNTS: [usize; 7] = [11, 10, 8, 15, 15, 11, 5];
}
