//! Surface yard tracks from seoul-yards.bin (scripts/seoul/yards.py: OSM
//! railway=rail, light_rail and subway, without bridges or tunnels, cut into
//! sections of at most 18 m).
//!
//! The rows carry no way identity, so two cases are recovered from geometry:
//!
//! * Turnouts and scissors crossovers. Two branches leave a shared node at
//!   a shallow angle (north of Seokgye, OSM 망우선 772651752 with yard
//!   425383751, siding 1382987338 with yard 425374189). Each drawn on its own
//!   puts two interleaved sets of sleepers in one bed. Real switches sit on
//!   long timbers under both routes, so one branch carries timbers that
//!   reach the other and the second branch omits its own until they part.
//! * Covered tracks. Between Seokgye and Sinimun the yard roads 1023099439
//!   and 1005092805-1005092808 are `covered=yes` and run through
//!   building=transportation footprints (425322322, 1005092800) that carry
//!   no height or storeys. A generic block there is a solid office with the
//!   track running through its ground floor. Draw a shed open at both ends.
use super::{
    Land, Mesh, Route, building_axes, guro_depot, guro_junction, k4_changdong, offset, tile, width,
};
use glam::{Vec2, Vec3};
use std::{collections::HashMap, sync::OnceLock};

// Sleeper half length (2.3 m timber) and turnout match angle (about 25°).
pub(super) const TIE_HALF: f32 = 1.15;
const PARALLEL: f32 = 0.9;

/// Rail-top level at both ends, or `None` when `sidetrack` skips the row.
pub(super) fn ends(land: &Land, row: &[f32; 4]) -> Option<(Vec3, Vec3)> {
    if guro_depot::replaces_yard(row) {
        return None;
    }
    let [x, z, u, v] = *row;
    let (f, dist) = land.nearest((x + u) * 0.5, (z + v) * 0.5);
    let len = (x - u).hypot(z - v);
    if f.tunnel || dist < width(f) + 1.1 || dist > 120. || len < 1. || land.water(x, z) {
        return None;
    }
    if k4_changdong::replaces_yard(f, (x + u) * 0.5, (z + v) * 0.5)
        || [(x, z), ((x + u) * 0.5, (z + v) * 0.5), (u, v)]
            .iter()
            .any(|&(x, z)| guro_junction::replaces_yard(x, z))
    {
        return None;
    }
    let y = |x: f32, z: f32| land.ground(x, z) + 1.24;
    let a = Vec3::new(x, y(x, z), z);
    let b = Vec3::new(u, y(u, v), v);
    if (a.y - b.y).abs() > len * 0.12 {
        return None;
    }
    if [a, b].iter().any(|p| {
        let (r, d) = land.nearest(p.x, p.z);
        d < width(r) + 1.1
    }) {
        return None;
    }
    Some((a, b))
}

fn rows_near<'a>(land: &'a Land, x: f32, z: f32, reach: f32) -> impl Iterator<Item = &'a [f32; 4]> {
    let (i0, j0) = tile(x - reach, z - reach);
    let (i1, j1) = tile(x + reach, z + reach);
    (i0..=i1)
        .flat_map(move |i| (j0..=j1).map(move |j| (i, j)))
        .filter_map(|k| land.atlas.yards.get(&k))
        .flatten()
        .map(|row| &row.0)
}

/// Drawn yard rows that run alongside `own` within sleeper reach. The lower
/// row (by coordinates) owns the timbers: the rule does not depend on which
/// tile loads first and holds for each pair of branches.
pub(super) struct Turnout {
    others: Vec<([f32; 4], bool)>,
}

