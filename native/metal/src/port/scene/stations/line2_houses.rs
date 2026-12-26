//! Street sides of the elevated Line 2 stations: the brick houses under the
//! platforms of Gangbyeon and Jamsillaru and the metal shell of Sindaebang.
//! Which bay is brick, open or a door was read from photographs of the
//! streets; the list is in docs/seoul-line2-streets.md. Sizes are estimates
//! in metres. `h` is measured from the street, everything else from the rail.
use super::line2_finish::LINE_TWO_HALL;
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::course::Platform;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use crate::scene::rail_ground::rail_street;
use crate::scene::verge::verge_land;
use crate::scene::wayside::cross_section;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
enum Canopy {
    /// Red and black glass on steel ribs, Gangbyeon 4.
    Mosaic,
    /// Green glass hung from white rods.
    Green,
    /// Grey slab on a round column.
    Slab,
}
struct House {
    /// Slabs in front of it. At Gangbyeon the road brings its own.
    paved: bool,
    column: u32,
    /// Width of a column along the platform.
    wide: f64,
    brick: u32,
    band: u32,
    /// Height of the sill of the openings above the brick.
    sill: f64,
    /// Steps up to the doors.
    steps: f64,
    canopy: Canopy,
    /// Bays in the outbound direction, left and right of the tracks: `c`
    /// closed, `o` open above the sill, `g` dark window grid, `w` small
    /// window, `s` shutter, `d` door, a digit the door of that exit.
    bays: [&'static str; 2],
    /// Enclosed stairs along the wall: map side, top and bottom.
    stairs: Option<(f64, f64, f64)>,
}
/// #28670, #23589, #28300, #28302 and #49731-49743. The doors follow OSM nodes
/// 3404864811 to 3404864814: exits 1 and 4 in the middle of the station, 2 and 3
/// some 70 m towards the river, 3 and 4 on the side of the bus terminal.
static GANGBYEON: House = House {
    column: 0xb07f69,
    wide: 0.95,
    brick: 0xc9966f,
    band: 0xdcd8cc,
    paved: false,
    sill: 4.5,
    steps: 5.,
    canopy: Canopy::Mosaic,
    bays: if WEB_LOOK { ["ooocoowooooocoo1ooc2ooco", "ccwccccs3cwcooocos4oocwc"] } else { ["ooocoowooooo1oocooc2ooco", "ccwccccscwcs4oocwcos3cwc"] },
    stairs: Some((-1., 95., 78.)),
};
/// #28309-28315, #52241-52253, #19435 and #47161. The numbers of the doors
/// cannot be read in them. They follow OSM nodes 3404879296 to 3404879299, some
/// 42 m before and 28 m behind the middle of the station.
static JAMSILLARU: House = House {
    column: 0xd2d3cf,
    wide: 0.8,
    brick: 0xc49878,
    band: 0xd9d9d3,
    paved: true,
    sill: 2.9,
    steps: 0.,
    canopy: Canopy::Green,
    bays: if WEB_LOOK { ["cwgcdgcooocggwggsdsggcgc", "cgcwdgcooocgcwgcgcgsdcwc"] } else { ["cwgcgcdooocggwgdgcsggcgc", "cgcwgcdooocgcwgdgcgscgwc"] },
    stairs: None,
};

/// Colour of the roof seen from above.
pub fn roof_skin(st: &Platform) -> u32 {
    match &*st.stop.code {
        // Light grey sheeting (#23589).
        "214" => 0xc3c6c5,
        // Blue sheeting (#19435 and #28854).
        "215" => 0x5b8fbd,
        // Only the green edge can be seen (#20695 and #29767).
        "210" => 0x6c9a74,
        "232" => 0x6590b5,
        _ => 0x8b9393,
    }
}

/// One side of the station. `x(u)` runs inwards from the platform wall and
/// `s` is the side of the track.
pub fn street_side(b: &Batch, st: &Platform, x: &dyn Fn(f64) -> f64, f: f64, sill: f64, head: f64, radius: f64, s: f64) {
    let house = match &*st.stop.code {
        "214" => &GANGBYEON,
        "215" => &JAMSILLARU,
        "210" => return super::line2_walls::block_wall(b, st, x, f, sill, s),
        "213" => return super::line2_walls::apron(b, st, x, f, sill),
        "231" => return shell(b, st, x, f, sill, head, radius),
        "232" if !WEB_LOOK => return footbridge(b, st, x, &GURO_BRIDGE),
        "233" if !WEB_LOOK => {
            footbridge(b, st, x, &DAERIM_BLUE);
            return footbridge(b, st, x, &DAERIM_GLASS);
        }
        _ => return,
    };
    let side = Side { b, st, x, s, house, street: st.ground.unwrap_or(0.) - b.course.frame(st.d).y };
    side.draw(f, sill);
}

const BAND: f64 = -1.;
/// The face of the bays lies this far outside the platform wall.
const FACE: f64 = -0.42;
const DARK: u32 = 0x232627;
const FRAME: u32 = 0x5a5f60;

struct Side<'a> {
    b: &'a Batch,
    st: &'a Platform,
    x: &'a dyn Fn(f64) -> f64,
    s: f64,
    house: &'a House,
    /// The street in the middle of the station.
    street: f64,
}
impl Side<'_> {
    /// Along the map, so that both directions show the same bay.
    fn at(&self, t: f64) -> f64 {
        self.st.d + t * self.b.course.dir
    }
    fn span(&self, t: f64, w: f64) -> [f64; 2] {
        let [p, q] = [self.at(t - w / 2.), self.at(t + w / 2.)];
        [js::min(p, q), js::max(p, q)]
    }
    fn point(&self, t: f64, out: f64, y: f64) -> Vector3 {
        self.b.coord(self.at(t), (self.x)(FACE - out), y)
    }
    /// Box whose middle stands `out` metres in front of the bays.
    fn block(&self, key: Mat, t: f64, out: f64, y: f64, along: f64, tall: f64, deep: f64, color: u32) {
        self.b.box_(key, self.at(t), (self.x)(FACE - out), y, deep, tall, along, color);
    }
    fn sheet(&self, key: Mat, t: f64, out: f64, [low, high]: [f64; 2], w: f64, color: u32, pitch: f64) {
        if high <= low {
            return;
        }
        let [a, z] = self.span(t, w);
        let x = (self.x)(FACE - out);
        self.b.sweep(key, a, z, &[P(x, low), P(x, high)], color, pitch, 6.);
    }
    fn ground(&self, t: f64) -> f64 {
        rail_street(&self.b.course, self.at(t), (self.x)(FACE - 1.), self.street)
    }
    /// Whether a street leaves room for a wall here.
    fn clear(&self, t: f64) -> bool {
        let Some(land) = verge_land(&self.b.course) else {
            return true;
        };
        let Some(free) = land.rail_pier_clear.as_ref() else {
            return true;
        };
        [0., 1.2].iter().all(|out| {
            let p = self.point(t, *out, 0.);
            free(p.x, p.z, 0.5)
        })
    }
    fn draw(&self, f: f64, sill: f64) {
        let (b, st, house) = (self.b, self.st, self.house);
        let map = self.s * b.course.dir * b.layout_sign(st.d);
        let row = house.bays[if map < 0. { 0 } else { 1 }].as_bytes();
        let n = row.len() as f64;
        let pitch = 2. * st.half / n;
        let (a, z) = (st.d - st.half, st.d + st.half);
        // Concrete band over the edge of the platform, flush with the columns.
        let x = self.x;
        let front = FACE - 0.36;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(x(-0.12), BAND), P(x(front), BAND), P(x(front), f + sill - 0.12), P(x(-0.13), f + sill)],
            house.band,
            2.,
            3.2,
        );
        // Seen from the track the band is solid at both ends of the platform.
        for d in [a, z] {
            let [p, q, r, t] =
                [(-0.12, BAND), (front, BAND), (front, f + sill - 0.12), (-0.13, f + sill)].map(|(u, y)| b.coord(d, x(u), y));
            b.quad(Mat::BASE, p, q, r, t, house.band, 1.);
            b.quad(Mat::BASE, t, r, q, p, house.band, 1.);
        }
        for y in [BAND + 0.05, f + sill - 0.17] {
            b.sweep(Mat::BASE, a, z, &[P(x(front - 0.012), y - 0.03), P(x(front - 0.012), y + 0.03)], 0xaeaba1, 1., 3.2);
        }
        for i in js::range_to(0., n * 2.) {
            // Joints and the rain below them.
            let t = -st.half + i * pitch / 2.;
            self.block(Mat::BASE, t, 0.362, (BAND + f + sill) / 2., 0.03, f + sill - BAND - 0.2, 0.012, 0x9d9b92);
        }
        for i in js::range_to(0., n) {
            let t = js::max(-st.half + 0.5, js::min(st.half - 0.5, -st.half + i * pitch));
            if self.clear(t) {
                self.column(t);
            }
        }
        let free: Vec<bool> =
            js::range(0., n).map(|i| [0.08, 0.36, 0.64, 0.92].iter().all(|k| self.clear(-st.half + (i + k) * pitch))).collect();
        for (i, kind) in row.iter().enumerate() {
            let t = -st.half + (i as f64 + 0.5) * pitch;
            self.haunches(t, pitch - house.wide);
            if free[i] {
                if house.paved {
                    self.pavement(t, pitch, kind.is_ascii_digit() || *kind == b'd');
                }
                self.bay(*kind, t, pitch - house.wide);
            }
        }
        // The space behind the open bays is dark. The ticket hall has its own wall.
        for (from, to) in [(a, st.d - LINE_TWO_HALL), (st.d + LINE_TWO_HALL, z)] {
            let ground = self.street - 0.4;
            for i in js::range(0., 6.) {
                let (p, q) = (from + (to - from) * i / 6., from + (to - from) * (i + 1.) / 6.);
                let t = ((p + q) / 2. - st.d) * b.course.dir;
                if self.clear(t) {
                    b.sweep(Mat::BASE, p, q, &[P(x(2.4), ground), P(x(2.4), -1.5)], DARK, 2., 6.);
                }
            }
        }
        if let Some((_, top, foot)) = house.stairs.filter(|p| p.0 == map) {
            self.stairs(top, foot, f);
        }
    }
    fn column(&self, t: f64) {
        let low = self.ground(t) - 0.8;
        self.block(Mat::BASE, t, 0.02, (low + BAND) / 2., self.house.wide, BAND - low, 0.66, self.house.column);
        self.block(Mat::BASE, t, 0.352, (low + BAND) / 2. + 0.6, 0.05, BAND - low - 1.2, 0.012, 0x8f8f89);
        // Rain pipe beside every column.
        let u = t + self.house.wide / 2. + 0.12;
        self.block(Mat::PAINT, u, 0.16, (low + BAND) / 2., 0.11, BAND - low, 0.11, 0xb9bab5);
    }
    /// Paving from the foot of the wall over the forecourt, with a guide path
    /// along the station and across to the doors (#52245).
    fn pavement(&self, t: f64, w: f64, door: bool) {
        const ROW: f64 = 3.;
        let land = verge_land(&self.b.course);
        let free = |t: f64, out: f64| {
            let p = self.point(t, out, 0.);
            land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|free| free(p.x, p.z, 0.2))
        };
        let street = |t: f64, out: f64| rail_street(&self.b.course, self.at(t), (self.x)(FACE - out), self.street);
        let map = self.s * self.b.course.dir * self.b.layout_sign(self.st.d);
        let rows = if map < 0. { 4. } else { 1. };
        let n = 4.;
        for i in js::range(0., n) {
            let u = t + ((i + 0.5) / n - 0.5) * w;
            for j in js::range(0., rows) {
                let (near, far) = (0.3 + j * ROW, 0.3 + (j + 1.) * ROW);
                if !free(u, far) {
                    break;
                }
                let y = [near, (near + far) / 2., far].into_iter().map(|out| street(u, out)).fold(f64::NEG_INFINITY, f64::max) + 0.04;
                let shade = if (i + j) % 2. == 0. { 0x9c978e } else { 0x96918a };
                self.block(Mat::BASE, u, (near + far) / 2., y - 0.2, w / n, 0.4, ROW, shade);
                for k in js::range(0., 5.) {
                    self.block(Mat::BASE, u, near + (k + 0.5) * ROW / 5., y + 0.001, w / n, 0.004, 0.018, 0x7d7972);
                }
                if j == 0. {
                    let studded = door && (i == 1. || i == 2.);
                    self.block(if studded { Mat::BUMPS } else { Mat::RIBS }, u, 2.6, y + 0.004, w / n, 0.012, 0.3, 0xd0a53a);
                    if studded {
                        self.block(Mat::BUMPS, u, 0.9, y + 0.004, w / n, 0.012, 0.6, 0xd0a53a);
                    }
                }
            }
        }
    }
    /// The columns widen under the band.
    fn haunches(&self, t: f64, w: f64) {
        for k in [-1., 1.] {
            let edge = t + k * w / 2.;
            let [p, q, r] = [(0., -0.95), (0., 0.), (-1.05, 0.)].map(|(u, y)| self.point(edge + k * u, 0.31, BAND + y));
            self.b.quad(Mat::BASE, p, q, r, r, self.house.column, 2.);
            let [p1, r1] = [(0., -0.95), (-1.05, 0.)].map(|(u, y)| self.point(edge + k * u, -0.25, BAND + y));
            self.b.quad(Mat::BASE, p, r, r1, p1, self.house.column, 2.);
        }
    }
    fn wall(&self, t: f64, w: f64, low: f64, high: f64) {
        self.sheet(Wall::Brick.material(), t, 0., [low, high], w, self.house.brick, Wall::Brick.pitch());
    }
    /// Dark panes in a square grid.
    fn grid(&self, t: f64, w: f64, [low, high]: [f64; 2], step: f64) {
        self.sheet(Mat::BASE, t, -0.12, [low, high], w, 0x2b363b, 2.);
        self.sheet(Mat::GLASS, t, -0.07, [low, high], w, 0x8fa3a8, 2.);
        let (n, m) = (js::round(w / step), js::max(1., js::round((high - low) / step)));
        for i in js::range_to(0., n) {
            self.block(Mat::STEEL, t + (i / n - 0.5) * w, -0.04, (low + high) / 2., 0.06, high - low, 0.08, FRAME);
        }
        for i in js::range_to(0., m) {
            self.block(Mat::STEEL, t, -0.04, low + (high - low) * i / m, w, 0.06, 0.08, FRAME);
        }
    }
    fn bay(&self, kind: u8, t: f64, w: f64) {
        let house = self.house;
        let ground = self.ground(t);
        let (low, top) = (ground - 0.8, BAND);
        let sill = ground + house.sill;
        // Granite foot of the wall.
        let foot = |w: f64, t: f64| self.block(Mat::GRANITE, t, 0.04, ground - 0.2, w, 1., 0.1, 0xa8a39a);
        match kind {
            b'o' => {
                self.wall(t, w, low, sill);
                self.block(Mat::BASE, t, -0.06, sill + 0.05, w, 0.12, 0.34, house.column);
                foot(w, t);
            }
            b'g' => {
                self.wall(t, w, low, sill);
                self.grid(t, w, [sill, top], 1.05);
                foot(w, t);
            }
            b'w' => {
                self.wall(t, w, low, top);
                foot(w, t);
                self.window(t + w * 0.12, 2.6, [ground + 1.3, ground + 2.7]);
            }
            b's' => {
                self.wall(t, w, ground + 3.3, top);
                self.shutter(t, w, [ground, ground + 3.3]);
            }
            b'd' | b'0'..=b'9' => self.door(t, w, ground, kind),
            _ => {
                self.wall(t, w, low, top);
                foot(w, t);
            }
        }
    }
    fn window(&self, t: f64, w: f64, [low, high]: [f64; 2]) {
        self.block(Mat::BASE, t, 0.02, (low + high) / 2., w, high - low, 0.06, 0x39454a);
        let n = js::round(w / 0.2);
        for i in js::range_to(0., n) {
            self.block(Mat::STEEL, t + (i / n - 0.5) * w, 0.09, (low + high) / 2., 0.03, high - low, 0.03, 0xc3c6c3);
        }
        for y in [low, high] {
            self.block(Mat::STEEL, t, 0.07, y, w + 0.12, 0.08, 0.1, 0xb6bab8);
        }
    }
    /// Roller shutters with a box above them.
    fn shutter(&self, t: f64, w: f64, [low, high]: [f64; 2]) {
        self.sheet(Wall::Ribbed.material(), t, -0.1, [low - 0.8, high - 0.4], w, 0xa9adab, Wall::Ribbed.pitch());
        self.block(Mat::STEEL, t, 0.02, high - 0.2, w, 0.42, 0.3, 0x9a9f9d);
        for k in [-0.5, 0., 0.5] {
            self.block(Mat::STEEL, t + k * (w - 0.1), -0.05, (low + high) / 2. - 0.4, 0.1, high - low, 0.12, 0x8a8f8d);
        }
    }
    /// Glass doors at the top of the steps, with a lit passage behind them.
    fn door(&self, t: f64, w: f64, ground: f64, kind: u8) {
        let house = self.house;
        let riser = 0.16;
        let floor = ground + house.steps * riser;
        let head = floor + 2.75;
        let steel = 0xb4b9b7;
        for i in js::range(0., house.steps) {
            let (y, out) = (ground + (i + 1.) * riser, (house.steps - i - 0.5) * 0.32 + 0.3);
            self.block(Mat::GRANITE, t, out, y - 0.35, w + 0.9, 0.7, 0.33, if i % 2. == 0. { 0x9b9891 } else { 0xa5a29a });
        }
        // Passage: floor, back wall, ceiling and lamps.
        // The wall of the ticket hall stands close behind, so the bright hall
        // at the end of it is only a lit sheet with gates in front.
        let deep = 1.5;
        self.block(Mat::TILE, t, 0.1 - deep / 2., floor - 0.1, w, 0.2, deep + 0.2, 0xc9bfae);
        self.sheet(Mat::LIGHT, t, -deep, [floor, head + 0.3], w, 0xa79c86, 1.4);
        self.sheet(Mat::LIGHT, t, 0.01 - deep, [floor + 2.1, floor + 2.45], w * 0.8, 0xe9e6da, 1.4);
        for i in js::range(0., 5.) {
            let u = t + (i - 2.) * w * 0.17;
            self.block(Mat::STEEL, u, 0.2 - deep, floor + 0.5, 0.26, 1., 0.3, 0xa3a8a8);
            self.block(Mat::LAMP, u, 0.36 - deep, floor + 0.9, 0.12, 0.06, 0.01, 0x7fd79a);
        }
        self.block(Mat::BASE, t, -deep / 2., head + 0.32, w, 0.06, deep, 0xc8c4b8);
        for k in [-0.25, 0.25] {
            self.block(Mat::LAMP, t + k * w, -0.8, head + 0.27, 1.4, 0.04, 0.18, 0xf0f1ea);
        }
        for k in [-1., 1.] {
            let p = |out: f64, y: f64| self.point(t + k * w / 2., out, y);
            self.b.quad(Mat::BASE, p(0., floor), p(-deep, floor), p(-deep, head + 0.3), p(0., head + 0.3), 0xbdb7a8, 2.);
        }
        // Four leaves, the middle pair open.
        let panes = 6.;
        for i in js::range(0., panes) {
            let u = t + ((i + 0.5) / panes - 0.5) * w;
            if i != 2. && i != 3. {
                self.block(Mat::GLASS, u, 0.02, (floor + head) / 2. - 0.2, w / panes - 0.08, 2.3, 0.02, 0xb5cdca);
                self.block(Mat::PAINT, u, 0.035, floor + 1.15, w / panes - 0.3, 0.09, 0.01, 0x3f9a63);
            }
        }
        for i in js::range_to(0., panes) {
            if i != 3. {
                self.block(Mat::STEEL, t + (i / panes - 0.5) * w, 0.02, (floor + head) / 2., 0.09, head - floor, 0.1, steel);
            }
        }
        for y in [head - 0.42, head] {
            self.block(Mat::STEEL, t, 0.02, y, w, 0.1, 0.12, steel);
        }
        self.sheet(Mat::GLASS, t, 0.02, [head - 0.4, head], w, 0xb5cdca, 2.);
        self.block(Mat::STEEL, t, 0.08, head + 0.3, w + 0.1, 0.5, 0.34, 0xa9aeac);
        if house.canopy == Canopy::Green {
            // Louvres above the doors, brick from there up.
            self.grid(t, w, [head + 0.55, head + 1.7], 0.9);
            for y in js::upto(head + 0.7, head + 1.65, 0.16) {
                self.block(Mat::STEEL, t, 0.02, y, w, 0.03, 0.06, 0x7a8182);
            }
            self.wall(t, w, head + 1.7, BAND);
        } else {
            self.wall(t, w, head + 0.5, BAND);
        }
        // Exit 3 of Gangbyeon has green glass and the far side plain slabs.
        let canopy = match (house.canopy, kind) {
            (Canopy::Mosaic, b'3') => Canopy::Green,
            (Canopy::Mosaic, b'1' | b'2') => Canopy::Slab,
            (own, _) => own,
        };
        self.canopy(canopy, t, w, head + 0.62);
        let exit = if kind == b'd' { None } else { Some(kind - b'0') };
        let yaw = self.s * HALF;
        let y = if house.canopy == Canopy::Green { head + 0.3 } else { head + 1.75 };
        let out = if house.canopy == Canopy::Green { 0.27 } else { 0.09 };
        self.block(Mat::PAINT, t, out - 0.03, y, w * 0.86, w * 0.86 / 14., 0.05, 0x55595b);
        let key = fascia(self.b, self.st, exit);
        self.b.face(key, self.at(t), (self.x)(FACE - out - 0.01), y, w * 0.85, w * 0.85 / 16., yaw, WHITE, 0.);
        if house.canopy != Canopy::Green {
            self.b.face(capsule(self.b, self.st), self.at(t), (self.x)(FACE - 0.1), y + 0.85, 2.6, 0.65, yaw, WHITE, 0.);
        }
    }
    fn canopy(&self, form: Canopy, t: f64, w: f64, y: f64) {
        let b = self.b;
        let half = w / 2. + 0.75;
        let p = |k: f64, out: f64, y: f64| self.point(t + k * half, out, y);
        match form {
            Canopy::Mosaic => {
                let rise = |out: f64| y + 0.1 + out * 0.17;
                let (n, m) = (18., 5.);
                for i in js::range(0., n) {
                    for j in js::range(0., m) {
                        let [k0, k1] = [i, i + 1.].map(|i| i / n * 2. - 1.);
                        let [o0, o1] = [j, j + 1.].map(|j| 0.05 + j / m * 2.35);
                        let pick = ((i * 7. + j * 11. + (i * j) % 5. * 3.) % 6.) as usize;
                        let color = [0x9c3a25, 0x3a1c1a, 0xb4532c, 0x5b221c, 0x2a1d1d, 0x842d20][pick];
                        b.quad(Mat::PAINT, p(k0, o0, rise(o0)), p(k1, o0, rise(o0)), p(k1, o1, rise(o1)), p(k0, o1, rise(o1)), color, 1.);
                    }
                }
                for i in js::range_to(0., 5.) {
                    let k = i / 5. * 2. - 1.;
                    b.rod(Mat::PAINT, p(k, 0., rise(0.) - 0.12), p(k, 2.4, rise(2.4) - 0.08), 0.12, 0x3a3435, 0.09);
                    b.rod(Mat::PAINT, p(k, 0., y - 0.55), p(k, 1.6, rise(1.6) - 0.12), 0.05, 0x3a3435, 0.);
                }
                b.rod(Mat::PAINT, p(-1.01, 2.4, rise(2.4)), p(1.01, 2.4, rise(2.4)), 0.16, 0x3d393b, 0.08);
            }
            Canopy::Green => {
                let rise = |out: f64| y + 0.1 + out * 0.06;
                let deep = 2.9;
                b.quad(
                    Mat::GLASS,
                    p(-1., 0.1, rise(0.1)),
                    p(1., 0.1, rise(0.1)),
                    p(1., deep, rise(deep)),
                    p(-1., deep, rise(deep)),
                    0x46b79c,
                    1.,
                );
                b.quad(
                    Mat::GLASS,
                    p(-1., 0.1, rise(0.1) - 0.02),
                    p(1., 0.1, rise(0.1) - 0.02),
                    p(1., deep, rise(deep) - 0.02),
                    p(-1., deep, rise(deep) - 0.02),
                    0x3aa68c,
                    1.,
                );
                for i in js::range_to(0., 6.) {
                    let k = i / 6. * 2. - 1.;
                    b.rod(Mat::PAINT, p(k, 0.05, rise(0.) - 0.09), p(k, deep, rise(deep) - 0.09), 0.13, 0xdfe2de, 0.07);
                    if i % 2. == 1. || i == 0. || i == 6. {
                        b.rod(Mat::PAINT, p(k * 0.97, 0.05, y + 2.25), p(k * 0.97, deep * 0.72, rise(deep * 0.72)), 0.028, 0xe6e8e5, 0.);
                    }
                }
                for out in [deep * 0.5, deep] {
                    b.rod(Mat::PAINT, p(-1.01, out, rise(out) - 0.04), p(1.01, out, rise(out) - 0.04), 0.17, 0xe2e4e1, 0.08);
                }
            }
            Canopy::Slab => {
                self.block(Mat::PAINT, t, 1.4, y + 0.25, half * 2., 0.42, 2.8, 0x8e9294);
            }
        }
    }
    /// Closed flight that comes down along the wall from the platform.
    fn stairs(&self, top: f64, foot: f64, f: f64) {
        let b = self.b;
        let (near, far) = (0.5, 3.1);
        let ground = self.ground(foot);
        let steps = js::round((f - 0.4 - ground) / 0.17);
        let level = |k: f64| ground + (f - 0.4 - ground) * k;
        let along = |k: f64| foot + (top - foot) * k;
        let p = |k: f64, out: f64, y: f64| self.point(along(k), out, level(k) + y);
        if !(0..=4).all(|i| self.clear(along(f64::from(i) / 4.))) {
            return;
        }
        for i in js::range(0., steps) {
            let k = (i + 0.5) / steps;
            self.block(
                Mat::GRANITE,
                along(k),
                (near + far) / 2.,
                level(k) - 0.1,
                js::abs(top - foot) / steps + 0.03,
                0.2,
                far - near,
                0x9b9a94,
            );
        }
        for (out, color) in [(near, 0xb9bcba), (far, 0xaeb2b1)] {
            b.quad(Mat::PAINT, p(0., out, -0.5), p(1., out, -0.5), p(1., out, 1.), p(0., out, 1.), color, 2.);
            b.quad(Mat::GLASS, p(0., out, 1.), p(1., out, 1.), p(1., out, 2.3), p(0., out, 2.3), 0x8ea2a6, 2.);
            for i in js::range_to(0., 10.) {
                b.rod(Mat::STEEL, p(i / 10., out, 0.95), p(i / 10., out, 2.4), 0.07, 0x7c8284, 0.09);
            }
        }
        b.quad(Mat::PAINT, p(0., near, -0.52), p(1., near, -0.52), p(1., far, -0.52), p(0., far, -0.52), 0x9fa4a4, 2.);
        b.quad(
            Mat::PAINT,
            p(-0.03, near - 0.2, 2.45),
            p(1., near - 0.2, 2.45),
            p(1., far + 0.3, 2.45),
            p(-0.03, far + 0.3, 2.45),
            0x8f9598,
            2.,
        );
        for out in [near - 0.2, far + 0.3] {
            b.rod(Mat::PAINT, p(-0.03, out, 2.4), p(1., out, 2.4), 0.24, 0x7f8588, 0.07);
        }
        // Landing at the platform wall and its post.
        let t = top + (top - foot).signum() * 1.4;
        self.block(Mat::PAINT, t, (near + far) / 2., f + 0.6, 2.8, 3.9, far - near, 0xb3b7b6);
        self.block(Mat::CEMENT, t, (near + far) / 2., (ground - 0.8 + f - 1.3) / 2., 0.7, f - 1.3 - ground + 0.8, 0.7, 0xaeaca3);
        self.block(Mat::PAINT, foot, (near + far) / 2., ground + 2.62, 0.16, 0.5, far - near + 0.5, 0x55595b);
    }
}

