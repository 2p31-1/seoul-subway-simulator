//! The door table under the stop indicator: a lit panel with a cell for every
//! door of the train. Not a camera screen, see `monitor_sites` for those.
//! Only platforms seen from the right direction have one:
//! - Geumjeong, Line 1 southbound, 3 to 18 s of
//!   https://www.youtube.com/watch?v=Z59hPEPAVY4&t=3s
//!   A grey case with a black-edged hood and two blocks of five cars.
//! - Namchuncheon, 174 to 186 s, and Pyeongnae Hopyeong, 2043 to 2052 s,
//!   both towards Seoul, of https://www.youtube.com/watch?v=xd6NO3G6Lh8&t=183s
//!   A dark case without a hood, a row of five cars over one of three.
//!
//! Cheongnyangni (3234 s) has one too, on a platform to the left of the train.
//! The trains of the Gyeongchun Line call at another one here, so it is left out.
//!
//! Sizes are estimates beside the 582 mm wide indicator.
use super::*;
use crate::canvas::{Pen, canvas_map, hex};
use crate::course::Platform;
use crate::material::{Surfaces, mat};
use crate::scene::stop_guide::indicator_distance;
use crate::texture::Texture;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Geumjeong.
    Hooded,
    /// Gyeongchun Line.
    Plain,
}
use Kind::{Hooded, Plain};

/// Upper edge over the floor. The screen doors have a niche for the indicator
/// whose lower shelf begins at 1.52 m, so the table ends right below that. On
/// the photographs the gap to the indicator is of the same order.
const TOP: f64 = 1.505;
/// The angle of the indicator to the track.
const TURN: f64 = 0.71;
/// The post of the indicator from its middle: along the track and from the
/// edge. See `fit_stop_guide`.
const POST: [f64; 2] = [0.13, 0.29];
/// The picture in pixels, and its width on the case in metres.
const PICTURE: [f64; 2] = [384., 300.];
const WIDE: f64 = 0.40;

