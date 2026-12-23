//! `src/seoul/noise.ts`.
use super::{noise_w1, noise_w2, noise_w3, noise_w4, noise_w5};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::bridges::spans;
use std::sync::LazyLock;

// Metres above rail, RGB, facing. Dimensions, pitch and paint are visual
// estimates, not construction drawings. A bend starts at the last transom.
#[derive(Clone, Copy, PartialEq)]
enum Face {
    Flat,
    Glass,
    Vertical,
    Cast,
    Mesh,
    Corrugated,
    Slab,
    Pane,
    Bars,
    Rails,
    Creeper,
    Smoke,
    Slats,
    Fluted,
}
use Face::*;
type Panel = (f64, u32, Face);
/// Out from the wall, height and brightness.
pub type Point = [f64; 3];
pub const ACRYLIC: Mat = mat("acrylic");
pub const SMOKE: Mat = mat("acrylic-smoke");
pub const ABSORBER: Mat = mat("absorber");
pub const CREEPER: Mat = mat("creeper");
#[derive(Clone, Debug)]
pub struct Strip {
    pub material: Mat,
    pub color: u32,
    pub points: Vec<Point>,
}
// ngVqFz-l5hg 00:12–19, 00:52. Dedicated bridge panels, numbered
// from the Dangsan platform end. The river channel has no acoustic face.
// Each 5 m vertex is [top, inward return, cross tie height (0 if absent)].
pub const DANGSAN_LENGTH: usize = 1360 / 5 + 1;
pub fn dangsan(i: usize) -> [f64; 3] {
    if i <= 220 / 5 {
        return [1.63, 0., 0.]; // gPu-4oOsXZc 24:15–18
    }
    let north = i as f64 - (1360. - 240.) / 5.;
    if north < 0. {
        return [0., 0., 0.];
    }
    let top = 1. + 4.78 * js::min(1., north / 6.);
    let bend = 0.44 * js::max(0., js::min(1., (north - 8.) / 3.));
    [top, bend, if north >= 12. && i % 4 == 0 && i < 272 { 8.22 } else { 0. }]
}

