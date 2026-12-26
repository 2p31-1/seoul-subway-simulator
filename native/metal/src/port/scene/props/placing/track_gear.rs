//! Where the cases of `track_gear_kr` lie. The block plan has the places, a
//! fixed distance before each signal, and `wayside::receiver` checks that no rail
//! of a turnout is in the way. No photograph shows how far the signal is, so
//! those distances are estimates.
use super::super::track_gear_kr::{Gear, mesh};
use super::*;
use crate::course::{Course, Platform};
use crate::geom::Matrix4;
use crate::material::WEB_LOOK;
use crate::scene::geometry::BESIDE;
use crate::scene::lane_station::facing;
use crate::scene::rail_signals::plan_head::{applies, national};
use crate::scene::way::gap_at;
use crate::scene::wayside::{cross_section, receiver};
use crate::scene::wayside_plan::{Beacon, BeaconKind, Signal, SignalRole, WaysidePlan, WaysideSite};
use crate::seoul::trunk::Home;
use std::sync::Arc;

/// From a starting signal back to the coil on the Gyeongui-Jungang Line. At
/// Paldang and Susaek the coil lies about 1.7 m before the first of two
/// balises, and the plan has that one at 9 m.
const STARTING: f64 = 9. + 1.7;
/// The same in the plan, for signals with ATS.
const PLANNED: f64 = 20.;
/// Where photographs show the coil beside the plate with the number of cars:
/// lines, station, and metres from the plate to the middle of the coil, ahead of
/// the train. To about 0.3 m at Paldang and Susaek, 1.5 m at the others. Each
/// photograph shows one track, the other one is taken to be alike.
const PLATED: [(&[&str], &str, f64); 5] = [
    (&["Kc"], "팔당", -0.6),
    // Another coil lies 1.9 m further on, left of the middle.
    (&["Kc"], "수색", -2.3),
    (&["K1", "K1S", "K1D"], "노량진", -4.),
    (&["K1", "K1S", "K1D"], "신도림", 1.5),
    (&["K1"], "온수", 4.),
];
/// From the nose of a stopped train to that plate, as in `stop_sign_kr`.
const NOSE: f64 = 0.8;
/// Least distance between the middles of the plate and of a coil.
const CLEAR: f64 = 0.6;
/// No coil lies further from its signal.
const REACH: f64 = 90.;

/// Draws a beacon of the national railway in the open. False for every other
/// one, which the caller draws. `axis` is the track centre and `shift` the
/// place across it, before the track leans by `roll`.
pub(crate) fn gear(b: &Batch, site: &Beacon, axis: f64, shift: f64, roll: f64) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    let kinds: &[Gear] = match site.kind {
        BeaconKind::Ats => &[Gear::Coil, Gear::Lead],
        BeaconKind::Balise => &[Gear::Balise],
        _ => return false,
    };
    if !national(&b.course, site.d) {
        return false;
    }
    let pose = pose(b, site, axis, shift, roll);
    for kind in kinds {
        mesh(*kind).set(b, &pose);
    }
    true
}

/// +Z looks back at the arriving train and +Y stands on the leaning track.
fn pose(b: &Batch, site: &Beacon, axis: f64, shift: f64, roll: f64) -> Matrix4 {
    let (cos, sin) = (js::cos(roll), js::sin(roll));
    let way = if site.reverse { -1. } else { 1. };
    let point = |along: f64, across: f64| b.coord(site.d + way * along, axis + across * cos, across * sin);
    let right = way * b.course.layout_sign(site.d) * 0.5;
    let back = *Vector3::default().sub_vectors(point(-0.3, shift), point(0.3, shift)).normalize();
    let side = *Vector3::default().sub_vectors(point(0., shift + right), point(0., shift - right)).normalize();
    let up = *Vector3::default().cross_vectors(back, side).normalize();
    let side = *Vector3::default().cross_vectors(up, back);
    let middle = point(0., shift);
    let mut m = *Matrix4::new().make_basis(side, up, back);
    m.set_position(middle.x, middle.y, middle.z);
    m
}

