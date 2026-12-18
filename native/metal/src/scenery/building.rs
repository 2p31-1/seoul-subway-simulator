//! Generic buildings and their clearance from the railway.
use super::*;

// Map yaw is measured from +X towards +Z, not a rotation about +Y.
pub(super) fn building_axes(yaw: f32) -> (Vec3, Vec3) {
    let (sin, cos) = (yaw * 0.001).sin_cos();
    (Vec3::new(cos, 0., sin), Vec3::new(-sin, 0., cos))
}

/// Lowest terrain under a rotated footprint. city_terrain is planar between
/// 32 m grid vertices of Land::ground, so its minimum over the box lies on
/// the outline (sampled every 8 m) or at a grid vertex inside it. A block
/// set from its centre alone floats over a cutting or hillside: at
/// (11265, 5588) beside the 잠실나루 descent the ground spans 10–28 m.
pub(super) fn footprint_floor(
    land: &Land,
    base: Vec3,
    right: Vec3,
    fwd: Vec3,
    w: f32,
    l: f32,
) -> f32 {
    let (hw, hl) = (w * 0.5, l * 0.5);
    let mut floor = base.y;
    let mut probe = |p: Vec3| floor = floor.min(land.ground(p.x, p.z));
    let corner = |u: f32, v: f32| base + right * (hw * u) + fwd * (hl * v);
    for (a, b) in [
        (corner(-1., -1.), corner(1., -1.)),
        (corner(1., -1.), corner(1., 1.)),
        (corner(1., 1.), corner(-1., 1.)),
        (corner(-1., 1.), corner(-1., -1.)),
    ] {
        let n = (a.distance(b) / 8.).ceil().max(1.) as i32;
        for k in 0..n {
            probe(a.lerp(b, k as f32 / n as f32));
        }
    }
    let r = hw.hypot(hl);
    for i in ((base.x - r) / 32.).ceil() as i32..=((base.x + r) / 32.).floor() as i32 {
        for j in ((base.z - r) / 32.).ceil() as i32..=((base.z + r) / 32.).floor() as i32 {
            let p = Vec3::new(i as f32 * 32., base.y, j as f32 * 32.);
            let d = p - base;
            if d.dot(right).abs() <= hw && d.dot(fwd).abs() <= hl {
                probe(p);
            }
        }
    }
    floor
}

// Tenant blades reach 1.53 m from the wall (bracket 1.04 + half case 0.49);
// the generic canopy reaches 0.64 m. Apply the larger reach on every face.
pub(super) const FASCIA_REACH: f32 = 1.6;

/// Second test for a block whose circumscribed circle reaches the track
/// envelope. It keeps width(f) and the full 3 m margin. The rotated
/// footprint plus fascia reach is measured against the ±12 m tangent span
/// of every nearby sample, as in Land::nearest, junction roads included.
/// Each span also gets the sagitta of the sharpest local bend and 1 m more
/// beside a raised deck. Any real encroachment still culls the block.
pub(super) fn footprint_clear(land: &Land, row: &[f32; 8]) -> bool {
    let [x, z, w, l, yaw, ..] = *row;
    let (right, fwd) = building_axes(yaw);
    let half = glam::Vec2::new(w * 0.5 + FASCIA_REACH, l * 0.5 + FASCIA_REACH);
    let local = |p: Vec3| {
        let (dx, dz) = (p.x - x, p.z - z);
        glam::Vec2::new(dx * right.x + dz * right.z, dx * fwd.x + dz * fwd.z)
    };
    let heading = |f: Frame| glam::Vec2::new(f.f.x, f.f.z).normalize_or_zero();
    let reach = half.length() + 12. + 40.;
    for &s in &land.samples {
        let c = axis(s);
        if distance2(c, x, z) > reach * reach {
            continue;
        }
        // Curvature from any sample 1–30 m away; a reversed junction
        // road is parallel, not a bend.
        let mut bend = 0_f32;
        for &t in &land.samples {
            let d = distance2(axis(t), c.x, c.z).sqrt();
            if d > 1. && d < 30. {
                let turn = heading(s).dot(heading(t)).abs().min(1.).acos();
                bend = bend.max(turn / d);
            }
        }
        let need = width(s) + 3. + bend * 72. + if land.raised(s) { 1. } else { 0. };
        let a = local(c - s.f * 12.);
        let b = local(c + s.f * 12.);
        if segment_box(a, b, half) < need {
            return false;
        }
    }
    true
}

