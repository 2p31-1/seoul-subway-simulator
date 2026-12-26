//! Larger fittings of station squares, drawn after photographs of them: roofs
//! over bicycles, a town map in one piece, a long low wall of pictures, a low
//! wooden trough and a booth. Metres. Sizes were scaled from
//! bicycles, boards and doors in the pictures, so they are estimates. The
//! maps and pictures are plain fields of colour, without lettering, badges or
//! the outline of a real place. p is on the ground and +Z is the front.
use super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made};
use super::street_kr::mesh_of;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    /// One bay of a dark, nearly flat roof. Bays meet at half a post.
    Roof,
    /// A town map in a slab with a blue edge.
    Map,
    /// A long pink wall with pictures in front and a map behind.
    Wall,
    /// A low box of dark boards with shrubs.
    Trough,
    /// One bay of a green roof on steel loops, with a pale board on its front.
    Hood,
    /// The dark band, the discs and the feet of a bay of the plain green roof.
    Band,
    /// A closed blue booth with two glass doors. The panes are the caller's.
    Cabin,
}
use Stand::*;

impl Stand {
    pub const ALL: [Self; 7] = [Roof, Map, Wall, Trough, Hood, Band, Cabin];
    /// Half the width and half the depth on the ground.
    pub fn half(self) -> [f64; 2] {
        match self {
            Roof | Hood | Band => [1.85, 1.],
            Map => [0.95, 0.27],
            Wall => [2.12, 0.18],
            Trough => [0.82, 0.42],
            Cabin => [0.95, 0.7],
        }
    }
}

/// How far the feet go on below the ground, for squares that slope.
pub const FOOT: f64 = 0.3;

pub fn mesh(stand: Stand, lod: Lod) -> Arc<Made> {
    match stand {
        Roof => mesh_of("square dark roof", lod, roof),
        Map => mesh_of("square slab map", lod, map),
        Wall => mesh_of("square picture wall", lod, wall),
        Trough => mesh_of("square trough", lod, trough),
        Hood => mesh_of("square hooded roof", lod, hood),
        Band => mesh_of("square roof band", lod, band),
        Cabin => mesh_of("square cabin", lod, cabin),
    }
}

/// The inside of `Cabin`, for the finishes that stay dry.
pub fn inside(lod: Lod) -> Arc<Made> {
    mesh_of("inside of the square cabin", lod, machines)
}

/// Counter-clockwise from +Z, `w` by `h` about (0, y), with round corners.
fn rounded(y: f64, w: f64, h: f64, r: f64, near: bool) -> Vec<[f64; 2]> {
    let n = if near { 5 } else { 2 };
    let corners = [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)];
    let arc = |(i, (x, z)): (usize, (f64, f64))| {
        (0..=n).map(move |k| {
            let (s, c) = js::sin_cos(js::PI / 2. * (i as f64 + f64::from(k) / f64::from(n)));
            [x * (w / 2. - r) + r * c, y + z * (h / 2. - r) + r * s]
        })
    };
    corners.into_iter().enumerate().flat_map(arc).collect()
}

