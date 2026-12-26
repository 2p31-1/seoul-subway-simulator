//! Loudspeakers at the top of the platform columns. Only stations where a
//! photograph shows them have any. Which column it is and which way they look
//! are estimates; where the photograph has a telephone or a stop button on the
//! same column, they go to the column of that.
use super::*;
use crate::scene::props::speaker_kr::{BEIGE, BLACK, GREY, Speaker, mesh};

/// The middle of a speaker over the platform: above the plates of the
/// telephones (2.70) and the cladding of the columns (2.90), below the beams.
const HIGH: f64 = 3.04;
/// The tall one hangs lower, as the girder over the posts of Jemulpo is 3.08 m
/// above the platform.
const LOWER: f64 = 2.8;
/// From the column to the case beside it, and from the axis of the column to
/// the back of that case along the platform, which clears the arms of the roof.
const ASIDE: f64 = 0.05;
const AHEAD: f64 = 0.15;

pub(super) struct Row {
    what: Speaker,
    /// For somebody in front of the speakers: -1 left of the column, 1 right of
    /// it, 0 on its face.
    sides: &'static [f64],
    /// 1 if they look towards the end of the first course as the telephones do.
    way: f64,
    /// As in `Fit`.
    at: &'static [f64],
}
pub(super) fn row(line: &str, stop: &str) -> Option<Row> {
    use Speaker::*;
    const PAIR: &[f64] = &[-1., 1.];
    let some = |what: Speaker, sides: &'static [f64], way: f64, at: &'static [f64]| Some(Row { what, sides, way, at });
    match home(line, stop) {
        _ if bare() => None,
        // Gwanak (#280), with the stop button. Seonghwan (#4170).
        ("K1", "P146") => some(Case(BLACK), PAIR, -1., &[33.]),
        ("K1", "P166") => some(Case(BEIGE), PAIR, 1., &[33.]),
        // Incheon Nonhyeon (#3576): two columns in a row.
        ("Kd", "K262") => some(Case(GREY), PAIR, -1., &[-33., -39.]),
        // Dangjeong (#31892), Hanyang Univ. at Ansan (#24865), Ilsan (#36826)
        // and Asan (#45396) show one beside the column.
        ("K1", "P151") => some(Case(BEIGE), &[1.], -1., &[33.]),
        ("K4", "449") => some(Case(BEIGE), &[1.], 1., &[24.]),
        ("Kc", "K326") => some(Case(BLACK), &[1.], 1., &[33.]),
        ("K1", "P172") => some(Case(BLACK), &[-1.], 1., &[-33.]),
        // Darwol (#216), two columns in a row, and Sangcheon (#33405).
        ("Kd", "K259") => some(Case(BLACK), &[0.], 1., &[33., 39.]),
        ("Kf", "P133") => some(Case(BLACK), &[0.], 1., &[-39.]),
        // Jemulpo (#2041): on a tiled column of the hall, here on one of the roof.
        ("K1", "158") => some(Tall, &[0.], 1., &[-43.]),
        // Horns: Pungsan (#5998) over the red plate, Asin (#33548), Ungilsan (#6003).
        // The waiting room of Pungsan stands right before the column at -39 m.
        ("Kc", "K325") => some(Horn, &[-1.], -1., &[-33.]),
        ("Kc", "K133") => some(Horn, &[1.], -1., &[43.]),
        ("Kc", "K129") => some(Horn, &[1.], 1., &[33.]),
        _ => None,
    }
}
/// The middle of the back from the axis of a column of radius `r`: to the right,
/// up and to the front.
fn seat(what: Speaker, side: f64, r: f64) -> [f64; 3] {
    let y = if what == Speaker::Tall { LOWER } else { HIGH };
    if side == 0. {
        // A pipe runs down the faces of the columns at Jemulpo.
        let off = if what == Speaker::Tall { 0.13 } else { 0.04 };
        return [0., y, r + off];
    }
    [side * (r + ASIDE + what.size()[0] / 2.), y, AHEAD]
}

