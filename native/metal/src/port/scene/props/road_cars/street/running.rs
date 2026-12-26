//! Street fleet running gear. The axle coordinates, the 45 mm arch
//! clearance and the inner wall belong to the body. All metalwork stays
//! inside the tyre envelope. One mesh per body, without independent wheel spin.
//!
//! Reference views: https://data.si.re.kr/photo/06F03404Dd70000 (split
//! spokes), 06P02607Db60000 (sidewalls) and 05X07407Db5000 (light truck).
//! Rim diameters are nominal inches; tread, dishes and bolt patterns are
//! visual estimates. No badges, light channels or route tiles.
use super::*;
use wheels::WheelKind;

const GAP: f64 = 0.020;
const INSET: f64 = 0.024;
const SIDE: i32 = 0x2d2e32;
const CUT: i32 = 0x101215;
const WELL: i32 = 0x202328;
const DRUM: i32 = 0x3e4349;
const SILVER: i32 = 0x9ea4a8;

struct Fit {
    inches: f64,
    studs: usize,
    // Mounting plate depth, as a fraction of the single tyre width.
    dish: f64,
    alloy: bool,
}

fn fit(kind: WheelKind, r: f64) -> Fit {
    use WheelKind::*;
    let (inches, studs, dish, alloy) = match kind {
        Dual if r > 0.42 => (22.5, 10, 0.42, false),
        Dual => (13., 6, 0.43, false),
        _ if r < 0.30 => (15., 4, 0.11, kind != Steel),
        Steel if r > 0.42 => (22.5, 10, 0.075, false),
        Steel if r < 0.33 => (15., 6, 0.09, false),
        Steel => (16., 5, 0.08, false),
        Alloy => (17., 5, 0.11, true),
        Sport => (18., 5, 0.09, true),
        Suv => (19., 5, 0.12, true),
        Van => (17., 6, 0.13, true),
    };
    Fit { inches, studs, dish, alloy }
}

/// Depth from the outboard plane in metres, radius as a fraction of the tyre.
type Ring = (f64, f64);

struct Wheel<'a> {
    k: &'a RoadKit,
    sign: f64,
    outer: f64,
    r: f64,
    z: f64,
}

