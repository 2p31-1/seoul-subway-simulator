//! Replaceable details for the concourse. The caller selects the finished face.
use super::{Batch, Frame, Lod, Mat, Vector3, sheet};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

const COURSES: usize = 14;
const FILES: usize = 24;
const FOOT: f64 = 0.15;
const PITCH: f64 = 0.20;
const PALE: u32 = 0xe9e7df;
const RUST: u32 = 0xc9713f;

fn shaft_band(f: &Frame, radius: f64, angles: [f64; 2], heights: [f64; 2], color: u32) {
    let [a, b] = angles;
    let [low, high] = heights;
    let point = |t: f64, y| [radius * t.sin(), y, radius * t.cos()];
    sheet(f, [point(a, low), point(b, low), point(b, high), point(a, high)], color);
}

fn tile_rows(lod: Lod, mut emit: impl FnMut(usize, usize, usize, u32)) {
    for file in 0..FILES {
        let mut row = 0;
        while row < COURSES {
            let orange = file % 2 == 0 && (6..10).contains(&row);
            let end = match lod {
                Lod::Near => row + 1,
                Lod::Mid if file % 2 != 0 => COURSES,
                Lod::Mid if row < 6 => 6,
                Lod::Mid if row < 10 => 10,
                Lod::Mid => COURSES,
            };
            emit(file, row, end, if orange { RUST } else { PALE });
            row = end;
        }
    }
}

/// 25811. Round shaft between floor and ceiling, origin at base centre.
/// Alternate orange files through four courses at mid-height. The 0.38 m
/// radius and 2.95 m height are estimates. Replace only a round shaft,
/// leaving the neighbouring square ones and their separate notices alone.
pub fn striped_tile_column(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let angle = TAU / FILES as f64;
    let top = FOOT + COURSES as f64 * PITCH;
    for i in 0..FILES {
        let angles = [i as f64 * angle, (i + 1) as f64 * angle];
        shaft_band(&f, 0.38, angles, [0., FOOT], 0x53443a);
        shaft_band(&f, 0.37, angles, [FOOT, top], 0x675e56);
    }
    tile_rows(lod, |i, low, high, color| {
        let gap = if lod == Lod::Near { 0.003 } else { 0. };
        let heights = [FOOT + low as f64 * PITCH + gap, FOOT + high as f64 * PITCH - gap];
        let angles = [i as f64 * angle + 0.009, (i + 1) as f64 * angle - 0.009];
        shaft_band(&f, 0.38, angles, heights, color);
    });
}

const SPRING: f64 = 1.50;
const CROWN: f64 = 0.36;
const RIM: f64 = 0.16;
const HALF: f64 = 1.20;

// Segment of a circle through the two shoulders and the crown.
fn rise_at(x: f64) -> f64 {
    let radius = (HALF * HALF + CROWN * CROWN) / (2. * CROWN);
    SPRING + CROWN + (radius * radius - x * x).sqrt() - radius
}

fn brick_header(f: &Frame, divisions: usize) {
    for i in 0..divisions {
        let x = |j: usize| HALF * (2. * j as f64 / divisions as f64 - 1.);
        let (l, r) = (x(i), x(i + 1));
        let (a, b) = (rise_at(l), rise_at(r));
        let (t, u) = (a + RIM, b + RIM);
        let tone = [0x955e4c, 0x8b5648, 0x996555][i % 3];
        sheet(f, [[l, a, 0.15], [r, b, 0.15], [r, u, 0.15], [l, t, 0.15]], tone);
        sheet(f, [[r, b, -0.15], [l, a, -0.15], [l, t, -0.15], [r, u, -0.15]], 0x72463b);
        sheet(f, [[l, a, -0.15], [r, b, -0.15], [r, b, 0.15], [l, a, 0.15]], 0x633d32);
        sheet(f, [[l, t, 0.15], [r, u, 0.15], [r, u, -0.15], [l, t, -0.15]], tone);
        if i > 0 && divisions > 16 {
            f.block(l, a + RIM / 2., 0.154, 0.007, RIM - 0.01, 0.008, 0x543d36);
        }
    }
}

