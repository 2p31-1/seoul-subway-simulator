//! Tilework on the full-height wall at an upper stair landing. The station
//! selects the wall and supplies a clear interval for each uninterrupted face.
use super::{Batch, Lod};
use crate::scene::platform_finish::{Wall, finish_materials};

/// The two stair-wall patterns of the Bundang Line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BundangTiles {
    Seohyeon,
    Sunae,
}

/// Metres in Batch coordinates. Keep the landing origin fixed when splitting
/// the face around signs, doorways or other equipment.
#[derive(Clone, Copy, Debug)]
pub struct UpperWall {
    /// [d at the top step, wall x, upper floor y].
    pub at: [f64; 3],
    /// Sign of increasing distance down the stairs, either -1 or +1.
    pub down: f64,
    /// Sign of the wall normal towards the hall, either -1 or +1.
    pub inward: f64,
    /// Available absolute d limits, low to high. No wrapping or stretching.
    pub clear: [f64; 2],
}

// Leave the 0.13 m baseboard and the line stripe at 2.55 m exposed.
const FOOT: f64 = 0.14;
const HEIGHT: f64 = 2.40;

impl UpperWall {
    fn valid(self) -> bool {
        self.at.into_iter().chain(self.clear).all(f64::is_finite) && self.down.abs() == 1. && self.inward.abs() == 1. && self.clear[0] < self.clear[1]
    }

    fn span(self, start: f64, end: f64) -> Option<[f64; 2]> {
        let p = self.at[0] + self.down * start;
        let q = self.at[0] + self.down * end;
        let a = self.clear[0].max(p.min(q));
        let z = self.clear[1].min(p.max(q));
        (z - a > 0.005).then_some([a, z])
    }
}

// Read top to bottom, from the flat landing towards the descending flight.
// The pitch, colours and courses obscured by the signs are estimates.
// Seohyeon (32713): ochre and burnt orange, inverted steps on the landing,
// then two level bands. The overhead band ends at the sloping soffit.
const SEOHYEON: [&[u8; 32]; 12] = [
    b"YYYYYYYYYYYYYYYYYYYYY...........",
    b"................................",
    b"................................",
    b".O..Y..O..Y..O..................",
    b"OOOYYYOOOYYYOOO.................",
    b"OOOOYOOOOOYOOOOY................",
    b"OYOOOOOYOOOOOYOOY...............",
    b"YYOO.OYYYOO.OYYYYYYYYYYYYYYYYYYY",
    b"YOO.OOOYOOO.OOOY................",
    b"OOO..OOOOO...OOOOOOOOOOOOOOOOOOO",
    b".O....OOO.......................",
    b"....Y..O..Y.....................",
];

// Sunae (32708): a blue return at the corner, a descending frieze and
// alternating open-topped and open-bottomed squares. The adjacent wall
// around the corner has a different finish and is outside this panel.
const SUNAE: [&[u8; 22]; 15] = [
    b"BBBBB.................",
    b"B....BBB..............",
    b"B.......BBB...........",
    b"B.B.B......BBB........",
    b"B.B.B.........BBB.....",
    b"B.BBB............BBB..",
    b"B.....BBB...........BB",
    b"B.....B.B.............",
    b"B.....B.B.B.B.........",
    b"B.........B.B.........",
    b"B.........BBB.BBB.....",
    b"B.............B.B.....",
    b"B.............B.B.B.B.",
    b"B.................B.B.",
    b"B.................BBB.",
];

const IVORY: u32 = 0xe9e7df;
const OCHRE: u32 = 0xd2ab76;
const ORANGE: u32 = 0xb56a40;
const BLUE: u32 = 0x367fa7;

#[derive(Clone, Copy)]
struct Patch {
    along: [f64; 2],
    height: [f64; 2],
    color: u32,
}

impl BundangTiles {
    fn pitch(self) -> f64 {
        let rows = match self {
            Self::Seohyeon => SEOHYEON.len(),
            Self::Sunae => SUNAE.len(),
        };
        4. * HEIGHT / rows as f64
    }

    /// Opposite [downhill distance, height] corners relative to the upper step.
    pub fn bounds(self) -> [[f64; 2]; 2] {
        match self {
            Self::Seohyeon => extent(&SEOHYEON, 18),
            Self::Sunae => extent(&SUNAE, 2),
        }
    }