/// Broad flat posts behind the wheels, a band between them and grey panes on
/// joists, a little higher at the front. 2.3 m high, est. (#34424, #53699).
fn roof(f: &mut Form, near: bool) {
    let (steel, pane) = (0x26282a, 0x6c7173);
    let half = Roof.half()[0] - 0.002;
    // Underside of the panes.
    let up = |z: f64| 2.14 + 0.09 * z;
    for s in [-1., 1.] {
        let top = up(-0.98);
        f.block(MATTE, steel, [s * (half - 0.07), (top - FOOT) / 2., -0.8], [0.14, top + FOOT, 0.36], 0.);
    }
    f.block(MATTE, steel, [0., 1.2, -0.92], [2. * half - 0.28, 0.3, 0.04], 0.);
    // A sheet or a bar that follows the slope of the roof.
    let mut bar = |tint: u32, [x0, x1]: [f64; 2], [z0, z1]: [f64; 2], [low, high]: [f64; 2]| {
        let slope = |[x, y, z]: [f64; 3]| [x, y + up(z), z];
        f.moved(slope, |f| {
            let size = [x1 - x0, high - low, z1 - z0];
            f.block(MATTE, tint, [(x0 + x1) / 2., (low + high) / 2., (z0 + z1) / 2.], size, 0.);
        });
    };
    bar(pane, [-half, half], [-0.95, 0.95], [0., 0.02]);
    for z in [-0.97, 0.97] {
        bar(steel, [-half, half], [z - 0.02, z + 0.02], [-0.07, 0.04]);
    }
    let joists = if near { 7 } else { 3 };
    for i in 0..joists {
        let x = (f64::from(i) / f64::from(joists - 1) * 2. - 1.) * (half - 0.03);
        bar(steel, [x - 0.025, x + 0.025], [-0.95, 0.95], [-0.05, 0.]);
    }
    if near {
        // Battens over the panes.
        for z in [-0.48, 0., 0.48] {
            bar(steel, [-half, half], [z - 0.015, z + 0.015], [0.02, 0.032]);
        }
        for s in [-1., 1.] {
            f.block(METAL, 0x7f8588, [s * (half - 0.07), 0.01, -0.8], [0.14, 0.02, 0.38], 0.);
        }
    }
}

/// 1.5 m wide and 2.7 m high on a plinth, est. (#19789).
fn map(f: &mut Form, near: bool) {
    let (blue, navy) = (0x1f6fc0, 0x1d2937);
    f.block(MATTE, 0x34393d, [0., 0.06 - FOOT / 2., 0.], [1.88, 0.12 + FOOT, 0.52], if near { 0.012 } else { 0. });
    let mid = 1.42;
    f.slab(GLOSSY, blue, &rounded(mid, 1.5, 2.6, 0.13, near), 0.12, 0.24);
    // The dark face stands proud on both sides, so the blue is an edge.
    f.slab(GLOSSY, navy, &rounded(mid, 1.4, 2.5, 0.09, near), 0.13, 0.26);
    f.slab(GLOSSY, 0x3f8ad0, &rounded(1.5, 1.2, 1.52, 0.09, near), 0.14, 0.02);
    f.slab(GLOSSY, 0xe4e9e6, &rounded(1.5, 1.14, 1.46, 0.07, near), 0.15, 0.02);
    let fields = [
        (-0.2, 1.82, 0.52, 0.5, 0xb5d3a3),
        (0.12, 1.38, 0.62, 0.44, 0xc6dcb2),
        (-0.26, 1.2, 0.36, 0.3, 0xd9e3b9),
        (0.02, 1.6, 0.94, 0.03, 0x86b4d0),
        (0.04, 1.5, 0.026, 1.1, 0xe9b45a),
        (0.42, 1.98, 0.2, 0.3, 0xbfc9cf),
        (-0.3, 0.86, 0.4, 0.09, 0xaebbc6),
        (0.2, 0.86, 0.44, 0.09, 0xc3ccd2),
        (0.1, 1.42, 0.05, 0.05, 0xc23b33),
    ];
    for (i, &(x, y, w, h, tint)) in fields[..if near { fields.len() } else { 3 }].iter().enumerate() {
        // Later fields lie over earlier ones.
        let front = 0.155 + 0.0025 * i as f64;
        f.block(GLOSSY, tint, [x, y, (0.148 + front) / 2.], [w, h, front - 0.148], 0.);
    }
}

