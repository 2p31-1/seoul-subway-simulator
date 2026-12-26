//! Station approaches. Origin on the finished ground, +Z to the kerb or aisle.
//! Dimensions above grade in metres are estimates from the photographs. The
//! existing canopies have 0.30 m anchors. Do not put them on a suspended deck.
//! Reserve the open side separately for pedestrians and moving bicycles.
use super::*;
use crate::scene::props::forecourt_transit::{self, TaxiRank};
use crate::scene::props::form::{Form, GLOSSY, MATTE, METAL};
use crate::scene::props::square_kr::{self, Stand};
use crate::scene::props::street_kr::{self, Street, mesh_of};
use crate::scene::props::street_more_kr::More;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mobility {
    /// Five places and three bicycles, front wheels towards -Z.
    BikeRack,
    /// Dark pitched sheet, as at Dalmi and Seonbu 3/4.
    BikeRoof,
    /// The same five-place module without cycles, as at Seonbu 5.
    BikeEmpty,
    /// Green arched cover, Munsan. Check for its existing long row first.
    BikeHood,
    /// Shallow grey cap over dark steel uprights, Sincheon / Siheung City Hall.
    BikeArch,
    /// Parked single, front wheel at +Z. Leave the walking line clear.
    Kickboard,
    /// Glazed shelter. Use only where no route-specific stop has been placed.
    BusStop,
    TaxiStand,
    /// Munsan, dark barrel roof and tubular front returns.
    TaxiArch,
    TaxiPost,
    /// One white U on existing asphalt. +Z is the open end.
    ParkingBay,
    /// White U with two wheel stops on its -Z end.
    ParkingStop,
    /// Closed barrier. +Z faces arriving cars, mechanism at the +X end.
    Barrier,
    /// Separate terminal. The reader faces +Z towards the driver's side.
    PayStation,
}

use Mobility::*;

pub(super) fn size(kind: Mobility) -> Vector3 {
    match kind {
        BikeRack => v3(3.60, 1.10, 1.80),
        BikeRoof | BikeEmpty => v3(3.70, 2.28, 2.00),
        BikeHood => v3(3.70, 2.32, 2.00),
        BikeArch => v3(3.70, 2.44, 2.00),
        Kickboard => v3(0.556, 1.219, 1.196),
        BusStop => v3(3.20, 2.49, 1.48),
        TaxiStand => v3(3.60, 2.69, 2.088),
        TaxiArch => v3(3.60, 3.08, 2.088),
        TaxiPost => v3(0.40, 2.40, 0.237),
        ParkingBay => v3(2.50, 0.011, 5.00),
        ParkingStop => v3(2.50, 0.12, 5.00),
        Barrier => v3(3.60, 1.15, 0.45),
        PayStation => v3(0.48, 1.32, 0.43),
    }
}

pub(super) fn model(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Mobility) -> Vector3 {
    match kind {
        BikeRack | BikeRoof | BikeEmpty | BikeHood | BikeArch | Kickboard => return bicycles(b, p, yaw, seed, lod, kind, [0., 0.]),
        // Siheung City Hall 1 (#27267): a dark frame and greenish glass.
        BusStop => More::Shelter.draw(b, p, yaw, seed, lod),
        TaxiStand | TaxiPost | TaxiArch => {
            let form = if kind == TaxiPost { TaxiRank::Post } else { TaxiRank::Shelter };
            forecourt_transit::taxi_rank(b, p, yaw, seed, lod, form);
            if kind == TaxiArch {
                mesh_of("taxi barrel cap", lod, taxi_cap).put(b, p, yaw);
            }
        }
        ParkingBay | ParkingStop => return parking(b, p, yaw, seed, lod, kind, [0., 0.]),
        Barrier => mesh_of("forecourt lowered arm", lod, barrier).put(b, p, yaw),
        PayStation => mesh_of("forecourt terminal", lod, terminal).put(b, p, yaw),
    }
    size(kind)
}

