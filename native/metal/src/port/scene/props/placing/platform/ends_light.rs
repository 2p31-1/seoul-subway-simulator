//! The corners of the screen doors on the light railways and at Gyeyang. The
//! screens turn at the end of the platform into one glazed service door and a
//! pier. What is there was seen in photographs. Sizes are estimates against
//! the screen doors.
use super::*;

/// The screens of the edge leave off here, and here the pier ends.
const START: f64 = 0.31;
pub(crate) const REACH: f64 = 1.2;
const PIER: f64 = 0.24;
const TOP: f64 = 2.2;
const HIGH: f64 = 2.95;

/// Which corners there are.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Look {
    /// The U Line. From the cab, the end towards Tapseok on the platform for
    /// Balgok: Hoeryong (#8980), LRT Uijeongbu (#8971), City Hall (#8967),
    /// Heungseon (#8963), Jungang (#8958), Dongo (#8954), Saemal (#8950), the
    /// provincial office (#8946), Hyoja (#8942) and Eoryong (#8935). From the
    /// platform: LRT Uijeongbu (#6459, #6465, #8000), Dongo (#7226) and Tapseok
    /// (#43864). The other stations and ends are taken to be alike.
    Uline,
    /// The EverLine since it has screen doors: Eojeong (#46444) and Gojin
    /// (#46907), one end each. The other three are taken to be alike.
    Ever,
    /// Gyeyang (#41296, #47654): beside the room at the end towards Ara, on the
    /// platform for Songdo.
    Gyeyang,
    /// Kangnam Univ. (#6885): no corner, but two plates on the glazed end.
    Plates,
}
pub(super) fn look(line: &str, stop: &str) -> Option<Look> {
    if bare() || WEB_LOOK {
        return None;
    }
    match line {
        _ if line.starts_with("Kj") && ("U110"..="U125").contains(&stop) => Some(Look::Uline),
        "Kk" if matches!(stop, "Y113" | "Y121") => Some(Look::Ever),
        "Kk" if stop == "Y111" => Some(Look::Plates),
        "Ka" if stop == "I110" => Some(Look::Gyeyang),
        _ => None,
    }
}
/// The glazed end of an EverLine platform begins behind the corner.
pub(crate) fn turned(line: &str, stop: &str) -> bool {
    look(line, stop) == Some(Look::Ever)
}
/// Is this the end the trains of a platform come from, on the platform for the
/// last stop of the line? `own` is the platform of the course itself.
fn rear(c: &Course, own: bool, way: f64) -> bool {
    own == (c.dir > 0.) && way * c.dir < 0.
}
/// How much further from the edge the room at the end `way` begins, on the side
/// `s` of the station.
pub(crate) fn room(c: &Course, st: &Platform, way: f64, s: f64) -> f64 {
    let there = look(&c.line.code, &st.stop.code) == Some(Look::Gyeyang) && rear(c, s == st.side, way);
    if there { REACH - 0.55 } else { 0. }
}
/// The steel cases at the ends of the EverLine platforms belong to the barrier
/// before the screen doors (#8717, #9010, #9063). They are gone from the ends
/// seen since: Gimnyangjang (#7463) and Myongji Univ. (#217). The other
/// stations are taken to be alike, the cases would stand in the screens.
pub(crate) fn cases() -> bool {
    bare() || WEB_LOOK
}
/// Yangchon (#7078, #7084): only the small sashes at the top are four across,
/// the panes below them are two.
pub(crate) fn wide_panes() -> bool {
    !bare() && !WEB_LOOK
}
/// The end wall of the U Line closes the platform, there is no railing before
/// it. The floor goes on to the wall.
pub(crate) fn walled(b: &Batch, stop: &str, end: f64, way: f64, [left, right]: [f64; 2], f: f64) -> bool {
    if look(&b.course.line.code, stop) != Some(Look::Uline) {
        return false;
    }
    b.box_(Mat::GRANITE, end + way * 0.205, (left + right) / 2., f - 0.085, right - left, 0.16, 0.23, 0xc9ccc8);
    true
}

/// One edge with screens at the end `way` of its platform, `wide` across. `s`
/// is the way from the edge onto the platform.
pub(super) fn corner(b: &Batch, st: &Platform, look: Look, [edge, s]: [f64; 2], wide: f64, way: f64, end: f64, floor: f64) {
    let c = &b.course;
    let own = js::abs(edge - st.side * st.edge) < 0.05;
    let rear = rear(c, own, way);
    let back = match look {
        Look::Plates | Look::Gyeyang if !rear => return,
        Look::Ever | Look::Plates => 0.12,
        _ => 0.04,
    };
    let turn = Corner { b, at: end - way * back, way, edge, s, floor };
    if look == Look::Plates {
        placed("light plates", turn.at, turn.x(1.5));
        for (y, high, wide, color) in [(1.72, 0.5, 0.36, 0xb8322e), (1.25, 0.3, 0.32, 0xe6b52a)] {
            turn.slab(Mat::PAINT, [1.5 - wide / 2., 1.5 + wide / 2.], [y - high / 2., y + high / 2.], 0., 0.01, color);
        }
        return;
    }
    placed("light corner", turn.at, turn.x(START));
    turn.door(look);
    match look {
        Look::Uline => {
            turn.camera();
            // LRT Uijeongbu, for Balgok at the end towards Beomgol (#6465, #8000).
            if &*st.stop.code == "U113" && own == (c.dir < 0.) && way * c.dir < 0. {
                turn.bottle(REACH + 0.2);
            }
        }
        Look::Ever => turn.camera(),
        _ => {
            if wide > 4.4 {
                turn.steel_door([2.3, 3.7]);
            }
            turn.bottle(REACH + 0.25);
        }
    }
}