#[derive(Clone, Debug)]
pub struct Section {
    pub strips: Vec<Strip>,
    pub ribs: Vec<[f64; 4]>,
    pub post: u32,
    pub pitch: f64,
    pub bend: f64,
    pub foot: f64,
    pub top: f64,
    pub knee: f64,
    pub cast: bool,
    pub setback: f64,
    /// Colour of the concrete parapet that carries the screen.
    pub parapet: Option<u32>,
}
fn section(panels: &[Panel], post: u32, pitch: f64, bend: f64, foot: f64) -> Section {
    let top = panels[panels.len() - 1].0;
    let knee = if js::truthy(bend) { panels[panels.len() - 2].0 } else { top };
    let mut strips: Vec<Strip> = vec![];
    let mut add = |material, color, points| strips.push(Strip { material, color, points });
    let lean = |y: f64| if !js::truthy(bend) || y <= knee { 0. } else { -bend * (y - knee) / (top - knee) };
    let rail = |y: f64, w: f64, h: f64| {
        let x = lean(y);
        vec![[x - w, y - h, 0.6], [x - w, y, 1.], [x + w, y, 1.], [x + w, y - h, 0.72]]
    };
    let mut bottom = foot;
    let mut ribs: Vec<[f64; 4]> = vec![];
    for (end, color, face) in panels.iter().copied() {
        let height = end - bottom;
        match face {
            Glass | Smoke => {
                add(if face == Smoke { SMOKE } else { ACRYLIC }, color, vec![[lean(bottom), bottom, 1.], [lean(end), end, 1.]]);
                add(Mat::STEEL, post, rail(bottom, 0.055, 0.063));
            }
            Pane => {
                add(Mat::PAINT, color, vec![[lean(bottom), bottom, 0.92], [lean(end), end, 1.]]);
                add(Mat::STEEL, post, rail(bottom, 0.055, 0.063));
            }
            Cast => add(
                Mat::CAST_PANEL,
                color,
                vec![
                    [-0.15, bottom, 0.57],
                    [-0.15, 0.53, 0.82],
                    [-0.15, 2.01, 1.],
                    [-0.15, 2.13, 0.72],
                    [0.15, 2.13, 0.72],
                    [0.15, 2.01, 1.],
                    [0.15, 0.53, 0.82],
                    [0.15, bottom, 0.57],
                ],
            ),
            Corrugated | Slats => {
                // F3u_jO7YET8 08:12: deep folded sheet, not a flat absorber with
                // painted joints. Leave room for the inner flange of the H post.
                let mut points = vec![];
                let rows = js::round(height / 0.19);
                let step = height / rows;
                for i in 0..rows as usize {
                    let y = bottom + step * i as f64;
                    points.extend([
                        [0.045, y, 0.54],
                        [-0.051, y + 0.25 * step, 0.68],
                        [-0.051, y + 0.58 * step, 1.],
                        [0.045, y + 0.83 * step, 0.9],
                    ]);
                }
                points.push([0.045, end, 0.54]);
                add(if face == Slats { Mat::PAINT } else { Mat::STEEL }, color, points);
            }
            // Plain concrete between ribs, with a thin coping.
            Slab => add(
                Mat::CEMENT,
                color,
                vec![
                    [0.1, bottom, 0.55],
                    [-0.06, bottom, 0.62],
                    [-0.06, end - 0.1, 1.],
                    [-0.14, end - 0.1, 0.8],
                    [-0.14, end, 1.1],
                    [0.14, end, 1.1],
                    [0.14, bottom, 0.6],
                ],
            ),
            Creeper => {
                // Leaves stand proud of the panel and hang over its top.
                let rows = (height / 0.8).ceil();
                let mut points: Vec<Point> = (0..=rows as usize)
                    .map(|n| {
                        let i = n as f64;
                        [-0.09 - 0.07 * ((n * 5) % 3) as f64, bottom + height * i / rows, 0.62 + 0.38 * i / rows]
                    })
                    .collect();
                points.extend([[0.02, end + 0.13, 1.], [0.16, end - 0.3, 0.8]]);
                add(CREEPER, color, points);
            }
            Bars => {
                // Upright bars only, between a low and a top rail.
                add(Mat::STEEL, post, rail(bottom + 0.12, 0.024, 0.045));
                ribs.push([bottom + 0.12, end, lean(bottom), lean(end)]);
            }
            Rails => {
                // Thin tubes only, evenly spaced under the top rail.
                let n = js::max(1., js::round(height / 0.42));
                for i in js::range(0., n) {
                    add(Mat::STEEL, post, rail(bottom + height * i / n + 0.05, 0.024, 0.045));
                }
            }
            Fluted => {
                // Painted sheet with upright folds of nearly the same colour.
                add(Mat::PAINT, color, vec![[0., bottom, 0.86], [0., end, 1.]]);
                ribs.push([bottom, end, 0., 0.]);
            }
            Mesh => {
                let mut y = bottom;
                while y < end {
                    add(Mat::STEEL, color, vec![[lean(y), y, 0.64], [lean(y + 0.021), y + 0.021, 1.]]);
                    y += 0.13;
                }
                ribs.push([bottom, end, lean(bottom), lean(end)]);
            }
            Flat | Vertical => {
                let spacing = if face == Vertical {
                    0.85
                } else if pitch == 2. {
                    0.23
                } else {
                    0.51
                };
                let rows = (height / spacing).ceil();
                let mut points = vec![];
                for i in 0..rows as usize {
                    let i = i as f64;
                    let y = bottom + height * i / rows;
                    let z = bottom + height * (i + 1.) / rows;
                    points.extend([[lean(y), y, 0.38], [lean(y) - 0.026, y + 0.022, 1.], [lean(z) - 0.026, z, 0.84]]);
                }
                add(ABSORBER, color, points);
                if face == Vertical {
                    match ribs.last_mut() {
                        Some(last) if last[1] == bottom && end <= knee => last[1] = end,
                        _ => ribs.push([bottom, end, lean(bottom), lean(end)]),
                    }
                }
            }
        }
        bottom = end;
    }
    let cast = panels[0].2 == Cast;
    add(Mat::STEEL, post, if cast { rail(top, 0.19, 0.11) } else { rail(top, 0.103, 0.088) });
    let setback = if js::truthy(bend) { 3.5 } else { 3.16 };
    Section { strips, ribs, post, pitch, bend, foot, top, knee, cast, setback, parapet: None }
}
/// EverLine screens stand on its own concrete parapet, whose top is 1.14 m
/// above rail. The parapet keeps its line and colour where a screen starts.
fn on_parapet(panels: &[Panel], post: u32, bend: f64, foot: f64) -> Section {
    Section { setback: 2.5, parapet: Some(0xb6c2cc), ..section(panels, post, 2.5, bend, foot) }
}
fn with_conduits(mut profile: Section, bottom: f64) -> Section {
    for i in 0..3 {
        let y = bottom + i as f64 * 0.094;
        profile.strips.push(Strip {
            material: Mat::STEEL,
            color: 0x424644,
            points: vec![[-0.194, y, 0.46], [-0.247, y + 0.016, 0.69], [-0.247, y + 0.055, 1.], [-0.194, y + 0.069, 0.83]],
        });
    }
    profile
}
/// DRWXtPhUCZU 05:24–06:36: a broad sill, twin rails at eye level and a top
/// pane that leans in, on pale posts. Heights are scaled from the car window.
fn lattice() -> Section {
    let mut profile = section(&[(2., 0x9eb9bf, Glass), (2.9, 0x9eb9bf, Glass), (3.75, 0x9eb9bf, Glass)], 0x8a9792, 3., 0.42, 0.61);
    for points in [
        vec![[-0.13, 1.9, 0.62], [-0.13, 2.1, 0.94], [0.05, 2.1, 1.], [0.05, 1.9, 0.7]],
        vec![[-0.1, 2.72, 0.6], [-0.1, 2.79, 0.95], [0.05, 2.79, 1.], [0.05, 2.72, 0.7]],
        vec![[-0.1, 2.87, 0.6], [-0.1, 2.94, 0.95], [0.05, 2.94, 1.], [0.05, 2.87, 0.7]],
    ] {
        profile.strips.push(Strip { material: Mat::STEEL, color: 0x8a9792, points });
    }
    profile
}
fn curved(paint: u32, glass: u32, vertical: bool, post: u32) -> Section {
    let panels = [(2.1, paint, if vertical { Vertical } else { Flat }), (3.19, glass, Glass), (4.25, glass, Glass)];
    section(&panels, post, 2., 0.32, 0.28)
}
#[rustfmt::skip]
fn build() -> Vec<(&'static str, Section)> {
    vec![
        ("bronze", with_conduits(section(&[(3.66, 0x958476, Vertical)], 0xc1b7a9, 2.5, 0., 0.28), 0.53)),
        ("bronzeGlass", with_conduits(section(&[(2.78, 0x827469, Vertical), (3.91, 0xc0bab2, Glass), (4.36, 0x655c54, Flat)], 0xb4afa7, 2.5, 0.17, 0.28), 0.53)),
        ("cutting", section(&[(1.68, 0x695f55, Vertical), (2.62, 0xaebabc, Glass), (3.55, 0xaebabc, Glass), (3.86, 0x655d52, Flat)], 0x827c75, 2.5, 0.18, 0.86)),
        ("arch", section(&[(2.13, 0x9e978e, Corrugated), (3.18, 0xb4beb9, Glass), (6.42, 0xaaa399, Corrugated)], 0x8a8783, 4., 0., 0.28)),
        ("frost", section(&[(1.81, 0xe0dfd6, Flat), (2.97, 0xb6c2c1, Glass), (3.20, 0xadaca8, Flat)], 0xa6a49f, 3., 0., 0.28)),
        ("frostLow", section(&[(1.69, 0xdddcd5, Flat), (2.26, 0xb6c2c1, Glass)], 0xabada8, 3., 0., 0.28)),
        ("slate", section(&[(3.19, 0x798395, Flat)], 0x737778, 3., 0., 0.28)),
        ("slateGlass", section(&[(1.44, 0x798395, Flat), (2.49, 0xbec4c4, Glass), (3.19, 0x70788c, Flat)], 0x777f87, 3., 0., 0.28)),
        ("stoneRib", section(&[(5.6, 0xbcb1a2, Vertical)], 0xd8d2c5, 2.5, 0., 1.38)),
        ("stepped", section(&[(1.93, 0xa29d94, Flat), (3.43, 0xb7b3a6, Flat)], 0x837c72, 5., 0., 0.28)),
        // Tall green mesh on a pale concrete base before the Wanggil portal.
        ("wireFence", section(&[(1.02, 0xd6cebd, Flat), (3.3, 0x3f9c62, Mesh), (3.62, 0x3f9c62, Mesh)], 0x3f9c62, 2.5, 0.3, 0.28)),
        // Between Sangnoksu and Banwol: a thin green net between pale posts on the
        // viaduct, and a stained wall on one side in front of the tunnel.
        ("greenNet", section(&[(0.3, 0x98958c, Slab), (1.95, 0x5b9a76, Mesh)], 0xc4c8c5, 2., 0., 0.28)),
        ("stained", section(&[(1.35, 0xc4bdac, Slab), (5.2, 0xe0d9c8, Slab)], 0xb5ae9d, 12., 0., 0.28)),
        // A plain cast wall, its top just above the driver's eye, on the grass
        // between the two bores before Wondang. yHWBW80aEOk 453-456 s.
        ("plainWall", section(&[(2.5, 0xb9b0a4, Slab)], 0xa79e92, 8., 0., 0.28)),
        // Opposite that wall the net is green all over, posts included.
        ("greenFence", section(&[(0.3, 0x98958c, Slab), (1.7, 0x4f8f68, Mesh)], 0x4f8f68, 2., 0., 0.28)),
        // EverLine, RPyeaOIIqRE and Jt-wJk5vgaQ in opposite directions.
        ("parapetRib", on_parapet(&[(3.05, 0x7c8987, Fluted)], 0x8b9795, 0., 1.15)),
        // Fence on the ground beside a low kerb, its tips bent away from the track.
        ("fieldFence", on_parapet(&[(1.71, 0x94c97c, Mesh), (2.11, 0x94c97c, Mesh)], 0x9bc988, -0.42, 0.12)),
        ("parapetMesh", on_parapet(&[(2.4, 0x7fae68, Mesh)], 0x84b56c, 0., 1.15)),
        ("parapetClear", on_parapet(&[(1.87, 0x8f866f, Smoke)], 0xaeb1ae, 0., 1.15)),
        ("parapetPale", on_parapet(&[(1.87, 0xbcbfc0, Flat)], 0xaeb1ae, 0., 1.15)),
        ("foldedClear", on_parapet(&[(1.87, 0x8a7c5c, Smoke), (3., 0xf2efe6, Slats)], 0xaeb1ae, 0., 1.15)),
        ("foldedPale", on_parapet(&[(1.87, 0xbcbfc0, Flat), (3., 0xf2efe6, Slats)], 0xaeb1ae, 0., 1.15)),
        ("topMesh", section(&[(2.24, 0xa09b93, Flat), (3.5, 0x65846d, Mesh)], 0x70786f, 3., 0., 0.28)),
        // Heights of these three were read against the rail gauge in the front view.
        // Two rows of milky panes, and a clear one leaning in on top.
        ("skyGlass", section(&[(1.85, 0xc0d3d4, Pane), (2.85, 0xa3cec9, Pane), (3.4, 0xc3d0d2, Glass)], 0x818d91, 2.5, 0.3, 0.61)),
        ("greyBands", section(&[(1.52, 0xcacbc6, Flat), (1.68, 0x868887, Flat), (2.9, 0xc4c5c1, Flat)], 0x898d8e, 3., 0., 0.28)),
        ("greyLow", section(&[(1.75, 0xc4c5c1, Flat)], 0x898d8e, 3., 0., 0.28)),
        ("grey", section(&[(3.18, 0xb8b6ac, Flat)], 0x737c7b, 3., 0., 0.28)),
        ("sand", section(&[(4.15, 0xc5af91, Flat)], 0x737c7b, 3., 0., 0.28)),
        ("tan", section(&[(1.7, 0xb3a496, Vertical), (3.4, 0xb3a496, Vertical)], 0x8b8176, 2., 0., 0.28)),
        ("mint", section(&[(1.27, 0x468d74, Flat), (1.91, 0x98b8b2, Glass), (3.5, 0x6eaa54, Flat)], 0x737c7b, 3., 0., 0.28)),
        ("glass", section(&[(1.91, 0xb1b6b4, Flat), (3.18, 0x7d9f9e, Glass)], 0x737c7b, 3., 0., 0.28)),
        ("concrete", section(&[(2.21, 0x999d9c, Cast)], 0xc7c7bb, 4., 0., 0.28)),
        ("hood", section(&[(1.73, 0xd5a135, Flat), (3.18, 0x7d9f9e, Glass), (4.7, 0x7d9f9e, Glass), (5.56, 0x92abad, Glass)], 0x656e68, 3., 0.48, 0.28)),
        ("stripe", section(&[(1.23, 0xc7b596, Flat), (2.25, 0x2f6259, Flat), (4.4, 0xc7b596, Flat)], 0x737c7b, 3., 0., 0.28)),
        ("silver", curved(0xc1c2bc, 0x9fb4b8, false, 0x868b8a)),
        // Opaque cream and pale green sheets east of Konkuk Univ. (8NF0WlI 2055 s).
        ("cream", section(&[(2.1, 0xc1c2bc, Flat), (3.19, 0xd8d3ae, Pane), (4.25, 0xb9ceb2, Pane)], 0x6c7474, 2., 0.32, 0.28)),
        ("hanyang", with_conduits(section(&[(3.33, 0xa6c2bf, Glass), (4.32, 0xa6c2bf, Glass)], 0x596969, 2., 0.31, 2.27), 0.21)),
        ("riverLow", section(&[(1.54, 0x958e82, Vertical)], 0x716e66, 2.4, 0., 0.28)),
        ("jamsillaru", with_conduits(section(&[(4.17, 0xc8cdcc, Corrugated)], 0x9ca4a6, 2., 0., 0.28), 0.72)),
        ("teal", curved(0xc1c2bc, 0x46a9cc, false, 0x7b8484)),
        ("ivory", curved(0xd6d6c9, 0xb9b5a0, true, 0x4a5966)),
        ("blue", curved(0xe2e2dc, 0xa9bbc0, true, 0x868b8a)),
        // Seongsu branch viaduct: a low parapet and higher ribbed panels.
        ("parapet", section(&[(1.3, 0xa39a8d, Slab)], 0x958c80, 5., 0., 0.28)),
        ("precast", section(&[(1.98, 0xc2beb6, Slab)], 0x9d998f, 2.5, 0., 0.28)),
        ("louver", section(&[(2.3, 0x8b9084, Flat)], 0x7b7f75, 2.5, 0., 0.28)),
        // Beside the depot east of Sindap: a kerb, tall grooved sheets on a
        // concrete foot, then masonry under pale boards (0bzcHL 111-126 s).
        ("curb", section(&[(0.05, 0x8f897d, Slab)], 0x8f897d, 5., 0., -0.45)),
        ("greyTall", section(&[(0.72, 0x8d877c, Slab), (3.75, 0x8f8c8f, Flat)], 0x77757a, 2.5, 0., -0.45)),
        ("masonry", section(&[(1.95, 0x7d6f64, Flat), (3.45, 0xdce1de, Pane)], 0xa9aca6, 2.5, 0., -0.45)),
        ("low", section(&[(1.75, 0xc8cac4, Flat)], 0x949894, 2., 0., 0.28)),
        ("lowSand", section(&[(1.76, 0x9e9489, Vertical)], 0x766d64, 2., 0., 0.28)),
        ("upright", section(&[(1.68, 0x9eb9bf, Glass), (2.86, 0x9eb9bf, Glass), (4., 0x9eb9bf, Glass)], 0x838c8e, 2., 0., 0.61)),
        ("lattice", lattice()),
        ("opaque", section(&[(3.25, 0xd5d5c9, Vertical), (4.15, 0xd5d5c9, Vertical)], 0x7e888c, 2., 0.36, 0.28)),
        ("beige", section(&[(3.25, 0xcabcaa, Vertical), (4.15, 0xcabcaa, Vertical)], 0x847d72, 2., 0.36, 0.28)),
        ("charcoal", section(&[(2.85, 0x646664, Flat)], 0x535558, 2., 0., 0.28)),
        ("rainbow", section(&[(1.56, 0x72a8c8, Flat), (2.23, 0xb3cd74, Flat), (3.37, 0x94b6b3, Glass), (3.75, 0x699d6f, Flat)], 0x6c8375, 2.5, 0., 1.)),
        ("folded", section(&[(1.48, 0x55805e, Flat), (2.36, 0x769594, Glass), (3.05, 0xb8ce87, Vertical), (3.7, 0xa8c27e, Vertical)], 0x62726a, 2.5, 0.27, 0.28)),
        ("pale", section(&[(3.34, 0xbace9d, Vertical), (4.27, 0xbace9d, Vertical)], 0x71836c, 2.5, 0.35, 0.28)),
        ("clear", section(&[(0.94, 0x83ac66, Vertical), (1.9, 0xa4b6b4, Glass), (2.86, 0xa4b6b4, Glass), (3.82, 0xa4b6b4, Glass), (4.74, 0xa4b6b4, Glass), (4.96, 0x799c67, Flat)], 0x828d85, 2.5, 0., 0.28)),
        ("lowGlass", section(&[(0.94, 0x83ac66, Flat), (1.92, 0xa4b6b4, Glass), (2.9, 0xa4b6b4, Glass)], 0x59705e, 2.5, 0., 0.28)),
        ("lime", section(&[(1., 0x89afbe, Vertical), (1.87, 0x84a579, Vertical), (2.76, 0xbaca9f, Vertical), (3.38, 0xabbcb6, Vertical), (4.3, 0xb9ca8d, Vertical)], 0x889488, 2.5, 0., 0.28)),
        ("pastel", section(&[(1.1, 0x95bcca, Flat), (1.93, 0xbaca8e, Flat), (2.76, 0xd1d8c1, Flat), (3.55, 0x75a880, Flat)], 0x718076, 2.5, 0.29, 0.28)),
        ("meadow", section(&[(1.74, 0x97bf78, Vertical), (2.65, 0xabc3b7, Glass), (3.56, 0xabc3b7, Glass), (3.87, 0x9abd76, Flat)], 0x658069, 2.5, 0., 0.28)),
        ("greenBand", section(&[(1.62, 0xb4bab5, Flat), (2.18, 0x82cb88, Flat), (3.05, 0xbcc1bb, Flat)], 0x9aa29d, 2.5, 0., 0.28)),
        // Creeper over a tall screen, and over a chain-link fence (Seobinggo).
        ("ivyWall", section(&[(4.9, 0xffffff, Creeper)], 0x4d5a3c, 5., 0., 0.28)),
        // Behind a belt of saplings past Ichon (59654-59656), bare concrete below
        // the hanging shoots at first.
        ("ivyHung", Section { setback: 7.2, ..section(&[(2.1, 0xd2cec2, Slab), (4.2, 0xffffff, Creeper)], 0x4d5a3c, 5., 0., 0.28) }),
        ("ivyHedge", Section { setback: 7.2, ..section(&[(4.6, 0xffffff, Creeper)], 0x4d5a3c, 5., 0., 0.28) }),
        ("ivyFence", section(&[(1.7, 0xffffff, Creeper)], 0x55653f, 5., 0., -0.42)),
        ("ivyBank", section(&[(2.3, 0xffffff, Creeper)], 0x55653f, 5., 0., -0.42)),
        ("twinRail", section(&[(0.72, 0xb6bcbd, Rails)], 0xa9b0b1, 2., 0., -0.12)),
        ("whiteRail", section(&[(0.22, 0xe3e6e2, Flat), (1.4, 0xe9ebe8, Rails)], 0xe3e6e2, 2.5, 0., -0.42)),
        ("lowFence", section(&[(1.6, 0x5f8068, Mesh)], 0x70876f, 2.5, 0., -0.42)),
        ("bars", section(&[(1.05, 0x9a9f9f, Bars)], 0x8b9090, 2., 0., -0.2)),
        ("ivy", section(&[(2.95, 0xffffff, Creeper)], 0x55653f, 2.5, 0., 0.28)),
        ("plank", section(&[(3.02, 0xaca89b, Vertical), (3.42, 0xb7b3a6, Vertical)], 0x9b988d, 2.5, 0.2, 0.28)),
        ("plankGreen", section(&[(2.3, 0xb3b0a4, Vertical), (2.52, 0x79bd93, Vertical), (3.42, 0xb3b0a4, Vertical)], 0x9b988d, 2.5, 0., 0.28)),
        ("creamGreen", section(&[(2.25, 0xd3d5c2, Vertical), (2.62, 0x8bcb7a, Vertical), (3.42, 0xd3d5c2, Vertical)], 0xb9bdac, 2.5, 0., 0.28)),
        ("greenShed", section(&[(3.2, 0x2b8574, Vertical), (3.44, 0x37907f, Flat)], 0x256f62, 5., 0., 0.28)),
        ("mosaic", section(&[(1.64, 0x85aa70, Flat), (2.51, 0xc9c7a4, Flat), (4.15, 0x8fbfc5, Flat)], 0x50585b, 2., 0., 0.28)),
        (
            "ansanBands",
            section(
                &[
                    (0.62, 0xb4b5af, Flat),
                    (0.84, 0x86d8c6, Flat),
                    (1.02, 0xa3e0b0, Flat),
                    (1.24, 0xd6eaa6, Flat),
                    (1.5, 0x9fd070, Flat),
                    (1.66, 0xdfe9cf, Flat),
                    (1.8, 0xa4a8a6, Flat),
                ],
                0x9da2a1,
                2.5,
                0.,
                0.28,
            ),
        ),
        ("mesh", section(&[(2.3, 0x899192, Mesh)], 0x666f72, 2.5, 0., 0.28)),
        // Between Guro and Sindorim: green panels in pale frames above the shrubs.
        ("greenPanel", section(&[(1.05, 0xb7b9b1, Flat), (3.62, 0x2f8a67, Vertical)], 0xdfe2dc, 2.5, 0., 0.28)),
        ("blockWall", section(&[(2.08, 0xa9a69c, Flat)], 0x8f8c83, 4., 0., 0.1)),
        ("greenMesh", section(&[(2.3, 0x588369, Mesh)], 0x466750, 2.5, 0., 0.28)),
    ]
}
/// `sections`, in the order of the web.
pub static SECTIONS: LazyLock<Vec<(&'static str, Section)>> = LazyLock::new(build);

/// `[from, to, side, style]`, as fractions of the interval.
pub type Run = (f64, f64, f64, &'static str);
/// Route, from, to, start, end, side and style.
pub type NoiseRow = (&'static str, &'static str, &'static str, f64, f64, f64, &'static str);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseRun {
    pub first: f64,
    pub last: f64,
    pub side: f64,
    pub style: &'static str,
}
struct Cache(Vec<NoiseRun>);

// Project the map pin onto the smoothed tangent at the loop seam.
pub fn centre(c: &Course, p: &Platform) -> f64 {
    if !c.closed_circuit() || p.index != 0 && p.index != c.stations.len() - 1 {
        return p.d;
    }
    let f = c.frame(p.d);
    p.d + (p.stop.x - f.x) * f.dx + (p.stop.y - f.z) * f.dz
}

// Work in station pairs on the actual directional path: K2 rotates at the
// chosen departure, and the two tracks don't have identical chainages.
pub fn noise_runs(c: &Course, legacy: &dyn Fn(&str, &str) -> &'static [Run]) -> Vec<NoiseRun> {
    c.memo.get(|| Cache(find(c, legacy))).0.clone()
}
fn find(c: &Course, legacy: &dyn Fn(&str, &str) -> &'static [Run]) -> Vec<NoiseRun> {
    let key = c.line.code.as_str();
    let rows: Vec<&NoiseRow> =
        noise_w1::ROWS.iter().chain(noise_w2::ROWS).chain(noise_w3::ROWS).chain(noise_w4::ROWS).chain(noise_w5::RIVERSIDE).chain(noise_w5::VIADUCT).filter(|r| r.0 == key || r.0 == "Kf" && key == "KfG").collect();
    let mut cuts: Vec<[f64; 2]> = spans(c).iter().map(|s| [s.a, s.b]).collect();
    let zones = &c.track.zones;
    for (i, zone) in zones.iter().enumerate() {
        if js::truthy(zone[1]) {
            cuts.push([zone[0] - 4., zones.get(i + 1).map_or(c.length, |z| z[0]) + 4.]);
        }
    }
    let recorded = matches!(key, "K1" | "K1S" | "K1D" | "K1G" | "Kc" | "KcS" | "Ke" | "Ki" | "Kd" | "Kf" | "KfG");
    let mut result = vec![];
    for (p, q) in c.stations.iter().zip(c.stations.iter().skip(1)) {
        for dir in [1., -1.] {
            let (a, b) = if dir > 0. { (p, q) } else { (q, p) };
            let (from, to) = (a.stop.name.as_str(), b.stop.name.as_str());
            let mut runs: Vec<Run> = rows.iter().filter(|r| r.1 == from && r.2 == to).map(|r| (r.3, r.4, r.5, r.6)).collect();
            if recorded {
                runs.extend(legacy(from, to));
            }
            for (start, end, side, style) in runs {
                let (x, y) = (centre(c, a), centre(c, b));
                let at = |f: f64| x + (y - x) * f;
                let first = js::max(p.d, js::min(x, y)) + p.half + 6.;
                let last = js::min(q.d, js::max(x, y)) - q.half - 6.;
                let (lo, hi) = if dir > 0. { (start, end) } else { (end, start) };
                let mut pieces = vec![[js::max(first, at(lo)), js::min(last, at(hi))]];
                for [lo, hi] in &cuts {
                    pieces = pieces
                        .into_iter()
                        .flat_map(|[x, y]| {
                            if *hi <= x || *lo >= y {
                                vec![[x, y]]
                            } else {
                                [[x, *lo], [*hi, y]].into_iter().filter(|[u, v]| v > u).collect()
                            }
                        })
                        .collect();
                }
                for [x, y] in pieces {
                    if y > x {
                        let side = if side == 0. { 0. } else { side * dir * c.layout_sign((x + y) / 2.) };
                        result.push(NoiseRun { first: x, last: y, side, style });
                    }
                }
            }
        }
    }
    result
}