/// How far the long wall goes on below the ground.
pub const WALL_FOOT: f64 = 0.45;
/// 4.2 m long, est., since no picture shows its left end, and 1.85 m high.
/// Pictures look at the road (#44505), a blue map at the door (#44507).
fn wall(f: &mut Form, near: bool) {
    let (pink, cap, dark) = (0xd9567c, 0xc5405f, 0x2a2b2f);
    let edge = if near { 0.01 } else { 0. };
    f.block(MATTE, pink, [0., 0.9 - WALL_FOOT / 2., 0.], [4.16, 1.8 + WALL_FOOT, 0.26], edge);
    f.block(MATTE, cap, [0., 1.81, 0.], [4.22, 0.08, 0.32], edge);
    f.block(GLOSSY, dark, [0., 1.16, 0.131], [3.8, 0.94, 0.012], 0.);
    // Each picture is a sky over land or water.
    let pictures = [
        (0x9fc0d8, 0x55704a),
        (0xe0a45a, 0x5c4a3a),
        (0x86b7dc, 0xc08a72),
        (0x6d9ccc, 0x2f4d63),
        (0xd8c7a0, 0x6f8a58),
        (0xa9c9dd, 0x3e6c80),
    ];
    for (i, &(sky, land)) in pictures.iter().enumerate() {
        let x = -1.55 + 0.62 * i as f64;
        let y = 1.16 + if i % 2 == 0 { 0.12 } else { -0.1 };
        f.block(GLOSSY, sky, [x, y + 0.08, 0.14], [0.54, 0.28, 0.01], 0.);
        f.block(GLOSSY, land, [x, y - 0.14, 0.14], [0.54, 0.16, 0.01], 0.);
        if near {
            // The white margin below a picture.
            f.block(GLOSSY, 0xb9babb, [x, y - 0.255, 0.139], [0.34, 0.02, 0.008], 0.);
        }
    }
    f.block(GLOSSY, dark, [0., 1.07, -0.131], [3.8, 1.2, 0.012], 0.);
    f.block(GLOSSY, 0x2f79b5, [0., 1.07, -0.14], [3.66, 1.06, 0.012], 0.);
    let islands = [
        (-1.2, 1.2, 0.7, 0.3, 0x6b9c8c),
        (-0.35, 1.3, 0.5, 0.36, 0x5b8f94),
        (0.5, 1.12, 0.8, 0.26, 0x78a68a),
        (1.3, 1.32, 0.46, 0.22, 0x5f979a),
        (-0.8, 0.82, 0.44, 0.16, 0x74a093),
        (1.1, 0.8, 0.6, 0.14, 0x9fc3d6),
        (0.1, 0.74, 0.5, 0.05, 0xc3d6e0),
    ];
    for &(x, y, w, h, tint) in &islands[..if near { islands.len() } else { 4 }] {
        f.block(GLOSSY, tint, [x, y, -0.148], [w, h, 0.008], 0.);
    }
}

