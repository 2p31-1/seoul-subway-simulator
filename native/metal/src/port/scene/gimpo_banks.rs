//! Escalators of Gimpo Airport between the ticket hall (B2), the platforms of
//! Line 9 and the airport railroad towards Seoul (B3) and those the other way (B4).
//!
//! Plans A-102 and A-103 show three banks from B3 down to B4 and three from B3
//! up to B2, four abreast between the two rows of columns. All of them climb to
//! the west, and those up lie over those down. Photographs 227, 24832, 41320
//! and 41327. The parts of the machines are estimates.
use super::geometry::*;
use crate::js;
use crate::material::Mat;

/// Between the floors of B3 and B4: the depths of the rails in seoul/network.rs.
pub const LEVEL: f64 = 6.9;
/// From B3 to B2: 14.415 m less 6.75 m, dimensions on section A-111.
pub const UP: f64 = 7.665;
/// Half the width of the openings in the floors.
pub const HALF_WELL: f64 = 3.68;
/// Level length of the machines at either end.
const PLATE: f64 = 3.5;
const TILT: f64 = PI / 6.;
const STEPS: f64 = 32.;
pub const LANES: [f64; 4] = [-2.7, -0.9, 0.9, 2.7];

/// Metres east of the middle of the station.
pub struct Bank {
    /// West end on B3 and foot on B4 of the flight down.
    down: Option<[f64; 2]>,
    /// Foot on B3 of the flight up.
    up: Option<f64>,
    /// How far the closed room under the lower flight of the floor reaches.
    room: f64,
}
pub const BANKS: [Bank; 4] = [
    Bank { down: Some([-43.9, -24.8]), up: Some(-23.4), room: -37.5 },
    Bank { down: None, up: Some(5.9), room: -7.5 },
    Bank { down: Some([15.7, 34.6]), up: Some(36.2), room: 22.4 },
    Bank { down: Some([45.7, 64.6]), up: None, room: 52.4 },
];
/// Horizontal length of a flight.
pub fn run() -> f64 {
    LEVEL / TILT.tan()
}
/// The same of a flight from B3 to B2.
fn run_up() -> f64 {
    UP / TILT.tan()
}
/// Rise of a flight for a metre along the floor.
pub fn tilted() -> f64 {
    TILT.tan()
}
impl Bank {
    /// Where the steps of the flight down begin on B3 and end on B4.
    fn steps_down(&self) -> Option<[f64; 2]> {
        self.down.map(|[west, foot]| {
            let plate = (foot - west - run()) / 2.;
            [west + plate, foot - plate]
        })
    }
    /// The opening in the floor of B3, and in the ceiling of B4.
    pub fn well(&self) -> Option<[f64; 2]> {
        self.steps_down().map(|[head, foot]| [head, self.up.map_or(foot + 0.3, |up| up - PLATE)])
    }
    /// The opening in the ceiling of B3, and in the floor of B2.
    pub fn hatch(&self) -> Option<[f64; 2]> {
        self.up.map(|up| [up - PLATE - run_up(), up - PLATE - 1.5])
    }
    /// What the machines take of a floor.
    pub fn taken(&self, upper: bool) -> Option<[f64; 2]> {
        match (upper, self.down, self.up) {
            (true, Some([west, foot]), up) => Some([west, up.unwrap_or(foot)]),
            (true, None, up) => up.map(|up| [self.room, up]),
            (false, down, _) => down.map(|[_, foot]| [self.room, foot]),
        }
    }
    /// Foot of the flight people climb from this floor.
    pub fn foot(&self, upper: bool) -> Option<f64> {
        if upper { self.up } else { self.down.map(|d| d[1]) }
    }
    pub fn head(&self) -> Option<f64> {
        self.down.map(|d| d[0])
    }
}
/// Parts of a stretch along the station that are left between openings.
pub fn between(from: f64, to: f64, holes: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let (mut out, mut start) = (vec![], from);
    for [a, z] in holes {
        if a - start > 0.01 {
            out.push([start, *a]);
        }
        start = *z;
    }
    if to - start > 0.01 {
        out.push([start, to]);
    }
    out
}

