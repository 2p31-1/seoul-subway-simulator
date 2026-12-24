//! Photo-led patches at existing kerb and market anchors. No procedural
//! litter distribution across the rest of the city.
use super::street::{Litter, Paving, litter, paving};
use super::{Batch, Lod, Matrix4, add_detail, v3};
use crate::model::Model;
use crate::scene::street_finish::LampSite;

/// Keep all the small items in the host surface's frame. It can slope in
/// both directions. Only the camera-distance centre is in world space.
fn on_surface(b: &Batch, pose: Matrix4, build: impl Fn(&Batch, Lod)) {
    let center = *v3(0., 0., 0.).apply_matrix4(pose);
    add_detail(b, center, "Street detail", |detail, lod| {
        let local = Batch::new(&b.course, &b.kit, "Pavement patch");
        build(&local, lod);
        let mut model = Model::default();
        let node = model.node(0, pose);
        model.append(node, local.finish());
        detail.append(model);
    });
}

/// Start of the directed OSM carriageway in seoul-streets, rounded to
/// decimetres. Use the lamp chosen by the road builder, which has already
/// excluded bus stops, crossings and the track clearance. Positions of the
/// repairs and loose leaves are estimates, not permanent mapped objects.
fn survey(x: f64, z: f64) -> Option<(Paving, u32, bool)> {
    if !x.is_finite() || !z.is_finite() {
        return None;
    }
    match ((x * 10.).round() as i32, (z * 10.).round() as i32) {
        // Hanyang Univ., Wangsimni-ro by the station wall. Light courses.
        // Commons: Seoul-metro-209-Hanyang-university-station-entrance-1-20180916-095928.jpg
        // and Seoul-metro-209-Hanyang-university-station-entrance-4-20180916-095428.jpg.
        (57938, 11625) => Some((Paving::Interlock, 20904, false)),
        // Manguro by Sangbong exits 1 and 8. Dark band parallel to the kerb.
        // Commons: Seoul-metro-720-Sangbong-station-entrance-1-20181122-160352.jpg
        // and Korail-K120-Sangbong-station-entrance-8-20181122-160418.jpg.
        (95076, -33596) => Some((Paving::Square, 72001, false)),
        (95404, -33904) => Some((Paving::Square, 72008, false)),
        // Gyeongin-ro by Sindorim. Trees along the outer paving, pale and
        // grey units. Walking views 540SyAKXUAQ 234–261 s, UhQiUMq0_yY 504–510 s.
        (-78000, 62390) => Some((Paving::Square, 23401, true)),
        (-77690, 61960) => Some((Paving::Interlock, 23402, true)),
        _ => None,
    }
}

pub(crate) fn at_lamp(b: &Batch, lamp: &LampSite<'_>) {
    if lamp.express || lamp.width != 17. || lamp.edge <= 0. {
        return;
    }
    let start = (lamp.at)(0., 0., 0.);
    let Some((kind, seed, leaves)) = survey(start.x, start.z) else { return };
    // Same rotation and upper face as the SIDEWALK strip in seoul_roads.
    // Lateral interval 0.26..1.06 lies between kerb and tactile strip.
    let origin = (lamp.at)(lamp.t, lamp.edge + 0.66, 0.);
    let mut pose = *Matrix4::new().compose(origin, lamp.rot, v3(1., 1., 1.));
    pose.multiply(*Matrix4::new().make_translation(0., 0.135, 0.));
    pose.multiply(*Matrix4::new().make_rotation_y(std::f64::consts::FRAC_PI_2));
    on_surface(b, pose, |local, lod| {
        for (i, x) in [-0.6, 0.6].into_iter().enumerate() {
            paving(local, v3(x, 0., 0.), 0., seed + 13 * i as u32, lod, kind);
        }
        if leaves && lod == Lod::Near {
            for (i, (x, z, angle)) in [(-0.23, 0.10, 0.4), (0.31, 0.20, -1.1), (0.38, 0.12, 2.4)].into_iter().enumerate() {
                litter(local, v3(x, 0.009, z), angle, seed + i as u32, lod, Litter::Leaf);
            }
        }
    });
}

/// Noryangjin-ro cup rice stalls. Seoul landscape record 2019–20,
/// data.si.re.kr/photo/06L04201Dd30000, 06L04204Dd80000, 06L04208Dd30000.
/// Reuse the shopfront plane, including its fitted grade. Both row ends
/// have mixed paving. The bottle, cardboard and bag are local estimates
/// at the western end only, clear of the line of customers.
pub(crate) fn at_market(b: &Batch, pose: Matrix4, west: bool) {
    on_surface(b, pose, |local, lod| {
        let seed = if west { 174 } else { 178 };
        paving(local, v3(0.52, 0., 0.78), 0., seed, lod, Paving::Market);
        if west {
            litter(local, v3(0., 0., 0.), 0., seed, lod, Litter::Recycling);
            litter(local, v3(0.14, 0.009, 0.575), -0.9, 7, lod, Litter::TrashBag);
            litter(local, v3(-0.17, 0., 0.86), 1.26, seed, lod, Litter::Bottle);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Quaternion;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn sites_stay_local_and_follow_the_sloping_sidewalk() {
        assert!(survey(5793.9, 1162.5).is_none());
        assert!(survey(0., 0.).is_none());
        for (x, z) in [(5793.8, 1162.5), (9507.6, -3359.6), (9540.4, -3390.4), (-7800., 6239.), (-7769., 6196.)] {
            let make = |express| {
                let b = batch();
                let at = |t, q, h| v3(x - q, 12. + t * 0.04 + h, z + t);
                let rot = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_rotation_x(-0.04_f64.atan()));
                at_lamp(
                    &b,
                    &LampSite {
                        at: &at,
                        rot,
                        t: 18.,
                        edge: 8.5,
                        outside: 9.37,
                        width: 17.,
                        yaw: 0.,
                        road_name: "",
                        english: "",
                        at_crossing: false,
                        speed: 0.,
                        express,
                        overhead: None,
                    },
                );
                b.finish()
            };
            assert!(make(true).draws.is_empty());
            let m = make(false);
            let mut bands = [false; 2];
            for draw in &m.draws {
                let r = draw.range.unwrap();
                bands[(r.near == 25.) as usize] = true;
                let base = *v3(0., 0., 0.).apply_matrix4(m.world(draw.node));
                assert!((base.x - (x - 9.16)).abs() < 0.001);
                assert!((base.y - (12. + (base.z - z) * 0.04 + 0.135 * 1.0008)).abs() < 0.0001);
                assert_eq!(r.center, base);
            }
            assert_eq!(bands, [true; 2]);
        }
    }
}