/// The plate with the number of cars before the trains of one direction.
fn plate(c: &Arc<Course>, st: &Platform, reverse: bool) -> f64 {
    if !reverse {
        return c.shift(st.d, c.half_train + NOSE);
    }
    let near = st.d - c.half_train - NOSE;
    // The trains of the opposite road stop by their own course.
    let Some((other, at)) = facing(c, st) else { return near };
    let p = other.place(other.shift(at.d, other.half_train + NOSE), 0., 0.);
    cross_section(c, p.x, p.z, near).0
}

/// The other line whose rails the road at `d` is, the place on its reference
/// course, and whether that is the opposite road there.
fn owner(c: &Arc<Course>, d: f64, reverse: bool) -> Option<(Arc<Course>, f64, bool)> {
    const SAME: f64 = 0.3;
    let home = Home::of(c, d, d, |_, _, _| true);
    let line = &home.course;
    if line.line.code == c.line.code {
        return None;
    }
    let road = if reverse { gap_at(c, d) } else { 0. };
    let p = c.place(d, road * c.layout_sign(d), 0.);
    let (at, x) = cross_section(line, p.x, p.z, home.reference(d));
    let up = js::abs(x) >= SAME;
    (!up || js::abs(x - gap_at(line, at)) < SAME).then(|| (line.clone(), at, up))
}
/// The coil that the line which owns the rails has before the same signal. All
/// lines over one track pass one coil.
fn owned(c: &Arc<Course>, h: &Signal) -> Option<f64> {
    const SAME: f64 = 5.;
    let (line, at, up) = owner(c, h.d, h.reverse)?;
    let sites = WaysidePlan::of(&line);
    let theirs = |s: &WaysideSite| match s {
        WaysideSite::Signal(o) if o.reverse == up && o.role == SignalRole::Departure => coil(&line, o),
        _ => None,
    };
    let there = sites.sites_in(at - SAME, at + SAME).iter().find_map(theirs)?;
    let road = if up { gap_at(&line, there) } else { 0. };
    let p = line.place(there, road * line.layout_sign(there), 0.);
    Some(cross_section(c, p.x, p.z, h.d).0)
}

/// Where the coil of a starting signal lies, if not where the plan has it.
fn coil(c: &Arc<Course>, h: &Signal) -> Option<f64> {
    if h.role != SignalRole::Departure || !applies(c, h) {
        return None;
    }
    let st = c.stations.get(h.station)?;
    let way = if h.reverse { -1. } else { 1. };
    let line = c.line.code.as_str();
    let jungang = line.starts_with("Kc");
    let calls = !st.absent && st.siding.as_deref() != Some("bypass");
    let usual = h.d - way * if jungang { STARTING } else { PLANNED };
    let beside = PLATED.iter().find(|(lines, name, _)| calls && lines.contains(&line) && *name == st.stop.name);
    if let Some(d) = owned(c, h).filter(|_| beside.is_none()) {
        return national(c, d).then_some(d);
    }
    let d = if let Some((_, _, ahead)) = beside {
        plate(c, st, h.reverse) + way * ahead
    } else if calls && js::abs(usual - st.d - way * (c.half_train + NOSE)) < 5. {
        // A signal close to the platform. The coil gives way to the plate.
        let sign = plate(c, st, h.reverse);
        if js::abs(usual - sign) < CLEAR { sign - way * CLEAR } else { usual }
    } else {
        usual
    };
    ((jungang || d != usual) && national(c, d)).then_some(d)
}