impl Wheel<'_> {
    // Mirror both the shaft and the angular direction. The winding is
    // the same on the driver's and passenger's sides.
    fn at(&self, (depth, r): Ring, theta: f64) -> Point {
        let (s, c) = theta.sin_cos();
        [self.sign * (self.outer - depth), self.r * (1. + r * c), self.z + self.sign * self.r * r * s]
    }

    fn face(&self, [a, b, c, d]: [Point; 4], tint: i32) {
        self.k.panel(a, b, c, d, tint, 0., 0., 0.97, 0.03);
    }

    fn band(&self, from: Ring, to: Ring, n: usize, tint: i32) {
        for i in 0..n {
            let a = angle(i, n);
            let z = angle(i + 1, n);
            self.face([self.at(from, a), self.at(from, z), self.at(to, z), self.at(to, a)], tint);
        }
    }

    fn disk(&self, edge: Ring, n: usize, inward: bool, tint: i32) {
        // Two adjacent sectors form one quad. No zero-area centre triangles,
        // and the longest edge is a radius rather than a diameter.
        let centre = self.at((edge.0, 0.), 0.);
        let sign = if inward { -1. } else { 1. };
        let at = |i| self.at(edge, sign * angle(i, n));
        for i in (0..n).step_by(2) {
            self.face([centre, at(i), at(i + 1), at(i + 2)], tint);
        }
    }

    fn tyre(&self, width: f64, bead: Ring, f: &Fit, n: usize) {
        // Two V grooves separate three bands of contact at y=0. The bead
        // rolls back in from the bulge and meets the rim at its true radius.
        let ring = |u: f64, v| (width * u, v);
        let tread = [
            ring(1., 0.845),
            ring(0.89, 1.),
            ring(0.677, 1.),
            ring(0.635, 0.981),
            ring(0.593, 1.),
            ring(0.407, 1.),
            ring(0.365, 0.981),
            ring(0.323, 1.),
            ring(0.11, 1.),
            ring(0., 0.875),
        ];
        self.disk(tread[0], n, true, WELL);
        for (j, pair) in tread.windows(2).enumerate() {
            let tint = match j {
                0 => WELL,
                2 | 5 => CUT,
                3 | 6 => 0x15171b,
                8 => 0x24262a,
                _ => RUBBER,
            };
            self.band(pair[0], pair[1], n, tint);
        }
        let mut side = tread[9];
        if f.studs <= 5 {
            let ridge = (0.002, 0.802);
            self.band(side, ridge, n, 0x36373a);
            side = ridge;
        }
        self.band(side, bead, n, SIDE);
    }

    fn twin(&self, width: f64) {
        // The inner tyre is hidden except at road level. It retains its
        // own two shoulders and full-width tread, separated by air.
        let t = |d: f64, r| (width + GAP + width * d, r);
        let face = t(0., 0.86);
        let back = t(1., 0.86);
        self.disk(back, 20, true, WELL);
        self.band(back, t(0.88, 1.), 20, WELL);
        self.band(t(0.88, 1.), t(0.12, 1.), 20, RUBBER);
        self.band(t(0.12, 1.), face, 20, WELL);
        self.disk(face, 20, false, SIDE);
        self.band((width + GAP, 0.27), (width, 0.27), 8, DRUM);
    }

    fn rim(&self, bead: Ring, width: f64, kind: WheelKind, f: &Fit, n: usize) {
        let lip = (0.009, bead.1 - 0.015 / self.r);
        let plate = (width * f.dish, 0.26);
        let metal = if f.alloy { CHROME } else { SILVER };
        self.band(bead, lip, n, metal);

        // The middle row actually steps in and out. Bright edges split
        // around dark recesses on the crossover. Steel wheels have a
        // continuous dish around the smaller pressed openings.
        let web = |i: usize| {
            let pitch = n / f.studs;
            let phase = angle(i % pitch, pitch);
            let (s, c) = phase.sin_cos();
            let lift = if f.alloy { 0.009 } else { 0.005 };
            let inward = if kind == WheelKind::Dual {
                0.31
            } else if f.alloy {
                0.12
            } else {
                0.17
            };
            let radial = if f.alloy { 0.57 + 0.08 * c } else { 0.70 };
            let section = (width * inward - lift * c, plate.1 + (lip.1 - plate.1) * radial);
            self.at(section, angle(i, n) + 0.035 * s)
        };
        for i in 0..n {
            let a = angle(i, n);
            let z = angle(i + 1, n);
            let (p, q) = (web(i), web(i + 1));
            let phase = i % (n / f.studs);
            let (edge, spoke) = if f.studs == 10 {
                if phase == 0 { (WELL, DRUM) } else { (SILVER, 0x777b7c) }
            } else if f.alloy {
                match (kind, phase) {
                    (WheelKind::Suv, 0 | 2) => (CHROME, 0x90969a),
                    (WheelKind::Suv, 1) => (DRUM, CHROME),
                    (WheelKind::Sport, 0 | 2) => (0xaab2b6, 0x767e84),
                    (_, 0) => (CHROME, SILVER),
                    (_, 1) => (0x8b9399, 0x656e73),
                    (_, 2) => (DRUM, WELL),
                    _ => (WELL, 0x343940),
                }
            } else {
                match phase {
                    0 => (WELL, DRUM),
                    1 => (0x6d7377, SILVER),
                    _ => (SILVER, 0x84898b),
                }
            };
            self.face([self.at(lip, a), self.at(lip, z), q, p], edge);
            self.face([p, q, self.at(plate, z), self.at(plate, a)], spoke);
        }
        self.disk(plate, n, false, if f.alloy { 0x7b8289 } else { 0x636565 });
        let boss = (plate.0 - 0.010, 0.094);
        self.band((plate.0, 0.124), boss, 8, DRUM);
        self.disk(boss, 8, false, if f.alloy { SILVER } else { WELL });
        self.fasteners(plate.0, f.studs);
    }

    fn fasteners(&self, depth: f64, studs: usize) {
        // Bolt centres and raised heads stay inside the mounting plate.
        let facets = if studs == 6 { 4 } else { 6 };
        for j in 0..studs {
            let phi = angle(j, studs);
            let [x, y, z] = self.at((depth, 0.19), phi);
            let head = |i: usize, top: bool| {
                let (s, c) = (angle(i, facets) + phi).sin_cos();
                let r = self.r * if top { 0.029 } else { 0.042 };
                [x + self.sign * if top { 0.007 } else { 0. }, y + r * c, z + self.sign * r * s]
            };
            for i in 0..facets {
                self.face([head(i, false), head(i + 1, false), head(i + 1, true), head(i, true)], DRUM);
            }
            for i in (1..facets - 2).step_by(2) {
                self.face([head(0, true), head(i, true), head(i + 1, true), head(i + 2, true)], SILVER);
            }
        }
    }
}

fn angle(i: usize, n: usize) -> f64 {
    std::f64::consts::TAU * (i % n) as f64 / n as f64
}

pub(super) fn axle(k: &RoadKit, distant: bool, z: f64, radius: f64, outer: f64, width: f64, kind: WheelKind) {
    if distant {
        wheels::axle(k, true, z, radius, outer, width, kind);
        return;
    }
    let f = fit(kind, radius);
    let n = if f.studs == 6 { 24 } else { 20 };
    let bead = (0.014, f.inches * 0.0127 / radius);
    let dual = kind == WheelKind::Dual;
    let total = if dual { 2. * width + GAP } else { width };
    for sign in [-1., 1.] {
        let w = Wheel { k, sign, outer, r: radius, z };
        w.tyre(width, bead, &f, n);
        w.rim(bead, width, kind, &f, n);
        if dual {
            w.twin(width);
        }
        // The narrow end lands on the lining or the rear beam of
        // the truck. At its small twin the beam half-height is 27.5 mm.
        w.band((total + INSET, 0.078), (total, 0.114), 8, DRUM);
    }
}

