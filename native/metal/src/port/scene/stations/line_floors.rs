//! `src/scene/stations/line-floors.ts`.
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::platform_finish::PAVING;
use crate::scene::stations::ansan_line::station_key;
use crate::scene::stations::hall_stands::plain_halls;
use crate::scene::stations::platform_form::Floor;

// Stone set into the platform floors of lines 3 and 4, read from the photographs
// listed in docs/seoul-line34-platforms.md. `u` runs from the platform edge
// inwards and is mirrored at the other edge. Widths come from the count of
// floor stones beside them, and the pitch along the track is an estimate.
struct Piece {
    /// Negative distances count from the middle outwards.
    u: [f64; 2],
    a: f64,
    z: f64,
    color: u32,
}
#[derive(Default)]
pub struct Pattern {
    /// Zero for strips that never end.
    period: f64,
    pieces: Vec<Piece>,
    /// Small tiles over the whole walkway and the colour laid on their map.
    tiles: Option<(Floor, u32)>,
    /// The tiles lie in stretches: repeat and length of each along the track, and
    /// what lies between them.
    stretch: Option<([f64; 2], Option<(Floor, u32)>)>,
    /// Plain slabs left along the edges beside the tiles.
    inset: Option<f64>,
    /// Limits of the tiles along the track.
    reach: Option<[f64; 2]>,
    /// A metal cover over the gap between two slabs: distance from the middle
    /// of the station and width.
    joint: Option<[f64; 2]>,
    /// Rings of paler stone, one beside the other along the platform.
    rings: Option<Rings>,
    /// Single stones laid corner on.
    diamonds: Option<Diamonds>,
    /// The pieces on small tiles are smooth stone instead of the same tiles.
    slabs: bool,
    /// Darker diamonds point to point along the platform, on tiles only.
    chain: Option<Chain>,
}
struct Chain {
    /// Distance of the tips from the edge.
    u: f64,
    color: u32,
    /// Half diagonals, one after the other along the track. The large ones are
    /// hollow over half their size.
    halves: &'static [f64],
}
/// Chang-dong (20118): two hollow diamonds eight tiles wide, then three of four
/// tiles, a run of small ones and three again. How many small ones is an
/// estimate, as they fade in the distance.
const CHAIN: [f64; 13] = [0.8, 0.8, 0.4, 0.4, 0.4, 0.2, 0.2, 0.2, 0.2, 0.2, 0.4, 0.4, 0.4];
/// Side of the small tiles that carry pieces of another colour.
const SETT: f64 = 0.2;
/// Lanes are counted from the one nearest the edge and rows along the track,
/// both in diagonals of one stone.
struct Diamonds {
    /// Distance of the first lane from the edge.
    u: f64,
    diagonal: f64,
    color: u32,
    cells: &'static [(u8, u8)],
}
/// Express Bus Terminal: one line of dark stones that steps to and fro across
/// the walkway, turning twice each way in nine rows.
const MEANDER: [(u8, u8); 25] = [
    (0, 0), (0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6), (0, 7),
    (1, 0), (2, 0), (2, 1), (2, 2), (3, 2), (4, 2),
    (4, 1), (4, 0), (4, 8), (4, 7), (4, 6), (4, 5),
    (3, 5), (2, 5), (2, 6), (2, 7), (1, 7),
];
/// Distance of the middle from the edge, outer radius, width and colour.
struct Rings {
    u: f64,
    r: f64,
    w: f64,
    color: u32,
}
impl Pattern {
    /// The patterned floor whose map the tiles share.
    pub fn floor(&self) -> Option<Floor> {
        self.tiles.map(|(floor, _)| floor)
    }
}
const BLACK: u32 = 0x3b3c3f;
/// Far side of a strip that meets its mirror image.
const MIDDLE: f64 = f64::INFINITY;
fn strip(l: f64, r: f64, a: f64, z: f64, color: u32) -> Piece {
    Piece { u: [l, r], a, z, color }
}
/// One bay of the fret at Dongguk University (849, 25014): a single pale band
/// that turns up, over, down, over and up again, with darker stone between.
/// The width is counted in floor stones, the length is an estimate.
fn fret(pale: u32, dark: u32) -> Vec<Piece> {
    let (w, at) = (0.28, 1.75);
    // First and last lane from the edge, across to, along from, along to.
    let pale = [[0., 5., 0., 0.2], [4., 5., 0.2, 2.], [0., 3., 0.4, 0.6], [2., 3., 0.6, 2.], [2., 5., 2., 2.2], [0., 1., 0.6, 2.4]].map(|p| (p, pale));
    let dark = [[0., 4., 0.2, 0.4], [3., 4., 0.4, 2.], [1., 2., 0.6, 2.2], [1., 5., 2.2, 2.4]].map(|p| (p, dark));
    pale.into_iter().chain(dark).map(|([l, r, a, z], color)| strip(at + l * w, at + r * w, a, z, color)).collect()
}
/// Darker stones in twos and threes, one stone out of step in every row.
fn chequer(dark: u32) -> Vec<Piece> {
    let mut pieces = vec![];
    for row in js::range(0., 6.) {
        for k in [0., 1.] {
            let u = 1.6 + (row * 0.8 + k * 1.6) % 3.2;
            if u < 4. {
                let color = if row % 2. == 1. { dark } else { dark + 0x0a0a0a };
                pieces.push(strip(u, js::min(4., u + 0.8), row * 0.8, row * 0.8 + 0.8, color));
            }
        }
    }
    pieces
}
fn loose(dark: u32) -> Vec<Piece> {
    [(1.6, 0.), (2.8, 0.8), (2., 1.6), (3.6, 2.), (1.6, 3.2), (3.2, 3.6), (2.4, 4.4)]
        .into_iter()
        .zip([dark + 0x080808, dark].into_iter().cycle())
        .map(|((u, d), color)| strip(u, u + 0.4, d, d + 0.4, color))
        .collect()
}
/// Namyeong: a field of slabs before every door, seven of them wide. Two rows of red-brown
/// ones lie along either side, mixed ones across the ends and grey ones in the middle
/// (471, 47567). The size is counted in slabs of 0.24 m.
fn door_field() -> Vec<Piece> {
    const BROWN: u32 = 0x6b5651;
    const OCHRE: u32 = 0x75695b;
    const SLAB: f64 = 0.24;
    const LONG: f64 = 2.7;
    let (u, a) = (1.4, (DOORS - LONG) / 2.);
    let at = |l: f64, r: f64, from: f64, to: f64, color: u32| strip(u + l * SLAB, u + r * SLAB, a + from, a + to, color);
    let sides = [(0., 2.), (5., 7.)].map(|(l, r)| at(l, r, 0., LONG, BROWN));
    let ends = [0., LONG - SLAB].into_iter().flat_map(|d| [at(2., 3., d, d + SLAB, BROWN), at(4., 5., d, d + SLAB, BROWN)]);
    let inner = [SLAB, LONG - 2. * SLAB].into_iter().flat_map(|d| [at(2., 3., d, d + SLAB, OCHRE), at(4., 5., d, d + SLAB, OCHRE)]);
    sides.into_iter().chain(ends).chain(inner).collect()
}
/// Doors of a car of 20 m lie five metres apart on average.
const DOORS: f64 = 5.;
pub fn floor_pattern(route: &str, id: &str) -> Option<Pattern> {
    let (period, pieces) = match station_key(route, id) {
        // Hongje: broken black strips beside both rows of columns.
        ("K3", "324") => (6.4, vec![strip(1.6, 1.95, 0., 2.6, BLACK),strip(1.6, 1.95, 3.2, 5.8, BLACK),strip(1.95, 2.35, 2.2, 2.6, 0x8d8c89)]),
        // Dongnimmun: a black meander of single stones between the columns.
        ("K3", "326") => (12.4, vec![strip(2.2, 3.4, 2.2, 2.6, BLACK),strip(2.2, 2.6, 2.6, 3.8, BLACK),strip(2.6, 3.4, 3.4, 3.8, BLACK),strip(3.8, 4.6, 3., 3.4, BLACK)]),
        // Daehwa and Suyu: single darker stones scattered along the walkway.
        ("K3", "309") => (4.8, loose(0x8f8a7f)),
        ("K4", "414") => (4.8, loose(0x8b8b87)),
        // Maebong: pale lines along the platform with small black insets.
        // Maebong: fields of seven by seven grey tiles between bands of pale stone,
        // which cross at a black one (#851). The bands are 0.16 wide there.
        ("K3", "343") => {
            const PALE: u32 = 0xcfccc4;
            let bands = [2.48, 4.08].into_iter().flat_map(|u| [strip(u, u + 0.2, 0., 0.2, 0x3a3c40), strip(u, u + 0.2, 0.2, 1.6, PALE)]);
            let cross = [(1.28, 2.48), (2.68, 4.08), (4.28, 9.)].map(|(l, r)| strip(l, r, 0., 0.2, PALE));
            let pieces = bands.chain(cross).collect();
            return Some(Pattern { period: 1.6, pieces, tiles: Some((Floor::Setts, 0xbdb8af)), inset: Some(1.28), slabs: true, ..Pattern::default() });
        }
        ("K3", "332") => (2.4, fret(0xa58f79, 0x85888c)),
        ("K3", "333") => (4.8, chequer(0x77766f)),
        // Geumho: dark bars across the walkway.
        ("K3", "334") => (1.6, vec![strip(1.6, 3.4, 0., 0.8, 0x8b8a84)]),
        ("K3", "323") => (4.8, chequer(0x9b9b99)),
        // Yeongdeungpo-gu Office: slate and ochre patches among small olive tiles
        // (5520, 5974, 38073). Their order is an estimate.
        ("K5" | "K5M", "523") if !plain_halls() => {
            let slate = [[1.6, 2.4, 0., 1.2], [3.2, 4., 3.6, 4.8], [1.2, 2., 7.2, 8.4], [4., 4.8, 9.6, 10.8]].map(|p| (p, 0x6f7480));
            let ochre = [[2.8, 3.2, 1.2, 1.8], [1.6, 2., 4.8, 5.4], [3.6, 4., 6.6, 7.2], [2.4, 2.8, 10.2, 10.8]].map(|p| (p, 0xb08a5c));
            (12., slate.into_iter().chain(ochre).map(|([l, r, a, z], color)| strip(l, r, a, z, color)).collect())
        }
        // Gwangnaru: single brown and grey tiles among the beige ones (918, 21378, 29666).
        ("K5" | "K5M", "546") if !plain_halls() => {
            let brown = [(1.5, 0.), (3.3, 1.8), (2.1, 5.1), (3.9, 7.5)].map(|p| (p, 0x7d6a62));
            let grey = [(2.7, 0.9), (1.8, 3.3), (3., 6.3), (1.5, 8.4)].map(|p| (p, 0x8f8d88));
            (9.6, brown.into_iter().chain(grey).map(|((u, d), color)| strip(u, u + 0.3, d, d + 0.3, color)).collect())
        }
        // Jongno 3-ga: a dark strip outside each row of columns.
        ("K3", "329") => (0., vec![strip(1.4, 1.75, 0., 0., 0x6a6a6c)]),
        // Dogok: pale stones along the middle of grey ones (804, 24966).
        ("K3", "344") => (0., vec![strip(2.5, 2.95, 0., 0., 0xc9bcb0)]),
        ("K3", "330") => (4.8, chequer(0x8f8e8b)),
        // Suseo: brown bars across the walkway.
        ("K3", "349") => (9.4, vec![strip(1.1, 5., 0., 0.3, 0x9a6f58)]),
        // Seoul Racecourse Park: orange granite among beige slabs.
        ("K4", "436") => (4.8, chequer(0xb8936f)),
        ("K1" | "K1S", "134") if !WEB_LOOK => (DOORS, door_field()),
        // Daebang: pressed dark tiles of 0.2 m from the studs on, slabs only along the edge (476).
        ("K1" | "K1S", "137") if !WEB_LOOK => {
            return Some(Pattern { tiles: Some((Floor::Setts, 0x625b58)), ..Pattern::default() });
        }
        // Byeongjeom: a square of four by four slabs in the middle of the platform before every
        // door, brown around four grey ones (800).
        ("K1S" | "K1D", "P157") if !WEB_LOOK => {
            const BROWN: u32 = 0x84746a;
            let a = (DOORS - 2.4) / 2.;
            (DOORS, vec![strip(-1.2, -0.6, a, a + 2.4, BROWN), strip(-0.6, 0., a, a + 0.6, BROWN), strip(-0.6, 0., a + 1.8, a + 2.4, BROWN)])
        }
        // Baengma: dark slabs behind the yellow studs, some three and a half metres
        // long (353). Their spacing along the track is an estimate.
        ("Kc" | "KcS", "K324") => (9., vec![strip(1.45, 2.05, 0., 3.6, 0x55565a)]),
        // Yadang: short dark bars across the middle of the walkway (18935).
        ("Kc" | "KcS", "K328") => (1.8, vec![strip(2.4, 4.7, 0., 0.2, 0x4c4e55)]),
        // Daeseong-ri: dark bars right across the middle of the walkway, every
        // other one shorter (26757, 27834).
        ("Kf" | "KfG", "P131") => (3.6, vec![strip(2.1, MIDDLE, 0., 0.6, 0x6b6c70), strip(2.7, MIDDLE, 1.8, 2.4, 0x6b6c70)]),
        // Gapyeong: a dark line runs the whole platform on both sides of the
        // columns (26912, 34870, 54120).
        ("Kf" | "KfG", "P134") => (0., vec![strip(-1.02, -0.76, 0., 0., 0x55565b)]),
        // Cheongnyangni: four dark stones out of step in two rows, again and again
        // along the walkway (4223, 19368). The spacing is an estimate.
        ("Kc" | "Kf" | "KfG", "K117") => {
            let stone = |u: f64, a: f64| strip(u, u + 0.6, a, a + 0.6, 0x5b6165);
            (14.4, vec![stone(2.4, 0.), stone(3.6, 0.), stone(3., 0.6), stone(4.2, 0.6)])
        }
        ("K4", "417") => (4.8, chequer(0xb8aea9)),
        // Hansung University: a grey grid.
        ("K4", "419") => (6.4, vec![strip(1.2, 1.6, 0., 6.4, 0x84858a),strip(1.6, 4.4, 0., 0.4, 0x84858a)]),
        ("K4", "421") => (0., vec![strip(1.65, 2.1, 0., 0., 0xbdb4a9)]),
        ("K4", "420") => (4.8, loose(0x74726e)),
        ("K4", "433") => (0., vec![strip(4.05, 4.45, 0., 0., 0xd8cfc6)]),
        // Side platforms. Pieces past the wall are cut.
        ("K3", "318") => (4.8, chequer(0x968b86)),
        // Ilsan line: pink granite among the grey stones.
        ("K3", "310") => (4.8, chequer(0xb49a8f)),
        ("K3", "311") => (4.8, chequer(0xb0978c)),
        ("K3", "312") => (4.8, chequer(0xb39e94)),
        ("K3", "313") => (4.8, chequer(0xb2947f)),
        // Nowon: beige tiles of 0.2 m with brown ones in blocks of three by three
        // towards the wall (#18619).
        ("K4", "411") => {
            let pieces = [(3.6, 0., 3., 3.), (3.6, 1.2, 3., 7.), (3., 1.4, 3., 3.), (4.2, 2.4, 3., 3.), (4.6, 0.8, 3., 3.), (3., 3.4, 3., 3.), (3.6, 3.8, 3., 3.)]
                .map(|(u, d, w, l)| strip(u, u + w * SETT, d, d + l * SETT, 0x94755f));
            return Some(Pattern { period: 4.8, pieces: pieces.into(), tiles: Some((Floor::Setts, 0xc3b19c)), ..Pattern::default() });
        }
        // Chang-dong: grey tiles of 0.2 m, with a chain of darker diamonds along
        // the middle of the walkway (#20118, #4201).
        ("K4", "412") => {
            let chain = Some(Chain { u: 3.08, color: 0x9a938a, halves: &CHAIN });
            let period = 2. * CHAIN.iter().sum::<f64>();
            return Some(Pattern { period, tiles: Some((Floor::Setts, 0xc2bcb3)), chain, ..Pattern::default() });
        }
        ("K4", "410") => (4.8, chequer(0x8a7365)),
        // Buramsan: pale slabs down the middle. Dark ones step in and out along the
        // studs, and a second band runs by the wall (#28493, #27849).
        ("K4", "409") => (3.6, vec![
            strip(1.2, 1.8, 0., 1.2, 0x6b7077),
            strip(1.8, 2.4, 0.6, 1.8, 0x5f6264),
            strip(1.2, 1.8, 1.8, 2.4, 0x5f6264),
            strip(1.8, 2.7, 2.4, 3., 0x777b80),
            strip(1.2, 1.8, 3., 3.6, 0x6b7077),
            strip(4.6, 5.7, 0., 1.8, 0x75777a),
            strip(5.2, 5.7, 1.8, 3.6, 0x6b6e72),
        ]),
        // Bulgwang: bars of darker stone in two staggered rows.
        ("K3", "322") => (2.4, vec![strip(1.2, 3., 0., 1.2, 0x767470),strip(3., 5.7, 1.2, 2.4, 0x767470)]),
        // Express Bus Terminal: dark stones laid corner on, in a stepped line
        // (26368, 26380, 27579). Read from 27579, the stone is about 0.42 m
        // across. That size and the distance from the edge are estimates.
        ("K3", "339") => {
            let diamonds = Diamonds { u: 1.5, diagonal: 0.6, color: 0x4a4b4f, cells: &MEANDER };
            return Some(Pattern { period: 5.4, diamonds: Some(diamonds), ..Pattern::default() });
        }
        ("K3", "335") => (4.8, chequer(0x86857f)),
        // Yangjae: stepped patches between the edge and the walkway.
        ("K3", "342") => (4.8, vec![strip(1.2, 1.8, 0., 1.6, 0x8f867b),strip(1.8, 2.4, 0.8, 2.4, 0x8f867b),strip(2.4, 3., 1.6, 3.2, 0x8f867b)]),
        // Daecheong: orange tiles along the wall, half a metre in front of it.
        ("K3", "347") => (0., vec![strip(4.75, 5.25, 0., 0., 0xb86a3c)]),
        ("K3", "341") => (4.8, loose(0x8c8e8c)),
        // Seoul Nat'l Univ. of Education: pale bars across dark speckled granite.
        ("K3", "340") => (3.2, vec![strip(1.6, 4.4, 0., 0.6, 0xc3c0b9), strip(1.6, 2.2, 0.6, 3.2, 0xb2afa9)]),
        // Jichuk: a brighter green lane along the doors.
        ("K3", "319") => (0., vec![strip(1.1, 2.5, 0., 0., 0x4c7c62)]),
        // Irwon: white tiles in grey frames.
        // Irwon: fields of white tiles, two and nine wide, between smooth dark stone.
        // A row of single tiles crosses between two dark bands (#805, #28446). How
        // often is an estimate.
        ("K3", "348") => {
            const DARK: u32 = 0x7b7977;
            const EVERY: f64 = 4.2;
            let along = [(1.2, 1.4), (1.8, 2.2), (4., 4.4), (4.8, 9.)].map(|(l, r)| strip(l, r, 0., EVERY, DARK));
            let across = [(1.4, 1.8), (2.2, 4.), (4.4, 4.8)].into_iter().flat_map(|(l, r)| [0., 0.4].map(|d| strip(l, r, d, d + 0.2, DARK)));
            let pieces = along.into_iter().chain(across).collect();
            return Some(Pattern { period: EVERY, pieces, tiles: Some((Floor::Setts, 0xd6d8d7)), inset: Some(1.4), slabs: true, ..Pattern::default() });
        }
        // Garak Market: black bars out of step.
        ("K3", "350") => (4.8, vec![strip(1.2, 3.4, 0., 0.3, 0x45464a),strip(2.6, 5., 2.4, 2.7, 0x45464a)]),
        // National Police Hospital and Ogeum: a narrow line runs along the platform
        // inside the doors (18762, 28548, 24704, 28468). Its distance and width are
        // estimates.
        ("K3", "351") => (9.4, vec![strip(1.1, 5.7, 0., 0.6, 0x434449), strip(1.8, 1.92, 0., 9.4, 0x6c6e70)]),
        ("K3", "352") => (0., vec![strip(1.8, 1.92, 0., 0., 0x6c6e70)]),
        // Ichon: dark granite panels between pale bars, as long as five slabs.
        ("K4", "430") => (3.2, vec![strip(1.7, 4.1, 0., 2.6, 0x85847f)]),
        // Dongjak: two staggered rows of dark stones across a cream floor,
        // then plain rows (26232, 28624).
        ("K4", "431") => (3.6, vec![strip(1.6, 2.4, 0., 0.6, 0x85837f),strip(3.2, 4., 0., 0.6, 0x7b7a77),strip(0.9, 1.6, 0.6, 1.2, 0x7b7a77),strip(2.4, 3.2, 0.6, 1.2, 0x85837f)]),
        // Miasageori: a small dark stone at the corner of every beige tile, each
        // row one stone further on (#21423, #24771).
        ("K4", "416") if !plain_halls() => {
            // Only some stretches have the dark stones (#853, #25541). Their length is an estimate.
            let stretch = Some(([28.2, 9.4], Some((Floor::Quarry, 0xffffff))));
            return Some(Pattern { tiles: Some((Floor::Stepped, 0xffffff)), stretch, ..Pattern::default() });
        }
        ("K4", "416") => {
            let stones = |a: f64| [1.4, 2.2, 3., 3.8].map(|u| strip(u + a, u + a + 0.2, a, a + 0.2, 0x6f6a66));
            (0.8, [0., 0.4].into_iter().flat_map(stones).collect())
        }
        // Chongshin University: pale green stones among the grey ones.
        ("K4", "432") => (6.4, vec![strip(1.2, 2., 0., 0.4, 0xa3bba8),strip(2.4, 2.8, 0., 1.2, 0xa3bba8),strip(1.6, 2.4, 2.4, 2.8, 0xa3bba8),strip(3.2, 3.6, 2., 3.2, 0xa3bba8),strip(2.4, 3.2, 4., 4.4, 0xa3bba8),strip(1.2, 1.6, 4.4, 5.6, 0xa3bba8)]),
        // Mia: a dark band beside the yellow studs that steps inwards and breaks off.
        ("K4", "415") => (6.4, vec![strip(1.15, 1.5, 0., 2.4, 0x55565a),strip(1.35, 1.7, 2.4, 2.8, 0x55565a),strip(1.55, 1.9, 2.8, 5.2, 0x55565a)]),
        // Namtaeryeong: dark open squares one behind the other (24707).
        ("K4", "434") => (4.8, vec![strip(1.6, 3.6, 0., 0.8, 0x777674),strip(2.8, 3.6, 0.8, 2.4, 0x777674),strip(1.6, 3.6, 2.4, 3.2, 0x777674)]),
        // Seoul Grand Park: pale rings side by side along the columns (#30032).
        ("K4", "437") => {
            let rings = Rings { u: 4.2, r: 1.5, w: 0.34, color: 0xcbbba9 };
            return Some(Pattern { period: 3.1, rings: Some(rings), ..Pattern::default() });
        }
        ("K4", "435") => (4.8, chequer(0x70736e)),
        ("K4", "442") => (4.8, vec![strip(2.8, 3., 0., 4.8, 0x7d7e80),strip(1.1, 2.8, 0., 0.2, 0x7d7e80),strip(3., 5.7, 0., 0.2, 0x7d7e80)]),
        ("K4", "425") => (0., vec![strip(2.3, 2.7, 0., 0., 0x7d7d7c)]),
        // Seoul Station: a dark line along pale slabs, as renewed by 2018.
        // Between the two lines lie fields of slanting black and grey bars (#27430,
        // #27451, #27452). Their length and spacing are estimates.
        ("K4", "426") => {
            return Some(Pattern {
                pieces: vec![strip(2.3, 2.55, 0., 0., 0x434547)],
                tiles: Some((Floor::Weave, 0xffffff)),
                stretch: Some(([18.8, 8.4], None)),
                inset: Some(2.6),
                ..Pattern::default()
            });
        }
        // Sinyongsan: grey frames round a paler middle, and a dark bar across (#27511).
        ("K4", "429") => (9.4, vec![strip(1.7, 1.9, 0., 2.8, 0x77756f),strip(3.9, 4.1, 0., 2.8, 0x77756f),strip(1.9, 3.9, 0., 0.2, 0x77756f),strip(1.9, 3.9, 2.6, 2.8, 0x77756f),strip(1.9, 2.4, 0.2, 2.6, 0xa09e9a),strip(3.4, 3.9, 0.2, 2.6, 0xa09e9a),strip(2.4, 3.4, 0.2, 0.7, 0xa09e9a),strip(2.4, 3.4, 2.1, 2.6, 0xa09e9a),strip(1.2, 5.7, 6., 6.4, 0x8d8a84)]),
        // Dongdaemun History & Culture Park: pink granite lanes.
        ("K4", "422") => (0., vec![strip(1.5, 2.1, 0., 0., 0xb3988a), strip(3.6, 4.2, 0., 0., 0xb3988a)]),
        // Chungmuro: dark bars across the platform. Their spacing is an estimate.
        ("K4", "423") => (9.4, vec![strip(1.2, 5.7, 0., 0.4, 0x7d7c77)]),
        // Yongmun: dark slabs beside the middle of the walkway and a metal cover
        // across the platform (20481). Wondeok has the cover on plain slabs (1971),
        // and Gangmae the cover alone (25245, 39447). Spacing and position are
        // estimates.
        ("Kc", "K136") => return Some(Pattern { joint: Some([-14.6, 0.09]), ..Pattern::default() }),
        ("Kc", "K137") => {
            let pieces = vec![strip(1.5, 2.7, 0., 0.6, 0x66676b), strip(2.4, 3.6, 3.6, 4.2, 0x66676b)];
            return Some(Pattern { period: 7.2, pieces, joint: Some([-14.6, 0.22]), ..Pattern::default() });
        }
        ("Kc" | "KcS", "K319") => return Some(Pattern { joint: Some([-14.6, 0.28]), ..Pattern::default() }),
        // Sangnoksu and Gojan: green tiles with nested octagons.
        ("K4", "448") => return Some(Pattern { tiles: Some((Floor::Octagon, 0x9faa97)), ..Pattern::default() }),
        ("K4", "451") => return Some(Pattern { tiles: Some((Floor::Octagon, 0xb0c0aa)), ..Pattern::default() }),
        // Ansan: the same tiles down the middle of one half, plain slabs elsewhere.
        // Which half they lie in is an estimate.
        ("K4", "453") => return Some(Pattern { tiles: Some((Floor::Octagon, 0xaab09f)), inset: Some(2.1), reach: Some([-96., 8.]), ..Pattern::default() }),
        _ => return None,
    };
    Some(Pattern { period, pieces, ..Pattern::default() })
}