fn brass_screen(f: &Frame, cells: usize) {
    const GOLD: u32 = 0xbb904a;
    for y in [0.14, 0.72] {
        f.block(0., y, 0., 2.40, 0.04, 0.065, GOLD);
    }
    for x in [-1.17, -0.39, 0.39, 1.17] {
        f.block(x, 0.43, 0., 0.04, 0.54, 0.05, GOLD);
    }
    let w = 0.74 / cells as f64;
    for start in [-1.15, -0.37, 0.41] {
        for i in 0..cells {
            let x = start + (i as f64 + 0.5) * w;
            let corners = |r: f64, h: f64| [[x + r, 0.43, 0.], [x, 0.43 + h, 0.], [x - r, 0.43, 0.], [x, 0.43 - h, 0.]];
            let outer = corners(w / 2., 0.27);
            let inner = corners(w / 2. - 0.013, 0.24);
            for j in 0..4 {
                let k = (j + 1) % 4;
                sheet(f, [outer[j], outer[k], inner[k], inner[j]], GOLD);
            }
        }
    }
}

/// 31636. Arched side opening next to a stair with a brass lattice on a
/// stone sill. 34926 shows the lattice finish separately. The aperture is
/// estimated at 2.4 m. Origin at the underside of the sill, +Z towards
/// the stairs. Use in a wall cutout only, never across the walking surface.
pub fn brick_lattice_arch(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    f.block(0., 0.06, 0., 2.4, 0.12, 0.38, 0xa89887);
    for x in [-1.30, 1.30] {
        let height = SPRING + RIM;
        f.block(x, height / 2., 0., 0.2, height, 0.30, 0x805143);
        if near {
            let pitch = height / 22.;
            for row in 0..22 {
                f.block(x, (row as f64 + 0.5) * pitch, 0.154, 0.194, pitch - 0.007, 0.008, [0x9a6452, 0x885545, 0x955e4c][row % 3]);
            }
        }
    }
    brick_header(&f, if near { 24 } else { 12 });
    brass_screen(&f, if near { 8 } else { 4 });
}

#[derive(Clone, Copy, PartialEq)]
enum Return {
    Clear,
    Silver,
    Foot,
}

const DARK: u32 = 0x242528;
const METAL: u32 = 0xaeb3b6;
const SIDE: f64 = 0.56;
const BACK: f64 = -0.64;

impl Return {
    fn arc(self, i: usize, n: usize, layer: f64) -> [f64; 2] {
        let angle = PI * i as f64 / n as f64 - FRAC_PI_2;
        let (height, radius, nose) = match self {
            Self::Clear => (0.495, 0.395, 0.),
            Self::Silver => (0.485, 0.385, 0.08),
            Self::Foot => (0.455, 0.355, 0.12),
        };
        [height + (radius + layer) * angle.sin(), nose + (radius + layer) * angle.cos()]
    }

    fn side(self, f: &Frame, x: f64, lod: Lod) {
        let segments = if lod == Lod::Near { 16 } else { 8 };
        // Section of the black moving belt. Its outer and inner faces turn
        // together on the landing, clear of the passable centre.
        let rim = |[y, z]: [f64; 2], [h, d]: [f64; 2]| [[x - 0.04, y, z], [x + 0.04, y, z], [x + 0.04, h, d], [x - 0.04, h, d]];
        let strip = |a: [[f64; 3]; 4], b: [[f64; 3]; 4]| {
            for i in 0..4 {
                let j = (i + 1) % 4;
                sheet(f, [a[i], a[j], b[j], b[i]], if i == 2 { 0x393b3c } else { DARK });
            }
        };
        let section = |i| rim(self.arc(i, segments, 0.), self.arc(i, segments, 0.046));
        for i in 0..segments {
            strip(section(i), section(i + 1));
            let [a, u] = self.arc(i, segments, 0.);
            let [b, v] = self.arc(i + 1, segments, 0.);
            let panel = [[x, a, BACK], [x, a, u], [x, b, v], [x, b, BACK]];
            if self == Self::Clear {
                let [p, q, r, s] = panel.map(|[x, y, z]| f.at(x, y, z));
                f.batch.quad(Mat::GLASS, p, q, r, s, 0x90beb8, 1.);
            } else {
                sheet(f, panel, if self == Self::Foot { 0xbfc4c6 } else { 0x999fa3 });
            }
        }
        let head = section(segments);
        strip(head, head.map(|[x, y, _]| [x, y, BACK]));
        // Skirt under the handrail. It stops at the joint for the inclined run.
        f.block(x, 0.05, -0.19, 0.18, 0.10, 0.90, METAL);
        if lod == Lod::Near {
            f.block(x, 0.051, 0.264, 0.13, 0.042, 0.008, 0x56595d);
        }
    }