fn font(px: f64) -> Font {
    Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, px)
}
/// Long grey name strip over a door.
fn fascia(b: &Batch, st: &Platform, exit: Option<u8>) -> Mat {
    let id = format!("Line 2 fascia {} {}", st.stop.code, exit.unwrap_or(0));
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 64., |g, w, h| {
            g.set_fill_style(css("#55595b"));
            g.fill_rect(0., 0., w, h);
            g.set_text_baseline(Baseline::Middle);
            g.set_fill_style(css("#22a35a"));
            g.begin_path();
            g.arc(40., h / 2., 22., 0., 7.);
            g.fill();
            g.set_fill_style(css("#f2f4f2"));
            g.set_text_align(Align::Center);
            g.set_font(font(19.));
            g.fill_text(&st.stop.code, 40., h / 2. + 1., 40.);
            g.set_font(font(44.));
            g.fill_text(&st.stop.name, w * 0.42, h / 2. + 2., 260.);
            g.set_text_align(Align::Left);
            g.set_font(font(22.));
            g.fill_text(&st.stop.en, w * 0.42 + 118., h / 2. + 2., 250.);
            if let Some(exit) = exit {
                g.set_text_align(Align::Right);
                g.set_fill_style(css("#f0c02c"));
                g.set_font(font(42.));
                g.fill_text(&exit.to_string(), w - 90., h / 2. + 2., None);
                g.set_font(font(20.));
                g.fill_text("출입구", w - 18., h / 2. + 2., None);
            }
        });
        b.kit.sign(&id, &Arc::new(map), 0.85);
    }
    b.own_sign(key);
    key
}
/// Name in a white capsule with the green ring of the line.
fn capsule(b: &Batch, st: &Platform) -> Mat {
    let id = format!("Line 2 capsule {}", st.stop.code);
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(512., 128., |g, w, h| {
            g.clear_rect(0., 0., w, h);
            for (inset, color) in [(0., "#3aa76a"), (9., "#f3f5f1")] {
                let r = h / 2. - inset;
                g.set_fill_style(css(color));
                for x in [h / 2., w - h / 2.] {
                    g.begin_path();
                    g.arc(x, h / 2., r, 0., 7.);
                    g.fill();
                }
                g.fill_rect(h / 2., inset, w - h, h - 2. * inset);
            }
            g.set_fill_style(css("#22a35a"));
            g.begin_path();
            g.arc(72., h / 2., 40., 0., 7.);
            g.fill();
            g.set_text_align(Align::Center);
            g.set_text_baseline(Baseline::Middle);
            g.set_fill_style(css("#f3f5f1"));
            g.set_font(font(34.));
            g.fill_text(&st.stop.code, 72., h / 2. + 2., 72.);
            g.set_fill_style(css("#23282a"));
            g.set_font(font(66.));
            g.fill_text(&format!("{}역", st.stop.name), w * 0.6, h / 2. + 4., 330.);
        });
        b.kit.set(&id, Material { map: Some(Arc::new(map)), roughness: 0.5, alpha_test: 0.5, ..Material::standard() });
    }
    key
}

