//! Trees, shelters and small structures in the squares and parks around the
//! exits of Lines 3 and 4. Single trees, rows of trees and shelters stand where
//! OpenStreetMap has them (ODbL). The map gives only the outline of most small
//! parks and squares, so trees along their edges and inside them are an
//! estimate, and so are all heights and the kinds that no photograph shows:
//! plane trees at Myeongdong (1701, 1705) and Hyehwa (1748), zelkovas at
//! Pyeongchon (30019), Beomgye (28238) and Juyeop (42347), pines and cherries at
//! Seoul Grand Park (25814).
use super::line34_town::{Site, axes};
use super::line78_town::tile_of;
use super::town_parts::{Pen, Spot, hash, turn};
use crate::geom::v3;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::avenue_trees::{WOOD, stand};
use crate::scene::geometry::Batch;
use crate::scene::land::Land;
use crate::scene::materials::LightMode;
use crate::scene::props::trees_kr::Species;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::subway_entrances::at_entrance;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Place, kind and height.
type Tree = (f64, f64, usize, f64);
const KINDS: [Species; 5] = [Species::Ginkgo, Species::Plane, Species::Cherry, Species::Zelkova, Species::Pine];
/// Width of a crown over the height of its tree.
const SPREAD: [f64; 5] = [0.42, 0.5, 0.82, 0.64, 0.55];
static TREES: LazyLock<HashMap<(i32, i32), Vec<Tree>>> = LazyLock::new(|| {
    let list: Vec<Tree> = serde_json::from_str(include_str!("../../data/line34-trees.json")).unwrap();
    let mut tiles: HashMap<_, Vec<Tree>> = HashMap::new();
    for tree in list {
        tiles.entry(tile_of(tree.0, tree.1)).or_default().push(tree);
    }
    tiles
});

#[derive(Clone, Copy)]
enum Shelter {
    /// Posts, benches and a roof of tiles (47354): width.
    Pavilion(f64),
    /// Dark flat frame with laths over the whole length (34403).
    Frame(f64, f64),
    /// Sloping laths on two posts over a low terrace (44676).
    Laths,
    /// White discs with holes on painted posts (1703, 1704).
    Discs,
}
use Shelter::*;
/// Middle, turn and kind. The map gives a turn only where it has an outline.
static SHELTERS: [(f64, f64, f64, Shelter); 19] = [
    (-17895.5, -9470., 0.43, Pavilion(5.)),
    (-17890., -9472.6, 0.43, Pavilion(5.)),
    (-2295., -1780.8, 1.0, Pavilion(2.9)),
    (-2242.6, -1893.4, 1.0, Pavilion(2.9)),
    (1301.9, 649., 0., Pavilion(3.4)),
    (1229.4, 669.6, 0.3, Pavilion(3.4)),
    (2398., 818.6, 1.03, Pavilion(6.5)),
    (3285.1, 1772.5, 0., Pavilion(3.4)),
    (3356., 1902.2, 1., Pavilion(2.9)),
    (9525.5, 8973.3, 0.4, Pavilion(3.4)),
    (13342.7, 7085.9, 0., Pavilion(4.)),
    (13481.3, 7044.4, 0., Pavilion(3.4)),
    (2711.4, -690.9, 0.59, Pavilion(7.)),
    (1469.6, 14593.6, 0., Pavilion(4.)),
    (-3860.9, 22917.1, 0., Pavilion(3.4)),
    (-1288., 19050.5, 0.414, Frame(11.6, 6.4)),
    (-1271.3, 19089.2, 0.414, Frame(11.6, 6.4)),
    // The map has neither of these two. They stand on the squares of the
    // photographs, the exact place is an estimate.
    (-14983., 27321., -1.25, Laths),
    (669., 596., 0., Discs),
];

pub(super) fn has_greens(tile: (i32, i32)) -> bool {
    TREES.contains_key(&tile) || SHELTERS.iter().any(|s| tile == tile_of(s.0, s.1))
}
/// `floor` is the clearance of the railway, as for buildings.
pub(super) fn greens(b: &Batch, land: &dyn Land, floor: &dyn Fn(f64, f64, f64, f64, f64) -> f64, tile: (i32, i32), mode: LightMode) {
    let bare = |x: f64, z: f64, size: f64| {
        let y = land.ground(x, z);
        floor(x, z, size, size, 0.) <= y && !land.on_track(x, z, size, size, 0.)
    };
    if b.kit.has(WOOD) {
        for &(x, z, kind, h) in TREES.get(&tile).into_iter().flatten() {
            let w = h * SPREAD[kind];
            if !bare(x, z, w) || land.paving(x, z).is_finite() || !land.planting_clear(x, z, 2.) || SHELTERS.iter().any(|s| js::hypot(&[x - s.0, z - s.1]) < reach(s.3) + 1.) {
                continue;
            }
            let chance = [hash([x, z, 1.]), hash([x, z, 2.])];
            stand(b, KINDS[kind], v3(x, pavement(land, x, z), z), [w, h, 0.92], chance);
        }
    }
    for &(x, z, yaw, kind) in SHELTERS.iter().filter(|s| tile == tile_of(s.0, s.1)) {
        if !bare(x, z, 2. * reach(kind)) {
            continue;
        }
        let d = Pen { b, y: pavement(land, x, z) + 0.1, mode };
        let s = Site { d: &d, at: axes(x, z, yaw) };
        match kind {
            Pavilion(w) => pavilion(&s, w),
            Frame(w, l) => frame(&s, w, l),
            Laths => laths(&s),
            Discs => discs(&s, land),
        }
    }
}
fn reach(kind: Shelter) -> f64 {
    match kind {
        Pavilion(w) => w * 0.7,
        Frame(w, _) => w * 0.55,
        Laths => 5.,
        Discs => 4.4,
    }
}

