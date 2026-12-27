//! Wall finishes for small areas covered by photographs. The catchments,
//! bay spacings, colours and mix of materials are estimates. No new sites.
use super::{BRICK, Color, END, Facades, GLASS, SHOPS, STAIRS, STORAGE, SeoulBlock, TILED, Wall};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Finish {
    Slab,
    PaleEnd,
    Tower,
    Podium,
    Office,
    Mill,
    Workshop,
    Classroom,
}

/// Only the exported use can select a local finish. Untagged buildings keep
/// the normal fallback, even in the middle of an industrial estate.
pub(super) fn local(row: &SeoulBlock) -> Option<Finish> {
    let near = |x: f64, z: f64| {
        let (dx, dz) = (row.x - x, row.z - z);
        dx * dx + dz * dz <= 300. * 300.
    };
    let gasan = || near(-8434., 9363.) || near(-7823., 11096.);
    // Sanggye 06I02702Db72000, Singil photo 47534, Misa exit 2 photo 18566.
    if row.kind == 1. && row.h >= 20. {
        if near(8435., -10511.) {
            return Some(Finish::Slab);
        }
        if near(-5237., 5466.) {
            return Some(Finish::PaleEnd);
        }
        if near(18988., 333.) {
            return Some(Finish::Tower);
        }
    }
    // Gasan and Doksan: archive 05H00302Dc8000 and photo 21404. The taller
    // office blocks have curtain walls, unlike the neighbouring sheds.
    if row.kind == 2. && row.floors >= 4. {
        if near(18988., 333.) {
            return Some(Finish::Podium);
        }
        if gasan() {
            return Some(Finish::Office);
        }
    }
    if row.kind == 3. {
        // Seongsu 05P02107Dc4000 and 05P02108Dc8000.
        if near(6904., 2379.) {
            return Some(Finish::Mill);
        }
        if gasan() {
            return Some(Finish::Workshop);
        }
    }
    None
}

impl Finish {
    /// Split a face in place, preserving the original window phase at each
    /// storey. One extra quad at most on the automatically selected walls.
    pub(super) fn paint(self, walls: &mut Facades, wall: Wall, length: f64, floors: f64, seed: usize) {
        if self == Self::Classroom {
            classroom(walls, wall, length);
            return;
        }
        let [u, _, v, _] = wall.uv;
        let y = |level: f64| {
            if level == floors { wall.high } else { wall.y + (wall.high - wall.y) * (level / floors) }
        };
        let mut band = |lo: f64, hi: f64, sheet: f64, pitch: f64, shade: Color| {
            let bays = (length / pitch).round().max(1.);
            walls.wall(Wall {
                a: wall.a,
                b: wall.b,
                y: y(lo),
                high: y(hi),
                style: sheet,
                uv: [u, u + bays * 0.25, v + lo * 0.125, v + hi * 0.125],
                shade,
                bottom: if lo == 0. { 0.62 } else { 0.94 },
            });
        };
        let (end, stairs) = (wall.style == END, wall.style == STAIRS);
        match self {
            Self::Slab => {
                // A narrow terracotta line just below the roof, continued
                // around the blind gable. Keep the stair landings aligned.
                let cap = floors - 0.065;
                band(0., cap, wall.style, if stairs { 8. } else { 5.7 }, Color::of(0xfff3de));
                band(cap, floors, END, 6., Color::of(0xd1845c));
            }
            Self::PaleEnd => {
                // Only the pale return above the noise barrier is documented.
                if end {
                    band(0., floors, END, 6., Color::of(0xf6e9d9));
                } else {
                    walls.wall(wall);
                }
            }
            Self::Tower | Self::Podium if floors >= 4. => {
                let base = if floors >= 9. { 3. } else { 1. };
                let upper = if self == Self::Tower { wall.style } else { TILED };
                band(0., base, if end { END } else { SHOPS }, 6.9, Color::of(0x899b99));
                band(base, floors, upper, if stairs { 8. } else { 5.2 }, Color::of(0xf4f3ee));
            }
            Self::Office => {
                if seed % 3 == 0 {
                    band(0., floors, TILED, 5.4, Color::of(0xddd8cc));
                } else {
                    let glass = *Color::of(if seed % 2 == 0 { 0xc2e4dc } else { 0xc2d5e5 }).multiply_scalar(2.8);
                    band(0., floors, GLASS, 6.4, glass);
                }
            }
            Self::Mill | Self::Workshop => {
                let mill = self == Self::Mill;
                let sheet = if mill {
                    BRICK
                } else if floors > 1. {
                    SHOPS
                } else {
                    STORAGE
                };
                let tone = if mill { 0xe6cbb8 } else { 0xdfdfd8 };
                let cap = floors - 0.09;
                band(0., cap, sheet, if mill { 7.8 } else { 8.4 }, Color::of(tone));
                band(cap, floors, END, 8., Color::of(if mill { 0x557ca3 } else { 0x838e90 }));
            }
            _ => walls.wall(wall),
        }
    }
}