/// Roofed footbridge from the ticket hall over the road beside the station.
struct Span {
    /// Its two ends in world coordinates, in the middle of the flights.
    ends: [[f64; 2]; 2],
    half: f64,
    /// Rows of posts, as shares of half the width.
    rows: &'static [f64],
    post: u32,
    roof: u32,
    /// Sheets on the railings, or bars.
    sheet: Option<u32>,
    /// Glass beside the flights.
    glass: u32,
    /// Coloured boards under the ceiling.
    boards: bool,
    cover: Cover,
    /// Railings of the bridge and the flights.
    rail: u32,
}
#[derive(Clone, Copy, PartialEq)]
enum Cover {
    /// A flat roof with milky sheets below it.
    Flat,
    /// Open sides, and a blue gable over the flights.
    Gable,
    /// Glazed sides below a barrel of green glass.
    Barrel,
}
/// The two bridges of Daerim. Exits 3 to 6 stand at the ends of the northern one:
/// blue sheeting over dark railings (18946, 45838, 45839, 45842). Exits 1, 2, 7 and
/// 8 belong to the southern one, in green glass (28527, 45831, 45834). Both run
/// between the middles of the numbered entrances of OSM; widths are estimates.
static DAERIM_BLUE: Span = Span {
    ends: [[-7401.5, 8001.5], [-7326.9, 7978.5]],
    half: 2.3,
    rows: &[-1., 1.],
    post: 0xa9bab4,
    roof: 0x3f8cc9,
    sheet: None,
    glass: 0x8fa9ab,
    boards: false,
    cover: Cover::Gable,
    rail: 0x3b3e41,
};
static DAERIM_GLASS: Span = Span {
    ends: [[-7354.7, 8156.5], [-7282.8, 8134.4]],
    half: 2.3,
    rows: &[-1., 1.],
    post: 0x8f9b99,
    roof: 0x6fb5ac,
    sheet: None,
    glass: 0x6fb8ae,
    boards: false,
    cover: Cover::Barrel,
    rail: 0x9aa5a3,
};
/// Whether the hood of the exit table gives way to the flights of a bridge.
pub fn bridge_flights(station: &str, number: &str) -> bool {
    !WEB_LOOK && station == "대림" && matches!(number, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8")
}
static GURO_BRIDGE: Span = Span {
    ends: [[-6829.4, 8975.2], [-6790., 8903.8]],
    half: 4.,
    rows: &[-1., 0., 1.],
    post: 0xe4e6e3,
    roof: 0xb9c4c8,
    sheet: Some(0x2f86b8),
    glass: 0x4fb39a,
    boards: true,
    cover: Cover::Flat,
    rail: 0xa9afae,
};
/// Roofed bridge of Guro Digital Complex from the ticket hall over the road
/// on the office side (#51617-51627): three rows of white posts under a white
/// ceiling, blue sheets on the railings, and flights in green glass at the far
/// pavement. The course is OSM 552128775, which passes askew below the platforms;
/// each side of the station draws the end that lies before its wall. `t` runs
/// across the bridge and `o` outwards along it, from the first point where all of
/// its width is clear of the wall.
fn footbridge(b: &Batch, st: &Platform, x: &dyn Fn(f64) -> f64, span: &Span) {
    let &Span { half, post, roof: skin, glass, cover, rail: rail_paint, .. } = span;
    let c = &b.course;
    let floor = station_hall(c, st).map_or(-4.9, |hall| hall.y);
    let level = c.frame(st.d).y;
    // Metres in front of the platform wall.
    let before = |px: f64, pz: f64| {
        let (_, q) = cross_section(c, px, pz, st.d);
        (x(-0.16) - q) * (x(1.) - x(0.))
    };
    let Some(k) = (0..2).find(|k| before(span.ends[*k][0], span.ends[*k][1]) > 4.) else { return };
    let (end, start) = (span.ends[k], span.ends[1 - k]);
    let long = js::hypot(&[end[0] - start[0], end[1] - start[1]]);
    let (ox, oz) = ((end[0] - start[0]) / long, (end[1] - start[1]) / long);
    let place = |t: f64, from: f64| [end[0] - ox * from - oz * t, end[1] - oz * from + ox * t];
    // How far back from the end each edge meets the wall.
    let meets = [-1., 1.].map(|k| {
        js::upto(0., long, 0.25)
            .find(|from| {
                let [px, pz] = place(k * half, *from);
                before(px, pz) < 0.
            })
            .unwrap_or(long / 2.)
    });
    let clear = js::min(meets[0], meets[1]);
    let reach = clear - 2.4;
    if reach < 4. {
        return;
    }
    let mid = 0.;
    let yaw = js::atan2(-oz, ox);
    let p = |t: f64, o: f64, y: f64| {
        let [px, pz] = place(t, clear - o);
        v3(px, level + y, pz)
    };
    let block = |key: Mat, t: f64, o: f64, y: f64, along: f64, tall: f64, deep: f64, color: u32| {
        let q = p(t, o, y);
        b.block(key, q.x, q.y, q.z, deep, tall, along, color, yaw);
    };
    let pole = |key: Mat, t: f64, o: f64, y: f64, r: f64, tall: f64, color: u32| {
        b.rod(key, p(t, o, y - tall / 2.), p(t, o, y + tall / 2.), r, color, 0.);
    };
    // The wedge between the square end and the wall.
    for up in [floor, floor - 0.3, floor + 3.05, floor + 3.4] {
        let q = [p(-half, 0., up), p(half, 0., up), p(half, clear - meets[1], up), p(-half, clear - meets[0], up)];
        let color = if up > floor { 0xe2e4e1 } else { 0x8d877d };
        b.quad(Mat::BASE, q[0], q[1], q[2], q[3], color, 2.);
        b.quad(Mat::BASE, q[3], q[2], q[1], q[0], color, 2.);
    }
    for (k, meet) in [-1., 1.].into_iter().zip(meets) {
        let q = |o: f64, up: f64| p(k * half, o, floor + up);
        let back = clear - meet;
        for (key, low, high, color) in [(Mat::PAINT, -0.3, 1.1, span.sheet.unwrap_or(0x8d9698)), (Mat::GLASS, 1.1, 3.4, 0xd5e3df)] {
            b.quad(key, q(0., low), q(back, low), q(back, high), q(0., high), color, 2.);
            b.quad(key, q(0., high), q(back, high), q(back, low), q(0., low), color, 2.);
        }
    }
    let head = floor + 3.05;
    let end = reach + 4.4;
    // Two steel girders, the deck and its paving.
    for k in [-1., 1.] {
        block(Mat::PAINT, mid + k * (half - 0.5), end / 2., floor - 0.85, 0.42, 1.1, end, 0x9aa5a6);
        block(Mat::PAINT, mid + k * (half + 0.04), end / 2., floor - 0.2, 0.12, 0.5, end, 0xc9cdcb);
    }
    block(Mat::CEMENT, mid, end / 2., floor - 0.17, half * 2., 0.26, end, 0xa7a59d);
    block(Mat::TILE, mid, end / 2., floor - 0.02, half * 2. - 0.2, 0.05, end, 0x8d877d);
    // Ceiling of white panels and the shallow roof above it.
    block(Mat::BASE, mid, end / 2., head + 0.03, half * 2. + 0.5, 0.06, end + 0.4, 0xe2e4e1);
    if cover == Cover::Barrel {
        for i in js::range(0., 8.) {
            let at = |i: f64, o: f64| p(mid - js::cos(PI * i / 8.) * (half + 0.1), o, head + 0.1 + js::sin(PI * i / 8.) * 0.85);
            b.quad(Mat::PAINT, at(i, 0.), at(i + 1., 0.), at(i + 1., end + 0.3), at(i, end + 0.3), skin, 2.);
            b.quad(Mat::PAINT, at(i, end + 0.3), at(i + 1., end + 0.3), at(i + 1., 0.), at(i, 0.), skin, 2.);
        }
    } else {
        block(Mat::PAINT, mid, end / 2., head + 0.24, half * 2. + 0.9, 0.34, end + 0.8, skin);
    }
    let n = js::round(end / 3.);
    for i in js::range_to(0., n) {
        let o = 0.2 + (end - 0.4) * i / n;
        block(Mat::BASE, mid, o, head - 0.004, half * 2., 0.012, 0.03, 0xb7bab6);
        for k in span.rows {
            pole(Mat::PAINT, mid + k * (half - 0.14), o, (floor + head) / 2., 0.1, head - floor, post);
        }
        if i < n {
            for k in [-0.5, 0.5] {
                block(Mat::LAMP, mid + k * half, o + 1.5, head - 0.03, 0.2, 0.05, 1.3, 0xeef2f0);
            }
        }
        // Coloured boards between the middle posts.
        if span.boards && i % 3. == 1. {
            let color = [0xd9a62f, 0x3f9a5a, 0x3a7fc0, 0xc85a86][(i / 3.) as usize % 4];
            block(Mat::PAINT, mid, o, head - 0.35, 1.7, 0.42, 0.05, color);
        }
    }
    let side = |t: f64, from: f64, to: f64| {
        let (o, l) = ((from + to) / 2., to - from);
        if let Some(color) = span.sheet {
            block(Mat::PAINT, t, o, floor + 0.62, 0.03, 0.82, l, color);
        } else {
            for i in js::range(0., js::floor(l / 0.16)) {
                block(Mat::STEEL, t, from + (i + 0.5) * 0.16, floor + 0.62, 0.025, 0.92, 0.025, rail_paint);
            }
        }
        for h in [0.16, 1.1, 1.26] {
            block(Mat::STEEL, t, o, floor + h, 0.06, 0.055, l, rail_paint);
        }
        // Milky sheets keep the rain out below the ceiling.
        if cover == Cover::Barrel {
            block(Mat::GLASS, t, o, (floor + 1.3 + head) / 2., 0.03, head - floor - 1.3, l, glass);
            for i in js::range_to(0., js::round(l / 1.5)) {
                block(Mat::STEEL, t, from + l * i / js::round(l / 1.5), (floor + head) / 2., 0.06, head - floor, 0.06, post);
            }
        } else if cover == Cover::Flat {
            block(Mat::GLASS, t, o, head - 0.5, 0.03, 0.95, l, 0xd5e3df);
            block(Mat::STEEL, t, o, head - 0.98, 0.05, 0.05, l, rail_paint);
        }
    };
    for k in [-1., 1.] {
        side(mid + k * (half - 0.02), 0.2, reach + 0.2);
    }
    // The end wall looks over the far pavement.
    block(Mat::PAINT, mid, end - 0.03, floor + 0.62, half * 2., 0.82, 0.03, span.sheet.unwrap_or(0x8d9698));
    for h in [0.16, 1.1, 1.26] {
        block(Mat::STEEL, mid, end - 0.03, floor + h, half * 2., 0.055, 0.06, rail_paint);
    }
    let street = st.ground.unwrap_or(0.) - c.frame(st.d).y;
    let land = verge_land(c);
    let clear = |t: f64, o: f64, r: f64| {
        let q = p(t, o, 0.);
        land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|free| free(q.x, q.z, r))
    };
    let ground = |t: f64, o: f64| {
        let q = p(t, o, 0.);
        let (d, x) = cross_section(c, q.x, q.z, st.d);
        rail_street(c, d, x, street) + c.frame(d).y - level
    };
    for o in [end - 1.2, 2.6, reach / 2. + 1.] {
        if clear(mid, o, 1.3) {
            let ground = ground(mid, o) - 0.8;
            for k in [-1., 1.] {
                pole(Mat::COLUMN, mid + k * (half - 1.4), o, (ground + floor - 1.4) / 2., 0.45, floor - 1.4 - ground, 0xb5b3aa);
            }
            block(Mat::CEMENT, mid, o, floor - 1.65, half * 2. - 0.6, 0.55, 1.1, 0xb0aea4);
        }
    }
    // Flights along the far pavement, one each way.
    let (near, far) = (reach + 0.6, end - 0.2);
    for k in [-1., 1.] {
        let top = mid + k * half;
        let foot = ground(top + k * 16., (near + far) / 2.);
        let rise = floor - foot;
        let steps = js::round(rise / 0.165);
        let run = steps * 0.29 + 1.6;
        if ![0.25, 0.5, 0.75, 1.].iter().all(|q| clear(top + k * run * q, (near + far) / 2., 1.6)) {
            continue;
        }
        // A landing half way.
        let place = |i: f64| (k * (i * 0.29 + if i > steps / 2. { 1.6 } else { 0. }), floor - rise * i / steps);
        for i in js::range(0., steps) {
            let (u, y) = place(i + 0.5);
            block(Mat::GRANITE, top + u, (near + far) / 2., y - 0.12, 0.33, 0.24, far - near, 0xa09d95);
        }
        let m = js::floor(steps / 2.) + 0.5;
        let (u, y) = place(m);
        block(Mat::GRANITE, top + u + k * 0.8, (near + far) / 2., y - 0.2, 1.7, 0.24, far - near, 0xa09d95);
        for o in [near, far] {
            for (a, z) in [(0., m), (m, m + 0.51), (m + 0.51, steps)] {
                let ((u, y), (v, w)) = (place(a), place(z));
                let q = |up: f64, i: bool| if i { p(top + v, o, w + up) } else { p(top + u, o, y + up) };
                b.quad(Mat::PAINT, q(-0.45, false), q(-0.45, true), q(0.2, true), q(0.2, false), post, 2.);
                if cover == Cover::Gable {
                    for up in [0.3, 0.55, 0.8] {
                        b.rod(Mat::PAINT, q(up, false), q(up, true), 0.022, rail_paint, 0.);
                    }
                } else {
                    b.quad(Mat::GLASS, q(0.2, false), q(0.2, true), q(2.5, true), q(2.5, false), glass, 2.);
                }
                b.rod(Mat::PAINT, q(1.05, false), q(1.05, true), 0.035, rail_paint, 0.);
                b.rod(Mat::PAINT, q(2.5, false), q(2.5, true), 0.09, post, 0.14);
            }
            for i in js::through(0., steps, js::max(1., js::round(steps / 9.))) {
                let (u, y) = place(i);
                b.rod(Mat::PAINT, p(top + u, o, y), p(top + u, o, y + 2.5), 0.05, post, 0.);
            }
        }
        for (a, z) in [(0., m), (m, m + 0.51), (m + 0.51, steps)] {
            let ((u, y), (v, w)) = (place(a), place(z));
            let roof = |up: f64| {
                [
                    p(top + u, near - 0.25, y + up),
                    p(top + v, near - 0.25, w + up),
                    p(top + v, far + 0.25, w + up),
                    p(top + u, far + 0.25, y + up),
                ]
            };
            let [e, g, h, j] = roof(2.54);
            if cover == Cover::Flat {
                b.quad(Mat::PAINT, e, g, h, j, 0xe2e4e1, 2.);
                let [e, g, h, j] = roof(2.66);
                b.quad(Mat::PAINT, e, g, h, j, skin, 2.);
                continue;
            }
            // A gable has its ridge in the middle, a barrel eight narrow strips.
            let (n, high) = if cover == Cover::Gable { (2., 0.9) } else { (8., 1.05) };
            let rib = |i: f64, top: bool| {
                let share = if n == 2. { i / 2. } else { (1. - js::cos(PI * i / n)) / 2. };
                let lift = if n == 2. { if i == 1. { high } else { 0. } } else { js::sin(PI * i / n) * high };
                let (from, to) = if top { (g, h) } else { (e, j) };
                v3(from.x + (to.x - from.x) * share, from.y + (to.y - from.y) * share + lift, from.z + (to.z - from.z) * share)
            };
            for i in js::range(0., n) {
                let [q, r, s, t] = [rib(i, false), rib(i, true), rib(i + 1., true), rib(i + 1., false)];
                b.quad(Mat::PAINT, q, r, s, t, skin, 2.);
                b.quad(Mat::PAINT, t, s, r, q, if n == 2. { 0xd5dad8 } else { skin }, 2.);
            }
        }
        block(Mat::PAINT, top + k * (run + 0.5), (near + far) / 2., foot + 0.02, 0.6, 0.02, far - near, 0xe7b53a);
    }
    // The passage into the hall.
    block(Mat::BASE, mid, 0.05, (floor + head) / 2., half * 2. - 0.4, head - floor, 0.06, 0x3b4346);
    block(Mat::GLASS, mid, 0.1, floor + 1.2, half * 2. - 0.6, 2.4, 0.03, 0xb5cdca);
    for i in js::range_to(0., 6.) {
        block(Mat::STEEL, mid + (i / 6. - 0.5) * (half * 2. - 0.5), 0.12, floor + 1.3, 0.09, 2.6, 0.08, 0xb4b9b7);
    }
}

