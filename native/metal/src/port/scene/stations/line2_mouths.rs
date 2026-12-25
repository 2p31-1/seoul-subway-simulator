//! Street mouths of the underground stations of Line 2 that the shared kits do
//! not draw: the glass vault of Gangnam (28029, 29921), the steel lattice of
//! Jamsil (26431, 28650, 28651), the hoops of Mullae (2537, 20243) and those of
//! Ewha with a roundel (20778, 20779, 28465). The tiles of the stairs and the
//! red shelter plate over the lintel belong to all of them. Shapes and colours
//! are read from photographs by eye, sizes are estimates in metres.
use super::exit_form::{Site, TINTED};
use crate::canvas::{Align, Baseline, Font, canvas_map, css, hex};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::exit_shape::{panes, prism};
use crate::scene::geometry::Batch;
use crate::scene::stairwell::well_tint;
use crate::scene::subway_entrances::Entrance;
use std::sync::Arc;

const FACE: [&str; 3] = ["Seoul", "Malgun Gothic", "sans-serif"];
/// Top of the low side walls.
const WALL: f64 = 1.03;
const CLEAR: u32 = 0xc3d0d0;

#[derive(Clone, Copy, PartialEq)]
pub enum Hood {
    /// Exits of GTX-A, see kx_gtx.rs.
    GtxA,
    /// Exits of the Sillim Line, see kx_sillim.rs.
    Sillim,
    /// Exits of the Ui-Sinseol Line, see kw_ui.rs.
    UiSinseol,
    /// The exit of Gosaek, see ksb_suwon.rs.
    Gosaek,
    /// The south of Incheon Line 1, see ki1_songdo.rs.
    IncheonSongdo,
    /// More of Incheon Line 1, see ki1_centre.rs.
    IncheonCentre,
    /// Exits of the Cargo Terminal, see ka_airport.rs.
    Cargo,
    /// Exits from Sunae to Giheung, see ksb_yongin.rs.
    Yongin,
    /// More of Incheon Line 1, see ki1_north.rs.
    IncheonNorth,
    /// Exits of Nonhyeon, see kn_survey.rs.
    Shinbundang,
    /// Exits of Incheon Line 1, see ki1_survey.rs.
    IncheonOne,
    /// Exits 3 to 5 of Magongnaru, see ka_survey.rs.
    Garden,
    /// Exits of Gaepo-dong and Daemosan, see ksb_bundang.rs.
    Gaepo,
    /// Exits of the Suin-Bundang Line, see ksb_survey.rs.
    SuinBundang,
    /// Seokchon to VHS Medical Center, see k9_end.rs.
    GlassBox,
    /// Exits of Samjeon, see k9_east.rs.
    Samjeon,
    /// Exits of Line 9, see k9_centre.rs.
    Nine,
    Vault,
    Lattice,
    Hoops,
    Roundel,
    /// Line 7, see k7_survey.rs.
    Survey,
    /// Exit 1 of Sagajeong, see k7_east.rs.
    East,
    /// More of Line 7, see k7_south.rs.
    South,
    /// And k7_west.rs.
    West,
    /// And k7_bucheon.rs.
    Bucheon,
    /// And k7_end.rs.
    LineEnd,
    /// Exits of Line 4, see k4_survey.rs.
    Fourth,
    /// More of them, see k4_north.rs.
    North,
    /// Exit 1 of Gangdong, see k5_river.rs.
    River,
    /// Exits of Myeongil and Hanam City Hall, see k5_hanam.rs.
    Hanam,
    /// Those in the centre, see k4_centre.rs.
    Centre,
    /// Those from Ichon to Seoul Grand Park, see k4_south.rs.
    Gwacheon,
    /// Those from Gwacheon to Sanbon, see k4_gwacheon.rs.
    Government,
    /// Exit 2 of Oido, see k4_ansan.rs.
    Ansan,
}
/// Roofs that replace the kit of the exit.
pub fn own_hood(e: &Entrance) -> Option<Hood> {
    if super::kx_gtx::own(e) {
        return Some(Hood::GtxA);
    }
    if super::kx_sillim::own(e) {
        return Some(Hood::Sillim);
    }
    if super::kw_ui::own(e) {
        return Some(Hood::UiSinseol);
    }
    if super::ksb_suwon::own(e) {
        return Some(Hood::Gosaek);
    }
    if super::ki1_songdo::own(e) {
        return Some(Hood::IncheonSongdo);
    }
    if super::ki1_centre::own(e) {
        return Some(Hood::IncheonCentre);
    }
    if super::ka_airport::own(e) {
        return Some(Hood::Cargo);
    }
    if super::ksb_yongin::own(e) {
        return Some(Hood::Yongin);
    }
    if super::ki1_north::own(e) {
        return Some(Hood::IncheonNorth);
    }
    if super::kn_survey::own(e) {
        return Some(Hood::Shinbundang);
    }
    if super::ki1_survey::own(e) {
        return Some(Hood::IncheonOne);
    }
    if super::ka_survey::own(e) {
        return Some(Hood::Garden);
    }
    if super::ksb_bundang::own(e) {
        return Some(Hood::Gaepo);
    }
    if super::ksb_survey::own(e) {
        return Some(Hood::SuinBundang);
    }
    if super::k9_end::own(e) {
        return Some(Hood::GlassBox);
    }
    if super::k9_east::own(e) {
        return Some(Hood::Samjeon);
    }
    if super::k9_centre::own(e) {
        return Some(Hood::Nine);
    }
    if super::k4_ansan::own(e) {
        return Some(Hood::Ansan);
    }
    if super::k4_gwacheon::own(e) {
        return Some(Hood::Government);
    }
    if super::k4_south::own(e) {
        return Some(Hood::Gwacheon);
    }
    if super::k4_centre::own(e) {
        return Some(Hood::Centre);
    }
    if super::k4_north::own(e) {
        return Some(Hood::North);
    }
    if super::k4_survey::own(e) {
        return Some(Hood::Fourth);
    }
    Some(match (e.station, e.exit) {
        ("강남", "7") => Hood::Vault,
        ("잠실", "1" | "2") => Hood::Lattice,
        ("문래", "1" | "3") => Hood::Hoops,
        ("이대", "2" | "3") => Hood::Roundel,
        (station, exit) if super::k7_survey::own_roof(station, exit) => Hood::Survey,
        (station, exit) if super::k7_east::own_roof(station, exit) => Hood::East,
        (station, exit) if super::k7_south::own_roof(station, exit) => Hood::South,
        (station, exit) if super::k7_west::own_roof(station, exit) => Hood::West,
        (station, exit) if super::k7_bucheon::own_roof(station, exit) => Hood::Bucheon,
        (station, exit) if super::k7_end::own_roof(station, exit) => Hood::LineEnd,
        (station, exit) if super::k5_river::own_roof(station, exit) => Hood::River,
        (station, exit) if super::k5_hanam::own_roof(station, exit) => Hood::Hanam,
        _ => return None,
    })
}

