//! Police Hospital (K3/351), Daehwa platform only. Photos 5057 and 41442
//! show the silver lip. The short lights occur in pairs (18762 and 32077).
//! Size, offset from a door and repeating the pair along the row are estimates.
use super::platform_form::Room;
use crate::material::WEB_LOOK;
use crate::model::Range;
use crate::scene::geometry::Batch;

mod lamp;

const LENGTH: f64 = 0.60;
const WIDTH: f64 = 0.25;
const OFFSET: f64 = 0.60;
const INSET: f64 = 0.62;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Detail {
    Near,
    Mid,
    Far,
}

const BANDS: [(Detail, f64, f64); 3] = [(Detail::Near, 0., 12.), (Detail::Mid, 12., 30.), (Detail::Far, 30., f64::INFINITY)];

// Room::doors is empty on a tube row. Match the screen doors in station.rs,
// including the different running distance of the opposite road on a curve.
fn centres(b: &Batch, d: f64, beside: bool) -> Vec<f64> {
    let c = &b.course;
    let train = &c.line.train;
    let mut doors = Vec::with_capacity(train.count as usize * train.doors.len());
    for i in 0..train.count as usize {
        let car = if beside { c.car_beside(d, i as f64) } else { c.car(d, i as f64) };
        doors.extend(train.doors_of(i).map(|dz| if beside { c.shift_beside(car, -dz) } else { c.shift(car, -dz) }));
    }
    doors.sort_by(f64::total_cmp);
    doors
}

// Group a short run of pairs for culling. The rectangular luminous core
// stays in the station batch so each light enters the lighting pass once.
fn group(b: &Batch, doors: &[f64], x: f64, h: f64) {
    let center = b.coord((doors[0] + doors[doors.len() - 1]) * 0.5, x, h);
    let lights = || doors.iter().flat_map(|&d| [d - OFFSET, d + OFFSET]);
    for d in lights() {
        lamp::source(b, d, x, h);
    }
    for (detail, near, far) in BANDS {
        let part = Batch::new(&b.course, &b.kit, "Police Hospital door lights");
        part.at_height_of(b);
        for d in lights() {
            lamp::draw(&part, d, x, h, detail);
        }
        let mut model = part.finish();
        for draw in &mut model.draws {
            draw.range = Some(Range { center, near, far, hysteresis: 0. });
        }
        b.append(model);
    }
}