/// Distance from segment ab to the box |p| <= h; zero if they meet.
fn segment_box(a: glam::Vec2, b: glam::Vec2, h: glam::Vec2) -> f32 {
    let d = b - a;
    let (mut lo, mut hi, mut inside) = (0_f32, 1_f32, true);
    for (p, q) in [
        (-d.x, a.x + h.x),
        (d.x, h.x - a.x),
        (-d.y, a.y + h.y),
        (d.y, h.y - a.y),
    ] {
        if p == 0. {
            inside &= q >= 0.;
        } else if p < 0. {
            lo = lo.max(q / p);
        } else {
            hi = hi.min(q / p);
        }
    }
    if inside && lo <= hi {
        return 0.;
    }
    let to_box = |p: glam::Vec2| (p.abs() - h).max(glam::Vec2::ZERO).length();
    let to_segment = |p: glam::Vec2| {
        let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0., 1.);
        p.distance(a + d * t)
    };
    [
        h,
        -h,
        glam::Vec2::new(h.x, -h.y),
        glam::Vec2::new(-h.x, h.y),
    ]
    .into_iter()
    .map(to_segment)
    .chain([to_box(a), to_box(b)])
    .fold(f32::INFINITY, f32::min)
}

#[cfg(test)]
pub(super) fn building(m: &mut Mesh, land: &Land, row: &[f32; 8]) {
    building_with_clearance(m, land, row, None, City::default());
}

