//! The ends of two surface stations of the airport railway, which are closed
//! by a wall instead of a railing. What is there was seen in photographs. All
//! sizes are estimates against the screen doors.
use super::*;

/// The walls begin this far behind the edge, as the screen doors do.
const BEHIND: f64 = 0.1;
/// Boxes on the floor keep this far from the edge, 2.4 m from the track.
const FREE: f64 = 0.75;
/// The underside and the top of the band over the screen doors.
const LOW: f64 = 2.3;
const HIGH: f64 = 2.95;
const BLACK: u32 = 0x1f2224;

/// Whether the ends of the platforms are walls.
pub(crate) fn walled(stop: &str) -> bool {
    !bare() && !WEB_LOOK && matches!(stop, "A072" | "A08")
}
/// The wall at the end `way` from the platform. `fence` is the side of the
/// outer wall, 0 on an island, and `roof` the height of the roof at x. False
/// where there is only a railing.
#[allow(clippy::too_many_arguments)]
pub(crate) fn close(b: &Batch, stop: &str, d: f64, way: f64, span: [f64; 2], fence: f64, floor: f64, roof: &dyn Fn(f64) -> f64) -> bool {
    if !walled(stop) {
        return false;
    }
    if stop == "A08" {
        exit(b, d, way, span, fence, floor, roof);
    } else {
        glazed(b, d, way, span, floor);
    }
    true
}

/// Yeongjong (#44546): the band over the screen doors runs across the end with
/// panes down to the floor. A dark cabinet stands in each corner, the left one
/// with a sheet of paper. One end was seen, the others are taken to be alike.
fn glazed(b: &Batch, d: f64, way: f64, [left, right]: [f64; 2], floor: f64) {
    const WIDE: f64 = 0.9;
    const DEEP: f64 = 0.6;
    let at = d - way * 0.12;
    let middle = (left + right) / 2.;
    let w = right - left - 2. * BEHIND;
    placed("glass end", at, middle);
    b.box_(Mat::BASE, at, middle, floor + (LOW + HIGH) / 2., w, HIGH - LOW, 0.2, 0x4a4f53);
    b.box_(Mat::BASE, at, middle, floor + 0.05, w, 0.1, 0.12, BLACK);
    b.box_(Mat::GLASS, at, middle, floor + (0.1 + LOW) / 2., w, LOW - 0.1, 0.014, 0xc4d6d8);
    let n = js::max(2., js::round(w / 0.8));
    for i in js::range(0., n + 1.) {
        let x = left + BEHIND + 0.03 + (w - 0.06) * i / n;
        b.box_(Mat::BASE, at, x, floor + (0.1 + LOW) / 2., 0.06, LOW - 0.1, 0.09, BLACK);
    }
    if w < 2. * (FREE + WIDE) + 1.6 {
        return;
    }
    for s in [-1., 1.] {
        // On the right for somebody who faces the end.
        let edge = if s * way > 0. { right } else { left };
        let x = edge - s * way * (FREE + WIDE / 2.);
        let front = at - way * (0.1 + DEEP);
        b.box_(Mat::BASE, front + way * DEEP / 2., x, floor + LOW / 2., WIDE, LOW, DEEP, 0x4d5256);
        b.box_(Mat::RUBBER, front - way * 0.003, x, floor + 1.15, 0.012, 2.1, 0.006, BLACK);
        if s < 0. {
            b.box_(Mat::PAINT, front - way * 0.005, x + way * 0.2, floor + 1.7, 0.21, 0.29, 0.006, 0xeceeea);
        }
    }
}