impl Turnout {
    pub(super) fn new(land: &Land, own: &[f32; 4]) -> Self {
        let [x, z, u, v] = *own;
        let a = Vec2::new(x, z);
        let b = Vec2::new(u, v);
        let dir = (b - a).normalize_or_zero();
        let mut others = Vec::new();
        for row in rows_near(land, (x + u) * 0.5, (z + v) * 0.5, 30.) {
            if row == own {
                continue;
            }
            let (p, q) = (Vec2::new(row[0], row[1]), Vec2::new(row[2], row[3]));
            if (q - p).normalize_or_zero().dot(dir).abs() < PARALLEL
                || segment_gap(a, b, p, q) >= 2. * TIE_HALF
                || ends(land, row).is_none()
            {
                continue;
            }
            others.push((*row, owns(own, row)));
        }
        Self { others }
    }

    /// Sleeper span at `p` as (reach to the left of travel, reach to the
    /// right), or `None` when the neighbouring branch's timber covers it.
    pub(super) fn tie(&self, p: Vec2, dir: Vec2) -> Option<(f32, f32)> {
        let (mut left, mut right) = (TIE_HALF, TIE_HALF);
        for (row, mine) in &self.others {
            let (a, b) = (Vec2::new(row[0], row[1]), Vec2::new(row[2], row[3]));
            let d = b - a;
            let t = (p - a).dot(d) / d.length_squared().max(0.001);
            // A continuation beyond a shared end is not alongside.
            if t <= 0. || t >= 1. {
                continue;
            }
            // x is east and z south, so a negative cross product lies to
            // the left of travel (`-r` in `sidetrack`).
            let side = dir.perp_dot((a + d * t) - p);
            if side.abs() >= 2. * TIE_HALF {
                continue;
            }
            if !mine {
                return None;
            }
            if side < 0. {
                left = left.max(TIE_HALF - side);
            } else {
                right = right.max(TIE_HALF + side);
            }
        }
        Some((left, right))
    }
}

fn owns(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a.iter()
        .zip(b)
        .find(|(x, y)| x != y)
        .is_none_or(|(x, y)| x < y)
}

fn segment_gap(a: Vec2, b: Vec2, p: Vec2, q: Vec2) -> f32 {
    let to = |x: Vec2, s: Vec2, e: Vec2| {
        let d = e - s;
        let t = ((x - s).dot(d) / d.length_squared().max(0.001)).clamp(0., 1.);
        (s + d * t).distance(x)
    };
    to(a, p, q)
        .min(to(b, p, q))
        .min(to(p, a, b))
        .min(to(q, a, b))
}

// Both surface running tracks of every service, on a 50 m grid. Station
// concourses and malls (OSM building=train_station or yes, layer 1-3) span
// passenger lines; depot sheds do not.
fn running_lines() -> &'static HashMap<(i32, i32), Vec<Vec2>> {
    static LINES: OnceLock<HashMap<(i32, i32), Vec<Vec2>>> = OnceLock::new();
    LINES.get_or_init(|| {
        let mut grid: HashMap<(i32, i32), Vec<Vec2>> = HashMap::new();
        for route in Route::catalog() {
            for f in route.frames().filter(|f| !f.tunnel) {
                for p in [f.p, f.at(offset(f), 0., 0.)] {
                    let key = ((p.x / 50.).floor() as i32, (p.z / 50.).floor() as i32);
                    grid.entry(key).or_default().push(Vec2::new(p.x, p.z));
                }
            }
        }
        grid
    })
}

/// A footprint with no surveyed height that a drawn yard road runs through
/// along one of its axes, clear of every passenger line. Returns the axis
/// the track follows. OSM marks such roads `covered=yes` (Seokgye 1023099439
/// and 1005092805-8; Seoul 405672565 and 1040705016-7), but yards.py does
/// not keep the tag.
pub(super) fn shed_axis(land: &Land, row: &[f32; 8]) -> Option<Vec3> {
    let [_, _, w, l, _, h, kind, floors] = *row;
    if h > 0. || floors > 0. || !(kind == 0. || kind == 3.) || w.max(l) > 160. {
        return None;
    }
    if spans_running_line(row) {
        return None;
    }
    yard_axis(land, row)
}