/// Before the other things, as some of these stations have no `Fit`.
pub(super) fn speakers(columns: &Columns<'_>) {
    let (b, c) = (columns.b, &columns.b.course);
    let Some(row) = row(&c.line.code, columns.stop) else { return };
    for i in columns.pick(row.at, &[]) {
        let at = &columns.list[i];
        placed("speaker", at.d, at.x);
        let yaw = b.frame(at.d).yaw + if row.way * columns.way() > 0. { js::PI } else { 0. };
        let foot = b.coord(at.d, at.x, at.floor);
        overhead::held(b, "speaker", at.d, at.x, b.coord(at.d, at.x, at.floor + HIGH));
        add_detail(b, b.coord(at.d, at.x, at.floor + HIGH), "Platform speaker", |b, lod| {
            let f = Frame::new(b, foot, yaw);
            for &side in row.sides {
                let [x, y, z] = seat(row.what, side, at.r);
                mesh(row.what, lod).put(b, f.at(x, y, z), yaw);
                // The arm ends inside the column.
                let root = if side == 0. { f.at(0., y, at.r * 0.5) } else { f.at(side * at.r * 0.5, y, 0.) };
                b.rod(Mat::STEEL, root, f.at(x, y, z + 0.02), 0.014, 0x6d7275, 0.);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::collections::BTreeSet;
    use std::sync::Arc;

    /// How many stations the table has.
    const STATIONS: usize = 13;

    /// Every station of the table is drawn from trains of both directions. The
    /// speakers are there, away from the edges, the cameras and the boards.
    #[test]
    fn the_speakers_hang_free() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let mut seen = BTreeSet::new();
        let mut wrong = BTreeSet::new();
        for line in ["K1", "K1S", "Kc", "Kd", "Kf", "K4"] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                for st in &c.stations {
                    let code = st.stop.code.as_str();
                    let Some(row) = row(line, code) else { continue };
                    let key = home(line, code);
                    seen.insert((key.0.to_string(), key.1.to_string()));
                    PLACED.with_borrow_mut(Vec::clear);
                    drop(clear::drawn());
                    drop(Station::new(&c, &kit, st, &net));
                    // From here on `c` and `st` are those of the model.
                    let clear::Drawn { c, st, boxes, things, .. } = clear::drawn().unwrap();
                    let floor = c.line.train.floor - 0.026;
                    let mut bad = |what: String| wrong.insert(format!("{line} {dir:+} {code} {}: {what}", st.stop.name));
                    let hung: Vec<_> = things.iter().filter(|p| p.0 == "speaker").collect();
                    // The same number on every platform.
                    if hung.is_empty() || hung.len() % row.at.len() != 0 {
                        bad(format!("{} columns", hung.len()));
                    }
                    let gap = gap_at(&c, st.d);
                    for &&(_, d, x) in &hung {
                        // Half the reach across, with a column of 0.25 m.
                        let [w, h, deep] = row.what.size();
                        for &side in row.sides {
                            let [off, y, z] = seat(row.what, side, 0.25);
                            // The girder over the posts of Jemulpo is swept, so it
                            // is not among the boxes.
                            if row.what == Speaker::Tall && floor + y + h / 2. > 4.2 {
                                bad(format!("{:.1} reaches into the girder", d - st.d));
                            }
                            let s = row.way * c.dir;
                            let (at, u) = (d + s * (z + deep / 2.), x - s * off * c.layout_sign(d));
                            let edge = js::min(js::abs(u), js::abs(u - gap)) - js::abs(st.edge) - w / 2.;
                            if edge < 0.5 {
                                bad(format!("{:.1} is {edge:.2} m from the edge", d - st.d));
                            }
                            let hits = |p: f64, long: f64, q: f64, own: f64| js::abs(p - q) < (js::abs(long) + own) / 2.;
                            for b in &boxes {
                                // The shaft of the column, not a board or a beam across it.
                                let own = b.h > 1.5 && js::abs(b.d - d) <= b.l / 2. && js::abs(b.x - x) <= b.w / 2.;
                                let square = b.ry == 0. && b.rx == 0. && b.rz == 0.;
                                if square && !own && hits(b.d, b.l, at, deep) && hits(b.x, b.w, u, w) && hits(b.y, b.h, floor + y, h) {
                                    bad(format!("{:.1} is inside {:.2}×{:.2}×{:.2} at {:.1}", d - st.d, b.w, b.h, b.l, b.d - st.d));
                                }
                            }
                            let camera = |p: &&(&str, f64, f64)| p.0 == "camera" && js::abs(p.1 - at) < 0.6 && js::abs(p.2 - u) < 0.35;
                            if things.iter().any(|p| camera(&p)) {
                                bad(format!("{:.1} is at a camera", d - st.d));
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(seen.len(), STATIONS, "{seen:?}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
