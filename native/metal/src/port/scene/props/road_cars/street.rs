//! Local street fleet. Metres, +Z forward, +X driver's side, road at Y=0.
//!
//! Register under road_cars. Switch traffic meshes, footprints, overlays and
//! parked batches together. In particular the short hatch uses the old Kia
//! slot with its brake lamps 68 cm farther forward. Keep the original
//! road_cars::road_body available to the emergency vehicle panel cutters.
//! The two-wheel vehicle has a separate cache and does not index RoadVehicle.
use super::*;
pub use super::{Bus, RoadVehicle};
use std::sync::OnceLock;

mod citybus;
mod compact;
mod courier;
pub(super) use courier::CLOTH;
mod estate;
mod finish;
mod flatbed;
mod running;
mod saloon;

#[cfg(test)]
mod tests;

/// Distance tests use squared horizontal metres from the same eye as traffic.
pub const NEAR_BODY: f64 = 168.;
pub const LAST_BODY: f64 = 535.;
pub const LAST_BEAM: f64 = 225.;
pub const LAST_BRAKE: f64 = 240.;

/// None means the body is culled. True selects the distant mesh.
pub fn distant_at(distance_sq: f64) -> Option<bool> {
    (0. ..=LAST_BODY * LAST_BODY).contains(&distance_sq).then_some(distance_sq >= NEAR_BODY * NEAR_BODY)
}

/// All longitudinal measurements are relative to the mesh origin, not the
/// midpoint of the axles. Width and half include the protruding fittings.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    /// Half width, including mirrors.
    pub width: f64,
    pub half: f64,
    /// Rear, then front. Each pair is [centre z, rolling radius].
    pub axles: [[f64; 2]; 2],
    /// Brake box [absolute x, y, z, width, height]. Zero x means a single lamp.
    pub lamp: [f64; 5],
    /// Lateral road-light offset, independent of the lens width.
    pub beam: f64,
    pub paint: &'static [u32],
    /// Maximum indexed triangles in one complete near / distant body.
    pub budget: [usize; 2],
}

const CARS: &[u32] = &[0xeceeea, 0xc7cbcd, 0x283339, 0x303237, 0x838992, 0xdee2e3, 0x364354, 0xbdbbb5, 0x1c1d23, 0x772624];
const SALOON: Spec = Spec {
    width: 1.07,
    half: 2.46,
    axles: [[-1.42, 0.334], [1.44, 0.334]],
    lamp: [0.644, 0.621, -2.383, 0.455, 0.051],
    beam: 0.68,
    paint: CARS,
    budget: [8500, 450],
};
const URBAN: Spec = Spec {
    width: 1.42,
    half: 5.54,
    axles: [[-2.91, 0.478], [2.49, 0.478]],
    lamp: [1.08, 0.89, -5.466, 0.13, 0.49],
    beam: 0.91,
    paint: CARS,
    budget: [9000, 520],
};

pub fn spec(kind: RoadVehicle) -> &'static Spec {
    use RoadVehicle::*;
    match kind {
        Sedan => &SALOON,
        Taxi => &Spec { axles: [[-1.415, 0.334], [1.46, 0.334]], paint: &[0xeceeea, 0xeceeea, 0xc7cbcd, 0xf17522], ..SALOON },
        Suv => &Spec { axles: [[-1.46, 0.380], [1.44, 0.380]], lamp: [0.65, 0.62, -2.39, 0.46, 0.095], budget: [9500, 460], ..SALOON },
        Blue => &URBAN,
        Green => &Spec { axles: [[-2.94, 0.479], [2.58, 0.479]], ..URBAN },
        Kia => &Spec {
            width: 0.98,
            half: 1.81,
            axles: [[-1.27, 0.290], [1.10, 0.290]],
            lamp: [0.584, 0.743, -1.785, 0.170, 0.222],
            beam: 0.553,
            budget: [8000, 430],
            paint: CARS,
        },
        Truck => &Spec {
            width: 1.01,
            half: 2.60,
            axles: [[-1.252, 0.278], [1.388, 0.323]],
            lamp: [0.63, 0.603, -2.593, 0.26, 0.105],
            beam: 0.68,
            budget: [8800, 490],
            paint: &[0xf2f2eb, 0xe8ebe9, 0xf4f4f2, 0x224984, 0x2b4b78, 0x173a70, 0xb2b9bc],
        },
        Van => &Spec {
            width: 1.13,
            half: 2.65,
            axles: [[-1.6375, 0.364], [1.6375, 0.364]],
            lamp: [0.876, 1.105, -2.646, 0.096, 0.42],
            beam: 0.68,
            budget: [9500, 460],
            paint: &[0x25262b, 0x373d44, 0x222327, 0xa7adb2, 0xc3c8cc, 0xe9eceb, 0xf4f3ee, 0x414b58],
        },
    }
}