/// Walls of the stairs, by exit. Others keep the tint of their station.
pub fn lining(e: &Entrance) -> u32 {
    if let Some(panels) = super::kx_gtx::lining(e) {
        return panels;
    }
    if let Some(panels) = super::kx_sillim::lining(e) {
        return panels;
    }
    if let Some(tiles) = super::kw_gimpo::lining(e) {
        return tiles;
    }
    if let Some(tiles) = super::kw_ui::lining(e) {
        return tiles;
    }
    if let Some(tiles) = super::ksb_yongin::lining(e) {
        return tiles;
    }
    if let Some(tiles) = super::ksb_bundang::lining(e) {
        return tiles;
    }
    if let Some(tiles) = super::k5_river::lining(e.station, e.exit).or_else(|| super::k5_hanam::lining(e.station, e.exit)) {
        return tiles;
    }
    if let Some(tiles) = super::k7_east::lining(e.station, e.exit) {
        return tiles;
    }
    if let Some(tiles) = super::k7_river::lining(e.station, e.exit) {
        return tiles;
    }
    if let Some(tiles) = super::k7_south::lining(e.station, e.exit) {
        return tiles;
    }
    if let Some(tiles) = super::k7_west::lining(e.station, e.exit) {
        return tiles;
    }
    if let Some(tiles) = super::k7_bucheon::lining(e.station, e.exit) {
        return tiles;
    }
    if let Some(tiles) = super::k7_end::lining(e.station, e.exit) {
        return tiles;
    }
    if let Some(tiles) = super::k8_end::lining(e.station, e.exit) {
        return tiles;
    }
    match (e.station, e.exit) {
        // Dunchon Oryun, blue-green panels (19169).
        ("둔촌오륜", "2") if !crate::material::WEB_LOOK => 0x86a9ad,
        // Grey granite (31641, 31648, 32829, 31638).
        ("을지로입구", "2") | ("을지로3가", "12") | ("을지로4가", "5") | ("상왕십리", "") => 0xaaaaa7,
        // 1189, 1190
        ("을지로3가", "1" | "11") => 0x5c4e47,
        // 26945
        ("신당", "") => 0xb9afa0,
        // 32757
        ("왕십리", "3") => 0xcfc6b8,
        // 28581, 28582
        ("삼성", "5" | "6") => 0x7a7370,
        // Green tiles (4605, 26953, 28332, 28334, 28337).
        ("역삼", _) => 0x708c74,
        // 28029, 29921
        ("강남", "7") => 0x30363a,
        // Cream brick (2382, 3717, 3729, 24655, 28565).
        ("교대", "2" | "4" | "7" | "10" | "11") => 0xbfae84,
        // 28357
        ("서초", "3") => 0x8d8a87,
        // Stations of Line 1. Brown brick (28576, 28574, 1109, 27082).
        ("청량리", "4" | "5") => 0x7e6040,
        ("제기동", "3" | "4") => 0x8f6a48,
        // 32779, 32767
        ("제기동", "2") | ("청량리", "2") => 0xd9d3c2,
        // 32784
        ("신설동", _) => 0xd8d4c8,
        // 20843
        ("동묘앞", "3") => 0xe3dfd0,
        // 32801
        ("동대문", _) => 0xb9b8b4,
        // 28343
        ("방배", "3") => 0xa59b78,
        // 3748, 28626
        ("사당", "1" | "2") => 0x8f8e88,
        // 27261
        ("서울대입구", "1") => 0x7d5a48,
        // 18555, 23778, 28532
        ("서울대입구", "4" | "5" | "6") => 0xd4d2cb,
        // 24586, 28513
        ("봉천", "4" | "5") => 0xd9cdb0,
        // 24139
        ("봉천", "6") => 0xdcdbd4,
        // 18557
        ("신림", "1") => 0xdcdcd6,
        // Pale green tiles (1132), cream tiles (28370, 32653).
        ("행당", "2") => 0xbcd3cd,
        ("마장", "1" | "3") => 0xd2c493,
        // 2537, 20243
        ("문래", "1" | "3") => 0xd6d8d8,
        // Navy tiles (20804, 28502).
        ("영등포구청", "3") => 0x454e62,
        // 28339, 28346
        ("신촌", "1" | "2" | "3" | "4") => 0xb5a78e,
        // 32465
        ("신촌", "6") => 0xb9bcbd,
        // Yellow tiles (20778, 20779, 28465).
        ("이대", "2" | "3") => 0xc99a2e,
        // Cream brick (26123, 3762, 28654, 29415).
        ("종로3가", "1" | "2" | "10" | "11" | "13" | "15") => 0xcdb98c,
        // 20699, 20700
        ("종로5가", "1" | "2") => 0xb5b8b4,
        // 31274, 29423
        ("종로5가", "5") => 0xd5d6d3,
        // 32213
        ("종각", "1") => 0xd8dad9,
        // 27096
        ("종각", "6") => 0xb9bdbc,
        // 32809
        ("시청", "5") => 0xcfcdc6,
        // 20869
        ("서울역", "11") => 0xcfcfc8,
        // 31925
        ("이촌", "2") => 0xcdb594,
        // 28572
        ("이촌", "5") => 0xdcd8cd,
        // 32119
        ("남태령", "1") => 0xd9d5cc,
        // 28394, 43137
        ("총신대입구", "1" | "2") => 0xcabfa6,
        // 32115
        ("선바위", "1") => 0xe0e2de,
        // 42167, 42173, 46852
        ("경마공원", "1" | "2" | "5" | "6") => 0xdcdcd8,
        // 32111
        ("대공원", "5") => 0xb3b2ad,
        // 46339, 46343, 46355
        ("과천", "1" | "3") => 0x86ad97,
        // 46353, 32107; 46346
        ("과천", "5" | "7") => 0xbcb2a7,
        // 46179, 46181; 46201; 46424
        ("정부과천청사", "2" | "7" | "8") => 0xd9d6cf,
        // 30023
        ("인덕원", "1") => 0xc9b09c,
        // 25374; 32092
        ("범계", "1" | "7") => 0xddd3b4,
        // 23801
        ("서울역", "14") => 0x94573c,
        // 28348
        ("아현", "2") => 0xb8ab8c,
        // Cream tiles (27078, 28458, 32749), grey granite (23446).
        ("한티", "3" | "5" | "8") => 0xdedace,
        ("한티", "7") => 0xb3b1ac,
        // 31493, 46029, 46032; 32753.
        ("서울숲", "1" | "2") => 0xb0a99f,
        ("압구정로데오", "6") => 0xc2b49c,
        // Cream tiles (20749, 41198).
        (station, exit) if super::k7_survey::underpass_exit(station, exit) => 0xc9bba6,
        _ => well_tint(e.station, e.wall),
    }
}

