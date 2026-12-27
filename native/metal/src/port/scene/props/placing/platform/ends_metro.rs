//! The ends of three elevated stations of Line 2 where the screen doors turn the
//! corner and go on across the platform. What is there was seen in
//! photographs. All sizes are estimates against the screen doors.
use super::*;
use crate::scene::konkuk::gate_glass;

/// The walls begin where the screen doors of the edge leave off.
const START: f64 = 0.3;
const PALE: u32 = 0xe9ebe6;
const GREEN: u32 = 0x2f9a55;
const SLATE: u32 = 0x5a6168;
const BLACK: u32 = 0x1e2022;

/// How far before its end a platform is closed at the end `way`. Dangsan at
/// the end towards the river on both platforms, Daerim at the end towards
/// Sindorim on the platform of the outer circle, and Konkuk University at the
/// end towards Guui on the same one.
fn closed(c: &Course, stop: &str, d: f64, way: f64, [left, right]: [f64; 2]) -> Option<f64> {
    if bare() || WEB_LOOK || c.line.code != "K2" || way != c.dir {
        return None;
    }
    let middle = (left + right) / 2.;
    let own = js::abs(middle) < js::abs(middle - gap_at(c, d));
    match stop {
        // Before the two cabinets that stand at the end.
        "237" => Some(1.98),
        "233" if own == (c.dir < 0.) => Some(0.12),
        // Clear of the last post of the outer wall.
        "212" if own == (c.dir < 0.) => Some(0.35),
        _ => None,
    }
}
/// The end `way` of a platform at `d`, `fence` the side of its outer wall.
/// False where nothing was seen.
pub(crate) fn close(b: &Batch, stop: &str, d: f64, way: f64, span: [f64; 2], fence: f64, floor: f64) -> bool {
    let Some(back) = closed(&b.course, stop, d, way, span) else { return false };
    let [left, right] = span;
    let edge = if fence < 0. { right } else { left };
    let end = End { b, at: d - way * back, way, edge, fence, floor };
    placed("metro end", end.at, edge + fence);
    match stop {
        "237" => end.gate(right - left),
        "212" => end.low(right - left),
        _ => end.room(right - left),
    }
    true
}

/// `false` leaves the glass of `namwirye_station` alone at the end of the platform.
const NAMWIRYE: bool = true;
/// Namwirye. The platform towards Moran is closed at the front end of its trains (3001,
/// 7968): the wall of the screen doors turns the corner. It is drawn before the glass of
/// `namwirye_station`. The other three ends were not seen or not told apart.
pub(crate) fn namwirye(b: &Batch, st: &Platform, d: f64, [left, right]: [f64; 2], fence: f64, floor: f64) {
    let dir = b.course.dir;
    let onward = (fence == st.side) == (dir > 0.);
    if bare() || WEB_LOOK || !NAMWIRYE || !onward || (d - st.d) * dir <= 0. {
        return;
    }
    let edge = if fence < 0. { right } else { left };
    let end = End { b, at: d - dir * 0.1, way: dir, edge, fence, floor };
    placed("metro end", end.at, edge + fence);
    end.windows(right - left);
}