    fn draw(self, f: &Frame, lod: Lod) {
        for x in [-SIDE, SIDE] {
            self.side(f, x, lod);
        }
        // A single stationary threshold without direction or service markings.
        f.block(0., 0.009, 0.26, 0.94, 0.018, 0.76, METAL);
        f.block(0., 0.009, -0.38, 0.94, 0.018, 0.52, DARK);
        if lod == Lod::Near {
            for i in -21..=21 {
                f.block(i as f64 * 0.021, 0.021, -0.38, 0.009, 0.006, 0.50, 0x606266);
            }
            for z in [0., 0.30, 0.60] {
                f.block(0., 0.021, z, 0.93, 0.006, 0.009, 0x64696b);
            }
        }
    }
}

/// 31067. Pair of transparent newels and curved black belts at the top
/// of one escalator. Origin on the landing at plate centre, +Z out to the
/// hall. Replace just the level end. Connect the incline at z = -0.64 m.
/// Estimated 1.30 m wide. The entrance posts belong to the separate kit.
pub fn glass_newels(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    Return::Clear.draw(&Frame::new(b, p, yaw), lod);
}

/// 34837 and 34541. A single broad metal-sided upper return beside fixed
/// steps. Origin at the estimated 1.30 m lane centre on the upper landing,
/// +Z facing the hall. Only the end section replaces the existing skirt.
pub fn metal_newels(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    Return::Silver.draw(&Frame::new(b, p, yaw), lod);
}

/// 24849. The lower return of one ascending flight has a projecting metal
/// nose around dark treads. Estimated 1.30 m lane, origin at the threshold
/// centre on the lower floor, +Z to the hall. Fit once per confirmed lane.
/// 25688 shows the same arrangement at a distance, not its measurements.
pub fn lower_newels(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    Return::Foot.draw(&Frame::new(b, p, yaw), lod);
}

#[cfg(test)]
pub(super) const SAMPLES: &[super::Sample] = &[
    ("striped_tile_column", striped_tile_column),
    ("brick_lattice_arch", brick_lattice_arch),
    ("glass_newels", glass_newels),
    ("metal_newels", metal_newels),
    ("lower_newels", lower_newels),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stripes_occupy_alternate_files_in_both_bands() {
        for lod in [Lod::Near, Lod::Mid] {
            let mut grid = [[0; COURSES]; FILES];
            tile_rows(lod, |file, a, z, color| {
                for tile in &mut grid[file][a..z] {
                    assert_eq!(*tile, 0);
                    *tile = color;
                }
            });
            for (i, file) in grid.iter().enumerate() {
                for (j, &color) in file.iter().enumerate() {
                    assert_eq!(color, if i % 2 == 0 && (6..10).contains(&j) { RUST } else { PALE });
                }
            }
        }
    }

    #[test]
    fn the_header_rises_symmetrically_above_the_screen() {
        assert!((rise_at(0.) - 1.86).abs() < 1e-9);
        assert!((rise_at(HALF) - SPRING).abs() < 1e-9);
        for i in 0..12 {
            let x = HALF * f64::from(i) / 12.;
            assert_eq!(rise_at(x), rise_at(-x));
            assert!(rise_at(x) > rise_at(x + HALF / 12.));
            assert!(rise_at(x) > 0.74);
        }
    }

    #[test]
    fn the_belts_meet_the_skirt_and_stay_inside_the_landing() {
        for kind in [Return::Clear, Return::Silver, Return::Foot] {
            for steps in [8, 16] {
                assert!((kind.arc(0, steps, 0.)[0] - 0.10).abs() < 1e-9);
                for i in 0..steps {
                    let [low, z] = kind.arc(i, steps, 0.046);
                    let [high, _] = kind.arc(i + 1, steps, 0.046);
                    assert!(0. < low && low < high && high < 1.);
                    assert!(z > BACK && z < 0.64);
                }
            }
        }
    }
}