pub(super) fn building_with_clearance(
    m: &mut Mesh,
    land: &Land,
    row: &[f32; 8],
    west: Option<&seongsu_blocks::Clearance>,
    city: City,
) {
    if yeoju::hall(m, land, row) {
        return;
    }
    let [x, z, w, l, yaw, h, kind, floors] = *row;
    let (f, rail, d) = city.distances(land, x, z);
    if f.tunnel && rail < 40. {
        return;
    }
    if d > 1210. || w < 2. || l < 2. || w.max(l) > 210. {
        return;
    }
    if west.is_none() && rail < width(f) + w.hypot(l) * 0.5 + 3. && !footprint_clear(land, row) {
        return;
    }
    let seed = hash(x as i32, z as i32);
    let h = if west.is_some() {
        seongsu_blocks::height(row)
    } else if h > 0. {
        h
    } else if floors > 0. {
        floors * 3.1
    } else {
        5. + (seed % 6) as f32 * 2.7
    };
    if !distant_city::detailed(d, h) || land.water(x, z) {
        return;
    }
    let ground = land.ground(x, z);
    if west.is_none()
        && let Some(along) = yard_track::shed_axis(land, row)
    {
        yard_track::draw_shed(m, row, ground, along);
        return;
    }
    if let Some(west) = west {
        if !west.clear(land.atlas, row, ground) {
            return;
        }
        let ring = seongsu_blocks::fit(land.atlas, row);
        seongsu_blocks::draw(m, row, &ring, ground, h);
        return;
    }
    let (right, fwd) = building_axes(yaw);
    let up = Vec3::Y;
    let base = Vec3::new(x, ground, z);
    if seobinggo::apartments(m, row, base, right, fwd) {
        return;
    }
    let near = d < 100.;
    let style = facades::Style::new(kind, w, l, h);
    let glass = style == facades::Style::Office;
    let tone = if glass {
        0x708692
    } else if style == facades::Style::Apartment {
        [0xe2dfd6, 0xd6d6d0, 0xe7e6df][seed as usize % 3]
    } else {
        [0xc3b9ac, 0xc2c1bb, 0xd5d0c3, 0xa69a8d, 0x9b7564, 0xd6d1c4][seed as usize % 6]
    };
    // Extend foundations into the lowered street at the edge of the
    // Konkuk grade transition. Keep roofs and facade origins unchanged.
    // Also reach the lowest terrain under the footprint, with 0.5 m buried,
    // so a block on a slope or a cutting edge stands on its ground.
    let depth = land
        .konkuk
        .map_or(2., |site| {
            k2_konkuk::foundation(site, base, w.hypot(l) * 0.5)
        })
        .max(ground - footprint_floor(land, base, right, fwd, w, l) + 0.5);
    // Mapped complexes (apartment_sites) with a surveyed design replace the
    // generic shell. apartment_design rejects non-residential blocks itself.
    let observer = city.eye.unwrap_or_else(|| axis(f));
    if let Some(hit) = apartment_sites::lookup(x, z)
        && apartment_design::draw(m, hit, row, base, [right, fwd], h, depth, d, observer)
    {
        if d > 305. {
            midrise_windows::draw(m, row, base, [right, fwd], h, d, observer);
        }
        return;
    }
    m.cuboid(
        base + up * ((h - depth) * 0.5),
        right,
        up,
        fwd,
        Vec3::new(w, h + depth, l),
        if near && !glass { tone | GRAIN } else { tone },
    );
    if d > 305. {
        midrise_windows::draw(m, row, base, [right, fwd], h, d, observer);
        return;
    }
    if d < 210. || h > 38. {
        rooftops::draw(m, base + up * h, [right, fwd], [w, l], seed, glass, near);
    }
    let facade = facades::Facade::new(style, h, floors, tone, seed);
    let mut retail =
        kind != 1. && kind != 3. && h > 5. && h <= 26. && w * l >= 115. && facade.pitch >= 2.4;
    for (outward, depth, span) in [(right, w, l), (-right, w, l), (fwd, l, w), (-fwd, l, w)] {
        let facing = outward.dot(observer - base);
        // A wall seen end-on at the nearest sample is visible on approach
        // and departure. Give these oblique faces the cheaper ribbon mesh.
        if facing < -0.45 * d {
            continue;
        }
        let centre = base + outward * (depth * 0.5);
        // A 66 mm mullion projects to roughly half a pixel at 100 m
        // head-on. Scale that range by cos(view angle) = facing / d.
        let detailed = near && facing > 0.12 * d && facing * 100. > d * d;
        facade.wall(m, centre, outward, span, detailed);
        if retail && d < 150. && span > 8. && facing > 0.12 * d {
            retail = false;
            let side = up.cross(outward);
            let u = side * (span * 0.47);
            let p = centre + up * (facade.pitch - 0.92) + outward * 0.28;
            let c = [0x186140, 0x294677, 0x98312a, 0x553f2e][seed as usize % 4];
            m.quad(p - u, p + u, p + u + up * 0.92, p - u + up * 0.92, c);
            if near {
                m.cuboid(
                    p + outward * 0.04,
                    side,
                    up,
                    outward,
                    Vec3::new(span * 0.96, 0.14, 0.72),
                    shade(c, 0.74),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footprint_test_admits_only_blocks_clear_of_every_span() {
        use glam::Vec2;
        // Box/segment distance, including a crossing and an end-on approach.
        let h = Vec2::new(2., 1.);
        assert_eq!(segment_box(Vec2::new(-5., 0.), Vec2::new(5., 0.), h), 0.);
        assert!((segment_box(Vec2::new(5., -9.), Vec2::new(5., 9.), h) - 3.).abs() < 1e-5);
        assert!(
            (segment_box(Vec2::new(5., 4.), Vec2::new(9., 4.), h) - 3f32.hypot(3.)).abs() < 1e-5
        );

        let atlas = Atlas::default();
        let rail = |x: f32, z: f32, f: Vec3| Frame {
            p: Vec3::new(x, 3., z),
            f,
            r: Vec3::new(f.z, 0., -f.x),
            up: Vec3::Y,
            tunnel: false,
            gap: 4.,
            side: 1.,
            wire: 0.,
            limit: 0.,
            grade: 0.,
        };
        let straight = |extra: Vec<Frame>| Land {
            atlas: &atlas,
            samples: (-6..=6)
                .map(|i| rail(0., i as f32 * 20., Vec3::Z))
                .chain(extra)
                .collect(),
            campus: None,
            konkuk: None,
        };
        let land = straight(Vec::new());
        let x = axis(land.samples[0]).x + 23.3;
        // The Guui case: 31 x 11 m, 23.3 m off the axis, 0.7 m inside the circle.
        // Its 11 m side faces the line: 23.3 - 7.1 leaves 16.2 m against 7.65 m.
        let end_on = [x, 0., 11., 31., 0., 9., 0., 3.];
        let (f, d) = land.nearest(end_on[0], end_on[1]);
        assert!(d < width(f) + 31f32.hypot(11.) * 0.5 + 3.);
        assert!(footprint_clear(&land, &end_on));
        // Broadside, the 31 m wall plus fascia would sit 6.2 m from the axis.
        assert!(!footprint_clear(&land, &[x, 0., 31., 11., 0., 9., 0., 3.]));
        // A junction road beside the far wall still vetoes the same block.
        let junction = straight(vec![rail(x + 8., 0., Vec3::Z)]);
        assert!(!footprint_clear(&junction, &end_on));
        // A sharp bend nearby adds its sagitta to the margin.
        let turn = Vec3::new(0.6, 0., 0.8);
        let bent = straight(vec![rail(axis(land.samples[0]).x + 3., 6., turn)]);
        let tight = [axis(land.samples[0]).x + 15.3, 0., 11., 31., 0., 9., 0., 3.];
        assert!(footprint_clear(&land, &tight));
        assert!(!footprint_clear(&bent, &tight));
    }

    #[test]
    #[ignore = "loads the public Seoul atlas"]
    fn guui_block_is_drawn_and_nothing_admitted_reaches_the_envelope() {
        let atlas = Atlas::load();
        let route = Route::catalog()
            .into_iter()
            .find(|r| r.code == "K2" && r.dir == 1)
            .unwrap();
        let stop = route.stops.iter().find(|s| s.code == "213").unwrap();
        let land = Land {
            atlas: &atlas,
            samples: (-20..=20)
                .map(|i| route.sample(stop.d + i as f32 * 20.))
                .collect(),
            campus: None,
            konkuk: None,
        };
        let mut admitted = 0;
        for rows in atlas.buildings.values() {
            for row in rows {
                let r = row.0;
                let (f, d) = land.nearest(r[0], r[1]);
                if d > 120. || d >= width(f) + r[2].hypot(r[3]) * 0.5 + 3. {
                    continue;
                }
                if footprint_clear(&land, &r) {
                    admitted += 1;
                    let (right, fwd) = building_axes(r[4]);
                    for s in &land.samples {
                        let c = axis(*s);
                        let local = |p: Vec3| {
                            glam::Vec2::new(
                                (p.x - r[0]) * right.x + (p.z - r[1]) * right.z,
                                (p.x - r[0]) * fwd.x + (p.z - r[1]) * fwd.z,
                            )
                        };
                        let half = glam::Vec2::new(r[2] * 0.5, r[3] * 0.5);
                        let gap = segment_box(local(c - s.f * 12.), local(c + s.f * 12.), half);
                        assert!(gap >= width(*s) + 3. + FASCIA_REACH, "{r:?} {gap}");
                    }
                }
            }
        }
        let row = [9374., 3280., 31., 11., -266., 9., 0., 3.];
        assert!(footprint_clear(&land, &row));
        let mut mesh = Mesh::default();
        building_with_clearance(&mut mesh, &land, &row, None, City::default());
        assert!(!mesh.indices.is_empty());
        println!("admitted by the footprint test near 213: {admitted}");
    }

    #[test]
    fn detached_lod_moves_without_moving_rail_clearance() {
        let atlas = Atlas::default();
        let rail = Frame {
            p: Vec3::new(-10000., 3., -10000.),
            f: Vec3::Z,
            r: Vec3::X,
            up: Vec3::Y,
            tunnel: false,
            gap: 4.,
            side: 1.,
            wire: 0.,
            limit: 0.,
            grade: 0.,
        };
        let land = Land {
            atlas: &atlas,
            samples: vec![rail],
            campus: None,
            konkuk: None,
        };
        let eye = rail.p + Vec3::X * 1800.;
        let city = City {
            eye: Some(eye),
            buried: false,
        };
        let building_at = |x, city| {
            let mut mesh = Mesh::default();
            building_with_clearance(
                &mut mesh,
                &land,
                &[x, eye.z, 10., 8., 0., 12., 0., 4.],
                None,
                city,
            );
            mesh.indices.len()
        };
        assert_eq!(building_at(eye.x, City::default()), 0);
        assert!(building_at(eye.x + 24., city) > building_at(eye.x + 350., city));
        assert!(building_at(eye.x + 490., city) > 0);
        assert_eq!(building_at(eye.x + 491., city), 0);
        let beside = City {
            eye: Some(rail.p + Vec3::X * 80.),
            buried: false,
        };
        assert_eq!(building_at(rail.p.x, beside), 0);
        let mut mesh = Mesh::default();
        let mut street = [0.; 16];
        street[..5].copy_from_slice(&[eye.x, eye.z, eye.x, eye.z + 10., 5.]);
        city_road(&mut mesh, &land, &street, City::default());
        assert!(mesh.indices.is_empty());
        city_road(&mut mesh, &land, &street, city);
        assert!(!mesh.indices.is_empty());
        let mut ground = Mesh::default();
        city_terrain(&mut ground, &land, eye, eye + Vec3::splat(32.), city);
        assert!(!ground.indices.is_empty());
    }

    #[test]
    fn building_corner_matches_web_outline() {
        // A 20 x 10 m footprint at atan2(3, 4), rounded to milliradians.
        let (right, fwd) = building_axes(644.);
        let corner = right * 10. + fwd * 5.;
        assert!(corner.distance(Vec3::new(5., 0., 10.)) < 0.01);
    }
}
