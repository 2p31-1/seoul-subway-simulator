//! What is printed on the three triangles at each door of the Korail surface
//! stations, and of those of the Suin-Bundang and Gyeonggang lines below ground:
//! the car and the door on the middle one, and a seat for the elderly or a
//! wheelchair on the outer one towards the end of the car. Drawn after
//! close photographs of some 150 stations, among them Juan (10-1), Gaebong
//! (4-1), Oedae-ap (1-4), Sin-gil (2-4, 8-4), Guil and Hoeryong (10-4).
//! `platform_finish::doorway_marks` lays the triangles, below ground `korail_row`
//! of stations/fitout.rs. The faces keep inside
//! their outlines, so they cover no more of the studs than those do.
//! Metres. The triangles have the sizes of the app; on site they are about
//! 0.28 wide and 0.15 deep. The drawing on them is scaled by eye.
use super::{Batch, js};
use crate::canvas::{Align, Baseline, Cap, Font, LATIN, Pen, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::{Geometry, Has, Matrix4, Vector3, Vertex, v3};
use crate::material::{Mat, Material, mat};
use crate::model::Range;
use crate::scene::guro_yard::{guro_layout, guro_station};
use crate::scene::gyeongin_station::EXPRESS_STOPS;
use crate::scene::han::{han_layout, yongsan_aprons};
use crate::scene::korean_signs::is_korail;
use crate::scene::lane_station::on_map;
use crate::scene::road_doors::along_the_road;
use crate::scene::way::{gap_at, siding_at};
use crate::train::fleet::TrainSpec;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    Elderly,
    Wheelchair,
}

/// Width and depth of a triangle of `doorway_marks`.
const SPAN: f64 = 0.26;
const DEEP: f64 = 0.21;
/// Above the platform. The triangles lie at 0.021.
const HIGH: f64 = 0.025;
/// Pixels to the metre.
const FINE: f64 = 800.;
const GOLD: &str = "#dccb9f";

