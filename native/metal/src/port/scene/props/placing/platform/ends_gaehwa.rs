//! The end of the platform at Gaehwa towards Gimpo Airport. The screen doors
//! leave off behind the first car of a train of six. A fence of bars closes the
//! island there, and tube rails go on along both edges as far as the slab.
//! Seen in #32440 (2022), #7938 and #47646 to #47648. Metres are estimates
//! against the tiled base of the column and the screens.
use super::*;
use crate::scene::open_station::Apron;
use crate::scene::spare_cars::spare_cars;
use crate::scene::turnout::platform_end;

/// From the middle of the platform to the end of the screens, and to the fence
/// at the back of the last column of the shelter.
const SCREENS: f64 = 59.2;
const FENCE: f64 = 59.5;
/// Half the width of the base of that column.
const BASE: f64 = 0.7;
/// The mirrors stand this far before the fence and from the edge, off the pads.
const BEFORE: f64 = 0.9;
const ASIDE: f64 = 1.36;
const HIGH: f64 = 1.5;
/// The rails from the edge, clear of the post of the stop indicator.
const RAIL: f64 = 0.44;
const TUBE: u32 = 0xb4b9bb;
const ORANGE: u32 = 0xd8602a;

/// Where the screens end on the side of the spare cars, None at other stations.
pub(crate) fn screens(c: &Course, st: &Platform) -> Option<f64> {
    let there = !bare() && !WEB_LOOK && c.line.code == "K9" && st.stop.code == "901" && !spare_cars(c, st).is_empty();
    there.then(|| st.d + c.dir * SCREENS)
}

/// Called with the other things of the platform.
pub(crate) fn draw(b: &Batch, st: &Platform, aprons: &[Apron], f: f64) {
    let c = &b.course;
    if screens(c, st).is_none() {
        return;
    }
    let edges = [js::min_of(aprons.iter().map(|p| p.left)), js::max_of(aprons.iter().map(|p| p.right))];
    let [flat, steel] = sky(b);
    let end = End { b, st, at: st.d + c.dir * FENCE, way: c.dir, middle: (edges[0] + edges[1]) / 2., f, flat, steel };
    // The right hand of a person who looks at the fence.
    let right = c.dir * b.layout_sign(end.at);
    for (edge, q) in [(edges[0], -1.), (edges[1], 1.)] {
        end.fence(edge, q, q == right);
        end.mirror(edge, q);
        end.rails(edge, q);
    }
}

