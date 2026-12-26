//! src/scene/stations/incheon1-underground.ts
//!
//! Three fit-outs stand on the underground part of Incheon Line 1.
//! The section of 1999 (Bakchon to Dongmak) has glazed tile or enamel walls,
//! a rounded hood above the screen doors and twin tubes along its upper edge.
//! Songdo (from Campus Town, 2009) has flat hoods, enamel or granite walls and
//! coloured posts with steel rings. The Geomdan extension of 2025 has large
//! white panels above a grey dado, square panel lights and blue ceiling tiles.
//! The plan keeps what the photographs linked from the survey show to differ.
//! Dimensions are estimated from doors, people and tile pitch.
use super::fit_out::*;
use super::incheon1_islands::islands;
use super::incheon2_underground::AISLE;
use crate::course::{Course, Platform};
use crate::scene::geometry::Batch;
use crate::scene::open_station::Apron;
use crate::scene::props::placing::platform::under_island::Stands;
use crate::scene::signs::Signs;

const AZURE: u32 = 0x8dbede;
const NAVY: u32 = 0x36577d;
#[rustfmt::skip]
fn plan(code: &str) -> Option<Plan> {
    Some(match code {
        // Geomdan extension
        "I107" | "I108" | "I109" => Plan { wall: Wall::Panel, stripes: &[(0., 0.62, 0x8f9092)], lamps: &[(Lamp::Disc, 0.9, 2.8), (Lamp::Square, 2.3, 3.6), (Lamp::Square, 4.7, 3.6)], field: Some(0x7f9fca), floor: Some(Floor::Chips), ..PLAN },
        // 1999
        "I112" => Plan { wall: Wall::Tile, color: Some(0xd4ddd3), stripes: &[(-1.4, 1.9, 0x7fae98)], posts: Some(Post { bond: true, base: Some(0xa9abaa), ..Post::new(Kind::Tile, 0xddd8d2) }), lamps: &[(Lamp::Long, 3.4, 4.8)], trim: Some(0x6e9a80), ..PLAN },
        "I113" => Plan { wall: Wall::Tile, color: Some(0xe4e1d3), stripes: &[(0.13, 0.23, 0xc9ba55)], motif: Some(Motif::Drip), flank: if crate::material::WEB_LOOK { None } else { Some(0x8d857d) }, lamps: &[(Lamp::Cross, 1.9, 2.8), (Lamp::Cross, 3.7, 2.8)], ceiling: Ceiling::Slats, ..PLAN },
        "I114" => Plan { wall: Wall::Tile, color: Some(0xd8cda2), motif: Some(Motif::Crosses), lamps: &[(Lamp::Long, 5., 2.4)], trim: Some(0x4c4f4c), ..PLAN },
        "I115" => Plan { wall: Wall::Tile, color: Some(0xdcd3a8), motif: Some(Motif::Steps), lamps: &[(Lamp::Long, 5., 2.4)], floor: Some(Floor::Shards), ..PLAN },
        "I116" => Plan { wall: Wall::Tile, color: Some(0xdcdfdd), posts: Some(Post { halo: Some(0x9a7f74), crown: true, ..Post::new(Kind::Tile, 0xe2e5e3) }), lamps: &[(Lamp::Cross, 2.6, 5.6)], ceiling: Ceiling::Slats, floor: Some(Floor::Studs), ..PLAN },
        "I117" => Plan { wall: Wall::Tile, color: Some(0xdcdcda), motif: Some(Motif::Plaid), lamps: &[(Lamp::Long, 5.1, 2.4)], ceiling: Ceiling::Slats, floor: Some(Floor::Diamonds), ..PLAN },
        "I118" => Plan { wall: Wall::Tile, color: Some(0xd5ddd8), motif: Some(Motif::Tees), posts: Some(Post::new(Kind::Tile, 0xc6d5cf)), lamps: &[(Lamp::Long, 5., 2.4)], ceiling: Ceiling::Slats, cowls: true, field: Some(0xd9a03c), ..PLAN },
        "I119" => Plan { wall: Wall::Tile, slats: true, color: Some(0xd2c194), lamps: &[(Lamp::Cross, 2.8, 2.8)], ceiling: Ceiling::Domes, ..PLAN },
        "I120" => Plan { wall: Wall::Granite, color: Some(0xc3bbb1), stripes: &[(1.9, 0.164, NAVY)], motif: Some(Motif::Deltas), lamps: &[(Lamp::Cross, 2.4, 4.2), (Lamp::Long, 5., 2.4)], ceiling: Ceiling::Domes, floor: Some(Floor::Gems), ads: true, ..PLAN },
        "I121" => Plan { wall: Wall::Panel, color: Some(0x3d8fc2), curved: true, motif: Some(Motif::Arcs), tones: &[0x83bfd6, 0x90c9db, 0xd9e2dd, 0xd5dcd6], ledge: true, lamps: &[(Lamp::Cross, 2.7, 3.4)], ceiling: Ceiling::Coffers, ..PLAN },
        "I122" => Plan { wall: Wall::Panel, color: Some(0xdfc391), ledge: true, curved: true, motif: Some(Motif::Arcs), tones: &[0xe9e5d8, 0xdcdcd2, 0xcfc668], lamps: &[(Lamp::Cross, 2.7, 3.4)], ceiling: Ceiling::Coffers, cowls: true, ..PLAN },
        "I123" => Plan { wall: Wall::Panel, color: Some(0xdfe2dd), curved: true, motif: Some(Motif::Bows), lamps: &[(Lamp::Cross, 2.8, 2.4)], ..PLAN },
        "I124" => Plan { wall: Wall::Granite, color: Some(0xaaa298), posts: Some(Post::new(Kind::Chamfer, 0xaaa197)), lamps: &[(Lamp::Long, 5., 2.4)], ceiling: Ceiling::Slats, lane: Some(2.9), ..PLAN },
        "I125" => Plan { wall: Wall::Tile, color: Some(0xe3e2de), posts: Some(Post { base: Some(0xa9abaa), ..Post::new(Kind::Enamel, 0xe1e3df) }), lamps: &[(Lamp::Cross, 2.8, 5.6), (Lamp::Long, 5., 2.4)], ads: true, ..PLAN },
        "I126" => Plan { wall: Wall::Panel, color: Some(0xe6e9e3), stripes: &[(0.13, 0.77, 0x9fd0bf)], posts: Some(Post::new(Kind::Enamel, 0x8fcab8)), lamps: &[(Lamp::Cross, 2.8, 2.8), (Lamp::Long, 5., 2.4)], trim: Some(0x2f3a36), ads: true, ..PLAN },
        // Pale jade enamel (#19077, #23506, #23927) and steel feet (#18809, #29111).
        "I127" => Plan { wall: Wall::Panel, color: Some(0xc6dccb), posts: Some(Post { base: Some(0xa9abaa), ..Post::new(Kind::Enamel, 0xdadad7) }), lamps: &[(Lamp::Long, 5., 2.4)], ceiling: Ceiling::Slats, ..PLAN },
        "I128" => Plan { wall: Wall::Tile, color: Some(0x9fb9ca), stripes: &[(0.9, 0.46, 0xe2e4e0), (1.72, 0.23, 0xe2e4e0)], lamps: &[(Lamp::Long, 5.1, 2.4)], ..PLAN },
        "I129" => Plan { wall: Wall::Panel, color: Some(0x9db7a0), posts: Some(Post { stripes: &[(0.92, 0.69, 0xaf8d83)], halo: Some(0xa98a78), ..Post::new(Kind::Tile, 0xd6ccc8) }), lamps: &[(Lamp::Long, 3.2, 2.4)], trim: Some(0x56705f), ..PLAN },
        // Nothing stands between the stairs (#27889, #27925). Turquoise posts and
        // grey tiles mark the stairs themselves (#18810).
        "I130" => Plan { wall: Wall::Tile, color: Some(0xdfe3df), stripes: &[(0.92, 0.23, AZURE), (1.38, 0.23, AZURE)], posts: Some(Post { few: true, ..Post::new(Kind::Enamel, 0x86c0cf) }), flank: Some(0x8f8c87), lamps: &[(Lamp::Long, 3.7, 2.4)], ceiling: Ceiling::Slats, floor: Some(Floor::Lanes), inlay: 0xb58f80, ..PLAN },
        // Heights from the station plate of 2.18 m (#19402), ceiling from #18811.
        "I131" => Plan { wall: Wall::Tile, color: Some(0xe0e0d8), dado: Some((0.49, 0x9a938a)), stripes: &[(0.82, 0.065, 0x4f9f92), (1.24, 0.065, 0x4f9f92), (1.66, 0.065, 0x4f9f92), (2.02, 0.065, 0x4f9f92), (2.09, 0.21, 0xc9ac45), (2.31, 0.065, 0x4f9f92)], lamps: &[(Lamp::Cross, 2.8, 2.8), (Lamp::Cross, 4.7, 2.8)], middle: Some((2.1, 1., 0xc9b23c)), floor: Some(Floor::Patches), inlay: 0xc3a488, ..PLAN },
        "I132" => Plan { wall: Wall::Panel, color: Some(0xa3b39f), posts: Some(Post { fine: true, zigzag: Some(0x6ba3cc), ..Post::new(Kind::Tile, 0xd8bf5a) }), lamps: &[(Lamp::Long, 3.3, 4.8)], trim: Some(0x596055), floor: Some(Floor::Bars), inlay: 0xa38474, ..PLAN },
        // Songdo
        "I133" => Plan { wall: Wall::Panel, color: Some(0xdad7cf), posts: Some(Post::new(Kind::Mosaic, 0xffffff)), lamps: &[(Lamp::Cross, 1.6, 2.8), (Lamp::Cross, 3.6, 2.8)], floor: Some(Floor::Bars), ..PLAN },
        "I134" => Plan { wall: Wall::Panel, color: Some(0xe2e1dd), posts: Some(Post { rings: true, sash: Some(0xbfa34b), base: Some(0xa9abaa), ..Post::new(Kind::Enamel, 0xbc8c92) }), lamps: &[(Lamp::Long, 1.5, 2.8), (Lamp::Long, 2.4, 2.8), (Lamp::Long, 4.8, 2.8)], floor: Some(Floor::Bars), ..PLAN },
        // Steel strips between the panels (34580, 34581).
        "I135" => Plan { wall: Wall::Panel, color: Some(0xd9d6d1), stripes: if crate::material::WEB_LOOK { &[] } else { &[(0.8, 0.045, 0xa7a8a5), (1.5, 0.045, 0xa7a8a5), (2.2, 0.045, 0xa7a8a5)] }, posts: Some(Post { rings: true, sash: Some(0xa16b35), base: Some(0xa9abaa), ..Post::new(Kind::Enamel, 0x4c74a0) }), lamps: &[(Lamp::Cross, 1.8, 2.8), (Lamp::Cross, 3.4, 5.6)], floor: Some(Floor::Bars), ..PLAN },
        "I136" => Plan { wall: Wall::Granite, color: Some(0xb9b5ac), posts: Some(Post { rings: true, sash: Some(0xb5bd76), base: Some(0xa9abaa), ..Post::new(Kind::Enamel, 0xd7a857) }), drums: Some(2.6), lamps: &[(Lamp::Disc, 0.9, 2.8), (Lamp::Cross, 1.8, 2.8), (Lamp::Cross, 3.4, 5.6)], floor: Some(Floor::Bars), ..PLAN },
        // Dark slate crossed by bright steel strips, with paler piers (#34585,
        // #33121), and square orange posts (#18813). Round ones stand in the hall.
        "I137" => Plan { wall: Wall::Granite, color: Some(0x57554e), pier: Some(0xb6b4aa), stripes: &[(0.5, 0.045, 0xa7a8a5), (1.05, 0.045, 0xa7a8a5), (1.6, 0.045, 0xa7a8a5), (2.15, 0.045, 0xa7a8a5), (2.7, 0.045, 0xa7a8a5)], posts: Some(Post { rings: true, sash: Some(0xa3a24f), base: Some(0x9b9d9e), ..Post::new(Kind::Panel, 0xbd8260) }), lamps: &[(Lamp::Cross, 1.8, 2.8), (Lamp::Cross, 3.4, 5.6)], floor: Some(Floor::Bars), ..PLAN },
        "I138" => Plan { wall: Wall::Panel, color: Some(0xa9a8a2), posts: Some(Post { rings: true, sash: Some(0xb2c6bc), base: Some(0xa9abaa), ..Post::new(Kind::Enamel, 0x5476ab) }), lamps: &[(Lamp::Short, 2., 3.4)], floor: Some(Floor::Bars), ..PLAN },
        "I139" => Plan { wall: Wall::Panel, color: Some(0xdedcd8), stripes: &[(0., 0.62, 0x55575a)], lamps: &[(Lamp::Disc, 0.9, 2.8), (Lamp::Cross, 2.3, 2.8)], ..PLAN },
        _ => return None,
    })
}
pub fn incheon1_underground(c: &Course, st: &Platform) -> Option<Plan> {
    if c.line.code != "Ka" || st.outside { None } else { plan(&st.stop.code) }
}