/// The coils of the starting signals between `a` and `z` that are not where the
/// plan has them. The plan of the Gyeongui-Jungang Line has none as long as its
/// signals are ATP; seen at Susaek, Digital Media City, Donong and Paldang.
pub(crate) fn starting_coils(c: &Arc<Course>, a: f64, z: f64) -> Vec<Beacon> {
    #[cfg(test)]
    if super::super::BARE.get() {
        return vec![];
    }
    let own = |site: &WaysideSite| {
        let WaysideSite::Signal(h) = site else { return None };
        let d = coil(c, h).filter(|d| *d >= a && *d < z)?;
        Some(Beacon { d, kind: BeaconKind::Ats, reverse: h.reverse })
    };
    WaysidePlan::of(c).sites_in(a - REACH, z + REACH).iter().filter_map(own).collect()
}

/// Lays a beacon on its own road, also where the opposite one has a level of its own.
pub(crate) fn lay(b: &Batch, site: &Beacon) {
    if site.reverse && b.course.beside(site.d) != 0. {
        b.raised((BESIDE, |c, _, d| c.beside(d)), || receiver(b, site));
    } else {
        receiver(b, site);
    }
}
/// The coils and balises on the rails of a line that is built beside another.
/// `wayside` lays them only for the line of the train.
pub(crate) fn gear_beside(b: &Batch, a: f64, z: f64) {
    if WEB_LOOK {
        return;
    }
    let c = &b.course;
    for beacon in starting_coils(c, a, z) {
        lay(b, &beacon);
    }
    for site in WaysidePlan::of(c).sites_in(a, z) {
        if let WaysideSite::Beacon(beacon) = site
            && matches!(beacon.kind, BeaconKind::Ats | BeaconKind::Balise)
            && national(c, beacon.d)
            && !replaced(c, beacon)
        {
            lay(b, beacon);
        }
    }
}
/// Whether `starting_coils` has this coil of the plan at another place.
pub(crate) fn replaced(c: &Arc<Course>, site: &Beacon) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    if site.kind != BeaconKind::Ats {
        return false;
    }
    let d = site.d + if site.reverse { -PLANNED } else { PLANNED };
    let moved = |s: &WaysideSite| matches!(s, WaysideSite::Signal(h) if h.reverse == site.reverse && coil(c, h).is_some());
    WaysidePlan::of(c).sites_in(d - 0.01, d + 0.01).iter().any(moved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::seoul::network::{Database, departure};

    /// The wheels are 1.354 m apart inside. They move by about 2 cm to either
    /// side, and 1.5 cm more are to spare.
    const ROOM: f64 = 1.354 / 2. - 0.035;

    /// The lines ask it again for the roads of others, so it stays.
    static DATA: std::sync::LazyLock<Arc<Database>> =
        std::sync::LazyLock::new(|| Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap());

    fn course(key: &str) -> Arc<Course> {
        let db = &*DATA;
        let (plan, tracks) = departure(db, key, 0, 1., None, None);
        Arc::new(Course::new(&plan.line, 1., &tracks))
    }
    fn beacons(c: &Course) -> Vec<Beacon> {
        let plan = WaysidePlan::of(c);
        plan.sites.iter().filter_map(|s| if let WaysideSite::Beacon(b) = s { Some(*b) } else { None }).collect()
    }

    /// `receiver` lays the coil 0.365 m beside the centre and the balise on it.
    #[test]
    fn the_wheels_pass_beside_everything() {
        for (kind, shift) in [(Gear::Coil, 0.365), (Gear::Balise, 0.)] {
            let [low, high] = mesh(kind).bounds();
            assert!(shift + high[0] <= ROOM && shift + low[0] >= -ROOM, "{kind:?} {low:?} {high:?}");
        }
    }
    #[test]
    fn only_the_national_railway_has_them() {
        // The plan of Kc has coils as well once its signals are ATS.
        for (key, kind) in [("K1", Some(BeaconKind::Ats)), ("Kc", Some(BeaconKind::Balise)), ("K2", None)] {
            let c = course(key);
            let b = Batch::new(&c, &Surfaces::open(), "");
            let all = beacons(&c);
            let ours: Vec<_> = all.iter().filter(|s| gear(&b, s, 0., 0., 0.)).collect();
            assert_eq!(ours.is_empty(), kind.is_none(), "{key}");
            assert!(ours.iter().all(|s| !c.tunnel(s.d)), "{key}");
            assert!(kind.is_none() || ours.iter().any(|s| Some(s.kind) == kind), "{key}");
        }
    }
    /// Upright on a leaning track, facing the train, for both directions.
    #[test]
    fn they_lie_on_the_track() {
        let c = course("K1");
        let b = Batch::new(&c, &Surfaces::open(), "");
        let mut seen = 0_usize;
        for site in beacons(&c).iter().filter(|s| national(&c, s.d)) {
            seen += 1;
            for roll in [-0.08, 0., 0.08] {
                let m = pose(&b, site, 0., 0.365, roll).elements;
                let way = if site.reverse { -1. } else { 1. };
                let [p, q] = [0., 1.].map(|s| b.coord(site.d + way * s, 0., 0.));
                let ahead = m[8] * (q.x - p.x) + m[10] * (q.z - p.z);
                assert!(ahead < -0.9, "{site:?} {ahead}");
                // The grade adds a little to the lean.
                assert!(m[5] > 0.9 && js::abs(js::hypot(&[m[4], m[6]]) - js::abs(roll)) < 0.04, "{site:?} {roll} {m:?}");
                // The right rail of the driver is on +X.
                let right = way * c.layout_sign(site.d);
                let [l, r] = [-right, right].map(|x| b.coord(site.d, x, 0.));
                assert!(m[0] * (r.x - l.x) + m[2] * (r.z - l.z) > 1.8, "{site:?}");
            }
        }
        assert!(seen > 0, "nothing on the track");
    }
    /// Each chunk builds its own, and none twice.
    #[test]
    fn chunks_share_the_starting_coils() {
        for (key, least) in [("Kc", 20), ("K1", 4)] {
            let c = course(key);
            let whole = starting_coils(&c, -200., c.length + 200.);
            assert!(whole.len() >= least, "{key} {}", whole.len());
            let mut parts = vec![];
            let mut a = -200.;
            while a < c.length + 200. {
                parts.extend(starting_coils(&c, a, js::min(a + 60., c.length + 200.)));
                a += 60.;
            }
            let places = |list: &[Beacon]| {
                let mut out: Vec<_> = list.iter().map(|s| (s.d.to_bits(), s.reverse)).collect();
                out.sort();
                out
            };
            assert_eq!(places(&parts), places(&whole), "{key}");
        }
    }
    /// Whether the plan has coils of its own or not.
    #[test]
    fn a_starting_signal_has_one_coil() {
        for key in ["K1", "K1S", "Kc", "Kf", "Kh"] {
            let c = course(key);
            let plan = WaysidePlan::of(&c);
            let kept: Vec<_> = beacons(&c).into_iter().filter(|s| s.kind == BeaconKind::Ats && !replaced(&c, s)).collect();
            let own = starting_coils(&c, -200., c.length + 200.);
            let mut seen = 0_usize;
            for site in &plan.sites {
                let WaysideSite::Signal(h) = site else { continue };
                // Nothing is laid beyond the ends of the course.
                if h.role != SignalRole::Departure || !applies(&c, h) || h.d < 0. || h.d > c.length {
                    continue;
                }
                let way = if h.reverse { -1. } else { 1. };
                if !national(&c, h.d - way * STARTING) {
                    continue;
                }
                let near = |s: &&Beacon| s.reverse == h.reverse && (0. ..60.).contains(&((h.d - s.d) * way));
                let n = kept.iter().chain(&own).filter(near).count();
                seen += 1;
                assert!(n <= 1 && (n == 1 || !matches!(key, "K1" | "K1S" | "Kc")), "{key} {h:?} {n}");
            }
            assert!(seen > 0 || !matches!(key, "K1" | "K1S" | "Kc"), "{key}: no starting signal");
        }
    }
    /// The coil and the plate with the number of cars never touch.
    #[test]
    fn coils_keep_clear_of_the_stop_plates() {
        let mut seen = 0_usize;
        for key in ["K1", "K1S", "K1D", "Kc", "Kf", "Kh"] {
            let c = course(key);
            let kept = beacons(&c).into_iter().filter(|s| s.kind == BeaconKind::Ats && !replaced(&c, s));
            for site in kept.chain(starting_coils(&c, -200., c.length + 200.)).filter(|s| national(&c, s.d)) {
                let st = c.nearest(site.d);
                if st.absent || st.siding.as_deref() == Some("bypass") {
                    continue;
                }
                seen += 1;
                let gap = js::abs(site.d - plate(&c, st, site.reverse));
                assert!(gap > CLEAR - 0.01, "{key} {} {site:?} {gap}", st.stop.name);
            }
        }
        assert!(seen > 0, "no coil at any platform");
    }
    #[test]
    fn the_photographed_stations_are_found() {
        for (lines, name, ahead) in PLATED {
            for key in lines {
                let c = course(key);
                let st = c.stations.iter().find(|s| s.stop.name == name).expect(name);
                let d = plate(&c, st, false) + ahead;
                let list = starting_coils(&c, d - 0.01, d + 0.01);
                assert_eq!(list.len(), 1, "{key} {name}");
                assert!(js::abs(d - st.d) < st.half, "{key} {name}: not beside the platform");
            }
        }
    }
    /// Prints what `receiver` leaves out beside the rails of a turnout. By the
    /// tables of the loops there is none before a starting signal.
    #[test]
    fn few_are_left_out_at_turnouts() {
        let kit = Surfaces::open();
        let (mut seen, mut left) = (0_usize, 0_usize);
        for key in ["K1", "K1S", "K4", "Kc", "Kd", "Kf", "Kh", "Ki"] {
            let c = course(key);
            let kept = beacons(&c).into_iter().filter(|s| !replaced(&c, s));
            let all: Vec<_> = kept.chain(starting_coils(&c, -200., c.length + 200.)).filter(|s| national(&c, s.d)).collect();
            let mut out = 0;
            for site in &all {
                let b = Batch::new(&c, &kit, "");
                crate::scene::wayside::receiver(&b, site);
                if b.finish().draws.is_empty() {
                    out += 1;
                    println!("{key} {} {:.1} {site:?}", c.nearest(site.d).stop.name, site.d - c.nearest(site.d).d);
                }
            }
            println!("{key}: {out} of {}", all.len());
            seen += all.len();
            left += out;
        }
        // Some are there to be looked at, and some of them are laid.
        assert!(left < seen, "{left} of {seen}");
    }

    /// South of Gangmae the down road runs up to 7 m over the other one, which keeps its beacons.
    #[test]
    fn beacons_of_the_opposite_road_lie_on_its_rails() {
        use crate::seoul::network::make_departure;
        let (plan, tracks) = make_departure(&DATA, "Kc", 0, 1.0_f64, None, None, true);
        let c = Arc::new(Course::new(&plan.line, 1.0_f64, &tracks));
        let kit = Surfaces::open();
        let low = |put: &dyn Fn(&Batch)| {
            let b = Batch::new(&c, &kit, "");
            put(&b);
            let model = b.finish();
            model.draws.iter().flat_map(|r| &r.instances).map(|i| f64::from(i.columns[3][1])).fold(f64::INFINITY, f64::min)
        };
        let mut seen: usize = 0;
        for site in beacons(&c).iter().filter(|s| s.reverse && c.beside(s.d).abs() > 1.0_f64 && national(&c, s.d)) {
            let (flat, laid) = (low(&|b: &Batch| receiver(b, site)), low(&|b: &Batch| lay(b, site)));
            if !flat.is_finite() {
                continue;
            }
            seen += 1;
            assert!((laid - flat - c.beside(site.d)).abs() < 0.05_f64, "{site:?}: {flat} {laid}");
        }
        assert!(seen > 0);
    }
}