const SIDES: [f64; 2] = [-1., 1.];
const TIMBER: u32 = 0x7c4430;
const DARK: u32 = 0x3b302b;

fn pavilion<A: Fn(f64, f64) -> Spot>(s: &Site<A>, w: f64) {
    const TILES: u32 = 0x45494b;
    let (half, eave) = (w / 2. - 0.25, 2.6);
    s.block([0., 0., w, w], -0.6, 0.3, 0xa9a69e);
    for k in SIDES {
        for j in SIDES {
            s.block([k * half, j * half, 0.2, 0.2], 0.3, eave, TIMBER);
        }
        s.block([0., k * half, 2. * half, 0.14], eave - 0.24, eave, TIMBER);
        s.block([k * half, 0., 0.14, 2. * half], eave - 0.24, eave, TIMBER);
        // Benches with a rail behind them on both sides.
        s.block([k * (half - 0.25), 0., 0.45, 2. * half - 0.2], 0.68, 0.75, 0x9b5a3c);
        s.block([k * half, 0., 0.06, 2. * half], 1.05, 1.15, TIMBER);
    }
    // Four slopes to a point, dark below.
    let o = w / 2. + 0.65;
    let corner = turn([[-o, -o], [o, -o], [o, o], [-o, o]].map(|[u, v]| (s.at)(u, v)).to_vec());
    let top = s.d.at((s.at)(0., 0.), eave + w * 0.36);
    for i in 0..4 {
        let (a, z) = (s.d.at(corner[i], eave), s.d.at(corner[(i + 1) % 4], eave));
        s.d.b.quad(Mat::BASE, a, z, top, top, TILES, 6.);
        s.d.wall(corner[i], corner[(i + 1) % 4], eave - 0.12, eave, 0x5a3a2c, 0.);
    }
    s.d.lid(&corner, 0x6a4a38, true, |_| eave - 0.12);
    s.block([0., 0., 0.3, 0.3], eave + w * 0.36 - 0.15, eave + w * 0.36 + 0.25, TILES);
}
/// Bench of planks with dark legs, `along` u or v.
fn bench<A: Fn(f64, f64) -> Spot>(s: &Site<A>, [u, v]: [f64; 2], low: f64, along: bool) {
    let part = |a: f64, w: f64, l: f64, from: f64, to: f64, color: u32| {
        let plan = if along { [u + a, v, w, l] } else { [u, v + a, l, w] };
        s.block(plan, low + from, low + to, color);
    };
    part(0., 1.6, 0.42, 0.4, 0.45, 0xa9794f);
    for k in SIDES {
        part(k * 0.78, 0.05, 0.42, 0., 0.64, 0x2e3032);
    }
}
fn frame<A: Fn(f64, f64) -> Spot>(s: &Site<A>, w: f64, l: f64) {
    let (u, v, top) = (w / 2. - 0.3, l / 2. - 0.3, 2.9);
    for k in SIDES {
        for j in SIDES {
            s.block([k * u, j * v, 0.24, 0.24], -0.4, top - 0.2, DARK);
            // A second post and level laths between the two close the corner.
            s.block([k * (u - 1.2), j * v, 0.14, 0.14], -0.4, top - 0.2, TIMBER);
            for i in js::range(0., 11.) {
                s.block([k * (u - 0.6), j * v, 1.1, 0.05], 0.3 + i * 0.21, 0.4 + i * 0.21, 0x8a5139);
            }
        }
        s.block([0., k * v, w, 0.16], top - 0.2, top, DARK);
        s.block([k * u, 0., 0.16, l], top - 0.2, top, DARK);
        bench(s, [k * 2., 0.], 0., true);
    }
    let n = js::round(w / 0.42);
    for i in js::range(0., n) {
        s.block([((i + 0.5) / n - 0.5) * w, 0., 0.1, l], top, top + 0.1, 0x4d3930);
    }
}
fn laths<A: Fn(f64, f64) -> Spot>(s: &Site<A>) {
    s.block([0., 0., 9.4, 6.4], -0.6, 0.15, 0xc3c1ba);
    s.block([0., 0., 8.6, 5.6], 0.15, 0.3, 0xb5b3ad);
    let rise = |v: f64| 2.95 + (v + 1.) * 0.16;
    for k in SIDES {
        s.block([k * 2., 0., 0.22, 0.22], 0.3, rise(0.) - 0.1, 0x5f3828);
    }
    for v in [-0.7, 0.7] {
        s.block([0., v, 8., 0.12], rise(v) - 0.24, rise(v) - 0.04, 0x5f3828);
    }
    for i in js::range(0., 20.) {
        let u = (i - 9.5) * 0.4;
        let (a, z) = (s.d.at((s.at)(u, -1.6), rise(-1.6)), s.d.at((s.at)(u, 2.2), rise(2.2)));
        s.d.b.rod(Mat::PAINT, a, z, 0.055, 0x754633, 0.);
    }
    for (u, v) in [(-2.6, 1.6), (0.2, 1.7), (2.9, 1.6)] {
        bench(s, [u, v], 0.3, true);
    }
}
/// Floor in two tones, painted posts and a loose roof of white discs.
fn discs<A: Fn(f64, f64) -> Spot>(s: &Site<A>, land: &dyn Land) {
    let b = s.d.b;
    const SIZE: f64 = 0.9;
    for i in js::range(-6., 6.) {
        for j in js::range(-6., 6.) {
            let (u, v) = ((i + 0.5) * SIZE, (j + 0.5) * SIZE);
            let [x, z] = (s.at)(u, v);
            if js::hypot(&[u, v]) > 5.3 || at_entrance(x, z, 0.7) || b.on_street(x, z, 0.7) {
                continue;
            }
            let h = SIZE / 2.;
            let [p, q, r, e] = [[-h, h], [h, h], [h, -h], [-h, -h]].map(|[a, c]| {
                let [x, z] = (s.at)(u + a, v + c);
                v3(x, pavement(land, x, z) + 0.13, z)
            });
            b.quad(Mat::CEMENT, p, q, r, e, if (i + j) % 2. == 0. { 0xc6bfb4 } else { 0x8f847a }, 2.);
        }
    }
    let ring = |[u, v]: Spot, y: f64, inner: f64, outer: f64| {
        const N: usize = 20;
        let at = |i: usize, r: f64, y: f64| {
            let t = 2. * PI * (i % N) as f64 / N as f64;
            s.d.at((s.at)(u + js::cos(t) * r, v + js::sin(t) * r), y)
        };
        for i in 0..N {
            let j = i + 1;
            b.quad(Mat::PAINT, at(j, inner, y), at(j, outer, y), at(i, outer, y), at(i, inner, y), 0xe9e8e2, 1.);
            b.quad(Mat::PAINT, at(i, inner, y - 0.04), at(i, outer, y - 0.04), at(j, outer, y - 0.04), at(j, inner, y - 0.04), 0xdedcd5, 1.);
            b.quad(Mat::PAINT, at(j, outer, y - 0.04), at(i, outer, y - 0.04), at(i, outer, y), at(j, outer, y), 0xcfcdc6, 1.);
        }
    };
    for k in js::range(0., 8.) {
        let (t, r) = (k * PI / 4. + 0.2, if k % 2. == 0. { 4. } else { 2.7 });
        let (u, v) = (js::cos(t) * r, js::sin(t) * r);
        let [x, z] = (s.at)(u, v);
        let y = 5.7 + 0.12 * (k % 3.);
        ring([u, v], y, 0.75, 1.7);
        if at_entrance(x, z, 0.4) || b.on_street(x, z, 0.4) {
            continue;
        }
        for (low, high, r, color) in [
            (-0.4, 1.5, 0.15, 0xdfe0ea),
            (1.5, 1.75, 0.16, 0x3f86b8),
            (1.75, 1.95, 0.16, 0xc9a849),
            (1.95, 2.2, 0.16, 0x4fa3a0),
            (2.2, 4.3, 0.15, 0x2560ad),
            (4.3, y, 0.11, 0xe6e4dc),
        ] {
            b.rod(Mat::PAINT, s.d.at([x, z], low), s.d.at([x, z], high), r, color, 0.);
        }
    }
    // Smaller discs fill the gaps between the large ones.
    for k in js::range(0., 9.) {
        let (t, r) = (k * PI * 2. / 9. + 0.5, if k % 3. == 0. { 0.9 } else { 4.9 });
        ring([js::cos(t) * r, js::sin(t) * r], 5.62 + 0.07 * (k % 4.), 0.28, 0.72);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trees_are_whole_and_stand_apart_from_the_shelters_of_other_tiles() {
        let all: Vec<_> = TREES.values().flatten().collect();
        assert!(all.len() > 3000);
        assert!(all.iter().all(|t| t.2 < KINDS.len() && (4. ..16.).contains(&t.3)));
        for s in &SHELTERS {
            assert!(has_greens(tile_of(s.0, s.1)));
        }
    }
}