/// 1.6 by 0.8 m and 0.7 m high, est.: three dark boards a side between steel
/// corners (#46487, #19776).
fn trough(f: &mut Form, near: bool) {
    let (wood, steel) = (0x6b3a2c, 0x2b2c2e);
    f.block(MATTE, 0x3a241d, [0., 0.33 - FOOT / 2., 0.], [1.52, 0.66 + FOOT, 0.72], 0.);
    for i in 0..3 {
        let y = 0.145 + f64::from(i) * 0.22;
        f.block(MATTE, wood, [0., y, 0.], [1.57, 0.205, 0.77], if near { 0.008 } else { 0. });
    }
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        f.block(MATTE, steel, [x * 0.77, 0.35 - FOOT / 2., z * 0.37], [0.07, 0.7 + FOOT, 0.07], 0.);
    }
    for s in [-1., 1.] {
        f.block(MATTE, steel, [0., 0.69, s * 0.385], [1.47, 0.02, 0.03], 0.);
    }
    f.block(MATTE, 0x4d4034, [0., 0.665, 0.], [1.5, 0.03, 0.7], 0.);
    // Three low shrubs that have grown together.
    let sides = if near { 9 } else { 6 };
    for (k, (x, r, h)) in [(-0.44, 0.29, 0.42), (0.04, 0.32, 0.55), (0.46, 0.27, 0.38)].into_iter().enumerate() {
        let leaf = [0x4a6632, 0x3f5b2e, 0x56713a][k];
        let side = [(0.6, 0.), (0.95, 0.3), (0.9, 0.6), (0.5, 0.9), (0., 1.)].map(|(a, b)| (a * r, b * h));
        f.turned(MATTE, leaf, [x, 0.67, 0.], &side, sides);
        for i in 0..if near { 22 } else { 0 } {
            // Tufts break the outline. A spiral spreads them evenly.
            let t = (f64::from(i) + 0.5) / 22.;
            let (s, c) = js::sin_cos(f64::from(i) * 2.4 + k as f64);
            let out = r * 0.86 * js::sqrt(1. - t * t);
            let tint = [0x5f7c3e, 0x486331, 0x6b8746][i as usize % 3];
            let tuft = [(0.055, 0.), (0.04, 0.05), (0., 0.12)];
            f.turned(MATTE, tint, [x + s * out, 0.69 + (h - 0.06) * t, c * out], &tuft, 4);
        }
    }
}
/// Steel loops that lean out over the wheels, green panes on them and a pale
/// sloping board along the front, left blank. 2.3 m high, est. (#19726,
/// #19727, #27032).
fn hood(f: &mut Form, near: bool) {
    let steel = 0xa9afb1;
    // Up the post at the back, over the top, round the front and back down.
    let side = [
        (-0.9, -FOOT),
        (-0.9, 1.85),
        (-0.82, 2.06),
        (-0.62, 2.18),
        (0.4, 2.23),
        (0.66, 2.13),
        (0.8, 1.94),
        (0.8, 1.74),
        (0.66, 1.56),
        (-0.25, 1.22),
        (-0.88, 0.95),
    ];
    let half = Hood.half()[0] - 0.01;
    for x in [-half + 0.05, half - 0.05] {
        let path = side.map(|(z, y)| [x, y, z]);
        f.tube(METAL, steel, &path, [0.04; 2], if near { 10 } else { 4 });
    }
    f.rod(METAL, steel, [-half, 1.5, -0.88], [half, 1.5, -0.88], 0.022, if near { 8 } else { 3 });
    let sheet = [(-0.93, 1.96), (-0.66, 2.24), (0.05, 2.29), (0.62, 2.29)];
    for pair in sheet.windows(2) {
        let [(z, y), (w, h)] = [pair[0], pair[1]];
        let corners = |up: f64| [[-half, y + up, z], [half, y + up, z], [half, h + up, w], [-half, h + up, w]];
        let [a, b, c, d] = corners(0.);
        f.quad(GLOSSY, 0x2f8a6a, [d, c, b, a]);
        let [a, b, c, d] = corners(-0.008);
        f.quad(GLOSSY, 0x246b54, [a, b, c, d]);
    }
    // The board leans back. Its frame shows above and below.
    let (s, c) = (0.632, 0.775);
    f.moved(
        |[x, y, z]| [x, 2.11 + y * c + z * s, 0.78 - y * s + z * c],
        |f| {
            f.block(GLOSSY, 0xdadfe0, [0., 0., 0.], [2. * half, 0.42, 0.024], 0.);
            for y in [-0.225, 0.225] {
                f.block(METAL, steel, [0., y, 0.], [2. * half, 0.03, 0.04], 0.);
            }
        },
    );
}

/// What the roof of `placing::forecourt` lacks beside a street (#34348): a
/// dark band behind the cycles, a disc at the head of each post and a foot
/// that runs out over the ground. The band is left blank.
fn band(f: &mut Form, near: bool) {
    let steel = 0xb9bfc1;
    f.block(GLOSSY, 0x1d3a2d, [0., 1.24, -0.85], [3.32, 0.27, 0.05], 0.);
    let sides = if near { 16 } else { 8 };
    for x in [-1.7, 1.7] {
        f.rod(METAL, steel, [x - 0.03, 1.5, -0.755], [x + 0.03, 1.5, -0.755], 0.17, sides);
        f.rod(GLOSSY, 0xe3e6e4, [x - 0.036, 1.5, -0.755], [x + 0.036, 1.5, -0.755], 0.135, sides);
        let foot = [[x, 0.16, -0.9], [x, 0.06, -0.84], [x, 0.03, -0.7], [x, 0.03, 0.35]];
        f.tube(METAL, steel, &foot, [0.032; 2], if near { 8 } else { 4 });
    }
}

