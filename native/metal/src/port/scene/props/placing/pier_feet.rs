//! Feet of the piers where a viaduct meets a street, laid on the piers that the
//! hosts have built and moved nowhere:
//! - Airport maglev: a thick striped sleeve around the round piers beside the
//!   carriageway by Long Term Parking and the Government Complex (#44117, #44113,
//!   #44074, #44075). By the Water Park the piers are bare (#43234, #43243).
//! - Nowon: a low striped band on the square columns, grey panels above it and a
//!   blue railing with a wavy top from column to column (#21641, #21392, #1383).
//! - Dongjak: slanting stripes on the round columns (#1413).
//! - Line 2 just east of Guui: the paint of `viaduct.rs` goes on (#13848, #13854).
//!
//! Sizes, and which of the other piers of these stretches have them, are estimates.
use super::pier_walk::{along_walk, over_walk};
use super::railing_parts::{POSTS, THIN};
use super::sites::WITH_STREETS;
use super::verge::ranged;
use super::*;
use crate::course::Course;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::bus_routes::nearby_bus_stops;
use crate::scene::geometry::{UNITS, WHITE};
use crate::scene::stations::line2_finish::{Tile, finish};
use crate::scene::verge::{VergeLand, verge_land};

/// `false` leaves the feet and the railing out.
const FEET: bool = true;
const FAR: f64 = 160.;
/// A sleeve is put on where a carriageway comes this near to the face of a pier.
const NEAR: f64 = 1.5;
/// Metres from Guui towards Gangbyeon.
const GUUI: std::ops::Range<f64> = 0. ..300.;
/// Radius of a pier of the maglev, and half the side of a column at Nowon.
const GUIDEWAY: f64 = 0.72;
const NOWON: f64 = 0.65;
/// Outside of the bands that `metro_storey.rs` lays around the columns of Dongjak.
const DONGJAK: f64 = 0.845;
/// Top of the stripes there, which need as much room below the beam.
const STRIPES: f64 = 1.9;
const SIDES: usize = 28;
const YELLOW: u32 = 0xc99a2b;
const PANEL: u32 = 0x8b8b90;
const BLUE: u32 = 0x2f4c86;
/// Distances of the railing from the carriageway: at least, and as far as it still
/// belongs to the kerb and stays off the tactile paving.
const KERB: [f64; 2] = [0.25, 1.35];
/// How far the railing ends before a side street.
const MOUTH: f64 = 7.;
/// Where the crossings of the road data meet the kerb of the railing. They are not
/// painted, as the side streets are narrow. No railing stands at the others.
const WALKS: [[f64; 2]; 2] = [[7566.9, -10021.9], [7507., -10005.]];
const WALK: f64 = 2.3;
/// Around a bus stop, whose point lies some 4 m behind the railing.
const STOP: f64 = 6.5;
/// The row of columns beside the kerb of Nowon, which has no trees (#21641, #21535).
const COLUMNS: [[f64; 2]; 2] = [[7653.4, -10045.1], [7460.9, -9990.2]];

fn off() -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return true;
    }
    WEB_LOOK || !FEET || !WITH_STREETS
}
/// Whether a tree at the kerb would stand between the columns of Nowon.
pub(crate) fn in_columns(c: &Course, x: f64, z: f64) -> bool {
    if off() || c.line.code != "K4" {
        return false;
    }
    let [p, q] = COLUMNS;
    let (u, v) = (q[0] - p[0], q[1] - p[1]);
    let t = js::max(0., js::min(1., ((x - p[0]) * u + (z - p[1]) * v) / (u * u + v * v)));
    js::hypot(&[x - p[0] - u * t, z - p[1] - v * t]) < 1.6
}
/// Whether people cross the kerb or board a bus here.
fn passed(x: f64, z: f64) -> bool {
    WALKS.iter().any(|w| js::hypot(&[x - w[0], z - w[1]]) < WALK) || !nearby_bus_stops(x, z, STOP).is_empty()
}
/// Whether the paint of Line 2 goes on past Guui.
pub(super) fn beyond_guui(c: &Course, d: f64) -> bool {
    !off() && c.line.code == "K2" && c.stations.iter().any(|s| s.stop.code == "213" && GUUI.contains(&((d - s.d) * c.dir)))
}
/// The stretch of the maglev along the wide road.
fn by_the_road(c: &Course, d: f64) -> bool {
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
    let (Some(p), Some(q)) = (at("101"), at("104")) else { return false };
    d > js::min(p, q) && d < js::max(p, q)
}

