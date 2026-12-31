//! Stairs beside the viaduct at the elevated stations of Line 2. Two flights
//! on one pavement climb towards each other to the same landing of the hall:
//! exits 7 and 8 of Ttukseom (18466, 20695, 29767, 31737), exits 1 and 4 of
//! Guui (19334, 19872, 28301, 29770). The feet follow the numbered entrances
//! of OSM. Where the carriageway of the map covers one, foot and landing are
//! moved sideways to the pavement beyond it. The other flights repeat the photographed ones, and heights and
//! sizes are estimates in metres. Exit 4 of Hanyang University is a footbridge
//! over the pavement to a door in the wall (25862, 28632, OSM 187161239).
use super::line2_finish::LINE_TWO_HALL;
use super::lot::paved;
use crate::canvas::{Align, Baseline, Font, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::konkuk::HALL_HALF;
use crate::scene::land::{Land, SideTrack};
use crate::scene::street_finish::{SIDEWALK, street_materials};
use crate::scene::subway_entrances::Entrance;
use crate::scene::verge::{VergeLand, verge_land};
use crate::scene::wayside::cross_section;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
enum Roof {
    /// Two escalators below a flat grey hood and a pale sloping roof.
    Slab,
    /// Steps under a barrel of blue-green sheet.
    Arch,
    /// Escalators in a box of green glass.
    Glass,
    /// Steps in the open, with a flat glass roof over the upper half.
    Open,
}
struct Exit {
    station: &'static str,
    code: &'static str,
    number: &'static str,
    foot: [f64; 2],
    /// Where the way turns into the hall.
    landing: [f64; 2],
    roof: Roof,
}
const fn exit(station: &'static str, code: &'static str, number: &'static str, foot: [f64; 2], landing: [f64; 2], roof: Roof) -> Exit {
    Exit { station, code, number, foot, landing, roof }
}
static EXITS: [Exit; 16] = [
    exit("뚝섬", "210", "1", [6049.5, 2030.5], [6068.5, 2037.5], Roof::Slab),
    exit("뚝섬", "210", "2", [6085.4, 2044.2], [6067.5, 2039.3], Roof::Arch),
    exit("뚝섬", "210", "3", [6209.8, 2094.7], [6228., 2102.], Roof::Arch),
    exit("뚝섬", "210", "4", [6272.5, 2119.2], [6228., 2102.], Roof::Slab),
    exit("뚝섬", "210", "5", [6248.5, 2148.], [6212.8, 2139.], Roof::Slab),
    exit("뚝섬", "210", "6", [6195.1, 2128.4], [6214., 2136.], Roof::Arch),
    exit("뚝섬", "210", "7", [6074.5, 2082.2], [6056.2, 2073.1], Roof::Arch),
    exit("뚝섬", "210", "8", [6036.4, 2062.5], [6055.2, 2075.1], Roof::Slab),
    exit("구의", "213", "1", [9466.9, 3217.8], [9507., 3205.], Roof::Glass),
    exit("구의", "213", "4", [9473.8, 3242.3], [9512., 3230.], Roof::Slab),
    exit("구의", "213", "2", [9633.6, 3167.7], [9594., 3180.], Roof::Glass),
    exit("구의", "213", "3", [9644.5, 3188.7], [9604., 3201.], Roof::Slab),
    // Guro Digital Complex (28528). The viaduct is on the left of who climbs.
    exit("구로디지털단지", "232", "1", [-6706.6, 8987.3], [-6681.7, 8991.9], Roof::Open),
    // Konkuk University (1378, 4716, 7603). The strips beside the hall in the
    // outline of the station, OSM 628519406, give the way they climb.
    exit("건대입구", "212", "2", [8171.2, 2870.6], [8124., 2850.], Roof::Slab),
    exit("건대입구", "212", "5", [8163.3, 2899.], [8138.7, 2889.5], Roof::Slab),
    exit("건대입구", "212", "6", [7990.8, 2824.6], [8010.8, 2833.1], Roof::Slab),
];
const WIDE: f64 = 1.95;
/// Hall floor below the rail, as in line2_elevated.
const FLOOR: f64 = -4.8;
const GREY: u32 = 0x85888a;
const FRAME: u32 = 0x9aa1a2;
const CONCRETE: u32 = 0xaeaba2;

/// Whether the mouth of the exit table gives way to the stairs built here.
pub fn viaduct_stairs(station: &str, number: &str) -> bool {
    // Exit 1 of Konkuk University is the walkway of line2_walls.rs.
    !WEB_LOOK && (EXITS.iter().any(|e| e.station == station && e.number == number) || (station, number) == ("건대입구", "1"))
}
/// Whether a post of this radius stands on one of these stairs or before it.
pub fn at_viaduct_stairs(x: f64, z: f64, radius: f64) -> bool {
    !WEB_LOOK
        && EXITS.iter().any(|e| {
            let (dx, dz) = (e.landing[0] - e.foot[0], e.landing[1] - e.foot[1]);
            let long = js::hypot(&[dx, dz]);
            let (px, pz) = (x - e.foot[0], z - e.foot[1]);
            let along = (px * dx + pz * dz) / long;
            along > -3. - radius && along < js::min(long, 18.) + radius && js::abs(px * dz - pz * dx) / long < WIDE + 0.4 + radius
        })
}

/// Exits 2 and 3 of Sindaebang. They leave the second footbridge over
/// Dorimcheon the way 1 and 4 leave the first one (18980, 20702, 24232), turned
/// round. The feet are OSM nodes 3404818455 and 3404818456, the rest an estimate.
pub fn more_entrances() -> Vec<Entrance<'static>> {
    if WEB_LOOK {
        return Vec::new();
    }
    let one = |node, exit, x, z| Entrance {
        x,
        z,
        yaw: 1.964324 - PI,
        width: 3.16,
        length: 7.5,
        roof: "slab",
        wall: "granite",
        exit,
        node,
        station: "신대방",
        en: "Sindaebang",
        tint: 9410201,
        above: true,
        curb: false,
        apron: [0.35, 0.8, 2.4, 0.8],
    };
    vec![one("3404818455", "2", -5746.37, 8746.64), one("3404818456", "3", -5766.57, 8725.34)]
}

fn both(b: &Batch, key: Mat, p: [Vector3; 4], color: u32, tile: f64) {
    b.quad(key, p[0], p[1], p[2], p[3], color, tile);
    b.quad(key, p[3], p[2], p[1], p[0], color, tile);
}
/// Frame of one flight: metres along it from its foot, metres away from the
/// middle towards the street, and the level.
struct Way<'a> {
    b: &'a Batch,
    land: Option<Arc<VergeLand>>,
    start: f64,
    along: f64,
    middle: f64,
    side: f64,
    street: f64,
    /// Street end under the elevated hall. Zero except at Guro Digital 1.
    inset: f64,
}
impl Way<'_> {
    fn axis(&self, t: f64) -> f64 {
        if self.inset == 0. {
            return self.middle;
        }
        self.middle - self.side * self.inset * (1. - (t / GURO_MERGE).clamp(0., 1.))
    }
    fn at(&self, t: f64, o: f64, y: f64) -> Vector3 {
        let p = self.b.coord(self.start + self.along * t, self.axis(t) + self.side * o, 0.);
        v3(p.x, y, p.z)
    }
    fn ground(&self, t: f64, o: f64) -> f64 {
        let p = self.at(t, o, 0.);
        self.land.as_ref().and_then(|l| l.ground.as_ref()).map_or(self.street, |g| g(p.x, p.z))
    }
    fn free(&self, t: f64, o: f64, radius: f64) -> bool {
        let p = self.at(t, o, 0.);
        self.land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_none_or(|f| f(p.x, p.z, radius))
    }
    /// Upright or sloping strip along the way between two levels.
    fn strip(&self, key: Mat, o: f64, [t0, t1]: [f64; 2], low: [f64; 2], high: [f64; 2], color: u32) {
        both(self.b, key, [self.at(t0, o, low[0]), self.at(t1, o, low[1]), self.at(t1, o, high[1]), self.at(t0, o, high[0])], color, 1.6);
    }
    fn plate(&self, key: Mat, [o0, o1]: [f64; 2], [t0, t1]: [f64; 2], y: [f64; 2], color: u32) {
        both(self.b, key, [self.at(t0, o0, y[0]), self.at(t0, o1, y[0]), self.at(t1, o1, y[1]), self.at(t1, o0, y[1])], color, 1.6);
    }
    /// A solid slab across the way.
    fn slab(&self, key: Mat, across: [f64; 2], along: [f64; 2], [low, high]: [f64; 2], color: u32) {
        for y in [low, high] {
            self.plate(key, across, along, [y, y], color);
        }
        for o in across {
            self.strip(key, o, along, [low, low], [high, high], color);
        }
        for t in along {
            both(self.b, key, [self.at(t, across[0], low), self.at(t, across[1], low), self.at(t, across[1], high), self.at(t, across[0], high)], color, 1.6);
        }
    }
}

