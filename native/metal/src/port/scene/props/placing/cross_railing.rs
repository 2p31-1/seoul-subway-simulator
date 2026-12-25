//! The black railing of the bridge over Jungnangcheon, on the side of the track to
//! Cheongnyangni (xd6NO3G6Lh8 3063 and 3066 s): thin crosses between two rails. It and
//! the bars of `barred_railing.rs` also stand where the tables of the walls have
//! them. All sizes are estimates from those frames.
use super::super::form::{Form, GLOSSY, Made};
use super::railing_parts::{POSTS, THIN, steps, tube, within};
use super::track::along_track;
use super::*;
use crate::material::Mat;
use crate::scene::geometry::Sweep;
use crate::scene::turnout::Axis;
use crate::scene::verge::Barrier;
use std::sync::{Arc, LazyLock};

const BLACK: u32 = 0x2c2d2e;
const PITCH: f64 = 2.;
const LOW: f64 = 0.18;
const TOP: f64 = 1.12;
/// Crosses along one bay, in two rows.
const CROSSES: usize = 8;

/// The crosses of one bay. X runs along the track, p is on the line of the rails.
fn crosses() -> Arc<Made> {
    static MADE: LazyLock<Arc<Made>> = LazyLock::new(|| {
        let mut f = Form::default();
        let (long, high) = (PITCH / CROSSES as f64, (TOP - LOW) / 2.);
        for i in 0..CROSSES * 2 {
            let (x, y) = ((i / 2) as f64 * long - PITCH / 2., LOW + (i % 2) as f64 * high);
            f.rod(GLOSSY, BLACK, [x, y, 0.], [x + long, y + high, 0.], 0.01, 4);
            f.rod(GLOSSY, BLACK, [x, y + high, 0.], [x + long, y, 0.], 0.01, 4);
        }
        Arc::new(f.done())
    });
    MADE.clone()
}

/// The open railings and the girders of the tables, on the line `x` of the wall. False for every
/// other style.
pub(crate) fn open_railing(b: &Batch, run: &Barrier, side: f64, x: Axis) -> bool {
    match run.style {
        "barRail" => super::barred_railing::bars(b, run.a, run.z, side, x),
        "crossRail" => build(b, run, side, x),
        "plateGirder" => super::plate_girder::plate_girder(b, run, side, x),
        _ => return false,
    }
    true
}
fn build(b: &Batch, &Barrier { a, z, last, .. }: &Barrier, side: f64, x: Axis) {
    let c = &*b.course;
    for (y, r) in [(TOP, 0.028), (LOW, 0.018)] {
        b.sweep_with(Mat::PAINT, a, z, &tube(0., y, side, r), BLACK, 2., 2.5, Sweep { shift: Some(x), ..Sweep::default() });
    }
    within(b, [a, z], x, POSTS, |b| {
        for d in steps(c, a, z, PITCH) {
            b.box_(Mat::PAINT, d, x(d), TOP / 2., 0.05, TOP, 0.05, BLACK);
        }
    });
    within(b, [a, z], x, THIN, |b| {
        // Whole bays only, so that no cross reaches past the end.
        for d in steps(c, a, z, PITCH).map(|d| d + PITCH / 2.).filter(|d| d + PITCH / 2. <= last + 0.3) {
            crosses().set(b, &along_track(b, d, x(d), 0., 0.));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// Bars and crosses are left out from far off, the rails are not, and other styles
    /// stay with the caller.
    #[test]
    fn crosses_go_first() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "Kf", 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, 1., &tracks));
        let kit = Surfaces::open();
        for style in ["barRail", "crossRail"] {
            let b = Batch::new(&c, &kit, "");
            let run = |style| Barrier { first: 3000., last: 3060., side: 1., style, a: 3000., z: 3060. };
            assert!(!open_railing(&b, &run("pipeRail"), 1., &|_| 5.));
            assert!(open_railing(&b, &run(style), 1., &|_| 5.));
            let draws = b.finish().draws;
            let far = |over: f64| draws.iter().filter(|r| r.range.is_none_or(|g| g.far > over)).count();
            assert!(far(0.) == draws.len() && far(100.) < far(0.) && far(300.) < far(100.) && far(300.) > 0, "{style}");
            assert!(crosses().triangles() < 600);
        }
    }
}
