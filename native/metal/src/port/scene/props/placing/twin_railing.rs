//! The railing of the two long Gyeonggang viaducts next to Sejongdaewangneung, after
//! the film y1SC3C0GhiI at 2640-2661 and 2940-2955 s: a thick bar, a thin one halfway
//! down and thin posts. Before Yeoju dark netting that lets the road show through fills
//! it on both sides, farther on the left. All sizes and the ends of the netting are
//! estimates from those frames.
//! The viaducts of the Suin Line that end at Hogupo have the same two bars and thin
//! posts, without netting (photo 25444, one end of the station). That the other end and
//! the whole length look alike is an estimate, and so are the heights.
use super::pale_kerb::right;
use super::railing_parts::{POSTS, steps, tube, within};
use super::*;
use crate::course::Course;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::geometry::{P, Sweep};
use crate::scene::turnout::Axis;

const NET: Mat = mat("railing-net");
const BLUE: u32 = 0x7b8795;
const PALE: u32 = 0xaab3ba;
/// From the outermost track to the bars, in the middle of the kerb.
const LINE: f64 = 2.63;
const KERB: f64 = 0.3;
/// Height above the rail and radius of each bar.
const BARS: [[f64; 2]; 2] = [[1.30, 0.034], [0.84, 0.018]];
const PITCH: f64 = 2.;
/// The station before each viaduct and metres past it. Each holds one bridge whole.
const SITES: [(&str, [f64; 2]); 2] = [("K418", [6800., 7600.]), ("K419", [4150., 4620.])];
/// Where the netting ends on the right and on the left, metres past the second.
const NETTED: [f64; 2] = [4330., 4470.];

/// Metres past Hogupo, from the platforms of Incheon Nonhyeon to past the end of the viaduct.
const HOGUPO: (&str, [f64; 2]) = ("K263", [-1380., 600.]);

/// Metres past a station, away from Seoul.
fn past(c: &Course, code: &str, d: f64) -> Option<f64> {
    c.stations.iter().find(|s| s.stop.code == code).map(|s| (d - s.d) * c.dir)
}
/// The number of the viaduct at `d`.
fn site(c: &Course, d: f64) -> Option<usize> {
    let at = |&(code, [from, to]): &(&str, [f64; 2])| past(c, code, d).is_some_and(|m| from < m && m < to);
    if c.line.code == "Kh" { SITES.iter().position(at) } else { None }
}
pub(super) fn seen(c: &Course, d: f64) -> bool {
    site(c, d).is_some() || suin(c, d)
}
fn suin(c: &Course, d: f64) -> bool {
    let (code, [from, to]) = HOGUPO;
    c.line.code == "Kd" && past(c, code, d).is_some_and(|m| from < m && m < to)
}
/// Where the netting on this side ends in the course.
fn net_end(c: &Course, d: f64, side: f64) -> Option<f64> {
    let st = c.stations.iter().find(|s| s.stop.code == SITES[1].0)?;
    Some(st.d + c.dir * NETTED[if right(c, d, side) { 0 } else { 1 }])
}
fn netted(c: &Course, d: f64, side: f64) -> bool {
    site(c, d) == Some(1) && net_end(c, d, side).is_some_and(|end| (d - end) * c.dir < 0.)
}