// Rise is measured in local X and Z. Preserve the footprint and keep
// uprights vertical while ground contacts follow the same plane.
fn ground_pose(p: Vector3, yaw: f64, rise: [f64; 2]) -> Matrix4 {
    let mut pose = *Matrix4::new().make_rotation_y(yaw).set_position(p.x, p.y, p.z);
    pose.elements[1] = rise[0];
    pose.elements[9] = rise[1];
    pose
}

// Goksan (#42266, #42267) and the 2016 Munsan car park photographs.
// Keep adjacent centres 2.50 m apart. The two 50 mm edges then share a
// 100 mm stripe without coincident faces. No paving, vehicle or gate.
pub(super) fn parking(b: &Batch, p: Vector3, yaw: f64, _seed: u32, lod: Lod, kind: Mobility, rise: [f64; 2]) -> Vector3 {
    debug_assert!(matches!(kind, ParkingBay | ParkingStop));
    // Both assets use the same ground plane, y = p.y + rise.x * x + rise.z * z.
    // The caller checks residual pavement variation (at most 6 mm).
    let pose = ground_pose(p, yaw, rise);
    mesh_of("forecourt white U", Lod::Mid, stripes).set(b, &pose);
    if kind == ParkingStop {
        mesh_of("forecourt wheel stops", lod, stops).set(b, &pose);
    }
    size(kind)
}

fn stripes(f: &mut Form, _: bool) {
    let mut line = |a, b, c, d| {
        f.quad(MATTE, 0xe5e4dc, [[a, 0.011, c], [a, 0.011, d], [b, 0.011, d], [b, 0.011, c]]);
    };
    line(-1.25, -1.2, -2.45, 2.5);
    line(1.2, 1.25, -2.45, 2.5);
    line(-1.25, 1.25, -2.5, -2.45);
}

// Sincheon municipal lot, public photos at https://app.modu.kr/p/234286 .
// These are separate models. The centre of the lot cannot locate its gate.
fn stops(f: &mut Form, near: bool) {
    for x in [-0.79, 0.79] {
        let h = if near { 0.114 } else { 0.12 };
        f.tapered(
            MATTE,
            0x303034,
            [x, h / 2., -1.64],
            [0.58, h, 0.19],
            [0.54, 0.085],
            if near { 0.013 } else { 0. },
        );
        if near {
            for u in [x - 0.17, x + 0.17] {
                f.turned(METAL, 0x515151, [u, 0., -1.64], &[(0.019, 0.112), (0.016, 0.12)], 6);
            }
        }
    }
}

const ORANGE: u32 = 0xd67536;
const RUBBER: u32 = 0x34373b;
const SILVER: u32 = 0x9fa3a5;

fn barrier(f: &mut Form, near: bool) {
    let x = 1.59;
    let edge = if near { 0.016 } else { 0. };
    f.block(MATTE, RUBBER, [x, 0.035, 0.], [0.42, 0.07, 0.45], edge);
    f.block(METAL, SILVER, [x, 0.516, -0.035], [0.366, 0.90, 0.353], edge);
    f.block(GLOSSY, ORANGE, [x, 1.04, -0.035], [0.39, 0.22, 0.378], edge);
    f.block(GLOSSY, 0xe8e9e4, [-0.116, 1.016, 0.18], [3.348, 0.102, 0.065], 0.);
    f.block(MATTE, RUBBER, [-1.778, 1.016, 0.18], [0.044, 0.108, 0.072], 0.);
    for i in -2..=2 {
        let center = f64::from(i) * 0.65 - 0.13;
        for sign in [-1., 1.] {
            let z = 0.18 + sign * 0.035;
            let (l, r) = (center - sign * 0.164, center + sign * 0.164);
            f.quad(GLOSSY, 0xbb3832, [[l, 0.995, z], [r, 0.995, z], [r, 1.037, z], [l, 1.037, z]]);
        }
    }
    let sides = if near { 14 } else { 6 };
    f.rod(GLOSSY, ORANGE, [x, 1.016, 0.12], [x, 1.016, 0.218], 0.113, sides);
    if near {
        f.rod(METAL, SILVER, [x, 1.016, 0.218], [x, 1.016, 0.225], 0.036, 12);
        f.block(MATTE, 0x5a5d60, [x, 0.485, -0.214], [0.298, 0.744, 0.012], 0.);
        f.block(METAL, 0xb3b4b4, [x, 0.485, -0.221], [0.282, 0.73, 0.006], 0.);
        for s in [-1., 1.] {
            f.block(METAL, 0x686b6d, [x + s * 0.127, 0.51, -0.22], [0.012, 0.06, 0.01], 0.);
        }
    }
}

