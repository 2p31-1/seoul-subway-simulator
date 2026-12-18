//! Streets and the tiles of city beside the line.
use super::*;

/// Both carriageways of Wangsimni-ro over Jungnangcheon (OSM bridge=yes,
/// 17 m each), 15–35 m west of the line 2 girder deck. Unlike Cheongdam,
/// Dongho, Dongjak or Jamsil, it is a separate bridge, not a shared deck.
fn seongdong_bridge(x: f32, z: f32) -> bool {
    (5795.0..5852.).contains(&x) && (1345.0..1600.).contains(&z)
}

#[cfg(test)]
pub(super) fn road(m: &mut Mesh, land: &Land, row: &[f32; 16]) {
    city_road(m, land, row, City::default());
}

pub(super) fn city_road(m: &mut Mesh, land: &Land, row: &[f32; 16], city: City) {
    let mut row = *row;
    let boulevard = land.campus.is_some()
        && (5700.0..5850.).contains(&row[0])
        && (940.0..1400.).contains(&row[1])
        && matches!(row[9] as i32, 242 | 3601);
    if boulevard {
        hanyang::road(&mut row);
    }
    if land.konkuk.is_some() {
        k2_konkuk::achasan(&mut row);
    }
    let local = row[5] == 0.
        && row[8] == 0.
        && k2_seongsu_streets::paved((row[0] + row[2]) * 0.5, (row[1] + row[3]) * 0.5)
        && land.seongsu();
    if local {
        k2_seongsu_streets::survey(&mut row);
    }
    let [
        x,
        z,
        u,
        v,
        w,
        bridge,
        _,
        _,
        freeway,
        _,
        _,
        _,
        _,
        _,
        lift_a,
        lift_b,
    ] = row;
    let (cx, cz) = ((x + u) * 0.5, (z + v) * 0.5);
    let (rail, clearance, dist) = city.distances(land, cx, cz);
    let len = (x - u).hypot(z - v);
    if dist > 405. || w < 2. || len < 1. || dist > 210. && w < 8. {
        return;
    }
    if land.atlas.river.wet(cx, cz) {
        // The integrated road/rail bridge has its own upper deck. The
        // separate Wangsimni-ro bridge beside line 2 is not part of it.
        if bridge == 0. || clearance < 48. && !seongdong_bridge(cx, cz) {
            return;
        }
    } else if bridge == 0. && land.water(cx, cz) {
        return;
    }
    let gap = width(rail) + w * 0.5;
    // The midpoint test uses the full segment envelope, including its
    // half length. Portal approaches must not inherit a hidden road deck.
    if !boulevard && rail.tunnel && clearance < gap + len * 0.5 + 5. {
        return;
    }
    let along = (rail.f.x * (u - x) + rail.f.z * (v - z)).abs() / len;
    if clearance < gap + 4. && along > 0.78 && !land.raised(rail) {
        return;
    }
    // Wangsimni-ro runs beside the girder deck and never crosses the line,
    // so its spans must not be lifted over the track.
    let separate = seongdong_bridge(cx, cz);
    let edge = |x: f32, z: f32, lift: f32| {
        let g = land.ground(x, z);
        let mut y = g + 0.19;
        if bridge != 0. {
            y += lift.max(35.) * 0.1
        }
        let (track, d) = land.nearest(x, z);
        if !city.buried && d < gap + 30. {
            if land.raised(track) && g < track.p.y - 6. {
                y = y.min(track.p.y - 6.5);
            } else if bridge != 0. && !separate {
                let k = ((gap + 30. - d) / 30.).clamp(0., 1.);
                y = y.max(g + (track.p.y + 8.25 - g) * k);
            }
        }
        Vec3::new(x, y, z)
    };
    let (a, b) = if local {
        let level = |x, z| Vec3::new(x, land.ground(x, z) + if w < 6. { 0.16 } else { 0.29 }, z);
        (level(x, z), level(u, v))
    } else {
        (edge(x, z, lift_a), edge(u, v, lift_b))
    };
    let mid = (a + b) * 0.5;
    if !boulevard && clearance < gap + len * 0.5 && mid.y < rail.p.y + 7.5 && mid.y > rail.p.y - 5.5
    {
        return;
    }
    let right = (b - a).cross(Vec3::Y).normalize();
    let f = (b - a).normalize();
    let edge = right * w * 0.5;
    let ext = f * if local {
        k2_seongsu_streets::overlap(&row, len)
    } else {
        0.26
    };
    if boulevard {
        hanyang::sidewalk(m, a, b, right, w);
    }
    m.quad(
        a - edge - ext,
        b - edge + ext,
        b + edge + ext,
        a + edge - ext,
        ASPHALT | 0x555658,
    );
    if bridge != 0. {
        m.beam(a - Vec3::Y * 0.43, b - Vec3::Y * 0.43, w, 0.82, 0x989b95);
    }
    if dist > 220. {
        return;
    }
    street_trees::plant(m, land, &row, a, b, right, dist);
    if dist <= street_walkers::RADIUS {
        street_walkers::paths(m, land, &row, a, b, local, boulevard, dist);
    }
    if local {
        land.atlas.seongsu.finish(m, &row, a, b);
    } else {
        street_finish::draw(m, land.atlas, &row, a, b, dist, boulevard);
    }
    // Moving cars replace the former parked-on-the-carriageway bodies.
    // Keep the old rail clearance; skip steep ramps and buried decks, as
    // the web lane filter does (seoul-roads.ts).
    if clearance > gap + 3.
        && w >= 6.
        && (a.y - b.y).abs() < len * 0.19
        && land.ground(mid.x, mid.z) < mid.y + 0.12
    {
        road_traffic::lanes(m, &row, a, b);
    }
    street_furniture::place(m, land, &row, a, b, dist, gap, freeway != 0.);
}

