//! The screen doors of trains shorter than the platform, on the model of another line.
//!
//! Hanyang University at Ansan: the outer faces of the islands belong to the Suin-Bundang
//! Line and the inner ones to Line 4, whose trains of ten cars give the model its length.
//! #42217: the row with the orange band ends in a pier with a case, and a railing of bars
//! goes on along the edge, while the blue row across the island runs on past the camera.
//! #5765: door 8-4 of the orange row tells the passengers to move forward, since the trains
//! have six cars. So the row was made for eight. That it ends right behind that door is an
//! estimate from the hut that both pictures show, and the other end and the other island
//! are taken to be alike.
use super::ends::{PANES, Rail, Shut, close};
use super::*;
use crate::course::{Course, Platform};
use crate::scene::wayside::cross_section;

const CARS: f64 = 8.;

/// A row of screens for eight cars. Its doors are those of the line of the model.
pub(crate) struct Row {
    /// From the middle of the platform to that of the row, along the distances.
    off: f64,
}
/// The row at the face `edge`, if it is that of the `train` that stops at `at`. The row
/// is in the middle of the platform, or a car further on where the train stops beyond it.
pub(crate) fn row(c: &Course, st: &Platform, (train, at): (&Course, &Platform), edge: f64) -> Option<Row> {
    if bare() || (&*c.line.code, &*st.stop.code, &*train.line.code) != ("K4", "449", "Kd") {
        return None;
    }
    let p = train.place(at.d, at.side * at.edge * train.layout_sign(at.d), 0.);
    let (d, x) = cross_section(c, p.x, p.z, st.d);
    if js::abs(x - edge) > 0.5 {
        return None;
    }
    let car = c.length_of_car;
    let beyond = js::abs(d - st.d) + train.half_train - CARS / 2. * car;
    Some(Row { off: if beyond > 1. { js::sign(d - st.d) * car } else { 0. } })
}
impl Row {
    /// From the middle of the platform to the end of the last pane on the side `way`.
    fn reach(&self, c: &Course, way: f64) -> f64 {
        way * self.off + CARS / 2. * c.length_of_car + PANES
    }
    /// Where the panes begin and end.
    pub(crate) fn span(&self, c: &Course, st: &Platform) -> [f64; 2] {
        [-1., 1.].map(|way| c.shift(st.d, way * self.reach(c, way)))
    }
    /// The pier at both ends and the railing from there to the `ends` of the platform.
    pub(crate) fn close(&self, b: &Batch, st: &Platform, face: [f64; 2], ends: [f64; 2], floor: f64) {
        for (way, end) in [(-1., ends[0]), (1., ends[1])] {
            let panes = self.reach(&b.course, way) - b.course.half_train;
            close(b, st, &Shut { rail: Rail::Bars, panes, door: 0. }, face, way, end, floor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::shared_ground::courses;
    use super::super::clear::drawn;
    use super::*;
    use crate::geom::Color;
    use crate::material::{Surfaces, WEB_LOOK};
    use crate::model::Shape;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, seoul_network};

    /// On the shared map the trains of both lines see the same ends of the two outer rows,
    /// with room for a railing behind them, and the trains of six cars stop inside.
    #[test]
    fn rows_of_the_guests_end_before_the_platform() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        let mut first: Vec<[f64; 2]> = vec![];
        for (line, dir) in [("K4", 1.0_f64), ("K4", -1.0_f64), ("Kd", 1.0_f64), ("Kd", -1.0_f64)] {
            let c = courses(&db, line, dir).pop().unwrap();
            let st = c.stations.iter().find(|s| s.stop.name == "한대앞").unwrap();
            // The list goes on from one station to the next until it is cleared.
            PLACED.with_borrow_mut(Vec::clear);
            drop(drawn());
            drop(Station::new(&c, &kit, st, &net));
            let model = drawn().expect("no platforms");
            let (home, there) = (&model.c, &model.st);
            let list: Vec<[f64; 2]> = model.things.iter().filter(|t| t.0 == "closing").map(|t| [t.1, t.2]).collect();
            println!("{line} {dir:+}: {list:.2?} on {} {:+}, stop at {:.2}, half {:.2}", home.line.code, home.dir, there.d, there.half);
            if list.len() != 4_usize {
                wrong.push(format!("{line} {dir:+}: {} ends, not 4", list.len()));
                continue;
            }
            for [d, _] in &list {
                if (d - there.d).abs() > there.half - 2.0_f64 {
                    wrong.push(format!("{line} {dir:+}: no railing behind {:.1}", d - there.d));
                }
            }
            if line == "Kd" {
                let p = c.place(st.d, st.side * st.edge * c.layout_sign(st.d), 0.0_f64);
                let edge: f64 = cross_section(home, p.x, p.z, there.d).1;
                let row: Vec<f64> = list.iter().filter(|q| (q[1] - edge).abs() < 0.5_f64).map(|q| q[0]).collect();
                for way in [-1.0_f64, 1.0_f64] {
                    let q = c.frame(c.shift(st.d, way * c.half_train));
                    let d: f64 = cross_section(home, q.x, q.z, there.d).0;
                    if !(row.iter().any(|e| *e < d) && row.iter().any(|e| *e > d)) {
                        wrong.push(format!("{line} {dir:+}: the train at {:.1} is not inside {row:.1?}", d - there.d));
                    }
                }
            }
            // The same places on the ground for every train.
            let mut spots: Vec<[f64; 2]> = vec![];
            for [d, x] in &list {
                let p = home.place(*d, x * home.layout_sign(*d), 0.0_f64);
                spots.push([p.x, p.z]);
            }
            if first.is_empty() {
                first = spots;
            } else if !spots.iter().all(|p| first.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.5_f64)) {
                wrong.push(format!("{line} {dir:+}: {spots:.1?}, not {first:.1?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The line over the doors has the colour of the photographs at the face where the
    /// train stops, on the finished station and on every map.
    #[test]
    fn the_line_over_the_doors_is_painted_as_seen() {
        if WEB_LOOK {
            return;
        }
        const BLUE: u32 = 0x4faacf;
        const ORANGE: u32 = 0xeda22c;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        // The station, and the colours for the trains away from Seoul and back.
        for (line, name, paints) in [
            ("K4", "한대앞", [BLUE, BLUE]),
            ("Kd", "한대앞", [ORANGE, ORANGE]),
            ("K4", "정왕", [BLUE, BLUE]),
            ("Kd", "정왕", [BLUE, BLUE]),
            ("K4", "오이도", [BLUE, ORANGE]),
            ("Kd", "오이도", [BLUE, ORANGE]),
        ] {
            for (dir, paint) in [1.0_f64, -1.0_f64].into_iter().zip(paints) {
                for c in courses(&db, line, dir) {
                    let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
                    drop(drawn());
                    let station = Station::new(&c, &kit, st, &net);
                    let model = drawn().expect("no platforms");
                    let (home, there) = (&model.c, &model.st);
                    let across = |x: f64, z: f64| cross_section(home, x, z, there.d);
                    let p = c.place(st.d, st.side * st.edge * c.layout_sign(st.d), 0.0_f64);
                    let edge: f64 = across(p.x, p.z).1;
                    let mut met = [0_usize; 2];
                    for draw in station.model.draws.iter().filter(|d| d.instances.is_empty()) {
                        let Shape::Standard(shape) = &draw.shape else { continue };
                        for (k, hex) in [BLUE, ORANGE].into_iter().enumerate() {
                            let rgb: [f32; 3] = Color::of(hex).to_array().map(|v| v as f32);
                            for v in shape.vertices.iter().filter(|v| v.color == rgb) {
                                let (d, x) = across(f64::from(v.position[0]), f64::from(v.position[2]));
                                met[k] += usize::from((d - there.d).abs() < 40.0_f64 && (x - edge).abs() < 0.5_f64);
                            }
                        }
                    }
                    let text = format!("{line} {dir:+} {name} shared {}: {} blue and {} orange corners", c.line.shared, met[0], met[1]);
                    println!("{text}");
                    let own = usize::from(paint == ORANGE);
                    if met[own] == 0 || met[1 - own] > 0 {
                        wrong.push(text);
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