/// Distance of both banks of stairs from the centre of the platform.
pub const INCHEON1_BANK: f64 = 36.;
const NAMES: &[f64] = &[-57.6, -18.4, 3.1, 19.2, 58.4];
/// The tall navy panel of 1999 stands on the skirting.
const FIRST: Style = Style {
    hood: Hood::Tubes,
    bank: INCHEON1_BANK,
    lane: AISLE,
    mixed: false,
    partition: false,
    plaque: Plaque { at: NAMES, w: 1.09, h: 2.18, y: 1.27, back: Some(0xaeb2b7), tall: true },
    maps: &[-9.4, 12.2],
    seats: &[-61., -14.6, -3.6, 7.4, 61.6],
    ads: &[-65.5, 16., -22.2, 66.4],
    fire: &[-20.3, 21.6],
    vend: &[5.6],
    doors: &[-70.4, 70.4],
    signs: Boards {
        platform: &[-61.6, -5.2, 14.8, 56.],
        exit: &[-50.6, -22.2, 22.2, 50.6],
        led: &[-54.4, -11., 8.6, 53.2],
        dark: 0x696b6e,
        width: 1.7,
        tall: 0.44,
        deep: 0.3,
    },
};
/// Later boards hang at eye level.
const LATER: Style = Style {
    hood: Hood::Flat,
    plaque: Plaque { at: NAMES, w: 1.36, h: 1., y: 1.55, back: Some(0x34363a), tall: false },
    signs: Boards { dark: 0x2b2b31, width: 2.9, tall: 0.36, deep: 0.15, ..FIRST.signs },
    ..FIRST
};
#[allow(clippy::too_many_arguments)]
pub fn incheon1_interior(
    b: &Batch,
    st: &Platform,
    plan: &Plan,
    aprons: &[Apron],
    labels: &Signs,
    a: f64,
    z: f64,
    f: f64,
    y: f64,
) -> Stands {
    let style = if ("I112"..="I132").contains(&&*st.stop.code) { &FIRST } else { &LATER };
    if st.layout.as_deref() == Some("island") {
        return islands(b, st, aprons, labels, a, z, f, y, plan, style);
    }
    fit_out(b, st, aprons, labels, a, z, f, y, plan, style);
    Stands::default()
}
