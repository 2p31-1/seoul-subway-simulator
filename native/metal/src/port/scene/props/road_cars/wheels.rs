//! One RoadKit draw, in metres. +Z forward. The body owns the arch,
//! its 45 mm radial clearance and the lining 24 mm inboard of the tyre.
//! Only solid colours are used here, never the lamp or route tiles.
//! Rim radii follow nominal diameters (inches × 0.0127). Reference sizes:
//! 215/55R17, 235/45R18 https://www.kia.com/kr/vehicles/k5/specification
//! 195 R15C front, 145 R13C rear https://www.hyundai.com/kr/ko/e/vehicles/porter2/intro
//! 275/70R22.5 https://www.hyundai.com/kr/ko/c/products/bus/elec-city
//! The section, tread, dish depth, finish and bolt patterns are estimates.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WheelKind {
    Alloy,
    Sport,
    Suv,
    Van,
    Steel,
    Dual,
}

const GAP: f64 = 0.020;
const SIDE: i32 = 0x292a2e;
const GROOVE: i32 = 0x111317;
const SHADOW: i32 = 0x353c43;
const METAL: i32 = 0x8c9296;

/// One call per axle, for *both* sides. outer is the positive X envelope.
/// width is the section of one tyre, even on the twin rear assembly.
/// Pass [z, radius, outer - total_width - 0.024] to common::arched_body.
pub(super) fn axle(kit: &RoadKit, distant: bool, z: f64, radius: f64, outer: f64, width: f64, kind: WheelKind) {
    let dual = kind == WheelKind::Dual;
    let total = if dual { width * 2. + GAP } else { width };
    for sign in [-1., 1.] {
        let wheel = Wheel {
            kit,
            sign,
            outer,
            radius,
            z,
        };
        if distant {
            wheel.far(total);
            continue;
        }
        wheel.tyre(0., width, false);
        wheel.rim(kind, width);
        if dual {
            // Two independent contact patches. The shadowed inner tyre
            // has plain sidewalls. A short drum connects the two discs.
            wheel.tyre(width + GAP, width, true);
            wheel.band((width + GAP, 0.28), (width, 0.28), 8, SHADOW);
        }
        // The small truck's innermost shaft lands on a narrow bevelled
        // beam (x=0.526 m). Keep its radius below the 27.5 mm end flat.
        wheel.band((total + 0.024, 0.08), (total, 0.08), 8, SHADOW);
    }
}

struct Wheel<'a> {
    kit: &'a RoadKit,
    sign: f64,
    outer: f64,
    radius: f64,
    z: f64,
}

// Section coordinates are (depth inwards from outer, fraction of radius).
type Section = (f64, f64);