struct Corner<'a> {
    b: &'a Batch,
    at: f64,
    way: f64,
    edge: f64,
    s: f64,
    floor: f64,
}
impl Corner<'_> {
    fn x(&self, u: f64) -> f64 {
        self.edge + self.s * u
    }
    /// From u to v out from the edge and from y to z up, `out` before the end.
    fn slab(&self, mat: Mat, [u, v]: [f64; 2], [y, z]: [f64; 2], out: f64, deep: f64, color: u32) {
        let d = self.at - self.way * (out + deep / 2.);
        self.b.box_(mat, d, self.x((u + v) / 2.), self.floor + (y + z) / 2., v - u, z - y, deep, color);
    }
    /// The pane in its black gasket, the pier beside it and the head over both.
    fn door(&self, look: Look) {
        let (frame, pier, head) = match look {
            Look::Uline => (0xd3d7d9, 0xa4a9ad, 0xc3c9cc),
            Look::Ever => (0xdfe2df, 0xc9ccc9, 0xd2d5d2),
            _ => (0xcfd2d2, 0x8d8378, 0x8d8378),
        };
        let end = REACH - PIER;
        self.slab(Mat::BASE, [START, REACH], [TOP, HIGH], 0., 0.14, head);
        self.slab(Mat::BASE, [end, REACH], [0., TOP], 0., 0.14, pier);
        for part in [[START, START + 0.08], [end - 0.06, end]] {
            self.slab(Mat::BASE, part, [0., TOP], 0.02, 0.1, frame);
        }
        let [u, v] = [START + 0.08, end - 0.06];
        self.slab(Mat::BASE, [u, v], [0., 0.16], 0.02, 0.1, frame);
        self.slab(Mat::BASE, [u, v], [TOP - 0.05, TOP], 0.02, 0.1, frame);
        for part in [[u, u + 0.035], [v - 0.035, v]] {
            self.slab(Mat::RUBBER, part, [0.16, TOP - 0.05], 0.04, 0.06, 0x1d2022);
        }
        for part in [[0.16, 0.2], [TOP - 0.09, TOP - 0.05]] {
            self.slab(Mat::RUBBER, [u + 0.035, v - 0.035], part, 0.04, 0.06, 0x1d2022);
        }
        self.slab(Mat::GLASS, [u + 0.035, v - 0.035], [0.2, TOP - 0.09], 0.064, 0.012, 0xc4d2d3);
        // The bar that opens the door, red on the U Line and steel at Gyeyang.
        let bar = match look {
            Look::Uline => Some(0xa93a34),
            Look::Gyeyang => Some(0x8d9295),
            _ => None,
        };
        if let Some(color) = bar {
            self.slab(Mat::PAINT, [u + 0.02, v - 0.02], [1.04, 1.1], 0.1, 0.03, color);
        }
        if look == Look::Uline {
            // The yellow plate over the door, without its words.
            let m = (START + end) / 2.;
            self.slab(Mat::PAINT, [m - 0.17, m + 0.17], [2.52, 2.66], 0.14, 0.006, 0xe2ae2c);
        }
    }
    /// A camera on a short post over the pier, turned along the platform.
    fn camera(&self) {
        let (b, u, y) = (self.b, REACH - PIER / 2., self.floor + HIGH);
        let d = self.at - self.way * 0.07;
        super::overhead::held(b, "pier camera", d, self.x(u), b.coord(d, self.x(u), y));
        add_detail(b, b.coord(d, self.x(u), y), "Platform camera", |b, _| {
            b.box_(Mat::STEEL, d, self.x(u), y + 0.12, 0.035, 0.24, 0.035, 0x9ea3a5);
            b.box_(Mat::PAINT, d - self.way * 0.08, self.x(u), y + 0.28, 0.1, 0.1, 0.3, 0xd9dcdb);
            b.box_(Mat::RUBBER, d - self.way * 0.235, self.x(u), y + 0.28, 0.075, 0.075, 0.012, 0x1c1f21);
        });
    }
    fn bottle(&self, u: f64) {
        let d = self.at - self.way * 0.36;
        let p = self.b.coord(d, self.x(u), self.floor);
        let yaw = self.b.frame(d).yaw + if self.way > 0. { js::PI } else { 0. };
        placed("light bottle", d, self.x(u));
        add_detail(self.b, p, "Platform extinguisher", |b, lod| {
            kit::model(b, p, yaw, 0, lod, Kind::Extinguisher);
        });
    }
    /// Two grey leaves on the wall of the room, a dark window in the far one.
    fn steel_door(&self, [u, v]: [f64; 2]) {
        const WALL: f64 = 0.14;
        let middle = (u + v) / 2.;
        self.slab(Mat::RUBBER, [u, v], [0.02, 2.16], WALL, 0.012, 0x6d7275);
        for part in [[u + 0.04, middle - 0.01], [middle + 0.01, v - 0.04]] {
            self.slab(Mat::BASE, part, [0.05, 2.12], WALL + 0.012, 0.012, 0x9a9fa1);
        }
        self.slab(Mat::RUBBER, [middle + 0.2, middle + 0.46], [1.25, 1.75], WALL + 0.024, 0.006, 0x24282b);
        self.slab(Mat::STEEL, [middle + 0.05, middle + 0.09], [0.98, 1.14], WALL + 0.024, 0.03, 0x4d5254);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::pieces::{points, put};
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// No steel case of the old barrier stands in the screens of today.
    #[test]
    fn the_old_cases_of_the_everline_are_gone() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        for dir in [1_f64, -1_f64] {
            let start = if dir > 0_f64 { 0 } else { db.route("Kk").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "Kk", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            for code in ["Y112", "Y118", "Y119", "Y123"] {
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let model = clear::drawn().unwrap();
                let end = |d: f64| js::abs(js::abs(d - model.st.d) - model.st.half) < 1.5_f64;
                let near = |a: f64, b: f64| js::abs(a - b) < 0.001_f64;
                let count = model.boxes.iter().filter(|p| end(p.d) && near(p.h, 1.24_f64) && near(p.l, 0.5_f64)).count();
                assert_eq!(count, 0, "{dir:+} {code}");
            }
        }
    }

    /// The real stations have the corners, trains of both directions see them
    /// at the same ends, and nothing comes near a train.
    #[test]
    fn the_corners_of_the_light_lines_clear_the_trains() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let sites = [("Kj", "U113", 4, 1), ("Kj", "U118", 4, 0), ("Kk", "Y113", 4, 0), ("Kk", "Y121", 4, 0), ("Ka", "I110", 1, 1)];
        for (line, code, corners, bottles) in sites {
            let mut seen: Vec<Vec<[f64; 2]>> = vec![];
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let model = clear::drawn().unwrap();
                let (c, st) = (&model.c, &model.st);
                let named = |name: &str| model.things.iter().filter(|p| p.0 == name).map(|p| [p.1, p.2]).collect::<Vec<_>>();
                let list = named("light corner");
                assert_eq!(list.len(), corners, "{line} {dir:+} {code}");
                assert_eq!(named("light bottle").len(), bottles, "{line} {dir:+} {code}");
                for p in &list {
                    assert!(js::abs(p[0] - st.d) > c.half_train, "{line} {dir:+} {code}: beside the train at {:.1}", p[0] - st.d);
                }
                let ground = |[d, x]: [f64; 2]| {
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    [p.x, p.z]
                };
                seen.push(list.into_iter().chain(named("light bottle")).map(ground).collect());
                let look = look(line, code).unwrap();
                let floor = c.line.train.floor - 0.026;
                for &[left, right] in &model.floors {
                    for way in [1., -1.] {
                        let d = st.d + way * st.half;
                        let gap = gap_at(c, d);
                        let near = |x: f64| js::min(js::abs(x), js::abs(x - gap));
                        let (edge, s) = if near(left) < near(right) { (left, 1.) } else { (right, -1.) };
                        let b = Batch::new(c, &kit, "platform end");
                        corner(&b, st, look, [edge, s], right - left, way, d, floor);
                        let model = b.finish();
                        crate::scene::props::shine::dull("platform end", &model.draws, &kit, Some([c.frame(d).dx, c.frame(d).dz]));
                        let spare = |q: &crate::geom::Vector3| {
                            let axis = c.frame(d);
                            let along = d + (q.x - axis.x) * axis.dx + (q.z - axis.z) * axis.dz;
                            let axis = c.frame(along);
                            let x = axis.flat(-(q.x - axis.x) * axis.dz + (q.z - axis.z) * axis.dx) * c.layout_sign(along);
                            near(x) - c.line.train.width / 2.
                        };
                        for q in &points(&model) {
                            assert!(spare(q) > 0.2, "{line} {dir:+} {code}: {:.3} m to the train", spare(q));
                        }
                        // A box or a mesh on the track would be seen.
                        let seen = |m: &crate::model::Model| points(m).iter().any(|q| spare(q) < 0.0_f64);
                        assert!(put(c, &kit, [d, 0.0_f64, 1.0_f64]).iter().all(seen), "{line} {dir:+} {code}: blind");
                    }
                }
            }
            // The two tracks are surveyed apart and differ along the line.
            for p in &seen[0] {
                let off = seen[1].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, js::min);
                assert!(off < 3.5, "{line} {code}: {off:.1} m from the one of the other direction");
            }
        }
    }
}
