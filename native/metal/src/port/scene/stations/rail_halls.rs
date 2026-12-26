//! Ticket halls of the Gyeongui-Jungang and Gyeongchun lines, read off
//! photographs of the stations.
//!
//! The plan is the shared one of concourse.rs. This adds what these halls have
//! in common and the others lack: a screen of glass behind the gates, two
//! departure boards side by side, blue boards without line discs, all-yellow
//! boards to the way out and a long case of notices. The coloured belts, the
//! facing of the walls, the ceiling and the number of ticket machines differ
//! from station to station. Heights and widths are estimates from doors,
//! gates and extinguishers in the same pictures.
use crate::canvas::{Pen, canvas_map};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::{Hall, Pattern, arrow, rect, write};
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use super::arex_parts::skylight;
use std::sync::Arc;

/// Ends of the housings of the gates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ends {
    /// Blue ends on a pale grey body (31435, 25605, 31730).
    #[default]
    Blue,
    /// Brushed steel under a blue top, on the Gyeongchun Line (25614, 31512).
    Steel,
    /// Steel under a blue top, blue at the wide gate only (31235).
    Wide,
    /// A blue rim all round the steel (32931, 32939, 31402).
    Rim,
    /// Pale blue ends and rims (31780, 42280).
    Sky,
    /// Navy round the steel, red flaps in the sides and one navy bow over the
    /// entry, on Line 1 (31596, 31583, 35742, 30845).
    Navy,
}
#[derive(Clone, Copy, Debug)]
pub struct RailHall {
    pub ends: Ends,
    pub cladding: Option<Wall>,
    /// Middles of the coloured belts on the walls and round columns.
    pub belts: &'static [f64],
    /// Glass from wall to wall behind the gates.
    pub screen: bool,
    /// Round bosses pressed into the ceiling panels.
    pub boss: bool,
    /// Dark strips along the ceiling.
    pub ribs: Option<u32>,
    pub machines: f64,
    /// Runner on the way out.
    pub runner: Option<u32>,
    /// Wall and columns, where nearer photographs correct concourse.json.
    pub wall: Option<u32>,
    pub post: Option<u32>,
    /// The columns are painted, not sheathed in metal.
    pub painted: bool,
    /// Paving, where nearer photographs correct concourse.json.
    pub floor: Option<u32>,
    pub inlay: Option<u32>,
    pub pattern: Option<Pattern>,
    /// Side of small dark stones at the corners of the slabs.
    pub spot: Option<f64>,
    pub square: bool,
    /// The room is spanned from wall to wall.
    pub clear: bool,
    /// What the high part outside the gates has overhead.
    pub over: Option<Over>,
}
/// Roofs of the high rooms. The common bridge leaves them 4.05 m, so they are
/// flatter and lower than photographed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Over {
    /// Glass behind a grid of this colour.
    Sky(u32),
    /// White lattice girders.
    Trusses,
    /// Deep white beams with a row of round holes.
    Beams,
}
const PLAIN: RailHall = RailHall {
    ends: Ends::Blue,
    cladding: None,
    belts: &[],
    screen: false,
    boss: false,
    ribs: None,
    machines: 2.,
    runner: None,
    wall: None,
    post: None,
    painted: false,
    floor: None,
    inlay: None,
    pattern: None,
    spot: None,
    square: false,
    clear: false,
    over: None,
};
const NEW: RailHall = RailHall { ends: Ends::Steel, ..PLAIN };
const STONE: Option<Wall> = Some(Wall::Speckle);
const SHEET: Option<Wall> = Some(Wall::Sheet);