pub(super) fn landscape(m: &mut Mesh, land: &Land, route: &Route, city: City) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for f in &land.samples {
        lo = lo.min(f.p);
        hi = hi.max(f.p);
    }
    if let Some(eye) = city.eye {
        lo = eye;
        hi = eye;
    }
    horizon(m, land.atlas, lo, hi);
    distant_city::build(m, land, lo, hi, city);
    yeouido::skyline(m, land, lo, hi);
    yeouido_park::build(m, land, lo, hi);
    city_terrain(
        m,
        land,
        lo - Vec3::splat(1460.),
        hi + Vec3::splat(1460.),
        city,
    );
    guro_depot::build(m, land, city);
    if let Some(hill) = &land.campus {
        hill.landscape(m);
    }
    if lo.x < 26000. && hi.x > -26000. && lo.z < 11300. && hi.z > -11700. {
        for i in ((lo.x - 930.) / 96.).floor() as i32..=((hi.x + 930.) / 96.).ceil() as i32 {
            for j in ((lo.z - 930.) / 96.).floor() as i32..=((hi.z + 930.) / 96.).ceil() as i32 {
                riverbank(m, land, (i, j));
            }
        }
    }
    let (x0, z0) = tile(lo.x, lo.z);
    let (x1, z1) = tile(hi.x, hi.z);
    let west = seongsu_blocks::Clearance::new(route, lo, hi);
    if let Some(west) = &west {
        for row in &seongsu_blocks::WORKSHOPS {
            building_with_clearance(m, land, row, Some(west), city);
        }
    }
    for i in x0 - 5..=x1 + 5 {
        for j in z0 - 5..=z1 + 5 {
            let key = (i, j);
            if let Some(blocks) = land.atlas.buildings.get(&key) {
                for row in blocks {
                    if let Some(west) = &west
                        && seongsu_blocks::contains(row.0[0], row.0[1])
                    {
                        building_with_clearance(m, land, &row.0, Some(west), city);
                        continue;
                    }
                    if yeouido::replaces(&row.0)
                        || land.campus.is_some() && hanyang::patch(row.0[0], row.0[1])
                    {
                        continue;
                    }
                    // Rail and detached views share tenant fascias; the
                    // block resolves LOD and lettering from `city`.
                    shopfronts::draw_block(m, land, &row.0, city);
                }
            }
            if let Some(roads) = land.atlas.roads.get(&key) {
                for row in roads {
                    if !oksu_exterior::replaces(route, land, &row.0) {
                        city_road(m, land, &row.0, city);
                    }
                }
            }
            if let Some(yards) = land.atlas.yards.get(&key) {
                for row in yards {
                    sidetrack(m, land, &row.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod road_deck_tests {
    //! Feed OSM road rows through `city_road` with a real K2 rail corridor.
    use super::*;

    fn corridor(route: &Route, from: &str, to: &str) -> Land<'static> {
        let at = |code: &str| route.stops.iter().find(|s| s.code == code).unwrap().d;
        let (a, b) = (at(from).min(at(to)), at(from).max(at(to)));
        let samples = (0..=((b - a) / 20.) as i32)
            .map(|i| route.sample(a + i as f32 * 20.))
            .collect();
        let mut land = Land {
            atlas: MAP.get_or_init(Atlas::load),
            samples,
            campus: None,
            konkuk: None,
        };
        land.campus = Some(hanyang::Hill::new(|x, z| land.coarse_ground(x, z)));
        land
    }

    /// Wet bridge rows near the corridor: (shared deck, mesh indices).
    fn wet_decks(land: &Land) -> Vec<(bool, usize, f32, f32)> {
        let mut out = Vec::new();
        for rows in land.atlas.roads.values() {
            for row in rows {
                let r = row.0;
                let (x, z) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
                if r[5] == 0. || !land.atlas.river.wet(x, z) {
                    continue;
                }
                let (_, clearance, _) = City::default().distances(land, x, z);
                if clearance > 120. {
                    continue;
                }
                let mut m = Mesh::default();
                city_road(&mut m, land, &r, City::default());
                let shared = clearance < 48. && !seongdong_bridge(x, z);
                out.push((shared, m.indices.len(), x, z));
            }
        }
        out
    }

    #[test]
    fn wangsimni_ro_decks_reach_the_mesh_beside_the_jungnang_girder() {
        for route in Route::catalog().iter().filter(|r| r.code == "K2") {
            let land = corridor(route, "209", "210");
            let decks = wet_decks(&land);
            let seongdong: Vec<_> = decks
                .iter()
                .filter(|(_, _, x, z)| seongdong_bridge(*x, *z))
                .collect();
            assert_eq!(seongdong.len(), 4, "{}", route.dir);
            for (shared, indices, x, z) in seongdong {
                assert!(!shared && *indices > 0, "{} {x} {z}", route.dir);
            }
        }
    }

    #[test]
    fn shared_road_rail_decks_stay_with_their_bridge() {
        // Jamsil railway bridge and Cheongdam: roads within 48 m share the
        // structure, so no separate city road deck may be emitted.
        let mut checked = 0;
        for (code, from, to) in [("K2", "214", "215"), ("K7", "728", "729")] {
            for route in Route::catalog().iter().filter(|r| r.code == code) {
                let land = corridor(route, from, to);
                for (shared, indices, x, z) in wet_decks(&land) {
                    if shared {
                        assert_eq!(indices, 0, "{code} {} {x} {z}", route.dir);
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wangsimni_ro_bridge_is_kept_beside_the_jungnang_girder() {
        // Rows from seoul-streets.bin (OSM). The 48 m shared-deck rule used
        // to drop exactly the wet spans, leaving both carriageways cut off
        // at the shoreline beside the line 2 bridge.
        let atlas = Atlas::load();
        let mut wet = 0;
        for rows in atlas.roads.values() {
            for row in rows {
                let r = row.0;
                let (x, z) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
                if !seongdong_bridge(x, z) {
                    continue;
                }
                if r[5] != 0. {
                    assert_eq!(r[4], 17., "{x} {z}");
                    wet += atlas.river.wet(x, z) as i32;
                }
            }
        }
        assert_eq!(wet, 4);
    }
}
