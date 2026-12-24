//! Placeable alley furniture for a town plot. No station or track offsets.
//!
//! All sizes are metres in local XYZ order. Y is up and +Z faces the lane.
//! The caller checks pedestrian and gate clearance first, then groups a
//! frontage with the common near (<25 m) and mid (25–80 m) distance bands.
//! Skip the group beyond 80 m. Use the same seed at both distances.
//!
//! For a town plot's level 1.3 or 2.2 m opening use
//! `gate_between(b, a, z, stable_id, lod)`. A 2.62 m bay can take
//! `model(b, foot, -street_angle, stable_id, lod, Alley::Gate)`.
//! Replace a plain gate or roof tank at its existing site. Do not build a
//! second one over it. Choose the wall tangent so the face points outside.
//!
//! Photo references are video IDs and seconds. Physical product sizes are
//! scale references only. The variants have no logos, addresses or ad copy.
use super::{Arc, Batch, Frame, Geometry, LazyLock, Lod, Mat, UNITS, Vector3, facade, facade_sites, js, street, v3};
use crate::geom::CylinderGeometry;
use facade_sites::unplaced::{self, Study};

mod courtyard;
mod gate;
mod scooter;
mod utility;

pub use gate::gate_between;
pub use utility::{LINE_HEIGHT, connect, connect_aligned, strand};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alley {
    /// Centre of the footing. Adjacent sections repeat every 2.40 m on X.
    Wall,
    /// Centre of the entire footprint, including the two threshold steps.
    Gate,
    /// Bottom centre on a wall. Pipes and handles project toward +Z.
    Meters,
    /// Bottom centre on a wall including the support brackets and drip tray.
    Condenser,
    /// Base centre on a level roof. Includes the plinth.
    Tank,
    /// Between the four feet, long axis parallel to X.
    DryingRack,
    /// Ground between wheel contacts. The front wheel points along +Z.
    Delivery,
    /// Centre of the base, including space for the leaves.
    Planter,
    /// Bottom centre of one tied refuse bag.
    Sack,
    /// Centre of a standalone communications pole. The lamp is separate.
    Pole,
    /// First support at LINE_HEIGHT. Sample span runs 12 m towards +X.
    /// For arbitrary spans use connect() with two attachment points.
    Wires,
    /// Centre of the rear fixing plate at the wall or pole surface.
    Lamp,
}

impl Alley {
    pub const ALL: [Self; 12] = [
        Self::Wall,
        Self::Gate,
        Self::Meters,
        Self::Condenser,
        Self::Tank,
        Self::DryingRack,
        Self::Delivery,
        Self::Planter,
        Self::Sack,
        Self::Pole,
        Self::Wires,
        Self::Lamp,
    ];

    /// Conservative local placement box (centre relative to p, full size).
    /// For Meters and Condenser the rear plane is z=0. For Lamp reserve
    /// +/- 0.30 m vertically about the fixing point.
    pub fn bounds(self) -> (Vector3, Vector3) {
        let size = match self {
            Self::Wall => v3(2.40, 1.86, 0.34),
            Self::Gate => v3(2.62, 2.53, 0.84),
            Self::Meters => v3(1.06, 2.09, 0.28),
            Self::Condenser => v3(1.04, 0.87, 0.44),
            Self::Tank => v3(1.41, 1.72, 1.48),
            Self::DryingRack => v3(1.94, 1.08, 0.61),
            Self::Delivery => v3(0.84, 1.39, 2.20),
            Self::Planter => v3(0.66, 0.87, 0.66),
            Self::Sack => v3(0.42, 0.47, 0.36),
            Self::Pole => v3(0.62, 7.45, 0.76),
            Self::Wires => v3(12.08, 0.71, 0.38),
            Self::Lamp => v3(0.31, 0.60, 1.09),
        };
        let center = match self {
            Self::Meters | Self::Condenser => v3(0., size.y / 2., size.z / 2.),
            Self::Lamp => v3(0., 0., size.z / 2.),
            Self::Wires => v3(6., -0.21, 0.),
            _ => v3(0., size.y / 2., 0.),
        };
        (center, size)
    }