impl Kind {
    /// Width, height and depth of the case.
    fn size(self) -> [f64; 3] {
        match self {
            Hooded => [0.50, 0.41, 0.11],
            Plain => [0.48, 0.38, 0.09],
        }
    }
    /// How much nearer than the indicator, and how far from the edge. The
    /// fixed pane below the indicator is 0.135 m from the edge. The table
    /// stands behind it, in front of the post.
    fn place(self) -> [f64; 2] {
        match self {
            Hooded => [0.25, 0.45],
            Plain => [0.16, 0.38],
        }
    }
    /// The middle of the indicator's post seen from the table: right and out.
    /// `turn` is 1 for a platform on the left of the train and -1 on the right.
    fn post(self, turn: f64) -> [f64; 2] {
        let [near, aside] = self.place();
        let (along, across) = (POST[0] + near, POST[1] - aside);
        let (sin, cos) = (js::sin(TURN), js::cos(TURN));
        [turn * (sin * along - cos * across), -cos * along - sin * across]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Closed,
    /// One door of the train is still open.
    Last,
    Open,
}
impl Phase {
    /// One door is left only while they close: they all open at once.
    fn of(open: f64, opening: bool) -> Self {
        if open <= 0.0001 {
            Self::Closed
        } else if open < 0.2 && !opening {
            Self::Last
        } else {
            Self::Open
        }
    }
}

const GREEN: u32 = 0x18d98a;
const AMBER: u32 = 0xf2bd55;
const RED: u32 = 0xf0484a;
const BLACK: u32 = 0x15181a;
/// A lamp that is out, and what is printed on it.
const DARK: u32 = 0x4c5052;
const PRINT: u32 = 0x7b8082;
const LINES: u32 = 0xe2e6e6;

/// The words on the lamps and beside the rows could not be read, so they are
/// plain strokes.
///
/// At Geumjeong the red bar was lit and the first row of both blocks yellow at
/// 3 s, one cell of it was left at 6 s, and at 12 s, before the train left, the
/// first lamp was green like all cells. That the yellow cells are open doors is
/// an estimate from this order. The two other rows stayed green.
/// The Gyeongchun tables were only seen green. What they show with the doors
/// open follows Geumjeong and is an estimate, as are their three rows of cells,
/// from a nearer view of a table of this kind at Daeseong-ri.
fn paint(p: &Pen, kind: Kind, phase: Phase) {
    let [w, h] = PICTURE;
    let fill = |color: u32, x: f64, y: f64, w: f64, h: f64| {
        p.set_fill_style(hex(color));
        p.fill_rect(x, y, w, h);
    };
    fill(BLACK, 0., 0., w, h);
    let closed = phase == Phase::Closed;
    // The lamps: left edge and width.
    let lamps: &[[f64; 2]] = match kind {
        Hooded => &[[26., 52.], [90., 106.], [204., 52.], [264., 52.], [324., 52.]],
        Plain => &[[36., 56.]],
    };
    for (i, &[x, wide]) in lamps.iter().enumerate() {
        fill(if i == 0 && closed { GREEN } else { DARK }, x, 12., wide, 50.);
        for y in [22., 42.] {
            if i != 1 {
                fill(if i == 0 && closed { 0x0f8f5c } else { PRINT }, x + 10., y, wide - 20., 8.);
            }
        }
        if i == 1 {
            fill(PRINT, x + 10., 20., wide - 20., 6.);
            fill(if closed { DARK } else { RED }, x, 34., wide, 28.);
        }
    }
    // The leading car comes first.
    let cars = match kind {
        Hooded => [5_usize, 5],
        Plain => [5, 3],
    };
    for (block, count) in cars.into_iter().enumerate() {
        let top = 74. + 113. * block as f64;
        for row in 0..3 {
            fill(LINES, 4., top + 39. + 23. * row as f64, 18., 12.);
        }
        for car in 0..count {
            let x = 28. + 71. * car as f64;
            // Its number over those of its doors.
            p.set_stroke_style(hex(LINES));
            p.set_line_width(1.5);
            p.stroke_rect(x + 1., top + 1., 65., 29.);
            fill(LINES, x + 27., top + 6., 13., 8.);
            for door in 0..4_usize {
                let at = x + 17. * door as f64;
                fill(LINES, at + 7., top + 19., 2.5, 8.);
                for row in 0..3 {
                    let left = match phase {
                        Phase::Closed => false,
                        // The second car, as seen at 6 s.
                        Phase::Last => [block, car, door] == [0, 1, 0],
                        Phase::Open => true,
                    };
                    let color = if row == 0 && left { AMBER } else { GREEN };
                    fill(color, at + 1., top + 35. + 23. * row as f64, 14., 20.);
                }
            }
        }
    }
}
fn picture(kind: Kind, phase: Phase) -> Arc<Texture> {
    // Six in all, each painted once.
    static MADE: [OnceLock<Arc<Texture>>; 6] = [const { OnceLock::new() }; 6];
    // `copy` keeps the pixels for a renderer that is made again.
    let paint = || Arc::new(canvas_map(PICTURE[0], PICTURE[1], |p, _, _| paint(p, kind, phase)).copy());
    MADE[kind as usize * 3 + phase as usize].get_or_init(paint).clone()
}

/// The table where one train stops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Table {
    kind: Kind,
    stop: &'static str,
}
impl Table {
    fn select(line: &str, dir: f64, stop: &str) -> Option<Self> {
        let (kind, stop) = match (line, stop) {
            ("K1S" | "K1D", "P149") if dir > 0. => (Hooded, "P149"),
            // Both services use the same track and platform.
            ("Kf" | "KfG", "P128") if dir < 0. => (Plain, "P128"),
            ("Kf" | "KfG", "P139") if dir < 0. => (Plain, "P139"),
            _ => return None,
        };
        Some(Self { kind, stop })
    }
    fn name(self) -> String {
        format!("door-table-{}", self.stop)
    }