/// The cars and doors with a number in the picture, before the two seats.
const CARS: usize = 10;
const DOORS: usize = 4;
const COLUMNS: usize = 7;
const ROWS: usize = (CARS * DOORS + 2).div_ceil(COLUMNS);
/// Cars whose marks are one draw, and how far off they are seen from the
/// nearest of their doors.
const GROUP: usize = 2;
const SEEN: f64 = 80.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    /// Car and door from 0.
    Number(usize, usize),
    Sign(Seat),
}
impl Mark {
    /// Column and row in the picture.
    fn cell(self) -> [usize; 2] {
        let i = match self {
            Self::Number(car, door) => car * DOORS + door,
            Self::Sign(Seat::Elderly) => CARS * DOORS,
            Self::Sign(Seat::Wheelchair) => CARS * DOORS + 1,
        };
        [i % COLUMNS, i / COLUMNS]
    }
    /// The corners as shares of the cell, from the left and from below,
    /// counter-clockwise.
    fn corners(self) -> [[f64; 2]; 3] {
        match self {
            Self::Number(..) => [[0.5, 0.], [1., 1.], [0., 1.]],
            Self::Sign(_) => [[0., 0.], [1., 0.], [0.5, 1.]],
        }
    }
    fn paint(self, p: &Pen) {
        let [column, row] = self.cell();
        let (w, h) = (SPAN * FINE, DEEP * FINE);
        let (x, y) = (column as f64 * w, row as f64 * h);
        // The rim is what the triangle leaves of the ground of the picture.
        let up = matches!(self, Self::Sign(_));
        let (base, tip, k) = if up { (y + h - 4., y + 4.8, "#1f6fb0") } else { (y + 4., y + h - 4.8, "#1e1f22") };
        p.set_fill_style(css(k));
        p.begin_path();
        p.move_to(x + 7.6, base);
        p.line_to(x + w - 7.6, base);
        p.line_to(x + w / 2., tip);
        p.close_path();
        p.fill();
        match self {
            Self::Number(car, door) => {
                p.set_fill_style(css(GOLD));
                p.set_text_align(Align::Center);
                p.set_text_baseline(Baseline::Middle);
                p.set_font(Font::new(LATIN, 800, 0.066 * FINE));
                p.fill_text(&format!("{}-{}", car + 1, door + 1), x + w / 2., y + 0.052 * FINE, 0.14 * FINE);
            }
            Self::Sign(seat) => seat.paint(p, [x + w / 2., y + h]),
        }
    }
    /// Lays the mark in `g`, its middle at `at` and the top of what is written
    /// away from the reader at `yaw`, as `Frame::pad` has it.
    fn lay(self, g: &mut Geometry, at: [f64; 3], yaw: f64) {
        let (s, c) = js::sin_cos(yaw);
        let cell = self.cell().map(|v| v as f64);
        let first = g.vertices.len() as u32;
        for [u, v] in self.corners() {
            let (x, z) = ((u - 0.5) * SPAN, (0.5 - v) * DEEP);
            let p = [at[0] + c * x + s * z, at[1], at[2] - s * x + c * z];
            let uv = [(cell[0] + u) / COLUMNS as f64, 1. - (cell[1] + 1. - v) / ROWS as f64];
            g.vertices.push(Vertex::at(p, uv).with_normal([0., 1., 0.]));
        }
        g.indices.extend([first, first + 1, first + 2]);
    }
}
/// Every number and both seats on one picture, whose ground is the rim.
fn picture(b: &Batch) -> Mat {
    const NAME: &str = "kr-door-marks";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let size = [COLUMNS as f64 * SPAN, ROWS as f64 * DEEP].map(|v| js::round(v * FINE));
        let map = canvas_map(size[0], size[1], |p, w, h| {
            p.set_fill_style(css(GOLD));
            p.fill_rect(0., 0., w, h);
            let numbers = (0..CARS * DOORS).map(|i| Mark::Number(i / DOORS, i % DOORS));
            for mark in numbers.chain([Seat::Elderly, Seat::Wheelchair].map(Mark::Sign)) {
                mark.paint(p);
            }
        });
        // Lit like the triangles below, or the marks glow at night. By day the gold
        // comes out near #c9bf9d in the sun and #a79f7f in the shade, computed.
        let color = crate::geom::rgb(0.9, 0.9, 0.9);
        b.kit.set(NAME, Material { map: Some(Arc::new(map)), color, roughness: 0.64, ..Material::standard() });
    }
    b.own_sign(key);
    key
}
impl Seat {
    /// `foot` is the middle of the base in the picture.
    fn paint(self, p: &Pen, foot: [f64; 2]) {
        // Metres from the middle of the base, upwards.
        let at = |[x, y]: [f64; 2]| [foot[0] + x * FINE, foot[1] - y * FINE];
        p.set_fill_style(css(GOLD));
        p.set_stroke_style(css(GOLD));
        p.set_line_cap(Cap::Round);
        let line = |wide: f64, points: &[[f64; 2]]| {
            p.set_line_width(wide * FINE);
            p.begin_path();
            for (i, &q) in points.iter().enumerate() {
                let [x, y] = at(q);
                if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
            }
            p.stroke();
        };
        let head = |q: [f64; 2]| {
            let [x, y] = at(q);
            p.begin_path();
            p.arc(x, y, 0.0135 * FINE, 0., 2. * js::PI);
            p.fill();
        };
        match self {
            Seat::Elderly => {
                head([-0.004, 0.137]);
                line(0.024, &[[0.004, 0.106], [0.016, 0.062]]);
                line(0.016, &[[0.010, 0.056], [-0.024, 0.056], [-0.031, 0.021]]);
                // The bench and its back, then the stick.
                line(0.022, &[[0.008, 0.029], [0.042, 0.029]]);
                line(0.012, &[[0.047, 0.029], [0.043, 0.083]]);
                line(0.006, &[[-0.036, 0.084], [-0.043, 0.090], [-0.049, 0.084], [-0.058, 0.019]]);
            }
            Seat::Wheelchair => {
                head([-0.008, 0.135]);
                line(0.014, &[[-0.008, 0.108], [-0.004, 0.071], [0.027, 0.071], [0.041, 0.032], [0.053, 0.036]]);
                line(0.009, &[[-0.004, 0.090], [0.022, 0.090]]);
                let [x, y] = at([-0.002, 0.050]);
                p.set_line_width(0.008 * FINE);
                p.begin_path();
                p.arc(x, y, 0.034 * FINE, 0.12 * js::PI, 1.30 * js::PI);
                p.stroke();
            }
        }
    }
}