pub fn rail_hall(line: &str, id: &str) -> Option<RailHall> {
    if line.starts_with("Kf") {
        return Some(match id {
            // White enamel with two belts, a pale grey floor with slim dark slabs and
            // no columns (25397, 26903, 32847, 40241; 29661, 31602; 37135).
            "P122" => RailHall {
                cladding: SHEET,
                belts: &[0.62, 2.1],
                boss: true,
                // Set by the ratio of the picture n3-sn-f to photograph 25397.
                wall: Some(0xe6ebe6),
                floor: Some(0xcdc3b8),
                inlay: Some(0x3b3b3d),
                pattern: Some(Pattern::Splints),
                clear: true,
                ..NEW
            },
            "P125" => RailHall { cladding: SHEET, belts: &[0.85, 2.3], screen: true, ..NEW },
            "P126" => RailHall { cladding: SHEET, belts: &[0.7, 2.3], ..NEW },
            // One belt at the height of the hand (31521, 37272; 37236, 6038).
            "P127" => RailHall { cladding: SHEET, belts: &[1.12], screen: true, ..NEW },
            "P133" => RailHall { cladding: SHEET, belts: &[1.2], screen: true, ..NEW },
            // 31989, 29943 and 25412, 28262.
            "P123" => RailHall { cladding: STONE, ..NEW },
            "P124" => RailHall { cladding: STONE, screen: true, machines: 4., ..NEW },
            // 26904, 30602, 32905.
            "P128" => RailHall { cladding: STONE, screen: true, boss: true, machines: 4., post: Some(0x918f8a), ..NEW },
            // 32669, 30429.
            "P130" => RailHall { cladding: STONE, screen: true, ..NEW },
            // 19385, 29621.
            "P131" => RailHall { cladding: STONE, screen: true, machines: 1., clear: true, pattern: Some(Pattern::Net), ..NEW },
            // 31516, 37251.
            "P132" => RailHall { cladding: SHEET, screen: true, ribs: Some(0x6a6d70), post: Some(0xcfd5d8), floor: Some(0xc4bcae), ..NEW },
            // 31512, 29616, 26907.
            "P134" => RailHall { cladding: STONE, screen: true, machines: 4., ..NEW },
            // 31632, 29679.
            "P135" => RailHall { cladding: STONE, ..NEW },
            // 31629, 29677 and 31625, 37608.
            "P136" => RailHall { cladding: STONE, screen: true, ..NEW },
            // Two fields of pressed panels lie in its ceiling (52858); 29676.
            "P137" => RailHall { cladding: STONE, screen: true, boss: true, clear: true, floor: Some(0xb4afa6), inlay: Some(0x3c3d40), pattern: Some(Pattern::Motley), ..NEW },
            // 31620, 29675. Two machines (23672), pressed panels overhead (25452) and
            // a red carpet (31621, 37600).
            "P138" => RailHall { cladding: STONE, boss: true, runner: Some(0x9c2f31), ..NEW },
            // 26908, 29674, 31616.
            "P139" => RailHall { cladding: STONE, boss: true, ..NEW },
            // 26909, 32916.
            "P140" => RailHall { cladding: SHEET, screen: true, machines: 4., clear: true, over: Some(Over::Beams), ..NEW },
            // Shared with the Gyeongui-Jungang Line, see below.
            "K117" => RailHall { cladding: SHEET, machines: 4., ..NEW },
            // Blue ends (32677, 39921), unlike the steel ones beside it.
            "K119" => RailHall { ends: Ends::Blue, cladding: SHEET, wall: Some(0xdcdad2), post: Some(0xbfb299), belts: &[1.05], ..NEW },
            "K120" => RailHall { cladding: SHEET, boss: true, machines: 4., post: Some(0xc4bfb3), ..NEW },
            _ => NEW,
        });
    }
    if !line.starts_with("Kc") {
        return None;
    }
    Some(match id {
        // Bricks of baked clay along the passage (29909, 19656).
        "K111" => RailHall { cladding: STONE, wall: Some(0xb0673f), floor: Some(0xc9bda8), ..PLAIN },
        // Pinkish granite, dark speckled paving and no columns (19664, 30444).
        "K113" => RailHall { cladding: STONE, machines: 3., runner: Some(0x7d1f2c), clear: true, ..PLAIN },
        // 30433, 26876: two rows of thick round columns in beige, white panels.
        "K119" => RailHall { cladding: SHEET, wall: Some(0xdcdad2), post: Some(0xbfb299), belts: &[1.05], ..PLAIN },
        // Grey panels, steel columns, black strips in the floor (26872, 42005, 40120).
        // Steel ends under a blue top (26629, 40119).
        "K117" => RailHall { ends: Ends::Steel, cladding: SHEET, machines: 4., ..PLAIN },
        // Discs pressed into the ceiling, white panels (28017), steel gates (26877).
        "K120" => RailHall { ends: Ends::Steel, cladding: SHEET, boss: true, machines: 4., post: Some(0xc4bfb3), ..PLAIN },
        // Square white tiles, pale green enamel round the columns and grey paving
        // (31723, 37828).
        "K125" => RailHall { cladding: Some(Wall::Square), painted: true, ..PLAIN },
        // 31794, 38015.
        "K127" => RailHall { cladding: STONE, ..PLAIN },
        // 31051, 36215: gates and pale blue panels in the manner of Line 8, on the
        // columns as well (29292, 36219).
        "K123" => RailHall { ends: Ends::Steel, cladding: SHEET, wall: Some(0xacc3d1), post: Some(0xbccbd4), painted: true, ..PLAIN },
        // 31435, 29564, 31436: square columns of grey stone.
        "K126" => RailHall { cladding: SHEET, screen: true, post: Some(0xa3a4a3), square: true, ..PLAIN },
        // 31790, 28741 and 31784, 37981.
        "K128" => RailHall { cladding: STONE, screen: true, inlay: Some(0x3b3d42), pattern: Some(Pattern::Blocks), ..PLAIN },
        "K130" => RailHall { cladding: STONE, screen: true, ..PLAIN },
        // Speckled stone on the walls, panels round the columns (37991, 37993, 37996;
        // 31787, 31788).
        "K129" => RailHall { cladding: STONE, ..PLAIN },
        // Small rooms without columns (31780, 29793; 31777, 20205; 31775, 29788).
        "K131" => RailHall { ends: Ends::Sky, cladding: STONE, clear: true, ..PLAIN },
        "K132" | "K133" => RailHall { ends: Ends::Rim, cladding: STONE, screen: true, clear: true, ..PLAIN },
        // 31770, 20206; 31766; 31761, 29781; 32909, 30604.
        "K134" | "K136" => RailHall { ends: Ends::Rim, cladding: STONE, screen: true, ..PLAIN },
        "K135" => RailHall { ends: Ends::Rim, cladding: SHEET, screen: true, ..PLAIN },
        // Its black bands are in jungang_sites.rs (32909, 40336).
        "K137" => RailHall { ends: Ends::Rim, cladding: SHEET, screen: true, pattern: Some(Pattern::Plain), ..PLAIN },
        // 30987, 29246.
        "K318" => RailHall { ends: Ends::Rim, cladding: STONE, screen: true, clear: true, ..PLAIN },
        // 32470, 30282 and 32054.
        "K319" => RailHall { cladding: STONE, screen: true, floor: Some(0xb8ad9d), inlay: Some(0x7f7c77), pattern: Some(Pattern::Streaks), ..PLAIN },
        // White square columns; 38559, 35072.
        "K320" => RailHall { ends: Ends::Rim, cladding: STONE, screen: true, post: Some(0xd6d4d1), square: true, pattern: Some(Pattern::Plain), spot: Some(0.3), ..PLAIN },
        // 29529, 41489: grey bands that hardly show in the paving.
        "K321" => RailHall { pattern: Some(Pattern::Cross), inlay: Some(0x92908b), ..PLAIN },
        // 29778: small black stones at the corners of the slabs.
        "K138" => RailHall { cladding: STONE, wall: Some(0xc9c7c2), clear: true, pattern: Some(Pattern::Plain), spot: Some(0.13), ..PLAIN },
        // 24595, 28884.
        "K322" => RailHall { cladding: SHEET, boss: true, ..PLAIN },
        // Cream stone and a yellowish floor (42280, 42276).
        "K323" => RailHall { ends: Ends::Sky, cladding: STONE, floor: Some(0xb8ad93), clear: true, ..PLAIN },
        // 31321, 52863 and 31326, 29490.
        "K324" => RailHall { ends: Ends::Rim, cladding: SHEET, screen: true, ..PLAIN },
        "K325" => RailHall { ends: Ends::Rim, cladding: SHEET, screen: true, wall: Some(0xdfe1df), clear: true, ..PLAIN },
        // 31329, 23899.
        "K326" => RailHall { ends: Ends::Rim, cladding: SHEET, screen: true, clear: true, ..PLAIN },
        // A light well before the gates (32952, 30623).
        "K327" => RailHall { ends: Ends::Rim, cladding: STONE, screen: true, clear: true, over: Some(Over::Sky(0xe4e6e4)), ..PLAIN },
        // 40404, 32944, 30620.
        "K330" => RailHall { ends: Ends::Rim, cladding: SHEET, screen: true, ..PLAIN },
        // Pale speckled stone (40393, 40395, 40398) and columns of pink-grey granite
        // (30618, 32939).
        "K331" => RailHall { ends: Ends::Rim, cladding: STONE, boss: true, wall: Some(0xd2d3d0), post: Some(0xb3a59f), ..PLAIN },
        // Thick yellow columns with a dull coat of paint (25605).
        "K124" => RailHall { cladding: STONE, post: Some(0xd1ad1d), painted: true, over: Some(Over::Sky(0xe4e6e4)), ..PLAIN },
        // 30615, 40386: grey veined marble and a red runner.
        "K333" => RailHall { cladding: Some(Wall::Marble), screen: true, runner: Some(0x7d1f2c), ..PLAIN },
        // 32931, 30613.
        "K334" => RailHall { ends: Ends::Rim, cladding: STONE, screen: true, runner: Some(0x35573a), ..PLAIN },
        // 31402, 29540, 36939.
        "K335" => RailHall { ends: Ends::Rim, cladding: STONE, ..PLAIN },
        // Cream panels and a plain grey floor (37844, 37846).
        "K122" => RailHall { cladding: SHEET, wall: Some(0xe3dfd0), floor: Some(0x92949a), pattern: Some(Pattern::Plain), ..PLAIN },
        // 33096, 40790 and 32948, 30621.
        "K328" => RailHall { cladding: SHEET, screen: true, post: Some(0xd9dad6), square: true, inlay: Some(0x6d7371), pattern: Some(Pattern::Steps), ..PLAIN },
        "K329" => RailHall {
            cladding: SHEET,
            screen: true,
            runner: Some(0x35573a),
            floor: Some(0x7d7771),
            clear: true,
            over: Some(Over::Sky(0x3a3f42)),
            ..PLAIN
        },
        // 26880, 29997, 38571.
        "K317" => RailHall { cladding: STONE, clear: true, over: Some(Over::Trusses), ..PLAIN },
        // 39885.
        "K118" => RailHall { cladding: STONE, machines: 4., ..PLAIN },
        // Grey stone of several shades (26762, 27886).
        "K311" => RailHall { cladding: STONE, ..PLAIN },
        // The upright boards are in gyeongui_sites.rs (28010).
        "K312" => RailHall { cladding: SHEET, wall: Some(0xb9bbba), ..PLAIN },
        // Stone and a glass screen (18894, 35396; 32899, 34062).
        "K313" | "K315" => RailHall { cladding: STONE, screen: true, ..PLAIN },
        // Sinchon to Seoul Station: grey stone, dark slabs scattered over a pale
        // polished floor, dotted ceiling and a wide light well (26839, 33610, 38276).
        "P314" => RailHall {
            cladding: STONE,
            screen: true,
            boss: true,
            machines: 4.,
            wall: Some(0xb4b3af),
            floor: Some(0xc3beb4),
            inlay: Some(0x3f3d3e),
            pattern: Some(Pattern::Scatter),
            clear: true,
            over: Some(Over::Sky(0xe4e6e4)),
            ..PLAIN
        },
        // 26879: a light well, and four machines let into a wall.
        "K316" => RailHall { machines: 4., floor: Some(0xcfccc3), inlay: Some(0x9b9d9c), pattern: Some(Pattern::Lattice), over: Some(Over::Sky(0xe4e6e4)), ..PLAIN },
        _ => PLAIN,
    })
}