/// The station as the plans see it: metres to the east, and from the middle of
/// the Line 9 road towards the airport railroad.
pub struct Place<'a> {
    pub b: &'a Batch,
    pub middle: f64,
    /// 1 where the distances run to the east.
    pub ahead: f64,
    pub x: &'a dyn Fn(f64) -> f64,
    /// Middle of the island.
    pub mid: f64,
    /// Floor of B3 or B4 over the rails there.
    pub floor: f64,
}
impl Place<'_> {
    pub fn at(&self, east: f64) -> f64 {
        self.middle + east * self.ahead
    }
    pub fn span(&self, [from, to]: [f64; 2]) -> [f64; 2] {
        let (a, b) = (self.at(from), self.at(to));
        [js::min(a, b), js::max(a, b)]
    }
    pub fn strip(&self, key: Mat, run: [f64; 2], u: f64, v: f64, y: f64, color: u32, tile: f64) {
        let [a, z] = self.span(run);
        self.b.sweep(key, a, z, &[P((self.x)(u), y), P((self.x)(v), y)], color, tile, 1.8);
    }
    /// A box between two distances: across from the middle of the island, up from the floor.
    pub fn block(&self, key: Mat, run: [f64; 2], u: f64, w: f64, [low, high]: [f64; 2], color: u32) {
        let [a, z] = self.span(run);
        // Short pieces keep to the line of the platform.
        let n = js::max(1., js::ceil((z - a) / 4.));
        for i in js::range(0., n) {
            let l = (z - a) / n;
            self.b.box_(key, a + (i + 0.5) * l, (self.x)(self.mid + u), self.floor + (low + high) / 2., w, high - low, l, color);
        }
    }
    /// Lining of a shaft through the slabs, open above and below.
    pub fn shaft(&self, hole: [f64; 2], half: f64, height: [f64; 2]) {
        for o in [-1., 1.] {
            self.block(Mat::BASE, hole, o * (half + 0.04), 0.08, height, 0xd0d2d1);
        }
        for east in hole {
            self.block(Mat::BASE, [east - 0.03, east + 0.03], 0., 2. * half, height, 0xc6c9c9);
        }
    }
    /// Green glass between steel posts: photographs 41321 and 41327.
    pub fn rail(&self, [from, to]: [f64; 2], u: f64, y: f64) {
        let (p, g) = ([from, to], 0x7da79a);
        self.block(Mat::GLASS, p, u, 0.02, [y + 0.12, y + 0.92], g);
        self.block(Mat::STEEL, p, u, 0.06, [y + 1.04, y + 1.1], 0xc3c7c8);
        self.block(Mat::STEEL, p, u, 0.04, [y + 0.06, y + 0.1], 0xa8acad);
        let n = js::ceil((to - from) / 1.5);
        for i in js::range_to(0., n) {
            let east = from + (to - from) * i / n;
            self.block(Mat::STEEL, [east - 0.025, east + 0.025], u, 0.05, [y, y + 1.06], 0xb7bbbc);
        }
    }
    /// The same across the platform.
    fn cross_rail(&self, east: f64, half: f64, y: f64) {
        let at = |t: f64| [east - t, east + t];
        self.block(Mat::GLASS, at(0.01), 0., 2. * half, [y + 0.12, y + 0.92], 0x7da79a);
        self.block(Mat::STEEL, at(0.03), 0., 2. * half, [y + 1.04, y + 1.1], 0xc3c7c8);
        for i in js::range_to(0., 5.) {
            self.block(Mat::STEEL, at(0.025), half * (i / 2.5 - 1.), 0.05, [y, y + 1.06], 0xb7bbbc);
        }
    }
}

