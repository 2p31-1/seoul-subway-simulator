//! `src/seoul/noise.ts`.
use super::{noise_w1, noise_w2, noise_w3, noise_w4, noise_w5};
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::bridges::spans;
use std::sync::LazyLock;

// Metres above rail, RGB, facing. Dimensions, pitch and paint are visual
// estimates, not construction drawings. A bend starts at the last transom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    Flat,
    Glass,
    Vertical,
    Cast,
    Mesh,
    Corrugated,
    Slab,
    Pane,
    Bars,
    Pickets,
    Rails,
    Creeper,
    Smoke,
    Slats,
    Fluted,
    Concrete,
}
use Face::*;
/// Top, colour and face.
pub type Panel = (f64, u32, Face);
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
    if i <= 355 / 5 {
        return [1.63, 0., 0.]; // gPu-4oOsXZc 24:15–18, 8NF0WlOcXkQ 460 m from the stop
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
    pub panels: Vec<Panel>,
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
            Concrete => add(Mat::CEMENT, color, vec![[0., bottom, 0.82], [0., end, 1.]]),
            Fluted => {
                // Painted sheet with upright folds of nearly the same colour.
                add(Mat::PAINT, color, vec![[0., bottom, 0.86], [0., end, 1.]]);
                ribs.push([bottom, end, 0., 0.]);
            }
            Pickets => {
                // Upright pickets between two rails.
                add(Mat::STEEL, post, rail(bottom + 0.13, 0.024, 0.044));
                ribs.push([bottom + 0.05, end, 0., 0.]);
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
    Section { strips, ribs, post, pitch, bend, foot, top, knee, cast, setback, parapet: None, panels: panels.to_vec() }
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
/// Low cast parapet with upright ribs under a coping and three cables along its
/// inner face (gPu-4oOsXZc 1926 and 2016 s, photos 27440, 27463 and 26144).
/// The height was read against the eye of the driver, est.
fn cable_cast() -> Section {
    let mut profile = section(&[(1.76, 0xa89d8c, Slab)], 0x7d7467, 5., 0., 0.28);
    profile.ribs.push([0.3, 1.64, -0.06, -0.06]);
    with_conduits(profile, 0.62)
}
/// DRWXtPhUCZU 05:24–06:36: a broad sill, twin rails at eye level and a top
/// pane that leans in, on pale posts. Heights are scaled from the car window.
fn lattice() -> Section {
    let mut profile = section(&[(2., 0x9eb9bf, Glass), (2.9, 0x9eb9bf, Glass), (3.75, 0x9eb9bf, Glass)], 0xa0aea6, 3., 0.42, 0.34);
    for points in [
        vec![[-0.15, 1.84, 0.62], [-0.15, 2.1, 0.94], [0.05, 2.1, 1.], [0.05, 1.84, 0.7]],
        vec![[-0.12, 2.68, 0.6], [-0.12, 2.79, 0.95], [0.05, 2.79, 1.], [0.05, 2.68, 0.7]],
        vec![[-0.12, 2.85, 0.6], [-0.12, 2.97, 0.95], [0.05, 2.97, 1.], [0.05, 2.85, 0.7]],
    ] {
        profile.strips.push(Strip { material: Mat::STEEL, color: 0xa0aea6, points });
    }
    profile
}
/// A low wall with a ledge, and a tall weathered one behind it (w82nya1_t0c
/// 21-30 s). The low top is just under the driver's eye. The height of the upper
/// wall leaves the frame and is an estimate, as is the depth of the ledge.
fn terraced() -> Section {
    let mut profile = section(&[(2., 0xa9a598, Slab)], 0x9d998d, 12., 0., 0.28);
    let mut add = |color, points| profile.strips.push(Strip { material: Mat::CEMENT, color, points });
    add(0x8e8a7f, vec![[0.14, 1.97, 0.8], [1., 1.97, 0.62]]);
    add(0xb4aea1, vec![[1., 1.9, 0.5], [1.03, 2.6, 0.72], [1.1, 4.6, 0.9], [1.17, 6.7, 0.78]]);
    add(0xa39e92, vec![[1.17, 6.7, 0.7], [1.02, 6.7, 0.7], [1.02, 6.95, 1.05], [1.5, 6.95, 1.05]]);
    profile
}
fn curved(paint: u32, glass: u32, vertical: bool, post: u32) -> Section {
    let panels = [(2.1, paint, if vertical { Vertical } else { Flat }), (3.19, glass, Glass), (4.25, glass, Glass)];
    section(&panels, post, 2., 0.32, 0.28)
}
#[rustfmt::skip]
fn build() -> Vec<(&'static str, Section)> {
    vec![
        ("bronze", with_conduits(section(&[(3.66, 0x6f6660, Vertical)], 0xa39b90, 2.5, 0., 0.28), 0.53)),
        ("bronzeGlass", with_conduits(section(&[(2.78, 0x625b56, Vertical), (3.91, 0xc0bab2, Glass), (4.36, 0x4b4845, Flat)], 0x9d978f, 2.5, 0.17, 0.28), 0.53)),
        ("cutting", section(&[(1.68, 0x695f55, Vertical), (2.62, 0xaebabc, Glass), (3.55, 0xaebabc, Glass), (3.86, 0x655d52, Flat)], 0x827c75, 2.5, 0.18, 0.86)),
        ("arch", section(&[(2.13, 0x9e978e, Corrugated), (3.18, 0xb4beb9, Glass), (6.42, 0xaaa399, Corrugated)], 0x8a8783, 4., 0., 0.28)),
        // Solid parapets of the Chowol viaduct (y1SC3C0GhiI 1122-1134, 1191-1194 s).
        ("bridgeWall", section(&[(2.2, 0xe0e6ea, Concrete)], 0xb9b3a5, 10., 0., 0.28)),
        // Plain precast panels outside the loops at Gonjiam (y1SC3C0GhiI 1398-1407 s).
        ("loopWall", section(&[(1.5, 0xd6dfe5, Concrete)], 0xbdbcb6, 8., 0., -0.45)),
        // Dense green net on the ground past Gonjiam. Close netting reads as a tinted sheet.
        // 부발 양쪽의 녹색 플라스틱 판(682)과 강변 남쪽의 크림색 판벽(27345). 치수는 추정이다.
        ("greenBoard", Section { parapet: Some(0xbdb8ac), ..section(&[(1.95, 0x2f9a5e, Slats)], 0x3f8f62, 3., 0., 0.12) }),
        ("creamLow", section(&[(1.8, 0xddd6c4, Vertical)], 0xb9b4a6, 2., 0., 0.28)),
        ("sheerNet", Section { parapet: Some(0xbdb8ac), ..section(&[(1.95, 0x9cc4ac, Glass)], 0x86b8a0, 3., 0., 0.12) }),
        // Bank in front of the tunnel past Samdong (y1SC3C0GhiI 540-555 s). A low
        // dark mesh, then clear panes between grey posts.
        ("bankMesh", Section { parapet: Some(0xb9b3a5), ..section(&[(1.15, 0x59636e, Smoke)], 0x929da2, 2.5, 0., 0.3) }),
        ("bankGlass", Section { parapet: Some(0xb9b3a5), ..section(&[(1.55, 0xa7b3b8, Glass), (2.95, 0xa7b3b8, Glass)], 0xa9b3b8, 2.5, 0., 0.35) }),
        // Upright pale grey sheets on the bank west of Omokcheon (9Ea7jFvnkZQ 18 s).
        ("fold", section(&[(2.6, 0xb3b6ba, Fluted)], 0xa9adb1, 4., 0., 0.28)),
        ("frost", section(&[(1.81, 0xe0dfd6, Flat), (2.97, 0xb6c2c1, Glass), (3.20, 0xadaca8, Flat)], 0xa6a49f, 3., 0., 0.28)),
        ("frostLow", section(&[(1.69, 0xdddcd5, Flat), (2.26, 0xb6c2c1, Glass)], 0xabada8, 3., 0., 0.28)),
        ("slate", section(&[(3.19, 0x798395, Flat)], 0x737778, 3., 0., 0.28)),
        ("slateGlass", section(&[(1.44, 0x798395, Flat), (2.49, 0xbec4c4, Glass), (3.19, 0x70788c, Flat)], 0x777f87, 3., 0., 0.28)),
        // On a concrete wall as high as the cab window (te6Zs1Dt26g 2499–2511 s).
        ("stoneRib", section(&[(2.45, 0xded5c3, Slab), (5.9, 0xbcb1a2, Vertical)], 0xd8d2c5, 2.5, 0., 0.28)),
        ("cutTiers", section(&[(2.35, 0xb4bbc1, Concrete), (5.4, 0xaab1b7, Concrete)], 0xb7b4ab, 4., 0., 0.28)),
        ("stepped", section(&[(1.93, 0xa29d94, Flat), (3.43, 0xb7b3a6, Flat)], 0x837c72, 5., 0., 0.28)),
        // Tall green mesh on a pale concrete base before the Wanggil portal.
        ("wireFence", section(&[(1.02, 0xd6cebd, Flat), (3.3, 0x3f9c62, Mesh), (3.62, 0x3f9c62, Mesh)], 0x3f9c62, 2.5, 0.3, 0.28)),
        // The same with a coil of razor wire along the top.
        ("wireCoil", section(&[(1.02, 0xd6cebd, Flat), (3.3, 0x3f9c62, Mesh), (3.62, 0x3f9c62, Mesh)], 0x3f9c62, 2.5, 0.3, 0.28)),
        // Both sides of Surisan. Heights are read against the eye of someone on the platform.
        ("paleBoard", section(&[(0.35, 0x9b958b, Slab), (2.65, 0xe2dcd3, Flat)], 0x9a958d, 2., 0., 0.28)),
        ("greyFold", section(&[(2.75, 0x9b9b9d, Vertical)], 0x86878a, 2., 0., 0.28)),
        ("greyStrip", section(&[(2., 0xb4b1ae, Vertical), (2.7, 0xb9c6ba, Glass), (4.2, 0xb4b1ae, Vertical)], 0x8d8e90, 2., 0., 0.28)),
        // Between Sangnoksu and Banwol: a thin green net between pale posts on the
        // viaduct, and a stained wall on one side in front of the tunnel.
        ("greenNet", section(&[(0.3, 0x98958c, Slab), (1.95, 0x5b9a76, Mesh)], 0xc4c8c5, 2., 0., 0.28)),
        ("stained", terraced()),
        // A plain cast wall, its top just above the driver's eye, on the grass
        // between the two bores before Wondang. yHWBW80aEOk 453-456 s.
        ("plainWall", section(&[(2.5, 0xb9b0a4, Slab)], 0xa79e92, 8., 0., 0.28)),
        // Low pale concrete with a coping: before the bore past Wondang and beside the
        // depot at Jichuk.
        ("lowPale", section(&[(1.5, 0xbdb09c, Slab)], 0xaca08d, 5., 0., 0.28)),
        ("cableCast", cable_cast()),
        // Drawn by `plate_girder.rs`. It stands farther out than a wall, so that its brackets have room.
        ("plateGirder", Section { setback: 3.5, ..section(&[(2.15, 0x2e6457, Flat)], 0x2e6457, 2.5, 0., 0.28) }),
        // Sillim to Sindaebang (8NF0WlOcXkQ 4248-4296 s): ribbed grey sheets under two
        // rows of clear panes, square posts. The sheets end a little below the eye of a
        // standing passenger, from which the heights are estimated.
        ("ribPane", section(&[(2.25, 0x8f908d, Vertical), (3.1, 0xb4bfc0, Glass), (3.9, 0xb4bfc0, Glass)], 0x6f7574, 2., 0., 0.28)),
        // Cast boards with level ribs between pale posts, photos 26272 and 28828. The height is an estimate.
        // Folded sheet below milky panes on dark posts at Sanggye (photos 1384, 1385, 1430, 24485), est.
        ("foldPane", section(&[(1.75, 0xa3a7a8, Corrugated), (2.8, 0xd2d8d8, Glass)], 0x6c7174, 2., 0.2, 0.28)),
        ("ribCast", section(&[(1.45, 0xaca799, Slats)], 0xc9cdcb, 2., 0., 0.28)),
        // Opposite that wall the net is green all over, posts included.
        ("greenFence", section(&[(0.3, 0x98958c, Slab), (1.7, 0x4f8f68, Mesh)], 0x4f8f68, 2., 0., 0.28)),
        // Dobong (21184, 21303): folded boards from dark green to lime under a clear strip. The
        // heights of these three are estimates.
        ("limeSlats", section(&[(0.8, 0x1f7a34, Slats), (1.6, 0x43ad35, Slats), (2.4, 0x7ccb45, Slats), (3.2, 0xb6c6c4, Glass)], 0x9aa09e, 2.5, 0., 0.28)),
        // North of Anyang (26864).
        ("greyRibs", section(&[(3.6, 0x9da09b, Vertical)], 0x8b8f8c, 2.5, 0., 0.28)),
        // North of Sema (52853): green and beige boards with a row of panes.
        ("paneBoards", section(&[(1.3, 0x2f8058, Slats), (2.2, 0xa9b9b4, Glass), (2.8, 0xb9b48f, Slats), (3.4, 0x4f9a74, Slats)], 0xb4bab6, 2.5, 0., 0.28)),
        // Between Dohwa and Daebang (30857, 1102, 1085, 45582, 19547). Heights are estimates.
        ("beigeHead", section(&[(2.7, 0xcbbd9f, Vertical), (3.5, 0x9b9e9c, Flat)], 0x8d9291, 2.5, 0.35, 0.28)),
        ("lowSlate", Section { setback: 5.6, ..section(&[(2.3, 0x5c6062, Vertical)], 0x4c5052, 2.5, 0., 0.) }),
        ("tallWhite", section(&[(3.9, 0xdadbd6, Flat), (5., 0xc3c7c7, Flat)], 0xb9bdbb, 4., 0., 0.28)),
        ("brownRibs", section(&[(3.6, 0x9a8d7d, Vertical)], 0x857c70, 2.5, 0., 0.28)),
        // EverLine, RPyeaOIIqRE and Jt-wJk5vgaQ in opposite directions.
        ("parapetRib", on_parapet(&[(3.05, 0x7c8987, Fluted)], 0x8b9795, 0., 1.15)),
        // Fence on the ground beside a low kerb, its tips bent away from the track.
        ("fieldFence", on_parapet(&[(1.71, 0x94c97c, Mesh), (2.11, 0x94c97c, Mesh)], 0x9bc988, -0.42, 0.12)),
        // Grey fence below the cut slope before Chodang, bent in at the top. Its top rail reaches
        // 0.44 m in from its foot, so the foot stands back to keep that 2.35 m from the track (est.).
        ("slopeFence", {
            let fence = on_parapet(&[(2.35, 0x82938a, Mesh), (2.85, 0x82938a, Mesh)], 0x8d9b95, 0.34, 0.42);
            if WEB_LOOK { fence } else { Section { setback: 2.82, ..fence } }
        }),
        // Pale pickets on a low kerb beside the road at Gangnam University.
        ("picketFence", on_parapet(&[(1.32, 0xc6cbca, Pickets)], 0xbcc2c1, 0., 0.34)),
        ("parapetMesh", on_parapet(&[(2.4, 0x7fae68, Mesh)], 0x84b56c, 0., 1.15)),
        ("parapetClear", on_parapet(&[(1.87, 0x8f866f, Smoke)], 0xaeb1ae, 0., 1.15)),
        ("parapetPale", on_parapet(&[(1.87, 0xbcbfc0, Flat)], 0xaeb1ae, 0., 1.15)),
        ("foldedClear", on_parapet(&[(1.87, 0x8a7c5c, Smoke), (3., 0xf2efe6, Slats)], 0xaeb1ae, 0., 1.15)),
        ("foldedPale", on_parapet(&[(1.87, 0xbcbfc0, Flat), (3., 0xf2efe6, Slats)], 0xaeb1ae, 0., 1.15)),
        ("topMesh", section(&[(2.24, 0xa09b93, Flat), (3.5, 0x65846d, Mesh)], 0x70786f, 3., 0., 0.28)),
        // Heights of these three were read against the rail gauge in the front view.
        // Two rows of milky panes, and a clear one leaning in on top.
        ("skyGlass", section(&[(1.85, 0xc0d3d4, Pane), (2.85, 0xa3cec9, Pane), (3.4, 0xc3d0d2, Glass)], 0x818d91, 2.5, 0.3, 0.61)),
        // One clear pane between posts on the parapet, D0nF5q4J4-s 93-129 s.
        ("clearPane", section(&[(1.98, 0xaab6b8, Glass)], 0x8f9698, 2.4, 0., 0.61)),
        ("greyBands", section(&[(1.52, 0xcacbc6, Flat), (1.68, 0x868887, Flat), (2.9, 0xc4c5c1, Flat)], 0x898d8e, 3., 0., 0.28)),
        ("greyLow", section(&[(1.75, 0xc4c5c1, Flat)], 0x898d8e, 3., 0., 0.28)),
        ("grey", section(&[(3.18, 0xb8b6ac, Flat)], 0x737c7b, 3., 0., 0.28)),
        ("greyFar", Section { setback: 6.3, ..section(&[(3.18, 0xb8b6ac, Flat)], 0x737c7b, 3., 0., 0.28) }),
        ("sand", section(&[(4.15, 0xc5af91, Flat)], 0x737c7b, 3., 0., 0.28)),
        ("tan", section(&[(1.7, 0xb3a496, Vertical), (3.4, 0xb3a496, Vertical)], 0x8b8176, 2., 0., 0.28)),
        // The yellow-greens of this family are read from cab photos of the panels at
        // Galmae and from the viaducts at Jungang and Gojan: a chalky green whose
        // saturation stays under 0.3 in shade and in sun.
        ("mint", section(&[(1.27, 0x5a8f7c, Flat), (1.91, 0x98b8b2, Glass), (3.5, 0x87a879, Flat)], 0x737c7b, 3., 0., 0.28)),
        ("glass", section(&[(1.91, 0xb1b6b4, Flat), (3.18, 0x7d9f9e, Glass)], 0x737c7b, 3., 0., 0.28)),
        // Daerim to Sindorim: pale boards under two rows of clear panes, with a
        // dark post every 2 m. Heights are read against the cab eye level.
        ("tallPane", section(&[(2.55, 0xc6c3bc, Pane), (3.55, 0xaab8b8, Glass), (4.55, 0xaab8b8, Glass)], 0x686c6c, 2., 0., 0.28)),
        ("concrete", section(&[(2.21, 0x999d9c, Cast)], 0xc7c7bb, 4., 0., 0.28)),
        ("hood", section(&[(1.73, 0xd5a135, Flat), (3.18, 0x7d9f9e, Glass), (4.7, 0x7d9f9e, Glass), (5.56, 0x92abad, Glass)], 0x656e68, 3., 0.48, 0.28)),
        ("stripe", section(&[(1.23, 0xc7b596, Flat), (2.25, 0x2f6259, Flat), (4.4, 0xc7b596, Flat)], 0x737c7b, 3., 0., 0.28)),
        ("silver", curved(0xc1c2bc, 0x9fb4b8, false, 0x868b8a)),
        // Milky blue-green sheets over pale grooved boards east of Konkuk Univ.
        // (8NF0WlI 2055 s). A few cream sheets in between are left out.
        ("cream", section(&[(2.1, 0xc9c4b7, Flat), (3.19, 0xb6cec4, Pane), (4.25, 0xb0cdc6, Pane)], 0x6c7474, 2., 0.32, 0.28)),
        ("hanyang", with_conduits(section(&[(3.33, 0xa6c2bf, Glass), (4.32, 0xa6c2bf, Glass)], 0x596969, 2., 0.31, 2.27), 0.21)),
        ("riverLow", section(&[(1.54, 0x958e82, Vertical)], 0x716e66, 2.4, 0., 0.28)),
        ("jamsillaru", with_conduits(section(&[(4.17, 0xc8cdcc, Corrugated)], 0x9ca4a6, 2., 0., 0.28), 0.72)),
        ("teal", curved(0xc1c2bc, 0x46a9cc, false, 0x7b8484)),
        ("ivory", curved(0xd6d6c9, 0xb9b5a0, true, 0x4a5966)),
        ("blue", curved(0xe2e2dc, 0xa9bbc0, true, 0x868b8a)),
        // Seongsu branch viaduct: a low parapet and higher ribbed panels.
        ("parapet", section(&[(1.3, 0xa39a8d, Slab)], 0x958c80, 5., 0., 0.28)),
        ("precast", section(&[(2.4, 0xc2beb6, Slab)], 0x9d998f, 2.5, 0., 0.28)),
        ("louver", section(&[(2.3, 0x8b9084, Flat)], 0x7b7f75, 2.5, 0., 0.28)),
        // Beside the depot east of Sindap: a kerb, tall grooved sheets on a
        // concrete foot, then masonry under pale boards (0bzcHL 111-126 s).
        ("curb", section(&[(0.05, 0x8f897d, Slab)], 0x8f897d, 5., 0., -0.45)),
        ("greyTall", section(&[(0.72, 0x8d877c, Slab), (3.75, 0x8f8c8f, Flat)], 0x77757a, 2.5, 0., -0.45)),
        ("masonry", section(&[(1.95, 0x7d6f64, Flat), (3.45, 0xdce1de, Pane)], 0xa9aca6, 2.5, 0., -0.45)),
        // 월계 3번 출구의 남쪽에서 길을 따라 선 어두운 판과 선로 쪽으로 꺾인 머리(사진 20242, 27044). 치수는 이웃한 "grey"에 맞춘 추정이다.
        ("streetGrey", Section { setback: 3.16, ..section(&[(2.6, 0x5c595b, Flat), (3.18, 0x747173, Flat)], 0x5f5d5e, 2.5, 0.15, 0.28) }),
        // The stained retaining wall under the depot, 117-123 s: some 0.35 m above the eye of
        // someone who stands in the train. Behind the trough on the shoulder.
        ("yardWall", Section { setback: 3.46, ..section(&[(2.75, 0x857b70, Slab)], 0x6a6259, 12., 0., -0.45) }),
        ("low", section(&[(1.75, 0xc8cac4, Flat)], 0x949894, 2., 0., 0.28)),
        ("lowSand", section(&[(1.76, 0x9e9489, Vertical)], 0x766d64, 2., 0., 0.28)),
        ("upright", section(&[(1.68, 0x9eb9bf, Glass), (2.86, 0x9eb9bf, Glass), (4., 0x9eb9bf, Glass)], 0x838c8e, 2., 0., 0.61)),
        ("lattice", lattice()),
        ("opaque", section(&[(3.25, 0xd5d5c9, Vertical), (4.15, 0xd5d5c9, Vertical)], 0x7e888c, 2., 0.36, 0.28)),
        ("beige", section(&[(3.25, 0xcabcaa, Vertical), (4.15, 0xcabcaa, Vertical)], 0x847d72, 2., 0.36, 0.28)),
        ("charcoal", section(&[(2.85, 0x646664, Flat)], 0x535558, 2., 0., 0.28)),
        ("rainbow", section(&[(1.56, 0x72a8c8, Flat), (2.23, 0xb3cd74, Flat), (3.37, 0x94b6b3, Glass), (3.75, 0x699d6f, Flat)], 0x6c8375, 2.5, 0., 1.)),
        ("folded", section(&[(1.8, 0x55805e, Flat), (2.95, 0x769594, Glass), (4.05, 0x9cc08a, Vertical)], 0x62726a, 2., 0.5, 0.28)),
        ("pale", section(&[(3.34, 0xbace9d, Vertical), (4.27, 0xbace9d, Vertical)], 0x71836c, 2.5, 0.35, 0.28)),
        ("clear", section(&[(1.15, 0x83ac66, Vertical), (2.25, 0xa4b6b4, Glass), (3.4, 0xa4b6b4, Glass), (4.5, 0xa4b6b4, Glass), (5.6, 0xa4b6b4, Glass), (5.85, 0x799c67, Flat)], 0x828d85, 2., 0., 0.28)),
        ("lowGlass", section(&[(0.94, 0x83ac66, Flat), (1.92, 0xa4b6b4, Glass), (2.9, 0xa4b6b4, Glass)], 0x59705e, 2.5, 0., 0.28)),
        ("lime", section(&[(0.85, 0x6aa0cf, Vertical), (1.35, 0x7fa668, Vertical), (1.85, 0x9dbd8a, Vertical), (2.35, 0x9fbfcf, Vertical), (3.15, 0x8fbd97, Vertical)], 0x7b8a80, 2., 0., 0.28)),
        ("pastel", section(&[(1.1, 0x95bcca, Flat), (1.93, 0xbaca8e, Flat), (2.76, 0xd1d8c1, Flat), (3.55, 0x75a880, Flat)], 0x718076, 2.5, 0.29, 0.28)),
        ("meadow", section(&[(1.35, 0x97bf78, Vertical), (2.3, 0xabc3b7, Glass), (3.25, 0xabc3b7, Glass), (4.05, 0xabcf9f, Vertical)], 0x658069, 2., 0.35, 0.28)),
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
        // Grey wire fence at Yangchon, photos 45543 and 45547. Its barbed wire is added in verge.rs.
        ("barbFence", section(&[(1.35, 0x969c9c, Mesh)], 0xa3a9a9, 2.5, 0., -0.42)),
        ("lowFence", section(&[(1.6, 0x5f8068, Mesh)], 0x70876f, 2.5, 0., -0.42)),
        ("bars", section(&[(1.05, 0x9a9f9f, Bars)], 0x8b9090, 2., 0., -0.2)),
        ("ivy", section(&[(2.95, 0xffffff, Creeper)], 0x55653f, 2.5, 0., 0.28)),
        ("plank", section(&[(3.02, 0xaca89b, Vertical), (3.42, 0xb7b3a6, Vertical)], 0x9b988d, 2.5, 0.2, 0.28)),
        ("plankGreen", section(&[(2.3, 0xb3b0a4, Vertical), (2.52, 0x79bd93, Vertical), (3.42, 0xb3b0a4, Vertical)], 0x9b988d, 2.5, 0., 0.28)),
        ("creamGreen", section(&[(2.25, 0xd3d5c2, Vertical), (2.62, 0x8bcb7a, Vertical), (3.42, 0xd3d5c2, Vertical)], 0xb9bdac, 2.5, 0., 0.28)),
        // North of Gasan, right side towards Seoul (7IZCumA9B_c 192 s): grey sheets on
        // a concrete foot with a green band under a yellow one. Heights are estimates.
        ("yellowGreen", section(&[(0.9, 0x8f8c83, Concrete), (1.75, 0xb7b9b3, Flat), (2.1, 0x3c8a5c, Flat), (2.5, 0xd0ae45, Flat), (3.5, 0xbdbfbc, Vertical)], 0x898d8e, 3., 0., 0.28)),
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
        ("greenPane", section(&[(1.02, 0x1f8a5c, Flat), (1.62, 0xb9c9c4, Glass), (1.98, 0x86cf7c, Flat)], 0xd3d8d2, 3., 0., 0.28)),
        ("greenPanel", section(&[(1.05, 0xb7b9b1, Flat), (3.62, 0x2f8a67, Vertical)], 0xdfe2dc, 2.5, 0., 0.28)),
        ("blockWall", section(&[(2.08, 0xa9a69c, Flat)], 0x8f8c83, 4., 0., 0.1)),
        ("greenMesh", section(&[(2.3, 0x588369, Mesh)], 0x466750, 2.5, 0., 0.28)),
        // Bright green fence towards Seodongtan, t-geiZME6lo 162-201 s. The arms of its
        // posts lean away from the track with the net on them. Sizes are estimates.
        ("armMesh", section(&[(1.9, 0x68a673, Mesh), (2.3, 0x68a673, Mesh)], 0x86cf62, 2.5, -0.3, 0.28)),
        // Gyeongchun Line east of Sinnae, xd6NO3G6Lh8. Heights are scaled from the
        // horizon in the front window: by the 1.435 m gauge the eye is 2.45 m up and
        // the near wall 3 m to the side. Panes come out 2 m by 1 m.
        ("pipeRail", section(&[(1.18, 0xb4bcbd, Rails)], 0x9ba4a5, 2., 0., 0.06)),
        // These two draw their own bars, in `barred_railing.rs` and `cross_railing.rs`.
        ("barRail", section(&[(1.17, 0x93a59e, Rails)], 0x93a59e, 2., 0., 0.06)),
        ("crossRail", section(&[(1.12, 0x2c2d2e, Rails)], 0x2c2d2e, 2., 0., 0.06)),
        ("waveRail", section(&[(0.24, 0xdcdcd4, Slab)], 0xdcdcd4, 4., 0., 0.1)),
        ("balustrade", section(&[(0.18, 0xd9d6c9, Slab), (1.02, 0xe3e0d4, Vertical), (1.2, 0xe8e6db, Slab)], 0xd9d6c9, 2.5, 0., 0.06)),
        // Chuncheon to past Namchuncheon, both sides alike: a low concrete kerb, then
        // clear panes between posts every 2 m, a rail at a third of their height and
        // a short pane that leans in. Scaled from the gauge at 225 s.
        ("railGlass", section(&[(0.78, 0xd6d7cc, Slab), (1.36, 0x9aa4a5, Glass), (2.5, 0x9aa4a5, Glass), (3.02, 0xa9b3b3, Glass)], 0xa3a7a5, 2., 0.42, 0.)),
        // Slotted sheets on a plain grey foot: two of pale blue, a narrow green one and
        // a green one that leans in above the driver's eye (303, 309, 327 s).
        ("blueCurl", section(&[(0.8, 0x9c9ca6, Vertical), (1.95, 0x82b2da, Flat), (2.6, 0x93b793, Flat), (3.35, 0x5c8f7e, Flat)], 0x5d6d70, 2., 0.6, 0.)),
        ("blueBand", section(&[(1.25, 0x7fa6e0, Vertical), (2.5, 0xa9ccf0, Vertical), (3.15, 0xb0dcd6, Vertical)], 0x8b98a0, 2., 0.3, 0.28)),
        ("mintGlass", section(&[(1.3, 0x74bd8a, Vertical), (2.25, 0xb2bcb8, Glass), (3.2, 0xb2bcb8, Glass)], 0xa3aaa7, 2., 0.3, 0.28)),
        ("capGlass", section(&[(1.35, 0x4f8b66, Vertical), (2.15, 0xaab5b2, Glass), (2.65, 0x7fa38c, Vertical)], 0x8e9893, 2., 0.5, 0.28)),
        // A taller cap on two courses past Geumgok (2211 s), and a waist-high pane on
        // green sheets by the river south of Cheongpyeong (1434 s).
        ("bowGlass", section(&[(1., 0x4f8b66, Vertical), (2., 0xaab5b2, Glass), (3.1, 0x7c9c86, Vertical)], 0x8e9893, 2., 0.4, 0.28)),
        ("greenGlass", section(&[(1.08, 0x4d7f5c, Vertical), (2., 0xb2bcb8, Glass)], 0x8d9594, 2., 0., 0.28)),
        ("frostRail", section(&[(0.5, 0x9b988d, Slab), (1.1, 0xc9d0d1, Glass), (1.95, 0xc9d0d1, Glass)], 0x8d9594, 2., 0., 0.06)),
        ("frameGlass", section(&[(0.4, 0x6f716c, Slab), (1.3, 0x9fa8a8, Rails), (2.2, 0xa7b4b6, Glass), (3.35, 0xa7b4b6, Glass)], 0x949d9f, 2.5, 0.4, 0.28)),
        ("tanGlass", section(&[(1.65, 0xd8d5c9, Vertical), (2.5, 0xa7987c, Smoke)], 0x8c8b86, 2., 0., 0.28)),
        ("greenRail", section(&[(1.5, 0x319a69, Rails), (2.75, 0xb3c2bd, Glass)], 0x8fa79b, 2.5, 0., 0.06)),
        ("limeGreen", section(&[(1.2, 0x46a58a, Vertical), (2.1, 0x9cc45a, Vertical)], 0x7f9b7a, 2., 0., 0.28)),
        ("limeGlass", section(&[(1.05, 0x5fa57f, Vertical), (2.05, 0xa6b3b1, Glass), (3.2, 0xaac861, Vertical)], 0x7e9b80, 2., 0., 0.28)),
        ("limeTeal", section(&[(1.7, 0xb4d49a, Vertical), (3.05, 0xd0d860, Vertical), (4.4, 0xa9d6ba, Vertical), (5.2, 0x8fcac4, Vertical)], 0x8aa79a, 2., 0.4, 0.28)),
        ("limeTall", section(&[(0.9, 0x4f8fc9, Vertical), (1.9, 0x6f9868, Vertical), (3.7, 0xa0b98c, Vertical), (4.5, 0xadc29b, Vertical)], 0x7f8f78, 2., 0.4, 0.28)),
        ("tealGlass", section(&[(2., 0x6f9f4c, Vertical), (3., 0x62c0bf, Glass), (4., 0x62c0bf, Glass)], 0x4f6b66, 2., 0., 0.28)),
        ("tealLime", section(&[(0.9, 0x4d8a62, Vertical), (2., 0xbac95f, Vertical), (3., 0x5fa79f, Glass), (4., 0x5fa79f, Glass)], 0x57736c, 2., 0., 0.28)),
        ("blueGreen", section(&[(0.9, 0x4f82b6, Vertical), (1.9, 0x5c9868, Vertical), (3.2, 0xa3b4ab, Vertical)], 0x74827e, 2., 0.36, 0.28)),
        ("bandLow", section(&[(0.9, 0x3f84d2, Flat), (1.65, 0x5cab74, Flat), (2.45, 0x7fb8bc, Flat)], 0x71807c, 2., 0., 0.28)),
        ("meadowTall", section(&[(1.35, 0x74a878, Vertical), (2.25, 0xa9b3b2, Glass), (3.1, 0xa9b3b2, Glass), (4.2, 0xa6b6a3, Vertical)], 0x7b8a80, 2., 0.45, 0.28)),
        ("louverMesh", section(&[(2.5, 0x74777b, Vertical), (3.25, 0x74777b, Mesh)], 0x606367, 2., 0., 0.28)),
        ("ribWall", section(&[(2., 0x9b958a, Vertical), (2.55, 0x9b958a, Vertical)], 0x86817a, 2., 0.28, 0.28)),
        // The same ribs on a retaining wall beyond the siding between Cheongnyangni and
        // Hoegi (xd6NO3G6Lh8 3156, 3174 s). Height and distance are judged by eye.
        ("cutRib", Section { setback: 7.6, ..section(&[(3.9, 0xa8a194, Slab), (5.9, 0x9b958a, Vertical)], 0x86817a, 2., 0., 0.28) }),
        // Between Hoegi and the first road bridge towards Cheongnyangni: the same ribs on a high
        // stained wall right beside the track, and past the bridge a low wall under a bank grown
        // over (xd6NO3G6Lh8 3129-3138 and 3144-3147 s). Heights by the portals of the masts, est.
        ("tallRib", section(&[(3.5, 0xa8a194, Slab), (7., 0x9b958a, Vertical)], 0x86817a, 2., 0., 0.28)),
        ("ivyCut", section(&[(2.4, 0x9c9588, Slab), (6.4, 0xffffff, Creeper)], 0x4d5a3c, 5., 0., 0.28)),
        // West of the bore between Sinnae and Mangu, behind a strip of grass (xd6NO3G6Lh8 2757-2802 s):
        // a retaining wall stained below, then pale green sheets under a green cap, then two green
        // bands, the darker one below, and two rows of panes on
        // concrete. Heights by the portals of the masts and the horizon, est. The real ones stand
        // a metre or two farther out, where the map has a lane.
        ("stainWall", Section { setback: 4.6, ..section(&[(2., 0x9a9488, Slab), (4.1, 0xc6bdab, Slab)], 0xb5ad9d, 6., 0., 0.) }),
        ("paleTall", Section { setback: 4.6, ..section(&[(6.1, 0xbace9d, Vertical), (6.6, 0x6f9c78, Flat)], 0x5f7f62, 2.5, 0., 0.28) }),
        // Nearer to Mangu the same sheets stand on a ribbed concrete foot (2790 s).
        ("palePier", Section { setback: 4.6, ..section(&[(1.7, 0xa99f90, Slab), (6.1, 0xc3cb8e, Vertical), (6.6, 0x8fae95, Flat)], 0x5f7f62, 2.5, 0., 0.) }),
        ("greenPier", Section { setback: 4.6, ..section(&[(2.3, 0xc9c1b0, Slab), (3.4, 0x2f9468, Flat), (4.6, 0x57a567, Flat), (5.7, 0xabb8b6, Glass), (6.8, 0xabb8b6, Glass)], 0xb9c0bd, 2.5, 0., 0.) }),
        // Pale sheets a metre high with grey ones among them, outside the tracks north of
        // Sungkyunkwan University (2535, by night). Bays and height by the gauge of the rails.
        ("patchTall", Section { setback: 5.2, ..section(&[(1.1, 0xd8d2c0, Vertical), (2.2, 0xd8d2c0, Vertical), (3.3, 0xd8d2c0, Vertical), (4.4, 0xd8d2c0, Vertical)], 0xa9a59a, 4., 0., 0.) }),
        // Beside Line 1 (`line1_lineside.rs`): pale blue folds with a dark cap on concrete at
        // Namyeong (19243), and dark ribs east of Singil, first with a screen above (47535).
        ("louvreCap", section(&[(1.35, 0xb9b8bd, Slab), (4.55, 0xb4c4d2, Flat), (4.9, 0x77757d, Flat)], 0x8794a0, 2.5, 0., -0.2)),
        ("twoTier", section(&[(2.2, 0x4d4a48, Vertical), (4.35, 0xa4a8ab, Vertical)], 0x5f666c, 2., 0., -0.4)),
        ("darkRib", section(&[(2.2, 0x4d4a48, Vertical)], 0x4a4a4b, 2., 0., -0.4)),
        // Dark ribbed boards between pale posts on a concrete foot, before the bore to Jamsil
        // (8NF0WlOcXkQ 2430-2439 s, gPu-4oOsXZc 3522-3525 s). Heights are estimates.
        ("darkPanel", section(&[(0.9, 0x9d978b, Slab), (4.2, 0x5a5754, Vertical)], 0xc4c1ba, 2., 0., -0.4)),
        // Grey sheets on pale concrete at the edge of the yard west of Mangu (xd6NO3G6Lh8
        // 2862-2871 s), and turquoise boards under a white railing before them (2850-2856 s). All of
        // the sheets lie above the eye of the driver. The rest of their height is an estimate.
        ("yardFence", section(&[(2.7, 0xcbbfa8, Slab), (5.4, 0x969c9b, Vertical)], 0x7f8583, 2., 0., 0.)),
        ("yardMint", section(&[(2.4, 0xcbbfa8, Slab), (4.4, 0x4fb9a0, Flat), (5.6, 0xdfe2de, Rails)], 0xdfe2de, 2., 0., 0.)),
        ("ribBeige", section(&[(2., 0xcabba3, Vertical), (2.55, 0xcabba3, Vertical)], 0x8d857a, 2., 0.28, 0.28)),
        // Sindorim towards Daebang, left side. 꼴은 추정(`noise_w4.rs`): blue
        // sheets under pale ones, a coped concrete wall, a low green fence with a
        // thick grey rail, and green panels crossed by a paler band.
        ("bluePale", section(&[(1.9, 0x5f7f9f, Flat), (4.3, 0xa3b0bd, Flat)], 0x8d979e, 3., 0., 0.28)),
        // Low slotted boards under clear panes at Wollong, mint panes on the viaduct
        // at Obin, and green boards on the retaining wall of Jipyeong.
        // Beyond the siding.
        ("mintSlots", Section { setback: 6.9, ..section(&[(1.2, 0x9fd0b8, Flat), (1.95, 0xb9c3c4, Glass)], 0x8a8f8e, 4., 0., 0.15) }),
        // Green net at the foot of a bank (`far_fence.rs`).
        ("farFence", Section { setback: 6.6, ..section(&[(1.6, 0x5f8068, Mesh)], 0x70876f, 2.5, 0., -0.42) }),
        // Cast retaining wall below a hill, with a beige railing on top, behind the masts north
        // of the tracks at Oido (26463, 28901). Height against the train, distance est.
        ("hillWall", Section { setback: 5.6, ..section(&[(3.1, 0xb9b2a2, Slab), (4.2, 0xb3a68c, Pickets)], 0xb3a68c, 5., 0., 0.28) }),
        // Top of the wall above the lane beside Yeongjong, with a grey railing (44509), est.
        ("railWall", section(&[(0.7, 0xb5b1a6, Slab), (1.8, 0x9ca3a3, Pickets)], 0x9ca3a3, 4., 0., 0.28)),
        // Pale concrete posts with grey green netting, their heads bent in, on the ground beside
        // the ballast: past the tunnel before Icheon (y1SC3C0GhiI 2007 s) and at a wood past
        // Bubal (2541 s). Sizes and distance are estimates.
        ("postFence", Section { setback: 5., ..section(&[(1.5, 0x93a69e, Mesh), (1.9, 0x93a69e, Mesh)], 0xcfcdc3, 3., 0.28, -0.42) }),
        // Netting between grey posts with a rail halfway up, on a low kerb: before the tunnel
        // past Gyeonggi Gwangju (861 s) and past Sejongdaewangneung (2793-2805 s), est.
        // Behind the mast at the hood too, which stands 0.8 m farther out than the others.
        ("bankNet", Section { setback: 3.9, parapet: Some(0xb9b3a5), ..section(&[(1.3, 0x8d9896, Mesh), (2.3, 0x8d9896, Mesh)], 0xaeb5b6, 3., 0., 0.35) }),
        // Grey wire below one pale tube beside a tunnel mouth (xd6NO3G6Lh8 1287 s), est.
        ("paleNet", section(&[(1.35, 0x969c9c, Mesh)], 0xb9bebc, 2.5, 0., -0.42)),
        // Low green boards with pale bars on top, across a strip of bare ground at Sangcheon
        // (xd6NO3G6Lh8 1233 s), est.
        ("fieldWall", Section { setback: 7.2, ..section(&[(0.95, 0x7fae90, Flat), (1.5, 0xc3cbc6, Pickets)], 0xaab5ae, 3., 0., 0.) }),
        // Four tiers of ribbed grey sheets between flat posts, on the wall of the ramp
        // before Sinnae (JQwcbkAgwAA 30-81 s, 56097-56107). Sizes by the usual two metre
        // bays, est.
        ("tierPanel", section(&[(0.6, 0xaca79c, Vertical), (1.1, 0xaca79c, Vertical), (1.6, 0xaca79c, Vertical), (2.1, 0xaca79c, Vertical)], 0x979b96, 2., 0., 0.1)),
        // The blue walls at both ends of Onyangoncheon (`acoustic_wall.rs`).
        ("blueFold", Section { setback: 3.5, ..section(&[(0.28, 0xb5b1a6, Slab), (1.44, 0x7f9fc0, Flat), (2.49, 0xbec4c4, Glass), (3.19, 0x5f86b0, Flat)], 0x5c636b, 3., 0., -1.2) }),
        // Both sides of the line west of Bugae (45580, 45581). Heights by the eye of the
        // photographer, some 0.5 m, est.
        ("brownHead", section(&[(2.4, 0x857b6f, Vertical), (4.5, 0x857b6f, Vertical), (4.75, 0x4b6a5c, Flat)], 0x6f6a62, 2., 0., 0.28)),
        ("paleHead", section(&[(1.7, 0xb3b4ae, Vertical), (2.7, 0xc6c3ae, Pane), (4.5, 0xc8cbc8, Pane), (4.75, 0x4f9a7c, Flat)], 0x87918f, 2., 0., 0.28)),
        // Upright boards with a green band and a head that leans in, on a low kerb: both sides
        // north of Bosan (19542). Sizes by the gauge of the rails.
        ("curlBoards", section(&[(0.6, 0xb7ab93, Vertical), (1.25, 0xa9bd84, Vertical), (2., 0xc4b698, Vertical), (2.6, 0xb3a17c, Vertical)], 0x8f8a7c, 2.5, 0.35, 0.2)),
        // Slotted sheets on a wall of rough stones, the head leaning in: west of Onsu (25650).
        // Sizes by the height of the train. `acoustic_wall.rs` has its stones.
        ("stoneSlots", section(&[(1.5, 0x9a958b, Slab), (2.35, 0xb9b1a5, Vertical), (3.2, 0xb9b1a5, Vertical), (3.55, 0xb9b1a5, Vertical)], 0x9aa0a3, 3., 0.2, 0.)),
        // Grey sheets on the high concrete foot of the slope, east of Dowon (25512, 18747 and
        // 24542). The top by the height of a train, the foot and the distance est. The real foot
        // slopes back.
        ("slopeSheets", Section { setback: 4.4, ..section(&[(3.4, 0x8f877b, Slab), (5.7, 0xb6b7b4, Vertical)], 0x7d8080, 3., 0., 0.) }),
        // Retaining wall past Yongsan behind a strip of grass, with a wire fence on top: creeper
        // over all of it, over its lower half, or none (Xh5pBU8MKYw 95 s). Sizes by the eye of
        // the camera, est.
        ("patchIvy", Section { setback: 5.8, ..section(&[(5.2, 0xffffff, Creeper), (6.3, 0x7f8a82, Mesh)], 0x6d756e, 5., 0., 0.) }),
        ("patchHalf", Section { setback: 5.8, ..section(&[(2.9, 0xffffff, Creeper), (5.2, 0xa9a698, Slab), (6.3, 0x7f8a82, Mesh)], 0x6d756e, 5., 0., 0.) }),
        ("patchBare", Section { setback: 5.8, ..section(&[(5.2, 0xa9a698, Slab), (6.3, 0x7f8a82, Mesh)], 0x6d756e, 5., 0., 0.) }),
        // Beyond the road beside the line at Ichon: pale ribs under a brown band west of the
        // platforms (Xh5pBU8MKYw 140-150 s), white boards in two tiers east of them (220 s).
        // Distance and heights are estimates.
        ("roadScreen", Section { setback: 13.5, ..section(&[(3.9, 0xccd6cb, Vertical), (5.2, 0x8f866f, Smoke)], 0x8a8f86, 2.5, 0., 0.) }),
        ("roadWhite", Section { setback: 13.5, ..section(&[(2.9, 0xdfe2dd, Vertical), (5.6, 0xdfe2dd, Vertical)], 0x8a8f90, 2.5, 0., 0.) }),
        // Plain stained wall under the riverside road before Hannam, behind some 5 m of grass
        // (Xh5pBU8MKYw 450, 455 s). Height by the cars on it, est.
        ("roadHold", Section { setback: 7.4, ..section(&[(3.6, 0x8f8b84, Slab)], 0x7f7b74, 10., 0., 0.) }),
        // Boards painted in level bands of teal, green, blue and white, where the creeper ends
        // (235 s). Heights are estimates.
        ("paintBands", Section { setback: 7.2, ..section(&[(1.3, 0x7cb8ae, Flat), (2.2, 0x68ae8c, Flat), (3.2, 0x6f98cc, Flat), (4.4, 0xd5dedd, Flat)], 0x9aa19f, 2.5, 0., 0.) }),
        ("mintPanes", section(&[(0.95, 0x9cc7b4, Flat), (2.05, 0x8fcdb8, Glass), (3.1, 0x8fcdb8, Glass)], 0x9fb9ae, 2., 0., 0.28)),
        ("greenHead", section(&[(1.3, 0x46ad58, Flat), (2.15, 0xc5cdd0, Glass), (2.85, 0xc5cdd0, Glass), (3.07, 0x5bbd5a, Flat)], 0x9aa3a5, 2.5, 0., 0.15)),
        ("copedWall", section(&[(2.5, 0xdcdad2, Slab)], 0xb9b6ac, 8., 0., 0.28)),
        ("fenceRail", section(&[(0.92, 0x35895f, Flat), (1.12, 0x9da5a6, Flat)], 0x8b9392, 2., 0., -0.2)),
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
    // The two trains of the branch stop at opposite ends of the station. The tables count from
    // the stop of those down the line.
    if !WEB_LOOK && c.line.code == "K2S" && p.stop.code == "211" {
        return super::seongsu::branch_stop(c, p.d);
    }
    // Here either train begins or ends at its own end of the platforms, up to 250 m apart.
    let ends = !WEB_LOOK && matches!((&*c.line.code, &*p.stop.name), ("K1", "인천") | ("K1S", "신창") | ("K1D", "의정부"));
    if !c.closed_circuit() && !ends || p.index != 0 && p.index != c.stations.len() - 1 {
        return p.d;
    }
    let f = c.frame(p.d);
    p.d + (p.stop.x - f.x) * f.dx + (p.stop.y - f.z) * f.dz
}

// Work in station pairs on the actual directional path: K2 rotates at the
// chosen departure, and the two tracks don't have identical chainages.
pub fn noise_runs(c: &Course, legacy: &dyn Fn(&str, &str) -> &'static [Run]) -> Vec<NoiseRun> {
    c.memo.get(|| Cache(find(c, legacy, !WEB_LOOK))).0.clone()
}
pub(super) fn find(c: &Course, legacy: &dyn Fn(&str, &str) -> &'static [Run], corrected: bool) -> Vec<NoiseRun> {
    let key = c.line.code.as_str();
    let mut rows: Vec<&NoiseRow> =
        noise_w1::ROWS.iter().chain(noise_w2::ROWS).chain(noise_w3::ROWS).chain(noise_w4::ROWS).chain(noise_w5::RIVERSIDE).chain(noise_w5::APPROACH).chain(noise_w5::VIADUCT).chain(noise_w5::STATIONS).chain(&*noise_w5::SHARED).filter(|r| r.0 == key || r.0 == "Kf" && key == "KfG" || r.0 == "Kc" && matches!(key, "KcS" | "KcN")).collect();
    // An interval that was seen again replaces its rows.
    let again: Vec<&NoiseRow> = super::noise_metro::rows().iter().filter(|r| r.0 == key).collect();
    rows.retain(|r| !again.iter().any(|m| m.1 == r.1 && m.2 == r.2));
    rows.extend(again);
    let mut cuts: Vec<[f64; 2]> = if key.starts_with("Kf") { vec![] } else { spans(c).iter().map(|s| [s.a, s.b]).collect() };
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
            if corrected {
                runs = super::noise_again::again(key, from, to, runs);
            }
            for (start, end, side, style) in runs {
                let [x, y] = [a, b].map(|p| super::noise_again::middle(c, p).unwrap_or_else(|| centre(c, p)));
                let at = |f: f64| x + (y - x) * f;
                let first = js::max(p.d, js::min(x, y)) + p.half + 6.;
                let last = js::min(q.d, js::max(x, y)) - q.half - 6.;
                let (lo, hi) = if dir > 0. { (start, end) } else { (end, start) };
                let [lo, hi] = super::noise_again::placed(c, from, style, [start, end], &at).unwrap_or([at(lo), at(hi)]);
                let mut pieces = vec![[js::max(first, lo), js::min(last, hi)]];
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
    if corrected {
        result.extend(super::noise_again::pinned(c));
    }
    result
}
