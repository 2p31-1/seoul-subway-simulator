//! Four machines that differ from the drink machines of `vendors`: a slim one for coffee
//! with a tall picture and one column of keys, one for espresso, a wide one for snacks and
//! one with a tall touch screen.
//! Seen in the photographs named below. Sizes are estimates against the drink machines
//! beside them, and all have the width of those: on site the slim one is narrower and the
//! one for snacks wider. No lettering, the tones of the goods are arbitrary.
use super::super::{add_detail, verge::ranged};
use super::lamps::{ALARM, GOODS};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::props::Lod;

/// `false` gives the machines for coffee, espresso and snacks the front of a drink machine.
pub(crate) const OWN_FRONTS: bool = true;
/// Bits above the colour of a machine.
/// Ichon (#38305), Dobong (#36862), Banghak (#36867), Anyang (#37780), Pyeongtaek (#37440),
/// Munsan (#36942), Geumchon (#40401), Yadang (#40801), Cheongnyangni (#40112),
/// Cheonmasan (#38872) and Oido (#39024).
pub(crate) const SLIM: u32 = 1 << 26;
/// Yeongdeungpo (#38185), Sindorim (#39576), Hankuk University of Foreign Studies (#37010)
/// and Sinimun (#36702).
pub(crate) const ESPRESSO: u32 = 1 << 27;
/// Guro (#40309), Sinimun (#36702), Jemulpo (#35765), Anyang (#37780), Pyeongtaek (#37440),
/// Geumchon (#40401), Seoul Station (#40323) and Byeollae (#36193).
pub(crate) const SNACK: u32 = 1 << 28;
/// Yeongdeungpo (#38194), Gwanak (#37790) and Handaeap (#43020).
pub(crate) const TOUCH: u32 = 1 << 29;
pub(crate) const KINDS: u32 = SLIM | ESPRESSO | SNACK | TOUCH;
/// Frame of the yellow slim machines.
pub(crate) const YELLOW: u32 = 0xdcab26;
/// The light machines for snacks have a teal panel (#40309, #40401, #40323), the others a
/// yellow one (#35765, #37440, #36193, #37780).
const PALE: u32 = 0xe4e6e4;