    /// Call after the stop indicator is up, whose lit panel is `indicator`.
    pub(crate) fn fit(b: &Batch, st: &Platform, indicator: Option<Mat>) -> Option<Self> {
        let c = &b.course;
        let table = Self::select(&c.line.code, c.dir, &st.stop.code)?;
        // The Seoul expresses pass Geumjeong on other tracks.
        let elsewhere = table.kind == Hooded && st.layout.as_deref() != Some("twin");
        if st.absent || elsewhere || !b.uses(indicator?) {
            return None;
        }
        let [near, aside] = table.kind.place();
        let d = indicator_distance(c, st) - near;
        let p = b.coord(d, st.side * (st.edge + aside), c.line.train.floor - 0.026);
        let turn = -st.side * b.layout_sign(d);
        let yaw = b.frame(d).yaw + turn * TURN;
        add_detail(b, v3(p.x, p.y + 1.3, p.z), "Door table", |b, lod| {
            table.draw(b, p, yaw, turn, lod);
        });
        Some(table)
    }

    /// Call with two consecutive fractions of the doors. Only the picture
    /// changes. Returns whether it did.
    pub(crate) fn update(self, kit: &Surfaces, old: f64, open: f64) -> bool {
        let opening = open > old;
        let phase = Phase::of(open, opening);
        if Phase::of(old, opening) == phase {
            return false;
        }
        let key = mat(&self.name());
        if !kit.has(key) {
            return false;
        }
        let map = picture(self.kind, phase);
        kit.edit(key, false, |m| m.map = Some(map));
        true
    }