/// Call in the flat ceiling's plain DoorTubes::Row branch. Only a true
/// result replaces the slats on this edge. Keep aisle lights and vents.
pub fn row(b: &Batch, r: &Room<'_>, edge: f64, side: f64, h: f64, in_well: impl Fn(f64, f64, f64) -> bool) -> bool {
    #[cfg(test)]
    if crate::scene::props::BARE.get() {
        return false;
    }
    let c = &b.course;
    if WEB_LOOK || c.line.code != "K3" || r.side >= 0. || r.mixed || r.single || side * r.dir != -1. || c.nearest(r.d).stop.code != "351" {
        return false;
    }
    let x = edge - side * INSET;
    let beside = edge > r.gap / 2. && c.track.beside_run.is_some();
    let mut doors = centres(b, r.d, beside);
    // Keep a pair together, with 20 mm to the end or the stair opening.
    // The existing in_well checks a 400 mm strip around x.
    let half = 0.5 * LENGTH + 0.02;
    if doors.iter().any(|d| !d.is_finite()) || doors.windows(2).any(|p| p[1] - p[0] < 2. * (OFFSET + half)) {
        return false;
    }
    doors.retain(|&d| [d - OFFSET, d + OFFSET].into_iter().all(|p| p - half >= r.a && p + half <= r.z && !in_well(p, x, half)));
    for run in doors.chunks(4) {
        group(b, run, x, h);
    }
    !doors.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;
    use crate::train::fleet::get_train_spec;
    use std::sync::Arc;

    fn platform(dir: f64) -> (Batch, Room<'static>) {
        let mut b = batch();
        let c = Arc::get_mut(&mut b.course).unwrap();
        c.dir = dir;
        let line = Arc::make_mut(&mut c.line);
        line.code = "K3".into();
        line.train = get_train_spec("K3", None);
        c.half_train = line.train.count * line.train.length / 2.;
        c.length_of_car = line.train.length;
        c.stations[0].stop.code = "351".into();
        c.stations[0].track.d = 500.;
        b.lamps.replace(Some(Vec::new()));
        b.fittings.replace(Some(Vec::new()));
        let r = Room {
            a: 395.,
            z: 605.,
            f: 1.15,
            y: 5.,
            d: 500.,
            wall: -8.,
            far_wall: 12.,
            gap: 4.,
            aprons: &[],
            side: -1.,
            single: false,
            mixed: false,
            dir,
            row: false,
            ceiling: 0,
            doors: &[],
            walls: [0; 2],
            glow: 1.,
            lights: None,
            columns: 0.,
            stairs: [0.; 3],
            openings: None,
            whole: None,
        };
        (b, r)
    }

    #[test]
    fn the_same_daehwa_row_replaces_one_strip_in_either_direction() {
        for dir in [-1., 1.] {
            let (b, r) = platform(dir);
            let mut kept = Vec::new();
            for (edge, side) in [(-1.6, 1.), (5.6, -1.)] {
                if !row(&b, &r, edge, side, r.f + 3.3, |_, _, _| false) {
                    kept.push(side);
                }
            }
            assert_eq!(kept, [dir]);
            let x = if dir > 0. { 5.6 + INSET } else { -1.6 - INSET };
            let mut doors: Vec<_> = b.course.line.train.all_doors().map(|d| d + r.d).collect();
            doors.sort_by(f64::total_cmp);
            let lights = b.lamps.take().unwrap();
            assert_eq!(doors.len(), 40);
            assert_eq!(lights.len(), 80);
            assert_eq!(b.fittings.take().unwrap().len(), 80);
            for (p, door) in lights.chunks_exact(2).zip(doors) {
                assert!((p[0].d - door + OFFSET).abs() < 1e-7 && (p[1].d - door - OFFSET).abs() < 1e-7);
                assert!(p.iter().all(|l| (l.x - x).abs() < 1e-8 && (r.f + 3.26..r.f + 3.3).contains(&l.y)));
            }
        }
    }

    #[test]
    fn a_curve_uses_the_screen_doors_of_the_other_road() {
        let (mut b, r) = platform(1.);
        let track = &mut Arc::get_mut(&mut b.course).unwrap().track;
        let run: Vec<_> = (0..=1000).map(|i| i as f64 * crate::course::STEP * 1.01).collect();
        Arc::get_mut(track).unwrap().beside_run = Some(run.into());
        assert!(row(&b, &r, 5.6, -1., r.f + 3.3, |_, _, _| false));
        let lights = b.lamps.take().unwrap();
        let end = (lights[78].d + lights[79].d) / 2.;
        assert!((end - r.d - 97.08 / 1.01).abs() < 1e-5);
    }

    #[test]
    fn reject_other_stations_and_empty_rows_before_emitting_anything() {
        let (mut b, mut r) = platform(-1.);
        let call = |b: &Batch, r: &Room<'_>| row(b, r, -1.6, 1., r.f + 3.3, |_, _, _| false);
        r.single = true;
        assert!(!call(&b, &r));
        r.single = false;
        assert!(!row(&b, &r, -1.6, 1., r.f + 3.3, |_, _, _| true));
        Arc::get_mut(&mut b.course).unwrap().stations[0].stop.code = "350".into();
        assert!(!call(&b, &r));
        assert!(b.lamps.take().unwrap().is_empty());
        assert!(b.finish().draws.is_empty());
    }

    #[test]
    fn a_cut_pair_is_skipped_and_the_others_switch_together() {
        let (b, mut r) = platform(-1.);
        r.a = r.d - 97.08;
        let opening = r.d + 97.08 + OFFSET;
        assert!(row(&b, &r, -1.6, 1., r.f + 3.3, |d, _, m| (d - opening).abs() < m));
        assert_eq!(b.lamps.take().unwrap().len(), 76);
        let mut seen = [false; 3];
        for draw in b.finish().draws {
            if let Some(range) = draw.range {
                let index = BANDS.iter().position(|&(_, a, z)| range.near == a && range.far == z).unwrap();
                seen[index] = true;
                assert_eq!(range.hysteresis, 0.);
            }
        }
        assert!(seen.into_iter().all(|s| s));
        assert!(BANDS[2].2.is_infinite());
    }
}