fn local_frame(row: &[f32; 8]) -> (Vec3, Vec3, impl Fn(f32, f32) -> Vec2) {
    let [x, z, _, _, yaw, ..] = *row;
    let (right, fwd) = building_axes(yaw);
    let local = move |px: f32, pz: f32| {
        let (dx, dz) = (px - x, pz - z);
        Vec2::new(dx * right.x + dz * right.z, dx * fwd.x + dz * fwd.z)
    };
    (right, fwd, local)
}

// Station concourses and station malls (OSM building=train_station or yes,
// layer 1-3) stand over a surface passenger line.
fn spans_running_line(row: &[f32; 8]) -> bool {
    let [x, z, w, l, ..] = *row;
    let (_, _, local) = local_frame(row);
    // 4 m margin: samples are 4 m apart and the footprint is at least 6 m.
    let reach = w.hypot(l) * 0.5 + 4.;
    let cell = |v: f32| (v / 50.).floor() as i32;
    let lines = running_lines();
    (cell(x - reach)..=cell(x + reach)).any(|i| {
        (cell(z - reach)..=cell(z + reach)).any(|j| {
            lines.get(&(i, j)).into_iter().flatten().any(|p| {
                let q = local(p.x, p.y);
                q.x.abs() < w * 0.5 + 4. && q.y.abs() < l * 0.5 + 4.
            })
        })
    })
}

// The axis of the first drawn yard section with its midpoint inside.
fn yard_axis(land: &Land, row: &[f32; 8]) -> Option<Vec3> {
    let [x, z, w, l, ..] = *row;
    let (right, fwd, local) = local_frame(row);
    let half = Vec2::new(w * 0.5 - 0.5, l * 0.5 - 0.5);
    for track in rows_near(land, x, z, w.max(l) * 0.5 + 10.) {
        let mid = local((track[0] + track[2]) * 0.5, (track[1] + track[3]) * 0.5);
        if mid.x.abs() >= half.x || mid.y.abs() >= half.y {
            continue;
        }
        let d = (local(track[2], track[3]) - local(track[0], track[1])).normalize_or_zero();
        let axis = if d.x.abs() > PARALLEL {
            right
        } else if d.y.abs() > PARALLEL {
            fwd
        } else {
            continue;
        };
        if ends(land, track).is_some() {
            return Some(axis);
        }
    }
    None
}

// Open-ended steel shed. The portal clears the yard headspan (7.52 m
// above ground at the upper beam). Side walls run along the track.
const PORTAL: f32 = 7.9;
const EAVE: f32 = 9.1;
const RIDGE: f32 = 1.5;
const CLADDING: u32 = 0xb4b8b2;
const FRAME: u32 = 0x7d8582;
const ROOF: u32 = 0x66717a;