/// Escalators side by side. The steps begin at `start`, `y` over the floor, and climb west by `height`.
pub fn escalators(p: &Place, start: f64, y: f64, lanes: &[f64], plates: [f64; 2], height: f64) {
    let (b, f) = (p.b, p.floor + y);
    let run = height / TILT.tan();
    let steps = js::round(height / LEVEL * STEPS);
    let (rise, tread) = (height / steps, run / steps);
    let line = |t: f64| (start - t) * TILT.tan();
    // Along the slope: across, width, height over the noses, thickness.
    let slope = |key: Mat, u: f64, w: f64, over: f64, h: f64, color: u32| {
        let t = start - run / 2.;
        b.box_r(key, p.at(t), (p.x)(p.mid + u), f + line(t) + over, w, h, run / js::cos(TILT), color, 0., -p.ahead * TILT, 0.);
    };
    for &u in lanes {
        for i in js::range(0., steps) {
            let t = start - (i + 0.5) * tread;
            let top = f + (i + 1.) * rise;
            b.box_(Mat::STEEL, p.at(t), (p.x)(p.mid + u), top - 0.13, 1.0, 0.26, tread, 0x2f3234);
            b.box_(Mat::PAINT, p.at(t + tread / 2. - 0.02), (p.x)(p.mid + u), top + 0.002, 0.98, 0.006, 0.035, 0xd9ab2c);
        }
        for (level, from, long) in [(0., start, plates[0]), (height, start - run, -plates[1])] {
            let part = [js::min(from, from + long), js::max(from, from + long)];
            p.block(Mat::STEEL, part, u, 1.0, [y + level - 0.02, y + level + 0.012], 0x8b9093);
            p.block(Mat::PAINT, [from - 0.03, from + 0.03], u, 1.0, [y + level, y + level + 0.016], 0xd9ab2c);
        }
        for o in [-1., 1.] {
            let v = u + o * 0.58;
            slope(Mat::STEEL, v, 0.13, 0.17, 0.42, 0xb4b9ba);
            slope(Mat::GLASS, v, 0.03, 0.62, 0.52, 0x5f9c88);
            slope(Mat::RUBBER, v, 0.075, 0.93, 0.06, 0x17191b);
            // Level at both ends, as far as the comb plates.
            for (level, from, long) in [(0., start, plates[0]), (height, start - run, -plates[1])] {
                let to = from + long * 0.72;
                let part = [js::min(from, to), js::max(from, to)];
                let h = |low: f64, high: f64| [y + level + low, y + level + high];
                p.block(Mat::STEEL, part, v, 0.13, h(0., 0.36), 0xb4b9ba);
                p.block(Mat::GLASS, part, v, 0.03, h(0.36, 0.88), 0x5f9c88);
                p.block(Mat::RUBBER, part, v, 0.075, h(0.88, 0.95), 0x17191b);
                let nose = to + js::sign(long) * 0.03;
                b.box_(Mat::RUBBER, p.at(nose), (p.x)(p.mid + v), f + level + 0.6, 0.075, 0.64, 0.06, 0x17191b);
            }
        }
    }
    // Brushed steel between the lanes, and the casing underneath.
    for pair in lanes.windows(2) {
        let (u, w) = ((pair[0] + pair[1]) / 2., pair[1] - pair[0] - 1.28);
        if w > 0.05 {
            slope(Mat::STEEL, u, w, 0.3, 0.05, 0xc0c4c5);
        }
    }
    let (left, right) = (lanes[0] - 0.68, lanes[lanes.len() - 1] + 0.68);
    slope(Mat::PAINT, (left + right) / 2., right - left, -0.52, 0.1, 0xb9bdbf);
    for u in [left, right] {
        slope(Mat::STEEL, u, 0.05, -0.2, 0.66, 0xb1b6b8);
    }
}