// Orange housing with a grey service cover, recessed slot and a round
// hood above it. Functions of the individual front apertures are uncertain.
fn terminal(f: &mut Form, near: bool) {
    let n = if near { 12 } else { 6 };
    let edge = if near { 0.055 } else { 0. };
    f.turned(GLOSSY, ORANGE, [0., 0., 0.], &[(0.166, 0.), (0.166, 0.046), (0.101, 0.117)], n);
    f.rod(METAL, SILVER, [0., 0.103, 0.], [0., 0.486, 0.], 0.079, n);
    f.block(GLOSSY, ORANGE, [0., 0.712, 0.], [0.48, 0.55, 0.38], edge);
    f.block(MATTE, RUBBER, [0., 0.702, 0.19], [0.289, 0.125, 0.034], 0.);
    f.block(METAL, SILVER, [0., 1.02, 0.], [0.192, 0.075, 0.20], 0.);
    f.rod(GLOSSY, ORANGE, [0., 1.186, -0.215], [0., 1.186, 0.17], 0.134, n);
    f.rod(MATTE, RUBBER, [0., 1.186, 0.17], [0., 1.186, 0.19], 0.105, n);
    if near {
        f.block(METAL, SILVER, [0., 0.712, -0.192], [0.394, 0.50, 0.042], 0.018);
        f.block(MATTE, 0x595d60, [0.146, 0.75, -0.211], [0.022, 0.07, 0.008], 0.);
        f.block(METAL, 0xc1c4c3, [0., 0.694, 0.21], [0.237, 0.018, 0.01], 0.);
        f.block(GLOSSY, 0x45555e, [0., 0.862, 0.193], [0.153, 0.062, 0.014], 0.);
        f.rod(METAL, SILVER, [0., 1.186, 0.19], [0., 1.186, 0.194], 0.064, n);
        f.rod(GLOSSY, 0x26313a, [0., 1.186, 0.194], [0., 1.186, 0.202], 0.054, n);
    }
}

// Hold a wheel between the two loops, slightly ahead of the 40 mm sill.
// The tyre touches the ground at z=-0.53. The sill ends at -0.695.
// Under a roof, shorten the stand and its pitch together so its foot
// misses the back posts. The cycles themselves keep their proper scale.
const RAIL_Z: f64 = -0.765;
const NARROW: f64 = 0.92;
// The outboard handlebar of an uncovered row must fit its 1.80 m half-width.
const OPEN: f64 = 0.98;