/// The printed outer triangle at door `j` of car `i`, both from the front of
/// the train: 1 for the one ahead, -1 for the one behind. It lies towards the
/// next car, never at a cab. Nearly every one in the photographs is at the
/// first or the last door of a car; the wheelchair is mostly at 1-4.
fn seat_at(i: usize, j: usize, cars: usize, doors: usize) -> Option<(f64, Seat)> {
    if j == 0 && i > 0 {
        Some((1., Seat::Elderly))
    } else if j + 1 == doors && i + 1 < cars {
        Some((-1., if i == 0 { Seat::Wheelchair } else { Seat::Elderly }))
    } else {
        None
    }
}
/// Both outer triangles at door `j` of car `i` in the underground stations of the
/// Seohae Line, as `seat_at` has them. At 1-4 both are blue: Sosaeul, Siheung Daeya,
/// Sinhyeon, Siheung City Hall, Dalmi and Siu (36783, 36778, 36768, 36759, 36743,
/// 36726). The left one, towards car 2, has the wheelchair (36759, 36778); the other
/// shows somebody seated (36743). Plain at 4-2 (36774) and in the second car (36736).
/// No photograph shows the first and last doors of the other cars, so those stay plain.
fn seohae_seats(i: usize, j: usize) -> Vec<(f64, Seat)> {
    if (i, j) == (0, 3) { vec![(-1., Seat::Wheelchair), (1., Seat::Elderly)] } else { vec![] }
}
/// Osan University was photographed with plain triangles at such a door (4-1).
/// So was Chowol (1-4), the only one of the Gyeonggang Line. Its other stations
/// are est.
fn plain(route: &str, code: &str) -> bool {
    route == "Kh" || code == "P159"
}
/// `platform_sites` numbers the doors at this face, by the train and the
/// platform it has there (`Bank::select`). The other faces of these stations,
/// such as those of the local trains at Sindorim, are left to this file.
fn numbered(route: &str, code: &str, dir: f64, platform: Option<&str>) -> bool {
    let [down, up] = match (route, code) {
        ("K1" | "K1S" | "K1D" | "K1G", "140") => ["4", "3"],
        ("K1S" | "K1G", "139") => ["5", "5"],
        ("K1S" | "K1D" | "K1G", "P142") => ["2", "1"],
        ("K1S" | "K1D" | "K1G", "P143") => ["1", "2"],
        ("K1S" | "K1D" | "K1G", "P144") => ["1", "4"],
        ("K1" | "K1D" | "K1S" | "KfG", "119") => ["2", "1"],
        ("Kc" | "KcS", "K323" | "K325") | ("Ki", "S08" | "S10") => ["1", "2"],
        ("Kc" | "KcS", "K326") | ("Ki", "S07") => ["3", "4"],
        ("K4", "453") | ("Kd", "K255") => ["3", "1"],
        ("K4", "450" | "451" | "452" | "454" | "455") | ("Kd", "K252" | "K253" | "K254" | "K256" | "K257") => ["2", "1"],
        _ => return false,
    };
    platform == Some(if dir > 0. { down } else { up })
}
fn numbered_for(c: &Course, st: &Platform) -> bool {
    numbered(&c.line.code, &st.stop.code, c.dir, st.platform.as_deref())
}
/// The strip along a platform that holds the triangles: its sides from the
/// edge, and the outer triangles from the axis of the door.
#[derive(Clone, Copy)]
pub(crate) struct Strip {
    near: f64,
    far: f64,
    beside: f64,
}
impl Strip {
    /// The studs of `doorway_marks`. `padded` as in `Core`.
    pub(crate) fn surface(padded: bool, beside: f64) -> Self {
        let (near, far) = if padded { (0.45, 0.754) } else { (0.488, 0.792) };
        Self { near, far, beside }
    }
    /// The row of `korail_row` in stations/fitout.rs, or as wide a strip of the
    /// stone `behind` it, with the triangles at its `wings`.
    pub(crate) fn underground(fit: &crate::scene::stations::fitout::Fit) -> Self {
        let near = if fit.behind { 0.754 } else { 0.45 };
        Self { near, far: near + 0.304, beside: fit.wings[0] }
    }
    /// Middle of the number and of the seats from the edge, then of the seats
    /// from the axis of the door.
    fn places(self) -> [f64; 3] {
        [self.near + DEEP / 2., self.far - DEEP / 2., self.beside]
    }
}