/// The front of a machine whose body `vendors` has drawn. `d` is its middle and `x` its
/// front. The small parts come in two steps. From 80 m on, the large faces are left with the
/// light of the small ones. Each step gives as much light as the one before, mixed as light,
/// or a machine would grow dark at night as the train passes.
pub(crate) fn front(b: &Batch, [d, x]: [f64; 2], f: f64, s: f64, kind: u32, color: u32) {
    // `u` is metres to the right for somebody before it.
    let part = |b: &Batch, mat: Mat, out: f64, [u, y]: [f64; 2], [wide, high]: [f64; 2], color: u32| {
        b.box_(mat, d + s * u, x + s * out, f + y, 0.02, high, wide, color);
    };
    let face = |mat: Mat, at: [f64; 2], size: [f64; 2], color: u32| part(b, mat, 0.005, at, size, color);
    let over = |mat: Mat, at: [f64; 2], size: [f64; 2], color: u32| part(b, mat, 0.012, at, size, color);
    let detail = |build: &dyn Fn(&Batch, Lod)| add_detail(b, b.coord(d, x, f + 0.93), "Platform machine", |b, lod| build(b, lod));
    let afar = |build: &dyn Fn(&Batch)| ranged(b, b.coord(d, x, f + 0.93), "Platform machine", [80., f64::INFINITY], |b| build(b));
    match kind {
        SLIM => {
            let [picture, tone, below] = match color {
                YELLOW => [0xf0bd2e, 0xfbe08a, 0xd2cc42],
                0xd0662a => [0xe58a2b, 0xf3bd62, 0xe59a2c],
                _ => [0xb9c7d2, 0xeef2f4, 0xa3a9ad],
            };
            face(GOODS, [-0.15, 1.24], [0.68, 1.0], picture);
            face(Mat::RUBBER, [0.36, 1.29], [0.17, 0.86], 0x16181a);
            face(Mat::RUBBER, [-0.15, 0.6], [0.36, 0.2], 0x22262a);
            let large = |b: &Batch| part(b, GOODS, 0.018, [-0.15, 1.5], [0.6, 0.34], tone);
            let keys = |b: &Batch| part(b, GOODS, 0.018, [0.36, 1.33], [0.1, 0.7], 0xd0d2d2);
            afar(&|b| {
                large(b);
                keys(b);
            });
            detail(&|b, lod| {
                large(b);
                part(b, Mat::PAINT, 0.004, [-0.15, 0.27], [0.68, 0.38], below);
                part(b, GOODS, 0.018, [0.36, 0.9], [0.09, 0.035], ALARM);
                part(b, Mat::PAINT, 0.018, [0.36, 0.76], [0.13, 0.1], 0xc8641f);
                if lod != Lod::Near {
                    return keys(b);
                }
                for i in 0..10 {
                    part(b, GOODS, 0.018, [0.36, 1.0 + 0.073 * f64::from(i)], [0.11, 0.045], 0xf2f4f4);
                }
                // A white cup of coffee at the foot of the picture.
                part(b, GOODS, 0.022, [0.02, 0.92], [0.18, 0.1], 0xf4f1ea);
                part(b, GOODS, 0.026, [0.02, 0.955], [0.14, 0.03], 0x5a3420);
            });
        }
        ESPRESSO => {
            face(Mat::PAINT, [-0.17, 1.35], [0.7, 0.8], 0xd9631f);
            face(Mat::RUBBER, [0.35, 1.35], [0.32, 0.8], 0x33383d);
            over(GOODS, [-0.18, 1.4], [0.42, 0.6], 0xa9cbd0);
            face(Mat::RUBBER, [-0.1, 0.62], [0.38, 0.3], 0x24282b);
            // The keys, and the screen with its two glasses.
            let melted = |b: &Batch| {
                [1.21, 1.51].into_iter().for_each(|y| part(b, GOODS, 0.018, [0.35, y], [0.26, 0.17], 0xbfbeb7));
                part(b, GOODS, 0.018, [-0.18, 1.4], [0.42, 0.6], 0x9bbec3);
            };
            afar(&melted);
            detail(&|b, lod| {
                part(b, Mat::RUBBER, 0.005, [0., 0.87], [1.02, 0.13], 0x3c4146);
                part(b, Mat::PAINT, 0.005, [-0.1, 0.24], [0.5, 0.38], 0x4a5058);
                part(b, GOODS, 0.018, [0.06, 0.87], [0.09, 0.035], ALARM);
                part(b, Mat::PAINT, 0.018, [0.36, 0.86], [0.18, 0.07], 0xc8641f);
                if lod != Lod::Near {
                    return melted(b);
                }
                for (row, y) in [1.17, 1.26, 1.46, 1.55].into_iter().enumerate() {
                    for i in 0..3 {
                        let tone = if (row + i) % 2 == 0 { 0xf1f1ec } else { 0xe4ded2 };
                        part(b, GOODS, 0.018, [0.26 + 0.09 * i as f64, y], [0.07, 0.065], tone);
                    }
                }
                for u in [-0.27, -0.12] {
                    part(b, GOODS, 0.026, [u, 1.38], [0.07, 0.52], 0x6f979e);
                }
            });
        }
        TOUCH => {
            // A lit upright screen in a dark frame, the parts to pay beside it and a wide
            // hatch below. The screen is orange by day in #38194 and #43020. At night it is
            // an estimate.
            face(Mat::RUBBER, [-0.12, 1.21], [0.8, 1.16], 0x16191c);
            over(GOODS, [-0.12, 1.25], [0.64, 1.0], 0xdd8f4c);
            face(Mat::RUBBER, [0.42, 1.36], [0.2, 0.62], 0x3a3f44);
            face(Mat::STEEL, [-0.06, 0.34], [0.8, 0.22], 0x8b9093);
            afar(&|b| part(b, GOODS, 0.018, [-0.12, 1.25], [0.64, 1.0], 0xe6b791));
            detail(&|b, lod| {
                part(b, GOODS, 0.018, [-0.12, 1.71], [0.64, 0.08], 0xdce8ec);
                part(b, Mat::PAINT, 0.018, [0.42, 1.27], [0.13, 0.12], 0xc8641f);
                part(b, Mat::RUBBER, 0.018, [-0.06, 0.32], [0.7, 0.12], 0x2b3034);
                if lod != Lod::Near {
                    return (0..5).for_each(|i| part(b, GOODS, 0.018, [-0.12, 0.85 + 0.19 * f64::from(i)], [0.56, 0.1], 0xeecca8));
                }
                part(b, GOODS, 0.018, [0.42, 1.55], [0.11, 0.07], 0xb9c9cc);
                for i in 0..20_u32 {
                    let at = [-0.345 + 0.15 * f64::from(i % 4), 0.85 + 0.19 * f64::from(i / 4)];
                    part(b, GOODS, 0.018, at, [0.11, 0.13], [0xf3cfa4, 0xe9e2d6, 0xe7a765][(i as usize * 2 + i as usize / 4) % 3]);
                }
            });
        }
        _ => {
            face(Mat::PAINT, [-0.15, 1.72], [0.78, 0.13], 0xd4501f);
            face(Mat::RUBBER, [-0.15, 1.01], [0.78, 1.27], 0x14181b);
            face(Mat::PAINT, [-0.35, 0.25], [0.38, 0.22], 0x9cc3d3);
            face(Mat::PAINT, [0.04, 0.25], [0.4, 0.22], 0xa5bf3f);
            face(GOODS, [0.4, 1.62], [0.25, 0.24], 0xdfe6e8);
            face(Mat::PAINT, [0.4, 1.23], [0.25, 0.42], if color == PALE { 0x3f9a9c } else { 0xd3c93c });
            face(Mat::RUBBER, [0.4, 0.62], [0.25, 0.2], 0x24282b);
            afar(&|b| part(b, GOODS, 0.018, [-0.13, 1.], [0.64, 1.09], 0x8d7f6e));
            detail(&|b, lod| {
                // The lamp on the inner side.
                part(b, GOODS, 0.018, [-0.505, 1.03], [0.025, 1.1], 0xf4f7f7);
                const TONES: [u32; 6] = [0xd9543a, 0xe2b73c, 0xd7d9d2, 0x5f8fbe, 0x7fae4c, 0xb98a5c];
                for row in 0..6_usize {
                    let y = 0.45 + 0.2 * row as f64;
                    if lod != Lod::Near {
                        part(b, GOODS, 0.016, [-0.13, y + 0.05], [0.64, 0.09], [0xb29c81, 0xae9b81][row % 2]);
                        continue;
                    }
                    part(b, Mat::STEEL, 0.014, [-0.13, y - 0.02], [0.68, 0.016], 0x9ca2a5);
                    for i in 0..6_usize {
                        let u = -0.4 + 0.108 * i as f64;
                        part(b, GOODS, 0.018, [u, y + 0.05], [0.08, if row < 2 { 0.09 } else { 0.115 }], TONES[(row * 2 + i * 5 + i / 2) % 6]);
                    }
                }
                part(b, Mat::RUBBER, 0.018, [0.4, 1.33], [0.12, 0.13], 0x2b3034);
                part(b, Mat::PAINT, 0.018, [0.36, 0.93], [0.13, 0.1], 0xc8641f);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::clear::{Drawn, bars, drawn, facing};
    use super::super::lamps::CUPS;
    use super::super::more::STORE;
    use super::super::{PLACED, ahead, island_vendors, vending, vendors};
    use super::*;
    use crate::course::Course;
    use crate::geom::Vector3;
    use crate::js;
    use crate::material::{Surfaces, WEB_LOOK};
    use crate::model::{Draw, Model, Shape};
    use crate::scene::geometry::BoxCall;
    use crate::scene::station::Station;
    use crate::scene::turnout::platform_end;
    use crate::scene::way::gap_at;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::collections::BTreeSet;
    use std::sync::Arc;

    /// Line, station, how many machines and cupboards stand there, and which of them are
    /// slim, for espresso and for snacks.
    const ROWS: [(&str, &str, usize, [usize; 3]); 19] = [
        ("Kc", "K111", 2, [1, 0, 0]),
        ("K1", "114", 3, [1, 0, 0]),
        ("K1", "115", 5, [1, 0, 0]),
        ("K1", "P147", 3, [1, 0, 1]),
        ("K1", "P165", 3, [1, 0, 1]),
        ("Kc", "K335", 2, [1, 0, 0]),
        ("Kc", "K331", 4, [1, 0, 1]),
        ("Kc", "K328", 3, [1, 0, 0]),
        ("Kd", "K209", 2, [1, 0, 0]),
        ("Kf", "P129", 3, [1, 0, 0]),
        ("K4", "456", 2, [1, 0, 0]),
        ("K1", "139", 2, [0, 1, 0]),
        ("K1", "140", 2, [0, 1, 0]),
        ("K1", "122", 2, [0, 1, 0]),
        ("K1", "121", 3, [0, 1, 1]),
        ("K1", "141", 1, [0, 0, 1]),
        ("K1", "158", 3, [0, 0, 1]),
        ("Kc", "P313", 3, [0, 0, 1]),
        ("Kf", "P124", 3, [0, 0, 1]),
    ];
    const TOUCHED: [(&str, &str, usize, usize); 3] = [("K1", "139 far", 2, 1), ("K1", "P146", 4, 1), ("K4", "449", 2, 1)];
    fn data() -> Arc<Database> {
        Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap()
    }
    fn course(db: &Arc<Database>, line: &str, dir: f64) -> Arc<Course> {
        let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(db, line, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    }

    #[test]
    fn the_photographed_stations_have_them() {
        if WEB_LOOK {
            return;
        }
        for (line, stop, all, kinds) in ROWS {
            let row = vending(line, stop).unwrap();
            let count = [SLIM, ESPRESSO, SNACK].map(|kind| row.iter().filter(|p| *p & KINDS == kind).count());
            assert_eq!((row.len(), count), (all, kinds), "{line} {stop}");
        }
        // Which place has the touch screen.
        for (line, stop, all, place) in TOUCHED {
            let row = vending(line, stop).unwrap();
            let there: Vec<usize> = (0..row.len()).filter(|&i| row[i] & KINDS == TOUCH).collect();
            assert_eq!((row.len(), there), (all, vec![place]), "{line} {stop}");
        }
    }

    /// Across an island a machine of any kind has the front of a drink machine, and only a
    /// cupboard has a door.
    #[test]
    fn only_a_cupboard_has_a_door_across_an_island() {
        let c = course(&data(), "Kc", 1.);
        let kit = Surfaces::open();
        let d = c.stations.iter().find(|s| s.stop.code == "K112").unwrap().d;
        assert!(ahead("Kc", "K112").is_some());
        let row = |paint: u32| {
            let b = Batch::new(&c, &kit, "Machines");
            island_vendors(&b, "K112", d, 0., 1., 1., &[paint], false, 1.);
            let draws = b.finish().draws;
            assert!(!draws.is_empty(), "{paint:x}");
            draws.into_iter().map(|draw| (draw.material, draw.instances)).collect::<Vec<_>>()
        };
        let drinks = row(0xb4b8bb);
        for kind in KINDS_EACH.into_iter().chain([CUPS]) {
            assert!(row(kind | 0xb4b8bb) == drinks, "{kind:x}");
        }
        assert!(row(STORE | 0xb4b8bb) != drinks);
    }

    /// Triangles that are always there, up to 25 m and up to 80 m.
    #[test]
    fn the_small_parts_go_with_the_distance() {
        if WEB_LOOK {
            return;
        }
        let c = course(&data(), "K1", 1.);
        let kit = Surfaces::open();
        for kind in KINDS_EACH {
            let b = Batch::new(&c, &kit, "Machines");
            vendors(&b, c.stations[3].d, 0., 1., 1., &[kind | 0xb4b8bb], false);
            let model = b.finish();
            let count = |near: Option<f64>| {
                // `triangles_of` leaves out what is seen from further off alone.
                let own = model.draws.iter().filter(|draw| draw.range.as_ref().map(|r| r.near) == near);
                let count = |draw: &Draw| {
                    let Shape::Standard(shape) = &draw.shape else { return 0 };
                    let corners = if shape.indices.is_empty() { shape.vertices.len() } else { shape.indices.len() };
                    corners / 3 * draw.instances.len().max(1)
                };
                own.map(count).sum::<usize>()
            };
            let [always, near, mid] = [None, Some(0.), Some(25.)].map(count);
            assert!(always > 0 && always <= 100, "{kind:x}: {always} always");
            assert!(near > mid && near <= 620, "{kind:x}: {near} nearby");
            assert!(mid > 0 && mid <= 130, "{kind:x}: {mid} further off");
        }
    }
    /// The light of a front as seen from before it at `away` metres, by colour. A grid of
    /// 1 cm, of which each point has the part that stands out furthest.
    fn glow(model: &Model, face: [Vector3; 3], away: f64) -> [f64; 3] {
        let [at, along, out] = face;
        let mut parts: Vec<(f64, [f64; 4], Option<[f64; 3]>)> = vec![];
        for draw in model.draws.iter().filter(|r| r.range.is_none_or(|r| (r.near..r.far).contains(&away))) {
            for i in &draw.instances {
                let e = i.matrix().elements;
                let on = |k: usize, v: Vector3| e[k] * v.x + e[k + 1] * v.y + e[k + 2] * v.z;
                let from = Vector3 { x: e[12] - at.x, y: e[13] - at.y, z: e[14] - at.z };
                let u = from.x * along.x + from.z * along.z;
                let size = |v: Vector3| [0, 4, 8].map(|k| js::abs(on(k, v))).into_iter().sum::<f64>() / 2.;
                let (wide, high) = (size(along), size(Vector3 { x: 0., y: 1., z: 0. }));
                let front = from.x * out.x + from.z * out.z + size(out);
                parts.push((front, [u - wide, u + wide, from.y - high, from.y + high], (draw.material == GOODS).then(|| i.color.map(f64::from))));
            }
        }
        parts.sort_by(|p, q| q.0.total_cmp(&p.0));
        let mut sum = [0.; 3];
        for (i, j) in (0..120).flat_map(|i| (0..190).map(move |j| (i, j))) {
            let (u, y) = ((f64::from(i) + 0.5) * 0.01 - 0.6, (f64::from(j) + 0.5) * 0.01);
            let seen = parts.iter().find(|(_, [a, z, low, high], _)| u > *a && u < *z && y > *low && y < *high);
            if let Some((_, _, Some(color))) = seen {
                (0..3).for_each(|k| sum[k] += color[k] * 1e-4);
            }
        }
        sum
    }
    /// The machines keep their light from step to step.
    #[test]
    fn they_shine_as_much_from_afar() {
        if WEB_LOOK {
            return;
        }
        let c = course(&data(), "K1", 1.);
        let kit = Surfaces::open();
        // Close to the origin of the map, where the coordinates keep the millimetres.
        let st = c.stations.iter().min_by(|p, q| {
            let [p, q] = [c.frame(p.d), c.frame(q.d)];
            js::hypot(&[p.x, p.z]).total_cmp(&js::hypot(&[q.x, q.z]))
        });
        let d = st.unwrap().d;
        for kind in [SLIM | 0xb4b8bb, SLIM | YELLOW, SLIM | 0xd0662a, ESPRESSO, TOUCH, SNACK | PALE, SNACK] {
            let b = Batch::new(&c, &kit, "Machines");
            front(&b, [d, 0.], 0., 1., kind & KINDS, kind & 0xffffff);
            let at = b.coord(d, 0., 0.);
            let way = |p: Vector3| Vector3 { x: p.x - at.x, y: 0., z: p.z - at.z };
            let face = [at, way(b.coord(d + 1., 0., 0.)), way(b.coord(d, 1., 0.))];
            let model = b.finish();
            let [near, mid, far] = [10., 50., 120.].map(|away| glow(&model, face, away));
            assert!(near.iter().sum::<f64>() > 0.3, "{kind:x}: {near:?}");
            for (step, now) in [("mid", mid), ("far", far)] {
                let most = near.iter().zip(&now).map(|(p, q)| js::abs(p - q)).fold(0., js::max);
                let all = near.iter().sum::<f64>() / 3.;
                assert!(most < all * 0.08, "{kind:x} {step}: {near:?} {now:?}");
            }
        }
    }
    const KINDS_EACH: [u32; 4] = [SLIM, ESPRESSO, SNACK, TOUCH];

    /// In the real stations, from both directions: side by side without a machine in
    /// another, on the platform, behind the tactile strip and with room in front.
    /// `nothing_is_sold_before_the_stairs` and `the_things_of_the_platforms_have_room`
    /// hold the same rows against the stairs and the other direction.
    #[test]
    fn they_stand_side_by_side_and_leave_the_platform_free() {
        if WEB_LOOK {
            return;
        }
        const DEEP: f64 = 0.39;
        const HALF: f64 = 0.57;
        // The strip of yellow blocks ends within this of the edge.
        const STRIP: f64 = 0.95;
        let db = data();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let near = |a: f64, b: f64| js::abs(a - b) < 0.001;
        let (mut wrong, mut seen) = (BTreeSet::new(), BTreeSet::new());
        for line in ["K1", "K1S", "Kc", "KcS", "KcN", "Kd", "Kf", "K4"] {
            for dir in [1., -1.] {
                let c = course(&db, line, dir);
                for st in &c.stations {
                    let code = st.stop.code.as_str();
                    let Some(row) = vending(line, code).filter(|row| row.iter().any(|p| p & KINDS != 0)) else { continue };
                    PLACED.with_borrow_mut(Vec::clear);
                    drop(drawn());
                    drop(Station::new(&c, &kit, st, &net));
                    let Some(Drawn { c, st, boxes, things, .. }) = drawn() else { continue };
                    let floor = c.line.train.floor - 0.026;
                    let mut bad = |what: String| wrong.insert(format!("{line} {dir:+} {code} {}: {what}", st.stop.name));
                    for &(_, d, x) in things.iter().filter(|p| p.0 == "vending") {
                        let reach = row.len() as f64 * 0.62 + 0.7;
                        let machine = |b: &&BoxCall| {
                            let body = near(b.w, 2. * DEEP) && near(b.h, 1.84) && near(b.l, 2. * HALF);
                            body && js::abs(b.x - x) < 0.2 && js::abs(b.d - d) < reach
                        };
                        let mut stand: Vec<_> = boxes.iter().filter(machine).collect();
                        stand.sort_by(|p, q| p.d.total_cmp(&q.d));
                        if stand.len() != row.len() {
                            bad(format!("{} machines instead of {}", stand.len(), row.len()));
                        }
                        if let Some(p) = stand.windows(2).find(|p| p[1].d - p[0].d < 2. * HALF) {
                            bad(format!("two within {:.2} m", p[1].d - p[0].d));
                        }
                        // The side they face, by the shallow parts on the front.
                        let front = facing(&boxes, d, x);
                        let Some(s) = front else {
                            bad("no front".into());
                            continue;
                        };
                        for m in &stand {
                            let ends = [-1., 1.].map(|side| platform_end(&c, &st, side));
                            let [first, last] = [js::min(ends[0], ends[1]), js::max(ends[0], ends[1])];
                            if m.d - HALF < first + 1. || m.d + HALF > last - 1. {
                                bad(format!("one at {:.1} is at the end of the platform", m.d - st.d));
                            }
                            let gap = gap_at(&c, st.d);
                            let edge = js::min(js::abs(m.x), js::abs(m.x - gap)) - js::abs(st.edge) - DEEP;
                            if edge < STRIP {
                                bad(format!("one is {edge:.2} m from the edge"));
                            }
                            let (from, to) = (m.x + s * (DEEP + 0.15), m.x + s * (DEEP + 0.9));
                            let across = [js::min(from, to), js::max(from, to)];
                            if let Some(b) = boxes.iter().find(|b| bars(b, [m.d - 0.4, m.d + 0.4], across, floor)) {
                                bad(format!("one at {:.1} looks at {:.2}×{:.2}×{:.2}", m.d - st.d, b.w, b.h, b.l));
                            }
                        }
                        seen.insert(code.to_string());
                    }
                }
            }
        }
        for (_, stop, ..) in ROWS {
            assert!(seen.contains(stop), "no machines were seen at {stop}");
        }
        for stop in ["P146", "449"] {
            assert!(seen.contains(stop), "no machines were seen at {stop}");
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