/// Stations of the line whose stairs go down below the street.
fn below(e: &Entrance) -> bool {
    super::kx_sillim::own(e) || matches!(
        e.station,
        "시청"
            | "서울역"
            | "종각"
            | "종로3가"
            | "종로5가"
            | "을지로입구"
            | "을지로3가"
            | "을지로4가"
            | "동대문역사문화공원"
            | "신당"
            | "상왕십리"
            | "동대문"
            | "동묘앞"
            | "신설동"
            | "제기동"
            | "청량리"
            | "왕십리"
            | "잠실"
            | "잠실새내"
            | "종합운동장"
            | "삼성"
            | "선릉"
            | "역삼"
            | "강남"
            | "교대"
            | "서초"
            | "방배"
            | "사당"
            | "낙성대"
            | "서울대입구"
            | "봉천"
            | "신림"
            | "문래"
            | "영등포구청"
            | "홍대입구"
            | "신촌"
            | "이대"
            | "아현"
            | "충정로"
    )
}
/// Red shelter plate on the wall at the far end of the stairs, over the name
/// band that the stairwell shows (24024, 28532, 31638, 31641, 31648, 32465,
/// 32829). It lies flat on the wall, off the way.
pub fn shelter_plate(b: &Batch, e: &Entrance, s: &Site) {
    if !below(e) {
        return;
    }
    let key = mat("Line 2 shelter plate");
    if !b.kit.has(key) {
        let map = canvas_map(96., 136., |c, w, h| {
            c.set_fill_style(css("#c8322b"));
            c.fill_rect(0., 0., w, h);
            c.set_fill_style(css("#f3f1ea"));
            c.begin_path();
            c.arc(w / 2., 46., 33., 0., PI * 2.);
            c.fill();
            c.set_fill_style(css("#2c4f86"));
            c.fill_rect(30., 44., 36., 18.);
            c.set_fill_style(css("#f3f1ea"));
            c.fill_rect(42., 50., 12., 12.);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_font(Font::new(&FACE, 700, 26.));
            c.fill_text("대피소", w / 2., 98., 84.);
            c.set_font(Font::new(&FACE, 700, 13.));
            c.fill_text("shelter", w / 2., 121., 84.);
        });
        b.kit.sign("Line 2 shelter plate", &Arc::new(map), 0.88);
    }
    (s.block)(key, 0., 0.58, e.length / 2. - 0.228, 0.38, 0.54, 0.014, 0xffffff);
}