pub(super) fn draw_shed(m: &mut Mesh, row: &[f32; 8], ground: f32, along: Vec3) {
    let [x, z, w, l, yaw, ..] = *row;
    let (right, _) = building_axes(yaw);
    let (length, span) = if along == right { (w, l) } else { (l, w) };
    let across = Vec3::Y.cross(along).normalize();
    let base = Vec3::new(x, ground, z);
    let up = Vec3::Y;
    let half = span * 0.5;
    for s in [-1., 1.] {
        // Side wall with a plinth, buried below sloping ground.
        m.cuboid(
            base + across * (s * (half - 0.15)) + up * ((EAVE - 1.) * 0.5),
            across,
            up,
            along,
            Vec3::new(0.3, EAVE + 1., length),
            CLADDING,
        );
        m.cuboid(
            base + across * (s * (half - 0.1)) + up * 0.2,
            across,
            up,
            along,
            Vec3::new(0.42, 2.4, length + 0.02),
            0x9a978e,
        );
        // Portal posts and lintel at each open end.
        let end = base + along * (s * (length * 0.5 - 0.2));
        for k in [-1., 1.] {
            m.cuboid(
                end + across * (k * (half - 0.25)) + up * (EAVE * 0.5),
                across,
                up,
                along,
                Vec3::new(0.5, EAVE, 0.5),
                FRAME,
            );
        }
        m.cuboid(
            end + up * ((PORTAL + EAVE) * 0.5),
            across,
            up,
            along,
            Vec3::new(span, EAVE - PORTAL, 0.4),
            CLADDING,
        );
        let gable = end + up * EAVE;
        let face = if s > 0. { 1. } else { -1. };
        let (p, q) = (gable - across * half, gable + across * half);
        let top = gable + up * RIDGE;
        // Wind both gable triangles outward.
        if face > 0. {
            m.quad(p, q, top, top, CLADDING);
        } else {
            m.quad(q, p, top, top, CLADDING);
        }
        // Roof plane on this side, overhanging the walls and ends.
        let eave = base + up * EAVE + across * (s * (half + 0.4));
        let ridge = base + up * (EAVE + RIDGE);
        let run = along * (length * 0.5 + 0.3);
        let (a, b, c, d) = (eave - run, eave + run, ridge + run, ridge - run);
        if s > 0. {
            m.quad(a, b, c, d, ROOF);
        } else {
            m.quad(b, a, d, c, ROOF);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Atlas, City, MAP, Route, building_with_clearance, sidetrack};
    use super::*;

    // Every K1 service that runs Gwangun-dae - Seokgye - Sinimun, both ways.
    fn corridors() -> Vec<(String, i32, Land<'static>)> {
        between("119", "121")
    }

    fn between(from: &str, to: &str) -> Vec<(String, i32, Land<'static>)> {
        Route::catalog()
            .into_iter()
            .filter(|r| matches!(r.code.as_str(), "K1" | "K1S" | "K1D"))
            .filter_map(|route| {
                let at = |c: &str| route.stops.iter().find(|s| s.code == c).map(|s| s.d);
                let (a, b) = (at(from)?, at(to)?);
                let (a, b) = (a.min(b), a.max(b));
                let samples = (0..=((b - a) / 10.) as i32)
                    .map(|i| route.sample(a + i as f32 * 10.))
                    .collect();
                let land = Land {
                    atlas: MAP.get_or_init(Atlas::load),
                    samples,
                    campus: None,
                    konkuk: None,
                };
                Some((route.code.clone(), route.dir, land))
            })
            .collect()
    }

    fn rows(land: &Land, x: f32, z: f32, reach: f32) -> Vec<[f32; 4]> {
        rows_near(land, x, z, reach).copied().collect()
    }

    // Sleeper centres actually emitted for `row`: centre, direction and
    // reach to the left and right of travel.
    fn ties(land: &Land, row: &[f32; 4]) -> Vec<(Vec2, Vec2, f32, f32)> {
        let Some((a, b)) = ends(land, row) else {
            return Vec::new();
        };
        let turnout = Turnout::new(land, row);
        let len = (a.x - b.x).hypot(a.z - b.z);
        let dir = Vec2::new(b.x - a.x, b.z - a.z) / len;
        let n = (len / 0.71).ceil() as i32;
        (0..n)
            .filter_map(|i| {
                let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
                let p = Vec2::new(p.x, p.z);
                turnout.tie(p, dir).map(|(l, r)| (p, dir, l, r))
            })
            .collect()
    }

    // Lateral extent of a timber, right of travel positive.
    fn span(t: &(Vec2, Vec2, f32, f32), along: Vec2, origin: Vec2) -> (f32, f32) {
        let (p, dir, l, r) = *t;
        // glam's perp() of a southbound road points west: right of travel.
        let ends = [p - dir.perp() * l, p + dir.perp() * r];
        let lat = |q: Vec2| along.perp_dot(q - origin);
        let (u, v) = (lat(ends[0]), lat(ends[1]));
        (u.min(v), u.max(v))
    }

    #[test]
    fn north_of_seokgye_turnouts_lay_one_set_of_timbers() {
        let found = corridors();
        assert!(found.len() >= 4, "{}", found.len());
        let mut checked = 0;
        for (code, dir, land) in &found {
            // OSM 1382987338 / 425374189 and 772651752 / 425383751.
            for node in [Vec2::new(7594.3, -5933.7), Vec2::new(7588.0, -5924.2)] {
                let branches: Vec<_> = rows(land, node.x, node.y, 20.)
                    .into_iter()
                    .filter(|r| {
                        let (p, q) = (Vec2::new(r[0], r[1]), Vec2::new(r[2], r[3]));
                        (p.distance(node) < 0.05 || q.distance(node) < 0.05)
                            && ends(land, r).is_some()
                    })
                    .collect();
                // Reverse services measure the near-line filter from the
                // other running road and may keep a single branch.
                if branches.len() < 2 {
                    continue;
                }
                checked += 1;
                // Timbers may belong to the next section of the owning road.
                let all: Vec<_> = rows(land, node.x, node.y, 40.)
                    .iter()
                    .flat_map(|r| ties(land, r).into_iter().map(move |t| (*r, t)))
                    .collect();
                // No timber of one road passes through a timber of another:
                // the old renderer laid two interleaved sets here.
                for (i, (ra, ta)) in all.iter().enumerate() {
                    for (rb, tb) in &all[i + 1..] {
                        if ra == rb || (tb.0 - ta.0).dot(ta.1).abs() > 0.235 {
                            continue;
                        }
                        let (a0, a1) = span(ta, ta.1, ta.0);
                        let (b0, b1) = span(tb, ta.1, ta.0);
                        assert!(
                            a1 <= b0 + 0.05 || b1 <= a0 + 0.05,
                            "{code} {dir} {node} {} {}",
                            ta.0,
                            tb.0
                        );
                    }
                }
                // Every drawn rail pair is still supported within a pitch.
                for r in &branches {
                    let (a, b) = ends(land, r).unwrap();
                    let along = Vec2::new(b.x - a.x, b.z - a.z).normalize();
                    for k in 1..10 {
                        let p = a.lerp(b, k as f32 / 10.);
                        let p = Vec2::new(p.x, p.z);
                        assert!(
                            all.iter().any(|(_, t)| {
                                let (lo, hi) = span(t, along, p);
                                (t.0 - p).dot(along).abs() < 0.75 && lo < -0.8 && hi > 0.8
                            }),
                            "{code} {dir} bare {p}"
                        );
                    }
                }
            }
        }
        assert!(checked >= 4, "{checked}");
    }

    #[test]
    fn covered_seokgye_roads_run_through_open_sheds() {
        // OSM 425322322 and 1005092800, building=transportation over the
        // covered yard roads 1023099439 and 1005092805-1005092808.
        let sheds = [
            [7958., -4650., 30., 12., 1535., 0., 0., 0.],
            [7988., -4561., 33., 21., -27., 0., 0., 0.],
        ];
        for (code, dir, land) in &corridors() {
            for row in &sheds {
                let atlas_row = land
                    .atlas
                    .buildings
                    .values()
                    .flatten()
                    .any(|b| b.0[..6] == row[..6]);
                assert!(atlas_row, "{row:?}");
                let along = shed_axis(land, row).unwrap_or_else(|| panic!("{code} {dir} {row:?}"));
                // The track runs out through both open ends, not a wall.
                let (right, fwd) = building_axes(row[4]);
                assert!(along == right || along == fwd);
                let mut shed = Mesh::default();
                building_with_clearance(&mut shed, land, row, None, City::default());
                assert!(!shed.vertices.is_empty(), "{code} {dir}");
                let mut track = Mesh::default();
                for r in rows(land, row[0], row[1], 30.) {
                    sidetrack(&mut track, land, &r);
                }
                assert!(!track.vertices.is_empty());
                let ground = land.ground(row[0], row[1]);
                let across = Vec3::Y.cross(along).normalize();
                let span = if along == right { row[3] } else { row[2] };
                // Below the lintel nothing of the shed lies between the
                // side walls, so the yard road and its headspan are clear.
                for v in &shed.vertices {
                    let p = Vec3::from_array(v.position);
                    let off = p - Vec3::new(row[0], ground, row[1]);
                    if off.y > 0.3 && off.y < PORTAL - 0.01 {
                        assert!(off.dot(across).abs() > span * 0.5 - 0.6, "{code} {dir} {p}");
                    }
                }
            }
        }
    }

    #[test]
    fn surveyed_or_unrailed_footprints_keep_their_block() {
        for (_, _, land) in corridors().iter().take(1) {
            // Same footprint with surveyed storeys, and one far from rails.
            assert!(shed_axis(land, &[7958., -4650., 30., 12., 1535., 0., 0., 4.]).is_none());
            assert!(shed_axis(land, &[7958., -4650., 30., 12., 1535., 0., 2., 0.]).is_none());
            assert!(shed_axis(land, &[7882., -5504., 30., 12., 0., 0., 0., 0.]).is_none());
        }
    }

    #[test]
    fn covered_roads_at_seoul_become_a_shed_but_concourses_stay() {
        // OSM 405672564 (building=yes, layer=1) over the covered yard roads
        // 405672565, 1040705016 and 1040705017 west of the Gyeongbu line.
        let seoul = [-691., 1809., 108., 17., -1721., 0., 0., 0.];
        let found = between("133", "134");
        assert!(!found.is_empty());
        for (code, dir, land) in &found {
            assert!(
                land.atlas
                    .buildings
                    .values()
                    .flatten()
                    .any(|b| b.0[..6] == seoul[..6])
            );
            assert!(shed_axis(land, &seoul).is_some(), "{code} {dir}");
        }
        // A station concourse with yard sections under it: 외대앞역
        // (building=train_station, layer 2).
        for (stops, row) in [(
            ("121", "123"),
            [7518., -3256., 45., 45., -2988., 0., 0., 0.],
        )] {
            let found = between(stops.0, stops.1);
            assert!(!found.is_empty());
            let mut railed = false;
            for (code, dir, land) in &found {
                assert!(
                    land.atlas
                        .buildings
                        .values()
                        .flatten()
                        .any(|b| b.0[..6] == row[..6])
                );
                // The geometric match alone would have made it a shed.
                railed |= yard_axis(land, &row).is_some();
                assert!(spans_running_line(&row), "{code} {dir} {row:?}");
                assert!(shed_axis(land, &row).is_none(), "{code} {dir} {row:?}");
            }
            assert!(railed, "{row:?}");
        }
    }

    #[test]
    fn timber_ownership_is_antisymmetric() {
        let a = [1., 2., 3., 4.];
        let b = [1., 2., 3., 5.];
        assert!(owns(&a, &b) && !owns(&b, &a));
        let t = Turnout {
            others: vec![([0., 0., 0., 18.], true)],
        };
        // Sibling 1 m to the east of a southbound road: left of travel.
        let (l, r) = t.tie(Vec2::new(-1., 9.), Vec2::new(0., 1.)).unwrap();
        assert!(
            (l - TIE_HALF - 1.).abs() < 1e-4 && (r - TIE_HALF).abs() < 1e-4,
            "{l} {r}"
        );
        let t = Turnout {
            others: vec![([0., 0., 0., 18.], false)],
        };
        assert!(t.tie(Vec2::new(-1., 9.), Vec2::new(0., 1.)).is_none());
        // A continuation past the shared node is ignored.
        assert!(t.tie(Vec2::new(0., -0.4), Vec2::new(0., 1.)).is_some());
    }
}
