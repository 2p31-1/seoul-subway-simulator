//! What stands on the surface platforms of the airport railway besides the
//! seats. The things were seen in photographs. Which column they are at is an
//! estimate, and so are the sizes, read against the seats and columns.
use super::*;

const RIM: u32 = 0x3a86c4;
const IRON: u32 = 0x2b2d2f;
/// From the middle of the station, clear of the stairs.
const CLEAR: f64 = 15.;

/// `ends` of the platforms, and the left and right edge and the outer side of
/// each.
pub(crate) fn furnish(b: &Batch, st: &Platform, [a, z]: [f64; 2], platforms: &[[f64; 3]], f: f64) {
    if bare() {
        return;
    }
    let c = &b.course;
    let site = Site { b, st, a, z, f };
    for &[left, right, fence] in platforms {
        let m = (left + right) / 2.;
        match &*st.stop.code {
            // Gyeyang: a drink machine and a blue cupboard at the outer wall of
            // the platform for Seoul (#28438, #35964).
            "A06" if fence * st.side * c.dir < 0. => {
                let deep = crate::scene::stations::arex_gyeyang::WING;
                site.machine(if fence < 0. { left - deep } else { right + deep }, fence)
            }
            // Geomam: an extinguisher on the plinth of a column (#42421) and
            // wire baskets with a blue rim (#42436, #3059).
            "A07" => {
                let columns = site.columns(8.6);
                site.bottle(site.nearest(&columns, 30.), m, 0.2);
                site.basket(site.nearest(&columns, -24.), m, 0.2, Some(RIM));
            }
            // Cheongna: a black wire basket beside a column of either row
            // (#27413, #46912).
            "A071" => {
                let d = site.nearest(&site.columns(8.1), 28.);
                site.basket(d, m - c.dir * 2.42, 0.18, None);
            }
            // Yeongjong: black wire baskets by the columns (#6705, #6710, #6794).
            "A072" => {
                let columns = site.columns(8.1);
                for t in [-26., 26.] {
                    site.basket(site.nearest(&columns, t), m, 0.19, None);
                }
            }
            _ => {}
        }
    }
}
struct Site<'a> {
    b: &'a Batch,
    st: &'a Platform,
    a: f64,
    z: f64,
    f: f64,
}
impl Site<'_> {
    /// The columns of the sheds stand in the middle of bays of about `pitch`.
    fn columns(&self, pitch: f64) -> Vec<f64> {
        let n = js::round((self.z - self.a) / pitch);
        let step = (self.z - self.a) / n;
        js::range(0., n).map(|i| self.a + (i + 0.5) * step).filter(|d| js::abs(d - self.st.d) > CLEAR).collect()
    }
    /// The one nearest to `t` metres from the middle, the same from a train of
    /// either direction.
    fn nearest(&self, list: &[f64], t: f64) -> f64 {
        let at = self.st.d + self.b.course.dir * t;
        list.iter().copied().min_by(|p, q| js::abs(p - at).total_cmp(&js::abs(q - at))).unwrap_or(at)
    }
    /// At the side of a column, `r` from its axis.
    fn bottle(&self, d: f64, x: f64, r: f64) {
        let (b, o) = (self.b, self.b.course.dir);
        let p = b.coord(d, x + o * (r + 0.13), self.f);
        let yaw = b.frame(d).yaw + o * js::PI / 2. * b.layout_sign(d);
        placed("arex bottle", d, x + o * (r + 0.13));
        add_detail(b, p, "Platform extinguisher", |b, lod| {
            kit::model(b, p, yaw, 0, lod, Kind::Extinguisher);
        });
    }
    /// A square cage with a clear bag in it.
    fn basket(&self, d: f64, x: f64, r: f64, rim: Option<u32>) {
        const HALF_WIDE: f64 = 0.21;
        const HIGH: f64 = 0.82;
        let (b, f) = (self.b, self.f);
        let x = x + b.course.dir * (r + 0.08 + HALF_WIDE);
        placed("arex basket", d, x);
        add_detail(b, b.coord(d, x, f), "Platform basket", |b, _| {
            for y in [0.06, HIGH * 0.62, HIGH] {
                let (tint, tall) = if y == HIGH { (rim.unwrap_or(IRON), 0.05) } else { (IRON, 0.02) };
                for s in [-1., 1.] {
                    b.box_(Mat::PAINT, d + s * HALF_WIDE, x, f + y, 2. * HALF_WIDE + 0.03, tall, 0.03, tint);
                    b.box_(Mat::PAINT, d, x + s * HALF_WIDE, f + y, 0.03, tall, 2. * HALF_WIDE - 0.03, tint);
                }
            }
            for i in [-1., -0.33, 0.33, 1.] {
                let w = if js::abs(i) == 1. { 0.026 } else { 0.012 };
                for s in [-1., 1.] {
                    b.box_(Mat::PAINT, d + s * HALF_WIDE, x + i * HALF_WIDE, f + HIGH / 2., w, HIGH, w, IRON);
                    if js::abs(i) < 1. {
                        b.box_(Mat::PAINT, d + i * HALF_WIDE, x + s * HALF_WIDE, f + HIGH / 2., w, HIGH, w, IRON);
                    }
                }
            }
            b.box_(Mat::PAINT, d, x, f + 0.05, 2. * HALF_WIDE, 0.02, 2. * HALF_WIDE, IRON);
            b.pole(Mat::GLASS, d, x, f + 0.42, 0.17, 0.7, 0xe8eceb);
        });
    }
    /// The seats of Gyeyang fill every second bay of the wall. The machine takes
    /// one between them, beside the post in its middle. The cupboard is on the
    /// right of somebody before it.
    fn machine(&self, wall: f64, s: f64) {
        let dir = self.b.course.dir;
        let n = js::round((self.z - self.a) / 9.4);
        let step = (self.z - self.a) / n;
        let bays: Vec<f64> =
            js::range(0., n - 1.).filter(|i| i % 2. == 1.).map(|i| self.a + (i + 1.) * step).filter(|d| js::abs(d - self.st.d) > CLEAR).collect();
        let (d, x) = (self.nearest(&bays, 26.) + dir * 2., wall - s * 0.72);
        placed("arex vending", d, x);
        vendors_along(self.b, d, x, self.f, -s, &[0xeef0ee, 0x012a5597], false, dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// The real stations have them, at one place for trains of both directions,
    /// and they stand clear of the seats, the boards and the doors.
    #[test]
    fn the_airport_platforms_have_their_baskets_and_machine() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        for (code, names) in [
            ("A06", &["arex vending"][..]),
            ("A07", &["arex bottle", "arex basket"][..]),
            ("A071", &["arex basket"][..]),
            ("A072", &["arex basket"][..]),
        ] {
            let mut seen: Vec<Vec<(&str, [f64; 2])>> = vec![];
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route("Ke").stops.len() - 1 };
                let (plan, tracks) = departure(&db, "Ke", start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let model = clear::drawn().unwrap();
                let (c, st, f) = (&model.c, &model.st, model.c.line.train.floor - 0.026);
                let gap = gap_at(c, st.d);
                let mut list = vec![];
                for &(name, d, x) in model.things.iter().filter(|p| p.0.starts_with("arex")) {
                    let edge = js::min(js::abs(x), js::abs(x - gap)) - js::abs(st.edge);
                    assert!(edge > 1.5, "{code} {dir:+}: {name} is {edge:.2} m from the edge");
                    // Half its size, across and along.
                    let [w, l] = if name == "arex vending" { [0.39, 1.19] } else { [0.21, 0.21] };
                    let inside = |b: &&crate::scene::geometry::BoxCall| {
                        let own = name == "arex vending" && js::abs(b.x - x) < 0.5 && js::abs(b.d - d) < l + 0.02;
                        let over = |p: f64, q: f64, size: f64| js::abs(p - q) < size - 0.01;
                        !own && b.y + b.h / 2. > f + 0.1
                            && b.y - b.h / 2. < f + 1.8
                            && over(b.d, d, js::abs(b.l) / 2. + l)
                            && over(b.x, x, js::abs(b.w) / 2. + w)
                    };
                    if let Some(b) = model.boxes.iter().find(inside) {
                        panic!("{code} {dir:+}: {name} at {:.1} is in {:.2}×{:.2}×{:.2} at {:.1}", d - st.d, b.w, b.h, b.l, b.d - st.d);
                    }
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    list.push((name, [p.x, p.z]));
                }
                for name in names {
                    assert!(list.iter().any(|p| p.0 == *name), "{code} {dir:+}: no {name}");
                }
                seen.push(list);
            }
            assert_eq!(seen[0].len(), seen[1].len(), "{code}");
            for (name, p) in &seen[0] {
                let off = seen[1].iter().filter(|q| q.0 == *name).map(|q| (p[0] - q.1[0]).hypot(p[1] - q.1[1]));
                let off = off.fold(f64::INFINITY, js::min);
                assert!(off < 3.5, "{code}: {name} is {off:.1} m from the one of the other direction");
            }
        }
    }
}
