//! Achasan-ro between Ttukseom and the Konkuk flare. See src/scene/road-survey.ts
//! (MOLIT MOCT_LINK DF_223, https://its.go.kr/nodelink/nodelinkRef), seoul-roads.ts
//! and rail-ground.ts (OSM viaduct 625534094). West approach reference:
//! https://mblogthumb-phinf.pstatic.net/20140111_269/overroad89_1389428741508v1ywI_JPEG/IMG_6826.JPG?type=w800
use super::{Cell, HashMap, Land, Mesh, Row, TILE, Vec3};
use glam::{Vec2, Vec3Swizzles};

#[cfg(test)]
mod tests {
    use super::super::{Atlas, Route, road};
    use super::*;

    fn pos(v: &crate::mesh::Vertex) -> Vec3 {
        Vec3::from_slice(bytemuck::cast_slice(std::slice::from_ref(v)))
    }

    #[test]
    fn west_fork_keeps_both_three_lane_roads_and_supports_every_deck() {
        let atlas = Atlas::load();
        let mut directions = 0;
        for route in Route::catalog()
            .iter()
            .filter(|r| matches!(r.code.as_str(), "K2" | "K2S"))
        {
            let j = route.seongsu.as_ref().unwrap();
            let mut samples = Vec::new();
            j.clearance(&mut samples, 0., route.length);
            let land = Land {
                atlas: &atlas,
                samples,
                campus: None,
                konkuk: None,
            };
            let mut pavement = Vec::new();
            let mut counts = [0; 3];
            for Row(raw) in atlas.roads[&(26, 8)].iter().chain(&atlas.roads[&(26, 9)]) {
                let mut r = *raw;
                survey(&mut r);
                let class = match r[9] {
                    6461. => 0,
                    4552. => 1,
                    _ if r[4] == 5. && (2200. ..2240.).contains(&r[1]) => 2,
                    _ => continue,
                };
                let mut street = Mesh::default();
                road(&mut street, &land, raw);
                assert!(!street.indices.is_empty(), "missing {raw:?}");
                let [a, b, c, d] = std::array::from_fn(|n| pos(&street.vertices[n]));
                let w = a.distance(d);
                assert!((w - if class == 2 { 5. } else { 10.37 }).abs() < 0.002);
                if class != 2 {
                    assert_eq!(r[6], 3.);
                    assert!(street.vertices.len() > 80, "missing sidewalk or divider");
                    pavement.push(((a + d) * 0.5, (b + c) * 0.5, w));
                }
                for v in [a, b, c, d] {
                    let (f, _) = land.nearest(v.x, v.z);
                    assert!(land.raised(f) && f.p.y - v.y >= 9.1);
                    assert!(v.y > land.ground(v.x, v.z) + 0.1);
                }
                counts[class] += 1;
            }
            assert!(counts.iter().all(|&n| n >= 2), "{counts:?}");
            for i in (0..=48).step_by(6) {
                let mut mesh = Mesh::default();
                j.draw(&mut mesh, &land, i);
                let mut feet = 0;
                for v in mesh.vertices.iter().map(pos).filter(|v| v.y < 15.) {
                    feet += 1;
                    assert!(v.y < land.ground(v.x, v.z));
                    for &(a, b, w) in &pavement {
                        let axis = (b - a).xz();
                        let t = ((v - a).xz().dot(axis) / axis.length_squared()).clamp(0., 1.);
                        assert!(
                            (v - a).xz().distance(axis * t) > w * 0.5 + 0.2,
                            "pier {i} at {v:?}"
                        );
                    }
                }
                assert!(feet >= 8, "missing grounded bent {i}");
                for seat in &j.rows[i] {
                    let top = Vec3::from_slice(seat) - Vec3::Y * 1.45;
                    assert!(
                        mesh.vertices.iter().any(|v| {
                            let words: &[u32] = bytemuck::cast_slice(std::slice::from_ref(v));
                            words[6] == 0xada99f
                                && (pos(v).y - top.y).abs() < 0.01
                                && pos(v).distance(top) < 1.4
                        }),
                        "missing bearing {i} at {top:?}"
                    );
                }
            }
            directions += 1;
        }
        assert_eq!(directions, 4);
    }
}

// Cross-track distance from the common street axis, independent of the
// currently streamed track (four tracks split and rejoin at Seongsu).
fn across(x: f32, z: f32) -> f32 {
    (z - 2378. - (x - 6903.) * 0.38).abs() * 0.935
}

pub(super) fn deck(p: Vec3) -> bool {
    (5860. ..=7620.).contains(&p.x) && across(p.x, p.z) < 100.
}

pub(super) fn paved(x: f32, z: f32) -> bool {
    (5870. ..=7610.).contains(&x) && across(x, z) < 118.
}