/// Printed face as someone sees it who walks up the way.
fn sign(way: &Way, key: Mat, t: f64, o: f64, y: f64, wide: f64, high: f64) {
    let (p, q) = (way.at(t, o, y), way.at(t + 1., o, y));
    let (fx, fz) = (q.x - p.x, q.z - p.z);
    let long = js::hypot(&[fx, fz]);
    let (rx, rz) = (-fz / long * wide / 2., fx / long * wide / 2.);
    let at = |k: f64, up: f64| v3(p.x + rx * k, y + up * high / 2., p.z + rz * k);
    way.b.quad_uv(key, [(at(-1., -1.), [0., 0.]), (at(1., -1.), [1., 0.]), (at(1., 1.), [1., 1.]), (at(-1., 1.), [0., 1.])], WHITE);
}
fn font(px: f64) -> Font {
    Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, px)
}
fn hood_board(b: &Batch, st: &Platform, number: &str) -> Mat {
    let id = format!("Seoul station front exit board {} {number}", st.stop.code);
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(1024., 112., |g, w, h| {
            g.set_fill_style(css("#75787a"));
            g.fill_rect(0., 0., w, h);
            g.set_text_align(Align::Center);
            g.set_text_baseline(Baseline::Middle);
            g.set_fill_style(css("#2f9a62"));
            g.begin_path();
            g.ellipse(70., h / 2., 34., 34., 0., 0., 2. * PI);
            g.fill();
            g.set_fill_style(css("#f3f4f2"));
            g.set_font(font(24.));
            g.fill_text("2호선", 70., h / 2. + 2., 60.);
            g.set_font(font(62.));
            g.fill_text(&st.stop.name, w * 0.44, h / 2. + 3., 240.);
            g.set_font(font(28.));
            g.fill_text(&st.stop.en, w * 0.66, h / 2. + 3., 220.);
            g.set_fill_style(css("#e6b23a"));
            g.set_font(font(66.));
            g.fill_text(number, w - 70., h / 2. + 3., None);
        });
        b.kit.set(&id, Material { map: Some(Arc::new(map)), roughness: 0.55, ..Material::standard() });
    }
    key
}
fn pillar_board(b: &Batch, st: &Platform, number: &str) -> Mat {
    let id = format!("Seoul station front exit pillar {} {number}", st.stop.code);
    let key = mat(&id);
    if !b.kit.has(key) {
        let map = canvas_map(160., 800., |g, w, h| {
            g.set_fill_style(css("#2b7f88"));
            g.fill_rect(0., 0., w, h);
            g.set_fill_style(css("#e9b83c"));
            g.fill_rect(0., 0., w, 120.);
            g.set_text_align(Align::Center);
            g.set_text_baseline(Baseline::Middle);
            // Plain front view of a train.
            g.set_fill_style(css("#26272a"));
            g.fill_rect(48., 24., 64., 62.);
            g.set_fill_style(css("#e9b83c"));
            g.fill_rect(58., 36., 44., 22.);
            g.set_font(font(96.));
            g.fill_text(number, w / 2., 186., None);
            g.set_fill_style(css("#f3f5f3"));
            g.set_font(font(92.));
            for (i, t) in st.stop.name.chars().enumerate() {
                g.fill_text(t.encode_utf8(&mut [0; 4]), w / 2., 310. + i as f64 * 104., None);
            }
        });
        b.kit.set(&id, Material { map: Some(Arc::new(map)), roughness: 0.55, ..Material::standard() });
    }
    key
}

/// Everything here belongs to one station and is drawn once for both platforms.
pub fn viaduct_exits(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    let c = &*b.course;
    if WEB_LOOK || c.line.code != "K2" {
        return;
    }
    if st.stop.code == "209" {
        return hanyang_bridge(b, st, lo, hi);
    }
    // How far the hall has to reach beyond its glazed part, at either end.
    let mut wings = [0f64; 2];
    for e in EXITS.iter().filter(|e| e.code == st.stop.code) {
        if let Some(arrival) = flight(b, st, e, lo, hi) {
            let t = arrival - st.d;
            let k = (t > 0.) as usize;
            wings[k] = js::max(wings[k], js::abs(t) + 3.4);
        }
    }
    if st.stop.code == "232" {
        let reach = guro_wall(b, st, lo, hi);
        let k = (reach > 0.) as usize;
        wings[k] = js::max(wings[k], js::abs(reach));
    }
    let hall = if st.stop.code == "212" { HALL_HALF } else { LINE_TWO_HALL };
    for (k, reach) in wings.into_iter().enumerate() {
        if reach > hall + 1. {
            wing(b, st, lo, hi, hall, if k == 0 { -1. } else { 1. }, js::min(reach, st.half + 8.));
        }
    }
}
/// 건대입구 2번 계단 앞의 바닥. 길가에서 계단까지 회색 블록이 한 바닥으로 깔려 있다(53703). 지도의 보도는 땅보다 0.3 m
/// 높은데 계단은 땅에 서 있어, 그 사이에 맨땅과 보도의 비탈이 얼룩처럼 드러났다. 보도의 가장자리에서 땅까지 천천히
/// 내려가게 깐다. 까는 넓이와 기울기는 추정이다.
struct Front<'a> {
    land: &'a dyn Land,
    foot: [f64; 2],
    /// 계단을 오르는 쪽.
    ahead: [f64; 2],
    edges: Vec<SideTrack>,
}
impl<'a> Front<'a> {
    /// 땅 위로 띄우는 높이와, 가장자리의 높이를 지키는 폭, 땅까지 내려가는 폭.
    const RISE: f64 = 0.03;
    const FLAT: f64 = 0.6;
    const RAMP: f64 = 4.;
    /// 첫 단(0.17 m)이 묻히지 않는 높이와, 계단에서 멀어지며 그보다 높아져도 되는 기울기.
    const STEP: f64 = 0.15;
    const LEAN: f64 = 0.35;
    /// 바닥 조각의 크기. 계단을 따라 앞뒤로, 옆으로 까는 범위.
    const CUT: f64 = 0.6;
    const ALONG: [f64; 2] = [-12., 4.8];
    const ACROSS: [f64; 2] = [-4.2, 9.];
    fn new(land: &'a dyn Land) -> Option<Self> {
        let e = EXITS.iter().find(|e| (e.code, e.number) == ("212", "2"))?;
        let (dx, dz) = (e.landing[0] - e.foot[0], e.landing[1] - e.foot[1]);
        let long = js::hypot(&[dx, dz]);
        let [x, z] = e.foot;
        let edges = land.pavement_edges([x - 20., z - 20., x + 20., z + 20.]);
        Some(Self { land, foot: e.foot, ahead: [dx / long, dz / long], edges })
    }
    fn at(&self, t: f64, o: f64) -> [f64; 2] {
        let ([x, z], [dx, dz]) = (self.foot, self.ahead);
        [x + dx * t - dz * o, z + dz * t + dx * o]
    }
    /// 이 자리의 윗면과, 길가의 보도 위인지.
    fn level(&self, t: f64, o: f64) -> (f64, bool) {
        let [x, z] = self.at(t, o);
        let street = self.land.paving(x, z);
        if street.is_finite() {
            // 보도 밑으로 살짝 넣는다.
            return (street - 0.004, true);
        }
        let low = self.land.ground(x, z) + Self::RISE;
        let slopes = self.edges.iter().map(|e| {
            let (u, v) = (e.u - e.x, e.v - e.z);
            let k = js::max(0., js::min(1., ((x - e.x) * u + (z - e.z) * v) / js::max(u * u + v * v, 1e-9)));
            let away = js::hypot(&[x - e.x - u * k, z - e.z - v * k]);
            let down = js::max(0., js::min(1., (Self::RAMP - away) / (Self::RAMP - Self::FLAT)));
            low + (e.y + (e.h - e.y) * k - low) * down
        });
        let top = slopes.fold(low, js::max);
        let from_steps = js::hypot(&[js::max(0., -1.5 - t), js::max(0., js::abs(o) - WIDE - 0.25)]);
        (js::min(top, low - Self::RISE + Self::STEP + Self::LEAN * from_steps), false)
    }
    /// 까는 조각들. `roof`는 그 자리의 건물 지붕, `road`는 차도인지 답한다.
    fn cells(&self, roof: &dyn Fn(f64, f64) -> f64, road: &dyn Fn(f64, f64) -> bool) -> Vec<[Vector3; 4]> {
        let cuts = |[a, b]: [f64; 2]| js::range_to(0., js::round((b - a) / Self::CUT)).map(|i| a + Self::CUT * i).collect::<Vec<_>>();
        let (ts, os) = (cuts(Self::ALONG), cuts(Self::ACROSS));
        let mut out = vec![];
        for t in ts.windows(2) {
            for o in os.windows(2) {
                let corners = [[t[0], o[0]], [t[1], o[0]], [t[1], o[1]], [t[0], o[1]]];
                let spots = corners.map(|[t, o]| self.at(t, o));
                let shut = |x: f64, z: f64| road(x, z) || self.land.rounded_off(x, z) || self.land.water(x, z) || self.land.on_track(x, z, 1., 1., 0.);
                let steps = corners.iter().all(|[t, o]| *t > -1.5 && js::abs(*o) < WIDE + 0.25);
                if steps || spots.iter().any(|[x, z]| shut(*x, *z)) || spots.iter().all(|[x, z]| roof(*x, *z) > f64::NEG_INFINITY) {
                    continue;
                }
                let tops = corners.map(|[t, o]| self.level(t, o));
                if tops.iter().all(|top| top.1) {
                    continue;
                }
                out.push([0, 1, 2, 3].map(|i| v3(spots[i][0], tops[i].0, spots[i][1])));
            }
        }
        out
    }
}
/// `tile`은 `cityscape`의 176 m 칸이다.
pub fn stairs_front(b: &Batch, land: &dyn Land, tile: (i32, i32), roof: &dyn Fn(f64, f64) -> f64, road: &OnStreet) {
    if WEB_LOOK || b.course.line.code != "K2" {
        return;
    }
    let Some(front) = Front::new(land).filter(|f| f.foot.map(|v| (v / 176.).floor() as i32) == [tile.0, tile.1]) else { return };
    street_materials(&b.kit);
    let [x, z] = front.foot;
    let tone = crate::scene::props::placing::paving(v3(x, 0., z)).blocks;
    for [p, q, r, s] in front.cells(roof, &|x, z| road(x, z, 0.)) {
        paved(b, SIDEWALK, [p, q, r], tone);
        paved(b, SIDEWALK, [p, r, s], tone);
    }
}
/// The hall floor and its walls between the glazed part and the stairs.
fn wing(b: &Batch, st: &Platform, lo: f64, hi: f64, hall: f64, k: f64, reach: f64) {
    let (p, q) = (st.d + k * hall, st.d + k * reach);
    let (a, z) = (js::min(p, q), js::max(p, q));
    b.sweep(Mat::CEMENT, a, z, &[P(lo, FLOOR - 0.5), P(lo, FLOOR), P(hi, FLOOR), P(hi, FLOOR - 0.5), P(lo, FLOOR - 0.5)], CONCRETE, 2.4, 3.2);
    for (wall, s) in [(lo, -1.), (hi, 1.)] {
        let x = |out: f64| wall + s * out;
        b.sweep(Mat::CEMENT, a, z, &[P(x(0.), FLOOR), P(x(0.), -1.2)], 0x9d988e, 2.4, 3.2);
        b.sweep(Mat::CEMENT, a, z, &[P(x(-0.2), -1.2), P(x(-0.2), FLOOR)], 0xc9c6ba, 2.4, 3.2);
        let n = js::ceil((z - a) / 5.);
        for i in js::range(0., n) {
            let d = a + (i + 0.5) * (z - a) / n;
            b.box_(Mat::BASE, d, x(0.01), -2.3, 0.05, 0.95, 2.6, 0x33414a);
            b.box_(Mat::GLASS, d, x(0.045), -2.3, 0.02, 0.95, 2.6, 0x8fa6ad);
            b.box_(Mat::STEEL, d, x(0.06), -2.3, 0.05, 0.95, 0.06, 0xa3a7a4);
        }
    }
    b.box_(Mat::CEMENT, q, (lo + hi) / 2., (FLOOR - 1.2) / 2., hi - lo, -1.2 - FLOOR, 0.2, 0x9d988e);
}

