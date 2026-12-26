//! Who somebody is: a number stands for a build, a face, clothes, colours
//! and habits. Neighbouring numbers never share a face, hair, a top or its
//! colour, so people next to each other are given numbers in a row.
//!
//! Heights follow the 2020-24 Size Korea means for adults (about 172.5 and
//! 159.6 cm); the rest is an estimate of who travels, not a survey.
use super::faces;
use super::portrait::heads;
use super::hats::{self, HATS, Kind};
use super::rig::{Build, Zone, ZONES};
use super::wardrobe::{HOOD, PADDED, Piece, hem};
use crate::geom::color;
use std::cell::Cell;

const OUTER: [u32; 18] = [
    0x1c1d22, 0x2a3040, 0x8c8e92, 0x3a3b40, 0xb59d7c, 0x4c4a3b, 0x20242e, 0xd9d4c8, 0x5b4334, 0x4f5f78, 0x26262a, 0x767a70,
    0x6b2f38, 0x33433a, 0xc9b79c, 0x17181b, 0x54596b, 0xa8adb5,
];
const INNER: [u32; 9] = [0xe9e8e4, 0xb9c8da, 0x2b2c31, 0xd9cfbd, 0x8d9096, 0xf0efec, 0x3c4a63, 0x8794a3, 0x6d7a6c];
const BOTTOM: [u32; 11] =
    [0x1b1c20, 0x2c3850, 0x3b3c41, 0x4d6484, 0x24262b, 0x8f8168, 0x222c44, 0x6b7f9c, 0x5a5a5c, 0x34302c, 0xb7ab94];
/// Mostly black: of the few pairs told apart in photographs of carriages, about one in four was brown.
const LEATHER: [u32; 7] = [0x1a1817, 0x201f22, 0x2a1d17, 0x161618, 0x4a2f20, 0x1f1c1b, 0x232326];
const TRAINER: [u32; 6] = [0xdedcd6, 0x2a2b2f, 0x9a9da3, 0xe8e6e1, 0x3d465c, 0xb9b2a4];
/// Of running shoes and the lighter ones for walks.
const RUNNER: [u32; 7] = [0x4b4f57, 0x1d1e21, 0x9b3f3c, 0x2f5a86, 0x6c7178, 0xb45f5a, 0x4d5d4a];
const BAG: [u32; 9] = [0x1b1c1f, 0x2b3142, 0x6a4a34, 0x4b4e54, 0xb59f82, 0x3d4438, 0x232326, 0x8b3f3d, 0xd2cabb];
const SHOPPER: [u32; 9] = [0xd8d3c6, 0x1b1c1f, 0xcfc5b0, 0x6b2f35, 0x2b3142, 0xd8d3c6, 0x232326, 0xb59f82, 0x4b4e54];
const SKIN: [u32; 9] = [0xd8b69d, 0xd3b197, 0xdab9a1, 0xcfab91, 0xd6b49b, 0xcca88d, 0xd9b8a0, 0xd4b299, 0xc9a48a];
const HAIRS: [u32; 7] = [0x1d1a19, 0x211d1b, 0x1b1918, 0x25201e, 0x1f1c1b, 0x2f2622, 0x1c1a1a];
const GREY: [u32; 4] = [0x8d8b89, 0xa8a6a1, 0x5e5a58, 0x3c3634];

/// What the hands and the mind are on when there is nothing else to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    /// Both hands on a phone.
    Typing,
    /// One hand on a phone.
    Watching,
    Idle,
    /// Asleep when seated, hands in the pockets when not.
    Dozing,
}
/// What cloth is made of, by the numbers in `rider.rs` of the renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fabric {
    Wool = 1,
    Knit,
    Denim,
    Nylon,
    Cotton,
    /// Nylon quilted in rolls of 6 cm, and of 7 cm. 6 is that of bags.
    Down = 7,
    LongDown,
    /// Brushed inside, with ribbed bands: a hooded sweatshirt.
    Fleece,
}
/// What is woven into the cloth, by the numbers in `rider.rs` as well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pattern {
    Plain,
    /// Across the body, on a pullover.
    Stripes,
    /// Of a coat.
    Glen,
    /// Down a shirt.
    Pinstripes,
    Gingham,
    /// Printed on what some women wear, mostly the older ones.
    Flowers,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub build: Build,
    pub woman: bool,
    /// Without the bag, the hands and the phone.
    pub pieces: Vec<Piece>,
    /// A head of its own for when it is near: see `portrait`.
    pub portrait: Option<usize>,
    /// The colour and roughness of their hat, and what it is made of.
    pub hat: Option<([f32; 4], Fabric)>,
    pub bag: Option<usize>,
    /// What they carry besides, its colour and roughness: see `load`.
    pub load: Option<(usize, [f32; 4])>,
    /// Height of the hem of the top on the resting figure.
    pub hem: f64,
    /// Of the top and the trousers.
    pub cloth: [Fabric; 2],
    /// Of the top and what is below it.
    pub woven: [Pattern; 2],
    pub habit: Habit,
    pub senior: bool,
    /// Colour and roughness of each zone.
    pub paint: [[f32; 4]; ZONES],
    /// A number between 0 and 1 to keep people out of step.
    pub phase: f64,
    /// How fast somebody likes to walk, in metres per second.
    pub speed: f64,
}