/// Seoul archive 06L02504Cd20000. Broad classroom lights between brick
/// piers, sparse punched windows on the short return. Only for a caller
/// that has identified a school building independently of the district.
fn classroom(walls: &mut Facades, wall: Wall, length: f64) {
    let [u, _, v, top] = wall.uv;
    let end = length < 15.;
    let bays = if end { 1 } else { (length / 5.6).round().clamp(2., 16.) as usize };
    let point = |t: f64| [wall.a[0] + t * (wall.b[0] - wall.a[0]), wall.a[1] + t * (wall.b[1] - wall.a[1])];
    let mut start = wall.a;
    for j in 0..=2 * bays {
        let pier = j % 2 == 0;
        let stop = if j == 2 * bays {
            wall.b
        } else if end {
            // One narrow, off-centre stair window on each floor.
            point(if pier { 0.24 } else { 0.39 })
        } else {
            point(((j / 2) as f64 + if pier { 0.11 } else { 0.89 }) / bays as f64)
        };
        let left = u + (j / 2) as f64 * 0.25;
        // Sample the unglazed margin of the brick bay for the narrow piers.
        let right = left
            + if pier {
                0.015625
            } else if end {
                0.125
            } else {
                0.25
            };
        walls.wall(Wall {
            a: start,
            b: stop,
            y: wall.y,
            high: wall.high,
            style: if pier || end { BRICK } else { SHOPS },
            uv: [left, right, v, top],
            shade: Color::of(if pier { 0xe6cebc } else { 0xe1f3ed }),
            bottom: 0.65,
        });
        start = stop;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(finish: Finish, length: f64, floors: f64, style: f64) -> Facades {
        let mut walls = Facades::default();
        let face = Wall {
            a: [0., -6.],
            b: [length, -6.],
            y: -2.,
            high: floors * 3. - 2.,
            style,
            uv: [0.5, 1., 0.25, 0.25 + floors * 0.125],
            shade: Color::of(0xffffff),
            bottom: 0.5,
        };
        finish.paint(&mut walls, face, length, floors, 5);
        walls
    }

    #[test]
    fn tagged_sites_only() {
        for (x, z, kind, finish) in [
            (8376., -10650., 1., Finish::Slab),
            (-5234., 5710., 1., Finish::PaleEnd),
            (19224., 153., 1., Finish::Tower),
            (18992., 439., 2., Finish::Podium),
            (-8549., 9216., 2., Finish::Office),
            (6712., 2391., 3., Finish::Mill),
            (-7978., 10866., 3., Finish::Workshop),
        ] {
            let mut row = SeoulBlock { x, z, h: 45., floors: 15., kind, ..Default::default() };
            assert_eq!(local(&row), Some(finish));
            row.kind = 0.;
            assert_eq!(local(&row), None);
        }
        // Neither the school study point nor the station feedback areas
        // should activate the regional palette, regardless of building use.
        for (x, z) in [
            (-5102., 7334.),
            (-5606., -9190.),
            (2926., 5912.),
            (-18641., 25348.),
            (-25159., 11240.),
            (-15618., 430.),
            (-24055., -7273.),
            (10481., 7055.),
            (-18645., -17693.),
            (-26288., 17915.),
            (3156., 636.),
            (-24993., 17565.),
        ] {
            for kind in [0., 1., 2., 3.] {
                assert_eq!(local(&SeoulBlock { x, z, kind, h: 27., floors: 7., ..Default::default() }), None);
            }
        }
    }

    #[test]
    fn finishes_share_edges_and_keep_storey_count() {
        for finish in [Finish::Slab, Finish::PaleEnd, Finish::Tower, Finish::Podium, Finish::Office, Finish::Mill, Finish::Workshop] {
            for floors in [1., 4., 15., 30.] {
                let walls = sample(finish, 23., floors, STAIRS);
                let vertices = &walls.vertices;
                assert!(matches!(vertices.len(), 4 | 8));
                assert_eq!(vertices[0].position, [0., -2., -6.]);
                let end = vertices.last().unwrap();
                assert_eq!(end.position, [23., floors as f32 * 3. - 2., -6.]);
                assert_eq!(end.uv[1] - vertices[0].uv[1], floors as f32 / 8.);
                if vertices.len() == 8 {
                    for i in [2, 3] {
                        assert_eq!(vertices[i].position, vertices[i + 2].position);
                        assert_eq!(vertices[i].uv[1], vertices[i + 2].uv[1]);
                    }
                }
            }
        }
        assert_eq!(sample(Finish::Tower, 11., 20., END).sheet, vec![END as f32; 8]);
    }

    #[test]
    fn classroom_piers_tile_the_long_face_only() {
        let short = sample(Finish::Classroom, 12., 3., SHOPS);
        assert_eq!(short.sheet, vec![BRICK as f32; 12]);
        assert_eq!(short.vertices[5].uv[0] - short.vertices[4].uv[0], 0.125);
        for length in [15., 39., 120.] {
            let wall = sample(Finish::Classroom, length, 3., SHOPS);
            assert!(wall.vertices.len() <= 33 * 4);
            let mut x = 0.;
            for (i, quad) in wall.vertices.chunks_exact(4).enumerate() {
                assert_eq!(quad[0].position[0], x);
                assert!(quad[1].position[0] > x);
                assert_eq!(wall.sheet[4 * i], if i % 2 == 0 { BRICK as f32 } else { SHOPS as f32 });
                x = quad[1].position[0];
            }
            assert_eq!(x, length as f32);
        }
    }
}