/// Returns where the way enters the hall.
fn flight(b: &Batch, st: &Platform, e: &Exit, lo: f64, hi: f64) -> Option<f64> {
    #[cfg(test)]
    if guro_glass_rails(e) {
        tests::GURO_WALLS.with(|p| p.set(Some([lo, hi])));
    }
    let c = &*b.course;
    let near = |p: [f64; 2]| cross_section(c, p[0], p[1], st.d);
    let ((start, lateral), (end, _)) = (near(e.foot), near(e.landing));
    let side = js::sign(lateral - (lo + hi) / 2.);
    let wall = if side < 0. { lo } else { hi };
    let street = c.frame(st.d).y + st.ground.map_or(-9., |g| g - c.frame(st.d).y);
    let mut way = Way { b, land: verge_land(c), start, along: js::sign(end - start), middle: 0., side, street, inset: 0. };
    let near_end = js::abs(end - start);
    let wide = WIDE + 0.3;
    let mapped = js::max(side * (lateral - wall), wide + 0.3);
    // The model of the street may leave less room than the pavement has.
    let out = [0., -0.5, 0.5, -1., 1., -1.5, 1.5, -2., 2., -3.].into_iter().map(|k| mapped + k).filter(|o| *o >= wide + 0.3).find(|o| {
        way.middle = wall + side * o;
        // The wall belongs to the upper hall. Projecting its clearance
        // down to the pavement pushed exit 1 into the road at t=6 m.
        // Keep the mapped foot on the pavement and rejoin the same
        // landing axis above it. The old width and clearance probes follow it.
        if guro_glass_rails(e) {
            let inset = side * (way.middle - lateral);
            way.inset = if (0. ..=1.25).contains(&inset) { inset } else { 0. };
        }
        [0., 2., 4., 6.].into_iter().all(|t| [-WIDE, 0., WIDE].into_iter().all(|u| way.free(t, u, 0.2)))
    })?;
    way.middle = wall + side * out;
    let grounds = [-WIDE, 0., WIDE].map(|o| way.ground(0., o));
    let base = js::max_of(grounds) + 0.34;
    let floor = c.frame(end).y + FLOOR;
    let rise = floor - base;
    // Ttukseom stands so high here that only steep stairs reach its hall in time.
    let run = rise * js::max(1.6, js::min(1.8, (near_end - 2.4) / rise));
    if !(1.5..14.5).contains(&rise) {
        return None;
    }
    if way.inset > 0. {
        // Keep the wider entrance slabs off the road too. Where the lower
        // flight reaches under the hall, allow for the fascia and headroom.
        if run < GURO_MERGE
            || ![-1.5, -1.15, -0.75, -0.45, 0., 0.2].into_iter().all(|t| {
                [-WIDE - 0.25, 0., WIDE + 0.25].into_iter().all(|o| way.free(t, o, 0.2))
            })
            || !(0..=28).all(|i| {
                let t = f64::from(i) / 2.;
                let under = side * (way.axis(t) - wall) < WIDE + 0.25;
                let soffit = c.frame(start + way.along * t).y + FLOOR - 0.5;
                !under || soffit - (base + rise * t / run) > 3.2
            })
        {
            return None;
        }
    }
    let long = js::max(near_end, run + 2.4);
    let end = start + way.along * long;
    let way = &way;
    let level = |t: f64| base + rise * js::max(0., js::min(1., t / run));
    mouth(way, st, e, base);
    // Keep the original sign if a bridge pier prevents the number totem at this foot.
    if guui_glass(e) && way.free(-0.9, WIDE + 0.75, 0.25) {
        guui_hood(way, base, level(GUUI_JOIN));
    } else {
        hood(way, st, e, base);
    }
    // 건대입구 2번은 지붕만 같고, 밑은 폭을 다 쓰는 계단이다. 에스컬레이터가 없다(21306, 32576).
    let on_foot = (e.code, e.number) == ("212", "2");
    let glass_rails = guro_glass_rails(e);
    steps(way, if on_foot { Roof::Open } else { e.roof }, rise, run, base, glass_rails);
    let kerb = if glass_rails { GURO_KERB } else { 0.95 };
    // Stringers, closed down to the pavement where nobody could walk below.
    let low = |t: f64, o: f64| if level(t) - way.ground(t, o) < 2.4 { js::min(way.ground(t, o), base) - 0.4 } else { level(t) - 0.75 };
    let n = js::ceil(run / 1.2);
    for o in [-WIDE, WIDE] {
        for i in js::range(0., n) {
            let (t0, t1) = (run * i / n, run * (i + 1.) / n);
            let deep = low((t0 + t1) / 2., o) - level((t0 + t1) / 2.);
            way.strip(Mat::CEMENT, o, [t0, t1], [level(t0) + deep, level(t1) + deep], [level(t0) + kerb, level(t1) + kerb], CONCRETE);
        }
    }
    way.plate(Mat::CEMENT, [-WIDE, WIDE], [2.4, run], [level(2.4) - 0.75, floor - 0.75], CONCRETE);
    // The level way along the wall to the door of the hall.
    let far = long + 1.6;
    way.slab(Mat::CEMENT, [-WIDE, WIDE], [run, far], [floor - 0.5, floor], CONCRETE);
    for o in [-WIDE, WIDE] {
        // The inner side is open at the door.
        let stop = if o < 0. { long - 1.6 } else { far };
        way.strip(Mat::CEMENT, o, [run, stop], [floor, floor], [floor + 0.95, floor + 0.95], CONCRETE);
    }
    way.slab(Mat::CEMENT, [-WIDE, WIDE], [far - 0.12, far], [floor, floor + 2.85], CONCRETE);
    cover(way, e.roof, &level, run, far, long);
    for t in js::through(run * 0.62, far, 7.5) {
        let foot = js::min(way.ground(t, 0.), level(t));
        if way.free(t, 0., 0.5) && level(t) - foot > 2.4 {
            b.rod(Mat::CEMENT, way.at(t, 0., foot - 0.4), way.at(t, 0., level(t) - 0.7), 0.42, 0xb9b7ae, 0.);
        }
    }
    // Link through the wall of the hall.
    let gap = [-out, -WIDE];
    let door = [long - 1.6, long + 1.6];
    way.slab(Mat::CEMENT, gap, door, [floor - 0.5, floor], CONCRETE);
    way.slab(Mat::CEMENT, gap, door, [floor + 2.6, floor + 2.85], CONCRETE);
    for t in door {
        both(b, Mat::CEMENT, [way.at(t, gap[0], floor), way.at(t, gap[1], floor), way.at(t, gap[1], floor + 2.6), way.at(t, gap[0], floor + 2.6)], CONCRETE, 1.6);
    }
    way.strip(Mat::BASE, -out + 0.12, door, [floor, floor], [floor + 2.6, floor + 2.6], 0x34393b);
    Some(end)
}
/// Two steps, the paving, the guide strip and the pillar with the number.
fn mouth(way: &Way, st: &Platform, e: &Exit, base: f64) {
    for (i, reach) in [1.5, 1.15].into_iter().enumerate() {
        let top = base - 0.17 * (1. - i as f64);
        let low = js::min(way.ground(-reach, 0.), base - 0.34) - 0.3;
        way.slab(Mat::GRANITE, [-WIDE - 0.25, WIDE + 0.25], [-reach, 0.2], [low, top], 0xa9a7a1);
    }
    way.plate(Mat::PAINT, [-WIDE + 0.2, WIDE - 0.2], [-0.75, -0.45], [base + 0.01, base + 0.01], 0xe7b53a);
    let (o, t) = (WIDE + 0.75, -0.9);
    if !way.free(t, o, 0.25) {
        return;
    }
    let ground = way.ground(t, o);
    let key = pillar_board(way.b, st, e.number);
    way.b.rod(Mat::STEEL, way.at(t, o, ground - 0.2), way.at(t, o, ground + 1.3), 0.07, 0x8d9293, 0.);
    way.slab(Mat::PAINT, [o - 0.21, o + 0.21], [t - 0.21, t + 0.21], [ground + 1.3, ground + 3.4], 0x2b7f88);
    way.slab(Mat::PAINT, [o - 0.213, o + 0.213], [t - 0.213, t + 0.213], [ground + 3.085, ground + 3.405], 0xe9b83c);
    sign(way, key, t - 0.22, o, ground + 2.35, 0.42, 2.1);
}
// Guro Digital Complex 1 (28528): polished tubes on either edge, glass below.
// The street sets the lower alignment. The upper hall fixes the landing.
// The length over which they meet is an estimate.
const GURO_MERGE: f64 = 14.;
const GURO_KERB: f64 = 0.24;
const GURO_RAILS: [f64; 3] = [0.55, 0.74, 0.93];
const GURO_RETURN: f64 = -0.28;

fn guro_glass_rails(e: &Exit) -> bool {
    (e.code, e.number, e.roof) == ("232", "1", Roof::Open)
}

fn guro_level(t: f64, rise: f64, run: f64, base: f64) -> f64 {
    base + rise * t.max(0.) / run
}