/// Numbers from 0 to 1 without any pattern from one seed to the next.
pub struct Dice(Cell<u64>);
impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(Cell::new(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15)))
    }
    /// SplitMix64.
    pub fn next(&self) -> f64 {
        self.0.set(self.0.get().wrapping_add(0x9e37_79b9_7f4a_7c15));
        let mut z = self.0.get();
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn pick(&self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
}

/// `senior` asks for an elderly person, as on the priority seats.
pub fn look(who: u32, senior: bool) -> Look {
    let i = who as usize;
    let next = Dice::new(who as u64);
    let pick = |n: usize| next.pick(n);
    let senior = senior || pick(100) < 9;
    let woman = pick(100) < 50;
    let pupil = !senior && pick(100) < 14;
    // Of n kinds, one that numbers next to each other do not share.
    let turn = |n: usize, step: usize| (i * step + i / n) % n;
    let face = match (senior, woman) {
        (true, true) => [9, 5, 1][turn(3, 1)],
        (true, false) => [8, 6, 3][turn(3, 1)],
        (false, true) => [1, 4, 5, 7][turn(4, 1)],
        (false, false) => [0, 2, 3, 6][turn(4, 1)],
    };
    let hair = match (senior, woman) {
        (true, true) => [9, 5, 9][turn(3, 1)],
        (true, false) => [8, 0, 11][turn(3, 1)],
        (false, true) => [1, 4, 13, 7, 5, 12][turn(6, 1)],
        (false, false) => [0, 10, 2, 11, 3, 6][turn(6, 1)],
    };
    let top = turn(10, 7);
    let bottom = if woman && !senior && pick(100) < 24 { 4 } else { [1, 1, 0, 3, 3, 2, 5][turn(7, 2)] };
    let trainer = matches!(bottom, 1..=3);
    // Small bags outnumber packs on the benches of the photographs, where few men hold a pack on
    // the lap. The shares are a guess after them, not a count.
    let [none, packs, small] = if woman { [24, 38, 72] } else { [46, 76, 100] };
    let bag = match pick(100) {
        n if n < none => None,
        n if n < packs => Some([0, 1, 2][turn(3, 1)]),
        n if n < small => Some(3),
        _ => Some(4),
    };
    let (hem, room) = hem(top);
    let bag = if pupil { Some(1) } else { bag };
    let bag = bag.map(|b| b + room * PADDED);

    let spread = |r: f64| (r - 0.5) * 2.;
    let wide = || spread((next.next() + next.next() + next.next()) / 3.) * 1.7;
    let height = if woman { 0.948 } else { 1.018 } + 0.034 * wide() - if senior { 0.035 } else { 0. };
    let build = Build {
        height,
        legs: 1. + 0.020 * wide(),
        shoulders: if woman { 0.905 } else { 1.015 } + 0.030 * wide() - if pupil { 0.03 } else { 0. },
        girth: if woman { 0.90 } else { 0.99 } + 0.075 * wide() + if senior { 0.04 } else { 0. },
        // The women's heads are modelled a good deal smaller than the 22.3 cm
        // of the 2004 survey (men 23.6), on necks that are too long for them.
        head: 0.965 / height.sqrt() * if woman { 1.065 } else { 1.025 },
        neck: if woman { 0.78 } else { 0.92 },
    };
    let mut pieces = vec![Piece::Face(face), Piece::Hair(hair), Piece::Top(top), Piece::Bottom(bottom)];
    if pick(100) < 13 {
        pieces.push(Piece::Mask(0));
    }
    if pick(100) < if senior { 45 } else { 33 } {
        pieces.push(Piece::Glasses(pick(2)));
    }
    let habit = match pick(100) {
        _ if senior && pick(2) == 0 => Habit::Idle,
        0..34 => Habit::Typing,
        34..62 => Habit::Watching,
        62..82 => Habit::Idle,
        _ => Habit::Dozing,
    };
    let mut paint = [[1.; 4]; ZONES];
    let mut dye = |zone: Zone, hex: u32, rough: f64, vary: f64| {
        // A little lighter or darker, warmer or colder than the next one.
        let k = 1. + vary * spread(next.next());
        let warm = 0.05 * vary / 0.2 * spread(next.next());
        let c = color(hex);
        paint[zone as usize] = [c.r * k * (1. + warm), c.g * k, c.b * k * (1. - warm), rough].map(|v| v as f32);
    };
    dye(Zone::Skin, SKIN[turn(9, 4)], 0.62, 0.06);
    // Many of the old dye their hair: nobody on the benches of the photographs in light clothes is
    // white. How many is a guess.
    let own = Dice::new(who as u64 ^ 0x3be5_7a19 << 32);
    let dyed = own.pick(100) < if woman { 60 } else { 35 };
    let hairs = if senior && !dyed { GREY[turn(4, 1)] } else { HAIRS[turn(7, 3)] };
    dye(Zone::Hair, hairs, 0.70, 0.12);
    // Quilted nylon shines a little, wool does not.
    let sheen = if matches!(top, 3 | 8 | 9) { 0.62 } else { 1. };
    // Padding is mostly black: about eleven of fourteen in the one winter photograph where they
    // can be told apart. The rest of the shares follows from the list.
    let night = Dice::new(who as u64 ^ 0x6d1c_40e7 << 32);
    let outer = if matches!(top, 3 | 8 | 9) && night.pick(100) < 60 { [0x17181b, 0x1c1d22, 0x20242e][night.pick(3)] } else { OUTER[turn(18, 7)] };
    dye(Zone::Outer, outer, sheen, 0.16);
    dye(Zone::Inner, INNER[turn(9, 4)], 1., 0.08);
    // Nobody goes in white from head to foot.
    let pale = |hex: u32| (hex >> 8 & 255) > 0x90;
    let trousers = BOTTOM[turn(11, 5)];
    dye(Zone::Bottom, if pale(outer) && pale(trousers) { BOTTOM[pick(3)] } else { trousers }, 1., 0.14);
    dye(Zone::Shoes, if trainer && own.pick(100) < if senior { 60 } else { 32 } { RUNNER[own.pick(7)] } else if trainer { TRAINER[turn(6, 1)] } else { LEATHER[turn(7, 1)] }, if trainer { 0.8 } else { 0.42 }, 0.12);
    // A bag that is not dark is not of the colour of the coat it is held against.
    let near = |a: u32, b: u32| [16, 8, 0].iter().map(|s| (a >> s & 255).abs_diff(b >> s & 255)).max().unwrap() < 0x34;
    let dark = |hex: u32| (hex >> 8 & 255) < 0x38;
    // Shoppers are mostly of plain canvas.
    let own = if bag.is_some_and(|b| b % PADDED == PADDED - 1) { SHOPPER } else { BAG }[turn(9, 2)];
    let own = if near(own, outer) && !dark(own) { BAG[if dark(outer) { 4 } else { [0, 1, 6][i % 3] }] } else { own };
    dye(Zone::Bag, own, 0.72, 0.12);
    // Long hair does not go with a hood on the back.
    let own: Vec<usize> = (0..faces::BARE).filter(|h| (heads()[*h].woman, heads()[*h].senior) == (woman, senior) && !(top == HOOD && heads()[*h].long())).collect();
    let portrait = (!own.is_empty()).then(|| own[turn(own.len(), 1)]);
    // About one in eleven, and one in five or six of the old. That is a guess: one of the seven on the
    // bench of the one photograph in light clothes has a hat, and hardly anybody in the others.
    let hatter = Dice::new(who as u64 ^ 0x7a91_3c05 << 32);
    let hat = portrait.and_then(hats::of).filter(|i| {
        let kind = HATS[*i].1;
        // Nobody needs a hood and a hat, or shade from the sun in a padded coat.
        hatter.pick(100) < if senior { 45 } else { 21 } && top != HOOD && !(kind == Kind::Visor && matches!(top, 3 | 8 | 9))
    });
    let portrait = hat.map(|i| faces::BARE + i).or(portrait);
    let hat = hat.map(|i| {
        pieces.push(Piece::Hat(i));
        let (list, cloth): (&[u32], Fabric) = match HATS[i].1 {
            Kind::Cap => (&[0x1a1b1e, 0x1c1d20, 0x232a3c, 0x1a1b1e, 0xb8a98c, 0x4a4b4f, 0xd9d6cd, 0x4b4d3a, 0x232a3c], Fabric::Cotton),
            Kind::Beanie => (&[0x1c1d20, 0x2b2c30, 0x6f7175, 0x232a3c, 0xcfc4b0, 0x5a3230], Fabric::Knit),
            Kind::Bucket => (&[0x1c1d20, 0xb8a98c, 0x4b4d3a, 0x232a3c, 0x77706a], Fabric::Cotton),
            Kind::Visor => (&[0x232a3c, 0x1c1d20, 0x6b2f45, 0xb8a98c], Fabric::Cotton),
        };
        let c = color(list[hatter.pick(list.len())]);
        let k = 1. + 0.12 * (hatter.next() * 2. - 1.);
        ([c.r * k, c.g * k, c.b * k, 0.95].map(|v| v as f32), cloth)
    });
    let cloth = [
        match top {
            0 | 1 | 4 => Fabric::Wool,
            5 | 7 => Fabric::Knit,
            2 => Fabric::Cotton,
            HOOD => Fabric::Fleece,
            3 => Fabric::Down,
            9 => Fabric::LongDown,
            _ => Fabric::Nylon,
        },
        match bottom {
            1 | 3 => Fabric::Denim,
            0 | 4 | 5 => Fabric::Wool,
            _ => Fabric::Cotton,
        },
    ];
    let speed = if senior { 0.95 } else { 1.28 } * (1. + 0.10 * wide());
    // Neighbouring numbers throw the same dice one after another. Only the
    // first throw is never that of anybody else.
    next.next();
    let phase = Dice::new(who as u64 ^ 0x51ab_72e3 << 32).next();
    // Dice of their own, so that everybody else stays as they are. The shares are a guess.
    let print = Dice::new(who as u64 ^ 0x2f6e_2b1d << 32).pick(100);
    let printed = woman && matches!(top, 2 | 3 | 5 | 7) && print < if senior { 30 } else { 11 };
    // Most winter clothes are plain.
    let top = match cloth[0] {
        _ if printed => Pattern::Flowers,
        Fabric::Knit if pick(100) < 24 => Pattern::Stripes,
        Fabric::Wool if pick(100) < 12 => Pattern::Glen,
        _ => Pattern::Plain,
    };
    let woven = [
        top,
        match pick(100) {
            // Nor do two patterns go together.
            _ if top != Pattern::Plain => Pattern::Plain,
            0..12 => Pattern::Pinstripes,
            12..20 => Pattern::Gingham,
            _ => Pattern::Plain,
        },
    ];
    let load = super::load::choose(who, pupil, bag, habit, hem, bottom == 4);
    Look { build, woman, pieces, portrait, hat, bag, load, hem, cloth, woven, habit, senior, paint, phase, speed }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What can be told from a few metres away.
    fn seen(l: &Look) -> (Vec<Piece>, Option<usize>, [[u32; 3]; 3]) {
        let round = |z: Zone| [0, 1, 2].map(|k| (l.paint[z as usize][k] * 50.).round() as u32);
        (l.pieces.clone(), l.bag, [round(Zone::Outer), round(Zone::Bottom), round(Zone::Hair)])
    }
    #[test]
    fn nobody_looks_like_the_next() {
        let all: Vec<Look> = (0..4000).map(|i| look(i, false)).collect();
        for w in all.windows(2) {
            for kind in [2, 0] {
                assert!(w[0].pieces[kind] != w[1].pieces[kind] || kind == 0 && (w[0].senior || w[1].senior), "{:?} {:?}", w[0].pieces, w[1].pieces);
            }
            assert_ne!(w[0].paint[Zone::Outer as usize], w[1].paint[Zone::Outer as usize]);
        }
        let mut twins = std::collections::HashMap::new();
        for (i, l) in all.iter().enumerate() {
            if let Some(j) = twins.insert(format!("{:?}", seen(l)), i) {
                panic!("{i} looks like {j}");
            }
        }
    }
    #[test]
    fn some_wear_hats() {
        for senior in [false, true] {
            let list: Vec<Look> = (0..4000).map(|i| look(i, senior)).collect();
            let hats: Vec<&Look> = list.iter().filter(|l| l.hat.is_some()).collect();
            for l in &hats {
                let i = l.pieces.iter().find_map(|p| if let Piece::Hat(i) = p { Some(*i) } else { None }).unwrap();
                assert_eq!(l.portrait, Some(faces::BARE + i), "the head has its hair under the hat");
                assert!(!l.pieces.contains(&Piece::Top(HOOD)));
            }
            assert!(list.iter().all(|l| l.hat.is_some() == l.pieces.iter().any(|p| matches!(p, Piece::Hat(_)))));
            let share = hats.len() as f64 / 4000.;
            println!("{share} of them wear hats, old: {senior}");
            assert!(if senior { 0.1..0.4 } else { 0.04..0.13 }.contains(&share), "{share}");
        }
    }
    #[test]
    fn builds_are_human() {
        let list: Vec<Look> = (0..4000).map(|i| look(i, i % 7 == 0)).collect();
        for l in &list {
            let tall = l.build.height * 1.72;
            assert!((1.42..1.92).contains(&tall), "{tall}");
            assert!((0.75..1.25).contains(&l.build.girth) && (0.6..1.7).contains(&l.speed));
        }
        let mean = list.iter().map(|l| l.build.height * 1.72).sum::<f64>() / 4000.;
        assert!((1.64..1.72).contains(&mean), "{mean}");
    }
}