/// The room under a flight that climbs from `start`, as far as `end`.
fn room(p: &Place, start: f64, end: f64, ceiling: f64) {
    let n = js::ceil((start - 0.8 - end) / 0.5);
    let l = (start - 0.8 - end) / n;
    for i in js::range(0., n) {
        let east = start - 0.8 - (i + 0.5) * l;
        let h = js::min((start - east) * TILT.tan() - 0.62, ceiling);
        if h > 0.03 {
            p.block(Mat::BASE, [east - l / 2., east + l / 2.], 0., 6.7, [0., h], 0xbcc0c1);
        }
    }
    // Two plain doors in the wall behind: photograph 4160.
    let wall = |t: f64| [end - t, end];
    p.block(Mat::BASE, wall(0.04), 0., 6.8, [0., ceiling], 0xc7cbcb);
    p.block(Mat::RUBBER, wall(0.05), 0., 6.8, [0., 0.12], 0x35383a);
    for o in [-1., 1.] {
        p.block(Mat::PAINT, wall(0.07), o * 1.9, 1.7, [0.02, 2.14], 0x8f9495);
        p.block(Mat::PAINT, wall(0.09), o * 1.9, 1.56, [0.02, 2.06], 0xe6e8e6);
        p.block(Mat::STEEL, wall(0.13), o * 1.28, 0.04, [0.95, 1.15], 0x7e8385);
    }
}

/// Everything that stands on a floor or leaves it upwards. The flights down
/// from B3 belong to B4.
pub fn banks(p: &Place, upper: bool, ceiling: f64) {
    for bank in &BANKS {
        if upper {
            if let Some(hole) = bank.well() {
                // Down to the ceiling of B4, 3.16 m over its floor.
                p.shaft(hole, HALF_WELL, [3.16 - LEVEL, -0.02]);
                for o in [-1., 1.] {
                    p.rail(hole, o * 3.6, 0.);
                }
                if bank.up.is_none() {
                    p.cross_rail(hole[1], 3.6, 0.);
                }
            }
            if let (Some(up), Some(hole)) = (bank.up, bank.hatch()) {
                escalators(p, up - PLATE, 0., &LANES, [PLATE - 0.2, 2.6], UP);
                p.shaft(hole, HALF_WELL, [ceiling, UP - 0.02]);
                for o in [-1., 1.] {
                    p.rail(hole, o * 3.6, UP);
                }
                p.cross_rail(hole[1], 3.6, UP);
                if bank.down.is_none() {
                    room(p, up - PLATE, bank.room, ceiling);
                }
            }
        } else if let Some([head, start]) = bank.steps_down() {
            let west = bank.head().unwrap_or(head);
            escalators(p, start, 0., &LANES, [bank.foot(false).unwrap_or(start) - start - 0.1, head - west - 0.1], LEVEL);
            room(p, start, bank.room, ceiling);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_flights_fit_between_the_floors() {
        for bank in &BANKS {
            if let (Some([head, foot]), Some([a, z])) = (bank.steps_down(), bank.well()) {
                assert!((foot - head - run()).abs() < 1e-9 && a == head && z > foot);
                // A person at the edge of the ceiling of B4 has room for the head.
                let over = 3.16 - ((foot - z).max(0.) * TILT.tan());
                assert!(over > 2.1);
            }
            if let (Some(up), Some([_, z])) = (bank.up, bank.hatch()) {
                let step = (up - PLATE - z) * TILT.tan();
                assert!(4.27 - step > 2.1, "head room under the ceiling of B3");
            }
        }
        // The banks keep clear of each other.
        for upper in [false, true] {
            let taken: Vec<_> = BANKS.iter().filter_map(|b| b.taken(upper)).collect();
            assert!(taken.windows(2).all(|w| w[0][1] < w[1][0]));
        }
        assert_eq!(between(0., 10., &[[2., 3.], [5., 10.]]), [[0., 2.], [3., 5.]]);
    }
}