fn guro_rails(way: &Way, rise: f64, run: f64, base: f64) {
    let sheet = mat("dangsan-skylight");
    let [low, _, high] = GURO_RAILS;
    // Match the stringer subdivisions on curves.
    let n = js::ceil(run / 1.2);
    for o in [-WIDE, WIDE] {
        let level = |t| guro_level(t, rise, run, base);
        let at = |t, h| way.at(t, o, level(t) + h);
        let steel = |a, b, r| way.b.rod(Mat::STEEL, a, b, r, 0xc3cbcf, 0.);
        let rails = |a, b| {
            for (i, h) in GURO_RAILS.into_iter().enumerate() {
                steel(at(a, h), at(b, h), if i == 2 { 0.031 } else { 0.02 });
            }
        };
        rails(GURO_RETURN, 0.);
        steel(at(GURO_RETURN, low), at(GURO_RETURN, high), 0.026);
        steel(at(0., GURO_KERB), at(0., high), 0.023);
        for i in js::range(0., n) {
            let (a, b) = (run * i / n, run * (i + 1.) / n);
            let edge = |h| [level(a) + h, level(b) + h];
            way.strip(sheet, o, [a, b], edge(GURO_KERB), edge(low), 0x8daea6);
            rails(a, b);
            steel(at(b, GURO_KERB), at(b, high), 0.023);
        }
    }
}

fn steps(way: &Way, roof: Roof, rise: f64, run: f64, base: f64, glass_rails: bool) {
    let n = js::ceil(rise / 0.168);
    let (tread, riser) = (run / n, rise / n);
    // Lanes across the way from the wall to the street.
    let lanes: &[(f64, f64, bool)] = if matches!(roof, Roof::Arch | Roof::Open) { &[(-WIDE, WIDE, false)] } else { &[(-1.6, -0.3, true), (0.3, 1.6, true)] };
    for &(from, to, moving) in lanes {
        for i in js::range(0., n) {
            let (y, t) = (base + riser * i, tread * i);
            let (top, face) = if moving { (0x4a4d4f, 0x2c2f31) } else { (0xb1aea6, 0x97948c) };
            both(way.b, Mat::GRANITE, [way.at(t, from, y), way.at(t, to, y), way.at(t, to, y + riser), way.at(t, from, y + riser)], face, 1.6);
            way.plate(Mat::GRANITE, [from, to], [t, t + tread], [y + riser, y + riser], top);
        }
        if moving {
            for o in [from - 0.12, to + 0.12] {
                way.strip(Mat::STEEL, o, [-0.7, run], [base, base + rise], [base + 0.82, base + rise + 0.9], 0xb3b8b9);
                way.b.rod(Mat::RUBBER, way.at(-0.8, o, base + 0.9), way.at(0.3, o, base + 0.98), 0.045, 0x1f2224, 0.);
                way.b.rod(Mat::RUBBER, way.at(0.3, o, base + 0.98), way.at(run, o, base + rise + 0.96), 0.045, 0x1f2224, 0.);
            }
        } else if glass_rails {
            guro_rails(way, rise, run, base);
        } else {
            for o in [from + 0.12, (from + to) / 2., to - 0.12] {
                way.b.rod(Mat::STEEL, way.at(0.2, o, base + 0.9), way.at(run, o, base + rise + 0.9), 0.03, 0x4f9470, 0.);
                for i in js::through(0.2, run, 1.8) {
                    let y = base + rise * i / run;
                    way.b.rod(Mat::STEEL, way.at(i, o, y), way.at(i, o, y + 0.9), 0.022, 0x4f9470, 0.);
                }
            }
        }
    }
    if !matches!(roof, Roof::Arch | Roof::Open) {
        for [from, to] in [[-WIDE, -1.72], [-0.18, 0.18], [1.72, WIDE]] {
            way.plate(Mat::STEEL, [from, to], [0., run], [base + 0.5, base + rise + 0.5], 0xa5aaab);
        }
    }
}
fn cover(way: &Way, roof: Roof, level: &dyn Fn(f64) -> f64, run: f64, far: f64, long: f64) {
    let sheet = mat("dangsan-skylight");
    let head = if roof == Roof::Arch { 2.05 } else { 2.75 };
    let start = match roof {
        Roof::Arch => 0.4,
        Roof::Open => run * 0.5,
        _ => 1.8,
    };
    let pieces = [[start, run], [run, far]];
    for [t0, t1] in pieces {
        let y = [level(t0) + head, level(t1) + head];
        let n = js::max(1., js::round((t1 - t0) / 2.2));
        let (glass, frame) = match roof {
            Roof::Slab | Roof::Open => (0xb9c9ca, FRAME),
            Roof::Arch => (0x7fb3a6, 0x4f8f78),
            Roof::Glass => (0x7fb0aa, 0x73807f),
        };
        for o in [-WIDE, WIDE] {
            let ends = if o < 0. && t0 == run { [t0, long - 1.6] } else { [t0, t1] };
            if roof != Roof::Open {
                way.strip(sheet, o, ends, [level(ends[0]) + 0.95, level(ends[1]) + 0.95], [level(ends[0]) + head, level(ends[1]) + head], glass);
            }
            way.b.rod(Mat::STEEL, way.at(t0, o, y[0]), way.at(t1, o, y[1]), 0.06, frame, 0.16);
        }
        for i in js::range_to(0., n) {
            let t = t0 + (t1 - t0) * i / n;
            for o in [-WIDE, WIDE] {
                way.b.rod(Mat::STEEL, way.at(t, o, level(t) + 0.9), way.at(t, o, level(t) + head), 0.045, frame, 0.09);
            }
            if roof == Roof::Arch {
                for k in js::range(0., 8.) {
                    let [p, q] = [k, k + 1.].map(|k| arc(way, t, level(t) + head, k / 8.));
                    way.b.rod(Mat::STEEL, p, q, 0.03, frame, 0.);
                }
            } else {
                way.b.rod(Mat::STEEL, way.at(t, -WIDE - 0.12, level(t) + head + 0.03), way.at(t, WIDE + 0.12, level(t) + head + 0.03), 0.05, frame, 0.1);
            }
        }
        if roof == Roof::Arch {
            for k in js::range(0., 8.) {
                let [p, q] = [k, k + 1.].map(|k| arc(way, t0, y[0], k / 8.));
                let [r, s] = [k + 1., k].map(|k| arc(way, t1, y[1], k / 8.));
                both(way.b, sheet, [p, q, r, s], 0x8fc0cb, 1.6);
            }
        } else {
            let color = if roof == Roof::Slab { 0xe6eae9 } else { 0x9cc4bf };
            way.plate(sheet, [-WIDE - 0.15, WIDE + 0.15], [t0, t1], [y[0] + 0.1, y[1] + 0.1], color);
        }
    }
}
fn arc(way: &Way, t: f64, y: f64, k: f64) -> Vector3 {
    way.at(t, -js::cos(PI * k) * WIDE, y + js::sin(PI * k) * 0.95)
}
// Guui 1 (19334, 20697): the end of the glass box leans out over the pavement.
// The rear edge meets the existing sloping roof and its first pair of posts.
const GUUI_LIP: f64 = -1.26;
const GUUI_TOE: f64 = -0.83;
const GUUI_JOIN: f64 = 1.8;
const GUUI_CURB: f64 = 0.54;
const GUUI_INNER: f64 = WIDE - 0.12;

fn guui_glass(e: &Exit) -> bool {
    (e.code, e.number, e.roof) == ("213", "1", Roof::Glass)
}

fn guui_top(t: f64, base: f64, join: f64) -> f64 {
    let front = base + 3.05;
    front + (join + 2.85 - front) * (t - GUUI_LIP) / (GUUI_JOIN - GUUI_LIP)
}

fn guui_hood(way: &Way, base: f64, join: f64) {
    let sheet = mat("dangsan-skylight");
    let top = |t| guui_top(t, base, join);
    let frame = |a, b, r| way.b.rod(Mat::STEEL, a, b, r, 0xc2caca, 0.);
    let span = [GUUI_LIP, GUUI_JOIN];
    let edge = WIDE + 0.15;
    way.plate(sheet, [-edge, edge], span, span.map(top), 0x9cc4bf);
    for s in [-1., 1.] {
        let o = s * WIDE;
        let p = |t, y| way.at(t, o, y);
        let at_roof = |t| p(t, top(t) - 0.05);
        let curb = if s < 0. { [-edge, -GUUI_INNER] } else { [GUUI_INNER, edge] };
        way.slab(Mat::GRANITE, curb, [-1.08, 0.], [base - 0.02, base + GUUI_CURB], 0xaaa7a1);
        // Break the side at the foot of the stairs, where the concrete stringer starts.
        both(way.b, sheet, [p(GUUI_TOE, base + GUUI_CURB), p(0., base + GUUI_CURB), at_roof(0.), at_roof(GUUI_LIP)], 0x7fb0aa, 1.6);
        way.strip(sheet, o, [0., GUUI_JOIN], [base + 0.95, join + 0.95], [top(0.) - 0.05, join + 2.8], 0x7fb0aa);
        for dt in [0., 0.14] {
            frame(p(GUUI_TOE + dt, base + GUUI_CURB), at_roof(GUUI_LIP + dt), 0.043);
        }
        frame(p(0., base + GUUI_CURB), at_roof(0.), 0.035);
        frame(at_roof(GUUI_LIP), at_roof(GUUI_JOIN), 0.05);
    }
    for i in 0..4 {
        let t = GUUI_LIP + (GUUI_JOIN - GUUI_LIP) * i as f64 / 4.;
        let y = top(t) - 0.064;
        frame(way.at(t, -edge, y), way.at(t, edge, y), if i == 0 { 0.06 } else { 0.034 });
    }
    let spine = |t| way.at(t, 0., top(t) - 0.09);
    frame(spine(GUUI_LIP), spine(GUUI_JOIN), 0.031);
}

/// The hood over the mouth, with the name along its front.
fn hood(way: &Way, st: &Platform, e: &Exit, base: f64) {
    if e.roof == Roof::Open {
        return;
    }
    let key = hood_board(way.b, st, e.number);
    if e.roof == Roof::Arch {
        way.slab(Mat::PAINT, [-WIDE - 0.1, WIDE + 0.1], [0.24, 0.36], [base + 2.1, base + 2.52], 0x75787a);
        return sign(way, key, 0.23, 0., base + 2.31, 3.8, 0.4);
    }
    let edge = WIDE + 0.45;
    way.slab(Mat::PAINT, [-edge, edge], [-1.5, 2.1], [base + 2.85, base + 3.27], GREY);
    sign(way, key, -1.51, 0., base + 3.06, 2. * edge - 0.1, 0.38);
    for o in [-WIDE, WIDE] {
        for t in [-0.9, 1.7] {
            way.b.rod(Mat::STEEL, way.at(t, o, base - 0.1), way.at(t, o, base + 2.86), 0.09, 0xc3c7c6, 0.18);
        }
    }
    way.slab(Mat::LAMP, [-1.2, 1.2], [0.4, 0.5], [base + 2.83, base + 2.86], 0xf5f2e4);
}