    /// The origin is on the floor below the face of the table, +Z out of it.
    fn draw(self, b: &Batch, p: Vector3, yaw: f64, turn: f64, lod: Lod) {
        let f = Frame::new(b, p, yaw);
        let near = lod == Lod::Near;
        let [w, h, deep] = self.kind.size();
        let mid = TOP - h / 2.;
        let name = self.name();
        let screen = mat(&name);
        if !b.kit.has(screen) {
            b.kit.sign(&name, &picture(self.kind, Phase::Closed), 0.96);
        }
        b.own_sign(screen);
        let case = match self.kind {
            Hooded => 0xb4bac0,
            Plain => 0x4d545a,
        };
        f.block(0., mid, -0.005 - deep / 2., w, h, deep, case);
        f.panel(screen, 0., mid - 0.01, 0.001, WIDE, WIDE * PICTURE[1] / PICTURE[0], 0xffffff);
        // Arms to the post of the indicator. How it is fixed was not seen.
        let [post, _] = self.kind.post(turn);
        let arm = |y: f64| f.block(post / 2., y, -0.01 - deep, js::abs(post) + 0.04, 0.035, 0.04, 0x585d60);
        if near {
            arm(mid + 0.11);
            arm(mid - 0.11);
        } else {
            arm(mid);
        }
        match self.kind {
            Hooded => {
                // Open below, with cheeks that taper downwards.
                f.block(0., TOP - 0.006, 0.055, w, 0.012, 0.12, 0x1a1c1e);
                for side in [-1., 1.] {
                    let x = side * (w / 2. - 0.007);
                    if !near {
                        f.block(x, mid, 0.043, 0.014, h, 0.096, 0x54595d);
                        continue;
                    }
                    // Grey sheet with a black edge.
                    for (y, high, out) in [(TOP - 0.132, 0.24, 0.102), (TOP - 0.331, 0.158, 0.072)] {
                        f.block(x, y, (out - 0.005) / 2., 0.012, high, out + 0.005, case);
                        f.block(x, y, out + 0.006, 0.014, high, 0.012, 0x1a1c1e);
                    }
                    // Latches below the case.
                    f.block(side * 0.16, TOP - h - 0.007, -0.03, 0.07, 0.014, 0.045, 0x1a1c1e);
                }
            }
            Plain => {
                if near {
                    // A raised rim around the face.
                    for side in [-1., 1.] {
                        f.block(side * (w / 2. - 0.012), mid, 0., 0.024, h, 0.012, 0x3b4146);
                        f.block(0., mid + side * (h / 2. - 0.01), 0., w - 0.048, 0.02, 0.012, 0x3b4146);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::model::{Model, Shape};
    use crate::scene::geometry::WHITE;
    use crate::scene::props::monitor_sites::Bank;
    use crate::scene::stop_guide::{INDICATOR_FOOT, fit_stop_guide};
    use crate::seoul::network::{Database, departure};
    use crate::texture::Image;

    const SITES: [(&str, f64, &[&str]); 4] =
        [("K1S", 1., &["P149"]), ("K1D", 1., &["P149"]), ("Kf", -1., &["P139", "P128"]), ("KfG", -1., &["P139", "P128"])];

    fn course(db: &Arc<Database>, line: &str, dir: f64) -> Arc<Course> {
        let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(db, line, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    }
    fn database() -> Arc<Database> {
        Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap()
    }
    /// All corners of the parts with a range of distances, the table's own.
    fn corners(model: &Model) -> Vec<Vector3> {
        let mut out = vec![];
        for draw in model.draws.iter().filter(|d| d.range.is_some()) {
            let Shape::Standard(g) = &draw.shape else { unreachable!() };
            for instance in &draw.instances {
                let m = instance.matrix();
                out.extend(g.vertices.iter().map(|v| *v.p().apply_matrix4(m)));
            }
        }
        out
    }
    fn pixels(kit: &Surfaces, key: Mat) -> Arc<Vec<u8>> {
        let material = kit.material(key);
        let Image::Canvas(c) = &material.map.as_ref().unwrap().image else { panic!("no picture") };
        c.pixels().unwrap()
    }

    #[test]
    fn only_the_photographed_directions_have_a_table() {
        for (line, dir, stops) in SITES {
            for stop in stops {
                assert!(Table::select(line, dir, stop).is_some(), "{line} {stop}");
                assert!(Table::select(line, -dir, stop).is_none(), "{line} {stop}");
            }
        }
        // Line 4 across the same platform, the turnback platform at
        // Cheongnyangni, and Daeseong-ri, whose direction is not known.
        for (line, dir, stop) in [("K4", 1., "443"), ("K1", 1., "P149"), ("Kf", -1., "K117"), ("Kf", -1., "P131"), ("Kf", 1., "P131")] {
            assert!(Table::select(line, dir, stop).is_none(), "{line} {stop}");
        }
    }

    /// Clear of the train, behind the panes of the screen doors, below the
    /// indicator, in front of its post, and in view of the driver.
    #[test]
    fn tables_stand_clear_and_in_view() {
        // The panes with their rubber reach this far from the edge, and the
        // shelf under the indicator begins at this height. See `station_doors`.
        const PANE: f64 = 0.17;
        const SHELF: f64 = 1.5195;
        let db = database();
        let kit = Surfaces::open();
        for (line, dir, stops) in SITES {
            let c = course(&db, line, dir);
            let mut seen = vec![];
            for st in &c.stations {
                let b = Batch::new(&c, &kit, "platform");
                assert!(Table::fit(&b, st, None).is_none());
                if Table::select(line, dir, &st.stop.code).is_none() {
                    continue;
                }
                let name = format!("{line} {}", st.stop.code);
                // Nothing before the indicator is up.
                assert!(Table::fit(&b, st, Some(Mat::LIGHT)).is_none(), "{name}");
                fit_stop_guide(&b, st, Mat::PAINT, Some((Mat::LIGHT, WHITE)));
                assert!(Bank::fit(&b, st, Some(Mat::LIGHT)).is_none(), "{name}: camera screens in the same place");
                let table = Table::fit(&b, st, Some(Mat::LIGHT)).unwrap_or_else(|| panic!("{name}: no table"));
                seen.push(table.stop);
                let model = b.finish();
                let train = &c.line.train;
                let cars = match table.kind {
                    Hooded => 10.,
                    Plain => 8.,
                };
                assert_eq!(train.count, cars, "{name}");

                let d = indicator_distance(&c, st) - table.kind.place()[0];
                let axis = c.frame(d);
                let side = st.side * c.layout_sign(d);
                // The platform is on the left in all the recordings.
                assert_eq!(side, -1., "{name}");
                let extent = c.length_of_car * 0.5;
                let mut body = train.width * 0.5;
                for step in -20..=20 {
                    let z = step as f64 * extent / 20.;
                    body = body.max(c.body_edge(c.shift(d, z), z, st.side, None));
                }
                let floor = axis.y + train.floor - 0.026;
                let points = corners(&model);
                assert!(!points.is_empty(), "{name}");
                let lateral = |q: &Vector3| axis.flat(-(q.x - axis.x) * axis.dz + (q.z - axis.z) * axis.dx) * side;
                let nearest = points.iter().map(lateral).fold(f64::INFINITY, f64::min);
                let top = points.iter().map(|q| q.y - floor).fold(f64::NEG_INFINITY, f64::max);
                println!("{name}: {:.3} m from the train, {:.3} m from the edge, {top:.3} m high", nearest - body, nearest - st.edge);
                assert!(nearest > body, "{name}: in the way of the train");
                assert!(nearest > st.edge + PANE, "{name}: in the screen doors");
                assert!(top < SHELF && top < INDICATOR_FOOT, "{name}: {top:.3} m high");

                let eye = crate::train::crew_window::korean_eye(train);
                for back in [0., 10., 20.] {
                    let at = c.frame(c.shift(st.d - back, c.half_train - train.length / 2. - eye.z));
                    let from = v3(at.x - at.dz * at.onto(eye.x), at.y + eye.y, at.z + at.dx * at.onto(eye.x));
                    // The indicator begins above everything of the table.
                    let slope = |q: &Vector3| (q.y - from.y) / (q.x - from.x).hypot(q.z - from.z);
                    let foot = {
                        let d = indicator_distance(&c, st);
                        let q = c.place(d, st.side * (st.edge + 0.222) * c.layout_sign(d), 0.);
                        v3(q.x, c.frame(d).y + train.floor - 0.026 + INDICATOR_FOOT, q.z)
                    };
                    let highest = points.iter().map(slope).fold(f64::NEG_INFINITY, f64::max);
                    assert!(highest < slope(&foot), "{name}: covers the indicator from {back} m");
                    let mut faces = 0;
                    for draw in model.draws.iter().filter(|d| model.signs.contains(&d.material)) {
                        for instance in &draw.instances {
                            faces += 1;
                            let m = instance.matrix();
                            let centre = *v3(0., 0., 0.).apply_matrix4(m);
                            let out = *v3(0., 0., 1.).apply_matrix4(m).sub(centre);
                            let ray = *centre.clone().sub(from);
                            let ahead = ray.x * at.dx + ray.z * at.dz;
                            let aside = js::abs(ray.z * at.dx - ray.x * at.dz);
                            let facing = -out.dot(ray) / (out.length() * ray.length());
                            println!("{name} from {back} m: {ahead:.2} m ahead, {aside:.2} m aside, facing {facing:.2}");
                            assert!(ahead > 1.5 && ahead < 30., "{name}: {ahead:.2} m ahead");
                            assert!(aside < ahead * 0.6, "{name}: {aside:.2} m aside at {ahead:.2} m");
                            assert!(facing > 0.7, "{name}: faces away, {facing:.2}");
                            // Above the desk and the rail of the panes.
                            assert!(js::abs(centre.y - from.y) < 0.6, "{name}: {:.2}", centre.y - from.y);
                        }
                    }
                    assert_eq!(faces, 2, "{name}: one face near and one far");
                }
                assert!(table.update(&kit, 0., 1.));
                for key in model.signs {
                    kit.drop_sign(key);
                }
            }
            seen.sort_unstable();
            let mut want = stops.to_vec();
            want.sort_unstable();
            assert_eq!(seen, want, "{line}");
        }
    }

    /// The post is 75 by 78 mm and stands square to the track.
    #[test]
    fn the_post_stays_behind_the_case() {
        for kind in [Hooded, Plain] {
            let reach = 0.039 * js::cos(TURN) + 0.0375 * js::sin(TURN);
            let [left, right] = [1., -1.].map(|turn| kind.post(turn));
            assert!(js::abs(left[0] + right[0]) < 1e-9 && left[1] == right[1]);
            let (front, back) = (left[1] + reach, -0.005 - kind.size()[2]);
            println!("{kind:?}: post {left:.3?}, {:.3} m behind", back - front);
            assert!(front < back, "{kind:?}: {front:.3} {back:.3}");
            // The arms reach into it.
            assert!(front > back - 0.025, "{kind:?}: {front:.3} {back:.3}");
        }
    }

    #[test]
    fn costs() {
        let b = crate::scene::storefronts::testing::batch();
        for (stop, line, dir) in [("P149", "K1S", 1.), ("P139", "Kf", -1.)] {
            let table = Table::select(line, dir, stop).unwrap();
            for (lod, most) in [(Lod::Near, 180), (Lod::Mid, 70)] {
                let one = Batch::new(&b.course, &b.kit, "prop");
                table.draw(&one, v3(0., 0., 0.), 0., 1., lod);
                let model = one.finish();
                let count: usize = model
                    .draws
                    .iter()
                    .map(|d| {
                        let Shape::Standard(g) = &d.shape else { unreachable!() };
                        g.triangles() * d.instances.len()
                    })
                    .sum();
                println!("{stop} {lod:?}: {count} triangles, {} draws", model.draws.len());
                assert!(count <= most, "{stop} {lod:?}: {count}");
                for key in model.signs {
                    b.kit.drop_sign(key);
                }
            }
        }
    }

    #[test]
    fn pictures_follow_their_own_doors() {
        let b = crate::scene::storefronts::testing::batch();
        let kit = b.kit.clone();
        let tables = [("K1S", 1., "P149"), ("Kf", -1., "P139"), ("Kf", -1., "P128")].map(|(l, d, s)| Table::select(l, d, s).unwrap());
        for table in tables {
            table.draw(&b, v3(0., 0., 0.), 0., 1., Lod::Near);
        }
        let model = b.finish();
        assert_eq!(model.signs.len(), 3);
        let keys = tables.map(|t| mat(&t.name()));
        let closed = keys.map(|k| pixels(&kit, k));
        for (i, table) in tables.into_iter().enumerate() {
            assert!(!table.update(&kit, 0., 0.));
            assert!(table.update(&kit, 0., 0.1));
            let open = pixels(&kit, keys[i]);
            assert!(!table.update(&kit, 0.1, 1.));
            assert!(!table.update(&kit, 1., 0.5));
            assert!(table.update(&kit, 0.5, 0.1));
            let last = pixels(&kit, keys[i]);
            assert!(last != closed[i] && open != last && open != closed[i]);
            for j in (0..3).filter(|&j| j != i) {
                assert!(pixels(&kit, keys[j]) == closed[j], "another table changed");
            }
            assert!(table.update(&kit, 0.1, 0.));
            assert!(pixels(&kit, keys[i]) == closed[i]);
        }
        for key in model.signs {
            kit.drop_sign(key);
        }
        // Nothing is left to change once the station is gone.
        assert!(!tables[0].update(&kit, 0., 1.));
    }
}
