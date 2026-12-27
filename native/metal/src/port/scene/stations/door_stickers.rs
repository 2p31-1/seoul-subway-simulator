//! Blue stickers for wheelchair users, low on the fixed panes beside the screen
//! doors. Only platforms where a photograph tells the car and the door have
//! them. At Gwanak (#280) the leaf of the door reads 1-4 and the sign over it
//! points to Anyang: one sticker is beside that door, the other at the far end
//! of the same bay, beside the first door of the next car.
use super::sinnae::wheelchair_figure;
use crate::material::Mat;
use crate::scene::geometry::Batch;

/// Width and height, and the middle over the platform. Estimates against the
/// pane in the photograph, about 2 m high.
const SIZE: [f64; 2] = [0.36, 0.48];
const HIGH: f64 = 0.6;
/// From the opening of the door to the near side of the sticker, past the jamb.
const JAMB: f64 = 0.09;
const BLUE: u32 = 0x1f66ae;
const WHITE: u32 = 0xf4f6f6;

/// The way the trains of the platform go, by the direction of the course, and
/// car, door and side of each sticker: 1 ahead of the door, -1 behind it. Car
/// and door are counted from the head of the train.
type Panes = (f64, &'static [(usize, usize, f64)]);
fn panes(line: &str, stop: &str) -> Option<Panes> {
    #[cfg(test)]
    if crate::scene::props::BARE.get() {
        return None;
    }
    match (line, stop) {
        ("K1S" | "K1D", "P146") => Some((1., &[(1, 4, -1.), (2, 1, 1.)])),
        _ => None,
    }
}

#[cfg(test)]
thread_local! {
    /// Distance and edge of each.
    static STUCK: std::cell::RefCell<Vec<[f64; 2]>> = const { std::cell::RefCell::new(vec![]) };
}

/// `doors` in the order of their distances, `s` the side of the edge the
/// platform is on. `way` is 1 where the trains run with the distances and -1
/// where they come towards them.
#[allow(clippy::too_many_arguments)]
pub fn door_stickers(b: &Batch, stop: &str, doors: &[f64], edge: f64, s: f64, f: f64, width: f64, way: f64) {
    let c = &b.course;
    let Some((towards, list)) = panes(&c.line.code, stop) else { return };
    let each = c.line.train.doors.len();
    // The photographs have trains of ten cars.
    if way * c.dir != towards || doors.len() != 10 * each {
        return;
    }
    for &(car, door, side) in list {
        let k = (car - 1) * each + door - 1;
        let at = doors[if way > 0. { doors.len() - 1 - k } else { k }];
        let d = at + way * side * (width / 2. + JAMB + SIZE[0] / 2.);
        #[cfg(test)]
        STUCK.with_borrow_mut(|list| list.push([d, edge]));
        sticker(b, d, edge + s * 0.157, s, f + HIGH);
    }
}
/// `x` is just before the glass of `station_doors`.
fn sticker(b: &Batch, d: f64, x: f64, s: f64, y: f64) {
    // To the right for somebody on the platform.
    let right = s * b.layout_sign(d);
    let p = |u: f64, v: f64, lift: f64| b.coord(d + right * u, x + s * lift, y + v);
    let pane = |v: f64, [w, h]: [f64; 2], color: u32, lift: f64| {
        let at = |i: f64, j: f64| p(i * w / 2., v + j * h / 2., lift);
        b.quad(Mat::BASE, at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.), color, 1.);
    };
    pane(0., SIZE, BLUE, 0.);
    // The back, seen through the glass from the train.
    let at = |i: f64, j: f64| p(i * SIZE[0] / 2., j * SIZE[1] / 2., -0.001);
    b.quad(Mat::BASE, at(1., -1.), at(-1., -1.), at(-1., 1.), at(1., 1.), BLUE, 1.);
    // The line of small print has no letters.
    pane(-0.19, [0.27, 0.012], WHITE, 0.002);
    wheelchair_figure(b, &|u, v, lift| p(u * 0.52, 0.03 + v * 0.52, lift * 0.5), [WHITE, BLUE]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::js;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::props::placing::platform::clear::{Drawn, drawn};
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    fn course(db: &Arc<Database>, dir: f64) -> Arc<Course> {
        let start = if dir > 0. { 0 } else { db.route("K1S").stops.len() - 1 };
        let (plan, tracks) = departure(db, "K1S", start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    }

    /// Two at the near edge of a train to Anyang and two at the far one of a
    /// train the other way, close to one another between two cars.
    #[test]
    fn the_platform_has_them_from_both_directions() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        for dir in [1., -1.] {
            let c = course(&db, dir);
            let st = c.stations.iter().find(|st| &*st.stop.code == "P146").unwrap();
            STUCK.take();
            drop(drawn());
            drop(Station::new(&c, &kit, st, &net));
            // The model may be that of a train the other way.
            let Drawn { c, st, .. } = drawn().unwrap();
            let list = STUCK.take();
            assert_eq!(list.len(), 2, "{dir}: {list:?}");
            let near = js::abs(list[0][1] - st.side * st.edge) < 0.01;
            assert_eq!(near, c.dir > 0., "{list:?}");
            // Between the first and the second car from the head.
            let joint = st.d + c.dir * (c.half_train - c.length_of_car);
            for [d, _] in &list {
                assert!(js::abs(d - joint) < 2.5, "{dir}: {:.2} m from the joint", d - joint);
            }
            assert!(js::abs(list[0][0] - list[1][0]) > SIZE[0], "{list:?}");
        }
    }

    /// On the glass, on the side of the platform, and small.
    #[test]
    fn they_stay_off_the_track() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let c = course(&db, 1.);
        let st = c.stations.iter().find(|st| &*st.stop.code == "P146").unwrap();
        let b = Batch::new(&c, &kit, "stickers");
        let edge = st.side * st.edge;
        sticker(&b, st.d, edge + st.side * 0.157, st.side, HIGH);
        let model = b.finish();
        let axis = c.frame(st.d);
        let (mut count, mut low, mut high) = (0, [f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for draw in &model.draws {
            let Shape::Standard(g) = &draw.shape else { continue };
            // The panes make one mesh that has no instances and lies where it is.
            let places: Vec<_> = draw.instances.iter().map(|i| Some(i.matrix())).collect();
            for place in if places.is_empty() { vec![None] } else { places } {
                count += g.triangles();
                for v in &g.vertices {
                    let mut q = v.p();
                    if let Some(place) = place {
                        q.apply_matrix4(place);
                    }
                    let along = (q.x - axis.x) * axis.dx + (q.z - axis.z) * axis.dz;
                    let across = axis.flat(-(q.x - axis.x) * axis.dz + (q.z - axis.z) * axis.dx) * st.side * c.layout_sign(st.d);
                    for (i, u) in [along, q.y - axis.y - HIGH, across - st.edge].into_iter().enumerate() {
                        low[i] = low[i].min(u);
                        high[i] = high[i].max(u);
                    }
                }
            }
        }
        println!("{count} triangles, {low:.3?} to {high:.3?}");
        assert!(count > 0 && count <= 120, "{count}");
        for i in 0..2 {
            assert!(js::abs(high[i] - low[i] - SIZE[i]) < 0.01, "{low:?} {high:?}");
        }
        // The case of the leaves begins at 0.2 m.
        assert!(low[2] > 0.15 && high[2] < 0.17, "{low:?} {high:?}");
    }
}