#[cfg(test)]
mod tests {
    use super::super::spec;
    use super::*;
    use RoadVehicle::*;

    fn section(body: RoadVehicle, rear: bool) -> (WheelKind, f64, f64) {
        use WheelKind::*;
        match body {
            Sedan => (Alloy, 0.930, 0.226),
            Taxi => (Steel, 0.930, 0.226),
            RoadVehicle::Suv => (WheelKind::Suv, 0.931, 0.245),
            RoadVehicle::Van => (WheelKind::Van, 0.9875, 0.225),
            Truck if rear => (Dual, 0.860, 0.145),
            Truck => (Steel, 0.860, 0.195),
            Kia => (Alloy, 0.781, 0.170),
            Blue | Green => (if rear { Dual } else { Steel }, if body == Blue { 1.231 } else { 1.219 }, 0.275),
        }
    }

    #[test]
    fn contact_liner_and_dual_gap_match_the_well() {
        for body in RoadVehicle::ALL {
            for (j, [z, r]) in spec(body).axles.into_iter().enumerate() {
                let (kind, outer, width) = section(body, j == 0);
                let dual = kind == WheelKind::Dual;
                let total = if dual { 2. * width + GAP } else { width };
                for distant in [false, true] {
                    let k = road_kit(distant, matches!(body, Blue | Green));
                    axle(&k, distant, z, r, outer, width, kind);
                    let mut contact = [[false; 2]; 2];
                    let mut shaft = [false; 2];
                    let mut shoulders = [[false; 2]; 2];
                    let cuts = if distant { 2. } else { 6. };
                    // Closest point on a straight chord of the opening.
                    let well = (r + 0.045) * (std::f64::consts::FRAC_PI_4 / cuts).cos();
                    for v in k.complete().vertices {
                        let p = v.p();
                        let side = usize::from(p.x > 0.);
                        let d = outer - p.x.abs();
                        let radial = (p.y - r).hypot(p.z - z);
                        assert!((-1e-6..=total + INSET + 1e-6).contains(&d));
                        assert!(p.y >= -1e-6 && radial <= r + 1e-6 && radial < well);
                        if p.y.abs() < 1e-6 && (p.z - z).abs() < 1e-6 {
                            contact[side][usize::from(d > total * 0.5)] = true;
                        }
                        if (d - total - INSET).abs() < 1e-6 {
                            assert!((radial - 0.078 * r).abs() < 1e-6);
                            shaft[side] = true;
                        }
                        if dual && !distant && radial > r * 0.8 {
                            assert!(d <= width + 1e-6 || d >= width + GAP - 1e-6);
                            shoulders[side][0] |= (d - width).abs() < 1e-6;
                            shoulders[side][1] |= (d - width - GAP).abs() < 1e-6;
                        }
                    }
                    assert_eq!(contact, [[true; 2]; 2]);
                    if !distant {
                        assert_eq!(shaft, [true; 2]);
                        if dual {
                            assert_eq!(shoulders, [[true; 2]; 2]);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn finished_axles_have_no_folded_faces_or_extra_subdivision() {
        for body in RoadVehicle::ALL {
            for (j, [z, r]) in spec(body).axles.into_iter().enumerate() {
                let (kind, outer, width) = section(body, j == 0);
                for distant in [false, true] {
                    let k = road_kit(distant, matches!(body, Blue | Green));
                    axle(&k, distant, z, r, outer, width, kind);
                    let g = k.complete();
                    let count = g.indices.len() / 3;
                    for face in g.vertices.chunks_exact(4) {
                        let [a, b, c, d] = [0_usize, 1, 2, 3].map(|i| face[i].p());
                        let left = *(b - a).cross(c - a);
                        let right = *(c - a).cross(d - a);
                        assert!(left.dot(right) > 0.);
                    }
                    if distant {
                        assert_eq!(count, 48);
                    } else {
                        assert!(count <= if kind == WheelKind::Dual { 1950 } else { 1550 });
                    }
                    let model = if distant {
                        shape::far(g, body)
                    } else if matches!(body, Kia | Blue | Green) {
                        shape::pressed_flat(g)
                    } else {
                        shape::pressed(g, body)
                    };
                    assert_eq!(model.indices.len() / 3, count);
                    for face in model.indices.chunks_exact(3) {
                        let [a, b, c] = [0_usize, 1, 2].map(|i| model.vertices[face[i] as usize].p());
                        assert!((b - a).cross(c - a).length() > 1e-10);
                    }
                }
            }
        }
    }
}