    fn patches(self, wall: UpperWall, lod: Lod, emit: impl FnMut(Patch)) {
        if !wall.valid() {
            return;
        }
        match self {
            Self::Seohyeon => patches(&SEOHYEON, 18, wall, lod, emit),
            Self::Sunae => patches(&SUNAE, 2, wall, lod, emit),
        }
    }
}

fn extent<const W: usize, const H: usize>(_: &[&[u8; W]; H], step: usize) -> [[f64; 2]; 2] {
    let tile = HEIGHT / H as f64;
    [[-(step as f64) * tile, FOOT], [(W - step) as f64 * tile, FOOT + HEIGHT]]
}

// Coalesce equal columns before merging runs up each column. Every colour
// shares the same edges with its neighbours. No coplanar underpainting.
fn patches<const W: usize, const H: usize>(rows: &[&[u8; W]; H], step: usize, wall: UpperWall, lod: Lod, mut emit: impl FnMut(Patch)) {
    let tile = HEIGHT / H as f64;
    let limit = match lod {
        Lod::Near => 2,
        Lod::Mid => 5,
    };
    let offset = |i: usize| (i as f64 - step as f64) * tile;
    let mut col = 0;
    while col < W {
        let mut end = col + 1;
        while end < W && end - col < limit && rows.iter().all(|row| row[col] == row[end]) {
            end += 1;
        }
        if let Some(along) = wall.span(offset(col), offset(end)) {
            let mut top = 0;
            while top < H {
                let mut bottom = top + 1;
                while bottom < H && rows[top][col] == rows[bottom][col] {
                    bottom += 1;
                }
                let color = match rows[top][col] {
                    b'Y' => OCHRE,
                    b'O' => ORANGE,
                    b'B' => BLUE,
                    _ => IVORY,
                };
                emit(Patch { along, height: [(H - bottom) as f64 * tile, (H - top) as f64 * tile], color });
                top = bottom;
            }
        }
        col = end;
    }
}

// U follows height, V follows the stairs. Both are in repeats of four
// tiles and keep their phase across cuts and changes of level of detail.
fn corners(wall: UpperWall, patch: Patch, sign: f64, pitch: f64) -> [(f64, f64, [f64; 2]); 4] {
    let [a, z] = patch.along;
    let [low, high] = patch.height;
    let point = |d: f64, h: f64| (d, h, [h / pitch, (d - wall.at[0]) * wall.down / pitch]);
    let [p, q] = if sign * wall.inward > 0. { [a, z] } else { [z, a] };
    [point(p, low), point(q, low), point(q, high), point(p, high)]
}