pub fn delivery_spec() -> &'static Spec {
    &Spec {
        width: 0.42,
        half: 1.10,
        axles: [[-0.53, 0.25], [0.79, 0.25]],
        lamp: [0., 0.646, -0.873, 0.208, 0.062],
        beam: 0.,
        budget: [6200, 620],
        paint: &[0xe9ebed, 0x29303a, 0xca3533, 0x202124, 0xd6dbde],
    }
}

/// Queue lengths and crossing stops use this unpadded distance.
pub fn vehicle_half(kind: RoadVehicle) -> f64 {
    spec(kind).half
}

/// Local offset, scale and linear multiplier for the existing traffic pools.
/// Use the same road slope and heading as the body, before the shadow offset.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub center: Point,
    pub size: Point,
    pub color: Point,
}

impl Spec {
    pub fn color(&self, seed: u32) -> u32 {
        self.paint[(seed >> 10) as usize % self.paint.len()]
    }

    /// Oriented half extents for VehicleGrid. The 18 cm is applied once.
    pub fn claim(&self) -> (f64, f64) {
        (self.width, self.half + 0.18)
    }

    pub fn brakes(&self) -> impl ExactSizeIterator<Item = Patch> {
        let [x, y, z, w, h] = self.lamp;
        [-x, x].into_iter().take(if x == 0. { 1 } else { 2 }).map(move |left| Patch {
            center: [left, y, z],
            size: [w, h, 0.036],
            color: [1.; 3],
        })
    }

    /// Add this offset vertically in world space, then use the body rotation.
    pub fn contact(&self) -> Patch {
        let size = if self.beam == 0. { [1.40, 1., 3.0] } else { [self.width + 2., 1., self.half * 2. + 1.95] };
        Patch { center: [0., 0.045, 0.], size, color: [1.; 3] }
    }

    /// Night-only projected light. The brake overlay itself also runs by day.
    /// Reserve room for the iterator as a whole before writing the first pool.
    pub fn beams(&self, braking: bool) -> impl ExactSizeIterator<Item = Patch> {
        let bike = self.beam == 0.;
        let front = Patch {
            center: [-self.beam, 0.093, self.half + 2.66],
            size: [if bike { 2.05 } else { 2.77 }, 1., 7.92],
            color: [0.65, 0.81, 1.08],
        };
        let other = Patch { center: [self.beam, front.center[1], front.center[2]], ..front };
        let rear = Patch {
            center: [0., 0.087, -self.half - 0.42],
            size: [
                if bike {
                    1.28
                } else if self.width > 1.3 {
                    3.4
                } else {
                    2.7
                },
                1.,
                2.25,
            ],
            color: [0.65, 0.023, 0.008],
        };
        let count = if bike { 1 } else { 2 };
        [front, if bike { rear } else { other }, rear].into_iter().take(count + usize::from(braking))
    }
}

/// One finished mesh per body. Complete the UVs on the four independent
/// vertices of each panel before shape processing shares their vertices.
pub fn road_body(kind: RoadVehicle, distant: bool, route: Option<&str>) -> Geometry {
    use RoadVehicle::*;
    let k = road_kit(distant, matches!(kind, Blue | Green));
    match kind {
        Sedan | Taxi => saloon::build(&k, kind == Taxi, distant),
        Suv | Van => estate::build(&k, kind == Van, distant),
        Kia => compact::build(&k, distant),
        Truck => flatbed::build(&k, distant),
        Blue | Green => citybus::build(&k, kind == Green, distant, if distant { None } else { route }),
    }
    let mut g = k.complete();
    if !matches!(kind, Blue | Green) {
        finish::uv(&mut g);
    }
    if distant {
        shape::far(g, kind)
    } else if matches!(kind, Kia | Blue | Green) {
        // The previous compact's axle centres are those of a longer saloon.
        shape::pressed_flat(g)
    } else {
        shape::pressed(g, kind)
    }
}