/// 1.8 m wide, 1.3 m deep and 2.4 m high, est. (#46570). The board over the
/// doors is left blank.
fn cabin(f: &mut Form, near: bool) {
    let (blue, side) = (0x4a8cc4, 0x8f9fb4);
    let edge = if near { 0.01 } else { 0. };
    f.block(MATTE, 0x8f8d88, [0., 0.05 - FOOT / 2., 0.], [1.8, 0.1 + FOOT, 1.3], 0.);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        f.block(GLOSSY, blue, [x * 0.85, 1.08, z * 0.6], [0.1, 1.98, 0.1], edge);
    }
    f.block(GLOSSY, blue, [0., 2.22, 0.], [1.84, 0.34, 1.34], edge);
    f.block(GLOSSY, side, [0., 1.08, -0.62], [1.6, 1.94, 0.04], 0.);
    for x in [-0.87, 0.87] {
        f.block(GLOSSY, side, [x, 0.62, 0.], [0.04, 1.04, 1.1], 0.);
        f.block(GLOSSY, side, [x, 1.93, 0.], [0.04, 0.24, 1.1], 0.);
    }
    // The frames of the doors, with a pale rail at the height of the hand.
    f.block(METAL, 0x5b6064, [0., 1.08, 0.61], [0.07, 1.94, 0.05], 0.);
    f.block(METAL, 0xc9cfd2, [0., 1.05, 0.625], [1.6, 0.09, 0.04], 0.);
    f.block(METAL, 0x5b6064, [0., 0.15, 0.61], [1.6, 0.1, 0.05], 0.);
    // The screens of the machines, which are lit.
    for x in [-0.4, 0.4] {
        f.block(LENS, 0xaab3b8, [x, 1.2, -0.172], [0.42, 0.3, 0.012], 0.);
    }
}
/// What the booth keeps dry: its floor and two machines against the back.
fn machines(f: &mut Form, near: bool) {
    f.block(MATTE, 0x8f8d88, [0., 0.104, -0.01], [1.68, 0.016, 1.18], 0.);
    for x in [-0.4, 0.4] {
        f.block(GLOSSY, 0x23272b, [x, 0.8, -0.38], [0.6, 1.4, 0.4], if near { 0.01 } else { 0. });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_and_volumes() {
        for stand in Stand::ALL {
            for (lod, most) in [(Lod::Near, 1500), (Lod::Mid, 400)] {
                let made = mesh(stand, lod);
                println!("{stand:?} {lod:?} {:.3?} {}", made.bounds(), made.triangles());
                assert!(made.triangles() <= most, "{stand:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{stand:?} {lod:?}");
            }
        }
    }
    #[test]
    fn keeps_to_its_room() {
        for stand in Stand::ALL {
            let [half, deep] = stand.half();
            for lod in [Lod::Near, Lod::Mid] {
                let [low, high] = mesh(stand, lod).bounds();
                assert!(low[0] >= -half && high[0] <= half && low[2] >= -deep && high[2] <= deep, "{stand:?} {low:?} {high:?}");
                let foot = if let Stand::Wall = stand { WALL_FOOT } else { FOOT };
                assert!(low[1] >= -foot - 1e-6 && low[1] < 0. && high[1] < 2.8, "{stand:?} {low:?} {high:?}");
            }
        }
    }
    /// The bays of a row meet, and the roof clears a head.
    #[test]
    fn bays_meet_under_a_high_roof() {
        for stand in [Roof, Hood] {
            let [low, high] = mesh(stand, Lod::Near).bounds();
            assert!(high[0] - low[0] > 2. * stand.half()[0] - 0.03, "{stand:?}");
            assert!((2.1..2.4).contains(&high[1]), "{stand:?}");
        }
    }
}