// Course.surfaceLevel at 210/211/212 from src/seoul/network.ts. Project
// along X on this straight reach. As in SeoulLand, excavate 0.6 m below
// that datum, never raise the DEM. Keep an extra 32 m cell clear for the
// parallel alleys and blend back before the independent Konkuk profile.
pub(super) fn ground(x: f32, z: f32, grade: f32) -> Option<f32> {
    let edge = (5870. - x).max(x - 7610.).max(across(x, z) - 110.);
    if edge >= 64. {
        return None;
    }
    let slope = if x < 6903.4 {
        (12.4 - 9.45) / (6903.4 - 6134.1)
    } else {
        (11.14 - 12.4) / (8062.7 - 6903.4)
    };
    let base = 12.4 + (x - 6903.4) * slope - 0.6;
    let t = edge.max(0.) / 64.;
    Some(grade - (grade - base).max(0.) * (1. - t * t * (3. - 2. * t)))
}

fn shift(points: &[(f32, f32)], x: f32) -> f32 {
    for pair in points.windows(2) {
        let (a, h) = pair[0];
        let (b, k) = pair[1];
        if x <= b {
            return h + (k - h) * (x - a) / (b - a);
        }
    }
    0.
}

// The salts select chains, not OSM way IDs. Correct both endpoints at
// their original X so independent tiles continue to share the same node.
pub(super) fn survey(row: &mut [f32; 16]) {
    let [x, z, u, v, _, bridge, forward, back, freeway, salt, ..] = *row;
    if bridge != 0.
        || back != 0.
        || freeway != 0.
        || forward != 4.
        || z.min(v) < 1970.
        || z.max(v) > 2660.
    {
        return;
    }
    let points: &[(f32, f32)] = match salt {
        6461. if x >= 5870.5 && u <= 7606. && x < u => &[
            (5870.5, 0.),
            (5990., -2.),
            (6200., -1.7),
            (6420., 0.),
            (6790., -0.7),
            (7150., -1.5),
            (7450., -1.2),
            (7606., 0.),
        ],
        4552. if u >= 5870.4 && x <= 7598. && x > u => &[
            (5870.4, 0.),
            (6200., 0.5),
            (6420., 2.1),
            (6790., 1.6),
            (7150., 0.8),
            (7450., 1.1),
            (7598., 0.),
        ],
        _ => return,
    };
    row[1] += shift(points, x);
    row[3] += shift(points, u);
    row[4] = 3. * 3.25 + 0.62;
    row[6] = 3.;
}

pub(super) fn overlap(row: &[f32; 16], length: f32) -> f32 {
    let w = row[4];
    if w < 6. {
        return (length * 0.35).min(0.9);
    }
    let turn = row[12].abs().max(row[13].abs()) * 0.005;
    0.21 + (w * 0.22).min(w * 0.5 * turn.tan().abs())
}

#[derive(Default)]
pub(super) struct Streets {
    // Only keep extra crossing/setback metadata here, not across Seoul.
    trims: HashMap<[u32; 4], [f32; 3]>,
    pavement: Vec<(Vec2, Vec2, f32)>,
}

fn key(row: &[f32; 16]) -> [u32; 4] {
    std::array::from_fn(|i| row[i].to_bits())
}

impl Streets {
    pub(super) fn index(
        &mut self,
        roads: HashMap<Cell, Vec<Row<19>>>,
    ) -> HashMap<Cell, Vec<Row<16>>> {
        roads
            .into_iter()
            .map(|(cell, rows)| {
                let rows = rows
                    .into_iter()
                    .map(|Row(r)| {
                        let raw = std::array::from_fn(|i| r[i]);
                        if r[5] == 0. && paved((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5) {
                            let mut row = raw;
                            survey(&mut row);
                            let a = Vec2::new(row[0], row[1]);
                            let b = Vec2::new(row[2], row[3]);
                            let len = a.distance(b);
                            if len >= 1. {
                                let ext = (b - a) * (overlap(&row, len) / len);
                                self.pavement.push((a - ext, b + ext, row[4] * 0.5));
                            }
                            if r[16..].iter().any(|&v| v > 0.) {
                                let delta = (len - (r[2] - r[0]).hypot(r[3] - r[1])) * 10.;
                                let centre = if r[18] > 0. {
                                    r[18] + delta.round()
                                } else {
                                    0.
                                };
                                self.trims.insert(key(&row), [r[16], r[17], centre]);
                            }
                        }
                        Row(raw)
                    })
                    .collect();
                (cell, rows)
            })
            .collect()
    }

    // rail-ground.ts railPierSite: keep a 1.56 m radius free, including
    // the asphalt extensions and the adjacent tile across each seam.
    pub(super) fn clear(&self, point: Vec3, radius: f32) -> bool {
        self.pavement.iter().all(|&(a, b, half)| {
            let d = b - a;
            let t = ((point.xz() - a).dot(d) / d.length_squared()).clamp(0., 1.);
            point.xz().distance_squared(a + t * d) > (half + radius).powi(2)
        })
    }

    pub(super) fn support(
        &self,
        m: &mut Mesh,
        land: &Land,
        seats: &[Vec3],
        forward: Vec3,
        half: f32,
    ) {
        let first = seats[0];
        let last = seats[seats.len() - 1];
        let mut centre = (first + last) * 0.5;
        centre.y = seats.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) - 2.15;
        let span = (last - first).with_y(0.);
        let side = span.normalize_or(forward.cross(Vec3::Y).normalize());
        let along = side.cross(Vec3::Y);
        let reach = span.length() * 0.5 + half;
        let mut posts = None;
        for delta in [0., -3., 3., -6., 6., -9., 9., -12., 12.] {
            let origin = centre + along * delta;
            if seats.len() == 1 && half <= 2.32 && self.clear(origin, 1.56) {
                posts = Some((origin, 0., 0.));
                break;
            }
            let free = |s: f32| {
                (7..=34)
                    .map(|r| s * r as f32)
                    .find(|&q| self.clear(origin + side * q, 1.56))
            };
            if let (Some(l), Some(r)) = (free(-1.), free(1.))
                && r - l <= 50.
            {
                posts = Some((origin, l, r));
                break;
            }
        }
        let Some((origin, l, r)) = posts else {
            return;
        };
        for x in [l, r] {
            let top = origin + side * x;
            let foot = top.with_y(land.ground(top.x, top.z) - 0.8);
            m.beam(foot, top, 1.72, 1.72, 0x97958e);
            if l == r {
                break;
            }
        }
        m.beam(
            origin + side * l.min(-reach) - side * 0.9,
            origin + side * r.max(reach) + side * 0.9,
            2.35,
            1.4,
            0xada99f,
        );
        // The branch dips below the main tracks. Extend individual seats
        // up to the soffits without moving either rail profile.
        for &p in seats {
            let base = origin + side * (p - origin).dot(side);
            let top = p - Vec3::Y * 1.45;
            m.beam(base, top.with_y(base.y), 1.85, 1.1, 0xada99f);
            m.beam(top.with_y(base.y), top, 1.85, 1.85, 0xada99f);
        }
    }