/// Unseo: beside the screen doors a glazed door with the green picture of the
/// exit under a dark panel, and then the wall of a room as far as the outer
/// wall, with a steel door that carries three warnings. Seen at both ends of
/// the platform for the airport (#7988 and #7976, with the frames before them).
/// The other platform is taken to be alike.
fn exit(b: &Batch, d: f64, way: f64, [left, right]: [f64; 2], fence: f64, floor: f64, roof: &dyn Fn(f64) -> f64) {
    const GREEN: u32 = 0x3fa648;
    // Out from the edge: the glazed door, then the wall.
    const DOOR: [f64; 2] = [0.4, 1.4];
    const WALL: f64 = 1.6;
    let edge = if fence < 0. { right } else { left };
    let x = |u: f64| edge + fence * u;
    let wide = right - left;
    let at = d - way * 0.1;
    // A part of the end from u to v, y to z, standing out by `out`.
    let slab = |mat: Mat, [u, v]: [f64; 2], [y, z]: [f64; 2], out: f64, deep: f64, color: u32| {
        b.box_(mat, at - way * (out + deep / 2.), x((u + v) / 2.), floor + (y + z) / 2., v - u, z - y, deep, color);
    };
    placed("exit end", at, x(1.));
    let [p, q] = DOOR;
    slab(Mat::BASE, [BEHIND, WALL], [2.2, HIGH], 0., 0.12, 0x55595b);
    slab(Mat::BASE, [BEHIND, p], [0., 2.2], 0., 0.1, 0x6a6f71);
    slab(Mat::BASE, [q, WALL], [0., 2.2], 0., 0.1, 0x6a6f71);
    for part in [[p, p + 0.07], [q - 0.07, q]] {
        slab(Mat::BASE, part, [0., 2.2], 0.1, 0.04, BLACK);
    }
    for part in [[0., 0.1], [2.12, 2.2]] {
        slab(Mat::BASE, [p, q], part, 0.1, 0.04, BLACK);
    }
    slab(Mat::GLASS, [p + 0.07, q - 0.07], [0.1, 2.12], 0.06, 0.012, 0xc9dadd);
    // The picture on the glass, drawn as blocks: a pale doorway on green.
    slab(Mat::PAINT, [p + 0.1, q - 0.1], [0.32, 1.38], 0.073, 0.004, GREEN);
    slab(Mat::PAINT, [p + 0.26, q - 0.2], [0.4, 1.06], 0.077, 0.003, 0xf2f5ee);
    slab(Mat::PAINT, [p + 0.4, q - 0.34], [0.48, 0.92], 0.08, 0.003, GREEN);
    slab(Mat::STEEL, [q - 0.12, q - 0.09], [0.95, 1.2], 0.14, 0.03, 0xaeb3b5);
    slab(Mat::PAINT, [p + 0.12, p + 0.42], [2.24, 2.36], 0.12, 0.01, 0xe2c21c);
    // The room, in steps under the roof that falls to the outer wall.
    let end = wide - 0.2;
    let n = js::max(1., js::ceil((end - WALL) / 0.5));
    for i in js::range(0., n) {
        let [u, v] = [i, i + 1.].map(|j| WALL + (end - WALL) * j / n);
        let top = js::min(4.4, js::min(roof(x(u)), roof(x(v))) - 0.25 - floor);
        if top > 0.4 {
            slab(Mat::BASE, [u, v], [0., top], 0., 0.12, 0xb4b4ae);
            slab(Mat::BASE, [u, v], [0., 0.12], 0.12, 0.01, 0x2d3032);
        }
    }
    if end < WALL + 2. {
        return;
    }
    let [p, q] = [WALL + 0.3, WALL + 1.3];
    slab(Mat::RUBBER, [p, q], [0.02, 2.1], 0.13, 0.008, 0x5b5f60);
    slab(Mat::BASE, [p + 0.03, q - 0.03], [0.03, 2.07], 0.138, 0.012, 0x9b9f9e);
    slab(Mat::STEEL, [p + 0.09, p + 0.15], [1., 1.06], 0.15, 0.05, 0xc2c6c7);
    for i in 0..3 {
        let u = p + 0.24 + 0.18 * f64::from(i);
        slab(Mat::PAINT, [u, u + 0.16], [1.36, 1.58], 0.15, 0.004, 0xf0efe8);
        slab(Mat::PAINT, [u + 0.03, u + 0.13], [1.45, 1.55], 0.154, 0.003, if i == 1 { 0xc3392f } else { 0xe0b81f });
    }
    slab(Mat::PAINT, [p + 0.35, p + 0.65], [2.14, 2.24], 0.12, 0.01, 0x3b4043);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::pieces::{points, put};
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// The real stations have a wall at every end, and no part of it comes
    /// near a train or stands up through the roof.
    #[test]
    fn walls_close_the_ends_and_clear_the_trains() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        for (code, name) in [("A072", "glass end"), ("A08", "exit end")] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route("Ke").stops.len() - 1 };
                let (plan, tracks) = departure(&db, "Ke", start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let model = clear::drawn().unwrap();
                let (c, st) = (&model.c, &model.st);
                let walls = model.things.iter().filter(|p| p.0 == name).count();
                assert!(!model.floors.is_empty() && walls == 2 * model.floors.len(), "{dir:+} {code}: {walls} walls");
                let floor = c.line.train.floor - 0.026;
                for &[left, right] in &model.floors {
                    for way in [1., -1.] {
                        let b = Batch::new(c, &kit, "platform end");
                        let d = st.d + way * st.half;
                        let gap = gap_at(c, d);
                        let fence = js::sign((left + right) / 2. - gap / 2.);
                        assert!(close(&b, code, d, way, [left, right], fence, floor, &|_| floor + 3.));
                        let axis = c.frame(d);
                        let model = b.finish();
                        crate::scene::props::shine::dull("platform end", &model.draws, &kit, Some([c.frame(d).dx, c.frame(d).dz]));
                        let spare = |q: &crate::geom::Vector3| {
                            let x = axis.flat(-(q.x - axis.x) * axis.dz + (q.z - axis.z) * axis.dx) * c.layout_sign(d);
                            js::min(js::abs(x), js::abs(x - gap)) - c.line.train.width / 2.
                        };
                        for q in &points(&model) {
                            assert!(spare(q) > 0.05, "{dir:+} {code}: {:.3} m to the train", spare(q));
                            assert!(q.y < axis.y + floor + 3.01, "{dir:+} {code}: {:.2} m high", q.y - axis.y - floor);
                        }
                        // A box or a mesh on the track would be seen.
                        let seen = |m: &crate::model::Model| points(m).iter().any(|q| spare(q) < 0.0_f64);
                        assert!(put(c, &kit, [d, 0.0_f64, 1.0_f64]).iter().all(seen), "{dir:+} {code}");
                    }
                }
            }
        }
    }
}