/// 고가 옆 계단이 차지하는 띠. 선로를 따라 어디부터 어디까지인지와 가운데의 가로 자리다.
/// 발치 기준이다. 구로디지털단지 1번은 고가 아래에서 바깥으로 비껴 오른다.
pub(crate) struct Climb {
    reach: [f64; 2],
    middle: f64,
}
impl Climb {
    /// 가로 `x`에 선 교각이 계단이나 사람이 드나드는 그 앞의 5 m에 닿는지. 교각의 반 폭은 1.16 m까지 본다.
    pub(crate) fn meets(&self, d: f64, x: f64) -> bool {
        const HALF: f64 = 1.16;
        d > self.reach[0] - HALF && d < self.reach[1] + HALF && js::abs(x - self.middle) < WIDE + 0.3 + HALF
    }
}
/// 거리 `d`의 교각이 비켜야 할 계단들. 교각은 앞뒤로 12 m까지 옮겨 서므로 그만큼 넓게 찾는다.
pub(crate) fn climbs_near(c: &Course, d: f64) -> Vec<Climb> {
    if WEB_LOOK || c.line.code != "K2" {
        return vec![];
    }
    // 상행은 하행이 비키는 계단을 뒤집어 본다. 교각도 그렇게 찾는다(rail_pier_site).
    if let Some(lane) = &c.track.lane {
        let at = lane.reference(d);
        let gap = crate::scene::way::gap_at(&lane.course, at);
        let turn = |k: Climb| Climb { reach: [lane.reference(k.reach[1]), lane.reference(k.reach[0])], middle: gap - k.middle };
        return climbs_near(&lane.course, at).into_iter().map(turn).collect();
    }
    let near = c.stations.iter().filter(|s| js::abs(s.d - d) < 200.);
    let all = near.flat_map(|s| EXITS.iter().filter(|e| e.code == s.stop.code).map(move |e| (s.d, e)));
    all.map(|(at, e)| {
        let (start, middle) = cross_section(c, e.foot[0], e.foot[1], at);
        let (end, _) = cross_section(c, e.landing[0], e.landing[1], at);
        let along = js::sign(end - start);
        // The stairs may need more room than the map leaves them, see `flight`.
        let far = start + along * (js::max(js::abs(end - start), 22.) + 1.6);
        let front = start - along * 5.;
        Climb { reach: [js::min(front, far), js::max(front, far)], middle }
    })
    .filter(|k| d > k.reach[0] - 16. && d < k.reach[1] + 16.)
    .collect()
}

const GURO_MOUTH: [f64; 2] = [-6655., 8991.5];

/// 구로디지털단지 6번 출구의 광장과 계단이 고가 밑을 차지하는 거리인지. 여기에는 교각을 세우지 않는다. 벽과
/// 계단의 옆벽이 선로 밑까지 올라가고, 벽 앞 광장에는 기둥이 없다(20261). 벽 앞 14 m부터 계단 끝(22 m)까지로
/// 잡으며 두 길이는 어림이다.
pub(crate) fn in_guro_stair(c: &Course, d: f64) -> bool {
    if crate::material::WEB_LOOK || !c.line.code.starts_with("K2") {
        return false;
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.code == "232") else { return false };
    let (start, _) = cross_section(c, GURO_MOUTH[0], GURO_MOUTH[1], st.d);
    (-14. ..22.).contains(&((d - start) * js::sign(st.d - start)))
}

/// Exit 6 of Guro Digital Complex (3706, 20261, 31677, OSM node 3404819664): a
/// white wall closes the end of the station below the tracks, with a wide and a
/// narrow flight behind chamfered openings. Coloured lines run over the wall.
/// Returns how far from the middle of the station the hall has to reach.
fn guro_wall(b: &Batch, st: &Platform, lo: f64, hi: f64) -> f64 {
    const WHITE_WALL: u32 = 0xe9eae6;
    let c = &*b.course;
    let (start, q) = cross_section(c, GURO_MOUTH[0], GURO_MOUTH[1], st.d);
    let (middle, half) = ((lo + hi) / 2., (hi - lo) / 2.);
    let along = js::sign(st.d - start);
    let street = st.ground.unwrap_or(c.frame(st.d).y);
    // `o` grows towards the side of the wide flight.
    let way = &Way { b, land: verge_land(c), start, along, middle, side: js::sign(q - middle), street, inset: 0. };
    let foot = way.ground(-0.5, 0.);
    let (floor, top) = (c.frame(start).y + FLOOR, c.frame(start).y - 1.7);
    let rise = floor - foot;
    if !(3. ..14.5).contains(&rise) || half < 6. {
        return 0.;
    }
    let run = rise * 1.65;
    let holes = [[-half + 1.2, -half + 4.4], [-half + 6.4, half - 1.6]];
    let head = foot + 3.1;
    let face = |[o0, o1]: [f64; 2], [y0, y1]: [f64; 2], t: f64, color: u32| {
        both(b, Mat::PAINT, [way.at(t, o0, y0), way.at(t, o1, y0), way.at(t, o1, y1), way.at(t, o0, y1)], color, 1.6);
    };
    face([-half, half], [head, top], 0., WHITE_WALL);
    for [o0, o1] in [[-half, holes[0][0]], [holes[0][1], holes[1][0]], [holes[1][1], half]] {
        face([o0, o1], [foot - 0.6, head], 0., WHITE_WALL);
    }
    for o in [-half, half] {
        way.strip(Mat::PAINT, o, [0., run + 1.], [foot - 0.8; 2], [top; 2], 0xd5d6d2);
    }
    let n = js::ceil(rise / 0.168);
    for [l, r] in holes {
        for (o, k) in [(l, 1.), (r, -1.)] {
            let p = [way.at(0., o, head), way.at(0., o + k * 0.8, head), way.at(0., o, head - 0.8)];
            both(b, Mat::PAINT, [p[0], p[1], p[2], p[0]], WHITE_WALL, 1.6);
            way.strip(Mat::PAINT, o, [0., run], [foot - 0.2, floor - 0.2], [head, floor + 2.7], 0xd9dad5);
        }
        way.plate(Mat::PAINT, [l, r], [0., run], [head, floor + 2.7], 0xc6c8c4);
        for i in js::range(0., n) {
            let (t, y) = (0.8 + (run - 0.8) * i / n, foot + rise * i / n);
            let (next, up) = (0.8 + (run - 0.8) * (i + 1.) / n, y + rise / n);
            face([l, r], [y, up], t, 0x6f6d69);
            way.plate(Mat::GRANITE, [l, r], [t, next], [up, up], 0x8f8c86);
        }
        way.plate(Mat::GRANITE, [l, r], [-0.05, 0.8], [foot + 0.02; 2], 0xa9a7a1);
        way.plate(Mat::PAINT, [l + 0.3, r - 0.3], [0.2, 0.5], [foot + 0.03; 2], 0xe7b53a);
        let rails: &[f64] = if r - l > 5. { &[0.02, 0.5, 0.98] } else { &[0.04, 0.96] };
        for k in rails {
            let o = l + (r - l) * k;
            b.rod(Mat::STEEL, way.at(0.8, o, foot + 0.95), way.at(run, o, floor + 0.95), 0.03, 0xb9bfc0, 0.);
            for t in js::through(0.8, run, 1.8) {
                let y = foot + rise * (t - 0.8) / (run - 0.8);
                b.rod(Mat::STEEL, way.at(t, o, y), way.at(t, o, y + 0.95), 0.022, 0xb9bfc0, 0.);
            }
        }
    }
    // Name band over the wide flight and the lines of the wall.
    let [l, r] = holes[1];
    face([l - 0.3, r + 0.3], [head + 0.25, head + 0.72], -0.03, 0x5f6466);
    sign(way, hood_board(b, st, "6"), -0.05, (l + r) / 2., head + 0.485, 4.2, 0.45);
    for (i, color) in [0x2f8f56, 0xe6b23a, 0x2f8f56].into_iter().enumerate() {
        let k = i as f64 * 0.32;
        let (from, to, y) = (l - 0.55 - k, r - 0.4 - k, js::min(head + 1.2 + k, top - 0.3));
        face([from, to], [y, y + 0.11], -0.02, color);
        face([from, from + 0.11], [foot + 0.5 + k, y], -0.02, color);
        let end = (0..12).map(|j| {
            let a = j as f64 * PI / 6.;
            [js::cos(a) * 0.16, js::sin(a) * 0.16]
        });
        for [u, v] in end {
            let (x, z) = (to + 0.12, y + 0.055);
            let p = [way.at(-0.02, x, z), way.at(-0.02, x + u, z + v), way.at(-0.02, x + u * 0.87 - v * 0.5, z + v * 0.87 + u * 0.5)];
            both(b, Mat::PAINT, [p[0], p[1], p[2], p[0]], color, 1.6);
        }
    }
    face([holes[0][0], holes[0][1]], [head + 1.1, head + 1.22], -0.02, 0xd9502c);
    start + along * run - st.d
}