/// Blue of the gates, estimated from 31429, 31358, 31583, 35742 and 42280.
pub fn gate_blue(ends: Ends) -> u32 {
    match ends {
        Ends::Navy => 0x2f3b7c,
        Ends::Sky => 0x6a9fd6,
        _ => 0x4c5c98,
    }
}
/// One housing of the gates, without its arrows: a closed steel body down to
/// the floor between broad ends, a black window for the flaps in both sides
/// and one flat bow over the entry (31435, 32054, 31780, 42280, 20205). The
/// sizes are estimates, taking a metre for the height.
pub fn gate_housing(b: &Batch, d: f64, x: f64, y: f64, ends: Ends) {
    let blue = gate_blue(ends);
    b.box_(Mat::RUBBER, d, x, y + 0.025, 0.22, 0.05, 1.5, 0x24282b);
    b.box_(Mat::STEEL, d, x, y + 0.5, 0.25, 0.92, 1.26, 0xb6babb);
    b.box_(Mat::PAINT, d, x, y + 0.975, 0.27, 0.045, 1.58, blue);
    if matches!(ends, Ends::Rim | Ends::Sky) {
        b.box_(Mat::PAINT, d, x, y + 0.925, 0.262, 0.06, 1.26, blue);
    }
    if ends == Ends::Rim {
        b.box_(Mat::PAINT, d, x, y + 0.09, 0.262, 0.08, 1.26, blue);
    }
    for s in [-1., 1.] {
        let (key, color) = if ends == Ends::Steel { (Mat::STEEL, 0xc4c8c9) } else { (Mat::PAINT, blue) };
        b.box_(key, d + s * 0.71, x, y + 0.5, 0.268, 0.94, 0.17, color);
        b.box_(Mat::RUBBER, d + s * 0.71, x, y + 0.36, 0.27, 0.006, 0.172, 0x2b3140);
        // Frame and flap, and the card reader on top.
        b.box_(Mat::STEEL, d + s * 0.27, x, y + 0.67, 0.256, 0.4, 0.36, 0xd0d3d2);
        b.box_(Mat::RUBBER, d + s * 0.27, x, y + 0.67, 0.262, 0.34, 0.3, 0x1c1f22);
        b.box_(Mat::RUBBER, d + s * 0.6, x, y + 1.006, 0.19, 0.02, 0.28, 0x20262a);
    }
    let bow = [(-0.3, 1.), (-0.24, 1.27), (0.38, 1.27), (0.46, 1.)];
    for p in bow.windows(2) {
        let at = |(u, h): (f64, f64)| b.coord(d + u, x, y + h);
        b.rod(Mat::PAINT, at(p[0]), at(p[1]), 0.018, blue, 0.07);
    }
}