    #[cfg(test)]
    fn name(self) -> &'static str {
        match self {
            Self::Wall => "Alley-Wall",
            Self::Gate => "Alley-Gate",
            Self::Meters => "Alley-Meters",
            Self::Condenser => "Alley-Condenser",
            Self::Tank => "Alley-Tank",
            Self::DryingRack => "Alley-DryingRack",
            Self::Delivery => "Alley-Delivery",
            Self::Planter => "Alley-Planter",
            Self::Sack => "Alley-Sack",
            Self::Pole => "Alley-Pole",
            Self::Wires => "Alley-Wires",
            Self::Lamp => "Alley-Lamp",
        }
    }

    #[cfg(test)]
    fn budget(self) -> usize {
        match self {
            Self::Pole | Self::Delivery | Self::Wires => 1500,
            _ => 600,
        }
    }
}

/// Returns the same conservative size as Alley::bounds().1, in metres.
/// For example, mount a lamp at a pole's front surface 4.65 m above grade.
/// A pole's wires attach at LINE_HEIGHT. Only one end owns a span.
pub fn model(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Alley) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    match kind {
        Alley::Wall => courtyard::wall(&f, seed, lod),
        Alley::Gate => {
            // O2w-twbAeRQ 198, 342 s. Keep the smaller leaf and long step.
            unplaced::model(b, f.at(0., 0., -0.29), yaw, seed, lod, Study::Entry);
        }
        Alley::Meters => {
            // O2w-twbAeRQ 270, 612 s. Twin risers and utility box.
            unplaced::model(b, f.at(-0.06, 0., 0.), yaw, seed, lod, Study::Meters);
        }
        Alley::Condenser => {
            // O2w-twbAeRQ 504, 537 s. The facade part adds a grille to
            // an existing housing. The standalone model needs its own box.
            let unit = Frame::new(b, f.at(-0.072, 0.542, 0.), yaw);
            unit.block(0., 0., 0.22, 0.85, 0.6, 0.34, if seed & 1 == 0 { 0xd2d3cc } else { 0xccc9b9 });
            facade_sites::condenser(&unit, lod);
        }
        Alley::Tank => courtyard::tank(&f, seed, lod),
        Alley::DryingRack => courtyard::rack(&f, seed, lod),
        Alley::Delivery => scooter::draw(&f, seed, lod),
        Alley::Planter => courtyard::planter(&f, seed, lod),
        Alley::Sack => {
            // Singil at 522 s. The common bag has a shaped neck and knot.
            street::litter(b, p, yaw, seed, lod, street::Litter::TrashBag);
        }
        Alley::Pole => utility::pole(&f, seed, lod),
        Alley::Wires => {
            let _ = connect(b, p, f.at(12., 0., 0.), seed, lod);
        }
        Alley::Lamp => utility::lamp(&f, seed, lod),
    }
    kind.bounds().1
}

type Point = [f64; 3];

// Instance matrices ultimately store f32 coordinates.
fn valid_pair(a: Vector3, z: Vector3) -> bool {
    a.to_array().into_iter().chain(z.to_array()).all(|x| (x as f32).is_finite())
}

fn rod(f: &Frame<'_>, a: Point, b: Point, width: f64, tint: u32) {
    let at = |[x, y, z]: Point| f.at(x, y, z);
    f.batch.rod(Mat::BASE, at(a), at(b), width * 0.5, tint, width);
}

fn shape(f: &Frame<'_>, g: &Arc<Geometry>, [x, y, z]: Point, [w, h, d]: Point, tint: u32) {
    let p = f.at(x, y, z);
    f.batch.solid(g, Mat::BASE, p.x, p.y, p.z, w, h, d, tint, f.yaw);
}

fn drum(f: &Frame<'_>, p: Point, d: f64, h: f64, tint: u32) {
    shape(f, &UNITS.tube, p, [d, h, d], tint);
}

#[cfg(test)]
pub(super) fn samples(test: &mut impl FnMut(&str, usize, &dyn Fn(&Batch, Vector3, f64, u32, Lod) -> Vector3)) {
    for kind in Alley::ALL {
        test(kind.name(), kind.budget(), &|b, p, yaw, s, lod| {
            model(b, p, yaw, s, lod, kind)
        });
    }
}

#[cfg(test)]
mod tests;