/// The railing over the kerb between `a` and `z`. False where the caller has to draw its own.
pub(crate) fn twin_railing(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) -> bool {
    if WEB_LOOK || !seen(&b.course, (a + z) / 2.) {
        return false;
    }
    build(b, a, z, side, x0);
    true
}
fn build(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let x = side * LINE;
    let along = || Sweep { shift: Some(x0), ..Sweep::default() };
    let color = if site(c, mid) == Some(0) { BLUE } else { PALE };
    for [y, r] in BARS {
        b.sweep_with(Mat::PAINT, a, z, &tube(x, y, side, r), color, 2., 2.5, along());
    }
    within(b, [a, z], &|d| x0(d) + x, POSTS, |b| {
        for d in steps(c, a, z, PITCH) {
            // Not smooth steel, which throws the headlamps back at the driver.
            b.box_(Mat::BASE, d, x0(d) + x, (KERB + 1.29) / 2., 0.05, 1.29 - KERB, 0.06, color);
        }
    });
    let cut = net_end(c, mid, side).filter(|at| a < *at && *at < z);
    let parts = cut.map_or(vec![[a, z]], |at| vec![[a, at], [at, z]]);
    for [a, z] in parts.into_iter().filter(|[a, z]| netted(c, (a + z) / 2., side)) {
        if !b.kit.has(NET) {
            let net =
                Material { opacity: 0.6, transparent: true, roughness: 0.9, metalness: 0., depth_write: false, ..Material::standard() };
            b.kit.set("railing-net", net);
        }
        // Behind the bars.
        let x = x + side * 0.04;
        b.sweep_with(NET, a, z, &[P(x, KERB), P(x, 1.29)], 0x2b373d, 2.6, 2.5, along());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::rail_ground::rail_decks;
    use crate::scene::rail_signals::places::rails;
    use crate::scene::verge::bare_edges;
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    fn courses(data: &Arc<Database>, line: &str) -> [Arc<Course>; 2] {
        [1., -1.].map(|dir| {
            let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(data, line, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            // Trains back see the scenery of the reference course.
            c.track.lane.as_ref().map_or(c.clone(), |lane| lane.course.clone())
        })
    }

    /// Two viaducts have it, one of them with netting, the same for both directions and
    /// clear of every train.
    #[test]
    fn two_bars_next_to_sejongdaewangneung() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        for c in courses(&data, "Kh") {
            let decks: Vec<_> = rail_decks(&c).iter().filter(|s| seen(&c, (s.a + s.z) / 2.)).map(|s| [s.a, s.z]).collect();
            assert_eq!(decks.len(), 2, "{decks:?}");
            let mut nets = [0.; 2];
            for [first, last] in decks {
                for side in [-1., 1.] {
                    let outer = |d: f64| outer_axis(&c, d, side);
                    for [a, z] in bare_edges(&c, first, last, side) {
                        let b = Batch::new(&c, &kit, "");
                        build(&b, a, z, side, &outer);
                        let draws = b.finish().draws;
                        let posts: usize = draws.iter().filter(|r| r.material == Mat::BASE).map(|r| r.instances.len()).sum();
                        assert!((posts as f64 - (z - a) / PITCH).abs() <= 1., "{a} {z}: {posts}");
                        let long = js::range(a.ceil(), z).filter(|d| netted(&c, *d, side)).count() as f64;
                        assert_eq!(draws.iter().any(|r| r.material == NET), long > 0., "{side} {a} {z}");
                        nets[usize::from(right(&c, a, side))] += long;
                        for d in js::upto(a, z, 10.) {
                            let x = outer(d) + side * (LINE - 0.04);
                            let near = rails(&c, d).into_iter().map(|axis| (axis - x).abs()).fold(f64::INFINITY, f64::min);
                            assert!(near > 2.35, "{side} {d}: {near}");
                        }
                    }
                }
            }
            assert!(nets[0] > nets[1] + 50. && nets[1] > 50., "{nets:?}");
        }
    }

    /// The viaducts on both sides of Hogupo have it in both directions, without netting and
    /// clear of every train, and those before Sari keep four bars.
    #[test]
    fn two_bars_at_hogupo() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        for c in courses(&data, "Kd") {
            let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let (mut before, mut after): (f64, f64) = (0., 0.);
            for deck in rail_decks(&c).iter() {
                let mid = (deck.a + deck.z) / 2.;
                let sari = (mid - at("K249")) * (mid - at("K250")) < 0.;
                assert!(!(sari && seen(&c, mid)), "{mid}");
                if !seen(&c, mid) {
                    continue;
                }
                let long = if (mid - at("K263")) * c.dir < 0. { &mut before } else { &mut after };
                *long += deck.z - deck.a;
                for side in [-1., 1.] {
                    let outer = |d: f64| outer_axis(&c, d, side);
                    let b = Batch::new(&c, &kit, "");
                    assert!(twin_railing(&b, deck.a, deck.z, side, &outer));
                    let draws = b.finish().draws;
                    assert!(!draws.is_empty() && draws.iter().all(|r| r.material != NET));
                    for d in js::upto(deck.a, deck.z, 10.) {
                        let x = outer(d) + side * (LINE - 0.04);
                        let near = rails(&c, d).into_iter().map(|axis| (axis - x).abs()).fold(f64::INFINITY, f64::min);
                        assert!(near > 2.35, "{side} {d}: {near}");
                    }
                }
            }
            assert!(before > 900. && after > 350., "{:+}: {before} {after}", c.dir);
        }
    }

    /// Nowhere do two of the railings claim the same edge of a deck, and the pieces that
    /// the sections of the track cut out never hold the end of one.
    #[test]
    fn every_edge_of_a_deck_has_one_railing() {
        use super::super::{barred_railing as barred, braced_railing as braced, brown_railing as brown, railing as bowed};
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut used = [0; 5];
        for line in ["Kh", "Kd", "K4", "Kf", "KfG", "Kc"] {
            for c in courses(&data, line) {
                let kinds = |d: f64, side: f64| {
                    [seen(&c, d), bowed::seen(&c, d), braced::seen(&c, d), brown::seen(&c, d, side), barred::seen(&c, d)]
                };
                for deck in rail_decks(&c).iter() {
                    let mut a = deck.a;
                    while a < deck.z {
                        let z = js::min(deck.z, ((a / 60. + 1e-6).floor() + 1.) * 60.);
                        for (side, [a, z]) in
                            [-1., 1.].into_iter().flat_map(|side| barred::parts(&c, [a, z]).into_iter().map(move |p| (side, p)))
                        {
                            let whole = kinds((a + z) / 2., side);
                            assert!(whole.iter().filter(|on| **on).count() < 2, "{line} {a} {z}: {whole:?}");
                            for d in [a + 0.02, z - 0.02] {
                                assert!(z - a < 0.1 || kinds(d, side) == whole, "{line} {} {d}: {whole:?}", c.dir);
                            }
                            whole.iter().zip(&mut used).for_each(|(on, n)| *n += usize::from(*on));
                        }
                        a = z;
                    }
                }
            }
        }
        assert!(used.iter().all(|n| *n > 0), "{used:?}");
    }

    /// From far off only the thick bars are left of a railing, and close by all of it.
    #[test]
    fn thin_parts_are_drawn_close_by_only() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let c = &courses(&data, "Kh")[0];
        for deck in rail_decks(c).iter().filter(|s| s.z - s.a > 60.) {
            let (a, z) = (deck.a, deck.a + 60.);
            let outer = |d: f64| outer_axis(c, d, 1.);
            let b = Batch::new(c, &kit, "");
            build(&b, a, z, 1., &outer);
            let draws = b.finish().draws;
            let at = |away: f64| {
                let eye = c.place(a + 30., 0., 2.);
                let shown = |r: &&crate::model::Draw| {
                    r.range.is_none_or(|g| g.far > (g.center.x - eye.x).hypot(g.center.z - eye.z) + away && g.near == 0.)
                };
                draws.iter().filter(shown).count()
            };
            assert!(at(0.) == draws.len() && at(300.) < draws.len() && at(300.) > 0);
        }
    }
}