struct End<'a> {
    b: &'a Batch,
    at: f64,
    way: f64,
    edge: f64,
    fence: f64,
    floor: f64,
}
impl End<'_> {
    fn x(&self, u: f64) -> f64 {
        self.edge + self.fence * u
    }
    /// From u to v out from the edge and from y to z up, `out` before the wall.
    fn slab(&self, mat: Mat, [u, v]: [f64; 2], [y, z]: [f64; 2], out: f64, deep: f64, color: u32) {
        let d = self.at - self.way * (out + deep / 2.);
        self.b.box_(mat, d, self.x((u + v) / 2.), self.floor + (y + z) / 2., v - u, z - y, deep, color);
    }
    /// A pane in a black frame over a steel plate, which is too dull to mirror the headlamps.
    fn pane(&self, [u, v]: [f64; 2], top: f64) {
        self.slab(Mat::BASE, [u, v], [0., 0.18], 0.02, 0.06, 0xa9a69c);
        self.slab(Mat::GLASS, [u + 0.05, v - 0.05], [0.23, top - 0.05], 0.045, 0.012, 0xc9d8da);
        for part in [[u, u + 0.05], [v - 0.05, v]] {
            self.slab(Mat::BASE, part, [0.18, top], 0.02, 0.06, BLACK);
        }
        for part in [[0.18, 0.23], [top - 0.05, top]] {
            self.slab(Mat::BASE, [u + 0.05, v - 0.05], part, 0.02, 0.06, BLACK);
        }
    }
    /// The white band over the doors with its green line.
    fn band(&self, across: [f64; 2], [low, high]: [f64; 2]) {
        self.slab(Mat::BASE, across, [low, high], 0., 0.14, PALE);
        self.slab(Mat::PAINT, across, [low + 0.05, low + 0.09], 0.14, 0.004, GREEN);
    }

    /// Dangsan (#7868 and #7958 for the inner circle, #7952 and #7954 for the
    /// outer one, #5338, #4264): a door with a plate for no entry and exit, a
    /// second one with a red bar, and a railing as far as the outer wall.
    fn gate(&self, wide: f64) {
        const TOP: f64 = 2.3;
        const LAST: f64 = 2.6;
        self.band([START, LAST], [TOP, 2.92]);
        for u in [START, 1.4, LAST - 0.12] {
            self.slab(Mat::BASE, [u, u + 0.12], [0., TOP], 0., 0.1, SLATE);
        }
        self.pane([START + 0.12, 1.4], TOP);
        self.pane([1.52, LAST - 0.12], TOP);
        self.slab(Mat::PAINT, [1.57, LAST - 0.17], [1.0, 1.07], 0.08, 0.03, 0xc23a30);
        self.slab(Mat::PAINT, [1.85, 2.2], [1.005, 1.065], 0.11, 0.004, 0xe3b52a);
        let middle = (START + 1.52) / 2.;
        self.slab(Mat::PAINT, [middle - 0.23, middle + 0.23], [1.5, 1.8], 0.06, 0.006, 0xefefe6);
        // Red for no entry on the left of the reader, green for the exit.
        let left = if self.way * self.fence > 0. { -1. } else { 1. };
        for (s, color) in [(left, 0xc8372f), (-left, 0x3c9a58)] {
            let m = middle + s * 0.11;
            self.slab(Mat::PAINT, [m - 0.08, m + 0.08], [1.59, 1.75], 0.066, 0.003, color);
            self.slab(Mat::PAINT, [m - 0.05, m + 0.05], [1.655, 1.685], 0.069, 0.002, 0xf4f4ee);
        }
        let [p, q] = [self.x(LAST), self.x(wide - 0.16)];
        ends_more::bars(self.b, self.at - self.way * 0.05, [js::min(p, q), js::max(p, q)], self.floor);
    }

    /// Konkuk University (#47636, #47639): the low gates turn the corner. A door
    /// with a small case beside it comes first, then panes like those along the
    /// edge. The door of car 10 is next to them on the platform whose trains
    /// leave this end behind, which tells the end. How far the panes go is out
    /// of the picture. They are taken to reach the outer wall.
    fn low(&self, wide: f64) {
        const IVORY: u32 = 0xe9e9e3;
        const DOOR: f64 = 1.5;
        let glass = gate_glass(self.b);
        let end = wide - 0.16;
        self.slab(Mat::BASE, [START - 0.1, START], [0., 1.63], 0., 0.1, IVORY);
        let n = js::max(1., js::ceil((end - DOOR) / 1.3));
        let mut parts = vec![[START, DOOR]];
        parts.extend(js::range(0., n).map(|i| [i, i + 1.].map(|j| DOOR + (end - DOOR) * j / n)));
        for [u, v] in parts {
            self.slab(Mat::BASE, [u, v], [0., 0.35], 0., 0.09, IVORY);
            self.slab(glass, [u + 0.06, v - 0.06], [0.35, 1.56], 0.03, 0.03, 0xffffff);
            self.slab(Mat::BASE, [u, v], [1.56, 1.63], 0., 0.09, IVORY);
            for part in [[u, u + 0.06], [v - 0.06, v]] {
                self.slab(Mat::BASE, part, [0.35, 1.56], 0., 0.085, IVORY);
            }
        }
        self.slab(Mat::PAINT, [START + 0.07, START + 0.27], [1.14, 1.5], 0.09, 0.1, 0xeeeeea);
        self.slab(Mat::RUBBER, [START + 0.11, START + 0.23], [1.32, 1.46], 0.19, 0.004, BLACK);
        // Two notices on the door, a dark one and a pale one.
        self.slab(Mat::PAINT, [0.72, 1.28], [1.28, 1.48], 0.062, 0.004, 0x2b2622);
        self.slab(Mat::PAINT, [0.84, 1.16], [1.06, 1.22], 0.062, 0.004, 0xe4e0d4);
    }

    /// Namwirye (3001): a window, a steel door, three windows and a cabinet in the
    /// corner, in parts of the width. A red case hangs beside the door (7968).
    fn windows(&self, wide: f64) {
        const IVORY: u32 = 0xe4e2dc;
        const HIGH: f64 = 2.6;
        const TOP: f64 = 2.02;
        const LOW: f64 = 0.23;
        let [first, door, next, last, corner, end] = [0.045, 0.165, 0.27, 0.755, 0.84, 0.945].map(|k| k * wide);
        let third = (last - next) / 3.;
        let panes = [[first, door], [next, next + third], [next + third, next + 2. * third], [next + 2. * third, last]];
        self.slab(Mat::BASE, [START, wide - 0.16], [TOP, HIGH], 0., 0.12, IVORY);
        self.slab(Mat::BASE, [START, wide - 0.16], [0., LOW], 0., 0.12, IVORY);
        for part in [[START, first], [door, next], [last, wide - 0.16]] {
            if part[1] > part[0] {
                self.slab(Mat::BASE, part, [LOW, TOP], 0., 0.12, IVORY);
            }
        }
        for [u, v] in panes {
            let u = js::max(u, START);
            self.slab(Mat::GLASS, [u + 0.06, v - 0.06], [LOW + 0.06, TOP - 0.06], 0.045, 0.012, 0xc9d8da);
            for part in [[u, u + 0.06], [v - 0.06, v]] {
                self.slab(Mat::BASE, part, [LOW, TOP], 0.03, 0.1, BLACK);
            }
            for part in [[LOW, LOW + 0.06], [TOP - 0.06, TOP]] {
                self.slab(Mat::BASE, [u + 0.06, v - 0.06], part, 0.03, 0.1, BLACK);
            }
        }
        // The leaf of the door, its latch and the case.
        self.slab(Mat::RUBBER, [door + 0.03, next - 0.09], [0.05, TOP], 0.12, 0.004, 0x8b8d8a);
        self.slab(Mat::BASE, [door + 0.04, next - 0.1], [0.06, TOP - 0.01], 0.124, 0.008, IVORY);
        self.slab(Mat::RUBBER, [next - 0.15, next - 0.12], [1., 1.12], 0.132, 0.02, 0x2c2e30);
        self.slab(Mat::PAINT, [next - 0.075, next - 0.005], [1.72, 1.9], 0.12, 0.04, 0xb9302c);
        self.slab(Mat::PAINT, [corner, end], [0., 2.4], 0.13, 0.5, 0xdcdeda);
        self.slab(Mat::RUBBER, [(corner + end) / 2. - 0.006, (corner + end) / 2. + 0.006], [0.08, 2.34], 0.63, 0.002, 0x7e8280);
    }

    /// Daerim (#8033, #8034, #8035): a glazed door beside the screen doors,
    /// then the grey wall of a room with a steel door and a window. A red
    /// extinguisher stands in the corner.
    fn room(&self, wide: f64) {
        const HIGH: f64 = 2.5;
        const TOP: f64 = 2.1;
        const WALL: f64 = 1.75;
        self.band([START, 1.45], [TOP, HIGH]);
        self.slab(Mat::BASE, [START, 0.55], [0., TOP], 0., 0.1, 0x6e5f55);
        self.slab(Mat::PAINT, [0.35, 0.51], [1.4, 1.68], 0.1, 0.06, 0xe2d9bd);
        self.pane([0.55, 1.45], TOP);
        self.slab(Mat::BASE, [1.45, WALL], [0., HIGH], 0., 0.16, 0x66717f);
        let end = wide - 0.16;
        self.slab(Mat::BASE, [WALL, end], [0., HIGH], 0., 0.12, 0xb7b8b6);
        for y in [0.5, 1., 1.5, 2., 2.4] {
            self.slab(Mat::BASE, [WALL, end], [y, y + 0.012], 0.12, 0.003, 0x8f918f);
        }
        if end > 2.9 {
            self.slab(Mat::RUBBER, [1.92, 2.82], [0.03, 2.1], 0.12, 0.012, 0x7d807f);
            self.slab(Mat::BASE, [1.95, 2.79], [0.05, 2.07], 0.132, 0.012, 0xd8d9d5);
            self.slab(Mat::RUBBER, [2.68, 2.73], [1.02, 1.16], 0.144, 0.03, 0x2c2e30);
            self.slab(Mat::PAINT, [2.22, 2.5], [1.6, 1.79], 0.144, 0.003, 0xf3f3ef);
        }
        if end > 4.5 {
            self.slab(Mat::BASE, [3.05, 4.35], [1.02, 2.02], 0.12, 0.04, 0xeeeeea);
            for part in [[3.12, 3.68], [3.72, 4.28]] {
                self.slab(Mat::BASE, part, [1.09, 1.95], 0.16, 0.006, 0xa9b3b2);
            }
        }
        if end > 3.6 {
            let d = self.at - self.way * 0.36;
            let p = self.b.coord(d, self.x(end - 0.45), self.floor);
            let yaw = self.b.frame(d).yaw + if self.way > 0. { js::PI } else { 0. };
            add_detail(self.b, p, "Platform extinguisher", |b, lod| {
                kit::model(b, p, yaw, 0, lod, Kind::Extinguisher);
            });
        }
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

    /// The real stations have these ends, trains of both directions see them
    /// at the same end, and they are behind the train and clear of it.
    #[test]
    fn the_corners_stand_clear_of_the_trains() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        for (code, want) in [("237", 2), ("233", 1), ("212", 1)] {
            let mut seen: Vec<Vec<[f64; 2]>> = vec![];
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route("K2").stops.len() - 1 };
                let (plan, tracks) = departure(&db, "K2", start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let model = clear::drawn().unwrap();
                let (c, st) = (&model.c, &model.st);
                let list: Vec<_> = model.things.iter().filter(|p| p.0 == "metro end").collect();
                assert_eq!(list.len(), want, "{dir:+} {code}");
                for p in &list {
                    assert!(js::abs(p.1 - st.d) > c.half_train + 0.5, "{dir:+} {code}: beside the train at {:.1}", p.1 - st.d);
                }
                let ground = |d: f64, x: f64| {
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    [p.x, p.z]
                };
                seen.push(list.iter().map(|p| ground(p.1, p.2)).collect());
                let floor = c.line.train.floor - 0.026;
                for &[left, right] in &model.floors {
                    for way in [1., -1.] {
                        let b = Batch::new(c, &kit, "platform end");
                        let d = st.d + way * st.half;
                        let gap = gap_at(c, d);
                        close(&b, code, d, way, [left, right], js::sign((left + right) / 2. - gap / 2.), floor);
                        let model = b.finish();
                        crate::scene::props::shine::dull("platform end", &model.draws, &kit, Some([c.frame(d).dx, c.frame(d).dz]));
                        let spare = |q: &crate::geom::Vector3| {
                            let axis = c.frame(d);
                            let along = d + (q.x - axis.x) * axis.dx + (q.z - axis.z) * axis.dz;
                            let axis = c.frame(along);
                            let x = axis.flat(-(q.x - axis.x) * axis.dz + (q.z - axis.z) * axis.dx) * c.layout_sign(along);
                            js::min(js::abs(x), js::abs(x - gap)) - c.line.train.width / 2.
                        };
                        for q in &points(&model) {
                            assert!(spare(q) > 0.2, "{dir:+} {code}: {:.3} m to the train", spare(q));
                        }
                        // A box or a mesh on the track would be seen.
                        let seen = |m: &crate::model::Model| points(m).iter().any(|q| spare(q) < 0.0_f64);
                        assert!(put(c, &kit, [d, 0.0_f64, 1.0_f64]).iter().all(seen), "{dir:+} {code}: blind");
                    }
                }
            }
            // The two tracks are surveyed apart, by up to 3.4 m along the line.
            for p in &seen[0] {
                let off = seen[1].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, js::min);
                assert!(off < 3.5, "{code}: {off:.1} m from the one of the other direction");
            }
        }
    }

    /// Only the platform towards Moran has the wall, at the end towards Sanseong, on the
    /// same ground for trains of both directions and past their ends.
    #[test]
    fn namwirye_is_closed_at_one_end() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let mut seen = vec![];
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("K8").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K8", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let st = c.stations.iter().find(|st| &*st.stop.code == "821").unwrap();
            PLACED.with_borrow_mut(Vec::clear);
            drop(clear::drawn());
            drop(Station::new(&c, &kit, st, &net));
            let model = clear::drawn().unwrap();
            // The trains back may be shown the model of the first course, noted in its distances.
            let (c, st, dir) = (model.c.clone(), &model.st, model.c.dir);
            let next = c.stations.iter().find(|st| &*st.stop.code == "822").unwrap();
            let list: Vec<_> = model.things.iter().filter(|p| p.0 == "metro end").collect();
            assert_eq!(list.len(), 1, "{dir:+}");
            let (d, x) = (list[0].1, list[0].2);
            assert!((d - st.d) * (next.d - st.d) > 0., "{dir:+}: not the end towards Sanseong");
            assert!(js::abs(d - st.d) > c.half_train, "{dir:+}: beside the train");
            assert_eq!(js::abs(x) < js::abs(x - gap_at(&c, d)), dir > 0., "{dir:+}: the other platform");
            let p = c.place(d, x * c.layout_sign(d), 0.);
            seen.push([p.x, p.z]);

            // What it is drawn from stays behind the edge, below the roof and inside the end.
            let gap = gap_at(&c, d);
            let span = model.floors.iter().copied().find(|[left, right]| x > *left && x < *right).unwrap();
            let fence = js::sign((span[0] + span[1]) / 2. - gap / 2.);
            let edge = if fence < 0. { span[1] } else { span[0] };
            let at = d + dir * 0.1;
            let b = Batch::new(&c, &kit, "Namwirye end");
            namwirye(&b, &model.st, at, span, fence, 1.);
            let frame = c.frame(d);
            let (mut count, mut high) = (0, 0_f64);
            let model = b.finish();
            // Every corner, of the meshes as well, is as far from the trains as at the other ends.
            let spare = |q: &crate::geom::Vector3| {
                let across = frame.flat((q.z - frame.z) * frame.dx - (q.x - frame.x) * frame.dz) * c.layout_sign(d);
                js::min(js::abs(across), js::abs(across - gap)) - c.line.train.width / 2.0_f64
            };
            let least = |m: &crate::model::Model| points(m).iter().map(spare).fold(f64::INFINITY, js::min);
            assert!(least(&model) > 0.2_f64, "{dir:+}: {:.3} m to the train", least(&model));
            assert!(put(&c, &kit, [d, 0.0_f64, 1.0_f64]).iter().all(|m| least(m) < 0.0_f64), "{dir:+}: a thing on the track is not seen");
            for i in model.draws.iter().flat_map(|draw| draw.instances.iter()) {
                let e = i.matrix().elements;
                let along = (e[12] - frame.x) * frame.dx + (e[14] - frame.z) * frame.dz;
                let across = frame.flat((e[14] - frame.z) * frame.dx - (e[12] - frame.x) * frame.dz) * c.layout_sign(d);
                assert!((along * dir) < 0.05 && along * dir > -0.8, "{dir:+}: {along:.2} m along");
                assert!((across - edge) * fence > 0.2 && js::abs(across - edge) < span[1] - span[0], "{dir:+}: {across:.2} m across");
                (count, high) = (count + 1, js::max(high, e[13] - frame.y - 1.));
            }
            assert!(count > 25 && high < 2.6, "{dir:+}: {count} parts, {high:.2} m");
        }
        let off = (seen[0][0] - seen[1][0]).hypot(seen[0][1] - seen[1][1]);
        assert!(off < 3.5, "{off:.1} m from the one of the other direction");
    }
}