/// Stripes on a pier: bottom and top above what one walks on in its middle, which
/// may fall by 10 cm to one side, width of a pair of them
/// along the face, and how far they rise for each metre to the right.
#[derive(Clone, Copy)]
struct Band {
    low: f64,
    high: f64,
    pair: f64,
    rise: f64,
}
impl Band {
    /// Down to the ground below a pavement that lies `up` metres higher, as the
    /// pier may stand halfway beside it.
    fn down_by(self, up: f64) -> Self {
        Self { low: self.low - up, ..self }
    }
    /// One face from `p` to `q`, left to right as seen from outside, whose left end
    /// lies `from` metres along the band.
    fn face(self, b: &Batch, key: Mat, [p, q]: [Vector3; 2], from: f64) {
        let long = js::hypot(&[q.x - p.x, q.z - p.z]);
        // Four pairs to a picture, which rise by one in its height.
        let corner = |at: Vector3, s: f64, h: f64| (v3(at.x, at.y + h, at.z), [s / (4. * self.pair), h / (self.pair * self.rise)]);
        let (s, t) = (from, from + long);
        b.quad_uv(key, [corner(p, s, self.low), corner(q, t, self.low), corner(q, t, self.high), corner(p, s, self.high)], WHITE);
    }
    /// Around a round pier whose skin has the radius `r`. The flats stay outside.
    fn ring(self, b: &Batch, key: Mat, at: Vector3, r: f64) {
        let step = js::PI * 2. / SIDES as f64;
        let r = r / js::cos(step / 2.);
        // Whole pairs meet where the band closes.
        let long = 2. * r * js::sin(step / 2.);
        let round = long * SIDES as f64;
        let band = Self { pair: round / js::round(round / self.pair), ..self };
        let corner = |i: usize| {
            let (s, c) = js::sin_cos(-step * i as f64);
            v3(at.x + c * r, at.y, at.z + s * r)
        };
        for i in 0..SIDES {
            band.face(b, key, [corner(i), corner(i + 1)], long * i as f64);
        }
    }
    /// Around a square pier, `half` from its middle to the skin.
    fn square(self, b: &Batch, key: Mat, at: Vector3, [x, z]: [f64; 2], half: f64) {
        for n in [[x, z], [-z, x], [-x, -z], [z, -x]] {
            let corner = |s: f64| v3(at.x + n[0] * half + n[1] * s, at.y, at.z + n[1] * half - n[0] * s);
            self.face(b, key, [corner(-half), corner(half)], 0.);
        }
    }
}
/// The place of a pier on the pavement or the ground, unless it stands in water,
/// and how high the pavement lies over the ground there.
fn foot(b: &Batch, land: &VergeLand, d: f64, x: f64) -> Option<(Vector3, f64)> {
    let p = b.coord(d, x, 0.);
    let y = land.ground.as_ref()?(p.x, p.z);
    if land.water.as_ref().is_some_and(|wet| wet(p.x, p.z)) || p.y - y <= 4.5 {
        return None;
    }
    let up = over_walk(&b.course, p.x, p.z, y);
    Some((v3(p.x, y + up, p.z), up))
}