/// Name and number on a dark board.
fn board(b: &Batch, e: &Entrance, s: &Site, h: f64, v: f64, width: f64, height: f64) {
    let name = format!("Seoul exit {}", e.node);
    let key = mat(&name);
    if !b.kit.has(key) {
        let map = canvas_map(512., js::round(512. * height / width), |c, w, h| {
            c.set_fill_style(css("#2b2c2f"));
            c.fill_rect(0., 0., w, h);
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            let text = |t: &str, x: f64, size: f64, width: f64, color: u32| {
                c.set_fill_style(hex(color));
                c.set_font(Font::new(&FACE, 700, size));
                c.fill_text(t, x, h * 0.53, width);
            };
            let size = js::min(48., h * 0.68);
            text(e.station, 190., size, 200., 0xf8f7ee);
            text(e.en, 360., size * 0.46, 120., 0xf8f7ee);
            text(e.exit, 468., size, 60., 0xffca34);
        });
        b.kit.sign(&name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    (s.block)(Mat::RUBBER, 0., h, v, width + 0.05, height + 0.05, 0.1, 0x303133);
    (s.block)(key, 0., h, v - 0.054, width, height, 0.008, 0xffffff);
}

/// Solid side walls and the piers at their ends in place of the low panes.
fn walls(e: &Entrance, s: &Site, stone: u32) {
    let edge = e.width / 2. - 0.13;
    let front = -e.length / 2.;
    let tiles = lining(e);
    for side in [-1., 1.] {
        (s.block)(Mat::BASE, side * edge, 0.495, 0., 0.225, 0.99, e.length - 0.04, stone);
        (s.block)(Mat::BASE, side * (edge - 0.118), 0.5, 0.28, 0.012, 0.94, e.length - 0.96, tiles);
        (s.block)(Mat::BASE, side * edge, 0.55, front + 0.21, 0.34, 1.1, 0.42, stone);
    }
}

pub fn hood_roof(b: &Batch, e: &Entrance, s: &Site, kind: Hood) {
    match kind {
        Hood::GtxA => super::kx_gtx::hood(b, e, s),
        Hood::Sillim => super::kx_sillim::hood(b, e, s),
        Hood::UiSinseol => super::kw_ui::hood(b, e, s),
        Hood::Gosaek => super::ksb_suwon::hood(b, e, s),
        Hood::IncheonSongdo => super::ki1_songdo::hood(b, e, s),
        Hood::IncheonCentre => super::ki1_centre::hood(b, e, s),
        Hood::Cargo => super::ka_airport::hood(b, e, s),
        Hood::Yongin => super::ksb_yongin::hood(b, e, s),
        Hood::IncheonNorth => super::ki1_north::hood(b, e, s),
        Hood::Shinbundang => super::kn_survey::hood(b, e, s),
        Hood::IncheonOne => super::ki1_survey::hood(b, e, s),
        Hood::Garden => super::ka_survey::hood(b, e, s),
        Hood::Gaepo => super::ksb_bundang::hood(b, e, s),
        Hood::SuinBundang => super::ksb_survey::hood(b, e, s),
        Hood::GlassBox => super::k9_end::hood(b, e, s),
        Hood::Samjeon => super::k9_east::hood(b, e, s),
        Hood::Nine => super::k9_centre::hood(b, e, s),
        Hood::Vault => vault(b, e, s),
        Hood::Survey => super::k7_survey::roof(b, e, s),
        Hood::East => super::k7_east::roof(b, e, s),
        Hood::South => super::k7_south::roof(b, e, s),
        Hood::West => super::k7_west::roof(b, e, s),
        Hood::Bucheon => super::k7_bucheon::roof(b, e, s),
        Hood::LineEnd => super::k7_end::roof(b, e, s),
        Hood::River => super::k5_river::roof(b, e, s),
        Hood::Hanam => super::k5_hanam::roof(b, e, s),
        Hood::Lattice => lattice(b, e, s),
        Hood::Fourth => super::k4_survey::hood(b, e, s),
        Hood::North => super::k4_north::hood(b, e, s),
        Hood::Centre => super::k4_centre::hood(b, e, s),
        Hood::Gwacheon => super::k4_south::hood(b, e, s),
        Hood::Government => super::k4_gwacheon::hood(b, e, s),
        Hood::Ansan => super::k4_ansan::hood(b, e, s),
        Hood::Hoops | Hood::Roundel => hoops(b, e, s, kind == Hood::Roundel),
    }
}

/// Faceted glass on teal ribs. It falls towards the far end behind a broad
/// steel frame, on walls of dark granite.
fn vault(b: &Batch, e: &Entrance, s: &Site) {
    const ROWS: usize = 6;
    const SIDES: usize = 6;
    let point = s.point;
    let (w, l) = (e.width, e.length);
    let front = -l / 2.;
    let r = w / 2. - 0.13;
    let (glass, rib) = (0xa9cccd, 0x2f7f88);
    walls(e, s, 0x34383b);
    let step = PI / SIDES as f64;
    // Every other row is shifted by half a pane.
    let row = |k: usize| {
        let t = k as f64 / ROWS as f64;
        let v = front + 0.3 + (l - 0.4) * t;
        let rise = 2.35 * js::sqrt(1. - js::pow(0.93 * t, 2.6));
        let at = |a: f64| point(-r * js::cos(a), WALL + rise * js::sin(a), v);
        if k % 2 == 0 {
            (0..=SIDES).map(|i| at(i as f64 * step)).collect::<Vec<_>>()
        } else {
            let inner = (0..SIDES).map(|i| at((i as f64 + 0.5) * step));
            std::iter::once(at(0.)).chain(inner).chain(std::iter::once(at(PI))).collect()
        }
    };
    let rows: Vec<_> = (0..=ROWS).map(row).collect();
    let bar = |p, q| b.rod(Mat::PAINT, p, q, 0.028, rib, 0.);
    for line in &rows {
        for pair in line.windows(2) {
            bar(pair[0], pair[1]);
        }
    }
    for k in 0..ROWS {
        let (even, odd) = if k % 2 == 0 { (&rows[k], &rows[k + 1]) } else { (&rows[k + 1], &rows[k]) };
        for i in 0..=SIDES {
            b.quad(Mat::GLASS, even[i], odd[i], odd[i + 1], even[i], glass, 1.);
            bar(even[i], odd[i]);
            bar(even[i], odd[i + 1]);
            if i < SIDES {
                b.quad(Mat::GLASS, even[i], even[i + 1], odd[i + 1], even[i], glass, 1.);
            }
        }
    }
    let end = front + 0.3 + l - 0.4;
    for pair in rows[ROWS].windows(2) {
        b.quad(Mat::GLASS, point(0., WALL, end), pair[0], pair[1], point(0., WALL, end), glass, 1.);
    }
    let corner = |i: usize, out: f64, v: f64| {
        let a = i as f64 * step;
        [-(r + out) * js::cos(a), WALL + (2.38 + out) * js::sin(a), v]
    };
    for i in 0..SIDES {
        let cut = |i: usize| [corner(i, -0.08, front), corner(i, 0.1, front), corner(i, 0.1, front + 0.36), corner(i, -0.08, front + 0.36)];
        prism(b, s, Mat::STEEL, cut(i), cut(i + 1), 0x92938f);
    }
    board(b, e, s, 2.62, front + 0.5, 1.5, 0.32);
}

/// Pale lattice under glass, high and wide at the street, on pairs of struts
/// that spread from the side walls.
fn lattice(b: &Batch, e: &Entrance, s: &Site) {
    let point = s.point;
    let (w, l) = (e.width, e.length);
    let edge = w / 2. - 0.13;
    let (front, end) = (-l / 2., l / 2.);
    let tip = front - js::max(0., js::min(0.9, e.apron[2] - 0.2));
    let flare = js::min(0.45, js::min(e.apron[0], e.apron[1]));
    let pale = 0xc6c5bd;
    walls(e, s, 0xb9b7b0);
    let near = |v: f64| (end - v) / (end - tip);
    let height = |v: f64| 2.7 + 1.25 * near(v);
    let half = |v: f64| w / 2. - 0.05 + flare * near(v);
    let (rows, columns) = (6., 4.);
    let line = |i: f64| tip + (end - tip) * i / rows;
    let at = |i: f64, j: f64, up: f64| {
        let v = line(i);
        point(half(v) * (2. * j / columns - 1.), height(v) + up, v)
    };
    let bar = |p, q, r: f64| b.rod(Mat::PAINT, p, q, r, pale, r * 2.);
    for i in js::range_to(0., rows) {
        bar(at(i, 0., 0.), at(i, columns, 0.), if i == 0. { 0.09 } else { 0.06 });
        if i == rows {
            continue;
        }
        b.quad(Mat::GLASS, at(i, 0., 0.09), at(i + 1., 0., 0.09), at(i + 1., columns, 0.09), at(i, columns, 0.09), CLEAR, 1.);
        for j in [0., columns] {
            bar(at(i, j, 0.), at(i + 1., j, 0.), 0.07);
        }
        for j in js::range(0., columns) {
            // The diagonals of neighbouring fields meet in points.
            let turn = if (i + j) % 2. == 0. { 0. } else { 1. };
            bar(at(i, j + turn, 0.), at(i + 1., j + 1. - turn, 0.), 0.05);
        }
    }
    for side in [-1., 1.] {
        panes(b, s, side * edge, front + 0.5, end, &|_| 1.95, 0xa9acac);
        for k in js::range(0., 4.) {
            let foot = front + 0.35 + (l - 0.7) * k / 3.;
            for lean in [-0.95, 0.95] {
                let v = js::max(tip + 0.1, js::min(end - 0.1, foot + lean));
                bar(point(side * edge, WALL, foot), point(side * (half(v) - 0.04), height(v) - 0.03, v), 0.07);
            }
        }
    }
    board(b, e, s, height(tip), tip - 0.12, 2. * half(tip) - 0.3, 0.26);
}

/// Round glass on steel hoops. Mullae leaves the first field open, Ewha has
/// yellow and green panes among the clear ones and a roundel at the crown.
fn hoops(b: &Batch, e: &Entrance, s: &Site, roundel: bool) {
    const ARC: usize = 8;
    const BAYS: usize = 6;
    let point = s.point;
    let l = e.length;
    let front = -l / 2.;
    let r = e.width / 2. - 0.13;
    let (spring, rise) = if roundel { (2.05, 1.4) } else { (1.78, 1.47) };
    let steel = 0xbec1c2;
    walls(e, s, 0xb9b6af);
    let mut arch = vec![[-r, WALL]];
    for i in 0..=ARC {
        let a = PI * i as f64 / ARC as f64;
        arch.push([-r * js::cos(a), spring + rise * js::sin(a)]);
    }
    arch.push([r, WALL]);
    let line = |i: usize| front + 0.06 + (l - 0.12) * i as f64 / BAYS as f64;
    let at = |j: usize, v: f64| point(arch[j][0], arch[j][1], v);
    // The hoop at the street is a double one.
    for v in (0..=BAYS).map(line).chain([front + 0.32]) {
        for j in 0..arch.len() - 1 {
            b.rod(Mat::STEEL, at(j, v), at(j + 1, v), 0.045, steel, 0.);
        }
    }
    for j in [1, 1 + ARC / 2, 1 + ARC] {
        b.rod(Mat::STEEL, at(j, line(0)), at(j, line(BAYS)), 0.03, steel, 0.);
    }
    let first = if roundel { 0 } else { 1 };
    for i in first..BAYS {
        for j in 0..arch.len() - 1 {
            let (key, tone) = match (i * 3 + j * 2) % 11 {
                0 | 5 if roundel && j > 1 && j < ARC => (TINTED, 0xd3d534),
                8 if roundel && j > 1 && j < ARC => (TINTED, 0x6fbf4e),
                _ => (Mat::GLASS, CLEAR),
            };
            let (v, z) = (line(i), line(i + 1));
            b.quad(key, at(j, v), at(j, z), at(j + 1, z), at(j + 1, v), tone, 1.);
        }
    }
    let crown = spring + rise;
    if !roundel {
        return board(b, e, s, crown + 0.02, front - 0.05, 1.3, 0.2);
    }
    // Exit 2 has a green one, exit 3 a blue one.
    let tone = if e.exit == "3" { 0x3f86c6 } else { 0x3f9a48 };
    let (h, v) = (crown - 0.6, front - 0.02);
    let disc = |r: f64, v: f64, color: u32| {
        let rim = |i: usize| {
            let a = PI * i as f64 / 12.;
            point(r * js::cos(a), h + r * js::sin(a), v)
        };
        for i in 0..24 {
            b.quad(Mat::PAINT, point(0., h, v), rim(i), rim(i + 1), point(0., h, v), color, 1.);
        }
    };
    for (i, (r, color)) in [(0.58, tone), (0.48, 0xf1f0ea), (0.42, tone), (0.37, 0xf1f0ea), (0.34, tone)].into_iter().enumerate() {
        disc(r, v - 0.008 * i as f64, color);
    }
    let name = format!("Seoul exit {}", e.node);
    let key = mat(&name);
    if !b.kit.has(key) {
        let map = canvas_map(192., 112., |c, w, h| {
            c.set_fill_style(hex(tone));
            c.fill_rect(0., 0., w, h);
            c.set_fill_style(css("#f8f7ee"));
            c.set_text_align(Align::Center);
            c.set_text_baseline(Baseline::Middle);
            c.set_font(Font::new(&FACE, 700, 58.));
            c.fill_text(e.station, w / 2., 42., 180.);
            c.set_font(Font::new(&FACE, 700, 19.));
            c.fill_text(e.en, w / 2., 90., 180.);
        });
        b.kit.sign(&name, &Arc::new(map), 0.92);
    }
    b.own_sign(key);
    (s.block)(key, 0., h, v - 0.042, 0.48, 0.28, 0.008, 0xffffff);
}