/// Exit 4 of Hanyang University: steps from the pavement of Wangsimni-ro and
/// a short bridge to a door in the panelled wall.
fn hanyang_bridge(b: &Batch, st: &Platform, lo: f64, hi: f64) {
    const FOOT: [f64; 2] = [5772., 1149.7];
    const HEAD: [f64; 2] = [5770.3, 1133.6];
    const DOOR: [f64; 2] = [5792.1, 1131.4];
    let c = &*b.course;
    let (start, _) = cross_section(c, FOOT[0], FOOT[1], st.d);
    let (end, q) = cross_section(c, HEAD[0], HEAD[1], st.d);
    let (door, _) = cross_section(c, DOOR[0], DOOR[1], st.d);
    let side = js::sign(q - (lo + hi) / 2.);
    let wall = if side < 0. { lo } else { hi } + side * 0.26;
    let along = js::sign(end - start);
    let street = st.ground.unwrap_or(c.frame(st.d).y);
    let way = Way { b, land: verge_land(c), start, along, middle: q, side, street, inset: 0. };
    let floor = c.frame(door).y + 7.42;
    let foot = js::max(way.ground(0., 0.), way.ground(0., 1.));
    let (rise, run) = (floor - foot, js::abs(end - start) - 1.3);
    if !(1.5..11.).contains(&rise) || !way.free(0., 0., 0.5) || !way.free(run, 0., 0.5) {
        return;
    }
    let half = 1.4;
    let n = js::ceil(rise / 0.168);
    let level = |t: f64| foot + rise * js::max(0., js::min(1., t / run));
    for i in js::range(0., n) {
        let (t, y) = (run * i / n, foot + rise * i / n);
        let (next, top) = (run * (i + 1.) / n, foot + rise * (i + 1.) / n);
        both(b, Mat::GRANITE, [way.at(t, -half, y), way.at(t, half, y), way.at(t, half, top), way.at(t, -half, top)], 0x97948c, 1.6);
        way.plate(Mat::GRANITE, [-half, half], [t, next], [top, top], 0xb1aea6);
    }
    way.plate(Mat::CEMENT, [-half, half], [0., run], [foot - 0.35, floor - 0.35], CONCRETE);
    for o in [-half, half] {
        way.strip(Mat::CEMENT, o, [0., run], [foot - 0.35, floor - 0.35], [foot + 0.2, floor + 0.2], CONCRETE);
        fence(&way, [0., o, foot + 0.15], [run, o, floor + 0.05]);
    }
    // Turn into the bridge. `o` counts towards the station from here.
    let reach = js::abs(wall - q);
    let middle = js::abs(end - start) + 0.1;
    let wide = 1.5;
    let bridge = [middle - wide, middle + wide];
    let inner = -reach;
    way.slab(Mat::CEMENT, [inner, half], bridge, [floor - 0.55, floor], CONCRETE);
    way.plate(Mat::PAINT, [inner, -half], [middle - 0.15, middle + 0.15], [floor + 0.012, floor + 0.012], 0xe7b53a);
    fence(&way, [bridge[0], -half, floor], [bridge[0], inner + 0.4, floor]);
    fence(&way, [bridge[1], half, floor], [bridge[1], inner + 0.4, floor]);
    fence(&way, [bridge[0], half, floor], [bridge[1], half, floor]);
    for (t, o) in [(run * 0.6, 0.), (middle, 0.), (middle, inner / 2.)] {
        let ground = way.ground(t, o);
        if way.free(t, o, 0.5) && level(t) - ground > 1.2 {
            b.rod(Mat::CEMENT, way.at(t, o, ground - 0.5), way.at(t, o, level(t) - 0.4), 0.4, 0xb9b7ae, 0.);
        }
    }
    // The door stands back in a frame of pale panels.
    let face = |out: f64| inner + out;
    let panel = 0xd6d7d3;
    way.slab(Mat::BASE, [face(-0.1), face(0.5)], [middle - 3.4, middle - 1.9], [floor - 0.55, floor + 3.9], panel);
    way.slab(Mat::BASE, [face(-0.1), face(0.5)], [middle + 1.9, middle + 3.4], [floor - 0.55, floor + 3.9], panel);
    way.slab(Mat::BASE, [face(-0.1), face(0.5)], [middle - 1.9, middle + 1.9], [floor + 2.6, floor + 3.9], panel);
    for y in [0.9, 1.9, 2.9] {
        way.strip(Mat::BASE, face(0.505), [middle - 3.4, middle - 1.9], [floor + y; 2], [floor + y + 0.025; 2], 0x9b9d99);
        way.strip(Mat::BASE, face(0.505), [middle + 1.9, middle + 3.4], [floor + y; 2], [floor + y + 0.025; 2], 0x9b9d99);
    }
    way.strip(Mat::BASE, face(0.02), [middle - 1.9, middle + 1.9], [floor; 2], [floor + 2.6; 2], 0x2f3437);
    for t in [-1.35, -0.45, 0.45, 1.35] {
        way.slab(Mat::STEEL, [face(0.03), face(0.1)], [middle + t - 0.035, middle + t + 0.035], [floor, floor + 2.3], 0xaeb3b3);
    }
    way.strip(Mat::GLASS, face(0.06), [middle - 1.85, middle - 0.45], [floor; 2], [floor + 2.3; 2], 0x8fa9a6);
    way.strip(Mat::GLASS, face(0.06), [middle + 0.45, middle + 1.85], [floor; 2], [floor + 2.3; 2], 0x8fa9a6);
    // Its name board faces the bridge, across the way of the steps.
    let key = hood_board(b, st, "4");
    let at = |t: f64, y: f64| way.at(t, face(0.53), floor + y);
    let (p, r) = (at(middle - 2.4, 0.), at(middle + 2.4, 0.));
    // Seen from the street, looking at the wall.
    let look = way.at(middle, face(-1.), 0.);
    let from = way.at(middle, face(1.), 0.);
    let (fx, fz) = (look.x - from.x, look.z - from.z);
    let forward = (r.x - p.x) * -fz + (r.z - p.z) * fx > 0.;
    let [l, m] = if forward { [middle - 2.4, middle + 2.4] } else { [middle + 2.4, middle - 2.4] };
    b.quad_uv(key, [(at(l, 2.75), [0., 0.]), (at(m, 2.75), [1., 0.]), (at(m, 3.2), [1., 1.]), (at(l, 3.2), [0., 1.])], WHITE);
}
/// Pale upright bars below a rail.
fn fence(way: &Way, from: [f64; 3], to: [f64; 3]) {
    let at = |k: f64, up: f64| way.at(from[0] + (to[0] - from[0]) * k, from[1] + (to[1] - from[1]) * k, from[2] + (to[2] - from[2]) * k + up);
    let n = js::max(1., js::round(at(0., 0.).distance_to(at(1., 0.)) / 0.16));
    for up in [0.12, 1.1] {
        way.b.rod(Mat::STEEL, at(0., up), at(1., up), 0.03, 0xc2ccd4, 0.);
    }
    for i in js::range_to(0., n) {
        way.b.rod(Mat::STEEL, at(i / n, 0.), at(i / n, 1.1), if i % 10. == 0. { 0.03 } else { 0.011 }, 0xc2ccd4, 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::clearance::Clearance;
    use crate::scene::land::Surface;
    use crate::scene::rail_ground::rail_pier_site;
    use crate::scene::seoul_land::{LandData, SeoulLand, rail_pier_clear};
    use crate::scene::way::gap_at;
    use crate::seoul::network::{Database, departure};
    // Observe the actual station walls supplied by open_station. A material name
    // is not evidence of any triangles, and this open stair has no hood board.
    std::thread_local! {
        pub(super) static GURO_WALLS: std::cell::Cell<Option<[f64; 2]>> = const { std::cell::Cell::new(None) };
    }

    #[test]
    fn guro_one_draws_the_real_front_steps_and_rails() {
        use crate::material::Surfaces;
        use crate::model::{Shape, Topology};
        use crate::scene::station::Station;
        use crate::seoul::network::{departure_course, seoul_network};
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let maps = LandData::load().unwrap();
        let (_, c) = departure_course(&db, "K2", 30, 1., None, None);
        let st = c.stations.iter().find(|s| s.stop.code == "232" && !s.absent).unwrap();
        let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
        land.attach_verges();
        let kit = Surfaces::open();
        GURO_WALLS.with(|p| p.set(None));
        let station = Station::new(&c, &kit, st, &net);
        let [lo, hi] = GURO_WALLS.with(|p| p.take()).expect("232-1 did not enter flight");
        let e = EXITS.iter().find(|e| guro_glass_rails(e)).unwrap();
        let (start, lateral) = cross_section(&c, e.foot[0], e.foot[1], st.d);
        let (end, _) = cross_section(&c, e.landing[0], e.landing[1], st.d);
        let side = js::sign(lateral - (lo + hi) / 2.);
        let wall = if side < 0. { lo } else { hi };
        let batch = Batch::new(&c, &kit, "232-1 checks");
        let mut way = Way {
            b: &batch, land: verge_land(&c), start, along: js::sign(end - start), middle: 0., side, street: f64::NAN, inset: 0.,
        };
        assert!(way.land.as_ref().is_some_and(|l| l.ground.is_some() && l.rail_pier_clear.is_some()));
        let min = WIDE + 0.3 + 0.3;
        let mapped = js::max(side * (lateral - wall), min);
        let floor = c.frame(end).y + FLOOR;
        eprintln!("B046 station={:.3} lo={lo:.3} hi={hi:.3} start={start:.3} end={end:.3} lateral={lateral:.3} floor={floor:.3}", st.d);
        let mut selected = None;
        for k in [0., -0.5, 0.5, -1., 1., -1.5, 1.5, -2., 2., -3.] {
            let offset = mapped + k;
            if offset < min {
                continue;
            }
            way.middle = wall + side * offset;
            let inset = side * (way.middle - lateral);
            way.inset = if (0. ..=1.25).contains(&inset) { inset } else { 0. };
            let foot = way.at(0., 0., 0.);
            let heights = [-WIDE, 0., WIDE].map(|u| way.ground(0., u));
            let base = js::max_of(heights) + 0.34;
            let mut blocked = vec![];
            for t in [0., 2., 4., 6.] {
                for u in [-WIDE, 0., WIDE] {
                    if !way.free(t, u, 0.2) {
                        let p = way.at(t, u, 0.);
                        let raw = rail_pier_clear(&maps.streets, &maps.yards, p.x, p.z, 0.2, false);
                        let lined = rail_pier_clear(&land.roads, &maps.yards, p.x, p.z, 0.2, false);
                        blocked.push((t, u, p.x, p.z, raw, lined));
                    }
                }
            }
            eprintln!("B046 offset={offset:.3} foot={:.3},{:.3} heights={heights:.3?} rise={:.3} blocked={blocked:.3?}", foot.x, foot.z, floor - base);
            if blocked.is_empty() && selected.is_none() {
                selected = Some((way.middle, base, way.inset));
            }
        }
        let (middle, base, inset) = selected.expect("232-1 pavement rejected all lateral positions");
        way.middle = middle;
        way.inset = inset;
        let rise = floor - base;
        assert!((1.5..14.5).contains(&rise), "232-1 floor/foot rise={rise}");
        let run = rise * (1.6_f64).max(1.8_f64.min(((end - start).abs() - 2.4) / rise));
        let foot = way.at(0., 0., base);
        let top = way.at(run, 0., floor);
        eprintln!("B046 selected={middle:.3} base={base:.3} run={run:.3} foot={foot:.3?} top={top:.3?}");
        // Mapped foot and unchanged upper joining point. Confirm even the
        // extended stone nosings, not just the nominal width at t=0,2,4,6.
        let target = v3(e.foot[0], base, e.foot[1]);
        assert!(foot.distance_to(target) < 0.05, "foot {foot:?} vs {target:?}");
        assert_eq!(way.axis(run), middle);
        assert!(side * (middle - wall) + 1e-9 >= WIDE + 0.6);
        assert!(way.inset > 1.1 && way.inset < 1.25 && run > GURO_MERGE);
        let mut corridor = f64::INFINITY;
        for i in -6..=56 {
            let t = f64::from(i) / 4.;
            let half = if t <= 0.2 { WIDE + 0.25 } else { WIDE };
            for u in [-half, 0., half] {
                let p = way.at(t, u, 0.);
                if t <= 10. {
                    assert!(way.free(t, u, 0.2), "road t={t} u={u} {p:?}");
                    assert!(rail_pier_clear(&maps.streets, &maps.yards, p.x, p.z, 0.2, false));
                    assert!(rail_pier_clear(&land.roads, &maps.yards, p.x, p.z, 0.2, false));
                }
            }
            if side * (way.axis(t) - wall) < half + 0.25 {
                let soffit = c.frame(start + way.along * t).y + FLOOR - 0.5;
                corridor = corridor.min(soffit - (base + rise * t.max(0.) / run));
            }
        }
        assert!(corridor.is_finite() && corridor > 3.2);
        let centre = |d: f64| gap_at(&c, d) / 2.;
        let mut checked = 0;
        for d in js::through(start - 48., start + 48., 1.) {
            if let Some(site) = rail_pier_site(&c, d, &centre, &[0.]) {
                let t = (site.d - start) * way.along;
                if t >= -6.16 && t <= (end - start).abs() + 2.76 {
                    for offset in &site.posts {
                        let x = centre(site.d) + *offset;
                        let clear = (x - way.axis(t)).abs() - WIDE - 0.3 - 1.16;
                        assert!(clear > 0., "pier t={t} x={x} clearance={clear}");
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 0);
        eprintln!("B046 inset={:.3} soffit={corridor:.3} pier_checks={checked}", way.inset);
        // Only indexed, visible triangles in the completed station model count.
        let model = &station.model;
        let mut faces = vec![];
        let mut rods = vec![];
        for draw in &model.draws {
            if !draw.visible || draw.topology != Topology::Triangles {
                continue;
            }
            let Shape::Standard(g) = &draw.shape else { continue };
            let world = model.world(draw.node);
            if draw.material == Mat::STEEL && Arc::ptr_eq(g, &UNITS.tube) {
                for i in &draw.instances {
                    let end = |y| *v3(0., y, 0.).apply_matrix4(i.matrix()).apply_matrix4(world);
                    let p = end(0.);
                    if p.distance_to(foot) < run + rise + 4. {
                        rods.push([end(-0.5), end(0.5)]);
                    }
                }
            }
            if !draw.instances.is_empty() || ![Mat::GRANITE, Mat::PAINT, mat("dangsan-skylight")].contains(&draw.material) {
                continue;
            }
            for tri in g.indices.chunks_exact(3) {
                let points = [0, 1, 2].map(|k| {
                    let [x, y, z] = g.vertices[tri[k] as usize].position.map(f64::from);
                    *v3(x, y, z).apply_matrix4(world)
                });
                if points[0].distance_to(foot) < run + rise + 4. {
                    faces.push((draw.material, points));
                }
            }
        }
        // At z=8987 a float32 world coordinate resolves about 1 mm.
        // Require distinct indexed triangles covering all four corners of a quad.
        let plate = |mat: Mat, corners: [Vector3; 4]| {
            let mut seen = 0_u16;
            for (key, triangle) in &faces {
                if *key != mat {
                    continue;
                }
                let mut mask = 0_u16;
                for p in triangle {
                    if let Some(i) = corners.iter().position(|q| p.distance_to(*q) < 0.002) {
                        mask |= 1 << i;
                    }
                }
                if mask.count_ones() == 3 {
                    seen |= 1 << mask;
                }
            }
            seen.count_ones() >= 2
        };
        let flat = |mat, w: f64, a: f64, b: f64, y| {
            plate(mat, [way.at(a, -w, y), way.at(a, w, y), way.at(b, w, y), way.at(b, -w, y)])
        };
        let lips = [(1.5, base - 0.17), (1.15, base)].map(|(reach, y)| flat(Mat::GRANITE, WIDE + 0.25, -reach, 0.2, y));
        let stripe = flat(Mat::PAINT, WIDE - 0.2, -0.75, -0.45, base + 0.01);
        let n = (rise / 0.168).ceil() as usize;
        let treads = (0..n).filter(|&i| {
            let step = run / n as f64;
            flat(Mat::GRANITE, WIDE, i as f64 * step, (i + 1) as f64 * step, base + rise * (i + 1) as f64 / n as f64)
        }).count();
        let m = (run / 1.2).ceil() as usize;
        let mut glass = 0;
        let mut rails = 0;
        for o in [-WIDE, WIDE] {
            let at = |t: f64, h| way.at(t, o, base + t * rise / run + h);
            for j in 0..m {
                let [a, b] = [j, j + 1].map(|k| run * k as f64 / m as f64);
                let pane = [at(a, 0.24), at(b, 0.24), at(b, 0.55), at(a, 0.55)];
                glass += usize::from(plate(mat("dangsan-skylight"), pane));
                for h in [0.55, 0.74, 0.93] {
                    rails += usize::from(rods.iter().any(|[p, q]| p.distance_to(at(a, h)) < 0.002 && q.distance_to(at(b, h)) < 0.002));
                }
            }
        }
        eprintln!("B046 lips={lips:?} stripe={stripe} treads={treads}/{n} rails={rails}/{} glass={glass}/{}", 6 * m, 2 * m);
        assert_eq!((lips, stripe, treads, rails, glass), ([true; 2], true, n, 6 * m, 2 * m));
    }

    #[test]
    fn exits_climb_towards_the_hall() {
        for e in &EXITS {
            let long = js::hypot(&[e.landing[0] - e.foot[0], e.landing[1] - e.foot[1]]);
            assert!((12. ..60.).contains(&long), "{} {}", e.station, e.number);
            assert!(at_viaduct_stairs(e.foot[0], e.foot[1], 0.1) && viaduct_stairs(e.station, e.number));
        }
    }
    #[test]
    fn guui_one_leans_over_the_landing_and_meets_the_glazed_roof() {
        let exits: Vec<_> = EXITS.iter().filter(|e| guui_glass(e)).map(|e| (e.station, e.number)).collect();
        assert_eq!(exits, [("구의", "1")]);
        // The outside handrail is at 1.72 m and has a 45 mm radius.
        assert!(GUUI_INNER - 1.72 - 0.045 > 0.06);
        assert!(GUUI_LIP < GUUI_TOE && GUUI_TOE >= -1.08 && GUUI_TOE + 0.14 < 0.);
        for slope in [1. / 1.8, 1. / 1.6] {
            let base = 22.;
            let join = base + slope * GUUI_JOIN;
            assert!((guui_top(GUUI_JOIN, base, join) - join - 2.85).abs() < 1e-8);
            for i in 0..=32 {
                let t = GUUI_LIP + (GUUI_JOIN - GUUI_LIP) * i as f64 / 32.;
                let step = base + t.max(0.) * slope + 0.168;
                assert!(guui_top(t, base, join) - 0.13 - step > 2.54);
            }
        }
    }

    #[test]
    fn guro_one_has_two_clear_edges_and_three_tubes_above_the_curb() {
        let exits: Vec<_> = EXITS.iter().filter(|e| guro_glass_rails(e)).map(|e| (e.station, e.number)).collect();
        assert_eq!(exits, [("구로디지털단지", "1")]);
        assert!(GURO_RETURN - 0.031 > -0.45 && GURO_RETURN < 0.);
        assert!(GURO_KERB > 0.168 && GURO_RAILS[0] - GURO_KERB > 0.3);
        assert!(GURO_RAILS.windows(2).all(|p| p[1] - p[0] > 0.18));
        assert!(GURO_RAILS[2] >= 0.9 && GURO_RAILS[2] < 0.95);
        assert!(2. * (WIDE - 0.031) > 3.8);
        for (rise, run) in [(1.5, 2.4), (7.2, 12.5), (14.49, 26.082)] {
            let at = |t| guro_level(t, rise, run, 3.);
            assert_eq!(at(GURO_RETURN), at(0.));
            assert!((at(run) - 3. - rise).abs() < 1e-8);
            let steps = js::ceil(rise / 0.168);
            for i in js::range(0., steps) {
                let riser = rise / steps;
                let nose = 3. + (i + 1.) * riser;
                let curb = at(i * run / steps) + GURO_KERB;
                assert!(curb - nose > 0.07);
            }
        }
    }

    /// `flight` leaves an exit out where a carriageway covers its foot, and the
    /// entrance of the table is not drawn there either.
    #[test]
    fn no_carriageway_covers_the_foot_of_an_exit() {
        let maps = LandData::load().unwrap();
        let mut wrong = vec![];
        for e in &EXITS {
            let (dx, dz) = (e.landing[0] - e.foot[0], e.landing[1] - e.foot[1]);
            let long = js::hypot(&[dx, dz]);
            let (dx, dz) = (dx / long, dz / long);
            let covered = [0., 2., 4., 6.].into_iter().any(|t| {
                [-WIDE, 0., WIDE].into_iter().any(|u| {
                    let (x, z) = (e.foot[0] + dx * t - dz * u, e.foot[1] + dz * t + dx * u);
                    !rail_pier_clear(&maps.streets, &maps.yards, x, z, 0.2, false)
                })
            });
            if covered {
                wrong.push((e.station, e.number));
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }
    /// 네거리의 보도에서 건대입구 2번 출구 앞까지 한 걸음보다 높은 턱이 없고, 둘레의 큰길이 땅에 묻히지 않는다.
    #[test]
    fn the_pavement_at_konkuk_meets_the_forecourt() {
        /// 사람이 한 번에 오르내리는 높이(person.rs의 `STRIDE`).
        const STRIDE: f64 = 0.6;
        /// 큰길이 깎기 전의 땅보다 낮아도 되는 깊이와, 네거리에서 살피는 거리.
        const BURIED: f64 = 0.5;
        const AROUND: f64 = 448.;
        let maps = LandData::load().unwrap();
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("K2").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K2", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
            // 출구의 가운데와 방향(house_doors_metro.rs의 표).
            let ([x, z], (s, k)) = ([8167.75, 2869.14], (-1.9706f64).sin_cos());
            let at = |u: f64, v: f64| [x + k * u + s * v, z - s * u + k * v];
            let door = at(0., -4.75);
            let foot = land.ground(door[0], door[1]);
            let (mut seen, mut high) = (0, vec![]);
            for (u, v) in (-8..=12).flat_map(|u| (-32..=0).map(move |v| (f64::from(u) / 2., f64::from(v) / 2.))) {
                let [x, z] = at(u, v);
                let top = land.pavement(x, z);
                if top.is_finite() {
                    seen += 1;
                    if (top - foot).abs() > STRIDE {
                        high.push(format!("({u}, {v}) {:+.2}", top - foot));
                    }
                }
            }
            assert!(seen > 20 && high.is_empty(), "{dir}: 보도 {seen}곳, 문 앞 {foot:.2} m에서 {high:?}");
            // 0.5 m 옆의 보도나 땅과의 턱.
            let top = |u: i32, v: i32| {
                let [x, z] = at(f64::from(u) / 2., f64::from(v) / 2.);
                let walk = land.pavement(x, z);
                (js::max(walk, land.ground(x, z)), walk.is_finite())
            };
            let mut steps = vec![];
            for (u, v) in (-8..=12).flat_map(|u| (-32..=0).map(move |v| (u, v))) {
                let (y, paved) = top(u, v);
                for (p, q) in [(u + 1, v), (u, v + 1)] {
                    let (o, other) = top(p, q);
                    if (paved || other) && (y - o).abs() > STRIDE {
                        steps.push(format!("({}, {}) {:.2}", f64::from(u) / 2., f64::from(v) / 2., (y - o).abs()));
                    }
                }
            }
            assert!(steps.is_empty(), "{dir}: 보도의 턱 {steps:?}");
            let mut buried = vec![];
            for id in (30..=34).flat_map(|i| (9..=13).map(move |j| (i, j))).flat_map(|cell| land.roads.corrected(cell)) {
                let r = &land.roads[id];
                if r.width < 6. || r.bridge || r.is_campus() || land.grade.trenches.contains_key(&id) {
                    continue;
                }
                let g = land.grade.profile(id);
                for (x, z, y) in [(r.x, r.z, g.a), (r.u, r.v, g.b)] {
                    let under = (land.grade.ground)(x, z) - y;
                    if (x - 8189.5).hypot(z - 2894.6) < AROUND && under > BURIED {
                        buried.push(format!("({x}, {z}) {under:.2}"));
                    }
                }
            }
            assert!(buried.is_empty(), "{dir}: 묻힌 길 {buried:?}");
        }
    }
    /// 건대입구 2번 계단 앞은 보도에서 첫 단까지 맨땅이 없고, 바닥은 보도와 땅 사이에서 천천히 오르내린다.
    #[test]
    fn the_floor_before_the_stairs_at_konkuk_is_paved() {
        let maps = LandData::load().unwrap();
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("K2").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K2", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
            let front = Front::new(&*land).unwrap();
            let cells = front.cells(&|_, _| f64::NEG_INFINITY, &|_, _| false);
            assert!(cells.len() > 200, "{dir}: {}", cells.len());
            for cell in &cells {
                let (low, high) = cell.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (js::min(l, p.y), js::max(h, p.y)));
                assert!(high - low < 0.3, "{dir}: {cell:?}");
                assert!(cell.iter().all(|p| p.y > land.ground(p.x, p.z)), "{dir}: 땅에 묻힌다 {cell:?}");
            }
            let covered = |[x, z]: [f64; 2]| {
                cells.iter().any(|c| {
                    let turns = [0, 1, 2, 3].map(|i| (c[i], c[(i + 1) % 4])).map(|(p, q)| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x));
                    turns.iter().all(|t| *t > -1e-6) || turns.iter().all(|t| *t < 1e-6)
                })
            };
            let grid = (0..15).flat_map(|i| (-3..=3).map(move |j| (-8.6 + f64::from(i) * 0.5, f64::from(j) * 0.6)));
            let bare: Vec<_> = grid.filter(|(t, o)| {
                let at = front.at(*t, *o);
                !covered(at) && !land.pavement(at[0], at[1]).is_finite() && !land.rounded_off(at[0], at[1])
            }).collect();
            assert!(bare.is_empty(), "{dir}: 맨땅 {bare:?}");
        }
    }
    /// 지도의 건물이 고가 옆의 계단과 건대입구 1번 통로를 덮지 않는다. 전에는 1번의 위 계단과 승강기가 19층 건물 속에 있었다.
    #[test]
    fn no_building_covers_the_stairs() {
        use crate::scene::building_clearance::{fit_building, inside_building};
        use crate::scene::infill::load_seoul_buildings;
        use crate::scene::subway_entrances::clear_entrances;
        let maps = LandData::load().unwrap();
        let mut spots: Vec<(String, [f64; 2])> = vec![];
        for e in &EXITS {
            let (dx, dz) = (e.landing[0] - e.foot[0], e.landing[1] - e.foot[1]);
            let long = js::hypot(&[dx, dz]);
            let (dx, dz) = (dx / long, dz / long);
            for t in js::through(0., 18., 0.5) {
                for u in [-WIDE, 0., WIDE] {
                    spots.push((format!("{} {}", e.station, e.number), [e.foot[0] + dx * t - dz * u, e.foot[1] + dz * t + dx * u]));
                }
            }
        }
        // `line2_walls.rs`의 통로가 닿는 점에서 선로를 따라, 또 바깥으로 잰 네모. 바깥 거리는 승강장 벽을 그 점에서
        // 8.6 m로 어림한 값이다.
        const AT: [f64; 2] = [8019., 2801.5];
        const ALONG: [f64; 2] = [0.9237, 0.3831];
        for (name, [t0, t1], [o0, o1]) in [
            ("통로", [-3.7, 3.7], [-8., 6.9]),
            ("위 계단", [-2.5, 0.1], [7.1, 17.3]),
            ("아래 계단", [-7.9, -5.3], [7.1, 17.3]),
            ("계단참", [-7.9, 0.1], [17.3, 19.7]),
            ("승강기", [0.4, 2.9], [7., 9.4]),
        ] {
            for (i, j) in (0..=20).flat_map(|i| (0..=20).map(move |j| (f64::from(i) / 20., f64::from(j) / 20.))) {
                let (t, o) = (t0 + (t1 - t0) * i, o0 + (o1 - o0) * j);
                spots.push((format!("건대입구 1 {name}"), [AT[0] + ALONG[0] * t + ALONG[1] * o, AT[1] + ALONG[1] * t - ALONG[0] * o]));
            }
        }
        let (mut seen, mut wrong) = (0, std::collections::BTreeSet::new());
        for mut row in load_seoul_buildings().unwrap() {
            let far = row.w + row.l;
            let near: Vec<_> = spots.iter().filter(|(_, p)| js::abs(p[0] - row.x) < far && js::abs(p[1] - row.z) < far).collect();
            if near.is_empty() {
                continue;
            }
            seen += 1;
            clear_entrances(&mut row);
            if let Some(ring) = fit_building(&row, &maps.streets) {
                row.outline = Some(ring);
            }
            wrong.extend(near.into_iter().filter(|(_, p)| inside_building(&row, p[0], p[1])).map(|(name, _)| format!("{name}: 건물 ({}, {})", row.x, row.z)));
        }
        println!("계단 가까이의 건물 {seen}채");
        assert!(seen > 10 && wrong.is_empty(), "{wrong:?}");
    }
    /// 교각은 어느 격자에서 시작하든 계단을 뚫지 않고, 계단 곁에서도 고가를 받친다.
    #[test]
    fn no_pier_stands_in_the_stairs() {
        let maps = LandData::load().unwrap();
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("K2").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K2", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let land = SeoulLand::new(&c, &maps, &Arc::new(Clearance::new(&c)));
            land.attach_verges();
            let centre = |d: f64| gap_at(&c, d) / 2.;
            let (mut seen, mut missing) = (0, vec![]);
            for st in c.stations.iter().filter(|s| EXITS.iter().any(|e| e.code == s.stop.code)) {
                let climbs = climbs_near(&c, st.d);
                for d in js::through(st.d - 140., st.d + 140., 3.) {
                    if in_guro_stair(&c, d) {
                        continue;
                    }
                    let Some(site) = rail_pier_site(&c, d, &centre, &[0.]) else {
                        // 건대입구 동쪽 네거리의 한가운데는 차도뿐이라 이 셈으로는 세울 데가 없다. 앞뒤의 교각이 받친다.
                        let crossing = st.stop.name == "건대입구" && (js::abs(d - st.d) - 136.).abs() < 2.;
                        if !crossing && !climbs_near(&c, d).is_empty() {
                            missing.push(format!("{} {:.0}", st.stop.name, d - st.d));
                        }
                        continue;
                    };
                    let near = climbs_near(&c, site.d);
                    seen += near.len();
                    for x in site.posts.iter().map(|x| centre(site.d) + x) {
                        let hit = climbs.iter().chain(&near).any(|k| k.meets(site.d, x));
                        assert!(!hit, "{} {} at {:.1}: post {x:.1}", c.dir, st.stop.name, site.d - st.d);
                    }
                }
            }
            assert!(seen > 0 && missing.is_empty(), "{seen} {missing:?}");
        }
    }
}
