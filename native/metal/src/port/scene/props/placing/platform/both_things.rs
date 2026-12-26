//! The furniture added after comparing the photographs of the Ansan,
//! Suin-Bundang, Gyeongchun and Gyeongui-Jungang lines with the platforms:
//! it stands on the same ground whichever way the train goes, clear of the
//! stairs and of the edge.
use super::super::shared_ground::courses;
use super::{PLACED, counted};
use super::clear::{Drawn, drawn};
use crate::js;
use crate::material::Surfaces;
use crate::scene::station::Station;
use crate::scene::turnout::platform_access;
use crate::scene::way::gap_at;
use crate::seoul::map::on;
use crate::seoul::network::{Database, seoul_network};

/// Line, station, thing, and metres from the stairs. None against a wall or
/// beside the machines.
const ADDED: [(&str, &str, &str, Option<f64>); 26] = [
    ("K4", "448", "bottle", Some(-33.)),
    ("K4", "450", "basket", None),
    ("Kd", "K252", "basket", None),
    ("Kd", "K209", "basket", Some(-33.)),
    ("Kd", "K210", "basket", Some(-33.)),
    ("Kd", "K261", "bottle", Some(-48.)),
    ("Kd", "K261", "basket", Some(48.)),
    ("Kf", "P126", "bottle", Some(24.)),
    ("Kf", "P128", "stop", Some(-24.)),
    ("Kf", "P131", "stop", Some(33.)),
    ("Kf", "P132", "phone", Some(-24.)),
    ("Kf", "P133", "basket", Some(33.)),
    ("Kf", "P139", "phone", Some(24.)),
    ("Kc", "K124", "stop", Some(33.)),
    ("Kc", "K135", "bottle", Some(24.)),
    ("Kc", "K316", "basket", Some(43.)),
    ("Kc", "K321", "basket", Some(24.)),
    ("Kc", "K330", "basket", Some(-33.)),
    ("KcS", "P313", "basket", Some(18.)),
    ("KcS", "P313", "bottle", Some(-18.)),
    ("Kc", "K115", "wall bottle", None),
    ("Kc", "K115", "basket", None),
    ("Kc", "K134", "wall bottle", None),
    ("Kd", "K261", "wall hydrant", None),
    ("KcS", "P314", "side bottle", None),
    ("KcS", "P314", "side basket", None),
];

#[test]
fn the_added_things_stand_in_both_directions() {
    /// The foot of the stairs, its strip and two metres.
    const ROOM: f64 = 11.07;
    const EDGE: f64 = 0.9;
    /// The two tracks of a station are surveyed apart.
    const SAME: f64 = 5.;
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let mut wrong: Vec<String> = vec![];
    // As the lines run now, and on the shared map those that are not yet on it.
    let all = [false, true].into_iter().flat_map(|later| ADDED.map(|row| (row, later)));
    for ((line, code, name, place), later) in all.filter(|((line, ..), later)| !later || !on(line)) {
        let mut sides: Vec<Vec<[f64; 2]>> = vec![];
        for dir in [1_f64, -1_f64] {
            let c = courses(&db, line, dir)[usize::from(later)].clone();
            let Some(st) = c.stations.iter().find(|s| s.stop.code == code && !s.absent) else {
                wrong.push(format!("{line} {dir:+} {code}: no platform"));
                continue;
            };
            PLACED.with_borrow_mut(Vec::clear);
            drop(drawn());
            drop(Station::new(&c, &kit, st, &net));
            // From here on `c` and `st` are those of the model.
            let Some(Drawn { c, st, things, .. }) = drawn() else {
                wrong.push(format!("{line} {dir:+} {code}: nothing drawn"));
                continue;
            };
            let access = platform_access(&c, &st);
            let gap = gap_at(&c, st.d);
            let mut spots: Vec<[f64; 2]> = vec![];
            let mut found: usize = 0;
            for &(_, d, x) in things.iter().filter(|t| t.0 == name) {
                let along = (d - access) * counted(&c, code);
                // The posts of Soraepogu are 13.7 m apart, the others 7.3 m.
                if place.is_none_or(|p| js::abs(along - p) < 7.) {
                    found += 1;
                }
                if js::abs(along) < ROOM {
                    wrong.push(format!("{line} {dir:+} {code} {name}: {along:.1} m from the stairs"));
                }
                let edge = js::min(js::abs(x), js::abs(x - gap)) - js::abs(st.edge);
                if edge < EDGE {
                    wrong.push(format!("{line} {dir:+} {code} {name}: {edge:.2} m from the edge"));
                }
                let p = c.place(d, x * c.layout_sign(d), 0.);
                spots.push([p.x, p.z]);
            }
            if found == 0 {
                wrong.push(format!("{line} {dir:+} {code}: no {name} at {place:?}"));
            }
            sides.push(spots);
        }
        let [one, two] = &sides[..] else { continue };
        for (here, there, seen) in [(one, two, 1_i32), (two, one, -1_i32)] {
            for p in here {
                if !there.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < SAME) {
                    wrong.push(format!("{line} {code} shared {} {name} at {:.1}, {:.1} is seen from {seen:+} only", later || on(line), p[0], p[1]));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