/// Where `p` lies in the layout of `c`: the distance, looked for from `near`,
/// and the lateral place.
fn seen(c: &Course, near: f64, p: [f64; 2]) -> [f64; 2] {
    let mut d = near;
    for _ in 0..8 {
        let q = c.frame(d);
        d += (p[0] - q.x) * q.dx + (p[1] - q.z) * q.dz;
    }
    let q = c.frame(d);
    [d, q.flat((p[1] - q.z) * q.dx - (p[0] - q.x) * q.dz) * c.layout_sign(d)]
}
/// The doors of a train as the model of the station has them. The triangles
/// follow its course and its stop, which are not always those of the train.
struct Doorways<'a> {
    model: &'a Course,
    /// The edge of the platform and the side of the platform there.
    x: f64,
    s: f64,
    /// 1 if the train runs with the distances of the model, else -1.
    way: f64,
    /// By car and door from the front of the train. `None` where the triangles
    /// lie elsewhere than its doors.
    at: Vec<Vec<Option<f64>>>,
}
/// An edge of the model where the expresses of the Gyeongin Line stop.
#[derive(Clone, Copy, Debug)]
struct Side {
    /// `x`, `s` and `way` as in `Doorways`.
    x: f64,
    s: f64,
    way: f64,
}
/// Both edges of the expresses, for a course that knows no other trains. On the
/// shared map they come with courses of their own (`lane_station::expresses`).
/// The screen doors there are those of the model, so its stop is the place of
/// the triangles. Sindorim has other numbers (`numbered`), and the pads of
/// Yeongdeungpo are left out by the station.
fn express_sides(c: &Course, st: &Platform) -> Vec<Side> {
    if c.line.shared || !matches!(&*c.line.code, "K1" | "K1S" | "K1D") {
        return vec![];
    }
    let (dir, e) = (c.dir, st.edge);
    // The edge of the train out of Seoul, then that of the train in.
    let pair = |[out, back]: [[f64; 2]; 2]| {
        let side = |[x, s]: [f64; 2], way: f64| Side { x, s, way };
        vec![side(out, dir), side(back, -dir)]
    };
    match &*st.stop.code {
        "135" => {
            // Platforms 3 and 4, on two islands.
            if han_layout(c, st.d).is_none() {
                return vec![];
            }
            let [first, second, _] = yongsan_aprons(c, st);
            let [out, back] = if dir > 0. { [first.right, second.left] } else { [first.left, second.right] };
            pair([[out, -dir], [back, dir]])
        }
        "136" => {
            let Some(han) = han_layout(c, st.d) else { return vec![] };
            pair([0, 1].map(|i| [han.positions[i] - dir * e, -dir]))
        }
        "141" => {
            // Platforms 8 and 6.
            let Some(guro) = guro_station(c).and_then(|d| guro_layout(c, d)) else { return vec![] };
            pair([7, 5].map(|i| [guro.positions[i] - dir * e, -dir]))
        }
        code if EXPRESS_STOPS.contains(&code) && st.layout.as_deref() == Some("twin") => {
            // The inner road of the player's own direction, then that of the other.
            let road = if st.siding.as_deref() == Some("inner") { 0. } else { siding_at(c, st.d) };
            let far = gap_at(c, st.d) - road;
            vec![Side { x: road - e, s: -1., way: 1. }, Side { x: far + e, s: 1., way: -1. }]
        }
        _ => vec![],
    }
}
impl<'a> Doorways<'a> {
    /// The doors of the model at another of its edges.
    fn beside(model: &'a Course, stop: &Platform, Side { x, s, way }: Side) -> Self {
        let train = &model.line.train;
        let car = |i: usize| -> Vec<Option<f64>> {
            let centre = model.car(stop.d, i as f64);
            train.doors.iter().map(|dz| Some(model.shift(centre, -dz))).collect()
        };
        let mut at: Vec<_> = (0..train.count as usize).map(car).collect();
        if way < 0. {
            at.reverse();
            at.iter_mut().for_each(|car| car.reverse());
        }
        Self { model, x, s, way, at }
    }
    /// `stop` is the platform of `model` here. `None` for a road at a level of
    /// its own.
    fn of(model: &'a Course, stop: &Platform, c: &Course, st: &Platform) -> Option<Self> {
        // Another call than that of the model, not a rounding of the same one.
        const APART: f64 = 1.;
        let ground = |d: f64, x: f64| {
            let p = c.place(d, x * c.layout_sign(d), 0.);
            [p.x, p.z]
        };
        let [middle, road] = seen(model, stop.d, ground(st.d, 0.));
        let [_, mut x] = seen(model, stop.d, ground(st.d, st.side * st.edge));
        let s = js::sign(x - road);
        let (p, q) = (c.frame(st.d), model.frame(middle));
        if js::abs(p.y - q.y) > 0.05 {
            return None;
        }
        let way = js::sign(p.dx * q.dx + p.dz * q.dz);
        // `Core::platform_doors` draws these two edges, the rest from the roads.
        let gap = gap_at(model, stop.d);
        for (edge, side) in [(stop.side * stop.edge, stop.side), (gap - stop.side * stop.edge, -stop.side)] {
            if side == s && js::abs(edge - x) < 0.3 {
                x = edge;
            }
        }
        // Past the middle it takes the lengths of the opposite rails.
        let pair = if matches!(stop.siding.as_deref(), Some("outer" | "middle" | "beside")) { siding_at(model, stop.d) } else { gap };
        let far = x > pair / 2.;
        let train = &c.line.train;
        let cars = train.count as usize;
        let mut doors = vec![];
        for i in 0..cars {
            let centre = if far { model.car_beside(stop.d, i as f64) } else { model.car(stop.d, i as f64) };
            doors.extend(train.doors.iter().map(|dz| if far { model.shift_beside(centre, -dz) } else { model.shift(centre, -dz) }));
        }
        // The other roads of Line 1 have lengths of their own.
        if let Some(own) = along_the_road(model, stop, x, s) {
            doors = own;
        }
        let find = |d: f64| {
            let [near, _] = seen(model, stop.d + way * (d - st.d), ground(d, st.side * st.edge));
            let best = doors.iter().copied().min_by(|a, b| js::abs(a - near).total_cmp(&js::abs(b - near)))?;
            (js::abs(best - near) < APART).then_some(best)
        };
        let car = |i: usize| -> Vec<Option<f64>> {
            let centre = c.car(st.d, i as f64);
            train.doors.iter().map(|dz| find(c.shift(centre, -dz))).collect()
        };
        Some(Self { model, x, s, way, at: (0..cars).map(car).collect() })
    }
    /// A place `out` metres in from the edge, and the yaw there of what is read
    /// from the platform.
    fn spot(&self, d: f64, out: f64, y: f64) -> (Vector3, f64) {
        let sign = self.model.layout_sign(d);
        let p = self.model.place(d, (self.x + self.s * out) * sign, y);
        (v3(p.x, p.y, p.z), p.yaw + self.s * sign * js::PI / 2.)
    }
}