/// Sindaebang after its rebuilding (#21408, #24232, #20702): pale metal
/// cassettes that curve in under the platform, and a round roof with green
/// glass strips over the gabled one.
fn shell(b: &Batch, st: &Platform, x: &dyn Fn(f64) -> f64, f: f64, sill: f64, head: f64, radius: f64) {
    const METAL: u32 = 0xc9cbcb;
    const ROOF: u32 = 0xc6c2b4;
    const SEAM: u32 = 0x8e9393;
    const OUT: f64 = -1.3;
    let (a, z) = (st.d - st.half, st.d + st.half);
    let bays = js::round(2. * st.half / 4.2);
    let pitch = (z - a) / bays;
    let skirt =
        [P(x(-0.15), -2.1), P(x(-0.85), -1.95), P(x(-1.18), -1.45), P(x(OUT), -0.7), P(x(OUT), f + sill - 0.1), P(x(-0.14), f + sill)];
    b.sweep(Mat::PAINT, a, z, &skirt, METAL, 2., 3.2);
    for i in js::range_to(0., bays) {
        let d = a + i * pitch;
        for w in skirt[..5].windows(2) {
            b.rod(Mat::PAINT, b.coord(d, w[0][0], w[0][1]), b.coord(d, w[1][0], w[1][1]), 0.035, SEAM, 0.);
        }
    }
    for y in [-0.7, 0.35, 1.4] {
        b.pipe(Mat::PAINT, a, z, x(OUT - 0.005), y, 0.018, SEAM);
    }
    // Lintel above the windows, then a quarter of an ellipse up to the ridge.
    let spring = f + head + 0.5;
    let crown = 8.75;
    b.sweep(Mat::PAINT, a, z, &[P(x(-0.14), f + head), P(x(OUT), f + head + 0.05), P(x(OUT), spring)], METAL, 2., 3.2);
    let n = 9.;
    let arc = |i: f64| {
        let k = i / n * HALF;
        P(x(OUT + (radius - OUT) * (1. - js::cos(k))), spring + (crown - spring) * js::sin(k))
    };
    for i in js::range(0., n) {
        let (p, q) = (arc(i), arc(i + 1.));
        for j in js::range(0., bays) {
            let green = j % 8. == 5. && i < n - 2.;
            let (key, color) = if green { (Mat::PAINT, 0x4c8378) } else { (Mat::BASE, ROOF) };
            b.sweep(key, a + j * pitch, a + (j + 1.) * pitch, &[p, q], color, 2., 6.);
        }
        for j in js::range_to(0., bays) {
            let d = a + j * pitch;
            b.rod(Mat::PAINT, b.coord(d, p[0], p[1]), b.coord(d, q[0], q[1]), 0.045, SEAM, 0.);
        }
        b.pipe(Mat::PAINT, a, z, p[0], p[1], 0.02, 0xa9aaa3);
    }
    // The gable ends between the round roof and the platform roof.
    for d in [a, z] {
        for i in js::range(0., n) {
            let (p, q) = (arc(i), arc(i + 1.));
            let low = |v: f64, y: f64| js::min(y, 5.1 + (js::abs(v - x(-0.62)) / (radius + 0.62)) * 2.7);
            b.quad(
                Mat::PAINT,
                b.coord(d, p[0], low(p[0], p[1])),
                b.coord(d, q[0], low(q[0], q[1])),
                b.coord(d, q[0], q[1]),
                b.coord(d, p[0], p[1]),
                METAL,
                2.,
            );
        }
    }
}
