//! Attach details to surveyed parts of existing streets and the vending
//! banks at Dangsan. The street and station own the footprint of each site.
use super::street::{Litter, Paving, litter, paving};
use super::{Batch, Frame, Lod, Matrix4, add_detail, v3};

use crate::model::Model;
use crate::scene::road_network::Road;
use crate::scene::street_finish::LampSite;

mod crosswalk;
mod market;
mod roadside;
mod vending;
pub(crate) use crosswalk::{at_crossing, at_signal};
pub(crate) use roadside::{at_grate, at_tree};
pub(crate) use vending::at_vending;

/// Whether `at_grate` and `at_crossing` dress this side of the street.
pub(super) fn has_grate(road: &Road, sign: f64) -> bool {
    sign > 0. && road.width == 17. && !road.bridge && !road.freeway && (survey(road.x, road.z).is_some() || roadside::crossing(road).is_some())
}
pub(super) fn has_studs(road: &Road, sign: f64) -> bool {
    sign > 0. && roadside::crossing(road).is_some()
}
/// The plates of a crossing on their own, +X toward the kerb.
pub(super) fn studs(f: &Frame<'_>) {
    crosswalk::tactile(f, 1., Lod::Near);
}

/// Standalone round post with amber bands. The foot rests on the pavement.
pub(crate) fn striped_bollard(b: &Batch, p: super::Vector3, yaw: f64, lod: Lod) -> super::Vector3 {
    market::bollard(&Frame::new(b, p, yaw), lod)
}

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
    let Some((kind, seed, leaves)) = survey(start.x, start.z) else {
        return;
    };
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
        // Kerb centre at edge + 0.075. Follow the 53 mm lip above the paving.
        roadside::kerb(&Frame::new(local, v3(0., 0.053, 0.585), 0.), seed, lod);
        // Only the station side of Gyeongin-ro. Keep both end posts inside
        // the 1.2 m shelter exclusion on either side of the chosen lamp.
        if seed == 23401 && !lamp.at_crossing {
            roadside::railing(&Frame::new(local, v3(0., 0.007, 0.36), 0.), lod);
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
        } else {
            // One post at the eastern row end, not a line across the aisle.
            market::bollard(&Frame::new(local, v3(0.015, 0., 0.29), 0.), lod);
            market::cover(&Frame::new(local, v3(0.64, 0.014, 0.81), 0.23), lod);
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
        for (x, z) in [
            (5793.8, 1162.5),
            (9507.6, -3359.6),
            (9540.4, -3390.4),
            (-7800., 6239.),
            (-7769., 6196.),
        ] {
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
                        by_rails: false,
                        lit_from: f64::NEG_INFINITY,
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

/// Include a plain backing for details that attach to existing objects.
/// Test previews never insert these stand-ins into the street or platform.
#[cfg(test)]
pub(super) fn samples(test: &mut impl FnMut(&str, usize, &dyn Fn(&Batch, super::Vector3, f64, u32, Lod) -> super::Vector3)) {
    for cold in [false, true] {
        test(if cold { "B2-Cold" } else { "B2-Coffee" }, 600, &|b, p, yaw, _, lod| {
            let f = Frame::new(b, p, yaw);
            if cold {
                f.block(0., 0.95, 0., 1.35, 1.92, 0.799, 0x226645);
            } else {
                f.block(0., 0.95, 0., 0.72, 1.90, 0.80, 0x8c7962);
            }
            vending::shell(&f, lod, cold, 0.)
        });
    }
    test("D3-Kerb", 150, &|b, p, yaw, seed, lod| {
        let f = Frame::new(b, p, yaw);
        f.block(0., -0.092, 0., 2.40, 0.184, 0.198, 0xc6c4bd);
        roadside::kerb(&f, seed, lod)
    });
    test("D3-Grate", 150, &|b, p, yaw, seed, lod| {
        let f = Frame::new(b, p, yaw);
        f.floor(0., 0., 0., 0.205, 0.672, 0x303034);
        roadside::grate(&f, seed, lod)
    });
    test("D3-Access", 600, &|b, p, yaw, _, lod| market::cover(&Frame::new(b, p, yaw), lod));
    test("D3-Gutter", 150, &|b, p, yaw, seed, lod| {
        roadside::gutter(&Frame::new(b, p, yaw), seed, lod)
    });
    test("D5-Market", 600, &|b, p, yaw, _, lod| striped_bollard(b, p, yaw, lod));
    test("D5-Post", 150, &|b, p, yaw, _, lod| {
        let f = Frame::new(b, p, yaw);
        f.block(0., 0.3625, 0., 0.147, 0.725, 0.147, 0x393c3d);
        f.block(0., 0.501, 0., 0.16, 0.092, 0.16, 0xeeb839);
        crosswalk::post(&f, lod)
    });
    test("D5-Rail", 600, &|b, p, yaw, _, lod| roadside::railing(&Frame::new(b, p, yaw), lod));
    test("D5-Brace", 600, &|b, p, yaw, seed, lod| {
        roadside::brace(&Frame::new(b, p, yaw), if seed % 2 == 0 { 0.17 } else { 0.11 }, 0., lod)
    });
    test("D6-Tactile", 150, &|b, p, yaw, _, lod| {
        crosswalk::tactile(&Frame::new(b, p, yaw), 1., lod)
    });
    test("D6-Button", 600, &|b, p, yaw, _, lod| {
        let f = Frame::new(b, p, yaw);
        f.block(0., -0.02, -0.106, 0.17, 0.33, 0.16, 0xe4bc38);
        f.block(0., 0., -0.016, 0.111, 0.108, 0.032, 0x202527);
        crosswalk::button(&f, lod)
    });
}

#[cfg(test)]
mod attachments {
    use super::*;
    use crate::geom::Quaternion;
    use crate::material::mat;
    use crate::model::Shape;
    use crate::scene::road_network::Road;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn warning_tiles_follow_the_existing_crossing_only() {
        let mut road = Road {
            x: -7863.,
            z: 6253.,
            u: -7891.,
            v: 6270.,
            width: 17.,
            crossing: 2.,
            ..Road::default()
        };
        let p = v3(10., 6.11, 4.);
        let dir = *v3(0., 0.04, 1.).normalize();
        let rot = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_rotation_x(-0.04_f64.atan()));
        let make = |road: &Road, sign| {
            let b = batch();
            at_crossing(&b, road, sign, p, dir, rot);
            b.finish()
        };
        let placed = make(&road, 1.);
        let key = mat("Sindorim warning tile");
        let tiles: Vec<_> = placed.draws.iter().filter(|d| d.material == key).collect();
        assert_eq!(tiles.len(), 1);
        assert_eq!(tiles[0].instances.len(), 24);
        let r = tiles[0].range.unwrap();
        assert_eq!((r.near, r.far), (0., 25.));
        assert!((r.center.x - 10.12).abs() < 1e-8);
        for instance in &tiles[0].instances {
            let t = *v3(0., 0., 0.)
                .apply_matrix4(instance.matrix())
                .apply_matrix4(placed.world(tiles[0].node));
            let expected = 6. + (t.z - 4.) * 0.04 + 0.1725 * 1.00079968;
            assert!((t.y - expected).abs() < 1e-6);
        }
        let station = Road {
            x: -7901.,
            z: 6311.,
            u: -7877.,
            v: 6291.,
            ..road.clone()
        };
        let opposite = make(&station, 1.);
        assert!(opposite.draws.iter().any(|d| d.material == key && d.instances.len() == 24));
        assert!(
            opposite
                .draws
                .iter()
                .all(|d| d.material == key || d.material == super::super::Mat::RIBS)
        );
        assert!(make(&station, -1.).draws.is_empty());
        assert!(make(&road, -1.).draws.is_empty());
        road.u += 1.;
        assert!(make(&road, 1.).draws.is_empty());
        road.u -= 1.;
        road.crossing = 0.;
        assert!(make(&road, 1.).draws.is_empty());
    }

    #[test]
    fn market_post_stays_at_one_row_end_outside_the_aisle() {
        let fixture = batch();
        for west in [true, false] {
            let b = Batch::new(&fixture.course, &fixture.kit, "Cup rice street");
            at_market(&b, Matrix4::new(), west);
            let m = b.finish();
            let mut seen = [false; 2];
            for draw in &m.draws {
                for instance in &draw.instances {
                    let p = *v3(0., 0., 0.).apply_matrix4(instance.matrix()).apply_matrix4(m.world(draw.node));
                    if p.y > 0.6 && (p.x - 0.015).abs() < 0.001 {
                        assert!((p.z - 0.29).abs() < 0.001);
                        seen[usize::from(draw.range.unwrap().near > 0.)] = true;
                    }
                }
            }
            assert_eq!(seen, [!west; 2]);
        }
    }

    #[test]
    fn the_button_meets_the_existing_signal_bezel() {
        use crate::scene::road_features::Control;
        use crate::scene::street_signals::{ARM_OFFSET, SignalSite, curb};
        let road = Road {
            x: -7901.,
            z: 6311.,
            u: -7877.,
            v: 6291.,
            width: 17.,
            crossing: 2.,
            ..Road::default()
        };
        // Empty test site away from entries, with an axis-aligned approach.
        let mut site = SignalSite {
            x: 90000.,
            z: 90000.,
            y: 3.,
            dx: 0.,
            dz: 1.,
            width: 17.,
            second_axis: false.into(),
            forward: 5.,
            back: 0.,
            divided: true,
            grade: -0.025,
            control: Some(Control::Signal),
            turns: 0.,
            posts: [None; 2],
        };
        site.stand(true, &[0.62], |_, _, _| true);
        let b = batch();
        at_signal(&b, &road, &site);
        let m = b.finish();
        let expected = v3(
            site.x - curb(&site, 1.) + 0.241,
            site.y + 1.08 + ARM_OFFSET * site.grade,
            site.z + ARM_OFFSET,
        );
        assert!(!m.draws.is_empty());
        assert!(m.draws.iter().all(|d| d.range.unwrap().center.distance_to(expected) < 1e-6));
        site.control = Some(Control::Uncontrolled);
        let b = batch();
        at_signal(&b, &road, &site);
        assert!(b.finish().draws.is_empty());
    }

    #[test]
    fn only_surveyed_verges_receive_fittings() {
        let fixture = batch();
        let make = |x: f64, sign: f64| {
            let b = Batch::new(&fixture.course, &fixture.kit, "verge");
            let road = Road {
                x,
                z: 6311.,
                u: -7877.,
                v: 6291.,
                width: 17.,
                crossing: 2.,
                ..Road::default()
            };
            let at = |t, q, h| v3(x - q, 4. + h, 6311. + t);
            roadside::tree_stakes(&b, at(5., 9.35, 0.146), 0.15, sign, road.width, 0., &at);
            at_grate(&b, &road, sign, 3.75, &at, Quaternion::default());
            b.finish()
        };
        assert!(make(-7901., -1.).draws.is_empty());
        assert!(make(-7902., 1.).draws.is_empty());
        let m = make(-7901., 1.);
        let repeat = make(-7901., 1.);
        assert_eq!(m.draws.len(), repeat.draws.len());
        for (a, b) in m.draws.iter().zip(&repeat.draws) {
            assert_eq!(a.instances, b.instances);
        }
        for point in [v3(-7910.35, 4.146, 6316.), v3(-7909.332, 4.031, 6314.75)] {
            assert!(m.draws.iter().any(|d| d.range.unwrap().center.distance_to(point) < 1e-6));
        }
    }

    #[test]
    fn vending_banks_leave_the_aisle_and_pair_gap_open() {
        for inner in [true, false] {
            let b = batch();
            let side = if inner { -1. } else { 1. };
            let center = b.coord(105., side * 5., 1.2);
            let facing = *b.coord(105., side * 4., 1.2).sub(center).normalize();
            let along = *b.coord(106.1, side * 5., 1.2).sub(center).normalize();
            at_vending(&b, 105., side * 5., side, 1.2, inner);
            let m = b.finish();
            let mut cold = false;
            let mut cord = false;
            for d in &m.draws {
                let r = d.range.unwrap();
                assert_eq!(r.center, center);
                let Shape::Standard(g) = &d.shape else { unreachable!() };
                for i in &d.instances {
                    for vertex in &g.vertices {
                        let v = *vertex.p().apply_matrix4(i.matrix()).apply_matrix4(m.world(d.node)).sub(center);
                        let depth = v.dot(facing);
                        let u = v.dot(along);
                        assert!((-0.54..=0.405).contains(&depth));
                        assert!((-0.001..=1.915).contains(&v.y));
                        assert!(u >= -0.39 && u <= if inner { 0.39 } else { 1.81 });
                        if !inner {
                            assert!(u <= 0.361 || u >= 0.424);
                        }
                        cold |= u > 1.1;
                        cord |= depth < -0.49 && v.y < 0.13;
                    }
                }
            }
            assert_eq!(cold, !inner);
            assert!(cord);
        }
    }
}
