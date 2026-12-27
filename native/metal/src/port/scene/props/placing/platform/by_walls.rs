//! Things that stand by a wall, a railing or the machines instead of at a
//! column. What each stands against was seen in photographs. How far along the
//! platform it is, and the sizes, are estimates.
use super::*;

/// From the outer edge of the platform to the middle of an extinguisher, and to
/// the face its plate hangs on where one was seen.
struct Bottle {
    out: f64,
    plate: Option<f64>,
}
/// At the railing of Eungbong (#19673) and the wall between the piers of Obin
/// (#4529).
fn bottle(line: &str, stop: &str) -> Option<Bottle> {
    match (line, stop) {
        ("Kc", "K115") => Some(Bottle { out: 0.4, plate: Some(0.1) }),
        ("Kc", "K134") => Some(Bottle { out: 0.4, plate: None }),
        _ => None,
    }
}
/// From the brown column of Soraepogu to the case after it, an estimate from #39005.
const PAST: f64 = 2.2;
/// From a pier of Obin to the extinguisher after it. The seat of the bay stands at the same
/// wall and ends 0.6 m before the pier (`seats::room`).
const PIER: f64 = 0.5;
/// `d` is the middle of a bay of the length `bay`, `wall` the outer edge of the platform, `s`
/// the side it is on and `along` the way the bays are counted.
pub(crate) fn against(b: &Batch, stop: &str, [d, bay]: [f64; 2], wall: f64, s: f64, floor: f64, along: f64) {
    if bare() {
        return;
    }
    let line = &b.course.line.code;
    if let Some(Bottle { out, plate }) = bottle(line, stop) {
        let x = wall - s * out;
        let d = if stop == "K134" { d - along * (bay / 2. - PIER) } else { d };
        placed("wall bottle", d, x);
        extinguisher(b, d, x, floor, -s);
        if let Some(face) = plate {
            let q = wall - s * face;
            add_detail(b, b.coord(d, x, floor), "Extinguisher plate", |b, _| {
                b.box_(Mat::PAINT, d, q, floor + 1.05, 0.01, 0.28, 0.2, 0xc0272d);
            });
        }
    }
    if (&**line, stop) == ("Kd", "K261") {
        // A brown column of the roof stands at the middle of the bay, the next one 7.2 m on.
        let (d, x) = (d + along * PAST, wall - s * 0.75);
        placed("wall hydrant", d, x);
        dark_case(b, d, x, floor, along);
    }
}
/// An extinguisher on the floor that looks to the side `s`.
fn extinguisher(b: &Batch, d: f64, x: f64, floor: f64, s: f64) {
    let p = b.coord(d, x, floor);
    let yaw = b.frame(d).yaw + s * js::PI / 2. * b.layout_sign(d);
    add_detail(b, p, "Platform extinguisher", |b, lod| {
        kit::model(b, p, yaw, 0, lod, Kind::Extinguisher);
    });
}
/// Soraepogu (#39005): a dark case with pale sides, a red bell and a lit lamp, clear of
/// the brown column and of the windows. It looks along the platform, which way
/// is an estimate.
pub(super) fn dark_case(b: &Batch, d: f64, x: f64, floor: f64, along: f64) {
    let p = b.coord(d, x, floor);
    let yaw = b.frame(d).yaw + if along > 0. { js::PI } else { 0. };
    add_detail(b, p, "Platform hydrant", |b, _| {
        let f = Frame::new(b, p, yaw);
        f.block(0., 0.03, 0., 0.62, 0.06, 0.32, 0x26292b);
        f.block(0., 0.84, 0., 0.66, 1.56, 0.36, 0xb4b6b3);
        f.block(0., 0.84, 0.183, 0.62, 1.52, 0.012, 0x3c4144);
        f.block(0., 0.92, 0.19, 0.6, 0.01, 0.004, 0x23272a);
        for x in [-0.09, 0.09] {
            f.block(x, 1.44, 0.198, 0.07, 0.07, 0.024, 0xc9322c);
        }
        if !WEB_LOOK {
            f.panel(Mat::LIGHT, 0.09, 1.44, 0.2105, 0.055, 0.045, lamps::ALARM);
        }
    });
}
/// Sinchon (#38281): an extinguisher and a round basket of steel mesh at the free
/// end of the drink machine. The arguments are those of `ends::pay_unit`.
#[allow(clippy::too_many_arguments)]
pub(super) fn beside(b: &Batch, stop: &str, d: f64, x: f64, s: f64, floor: f64, count: usize, along: f64) {
    if bare() || (&*b.course.line.code, stop) != ("KcS", "P314") {
        return;
    }
    // The drink machine is the last of the row, the way the bays are counted.
    let end = d + along * (count as f64 * 0.62 - 0.05);
    let (u, v) = (end + along * 0.17, x + s * 0.27);
    placed("side bottle", u, v);
    extinguisher(b, u, v, floor, s);
    let (u, v) = (end + along * 0.35, x - s * 0.14);
    placed("side basket", u, v);
    add_detail(b, b.coord(u, v, floor), "Platform basket", |b, _| mesh_basket(b, u, v, floor));
}
fn mesh_basket(b: &Batch, d: f64, x: f64, floor: f64) {
    const R: f64 = 0.24;
    const HIGH: f64 = 0.78;
    const PARTS: i32 = 12;
    b.pole(Mat::STEEL, d, x, floor + 0.03, R - 0.01, 0.04, 0x8b9092);
    b.pole(Mat::GLASS, d, x, floor + HIGH / 2., R - 0.01, HIGH - 0.08, 0x9aa0a2);
    let at = |i: i32, y: f64| {
        let t = f64::from(i) / f64::from(PARTS) * 2. * js::PI;
        b.coord(d + R * js::cos(t), x + R * js::sin(t), floor + y)
    };
    for i in 0..PARTS {
        b.rod(Mat::CHROME, at(i, HIGH), at(i + 1, HIGH), 0.024, 0xd2d5d6, 0.);
        b.rod(Mat::STEEL, at(i, 0.05), at(i + 1, 0.05), 0.014, 0xa7abad, 0.);
        b.rod(Mat::STEEL, at(i, 0.05), at(i, HIGH), 0.006, 0x8b9092, 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::super::clear::{Drawn, drawn};
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// They are clear of the piers, seats, boards and machines of the real
    /// stations. `both_things.rs` holds the places against the stairs, the edge
    /// and the other direction.
    #[test]
    fn nothing_stands_in_the_things_by_the_walls() {
        /// Line, station, thing, and half of its length along and across.
        const THINGS: [(&str, &str, &str, [f64; 2]); 6] = [
            ("Kc", "K115", "wall bottle", [0.12, 0.12]),
            ("Kc", "K115", "basket", [0.27, 0.27]),
            ("Kc", "K134", "wall bottle", [0.12, 0.12]),
            ("Kd", "K261", "wall hydrant", [0.18, 0.33]),
            ("KcS", "P314", "side bottle", [0.12, 0.12]),
            ("KcS", "P314", "side basket", [0.25, 0.25]),
        ];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let mut wrong: Vec<String> = vec![];
        for (line, code, name, [long, wide]) in THINGS {
            for dir in [1_f64, -1_f64] {
                let start: usize = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|s| s.stop.code == code && !s.absent).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(drawn());
                drop(Station::new(&c, &kit, st, &net));
                let Drawn { c, st, boxes, things, .. } = drawn().unwrap();
                let floor = c.line.train.floor - 0.026;
                let mut found: usize = 0;
                for &(_, d, x) in things.iter().filter(|t| t.0 == name) {
                    found += 1;
                    let meets = |b: &&crate::scene::geometry::BoxCall| {
                        let upright = b.rx == 0. && b.ry == 0. && b.rz == 0.;
                        let over = |at: f64, size: f64, mid: f64, half: f64| js::abs(at - mid) < js::abs(size) / 2. + half;
                        upright && over(b.d, b.l, d, long) && over(b.x, b.w, x, wide) && over(b.y, b.h, floor + 0.3, 0.2)
                    };
                    if let Some(b) = boxes.iter().find(meets) {
                        let at = d - st.d;
                        wrong.push(format!("{line} {dir:+} {code} {name} at {at:.1}: {:.2}×{:.2}×{:.2} at {:.1}", b.w, b.h, b.l, b.d - st.d));
                    }
                }
                if found == 0 {
                    wrong.push(format!("{line} {dir:+} {code}: no {name}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