impl Wheel<'_> {
    fn point(&self, (depth, r): Section, angle: f64) -> Point {
        let (sin, cos) = js::sin_cos(angle);
        [
            self.sign * (self.outer - depth),
            self.radius * (1. + r * cos),
            self.z + self.sign * self.radius * r * sin,
        ]
    }

    // Traverse the cross-section from the inboard bead over the crown
    // to the hub. Reversing both X and the angular direction preserves
    // the outward winding on the passenger side.
    fn band(&self, from: Section, to: Section, n: i32, tone: i32) {
        let kit = self.kit;
        kit_macros!(kit);
        let step = 2. * js::PI / f64::from(n);
        for i in 0..n {
            let a = f64::from(i) * step;
            let b = f64::from(i + 1) * step;
            panel!(self.point(from, a), self.point(from, b), self.point(to, b), self.point(to, a), tone);
        }
    }

    // Fan from a point on the perimeter, n - 2 nondegenerate triangles.
    fn cap(&self, profile: Section, n: i32, inward: bool, tint: i32) {
        let kit = self.kit;
        kit_macros!(kit);
        let step = if inward { -2. } else { 2. } * js::PI / f64::from(n);
        let at = |i: i32| self.point(profile, f64::from(i) * step);
        for i in (1..n - 2).step_by(2) {
            panel!(at(0), at(i), at(i + 1), at(i + 2), tint);
        }
    }

    // 16 tread, 6 face, 2 inset-colour triangles per side. A twin rolls
    // on one broad tread at this distance and keeps its overall width.
    fn far(&self, width: f64) {
        self.band((width, 1.), (0.002, 1.), 8, RUBBER);
        self.cap((0.002, 1.), 8, false, RUBBER);
        let kit = self.kit;
        kit_macros!(kit);
        // The upper edge meets the sidewall, the lower edge catches light.
        let q = |i: i32| {
            self.point(
                (if i == 0 || i == 3 { 0.002 } else { 0. }, 0.55),
                (0.25 + 0.5 * f64::from(i)) * js::PI,
            )
        };
        panel!(q(0), q(1), q(2), q(3), METAL);
    }

    fn tyre(&self, base: f64, width: f64, inner: bool) {
        let ring = |d, r| (base + width * d, r);
        let back = ring(1., 0.87);
        let front = ring(0., 0.87);
        self.cap(back, 24, true, GROOVE);
        self.band(back, ring(0.9, 1.), 24, RUBBER);
        if inner {
            self.band(ring(0.9, 1.), ring(0.1, 1.), 24, RUBBER);
            self.cap(front, 24, false, SIDE);
        } else {
            // One recessed channel with a sloping wall on either side.
            self.band(ring(0.9, 1.), ring(0.55, 1.), 24, RUBBER);
            self.band(ring(0.55, 1.), ring(0.5, 0.984), 24, GROOVE);
            self.band(ring(0.5, 0.984), ring(0.45, 1.), 24, GROOVE);
            self.band(ring(0.45, 1.), ring(0.1, 1.), 24, RUBBER);
        }
        self.band(ring(0.1, 1.), front, 24, RUBBER);
    }

    fn rim(&self, kind: WheelKind, width: f64) {
        use WheelKind::*;
        // The front of a commercial wheel is convex. Its reversed twin
        // uses a deep dish. The hub never protrudes past the tyre section.
        let heavy = self.radius > 0.42;
        let (inches, recess, studs, pitch, tint) = match kind {
            Alloy => (17., 0.09, 5, 3, CHROME),
            Sport => (18., 0.07, 5, 2, 0x959fa7),
            Suv => (19., 0.10, 5, 4, CHROME),
            Van => (17., 0.10, 6, 3, 0xa2a9ac),
            Steel if heavy => (22.5, 0.06, 10, 3, METAL),
            Dual if heavy => (22.5, 0.43, 10, 3, METAL),
            Steel if width < 0.21 => (15., 0.06, 6, 4, METAL),
            Steel => (16., 0.08, 5, 3, 0xa2a6a7),
            Dual => (13., 0.43, 6, 4, 0x888888),
        };
        let bead = inches * 0.0127 / self.radius;
        let lip = (0.014, bead);
        let edge = (0.011, bead - 0.046);
        let shoulder = (width * 0.16, bead - 0.084);
        let hub = (width * recess, 0.257);
        self.band((0., 0.87), lip, 24, SIDE);
        self.band(lip, edge, 24, CHROME);
        self.band(edge, shoulder, 24, if kind == Dual { SHADOW } else { METAL });
        let kit = self.kit;
        kit_macros!(kit);
        let step = js::PI / 12.;
        for i in 0..24 {
            let a = f64::from(i) * step;
            let b = f64::from(i + 1) * step;
            let color = match i % pitch {
                0 => 0x262b30,
                1 => tint,
                _ => {
                    if kind == Suv {
                        SHADOW
                    } else {
                        0x69727b
                    }
                }
            };
            panel!(
                self.point(shoulder, a),
                self.point(shoulder, b),
                self.point(hub, b),
                self.point(hub, a),
                color
            );
        }
        self.cap(hub, 24, false, tint);
        self.band((hub.0, 0.115), (hub.0 - 0.004, 0.094), 8, SHADOW);
        self.cap((hub.0 - 0.004, 0.094), 8, false, METAL);
        self.nuts(hub.0, studs);
    }

    fn nuts(&self, depth: f64, count: i32) {
        let kit = self.kit;
        kit_macros!(kit);
        for k in 0..count {
            let [x, y, z] = self.point((depth, 0.184), 2. * js::PI * f64::from(k) / f64::from(count));
            let bolt = |i: i32, cap: bool| {
                let (s, c) = js::sin_cos(f64::from(i) * js::PI / 3.);
                let (lift, r) = if cap { (0.006, 0.010) } else { (0., 0.014) };
                [x + self.sign * lift, y + r * c, z + self.sign * r * s]
            };
            for i in 0..6 {
                panel!(bolt(i, false), bolt(i + 1, false), bolt(i + 1, true), bolt(i, true), SHADOW);
            }
            panel!(bolt(0, true), bolt(1, true), bolt(2, true), bolt(3, true), 0x828990);
            panel!(bolt(0, true), bolt(3, true), bolt(4, true), bolt(5, true), 0x828990);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::WheelKind::*;
    use super::*;

    #[test]
    fn section_bounds_and_axle_cost() {
        // Near per side: outer tyre 310, rim 214, cap 22, stub 16,
        // 16 per nut and 204 for a second tyre with its connecting drum.
        for (style, radius, width, studs) in [
            (Alloy, 0.334, 0.226, 5),
            (Sport, 0.334, 0.226, 5),
            (Suv, 0.380, 0.245, 5),
            (Van, 0.364, 0.225, 6),
            (Steel, 0.334, 0.226, 5),
            (Steel, 0.323, 0.195, 6),
            (Steel, 0.478, 0.275, 10),
            (Dual, 0.278, 0.145, 6),
            (Dual, 0.490, 0.275, 10),
        ] {
            for distant in [false, true] {
                let kit = road_kit(distant, radius > 0.42);
                let z = -1.252;
                let outer = 1.231;
                axle(&kit, distant, z, radius, outer, width, style);
                let g = kit.complete();
                let second = style == Dual;
                let total = if second { width * 2. + GAP } else { width };
                let near = 2 * (562 + 16 * studs + if second { 204 } else { 0 });
                assert_eq!(g.indices.len() / 3, if distant { 48 } else { near });
                let mut contacts = [false; 4];
                for v in g.vertices {
                    let p = v.p();
                    let depth = outer - p.x.abs();
                    assert!((-1e-6..=total + 0.024001).contains(&depth));
                    assert!((p.y - radius).hypot(p.z - z) <= radius + 1e-6);
                    if p.y.abs() < 1e-6 && (p.z - z).abs() < 1e-6 {
                        let side = usize::from(p.x > 0.) * 2;
                        contacts[side + usize::from(depth > total * 0.5)] = true;
                    }
                }
                assert!(contacts.into_iter().all(|hit| hit));
            }
        }
    }
}