struct End<'a> {
    b: &'a Batch,
    st: &'a Platform,
    at: f64,
    way: f64,
    middle: f64,
    f: f64,
    flat: Mat,
    steel: Mat,
}
impl End<'_> {
    /// A frame of bent tube with bars in it, `u` and `v` across the platform.
    fn panel(&self, u: f64, v: f64) {
        let (b, d, f) = (self.b, self.at, self.f);
        let (u, v) = (js::min(u, v), js::max(u, v));
        let p = |x: f64, y: f64| b.coord(d, x, f + y);
        for (x, s) in [(u + 0.03, 1.), (v - 0.03, -1.)] {
            b.pole(self.steel, d, x, f + (HIGH - 0.1) / 2., 0.027, HIGH - 0.1, TUBE);
            b.rod(self.steel, p(x, HIGH - 0.1), p(x + s * 0.1, HIGH), 0.027, TUBE, 0.);
        }
        b.rod(self.steel, p(u + 0.13, HIGH), p(v - 0.13, HIGH), 0.027, TUBE, 0.);
        for y in [0.12, HIGH - 0.17] {
            b.rod(self.steel, p(u + 0.03, y), p(v - 0.03, y), 0.018, TUBE, 0.);
        }
        let n = js::ceil((v - u) / 0.15);
        for i in js::upto(1., n, 1.) {
            b.pole(self.steel, d, u + (v - u) * i / n, f + HIGH / 2. - 0.025, 0.01, HIGH - 0.29, TUBE);
        }
    }
    /// From the screens to the column. On the left are a steel case and a leaf
    /// with a white notice, on the right only bars.
    fn fence(&self, edge: f64, q: f64, right: bool) {
        let (b, d, f) = (self.b, self.at, self.f);
        let x = |u: f64| edge - q * u;
        let last = js::abs(edge - self.middle) - BASE - 0.02;
        for u in [0.2, 0.36] {
            b.pole(self.steel, d, x(u), f + 0.64, 0.02, 1.28, TUBE);
        }
        placed("gaehwa fence", d, x(last / 2.));
        if right {
            let m = 0.46 + (last - 0.46) * 0.45;
            self.panel(x(0.46), x(m));
            self.panel(x(m + 0.05), x(last));
            return;
        }
        let door = 0.46 + (last - 1.46) / 2.;
        self.panel(x(0.46), x(door));
        self.panel(x(door + 0.03), x(door + 0.97));
        self.panel(x(door + 1.), x(last));
        b.box_(self.flat, d - self.way * 0.12, x(door - 0.19), f + 0.72, 0.28, 1.14, 0.17, 0x8d9190);
        b.box_(Mat::PAINT, d - self.way * 0.04, x(door + 0.5), f + 1.16, 0.34, 0.24, 0.012, 0xeeeee8);
    }
    /// An orange post with a mirror in a red and white rim, turned to the edge.
    /// It shows the driver nothing here: the glass is one dull tone.
    fn mirror(&self, edge: f64, q: f64) {
        const TURN: f64 = 0.6;
        let (b, f) = (self.b, self.f);
        let (d, x) = (self.at - self.way * BEFORE, edge - q * ASIDE);
        placed("gaehwa mirror", d, x);
        b.box_(Mat::PAINT, d, x, f + 0.008, 0.2, 0.016, 0.2, ORANGE);
        b.pole(Mat::PAINT, d, x, f + 0.08, 0.065, 0.14, ORANGE);
        b.pole(Mat::PAINT, d, x, f + 0.95, 0.04, 1.9, ORANGE);
        let yaw = self.way * q * TURN;
        let (cos, sin) = (js::cos(TURN), js::sin(TURN));
        // `s` along the board, `out` before it.
        let part = |key: Mat, s: f64, y: f64, out: f64, [w, h, l]: [f64; 3], color: u32| {
            let (along, across) = (-self.way * cos * out + self.way * q * sin * s, q * sin * out + cos * s);
            b.box_r(key, d + along, x + across, f + y, w, h, l, color, yaw, 0., 0.);
        };
        part(Mat::PAINT, 0., 1.76, 0.07, [0.6, 0.8, 0.03], 0xe9e9e4);
        part(Mat::PAINT, 0., 1.76, 0.088, [0.5, 0.7, 0.008], 0x66757c);
        for i in 0..4 {
            let s = (f64::from(i) - 1.5) * 0.15;
            for y in [1.76 - 0.375, 1.76 + 0.375] {
                part(Mat::PAINT, s, y, 0.087, [0.075, 0.05, 0.006], 0xc42f2c);
            }
        }
        for i in 0..5 {
            let y = 1.76 + (f64::from(i) - 2.) * 0.15;
            for s in [-0.275, 0.275] {
                part(Mat::PAINT, s, y, 0.087, [0.05, 0.075, 0.006], 0xc42f2c);
            }
        }
    }
    /// Along the edge where no train stops, open where its doors would be.
    fn rails(&self, edge: f64, q: f64) {
        let (b, f, c) = (self.b, self.f, &self.b.course);
        let (x, train) = (edge - q * RAIL, &c.line.train);
        let half = train.door_width / 2. + 0.25;
        let ahead = |d: f64| (d - self.st.d) * self.way;
        let mut doors: Vec<f64> = spare_cars(c, self.st).iter().flat_map(|d| train.doors.iter().map(move |z| ahead(d - z))).collect();
        js::sort_by(&mut doors, |a, b| a - b);
        let last = ahead(platform_end(c, self.st, self.way)) - 0.3;
        let mut from = FENCE + 0.3;
        for door in doors.into_iter().chain([last + half]) {
            let to = js::min(last, door - half);
            if to - from > 0.8 {
                self.rail([from, to], x, f);
            }
            from = js::max(from, door + half);
        }
        placed("gaehwa rails", b.course.shift(self.st.d, self.way * last), x);
    }
    /// Two tubes over a pane.
    fn rail(&self, [from, to]: [f64; 2], x: f64, f: f64) {
        let b = self.b;
        let at = |t: f64| self.st.d + self.way * t;
        let p = |t: f64, y: f64| b.coord(at(t), x, f + y);
        for (t, s) in [(from, 1.), (to, -1.)] {
            b.pole(self.steel, at(t), x, f + 0.51, 0.027, 1.02, TUBE);
            b.rod(self.steel, p(t, 1.02), p(t + s * 0.09, 1.11), 0.027, TUBE, 0.);
        }
        b.rod(self.steel, p(from + 0.09, 1.11), p(to - 0.09, 1.11), 0.027, TUBE, 0.);
        for y in [0.94, 0.14] {
            b.rod(self.steel, p(from, y), p(to, y), 0.018, TUBE, 0.);
        }
        let n = js::ceil((to - from) / 1.5);
        for i in js::upto(1., n, 1.) {
            b.pole(self.steel, at(from + (to - from) * i / n), x, f + 0.47, 0.022, 0.94, TUBE);
        }
        b.box_(Mat::GLASS, at((from + to) / 2.), x, f + 0.54, 0.012, 0.76, to - from - 0.06, 0xc9d8da);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::props::shine::dull;
    use crate::scene::station::Station;
    use crate::scene::stop_guide::indicator_distance;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// Trains of both directions see the fence and the mirrors on the same
    /// ground, no doorway of a train is behind it, no screens go on past it,
    /// and the mirrors leave the tracks free.
    #[test]
    fn the_screens_of_gaehwa_end_at_the_fence() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let mut wrong: Vec<String> = vec![];
        let mut seen: Vec<Vec<[f64; 2]>> = vec![];
        for dir in [1_f64, -1_f64] {
            let start = if dir > 0_f64 { 0 } else { db.route("K9").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K9", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let st = c.stations.iter().find(|st| &*st.stop.code == "901" && !st.absent).unwrap();
            PLACED.with_borrow_mut(Vec::clear);
            drop(clear::drawn());
            drop(Station::new(&c, &kit, st, &net));
            let model = clear::drawn().unwrap();
            let (c, st, floor) = (&model.c, &model.st, model.c.line.train.floor - 0.026_f64);
            let ahead = |d: f64| (d - st.d) * c.dir;
            let train = &c.line.train;
            let doors = (0..train.count as usize).flat_map(|i| train.doors.iter().map(move |z| c.car(st.d, i as f64) - z));
            let last = doors.map(|d| ahead(d) + train.door_width / 2_f64).fold(f64::NEG_INFINITY, js::max);
            if last > SCREENS - 0.1_f64 {
                wrong.push(format!("{dir:+}: a doorway ends at {last:.2}"));
            }
            let gap = gap_at(c, st.d);
            let track = |x: f64| js::min(js::abs(x), js::abs(x - gap));
            let guide = indicator_distance(c, st);
            for part in &model.boxes {
                let tall = part.y - js::abs(part.h) / 2_f64 < floor + 1.9_f64 && part.y + js::abs(part.h) / 2_f64 > floor + 2_f64;
                let beside = js::abs(track(part.x) - js::abs(st.edge)) < 0.5_f64;
                let past = ahead(part.d) + js::abs(part.l) / 2_f64 > FENCE + 0.1_f64 && js::abs(part.d - guide) > 1_f64;
                if tall && beside && past {
                    wrong.push(format!("{dir:+}: {:.2}×{:.2}×{:.2} at {:.2}", part.w, part.h, part.l, ahead(part.d)));
                }
            }
            let of = |name: &str| model.things.iter().filter(|p| p.0 == name).copied().collect::<Vec<_>>();
            let mirrors = of("gaehwa mirror");
            if [of("gaehwa fence").len(), mirrors.len(), of("gaehwa rails").len()] != [2, 2, 2] {
                wrong.push(format!("{dir:+}: {} mirrors", mirrors.len()));
            }
            if let Some(near) = mirrors.iter().find(|p| track(p.2) - 0.35_f64 < 2.35_f64) {
                wrong.push(format!("{dir:+}: a mirror is {:.2} m from a track", track(near.2)));
            }
            seen.push(mirrors.iter().map(|p| c.place(p.1, p.2 * c.layout_sign(p.1), 0_f64)).map(|p| [p.x, p.z]).collect());

            let b = Batch::new(c, &kit, "platform end");
            let aprons = [Apron { left: js::min(0_f64, gap) + st.edge, right: js::max(0_f64, gap) - st.edge, fence: 0_f64 }];
            draw(&b, st, &aprons, floor);
            let (draws, axis) = (b.finish().draws, c.frame(st.d));
            assert!(!draws.is_empty());
            dull("platform end", &draws, &kit, Some([axis.dx, axis.dz]));
        }
        for p in &seen[0] {
            let off = seen[1].iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::INFINITY, js::min);
            if off > 3.5_f64 {
                wrong.push(format!("a mirror is {off:.1} m from the one of the other direction"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