/// The round pier of the maglev at `d` and `x`.
pub(crate) fn guideway_foot(b: &Batch, d: f64, x: f64) {
    const SLEEVE: Band = Band { low: -0.1, high: 1.36, pair: 0.5, rise: -1.4 };
    const THICK: f64 = 0.13;
    if off() || !by_the_road(&b.course, d) {
        return;
    }
    let Some(land) = verge_land(&b.course) else { return };
    let Some((p, up)) = foot(b, &land, d, x) else { return };
    if land.rail_pier_clear.as_ref().is_none_or(|clear| clear(p.x, p.z, GUIDEWAY + NEAR)) {
        return;
    }
    let sleeve = SLEEVE.down_by(up);
    ranged(b, p, "Pier feet", [0., FAR], |b| {
        sleeve.ring(b, finish(&b.kit, Tile::Hazard), p, GUIDEWAY + THICK);
        // Its thickness, seen from above.
        let (size, high) = (2. * (GUIDEWAY + THICK - 0.01), sleeve.high - sleeve.low);
        b.solid(&UNITS.pillar, Mat::PAINT, p.x, p.y + sleeve.low + high / 2., p.z, size, high, size, YELLOW, 0.);
    });
}

/// The columns below a station of Line 4: their distances, the height of the beam
/// on them and their places from the line `mid`.
pub(crate) fn storey_feet(b: &Batch, code: &str, mid: f64, rows: &[(f64, f64, Vec<f64>)]) {
    /// Bottom and top of the panels.
    const PANELS: [f64; 2] = [1.1, 4.];
    if off() || b.course.line.code != "K4" || !matches!(code, "411" | "431") {
        return;
    }
    let Some(land) = verge_land(&b.course) else { return };
    let nowon = code == "411";
    for (d, beam, x) in rows.iter().flat_map(|(d, beam, feet)| feet.iter().map(move |o| (*d, *beam, mid + o))) {
        let Some((p, up)) = foot(b, &land, d, x).filter(|(p, _)| b.coord(d, x, beam).y - p.y > STRIPES) else { continue };
        ranged(b, p, "Pier feet", [0., FAR], |b| {
            let key = finish(&b.kit, Tile::Hazard);
            if !nowon {
                Band { low: -0.15, high: STRIPES, pair: 0.5, rise: 1. }.down_by(up).ring(b, key, p, DONGJAK + 0.015);
                return;
            }
            let q = b.coord(d, x + 1., 0.);
            let across = [q.x - p.x, q.z - p.z];
            Band { low: 0.35, high: PANELS[0], pair: 0.36, rise: 1. }.square(b, key, p, across, NOWON + 0.02);
            let [low, high] = PANELS;
            let size = 2. * NOWON + 0.03;
            b.block(Mat::PAINT, p.x, p.y + (low + high) / 2., p.z, size, high - low, size, PANEL, js::atan2(-across[1], across[0]));
        });
    }
    if nowon {
        for w in rows.windows(2) {
            let ((d, _, feet), (t, _, next)) = (&w[0], &w[1]);
            for (o, q) in feet.iter().zip(next) {
                // The street runs between the two rows of columns.
                let x = |o: f64| mid + o - js::sign(o) * (NOWON - 0.1);
                railing(b, &land, [(*d, x(*o)), (*t, x(*q))]);
            }
        }
    }
}
/// The blue railing between two columns, left out where it would stand in a
/// carriageway, away from its kerb, or in the way of an exit, a crossing or a bus stop.
fn railing(b: &Batch, land: &VergeLand, [(d, x), (t, y)]: [(f64, f64); 2]) {
    const HIGH: f64 = 0.95;
    const WAVE: f64 = 0.2;
    let (Some(ground), Some(clear)) = (&land.ground, &land.rail_pier_clear) else { return };
    let long = t - d;
    // The columns stand in the ends of the row.
    let gap = NOWON + 0.05;
    if long < 3. || long > 25. {
        return;
    }
    let at = |s: f64| {
        let p = b.coord(d + s, x + (y - x) * s / long, 0.);
        v3(p.x, ground(p.x, p.z), p.z)
    };
    let fits = |p: Vector3| {
        clear(p.x, p.z, KERB[0]) && !clear(p.x, p.z, KERB[1]) && !at_entrance(p.x, p.z, 0.3) && !taken(p.x, p.z, 0.2) && !passed(p.x, p.z)
    };
    let n = js::max(1., js::round((long - 2. * gap) / 2.2));
    let wide = (long - 2. * gap) / n;
    let up = |p: Vector3, h: f64| v3(p.x, p.y + h, p.z);
    for i in js::range(0., n) {
        let place = |k: f64| at(gap + (i + k) * wide);
        // Side streets have crossings beside them.
        let open = |s: f64| clear(at(s).x, at(s).z, 0.);
        let (from, to) = (gap + i * wide, gap + (i + 1.) * wide);
        if !js::range_to(0., 4.).all(|k| fits(place(k / 4.))) || ![from - MOUTH, from - MOUTH / 2., to + MOUTH / 2., to + MOUTH].into_iter().all(open)
        {
            continue;
        }
        // It stands on the pavement and runs straight over the few centimetres
        // that this bends between its posts. None spans the end of a pavement.
        let [p, middle, q] = [0., 0.5, 1.].map(place);
        let Some([from, to]) = along_walk(&b.course, [p, middle, q]) else { continue };
        let place = |k: f64| v3(p.x + (q.x - p.x) * k, from + (to - from) * k, p.z + (q.z - p.z) * k);
        let [p, middle, q] = [0., 0.5, 1.].map(place);
        ranged(b, middle, "Pier railing", [0., POSTS], |b| {
            for p in [p, q] {
                b.rod(Mat::PAINT, up(p, -0.1), up(p, HIGH + 0.08), 0.045, BLUE, 0.09);
            }
            for h in [0.14, 0.8, HIGH] {
                b.rod(Mat::PAINT, up(p, h), up(q, h), 0.02, BLUE, 0.04);
            }
            // The top rail rises and falls once in every panel.
            let top = |k: f64| up(place(k), HIGH + WAVE * js::sin(js::PI * k));
            for k in js::range(0., 6.) {
                b.rod(Mat::PAINT, top(k / 6.), top((k + 1.) / 6.), 0.022, BLUE, 0.044);
            }
        });
        ranged(b, middle, "Pier railing", [0., THIN], |b| {
            let bars = js::round(wide / 0.2);
            for k in js::range(1., bars) {
                let p = place(k / bars);
                b.rod(Mat::PAINT, up(p, 0.14), up(p, 0.8), 0.009, BLUE, 0.018);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::viaduct::tests::{courses, flat};
    use super::*;
    use crate::material::Surfaces;
    use crate::model::{Draw, Instance, Shape};
    use crate::scene::clearance::Clearance;
    use crate::scene::land::{Land, Surface};
    use crate::scene::seoul_land::{LandData, SeoulLand};
    use crate::scene::stations::maglev_girder::maglev_viaduct;
    use crate::scene::stations::metro_storey::{build_metro_storey, metro_storey};
    use crate::scene::verge::set_verge_land;
    use crate::scene::way::gap_at;
    use std::sync::Arc;

    /// The corners of all stripes.
    fn stripes(draws: &[Draw], key: Mat) -> Vec<[f64; 3]> {
        let mut out = vec![];
        for draw in draws.iter().filter(|r| r.material == key && r.range.is_some_and(|g| g.far <= FAR)) {
            let Shape::Standard(shape) = &draw.shape else { continue };
            out.extend(shape.vertices.iter().map(|v| v.position.map(f64::from)));
        }
        out
    }
    /// The shafts: upright things as thick as a pier and at least as high as the
    /// stripes with the 0.8 m in the ground.
    fn shafts(draws: &[Draw], wide: f64) -> Vec<&Instance> {
        let long = |v: [f32; 3]| js::hypot(&v.map(f64::from));
        let is = |i: &&Instance| (long(i.columns[0]) - wide).abs() < 0.01_f64 && (long(i.columns[2]) - wide).abs() < 0.01_f64;
        let high = |i: &&Instance| long(i.columns[1]) > STRIPES + 0.79_f64;
        draws.iter().filter(|r| r.range.is_none()).flat_map(|r| &r.instances).filter(is).filter(high).collect()
    }
    /// The walls of a station, as `station.rs` has them.
    fn walls(c: &Course, st: &crate::course::Platform) -> (f64, f64) {
        let out = st.edge + st.width.unwrap();
        (-out, gap_at(c, st.d) + out)
    }
    /// The pavement or the ground in the middle of the nearest shaft.
    fn walked(land: &SeoulLand, [x, _, z]: [f64; 3], shafts: &[&Instance]) -> f64 {
        let places = shafts.iter().map(|i| [0, 2].map(|k| f64::from(i.columns[3][k])));
        let near = places.min_by(|p, q| js::hypot(&[p[0] - x, p[1] - z]).total_cmp(&js::hypot(&[q[0] - x, q[1] - z])));
        near.map_or(f64::NAN, |[x, z]| js::max(land.ground(x, z), land.pavement(x, z)))
    }
    /// How far a point lies outside the skin of the nearest shaft.
    fn outside(p: [f64; 3], shafts: &[&Instance], round: bool) -> f64 {
        let off = |i: &&Instance| {
            let [x, z] = [0, 2].map(|k| {
                let axis = i.columns[k].map(f64::from);
                let long = js::hypot(&axis);
                (0..3).map(|j| (p[j] - f64::from(i.columns[3][j])) * axis[j]).sum::<f64>() / (long * long)
            });
            let wide = js::hypot(&i.columns[0].map(f64::from));
            wide * (if round { js::hypot(&[x, z]) } else { js::max(x.abs(), z.abs()) } - 0.5_f64)
        };
        shafts.iter().map(off).fold(f64::INFINITY, js::min)
    }

    /// On the real streets the stripes lie on the piers, neither inside them nor in
    /// the air, begin at the ground, end at their height over the pavement and never
    /// reach 5 cm into a carriageway. The railing stands between the kerb and the
    /// tactile paving, on the pavement.
    #[test]
    fn feet_hug_their_piers_and_keep_off_the_road() {
        if off() {
            return;
        }
        let (maps, kit) = (LandData::load().unwrap(), Surfaces::open());
        let key = finish(&kit, Tile::Hazard);
        let mut wrong = vec![];
        // The width of a pier, and the least and most that the stripes stand out.
        for (line, code, wide, least, most) in
            [("Kp", "103", 1.44_f64, 0.12_f64, 0.15_f64), ("K4", "411", 1.3_f64, 0.01_f64, 0.04_f64), ("K4", "431", 1.64_f64, 0.03_f64, 0.06_f64)]
        {
            for c in courses(line) {
                let name = format!("{line} {} {code}", c.dir);
                let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
                land.attach_verges();
                let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
                let b = Batch::new(&c, &kit, "feet");
                if let Some(storey) = metro_storey(line, code) {
                    let (lo, hi) = walls(&c, st);
                    build_metro_storey(&b, st, storey, lo, hi, st.d - st.half, st.d + st.half);
                } else {
                    maglev_viaduct(&b, st.d - 440_f64, st.d + 400_f64);
                }
                let draws = b.finish().draws;
                let piers = shafts(&draws, wide);
                let marks = stripes(&draws, key);
                println!("{name}: {} piers, {} corners", piers.len(), marks.len());
                if marks.is_empty() {
                    wrong.push(format!("{name}: no stripes"));
                }
                for [x, y, z] in marks {
                    let off = outside([x, y, z], &piers, code != "411");
                    // The ground of a pier is taken in its middle, and so is the pavement.
                    let below = y - land.ground(x, z);
                    let over = y - walked(&land, [x, y, z], &piers);
                    let up = if below < 0_f64 { below } else { over };
                    let edges: &[f64] = match code {
                        "103" => &[1.36_f64],
                        "411" => &[0.35_f64, 1.1_f64],
                        _ => &[1.9_f64],
                    };
                    if below >= 0_f64 && edges.iter().all(|e| (over - e).abs() > 0.05_f64) {
                        wrong.push(format!("{name} at {x:.1} {z:.1}: an edge {over:.2} m over the pavement"));
                    }
                    if !(least..most).contains(&off) || !(-0.3_f64..2.3_f64).contains(&up) {
                        wrong.push(format!("{name} at {x:.1} {z:.1}: {off:.3} m off the pier, {up:.2} m up"));
                    }
                    // Those of Nowon begin higher up (#21641).
                    if code != "411" && (0_f64..0.7_f64).contains(&up) {
                        wrong.push(format!("{name} at {x:.1} {z:.1}: {up:.2} m over the ground"));
                    }
                    if !land.rail_pier_clear(x, z, -0.05_f64, false) {
                        wrong.push(format!("{name} at {x:.1} {z:.1}: in the road"));
                    }
                }
                let bars = draws.iter().filter(|r| r.range.is_some_and(|g| g.far == POSTS || g.far == THIN));
                let mut count = 0_usize;
                for [x, _, z] in bars.flat_map(|r| &r.instances).map(|i| i.columns[3].map(f64::from)) {
                    count += 1;
                    if !land.rail_pier_clear(x, z, 0.1_f64, false) || land.tactile(x, z, 0.05_f64) || at_entrance(x, z, 0_f64) {
                        wrong.push(format!("{name}: railing at {x:.1} {z:.1}"));
                    }
                }
                println!("{name}: {count} parts of the railing");
                // The feet of the posts, 0.1 m below what one walks on.
                let posts = draws.iter().filter(|r| r.range.is_some_and(|g| g.far == POSTS)).flat_map(|r| &r.instances);
                let mut paved = 0_usize;
                for i in posts.filter(|i| i.columns[1][1].abs() > 1_f32) {
                    let [x, y, z] = i.columns[3].map(f64::from);
                    let foot = y - f64::from(i.columns[1][1]).abs() / 2_f64 + 0.1_f64;
                    // Where two streets meet at an angle the data leave a gap in the pavement.
                    let near = [[0_f64, 0_f64], [0.6_f64, 0_f64], [-0.6_f64, 0_f64], [0_f64, 0.6_f64], [0_f64, -0.6_f64]];
                    let walk = near.iter().map(|[u, v]| land.pavement(x + u, z + v)).fold(f64::NEG_INFINITY, js::max);
                    paved += usize::from(walk.is_finite());
                    let level = js::max(walk, land.ground(x, z));
                    if (foot - level).abs() > 0.05_f64 {
                        wrong.push(format!("{name} at {x:.1} {z:.1}: a post {:.2} m off the pavement", foot - level));
                    }
                }
                if (paved > 0) != (code == "411") {
                    wrong.push(format!("{name}: {paved} posts on the pavement"));
                }
                if (count > 0) != (code == "411") {
                    wrong.push(format!("{name}: {count} parts of the railing"));
                }
            }
        }
        assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
    }

    /// On the real street of Nowon the railing leaves every crossing of the road data
    /// and every bus stop open, and stands where no trees grow.
    #[test]
    fn the_railing_opens_where_people_pass() {
        if off() {
            return;
        }
        let (maps, kit) = (LandData::load().unwrap(), Surfaces::open());
        for c in courses("K4") {
            let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
            land.attach_verges();
            let st = c.stations.iter().find(|s| s.stop.code == "411").unwrap();
            let b = Batch::new(&c, &kit, "feet");
            let (lo, hi) = walls(&c, st);
            build_metro_storey(&b, st, metro_storey("K4", "411").unwrap(), lo, hi, st.d - st.half, st.d + st.half);
            let draws = b.finish().draws;
            let bars = draws.iter().filter(|r| r.range.is_some_and(|g| g.far == POSTS || g.far == THIN));
            let bars: Vec<_> = bars.flat_map(|r| &r.instances).map(|i| i.columns[3].map(f64::from)).collect();
            assert!(bars.len() > 100, "{} {}", c.dir, bars.len());
            let (i, j) = ((7552_f64 / 250_f64).floor() as i32, (-10030_f64 / 250_f64).floor() as i32);
            let near = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
            let mut count = 0_usize;
            for road in near.flat_map(|cell| maps.streets.corrected(cell)).map(|id| &maps.streets[id]) {
                if road.crossing == 0_f64 || road.width < 10_f64 {
                    continue;
                }
                let (dx, dz) = ((road.u - road.x) / road.length(), (road.v - road.z) / road.length());
                for [x, _, z] in &bars {
                    let t = (x - road.x) * dx + (z - road.z) * dz - road.centre * 0.1_f64;
                    let q = (z - road.z) * dx - (x - road.x) * dz;
                    count += usize::from(q.abs() < road.width / 2_f64 + 2_f64 && t.abs() < 8_f64);
                    assert!(q.abs() > road.width / 2_f64 + 2_f64 || t.abs() > 1.9_f64, "{} at {x:.1} {z:.1}", c.dir);
                }
            }
            assert!(count > 0, "{}: no crossing beside the railing", c.dir);
            for [x, _, z] in &bars {
                assert!(nearby_bus_stops(*x, *z, STOP - 0.5_f64).is_empty(), "{} at {x:.1} {z:.1}", c.dir);
                assert!(in_columns(&c, *x, *z), "{} at {x:.1} {z:.1}", c.dir);
            }
        }
    }

    /// Only the stretches of the photographs, and only beside a road.
    #[test]
    fn feet_stay_where_they_were_seen() {
        if off() {
            return;
        }
        let kit = Surfaces::open();
        let key = finish(&kit, Tile::Hazard);
        for c in courses("Kp") {
            let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let (seen, bare) = ((at("102") + at("103")) / 2_f64, (at("104") + at("105")) / 2_f64);
            for (d, gap, some) in [(seen, 1.6_f64, true), (seen, 2.5_f64, false), (bare, 1.6_f64, false)] {
                set_verge_land(&c, flat(c.frame(d).y - 10_f64, gap));
                let b = Batch::new(&c, &kit, "feet");
                guideway_foot(&b, d, 0_f64);
                assert_eq!(!stripes(&b.finish().draws, key).is_empty(), some, "{} {gap}", c.dir);
            }
        }
        for c in courses("K2") {
            let guui = c.stations.iter().find(|s| s.stop.code == "213").unwrap().d;
            for (t, some) in [(200_f64, true), (400_f64, false)] {
                let d = guui + c.dir * t;
                assert_eq!(beyond_guui(&c, d), some, "{} {t}", c.dir);
                set_verge_land(&c, flat(c.frame(d).y - 12_f64, 2_f64));
                let b = Batch::new(&c, &kit, "feet");
                pier(&b, d, 0_f64, &[0_f64], [-4.5_f64, 4.5_f64], -2.45_f64, None);
                let draws = b.finish().draws;
                assert_eq!(!stripes(&draws, key).is_empty(), some, "{} {t}", c.dir);
                // The head stays as it was.
                assert!(draws.iter().all(|r| r.range.is_some()));
            }
            assert!(!beyond_guui(&c, guui - c.dir * 200_f64));
        }
    }
}
