//! What the round steel masts of `catenary.rs` wear, from `mast_kr`. At Yeoju
//! and Susaek the plates look at the track, not at the driver.
use super::super::mast_kr::{FIGURES, Mast, figures, lettering, mesh};
use super::*;
use crate::model::Range;
use crate::scene::catenary::{ORIGIN, between_masts, numbered_at, span};
use crate::scene::rail_signals::places::korail;

/// How far off the foot and the plate still show.
const FAR: f64 = 300.;

/// Place of the mast at `d` in the row, from 1 at the start of the line.
/// The true numbers are not known: this order is an estimate, and both legs
/// of a portal show the same one.
fn number(span: f64, d: f64) -> Option<usize> {
    let n = js::round((d - ORIGIN) / span) + 1.;
    (n >= 1. && n < 10f64.powi(FIGURES as i32)).then_some(n as usize)
}

/// Foot and number plate of the mast at `x`. `track` is the sign of the way
/// from the mast to its track. False where the caller has to draw its own.
pub(crate) fn mast_fittings(b: &Batch, d: f64, x: f64, kind: Mast, track: f64) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    // Seen only on the national railway.
    if !korail(&b.course) {
        return false;
    }
    // Taken here: the batches of the detail do not know a raised road.
    let p = b.coord(d, x, 0.);
    let yaw = b.frame(d).yaw + track * js::PI / 2. * b.layout_sign(d);
    // Counted in the down direction, also where each direction has its own row.
    let at = numbered_at(&b.course, d);
    let row = if b.course.dir > 0. { at } else { b.course.length - at };
    let build = |b: &Batch, lod: Lod| {
        mesh(kind, lod).put(b, p, yaw);
        // 급한 곡선에 더 세운 전주는 앞뒤의 번호 사이에 있어 번호를 비운다.
        if lod != Lod::Near || between_masts(&b.course, d) {
            return;
        }
        let Some(n) = number(span(&b.course), row) else { return };
        b.solid(&figures(kind, n), lettering(b), p.x, p.y, p.z, 1., 1., 1., 0xffffff, yaw);
    };
    for (lod, near, far) in [(Lod::Near, 0., 25.), (Lod::Mid, 25., FAR)] {
        let part = Batch::new(&b.course, &b.kit, "Mast fittings");
        build(&part, lod);
        let mut model = part.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center: p, near, far, hysteresis: 0. });
        }
        b.append(model);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{Course, Track, TrackStop};
    use crate::lines::{Line, Stop};
    use crate::material::Surfaces;
    use crate::model::{Draw, Shape};
    use crate::scene::catenary::SPAN;
    use crate::scene::storefronts::testing;
    use std::sync::Arc;

    /// The short straight line of `testing::batch`, on the national railway.
    fn batch() -> Batch {
        let stop = |d: f64| TrackStop { d, ..TrackStop::default() };
        let track = Arc::new(Track {
            path: vec![[0., 0., 0.], [1000., 0., 1000.]].into(),
            stops: vec![stop(0.), stop(1000.)],
            zones: vec![[0., 0., 80.], [1000., 0., 80.]],
            profile: vec![[0., 0., 0.], [1000., 0., 0.]],
            ..Track::default()
        });
        let line = Arc::new(Line { code: "Kc".into(), stops: vec![Stop::default()], ..Line::default() });
        let course = Course::new(&line, 1., &[("Kc".to_string(), [track.clone(), track])].into());
        Batch::new(&Arc::new(course), &Surfaces::open(), "")
    }

    #[test]
    fn numbers_follow_the_row() {
        assert_eq!(number(SPAN, ORIGIN), Some(1));
        assert_eq!(number(SPAN, ORIGIN + 41. * SPAN), Some(42));
        assert_eq!(number(SPAN, ORIGIN - 5. * SPAN), None);
        assert_eq!(number(SPAN, ORIGIN + 20_000. * SPAN), None);
    }
    /// On either side the plate is nearer to the track than the mast is.
    #[test]
    fn plates_look_at_the_track() {
        let b = batch();
        let d = 302.;
        let axis = b.coord(d, 0., 0.);
        let gap = |x: f64, z: f64| ((x - axis.x).powi(2) + (z - axis.z).powi(2)).sqrt();
        for side in [-1., 1.] {
            let p = b.coord(d, side * 2.41, 0.);
            assert!(mast_fittings(&b, d, side * 2.41, Mast::Single, -side));
            let yaw = b.frame(d).yaw - side * js::PI / 2. * b.layout_sign(d);
            let ahead = gap(p.x + js::sin(yaw), p.z + js::cos(yaw));
            assert!((gap(p.x, p.z) - ahead - 1.).abs() < 0.02, "{side}");
        }
    }
    /// Seen on the national railway alone.
    #[test]
    fn other_lines_keep_their_own_foot() {
        let b = testing::batch();
        assert!(!mast_fittings(&b, 302., 2.41, Mast::Single, -1.));
        assert!(b.finish().draws.is_empty());
    }
    /// Three draws nearby whatever the number is, and one from there on.
    #[test]
    fn a_mast_costs_few_draws() {
        // Numbers 1, 11 and 34, with one figure, twice the same and two.
        for (d, count) in [(ORIGIN, 1), (ORIGIN + 10. * SPAN, 2), (ORIGIN + 33. * SPAN, 2)] {
            for kind in [Mast::Portal, Mast::Single] {
                let b = batch();
                assert!(mast_fittings(&b, d, 2.41, kind, -1.));
                let key = lettering(&b);
                let draws = b.finish().draws;
                let band = |from: f64| draws.iter().filter(|r| r.range.as_ref().unwrap().near == from).collect::<Vec<_>>();
                let (near, far) = (band(0.), band(25.));
                assert_eq!((near.len(), far.len(), draws.len()), (3, 1, 4), "{kind:?} {d}");
                assert!(far[0].range.as_ref().unwrap().far == FAR);
                let print: Vec<_> = near.iter().filter(|r| r.material == key).collect();
                assert_eq!(print.len(), 1);
                assert_eq!((print[0].instances.len(), shape(print[0]).triangles()), (1, 2 * count));
            }
        }
    }
    fn shape(draw: &Draw) -> &Arc<crate::geom::Geometry> {
        let Shape::Standard(g) = &draw.shape else { panic!("a coach") };
        g
    }
    /// The figures are placed with the plate, on the side of the track.
    #[test]
    fn figures_look_at_the_track() {
        let d = 302.;
        for side in [-1., 1.] {
            let b = batch();
            let (axis, p) = (b.coord(d, 0., 0.), b.coord(d, side * 2.41, 0.));
            assert!(mast_fittings(&b, d, side * 2.41, Mast::Single, -side));
            let key = lettering(&b);
            let draws = b.finish().draws;
            let print = draws.iter().find(|r| r.material == key).unwrap();
            // The third column of the instance is the front of the plate.
            let front = print.instances[0].columns[2].map(f64::from);
            let (x, z) = ((axis.x - p.x) / 2.41, (axis.z - p.z) / 2.41);
            assert!(front[0] * x + front[2] * z > 0.99, "{side} {front:?}");
        }
    }
}