/// The stone comes out yellower than the walls on screen. In the photographs of
/// 129 halls of the national railway blue is 0.97 of red on the floor, on screen
/// it was 0.87, while walls and ceilings agreed.
pub fn cool_stone(floor: u32) -> u32 {
    let part = |shift: u32, k: f64| js::min(255., js::round(f64::from(floor >> shift & 0xff) * k)) as u32;
    part(16, 0.95) << 16 | part(8, 1.) << 8 | part(0, 1.06)
}

const BLUE: &str = "#2857a8";
const YELLOW: &str = "#f3b61f";
const INK: &str = "#1c2024";
const STEEL: u32 = 0xc3c8c9;

pub(super) fn sign(b: &Batch, name: &str, w: f64, h: f64, draw: &dyn Fn(&Pen)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        b.kit.sign(name, &Arc::new(canvas_map(w, h, |p, _, _| draw(p))), 1.05);
    }
    b.own_sign(key);
    key
}
/// Hoegi: over the stairs to the platform of the other line, with its name and where its trains go
/// (24517). The wording for the Gyeongui-Jungang side is an estimate. Neunggok names the places on its
/// boards for platforms 3 and 4 (43071) and 1 and 2 (31376); the rest of the wording is an estimate.
pub fn transfer_board(b: &Batch, st: &Platform) -> Option<Mat> {
    if WEB_LOOK {
        return None;
    }
    let words = match &*st.stop.code {
        "K118" => "1호선  인천 · 소요산",
        "123" => "경의중앙선 · 경춘선",
        "K321" => "서해선  김포공항 · 원시",
        "S12" => "경의중앙선  서울역 · 용산 · 용문",
        _ => return None,
    };
    Some(sign(b, &format!("Rail hall change {}", st.stop.code), 1536., 96., &|p| {
        rect(p, BLUE, 0., 0., 1536., 96.);
        arrow(p, 90., 48., 40., 0., "#fff");
        write(p, "갈아타는 곳", 370., 51., 58., 420., "#fff", 700);
        write(p, "Transfer", 740., 51., 36., 240., "#fff", 500);
        write(p, words, 1190., 51., 54., 600., "#fff", 700);
    }))
}
/// Neunggok: the platforms in their order across the tracks, 1 and 2, 3 to 6 of the Seohae Line in
/// the middle, 7 and 8 (33344, 41457, 43069). The photographs have the four in one group. Here they
/// flank the middle of the board, where one of the two lines hangs its departures. `right` puts 1 to
/// 4 on the right.
fn neunggok_ways(p: &Pen, w: f64, h: f64, right: bool, words: bool) {
    let (y, k) = (h * 0.52, h / 160.);
    rect(p, BLUE, 0., 0., w, h);
    if words {
        write(p, "타는 곳", w / 2., h * 0.42, 58. * k, 220. * k, "#fff", 700);
        write(p, "Tracks", w / 2., h * 0.8, 28. * k, 200. * k, "#fff", 500);
    }
    // From the edge of the board to its middle.
    let south = [([1, 2], ["서울역", "용문"]), ([3, 4], ["서해선", "원시"])];
    let north = [([7, 8], ["일산", "문산"]), ([5, 6], ["서해선", "일산"])];
    let ways = if right { [north, south] } else { [south, north] };
    for (half, s) in ways.iter().zip([-1., 1.]) {
        let at = |u: f64| w / 2. + s * (w / 2. - u * k);
        arrow(p, at(50.), y, 40. * k, 0., "#fff");
        for ((numbers, names), [boxes, text]) in half.iter().zip([[161., 300.], [576., 437.]]) {
            for (n, o) in numbers.iter().zip([-36., 36.]) {
                let x = at(boxes) + o * k;
                p.set_stroke_style(crate::canvas::css("#fff"));
                p.set_line_width(4. * k);
                p.stroke_rect(x - 31. * k, y - 38. * k, 62. * k, 76. * k);
                write(p, &n.to_string(), x, y + 3. * k, 58. * k, 50. * k, "#fff", 700);
            }
            if names[0] == "서해선" {
                rect(p, "#8cc63f", at(text) - 60. * k, y - 59. * k, 120. * k, 54. * k);
            }
            for (name, o) in names.iter().zip([-31., 33.]) {
                write(p, name, at(text), y + o * k, 44. * k, 116. * k, "#fff", 700);
            }
        }
    }
}
/// The same over the stairs and the gates for the trains of the Seohae Line.
pub fn neunggok_boards(b: &Batch, st: &Platform, swap: bool) -> Option<[Mat; 2]> {
    if WEB_LOOK || st.stop.code != "S12" {
        return None;
    }
    let right = (b.course.dir > 0.) == swap;
    Some([("tracks", true), ("gates", false)].map(|(name, words)| {
        sign(b, &format!("Rail hall S12 {right} {name}"), 1536., 96., &|p| neunggok_ways(p, 1536., 96., right, words))
    }))
}
pub struct RailPrints {
    /// Over the gates, ten times as wide as high.
    pub board: Mat,
    /// The same ways on a strip sixteen times as wide as high.
    pub tracks: Mat,
    /// Yellow all over, with the numbers of the exits.
    pub out: Mat,
    idle: Mat,
    notices: Mat,
    tickets: Mat,
    plate: Mat,
}
/// Next stop and terminus on either side, and the numbers of the platforms.
/// `swap` puts the direction of the train on the right.
pub fn rail_prints(b: &Batch, st: &Platform, exits: &[&str], swap: bool) -> RailPrints {
    let c = &*b.course;
    let id = format!("Rail hall {} {} {} {swap}", c.line.code, st.stop.code, js::string(c.dir));
    let own = st.platform.clone().unwrap_or_else(|| if c.dir == 1. { "2" } else { "1" }.into());
    let own = own.parse().unwrap_or(1);
    // Beside a refuge track each direction has a pair of numbers (25614, 32931).
    let (ours, theirs): (Vec<u32>, Vec<u32>) = match own {
        n @ 1..=4 if st.siding.is_some() => if n < 3 { (vec![1, 2], vec![3, 4]) } else { (vec![3, 4], vec![1, 2]) },
        n @ 1..=2 => (vec![n], vec![3 - n]),
        n => (vec![n], vec![]),
    };
    let stops = &c.stations;
    let names = |next: Option<&Platform>, last: Option<&Platform>| -> Vec<String> {
        let mut list: Vec<String> = next.into_iter().chain(last).map(|s| s.stop.name.clone()).collect();
        list.dedup();
        list.retain(|name| *name != st.stop.name);
        list
    };
    let near = names(stops.get(st.index + 1), stops.last());
    let far = names(st.index.checked_sub(1).and_then(|i| stops.get(i)), stops.first());
    let mut ways = [(far, theirs), (near, ours)];
    if !swap {
        ways.reverse();
    }
    let paint = |p: &Pen, w: f64, h: f64| {
        if !WEB_LOOK && st.stop.code == "K321" {
            return neunggok_ways(p, w, h, (c.dir > 0.) == swap, true);
        }
        rect(p, BLUE, 0., 0., w, h);
        let (y, k) = (h * 0.52, h / 160.);
        write(p, "타는 곳", w / 2., h * 0.42, 64. * k, 250. * k, "#fff", 700);
        write(p, "Tracks", w / 2., h * 0.8, 28. * k, 200. * k, "#fff", 500);
        for ((names, numbers), s) in ways.iter().zip([-1., 1.]) {
            if names.is_empty() {
                continue;
            }
            let edge = w / 2. + s * (w / 2. - 62. * k);
            arrow(p, edge, y, 44. * k, 0., "#fff");
            for (i, n) in numbers.iter().enumerate() {
                let x = edge - s * (100. + i as f64 * 84.) * k;
                p.set_stroke_style(crate::canvas::css("#fff"));
                p.set_line_width(4. * k);
                p.stroke_rect(x - 34. * k, y - 40. * k, 68. * k, 80. * k);
                write(p, &n.to_string(), x, y + 3. * k, 62. * k, 54. * k, "#fff", 700);
            }
            let inner = w / 2. + s * 150. * k;
            let outer = edge - s * (72. + 84. * numbers.len() as f64) * k;
            write(p, &names.join(" · "), (inner + outer) / 2., y, 54. * k, js::abs(outer - inner) - 14. * k, "#fff", 700);
        }
    };
    let board = sign(b, &format!("{id} board"), 1600., 160., &|p| paint(p, 1600., 160.));
    let tracks = sign(b, &format!("{id} tracks"), 1536., 96., &|p| paint(p, 1536., 96.));
    let out = sign(b, &format!("{id} out"), 1024., 96., &|p| {
        rect(p, YELLOW, 0., 0., 1024., 96.);
        // Without known numbers the words stand in the middle.
        let words = if exits.is_empty() { 512. } else { 250. };
        arrow(p, words - 180., 48., 34., 0., INK);
        write(p, "나가는 곳", words - 20., 50., 60., 230., INK, 700);
        write(p, "Way Out", words + 170., 50., 36., 130., INK, 500);
        let pitch = js::min(78., 500. / js::max(1., exits.len() as f64));
        for (i, e) in exits.iter().enumerate() {
            let x = 540. + pitch * i as f64;
            p.set_stroke_style(crate::canvas::css(INK));
            p.set_line_width(4.);
            p.stroke_rect(x - pitch * 0.41, 17., pitch * 0.82, 62.);
            write(p, e, x, 50., pitch * 0.66, pitch * 0.72, INK, 700);
        }
    });
    // Between trains the second board shows a notice in green (32916).
    let idle = sign(b, "Rail hall idle board", 1280., 480., &|p| {
        rect(p, "#121314", 0., 0., 1280., 480.);
        write(p, "타는 곳 안내", 640., 58., 56., 900., "#f08a24", 500);
        for (i, line) in ["열차가 도착할 때에는", "안전선 뒤에서", "기다려 주시기 바랍니다"].iter().enumerate() {
            write(p, line, 640., 170. + 112. * i as f64, 78., 1160., "#58d957", 700);
        }
    });
    // A case of notices under a slate head (37608, 31620). The sheets are
    // blocks of colour and carry nobody's marks.
    let notices = sign(b, "Rail hall notices", 1536., 512., &|p| {
        rect(p, "#454c55", 0., 0., 1536., 512.);
        write(p, "알림", 1180., 48., 44., 200., "#eef1f2", 500);
        rect(p, "#c9ced0", 0., 92., 1536., 420.);
        let sheets = [
            (["#e9ebe8", "#2f5f93"], 0.30),
            (["#2b57a3", "#f2f4f4"], 0.62),
            (["#f4f2ea", "#c8653a"], 0.24),
            (["#eef0f0", "#9aa3a8"], 0.12),
            (["#d8e6ea", "#3f8a7a"], 0.45),
            (["#f3ead2", "#6b5a8c"], 0.34),
        ];
        for (i, ([ground, ink], part)) in sheets.iter().enumerate() {
            let x = 16. + i as f64 * 253.;
            rect(p, ground, x, 108., 238., 388.);
            rect(p, ink, x + 18., 126., 202., 330. * part);
            for j in 0..6 {
                let y = 126. + 330. * part + 22. + j as f64 * 26.;
                if y < 470. {
                    rect(p, "#8b9195", x + 18., y, if j % 3 == 2 { 120. } else { 198. }, 7.);
                }
            }
        }
    });
    let tickets = sign(b, "Rail hall tickets", 1024., 128., &|p| {
        rect(p, BLUE, 0., 0., 1024., 128.);
        write(p, "승차권 자동발매기", 420., 50., 62., 720., "#fff", 700);
        write(p, "Ticketing Machine", 420., 102., 32., 500., "#fff", 500);
        arrow(p, 920., 64., 38., PI, "#fff");
    });
    // Four pictures on the end of the wide gate (31620, 31516).
    let plate = sign(b, "Rail hall gate plate", 96., 384., &|p| {
        rect(p, BLUE, 0., 0., 96., 384.);
        p.set_stroke_style(crate::canvas::css("#fff"));
        p.set_line_width(4.);
        for i in 0..4 {
            let y = 12. + i as f64 * 93.;
            p.stroke_rect(12., y, 72., 80.);
            p.begin_path();
            p.arc(46., y + 20., 7., 0., PI * 2.);
            p.move_to(46., y + 28.);
            p.line_to(46., y + 50.);
            p.line_to(if i % 2 == 0 { 64. } else { 34. }, y + 70.);
            p.stroke();
        }
    });
    RailPrints { board, tracks, out, idle, notices, tickets, plate }
}