pub(super) fn bicycles(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Mobility, rise: [f64; 2]) -> Vector3 {
    if kind == Kickboard {
        // Chuncheon 1 (#24141). Both scooters stand parallel to the glass.
        // The shared scooter exposes only its flat placement. Fetch its local
        // instances once here, keeping their Arc geometry and linear colours.
        use crate::scene::props::forecourt_cycles::kickboard;
        if rise == [0., 0.] {
            return kickboard(b, p, yaw, seed, lod);
        }
        let local = Batch::new(&b.course, &b.kit, "parked scooter");
        let extent = kickboard(&local, v3(0., 0., 0.), 0., seed, lod);
        let pose = ground_pose(p, yaw, rise);
        for draw in local.finish().draws {
            let crate::model::Shape::Standard(shape) = draw.shape else {
                unreachable!("static scooter")
            };
            for item in draw.instances {
                let [r, g, blue] = item.color.map(f64::from);
                let mut world = pose;
                world.multiply(item.matrix());
                b.add(&shape, draw.material, &world, crate::geom::rgb(r, g, blue));
            }
        }
        return extent;
    }
    debug_assert!(matches!(kind, BikeRack | BikeRoof | BikeEmpty | BikeHood | BikeArch));
    let base = ground_pose(p, yaw, rise);
    let covered = kind != BikeRack;
    if covered {
        let roof = if kind == BikeHood { Stand::Hood } else { Stand::Roof };
        // Seonbu 3/4/5 (#27270, #42737, #27271), Dalmi (#34278),
        // Munsan (#31397). Only tint the brown steel and smoky panels.
        let tint = if matches!(kind, BikeRoof | BikeEmpty) { 0xffd7b5 } else { 0xffffff };
        square_kr::mesh(roof, lod).stained(b, &base, tint);
        if kind == BikeArch {
            mesh_of("shallow cycle cap", lod, cycle_cap).set(b, &base);
        }
    }
    let scale = if covered { NARROW } else { OPEN };
    let rack = street_kr::mesh(Street::CycleRack, lod);
    let mut pose = base;
    pose.multiply(*Matrix4::new().make_translation(0., 0., RAIL_Z))
        .scale(v3(scale, 1., 1.));
    if covered {
        rack.sheltered_at(b, &pose, 0xffffff);
    } else {
        rack.set(b, &pose);
    }
    if kind == BikeEmpty {
        return size(kind);
    }

    // One fully detailed cycle per near bay. The two others share the
    // street row meshes. Keep the same occupied places across levels.
    let tints = [0x70757e, 0xb2c4ce, 0xf2ece6, 0x737f94, 0xbc8279, 0x555559];
    let slots = [-2 + (seed & 1) as i32, 0, 1 + ((seed >> 1) & 1) as i32];
    for (i, slot) in slots.into_iter().enumerate() {
        let mut at = base;
        // Turn the basket towards the loops, without turning the grade.
        at.multiply(*Matrix4::new().make_translation(slot as f64 * 0.75 * scale, 0., 0.))
            .multiply(*Matrix4::new().make_rotation_y(js::PI));
        let tint = tints[(seed as usize % tints.len() + i) % tints.len()];
        let cycle = if slot != 0 && lod == Lod::Near {
            street_kr::in_a_row(Street::Cycle)
        } else {
            street_kr::mesh(Street::Cycle, lod)
        };
        if covered {
            cycle.sheltered_at(b, &at, tint);
        } else {
            cycle.stained(b, &at, tint);
        }
    }
    size(kind)
}

// The cap lies on the frame of an existing shelter. Use the same sections
// for the skin and its ribs, even in the less detailed distance band.
fn cap(f: &mut Form, near: bool, half: f64, section: impl Fn(f64) -> (f64, f64, f64), colour: u32) {
    let steps = if near { 12 } else { 6 };
    let rings = |x: f64, w: f64, rib: bool| {
        (0..=steps)
            .map(|i| {
                let u = 2. * f64::from(i) / f64::from(steps) - 1.;
                let (z, bottom, top) = section(u);
                let z = if rib { z + 0.002 * u } else { z };
                let (a, b) = if rib { (top - 0.004, top + 0.026) } else { (bottom, top) };
                vec![[x - w, a, z], [x + w, a, z], [x + w, b, z], [x - w, b, z]]
            })
            .collect::<Vec<_>>()
    };
    f.loft(GLOSSY, colour, &rings(0., half, false), [true; 2]);
    for i in -2..=2 {
        if near || i == 0 || i == -2 || i == 2 {
            let x = f64::from(i) * (half - 0.025) * 0.5;
            f.loft(MATTE, 0x383d41, &rings(x, 0.022, true), [true; 2]);
        }
    }
}