/// Draw one clear part of an existing upper side wall. Supply distinct
/// intervals around fixtures. Do not use on a parapet or a platform wall.
/// Returns the number of triangles emitted. Invalid or empty spans emit none.
pub fn upper_wall(b: &Batch, kind: BundangTiles, wall: UpperWall, lod: Lod) -> usize {
    let mut triangles = 0;
    let pitch = kind.pitch();
    let mut face = None;
    kind.patches(wall, lod, |patch| {
        let x = *face.get_or_insert_with(|| {
            finish_materials(&b.kit);
            wall.at[1] + wall.inward * (0.014 + b.grid_gap(wall.at[0]))
        });
        let sign = b.layout_sign((patch.along[0] + patch.along[1]) * 0.5);
        let vertices = corners(wall, patch, sign, pitch).map(|(d, h, uv)| (b.coord(d, x, wall.at[2] + FOOT + h), uv));
        b.quad_uv(Wall::Square.material(), vertices, patch.color);
        triangles += 2;
    });
    triangles
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: UpperWall = UpperWall { at: [125.6, -5., 5.216], down: -1., inward: 1., clear: [120., 130.] };

    fn near(x: f64, y: f64) {
        assert!((x - y).abs() < 1e-9, "{x} != {y}");
    }

    #[test]
    fn both_lods_cover_the_same_glaze_without_crossing_trim() {
        for (kind, width, counts, palette) in
            [(BundangTiles::Seohyeon, 6.40, [276, 234], [232, 65, 87, 0]), (BundangTiles::Sunae, 3.52, [174, 174], [259, 0, 0, 71])]
        {
            let [[left, low], [right, high]] = kind.bounds();
            near(right - left, width);
            assert!(low > 0.13 && high < 2.55);
            let cell = kind.pitch() / 4.;
            for (lod, budget) in [Lod::Near, Lod::Mid].into_iter().zip(counts) {
                let mut areas = [0.; 4];
                let mut triangles = 0;
                kind.patches(WALL, lod, |p| {
                    let [a, z] = p.along;
                    let [u, v] = p.height;
                    assert!(a < z && u < v && u >= 0. && v <= HEIGHT + 1e-9);
                    let i = [IVORY, OCHRE, ORANGE, BLUE].iter().position(|c| *c == p.color).unwrap();
                    areas[i] += (z - a) * (v - u);
                    triangles += 2;
                });
                assert_eq!(triangles, budget);
                for (area, cells) in areas.into_iter().zip(palette) {
                    near(area, f64::from(cells) * cell * cell);
                }
            }
        }
    }

    #[test]
    fn the_landing_stays_uphill_when_the_wall_changes_sides() {
        for down in [-1., 1.] {
            for inward in [-1., 1.] {
                let wall = UpperWall { down, inward, ..WALL };
                let read = |kind: BundangTiles, col: i32, row: i32| {
                    let size = kind.pitch() / 4.;
                    let d = wall.at[0] + wall.down * (f64::from(col) + 0.5) * size;
                    let h = HEIGHT - (f64::from(row) + 0.5) * size;
                    let mut found = None;
                    kind.patches(wall, Lod::Mid, |p| {
                        if (p.along[0]..p.along[1]).contains(&d) && (p.height[0]..p.height[1]).contains(&h) {
                            assert!(found.replace(p.color).is_none());
                        }
                    });
                    found.unwrap()
                };
                let warm = BundangTiles::Seohyeon;
                assert_eq!([7, 8, 9].map(|row| read(warm, 4, row)), [OCHRE, IVORY, ORANGE]);
                assert_eq!([-12, -11, -10].map(|col| read(warm, col, 11)), [IVORY, ORANGE, IVORY]);
                let blue = BundangTiles::Sunae;
                assert_eq!([3, 4, 5].map(|row| read(blue, 1, row)), [IVORY, IVORY, BLUE]);
                assert_eq!([6, 7, 8].map(|row| read(blue, 5, row)), [BLUE, IVORY, IVORY]);
                assert_eq!([1, 2, 3].map(|row| read(blue, 7, row)), [IVORY, BLUE, IVORY]);
            }
        }
    }

    #[test]
    fn a_cut_preserves_the_tile_origin_and_faces_the_room() {
        let cut = WALL.at[0] - 0.27;
        for kind in [BundangTiles::Seohyeon, BundangTiles::Sunae] {
            for sign in [-1., 1.] {
                for inward in [-1., 1.] {
                    let mut area = 0.;
                    let mut edges = [false; 2];
                    for (i, clear) in [[120., cut], [cut, 130.]].into_iter().enumerate() {
                        let wall = UpperWall { inward, clear, ..WALL };
                        kind.patches(wall, Lod::Near, |p| {
                            assert!(p.along[0] >= clear[0] && p.along[1] <= clear[1]);
                            let quad = corners(wall, p, sign, kind.pitch());
                            assert!((quad[1].0 - quad[0].0) * sign * inward > 0.);
                            area += (p.along[1] - p.along[0]) * (p.height[1] - p.height[0]);
                            for (d, h, [u, v]) in quad {
                                if d == cut {
                                    edges[i] = true;
                                    near(v * kind.pitch(), 0.27);
                                }
                                near(u * kind.pitch(), h);
                            }
                        });
                    }
                    let [lo, hi] = kind.bounds();
                    near(area, HEIGHT * (hi[0] - lo[0]));
                    assert!(edges.into_iter().all(|yes| yes));
                }
            }
        }
    }

    #[test]
    fn absent_or_invalid_wall_has_no_draw_calls() {
        for wall in [
            UpperWall { down: 0., ..WALL },
            UpperWall { inward: 2., ..WALL },
            UpperWall { at: [0., f64::NAN, 0.], ..WALL },
            UpperWall { clear: [125., f64::INFINITY], ..WALL },
            UpperWall { clear: [127., 125.], ..WALL },
            UpperWall { clear: [128., 128.], ..WALL },
            UpperWall { clear: [110., 111.], ..WALL },
        ] {
            for kind in [BundangTiles::Seohyeon, BundangTiles::Sunae] {
                kind.patches(wall, Lod::Near, |_| panic!("invalid interval emitted a tile"));
            }
        }
    }
}