pub fn bus_body(kind: Bus, distant: bool, route: Option<&str>) -> Geometry {
    match kind {
        Bus::Blue => road_body(RoadVehicle::Blue, distant, route),
        Bus::Green => road_body(RoadVehicle::Green, distant, route),
        Bus::Red => super::bus_body(kind, distant, route),
    }
}

type Cached = OnceLock<Arc<Geometry>>;
static FLEET_CACHE: [[Cached; 8]; 2] = [const { [const { OnceLock::new() }; 8] }; 2];
static BIKE_CACHE: [[Cached; 2]; 2] = [const { [const { OnceLock::new() }; 2] }; 2];

pub fn shared(kind: RoadVehicle, distant: bool) -> &'static Arc<Geometry> {
    FLEET_CACHE[distant as usize][kind as usize].get_or_init(|| Arc::new(road_body(kind, distant, None).bound()))
}

pub fn standing(kind: RoadVehicle) -> &'static Arc<Geometry> {
    // Whole stations are compared without the new props.
    #[cfg(test)]
    if super::super::BARE.get() {
        return super::standing(kind);
    }
    shared(kind, false)
}

/// A parked bike deploys its stand, a running one has a rider. It never replaces a bus or a hatchback.
pub fn delivery(distant: bool, parked: bool) -> &'static Arc<Geometry> {
    BIKE_CACHE[distant as usize][parked as usize].get_or_init(|| {
        let k = road_kit(distant, false);
        courier::build(&k, distant, parked);
        Arc::new(shape::pressed_flat(k.complete()).bound())
    })
}

/// Leaves only the near bodies of `banded` in a model that is given one range
/// as a whole. Both would be drawn over each other otherwise.
pub(crate) fn one_band(model: &mut crate::model::Model) {
    model.draws.retain(|d| d.material != FLEET || d.range.is_none_or(|r| r.near == 0.));
}

/// Substitute at the stationary batch boundary. Older callers and service
/// vehicles can coexist with the new cache during a staged rollout.
pub(crate) fn banded(mut draw: Draw) -> Vec<Draw> {
    let crate::model::Shape::Standard(near) = &draw.shape else { return vec![draw] };
    if draw.material != FLEET || draw.instances.is_empty() || draw.range.is_some() {
        return vec![draw];
    }
    let matches = |cache: &Cached| cache.get().is_some_and(|g| Arc::ptr_eq(g, near));
    let far = if let Some(slot) = FLEET_CACHE[0].iter().position(matches) {
        shared(RoadVehicle::ALL[slot], true)
    } else if matches(&BIKE_CACHE[0][1]) {
        delivery(true, true)
    } else {
        return super::banded(draw);
    };
    let mut cells = BTreeMap::<[i64; 2], Vec<_>>::new();
    for instance in draw.instances.drain(..) {
        let [x, _, z] = instance.columns[3].map(f64::from);
        cells.entry([x, z].map(|v| (v / CELL).floor() as i64)).or_default().push(instance);
    }
    let mut draws = Vec::with_capacity(2 * cells.len());
    for ([x, z], instances) in cells {
        let y = instances.iter().map(|i| f64::from(i.columns[3][1])).sum::<f64>() / instances.len() as f64;
        let center = v3((x as f64 + 0.5) * CELL, y, (z as f64 + 0.5) * CELL);
        for (shape, instances, min, max) in [(near, instances.clone(), 0., NEAR), (far, instances, NEAR, f64::INFINITY)] {
            let mut part = Draw::instanced(shape, FLEET, instances);
            part.range = Some(Range { center, near: min, far: max, hysteresis: 0. });
            part.cast_shadow = draw.cast_shadow;
            part.receive_shadow = draw.receive_shadow;
            draws.push(part);
        }
    }
    draws
}