// Sincheon 1/3 (#34283, #27288), Siheung City Hall 2 (#34281) and
// Siheung Daeya (#34285). A shallow grey curve, black ribs, rear board.
fn cycle_cap(f: &mut Form, near: bool) {
    cap(
        f,
        near,
        1.84,
        |u| {
            let z = 0.96 * u;
            (z, 2.156 + 0.09 * z, 2.414 - 0.19 * (z - 0.20).powi(2))
        },
        0x7d898e,
    );
    f.block(MATTE, 0x393d41, [0., 1.2, -0.894], [3.34, 0.262, 0.02], 0.);
    if near {
        for x in [-1.52, -0.76, 0., 0.76, 1.52] {
            f.block(METAL, 0x707880, [x, 1.2, -0.878], [0.012, 0.23, 0.012], 0.);
        }
    }
}

// Munsan (#19021). A dark curved end above the shelter and bright
// rounded front supports; keep the existing generic taxi panel.
fn taxi_cap(f: &mut Form, near: bool) {
    cap(f, near, 1.80, |u| (1.02 * u, 2.675, 3.054 - 0.34 * u * u), 0x464a4c);
    for s in [-1., 1.] {
        let x = 1.67 * s;
        let path = [
            [x, -square_kr::FOOT, 0.89],
            [x, 2.29, 0.89],
            [x, 2.40, 0.89],
            [x, 2.48, 0.86],
            [x, 2.54, 0.79],
            [x, 2.58, 0.66],
        ];
        f.tube(METAL, 0xa5acae, &path, [0.048; 2], if near { 10 } else { 5 });
        if near {
            f.turned(
                METAL,
                0x727a7e,
                [x, 0., 0.89],
                &[(0.09, -0.08), (0.09, 0.033), (0.058, 0.052), (0.058, 0.145)],
                10,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn mobility_fits_its_footprint_on_both_grades() {
        let fixture = batch();
        let pool = crate::scene::street_finish::road_light_material(&fixture.kit);
        let p = v3(-4.7, 1.18, 8.2);
        for (lod, yaw, seed) in [(Lod::Near, 0.86, 17), (Lod::Mid, -0.86, 42)] {
            for kind in [
                BikeRack,
                BikeRoof,
                BikeEmpty,
                BikeHood,
                BikeArch,
                Kickboard,
                BusStop,
                TaxiStand,
                TaxiArch,
                TaxiPost,
                ParkingBay,
                ParkingStop,
                Barrier,
                PayStation,
            ] {
                let b = Batch::new(&fixture.course, &fixture.kit, "entrance fixtures");
                let rise = if lod == Lod::Near { [0.06, -0.04] } else { [-0.06, 0.04] };
                let (extent, [rx, rz]) = match kind {
                    ParkingBay | ParkingStop => (parking(&b, p, yaw, seed, lod, kind, rise), rise),
                    BikeRack | BikeRoof | BikeEmpty | BikeHood | BikeArch | Kickboard => {
                        (bicycles(&b, p, yaw, seed, lod, kind, rise), rise)
                    }
                    _ => (model(&b, p, yaw, seed, lod, kind), [0., 0.]),
                };
                assert_eq!(extent, size(kind));
                let inv = *Matrix4::new().make_rotation_y(-yaw);
                let mut low = f64::INFINITY;
                let mut high = f64::NEG_INFINITY;
                let mut tris = 0;
                for draw in &b.finish().draws {
                    // Ground illumination is wider than the physical stop.
                    if draw.material == pool {
                        continue;
                    }
                    let Shape::Standard(g) = &draw.shape else {
                        panic!("unexpected entrance geometry")
                    };
                    let copies = draw.instances.len().max(1);
                    tris += g.triangles() * copies;
                    for i in 0..copies {
                        let world = draw.instances.get(i).map_or_else(Matrix4::new, |instance| instance.matrix());
                        for v in &g.vertices {
                            let q = *v.p().apply_matrix4(world).sub(p).apply_matrix4(inv);
                            let y = q.y - rx * q.x - rz * q.z;
                            assert!(
                                q.x.abs() <= extent.x * 0.5 + 0.00002 && q.z.abs() <= extent.z * 0.5 + 0.00002,
                                "{kind:?} {q:?}"
                            );
                            assert!(y.is_finite() && y <= extent.y + 0.00002, "{kind:?} {y}");
                            low = low.min(y);
                            high = high.max(y);
                        }
                    }
                }
                let bottom = match kind {
                    BikeRoof | BikeEmpty | BikeHood | BikeArch | TaxiStand | TaxiArch | BusStop => -square_kr::FOOT,
                    ParkingBay => 0.011,
                    _ => 0.,
                };
                assert!(
                    (low - bottom).abs() < 0.00002 && high >= extent.y - 0.025,
                    "{kind:?} {lod:?} {low}..{high}"
                );
                let limits = match kind {
                    BikeRack | BikeRoof | BikeHood | BikeArch => [9500, 3300],
                    ParkingBay => [6, 6],
                    ParkingStop => [210, 30],
                    _ => [2600, 750],
                };
                assert!(
                    (1..=limits[usize::from(lod == Lod::Mid)]).contains(&tris),
                    "{kind:?} {lod:?} {tris}"
                );
            }
        }
    }

    #[test]
    fn both_chuncheon_scooters_share_the_wheels_and_stand_on_the_grade() {
        let rise = [-0.03789158392960384, -0.025286818301905302];
        let yaw = std::f64::consts::FRAC_PI_2;
        let inv = *Matrix4::new().make_rotation_y(-yaw);
        let points = [v3(-13.6, 1.18, -1.4), v3(-15., 1.18 - 1.4 * rise[1], -1.4)];
        for (lod, groups) in [(Lod::Near, 5), (Lod::Mid, 3)] {
            let b = batch();
            for (p, seed) in points.into_iter().zip([17, 42]) {
                assert_eq!(bicycles(&b, p, yaw, seed, lod, Kickboard, rise), size(Kickboard));
            }
            let m = b.finish();
            assert_eq!(m.draws.len(), groups);
            assert_ne!(m.draws[0].instances[0].color, m.draws[0].instances[1].color);
            for (i, p) in points.into_iter().enumerate() {
                let mut contacts = [false; 3];
                for d in &m.draws {
                    assert_eq!(d.instances.len(), 2);
                    let Shape::Standard(g) = &d.shape else {
                        panic!("unexpected scooter geometry")
                    };
                    let matrix = d.instances[i].matrix();
                    for v in &g.vertices {
                        let a = v.p();
                        let q = *v.p().apply_matrix4(matrix).sub(p).apply_matrix4(inv);
                        let h = q.y - q.x * rise[0] - q.z * rise[1];
                        let eps = 0.00001;
                        assert!((q.x - a.x).abs() < eps && (q.z - a.z).abs() < eps && (h - a.y).abs() < eps);
                        assert!(h >= -eps);
                        if h.abs() < eps {
                            contacts[0] |= (q.z + 0.448).abs() < eps;
                            contacts[1] |= (q.z - 0.4555).abs() < eps;
                            contacts[2] |= (q.x + 0.156).abs() <= 0.017 + eps && (q.z + 0.002).abs() <= 0.021 + eps;
                        }
                    }
                }
                assert_eq!(contacts, [true; 3]);
            }
        }
    }

    #[test]
    fn wheel_holders_clear_the_tyres_and_stanchions() {
        let wheel = street_kr::mesh(Street::Cycle, Lod::Near).bounds();
        let sill = street_kr::mesh(Street::CycleRack, Lod::Near).bounds();
        let width = wheel[1][0] - wheel[0][0];
        assert!(width + 0.04 < 0.75 * NARROW);
        assert!(1.5 * OPEN + wheel[1][0].max(-wheel[0][0]) < size(BikeRack).x / 2.);
        assert!(sill[1][0] * NARROW + 0.05 < 1.708);
        // Minimum radius of the tyre from the nearest top corner of the rail.
        let offset = -0.53 - (RAIL_Z + 0.07);
        assert!(offset.hypot(0.305 - 0.04) > 0.305 + 0.006);
        assert!((0.040 - 0.011) * NARROW > 0.021 + 0.005);
    }
}