    pub(super) fn bounds(&self, row: &[f32; 16], length: f32) -> (f32, f32, f32) {
        let [start, stop, centre] = self.trims.get(&key(row)).copied().unwrap_or_default();
        let to = length - stop * 0.1;
        (start * 0.1, to, (centre * 0.1).min(to - 2.05))
    }

    pub(super) fn finish(&self, m: &mut Mesh, row: &[f32; 16], a: Vec3, b: Vec3) {
        let w = row[4];
        if w < 6. {
            return;
        }
        let length = (b - a).with_y(0.).length();
        let along = (b - a) / length;
        let right = along.cross(Vec3::Y).normalize();
        let (from, to, crossing) = self.bounds(row, length);
        if to <= from {
            return;
        }
        let at = |s: f32, q: f32, y: f32| a + along * s + right * q + Vec3::Y * y;
        let strip = |m: &mut Mesh, q, y, w, h, c| m.beam(at(from, q, y), at(to, q, y), w, h, c);
        let paint = |m: &mut Mesh, q: f32, width: f32, lo: f32, hi: f32, color| {
            if hi - lo < 0.115 {
                return;
            }
            let p = at(lo, q, 0.029);
            let r = at(hi, q, 0.029);
            let edge = right * (width * 0.5);
            m.quad(p - edge, p + edge, r + edge, r - edge, color);
        };
        let yellow = 0xe6ac27;
        let white = 0xeae9df;
        let divided = matches!(row[9], 6461. | 4552.) && row[7] == 0.;
        for sign in [-1., 1.] {
            let edge = sign * w * 0.5;
            paint(m, edge - sign * 0.32, 0.133, from, to, yellow);
            if divided && sign < 0. {
                strip(m, edge, 0.136, 0.365, 0.34, 0x98988e);
                continue;
            }
            let side = if w >= 10. { 2.56 } else { 1.64 };
            strip(
                m,
                edge + sign * (side * 0.5 + 0.1),
                -0.19,
                side,
                0.65,
                TILE | 0xbab3a6,
            );
            strip(m, edge + sign * 0.075, 0.07, 0.198, 0.236, 0xc6c4bd);
            if side > 2. {
                strip(m, edge + sign * 1.61, 0.14, 0.27, 0.016, 0xd4a545);
            }
        }
        let mut limit = to;
        if row[11] > 0. && crossing >= from + 2.5 {
            limit = crossing - 2.37;
            let mut q = 0.68 - w * 0.5;
            while q < w * 0.5 - 0.4 {
                paint(m, q, 0.43, crossing - 1.85, crossing + 1.85, white);
                q += 0.9;
            }
        }
        let lanes = (row[6] + row[7]) as i32;
        for i in 1..lanes {
            let q = (w - 0.62) * (0.5 - i as f32 / lanes as f32);
            if i == row[6] as i32 {
                paint(m, q, 0.146, from, limit, yellow);
            } else {
                let mut t = -(row[10] * 0.1 % 8.);
                while t < limit {
                    paint(m, q, 0.134, from.max(t), limit.min(t + 3.6), white);
                    t += 8.;
                }
            }
        }
    }
}