/// Belts along both walls between dark joints, left out at the windows.
pub fn rail_belts(b: &Batch, hall: &Hall, belts: &[f64], color: u32, windows: [[f64; 2]; 2]) {
    const HALF: f64 = 0.11;
    let &Hall { y, a, z, left, right, .. } = hall;
    for &at in belts {
        for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
            let [u, v] = windows[i];
            for [from, to] in [[a, u], [v, z]] {
                if to - from < 0.05 {
                    continue;
                }
                b.sweep(Mat::BASE, from, to, &[P(x + s * 0.007, y + at - HALF), P(x + s * 0.007, y + at + HALF)], color, 1., 3.2);
                for h in [at - HALF, at + HALF] {
                    b.sweep(Mat::BASE, from, to, &[P(x + s * 0.01, y + h - 0.008), P(x + s * 0.01, y + h + 0.008)], 0x5d6164, 1., 3.2);
                }
            }
        }
    }
}
/// Dark strips along the ceiling from end to end.
pub fn rail_ribs(b: &Batch, hall: &Hall, top: f64, color: u32) {
    let &Hall { a, z, left, right, .. } = hall;
    let n = js::max(3., js::round((right - left) / 1.7));
    for i in js::range(0., n) {
        let x = left + (right - left) * (i + 0.5) / n;
        b.sweep(Mat::BASE, a, z, &[P(x - 0.14, top - 0.008), P(x + 0.14, top - 0.008)], color, 1., 3.2);
    }
}
/// The lamps of the halls turn stone and enamel about a tenth bluer than the
/// photographs show them.
pub fn warm(color: u32) -> u32 {
    let part = |shift: u32, k: f64| (js::min(255., js::round((color >> shift & 255) as f64 * k)) as u32) << shift;
    part(16, 1.05) | part(8, 1.) | part(0, 0.945)
}
/// The roof of a high room, over the way out.
pub fn rail_over(b: &Batch, hall: &Hall, top: f64, over: Over) {
    let &Hall { gate, z, left, right, .. } = hall;
    let (from, to) = (gate + 3.4, z - 1.2);
    let (mid, wide) = ((left + right) / 2., right - left);
    if to - from < 4. {
        return;
    }
    const WHITE: u32 = 0xe9eae7;
    match over {
        Over::Sky(grid) => {
            let (l, r) = (mid - wide * 0.24, mid + wide * 0.24);
            skylight(b, from, to, [l, top - 0.07], [r, top - 0.07], js::round((to - from) / 1.1));
            // A white rim holds the glass, and bars cross under it.
            for x in [l, r] {
                b.box_(Mat::PAINT, (from + to) / 2., x, top - 0.12, 0.14, 0.24, to - from, WHITE);
            }
            for d in [from, to] {
                b.box_(Mat::PAINT, d, mid, top - 0.12, r - l, 0.24, 0.14, WHITE);
            }
            let n = js::round((r - l) / 1.1);
            for i in js::range(1., n) {
                b.box_(Mat::PAINT, (from + to) / 2., l + (r - l) * i / n, top - 0.11, 0.05, 0.08, to - from, grid);
            }
            let n = js::round((to - from) / 1.1);
            for i in js::range(1., n) {
                b.box_(Mat::PAINT, from + (to - from) * i / n, mid, top - 0.11, r - l, 0.08, 0.05, grid);
            }
        }
        Over::Trusses => {
            let (low, high) = (top - 0.62, top - 0.07);
            let bays = js::max(4., 2. * js::round(wide / 2.4));
            let n = js::max(1., js::round((to - from) / 3.2));
            for i in js::range(0., n) {
                let d = from + (to - from) * (i + 0.5) / n;
                for y in [low, high] {
                    b.box_(Mat::PAINT, d, mid, y, wide - 0.04, 0.09, 0.09, WHITE);
                }
                for j in js::range(0., bays) {
                    let at = |k: f64| left + 0.05 + (wide - 0.1) * k / bays;
                    let (p, q) = if j % 2. == 0. { (low, high) } else { (high, low) };
                    b.rod(Mat::PAINT, b.coord(d, at(j), p), b.coord(d, at(j + 1.), q), 0.032, WHITE, 0.);
                }
            }
        }
        Over::Beams => {
            let n = js::max(2., js::round(wide / 3.4));
            for i in js::range(0., n) {
                let x = left + wide * (i + 0.5) / n;
                b.box_(Mat::PAINT, (from + to) / 2., x, top - 0.3, 0.2, 0.6, to - from, WHITE);
                for d in js::upto(from + 0.9, to - 0.5, 1.3) {
                    b.rod(Mat::RUBBER, b.coord(d, x - 0.106, top - 0.31), b.coord(d, x + 0.106, top - 0.31), 0.14, 0x4b5052, 0.);
                }
            }
        }
    }
}
/// Glass from wall to wall between the stairs and the gates. The leaves of two
/// doorways stand open. `lane` is the tactile path.
pub fn rail_screen(b: &Batch, hall: &Hall, d: f64, x0: f64, lane: f64, top: f64) {
    const DOOR: f64 = 2.1;
    const HEAD: f64 = 2.2;
    let &Hall { y, left, right, .. } = hall;
    let mut doors = vec![[lane - DOOR / 2., lane + DOOR / 2.]];
    let other = x0 + 0.2 + DOOR / 2.;
    if lane - other > DOOR + 0.5 {
        doors.insert(0, [other - DOOR / 2., other + DOOR / 2.]);
    }
    b.box_(Mat::STEEL, d, (left + right) / 2., y + HEAD + 0.05, right - left, 0.1, 0.12, STEEL);
    b.box_(Mat::GLASS, d, (left + right) / 2., (y + HEAD + 0.1 + top) / 2., right - left, top - y - HEAD - 0.1, 0.014, 0xc3dcdc);
    let pane = |u: f64, v: f64| {
        if v - u < 0.12 {
            return;
        }
        let n = js::max(1., js::round((v - u) / 1.3));
        let w = (v - u) / n;
        for i in js::range(0., n) {
            let x = u + (i + 0.5) * w;
            b.box_(Mat::GLASS, d, x, y + 0.08 + (HEAD - 0.08) / 2., w - 0.03, HEAD - 0.08, 0.014, 0xc3dcdc);
            // A frosted band keeps people from walking into the glass.
            b.box_(Mat::PAINT, d, x, y + 1.12, w - 0.05, 0.07, 0.018, 0xe8eef0);
        }
        b.box_(Mat::STEEL, d, (u + v) / 2., y + 0.04, v - u, 0.08, 0.06, 0x9da2a4);
        for i in js::range_to(0., n) {
            b.box_(Mat::STEEL, d, u + i * w, y + HEAD / 2., 0.045, HEAD, 0.07, STEEL);
        }
    };
    let mut from = left;
    for &[l, r] in &doors {
        pane(from, l);
        for (x, s) in [(l, 1.), (r, -1.)] {
            // The open leaf folds back towards the stairs.
            b.box_(Mat::GLASS, d - 0.52, x + s * 0.03, y + HEAD / 2., 0.014, HEAD - 0.12, 0.98, 0xc3dcdc);
            for e in [0.03, 1.01] {
                b.box_(Mat::STEEL, d - e, x + s * 0.03, y + HEAD / 2., 0.04, HEAD - 0.04, 0.05, STEEL);
            }
            b.pole(Mat::STEEL, d - 0.9, x + s * 0.09, y + 1.1, 0.014, 0.9, 0xd8dcdc);
        }
        from = r;
    }
    pane(from, right);
}
/// The two departure boards before the gates, and the blue one between the
/// gates and the stairs. `led` shows the trains of this direction.
#[allow(clippy::too_many_arguments)]
pub fn rail_boards(b: &Batch, hall: &Hall, [x0, x1]: [f64; 2], prints: &RailPrints, led: Mat, share: f64, top: f64, screen: bool, swap: bool) {
    let &Hall { y, gate, .. } = hall;
    let centre = (x0 + x1) / 2.;
    let wide = js::min(1.9, (x1 - x0) * 0.34);
    let h = wide * 0.375;
    // The boards hang on either side of the signs, clear of both.
    let w = js::min(4.8, js::max(3., (x1 - x0) * 0.8));
    let at = (w + wide) / 2. + 0.2;
    let low = js::max(y + 2.18, top - h - 0.16);
    let hang = |d: f64, x: f64, h: f64, w: f64| {
        for o in [-0.38, 0.38] {
            b.box_(Mat::STEEL, d, x + o * w, (h + top) / 2., 0.035, js::max(0.02, top - h), 0.035, 0x7f888b);
        }
    };
    // Seen from outside the gates +x lies on the left.
    for (s, key) in [(-1., if swap { led } else { prints.idle }), (1., if swap { prints.idle } else { led })] {
        let (d, x) = (gate + 0.75, centre + s * at);
        // `share` of the face is lit: a single panel is half as wide as a pair.
        let wide = if key == led { wide * share } else { wide };
        b.box_(Mat::RUBBER, d, x, low + h / 2., wide + 0.1, h + 0.1, 0.16, 0x17191b);
        b.face(key, d + 0.1, x, low + h / 2., wide, if key == led { wide / share * 360. / 1280. } else { h }, PI, WHITE, 0.);
        hang(d, x, low + h, wide);
    }
    let d = if screen { gate - 2.14 } else { gate - 0.9 };
    let h = w / 10.;
    let mid = if screen { y + 2.5 } else { js::min(y + 2.5, top - h / 2. - 0.06) };
    b.box_(Mat::PAINT, d, centre, mid, w + 0.05, h + 0.05, 0.09, 0x2857a8);
    b.face(prints.board, d + 0.065, centre, mid, w, h, PI, WHITE, 0.);
    if !screen {
        hang(d, centre, mid + h / 2., w);
    }
    // People on their way out read the yellow board.
    let d = gate - 1.1 - if screen { 1.5 } else { 0. };
    let h = w * 96. / 1024.;
    b.box_(Mat::PAINT, d, centre, mid, w + 0.05, h + 0.05, 0.09, 0xd9a21c);
    b.face(prints.out, d - 0.065, centre, mid, w, h, 0., WHITE, 0.);
    hang(d, centre, mid + h / 2., w);
}
/// The wide gate carries pictures on its end and dark paddles.
pub fn rail_wide_gate(b: &Batch, hall: &Hall, x1: f64, prints: &RailPrints) {
    let &Hall { y, gate, .. } = hall;
    for (s, yaw) in [(1., PI), (-1., 0.)] {
        b.box_(Mat::PAINT, gate + s * 0.77, x1 - 1.36 + 0.21, y + 0.5, 0.15, 0.94, 0.05, 0x2857a8);
        b.face(prints.plate, gate + s * 0.81, x1 - 1.36 + 0.21, y + 0.62, 0.14, 0.56, yaw, WHITE, 0.);
    }
}
/// The case of notices with a bench under it, on the right wall.
pub fn rail_notices(b: &Batch, hall: &Hall, prints: &RailPrints, d: f64) {
    let &Hall { y, right, .. } = hall;
    b.box_(Mat::PAINT, d, right - 0.04, y + 1.72, 0.08, 1.26, 3.7, 0x3c434b);
    b.face(prints.notices, d, right - 0.098, y + 1.72, 3.6, 1.2, -HALF, WHITE, 0.);
    for s in [-1., 1.] {
        b.box_(Mat::PAINT, d, right - 0.3 + s * 0.1, y + 0.43, 0.17, 0.045, 2.1, 0x8a5a34);
        b.box_(Mat::STEEL, d + s * 0.76, right - 0.3, y + 0.2, 0.36, 0.4, 0.06, 0x8f9597);
    }
}
/// The blue head over a row of ticket machines on the left wall.
pub fn rail_tickets(b: &Batch, hall: &Hall, prints: &RailPrints, from: f64, to: f64) {
    let &Hall { y, left, .. } = hall;
    let w = js::max(1.9, to - from);
    b.box_(Mat::PAINT, (from + to) / 2., left + 0.38, y + 2.09, 0.72, 0.3, w + 0.06, 0x2857a8);
    b.face(prints.tickets, (from + to) / 2., left + 0.758, y + 2.09, js::min(w, 2.2), js::min(w, 2.2) / 8., HALF, WHITE, 0.);
}
/// A runner beside the tactile path, from the gates to the exits.
pub fn rail_runner(b: &Batch, hall: &Hall, lane: f64, color: u32) {
    let &Hall { y, gate, z, left, .. } = hall;
    let r = lane - 0.25;
    let l = js::max(left + 1.4, r - 1.5);
    if r - l > 0.6 {
        b.sweep(Mat::BASE, gate + 1.6, z - 3.5, &[P(l, y + 0.009), P(r, y + 0.009)], color, 1., 3.2);
    }
}