/// One draw for `marks`. Its corners are measured from the first of them, for
/// single precision is too coarse for places on the map.
fn lay(b: &Batch, marks: &[(Mark, Vector3, f64)]) {
    #[cfg(test)]
    if super::BARE.get() {
        return;
    }
    let (Some(&(_, a, _)), Some(&(_, z, _))) = (marks.first(), marks.last()) else { return };
    let mut g = Geometry { has: Has { normal: true, uv: true, color: false }, ..Geometry::default() };
    for &(mark, p, yaw) in marks {
        mark.lay(&mut g, [p.x - a.x, p.y - a.y, p.z - a.z], yaw);
    }
    let part = Batch::new(&b.course, &b.kit, "Door marks");
    let mut at = Matrix4::new();
    at.set_position(a.x, a.y, a.z);
    part.add(&Arc::new(g.bound()), picture(&part), &at, 0xffffff);
    let mut model = part.finish();
    let center = v3((a.x + z.x) / 2., (a.y + z.y) / 2., (a.z + z.z) / 2.);
    for draw in &mut model.draws {
        draw.range = Some(Range { center, near: 0., far: SEEN + a.distance_to(z) / 2., hysteresis: 0. });
    }
    b.append(model);
}

/// `heads` are the trains that stop here with their own courses, the one at
/// the player's platform first. `home` is the train of the model, whose doors
/// have the triangles, on `strip`. A door that another train has marked is left
/// alone, whichever of them the player drives. Car 1 leads both
/// ways: some 50 photographs show the seat of a door and, above the same door,
/// the arrow to the next station (Lines 1 and 4, Gyeongui-Jungang, Gyeongchun
/// and Suin-Bundang both ways). On the Seohae Line that is seen towards Wonsi
/// only, the other way is est.
pub(crate) fn fit(heads: &[(&Batch, &Platform)], home: &TrainSpec, strip: Strip) {
    let Some(&(first, stop)) = heads.first() else { return };
    let stand = on_map(&first.course, stop).filter(|_| !first.part);
    let (model, stop): (&Course, &Platform) = stand.as_ref().map_or((&*first.course, stop), |s| (&*s.home.course, &s.st));
    let mut heads = heads.to_vec();
    // A face that has its numbers from `platform_sites` keeps those.
    heads.sort_by(|(a, p), (b, q)| {
        let (a, b) = (&*a.course, &*b.course);
        let known = numbered_for(b, q).cmp(&numbered_for(a, p));
        known.then_with(|| a.line.code.cmp(&b.line.code)).then(b.dir.total_cmp(&a.dir))
    });
    let sides = if first.part { vec![] } else { express_sides(model, stop) };
    let heads = heads.into_iter().map(|(b, st)| (b, st, None));
    // The other edges come last, so that a train keeps the doors of its own.
    let heads = heads.chain(sides.into_iter().map(|side| (first, stop, Some(side))));
    let mut taken: Vec<Vector3> = vec![];
    for (b, st, side) in heads {
        let c = &*b.course;
        let train = &c.line.train;
        let code = &*st.stop.code;
        let same = train.count == home.count && train.length == home.length && train.doors == home.doors;
        let passes = st.absent || st.siding.as_deref() == Some("bypass");
        if !same || passes || train.doors.len() != 4 || !is_korail(&c.line, code, st.outside) {
            continue;
        }
        let row = match side {
            Some(side) => Some(Doorways::beside(model, stop, side)),
            None => Doorways::of(model, stop, c, st),
        };
        let Some(row) = row else { continue };
        let floor = train.floor - 0.026;
        let [number, seat, beside] = strip.places();
        let numbers = !numbered_for(c, st);
        let mut mine = vec![];
        for (k, cars) in row.at.chunks(GROUP).enumerate() {
            let mut marks = vec![];
            for (n, car) in cars.iter().enumerate() {
                let i = k * GROUP + n;
                for (j, d) in car.iter().enumerate() {
                    let Some(d) = *d else { continue };
                    let (p, yaw) = row.spot(d, number, floor + HIGH);
                    if taken.iter().any(|q| q.distance_to(p) < 1.5) {
                        continue;
                    }
                    mine.push(p);
                    if numbers {
                        marks.push((Mark::Number(i, j), p, yaw));
                    }
                    let seats = if &*c.line.code == "Ki" && !st.outside {
                        seohae_seats(i, j)
                    } else {
                        seat_at(i, j, row.at.len(), train.doors.len()).filter(|_| !plain(&c.line.code, code)).into_iter().collect()
                    };
                    for (o, kind) in seats {
                        let (p, yaw) = row.spot(d + o * row.way * beside, seat, floor + HIGH);
                        marks.push((Mark::Sign(kind), p, yaw));
                    }
                }
            }
            lay(b, &marks);
        }
        taken.append(&mut mine);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stations::bundang::bundang;
    use crate::scene::stations::fitout::{FIT, Fit};
    use crate::scene::stations::gyeonggang::gyeonggang;
    use crate::scene::storefronts::testing::batch;
    use crate::train::fleet::get_train_spec;

    /// Doors read off the photographs: Juan 10-1, Gaebong 4-1, Oedae-ap 1-4,
    /// Sin-gil 8-4, and plain ones at Guil 10-4, Incheon 1-1 and Bupyeong 4-2.
    #[test]
    fn seats_lie_towards_the_next_car() {
        let at = |car: usize, door: usize| seat_at(car - 1, door - 1, 10, 4);
        assert_eq!(at(10, 1), Some((1., Seat::Elderly)));
        assert_eq!(at(4, 1), Some((1., Seat::Elderly)));
        assert_eq!(at(1, 4), Some((-1., Seat::Wheelchair)));
        assert_eq!(at(8, 4), Some((-1., Seat::Elderly)));
        for (car, door) in [(10, 4), (1, 1), (4, 2), (6, 3)] {
            assert_eq!(at(car, door), None);
        }
    }
    #[test]
    fn only_one_door_of_the_seohae_line_has_seats() {
        for i in 0..4 {
            for j in 0..4 {
                assert_eq!(seohae_seats(i, j).len(), if (i, j) == (0, 3) { 2 } else { 0 }, "{}-{}", i + 1, j + 1);
            }
        }
    }
    /// The first door of the table is the one nearest the front.
    #[test]
    fn doors_count_from_the_front() {
        let train = get_train_spec("K1", None);
        assert_eq!(train.doors.len(), 4);
        assert!(train.doors.windows(2).all(|w| w[0] < w[1]));
    }
    /// The faces stay on the row of studs and clear of each other.
    #[test]
    fn faces_keep_inside_the_triangles() {
        let surface = [(false, 0.6), (true, 0.6), (false, 0.75)].map(|(padded, out)| Strip::surface(padded, out));
        for strip in surface.into_iter().chain(["K215", "K218", "K246", "K272"].map(|code| Strip::underground(&bundang(code).unwrap()))) {
            let [number, seat, beside] = strip.places();
            for x in [number, seat] {
                assert!(x - DEEP / 2. > strip.near - 1e-9 && x + DEEP / 2. < strip.far + 1e-9);
            }
            assert!(beside > SPAN);
        }
    }
    /// Where the triangles lie on the stone, the marks start behind the studs.
    #[test]
    fn marks_below_ground_follow_the_triangles() {
        for (route, code, behind) in [
            ("Kd", "K215", true),
            ("Kd", "K216", true),
            ("Kd", "K217", true),
            ("Kd", "K220", true),
            ("Kd", "K227", true),
            ("Kd", "K228", true),
            ("Kd", "K218", false),
            ("Kd", "K231", false),
            ("Kh", "K414", false),
        ] {
            let fit = if route == "Kd" { bundang(code) } else { gyeonggang(code) };
            assert_eq!(fit.unwrap().behind, behind, "{route} {code}");
        }
        for (code, wing) in [("K213", 0.75), ("K218", 0.6), ("K246", 0.9), ("K247", 0.9), ("K272", 0.75)] {
            let fit = bundang(code).unwrap();
            let [.., beside] = Strip::underground(&fit).places();
            assert_eq!(beside, wing, "{code}");
            assert!(beside + SPAN / 2. < fit.wings[1], "{code}");
        }
        let [[a, b, _], [p, q, _]] = [false, true].map(|behind| Strip::underground(&Fit { behind, ..FIT }).places());
        assert!(js::abs(p - a - 0.304) < 1e-9 && js::abs(q - b - 0.304) < 1e-9);
        assert!(plain("Kh", "K414") && plain("K1S", "P159") && !plain("Kd", "K215"));
    }
    /// The local trains at Sindorim and those of the Suin Line at Ansan have platforms
    /// that `platform_sites` leaves out.
    #[test]
    fn numbers_are_left_out_by_face() {
        for (route, code, dir, platform, known) in [
            ("K1", "140", 1., "4", true),
            ("K1", "140", -1., "3", true),
            ("K1", "140", 1., "2", false),
            ("K1S", "140", -1., "1", false),
            ("K1S", "P144", 1., "1", true),
            ("K1S", "P144", 1., "2", false),
            ("K1S", "P144", -1., "4", true),
            ("Kc", "K326", -1., "4", true),
            ("KcN", "K326", -1., "4", false),
            ("K4", "453", -1., "1", true),
            ("Kd", "K255", 1., "2", false),
            ("K1", "156", 1., "4", false),
        ] {
            assert_eq!(numbered(route, code, dir, Some(platform)), known, "{route} {code} {dir} {platform}");
            assert!(!numbered(route, code, dir, None));
        }
    }
    /// How far the doors of each train lie from the triangles of the model,
    /// and the trains that get no marks there.
    #[test]
    fn marks_lie_on_the_triangles() {
        use crate::scene::lane_station::{facing, guests};
        use crate::seoul::network::{Database, departure, seoul_network};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (mut trains, mut own, mut marked) = (0, 0, 0);
        for line in seoul_network(&db).iter().filter(|l| l.code.starts_with('K')) {
            for dir in [1., -1.] {
                let start = if dir > 0. || line.code == "K2" { 0 } else { line.stops.len() - 1 };
                let (plan, tracks) = departure(&db, &line.code, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                for st in c.stations.iter().filter(|st| !st.absent && is_korail(&c.line, &st.stop.code, st.outside)) {
                    let stand = on_map(&c, st);
                    let (model, stop): (&Course, &Platform) = stand.as_ref().map_or((&*c, st), |s| (&*s.home.course, &s.st));
                    let mut heads = vec![(c.clone(), st.clone())];
                    heads.extend(facing(&c, st));
                    heads.extend(guests(&c, st));
                    for (train, at) in heads {
                        let (spec, home) = (&train.line.train, &model.line.train);
                        let passes = at.absent || at.siding.as_deref() == Some("bypass");
                        if passes || spec.count != home.count || spec.length != home.length || spec.doors != home.doors {
                            continue;
                        }
                        trains += 1;
                        let name = format!("{} {dir:+} {} {}: {} {:+}", c.line.code, at.stop.code, at.stop.name, train.line.code, train.dir);
                        let Some(row) = Doorways::of(model, stop, &train, &at) else {
                            println!("{name}, another level");
                            continue;
                        };
                        let (mut off, mut lost) = (0., 0);
                        for (i, car) in row.at.iter().enumerate() {
                            for (d, dz) in car.iter().zip(&spec.doors) {
                                let Some(d) = *d else {
                                    lost += 1;
                                    continue;
                                };
                                marked += 1;
                                let q = train.shift(train.car(at.d, i as f64), -dz);
                                let q = train.place(q, at.side * at.edge * train.layout_sign(q), 0.);
                                let (p, _) = row.spot(d, 0., 0.);
                                off = js::max(off, js::hypot(&[p.x - q.x, p.z - q.z]));
                            }
                        }
                        if lost > 0 || off > 0.03 {
                            println!("{name}, off by {off:.3} m, {lost} doors without marks");
                        }
                        // The train that the model is built on.
                        if std::ptr::eq(&*train, model) {
                            own += 1;
                            assert!(lost == 0 && off < 0.03, "{name} {off} {lost}");
                        }
                    }
                }
            }
        }
        println!("{trains} trains, {own} of them on the course of the model, {marked} doors");
        assert!(own > 0 && marked > 0);
    }
    /// Both ways the numbers of the expresses lie at an edge with screen doors,
    /// clear of those of the player's train and of each other, and car 1 is at
    /// the same end from either direction.
    #[test]
    fn expresses_are_numbered_beside_the_local_trains() {
        use crate::scene::guro_station::guro_aprons;
        use crate::scene::gyeongin_station::gyeongin_aprons;
        use crate::scene::open_station::noryangjin_aprons;
        use crate::seoul::network::{Database, departure, seoul_network};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        // The edges with doors, as `Core::platform_doors` takes them.
        let edges = |c: &Course, st: &Platform| -> Vec<[f64; 2]> {
            let gyeongin = || gyeongin_aprons(st, gap_at(c, st.d), siding_at(c, st.d)).map(|p| [p.left, p.right, p.fence]).to_vec();
            let aprons = match &*st.stop.code {
                "135" => yongsan_aprons(c, st).map(|p| [p.left, p.right, p.fence]).to_vec(),
                "136" => noryangjin_aprons(c, st).iter().map(|p| [p.left, p.right, p.fence]).collect(),
                "141" => guro_aprons(c, st).iter().map(|p| [p.left, p.right, p.fence]).collect(),
                _ => gyeongin(),
            };
            let faces = |[left, right, fence]: [f64; 3]| [(fence != -1.).then_some([left, 1.]), (fence != 1.).then_some([right, -1.])];
            aprons.into_iter().flat_map(faces).flatten().collect()
        };
        for line in seoul_network(&db).iter().filter(|l| ["K1", "K1S"].contains(&&*l.code)) {
            // By station: the first and the last car out, then those in.
            let mut ends: Vec<(String, [[Vector3; 2]; 2])> = vec![];
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
                let (plan, tracks) = departure(&db, &line.code, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                if c.line.shared {
                    assert!(c.stations.iter().all(|st| express_sides(&c, st).is_empty()));
                    continue;
                }
                let mut found = 0;
                for st in c.stations.iter().filter(|st| !st.absent) {
                    let code = &*st.stop.code;
                    let name = format!("{} {dir:+} {code} {}", line.code, st.stop.name);
                    let sides = express_sides(&c, st);
                    let stops = matches!(code, "135" | "136" | "141") || EXPRESS_STOPS.contains(&code);
                    assert_eq!(sides.len(), if stops { 2 } else { 0 }, "{name}");
                    if !stops {
                        continue;
                    }
                    found += 1;
                    let edges = edges(&c, st);
                    for side in &sides {
                        assert!(edges.iter().any(|[x, s]| js::abs(x - side.x) < 0.01 && *s == side.s), "{name} {side:?} {edges:?}");
                    }
                    assert_eq!(sides[0].way, -sides[1].way, "{name}");
                    let [number, ..] = Strip::surface(false, 0.6).places();
                    let own = Doorways::of(&c, st, &c, st).unwrap();
                    let rows = std::iter::once(own).chain(sides.iter().map(|side| Doorways::beside(&c, st, *side)));
                    let rows: Vec<Vec<Vector3>> =
                        rows.map(|row| row.at.iter().flatten().map(|d| row.spot(d.unwrap(), number, 0.).0).collect()).collect();
                    let all: Vec<Vector3> = rows.iter().flatten().copied().collect();
                    assert_eq!(all.len(), 3 * CARS * DOORS, "{name}");
                    for (i, p) in all.iter().enumerate() {
                        assert!(all[..i].iter().all(|q| q.distance_to(*p) > 1.5), "{name} {i}");
                    }
                    let end = |way: f64| {
                        let row = &rows[1 + sides.iter().position(|side| side.way == way * dir).unwrap()];
                        [row[0], row[row.len() - 1]]
                    };
                    let here = [end(1.), end(-1.)];
                    match ends.iter().find(|(at, _)| at == code) {
                        None => ends.push((code.into(), here)),
                        Some((_, there)) => {
                            for (p, q) in here.iter().zip(there) {
                                assert!(p[0].distance_to(q[0]) < p[0].distance_to(q[1]), "{name} runs the other way");
                            }
                        }
                    }
                }
                assert_eq!(found, if line.code == "K1" { 12 } else { 3 }, "{} {dir:+}", line.code);
            }
        }
    }
    #[test]
    fn the_picture_is_painted_once() {
        let b = batch();
        let key = picture(&b);
        assert!(b.kit.has(key) && picture(&b) == key);
    }
    /// Every mark has a cell of its own, and faces up. What is written has its
    /// top towards the track, which is -Z where the yaw is 0.
    #[test]
    fn marks_lie_flat_and_upright() {
        let mut marks: Vec<_> = (0..CARS * DOORS).map(|i| Mark::Number(i / DOORS, i % DOORS)).collect();
        marks.extend([Mark::Sign(Seat::Elderly), Mark::Sign(Seat::Wheelchair)]);
        let mut cells: Vec<_> = marks.iter().map(|m| m.cell()).collect();
        assert!(cells.iter().all(|c| c[0] < COLUMNS && c[1] < ROWS));
        cells.sort();
        cells.dedup();
        assert_eq!(cells.len(), marks.len());
        for mark in [marks[0], marks[41]] {
            let mut g = Geometry::default();
            mark.lay(&mut g, [0.; 3], 0.);
            let [a, b, c] = [0, 1, 2].map(|k| g.vertices[g.indices[k] as usize]);
            let edge = |v: Vertex| [0, 2].map(|k| v.position[k] - a.position[k]);
            let (p, q) = (edge(b), edge(c));
            assert!(p[1] * q[0] - p[0] * q[1] > 0.);
            // Up in the picture is away from the reader, right is right.
            for v in [b, c] {
                assert!((v.uv[1] - a.uv[1]) * (v.position[2] - a.position[2]) <= 0.);
                assert!((v.uv[0] - a.uv[0]) * (v.position[0] - a.position[0]) >= 0.);
            }
        }
    }
    /// Ten cars are five draws of twelve triangles, but for the ends.
    #[test]
    fn a_group_is_one_draw() {
        let b = batch();
        let row = |i: usize| (Mark::Number(i / 4, i % 4), v3(i as f64 * 5., 1., 0.), 0.);
        lay(&b, &(0..8).map(row).collect::<Vec<_>>());
        lay(&b, &[]);
        let model = b.finish();
        assert_eq!(model.draws.len(), 1);
        let range = model.draws[0].range.unwrap();
        assert!((range.center.x - 17.5).abs() < 1e-9 && (range.far - 97.5).abs() < 1e-9);
    }
}