/// Lay the pattern between `a` and `z`. `origin` and `light` are those of the
/// paving below. `wall` is the closed side of a side platform, which has only
/// one edge to measure from.
#[allow(clippy::too_many_arguments)]
pub fn lay_floor(
    b: &Batch,
    pattern: &Pattern,
    a: f64,
    z: f64,
    [left, right]: [f64; 2],
    f: f64,
    origin: f64,
    light: &dyn Fn(f64, f64, f64) -> f64,
    wall: f64,
) {
    let h = f + 0.004;
    // Pieces on small tiles are of the same tiles and end at their joints.
    let setts = pattern.tiles.filter(|(floor, _)| *floor == Floor::Setts).map(|(floor, _)| {
        let (inset, pitch) = (pattern.inset.unwrap_or(1.08), floor.pitch());
        // The tiles start whole at the doors, so they are counted from there.
        let first = if wall >= 0. {
            left + inset
        } else {
            right - inset - js::ceil((right - left - inset) / pitch) * pitch
        };
        (floor.material(), first, js::round(origin / pitch) * pitch, pitch)
    });
    let lay = |l: f64, r: f64, from: f64, to: f64, color: u32| {
        if let Some((key, first, start, pitch)) = setts {
            let [l, r] = [l, r].map(|x| first + js::round((x - first) / SETT) * SETT);
            let r = js::min(r, right - 0.12);
            if r - l < 0.05 {
                return;
            }
            let finish = Sweep { lum: Some(light), uv_origin: start, u_start: l - first, ..Default::default() };
            let (key, pitch) = if pattern.slabs { (PAVING, 1.6) } else { (key, pitch) };
            b.sweep_with(key, from, to, &[P3(l, h + 0.003, 1.1), P3(r, h + 0.003, 1.1)], color, pitch, 1.55, finish);
            return;
        }
        let finish = Sweep { lum: Some(light), uv_origin: origin, ..Default::default() };
        b.sweep_with(PAVING, from, to, &[P3(l, h, 1.16), P3(r, h, 1.16)], color, 1.6, 1.55, finish);
    };
    let place = |&Piece { u: [l, far], color, .. }: &Piece, from: f64, to: f64| {
        // Leave the middle clear where the platform tapers, and stop at a wall.
        let closed = wall != 0.;
        let half = (right - left) / 2.;
        if l < 0. {
            for s in [-1., 1.] {
                let [p, q] = [l, far].map(|u| left + half - s * u);
                lay(js::min(p, q), js::max(p, q), from, to, color);
            }
            return;
        }
        let r = match (closed, far == MIDDLE) {
            (true, _) => js::min(far, right - left - 0.12),
            (false, true) => half,
            (false, false) => far,
        };
        if r - l < 0.1 || r > half && !closed {
            return;
        }
        if wall >= 0. {
            lay(left + l, left + r, from, to, color);
        }
        if wall <= 0. {
            lay(right - r, right - l, from, to, color);
        }
    };
    if let Some([shift, width]) = pattern.joint {
        let (at, half) = (origin + shift, width / 2.);
        if at - half > a && at + half < z {
            let y = h + 0.003;
            let corners = [(at - half, left + 0.4), (at + half, left + 0.4), (at + half, right - 0.4), (at - half, right - 0.4)];
            let [p, q, r, s] = corners.map(|(d, x)| b.coord(d, x, y));
            b.quad(Mat::STEEL, p, q, r, s, 0xa9acad, 1.);
        }
    }
    if let Some((floor, color)) = pattern.tiles {
        let inset = pattern.inset.unwrap_or(1.08);
        let l = left + if wall >= 0. { inset } else { 0.12 };
        let r = right - if wall <= 0. { inset } else { 0.12 };
        let [a, z] = pattern.reach.map_or([a, z], |[from, to]| [js::max(a, origin + from), js::min(z, origin + to)]);
        let cover = |floor: Floor, color: u32, a: f64, z: f64| {
            if z - a < 0.1 || r - l < 0.4 {
                return;
            }
            let pitch = floor.pitch();
            let u_start = setts.map_or(0., |(_, first, ..)| l - first);
            let finish = Sweep { lum: Some(light), uv_origin: js::round(origin / pitch) * pitch, u_start, ..Default::default() };
            let row = [P3(l, h, 1.1), P3((l + r) / 2., h, 1.1), P3(r, h, 1.1)];
            b.sweep_with(floor.material(), a, z, &row, color, pitch, 1.55, finish);
        };
        if let Some(([every, long], rest)) = pattern.stretch {
            let first = js::floor((a - origin) / every);
            for base in js::range(first, f64::INFINITY).map(|k| origin + k * every).take_while(|base| *base < z) {
                cover(floor, color, js::max(a, base), js::min(z, base + long));
                if let Some((floor, color)) = rest {
                    cover(floor, color, js::max(a, base + long), js::min(z, base + every));
                }
            }
        } else {
            cover(floor, color, a, z);
        }
    }
    let period = pattern.period;
    if period == 0. {
        return pattern.pieces.iter().for_each(|s| place(s, a, z));
    }
    let first = js::floor((a - origin) / period);
    for base in js::range(first, f64::INFINITY).map(|k| origin + k * period).take_while(|base| *base < z) {
        if let Some(Rings { u, r, w, color }) = pattern.rings {
            let n = 14.;
            for x in [(wall >= 0.).then_some(left + u), (wall <= 0.).then_some(right - u)].into_iter().flatten() {
                for i in js::range(0., n) {
                    let (s, e) = (2. * PI * i / n, 2. * PI * (i + 1.) / n);
                    let d = base + r + js::cos((s + e) / 2.) * r;
                    if d < a || d > z {
                        continue;
                    }
                    let at = |t: f64, q: f64| b.coord(base + r + js::cos(t) * q, x + js::sin(t) * q, h);
                    b.quad(PAVING, at(s, r), at(e, r), at(e, r - w), at(s, r - w), color, 1.6);
                }
            }
        }
        if let Some(Diamonds { u, diagonal, color, cells }) = pattern.diamonds {
            let half = diagonal / 2.;
            for &(lane, row) in cells {
                let d = base + half + f64::from(row) * diagonal;
                let q = u + f64::from(lane) * diagonal;
                // A stone belongs to the section that holds its middle.
                if d < a || d >= z || q + half > if wall == 0. { (right - left) / 2. } else { right - left - 0.12 } {
                    continue;
                }
                for x in [(wall >= 0.).then_some(left + q), (wall <= 0.).then_some(right - q)].into_iter().flatten() {
                    let [p, r, s, t] = [(half, 0.), (0., half), (-half, 0.), (0., -half)].map(|(dd, dx)| b.coord(d + dd, x + dx, h));
                    b.quad(PAVING, p, r, s, t, color, 1.6);
                }
            }
        }
        let base = if setts.is_some() { js::round(base / SETT) * SETT } else { base };
        if let (Some(Chain { u, color, halves }), Some((key, first, start, pitch))) = (&pattern.chain, setts) {
            let mut from = base;
            for &half in *halves {
                let d = from + half;
                from += 2. * half;
                // A diamond belongs to the section that holds its middle.
                if d < a || d >= z || u + half > if wall == 0. { (right - left) / 2. } else { right - left - 0.12 } {
                    continue;
                }
                let hole = if half > 0.6 { half / 2. } else { 0. };
                for x in [(wall >= 0.).then_some(left + u), (wall <= 0.).then_some(right - u)].into_iter().flatten() {
                    let x = first + js::round((x - first) / SETT) * SETT;
                    let paint = tint(*color, 1.1 * light(d, x, h));
                    let tips = [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)];
                    let at = |(dd, dx): (f64, f64), q: f64| {
                        let (d, x) = (d + dd * q, x + dx * q);
                        (b.coord(d, x, h + 0.003), [(x - first) / pitch, (d - start) / pitch])
                    };
                    for i in 0..4 {
                        let (p, q) = (tips[i], tips[(i + 1) % 4]);
                        let ring = [at(p, half), at(q, half), at(q, hole), at(p, hole)];
                        let [k, l, m, _] = ring.map(|(v, _)| v);
                        let up = (l.z - k.z) * (m.x - l.x) - (l.x - k.x) * (m.z - l.z);
                        b.quad_uv(key, if up < 0. { [ring[1], ring[0], ring[3], ring[2]] } else { ring }, paint);
                    }
                }
            }
        }
        // Pieces are cut at the ends of a section, so neighbours never overlap.
        for s in &pattern.pieces {
            let from = js::max(a, base + s.a);
            let to = js::min(z, base + s.z);
            if to - from > 0.05 {
                place(s, from, to);
            }
        }
    }
}
