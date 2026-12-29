//! src/scene/shopfronts.ts
use crate::canvas::{canvas_map, css, hex, Align, Baseline, Font, Ink, Pen};
use crate::geom::*;
use crate::operators;
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK};
use crate::model::Draw;
use crate::scene::evening_glow::{Glow, follow, strip};
use crate::scene::geometry::Batch;
use crate::scene::props::placing::{self, Wall};
use crate::scene::korean_cafes::{self, CafeFronts};
use crate::scene::land::Land;
use crate::scene::materials::LightMode;
use crate::scene::seoul_facades::SeoulBlock;
use crate::scene::seoul_landmarks::pavement;
use crate::scene::shop_hours::{Trade, after_hours, open_all_night, sign_off, timer_off};
use crate::scene::shop_map::{ShopKind, ShopSite};
use std::sync::{Arc, LazyLock};

#[derive(Clone, Debug, PartialEq)]
pub struct Front {
    pub x: f64,
    pub z: f64,
    pub angle: f64,
    pub width: f64,
    pub offset: f64,
    pub edge: f64,
    pub name: &'static str,
    pub kind: ShopKind,
    pub density: f64,
    pub floor: f64,
    pub floors: f64,
    pub known: bool,
    pub seed: f64,
}
fn cafes(k: ShopKind) -> bool {
    matches!(k, ShopKind::Cafe | ShopKind::Bakery)
}
fn upstairs(k: ShopKind) -> bool {
    matches!(k, ShopKind::Clinic | ShopKind::Beauty | ShopKind::Service | ShopKind::Bar)
}

// Reported floors win. For untagged tenants keep the entrance businesses on
// the ground floor, fitting neighbouring shops side by side where possible.
// Coordinates use the same clockwise edges as the convenience store data.
pub fn shop_layout(row: &SeoulBlock, sites: &'static [ShopSite], floors: f64) -> Vec<Front> {
    let SeoulBlock { x, z, w, l, yaw, .. } = *row;
    let mut placed: Vec<Front> = vec![];
    if row.outline.is_some() || row.kind == 1. || row.kind == 3. || floors < 1. {
        return placed;
    }
    let rank = |p: &ShopSite| {
        if p.floor != 0. {
            0
        } else if cafes(p.kind) {
            1
        } else if upstairs(p.kind) {
            3
        } else {
            2
        }
    };
    let mut sites: Vec<&ShopSite> = sites.iter().collect();
    sites.sort_by_key(|p| rank(p));
    for p in sites {
        let ShopSite { x: bx, z: bz, edge, offset, floor: level, ref name, kind, density } = *p;
        if x != bx || z != bz || level < 0. || level > floors || name.is_empty() {
            continue;
        }
        let (length, depth) = if edge % 2. != 0. { (l, w) } else { (w, l) };
        // The offline road/footprint test clears an 8 x 2 metre bay. Include
        // end caps, overhanging awnings and the projecting sign in that limit.
        let width = js::min(7.72, length - 2. * js::abs(offset) - 0.4);
        if width < if cafes(kind) { 6. } else { 4.72 } {
            continue;
        }
        let limit = if level != 0. { 1. } else { js::min(floors, 1. + density + if upstairs(kind) { 1. } else { 0. }) };
        let start = js::or(level, if upstairs(kind) && density > 0. && floors > 1. { 2. } else { 1. });
        for i in (0..js::ceil(limit) as i32).map(f64::from) {
            let floor = js::or(level, 1. + (start + i - 1.) % limit);
            if placed.iter().any(|s| s.edge == edge && s.floor == floor && js::abs(s.offset - offset) < 8.) {
                continue;
            }
            let angle = yaw * 0.001 + (edge - 2.) * js::PI / 2.;
            let (c, s) = (js::cos(angle), js::sin(angle));
            let mut hash = js::imul(js::to_int32(x), 347)
                ^ js::imul(js::to_int32(z), 129)
                ^ js::imul(js::to_int32(offset), 193)
                ^ js::to_int32(floor);
            for unit in name.encode_utf16() {
                hash = js::imul(hash, 31).wrapping_add(unit as i32);
            }
            let mut seed = hash as u32 as f64;
            let options = schemes(kind).len() as f64;
            if options > 1.
                && placed.iter().any(|p| {
                    p.edge == edge
                        && p.floor == floor
                        && p.kind == kind
                        && js::abs(p.offset - offset) == 8.
                        && p.seed % options == seed % options
                })
            {
                seed += 1.;
            }
            placed.push(Front {
                x: x + c * offset - s * depth * 0.5,
                z: z + s * offset + c * depth * 0.5,
                angle,
                width,
                name,
                kind,
                density,
                floor,
                floors,
                known: level > 0.,
                seed,
                edge,
                offset,
            });
            break;
        }
    }
    placed
}

// Sign proportions, lettering density and arrangements observed in Seoul.
// Ground-floor food alley at night https://www.foodnews.co.kr/news/articleView.html?idxno=112713
// Stacked medical signs https://www.ohmynews.com/NWS_Web/View/at_pg.aspx?CNTN_CD=A0002145034
// Projecting signs in Jongno https://www.mk.co.kr/news/economy/11213949
fn category(kind: ShopKind) -> &'static str {
    match kind {
        ShopKind::Pharmacy => "약국",
        ShopKind::Clinic => "의원",
        ShopKind::Restaurant => "식당",
        ShopKind::Fastfood => "푸드",
        ShopKind::Bar => "주점",
        ShopKind::Market => "마트",
        ShopKind::Bank => "은행",
        ShopKind::Beauty => "뷰티",
        ShopKind::Fashion => "패션",
        ShopKind::Estate => "부동산",
        ShopKind::Laundry => "세탁",
        ShopKind::Service => "서비스",
        ShopKind::Cafe => "카페",
        ShopKind::Bakery => "베이커리",
        ShopKind::Retail => "매장",
    }
}
#[rustfmt::skip]
const DESCRIPTORS: [&str; 38] = ["이비인후과", "가정의학과", "치과", "한의원", "의원", "약국", "필라테스", "피트니스", "휘트니스", "스튜디오", "학원", "노래방", "안경", "카센터", "사진관", "미용실", "헤어", "정육점", "공인중개사", "부동산", "만두", "닭강정", "칼국수", "우동", "중화요리", "감자탕", "닭갈비", "국밥", "삼겹살", "추어탕", "김밥", "치킨", "피자", "버거", "맥주", "곱창", "회관", "냉면"];
/// The match of the pattern that tries the descriptors in order.
fn descriptor(name: &str) -> Option<&'static str> {
    name.char_indices().find_map(|(i, _)| DESCRIPTORS.into_iter().find(|d| name[i..].starts_with(d)))
}
const PAPER: u32 = 0xfff3d9;
const INK: u32 = 0x252735;
fn schemes(kind: ShopKind) -> &'static [[u32; 3]] {
    match kind {
        ShopKind::Pharmacy => &[[0xf6f9ed, 0xc32430, 0x247d56], [0x236b54, 0xfffcf5, 0xdc343a]],
        ShopKind::Clinic => &[[0xf2f6f5, 0x244766, 0x2b9195], [0x264461, 0xfff9ec, 0x58b7ba]],
        ShopKind::Restaurant => &[
            [0x392e29, PAPER, 0xcd4731],
            [0x9b2923, PAPER, 0xe9a943],
            [0xe6dbbd, INK, 0xb6331c],
            [0x222526, 0xf5dfae, 0xff603a],
            [0xd48435, 0x292428, 0xb82d20],
            [0x5a231f, 0xffefcb, 0xd6af63],
        ],
        ShopKind::Fastfood => &[[0xb32124, PAPER, 0xffb11c], [0xfac442, INK, 0xb5232e]],
        ShopKind::Bar => &[[0x20202c, 0xffca48, 0xff4757], [0x292c37, 0xffe1bc, 0xe74f31], [0x162739, 0x8beafe, 0x378fc1]],
        ShopKind::Market => &[[0x156847, 0xf9f4cd, 0xf45135], [0xf3c431, INK, 0x32814a]],
        ShopKind::Bank => &[[0x1c5186, 0xf1faff, 0x39a2b6], [0xf8f5ed, 0x24447b, 0x1394a4]],
        ShopKind::Beauty => &[[0xf2ddd2, 0x3d272f, 0xa85575], [0x382f34, PAPER, 0xb7967f]],
        ShopKind::Fashion => &[[0x292728, 0xfff9f1, 0x94745a], [0xf4eee7, INK, 0xcfb9ad]],
        ShopKind::Estate => &[[0xf5c92a, INK, 0xba1c22], [0xf4f1dc, 0xc51e21, 0x226f9d]],
        ShopKind::Laundry => &[[0xd4eff0, 0x125799, 0x2b9291]],
        ShopKind::Service => &[[0x222e47, 0xeaf7ff, 0x2da99c], [0xedefec, INK, 0xfa6142]],
        ShopKind::Cafe => &[[0x342e2a, PAPER, 0x9d7457]],
        ShopKind::Bakery => &[[0x243751, PAPER, 0xb88552]],
        ShopKind::Retail => &[[0x354957, PAPER, 0x6a9eaa], [0xf1ebe4, INK, 0xb3433b], [0x712935, PAPER, 0xbe6658]],
    }
}
pub(crate) fn palette(s: &Front) -> [u32; 3] {
    let list = schemes(s.kind);
    list[(s.seed % list.len() as f64) as usize]
}
// A cell contains a horizontal fascia, a two-sided blade and, at street
// level, a shop interior behind the entrance. Each streamed tile owns one
// canvas sized to its tenants and releases it when the tile leaves view.
const CELL_W: f64 = 288.;
const CELL_H: f64 = 116.;
/// One bay of a shop without goods on shelves, 50 x 48 from `x`: cash
/// machines and a counter, a reception with seats, desks or washers.
fn room(c: &Pen, kind: ShopKind, x: f64, bay: usize, accent: Ink) {
    let rect = |u: f64, y: f64, w: f64, h: f64, color: Ink| {
        c.set_fill_style(color);
        c.fill_rect(x + u, y, w, h);
    };
    let disc = |u: f64, y: f64, r: f64, color: Ink| {
        c.set_fill_style(color);
        c.begin_path();
        c.arc(x + u, y, r, 0., 2. * js::PI);
        c.fill();
    };
    let (dark, steel, wood) = (css("#343c43"), css("#c3cacd"), css("#a67d55"));
    rect(0., 55., 50., 48., css("#d9ddd8"));
    rect(0., 97., 50., 6., css("#a3a49e"));
    // A swivel or waiting chair, seen from the street.
    let seat = |u: f64, color: Ink| {
        rect(u, 84., 9., 7., color);
        rect(u, 91., 9., 2., dark);
        rect(u + 4., 93., 1.5, 6., dark);
    };
    match kind {
        ShopKind::Bank if bay < 3 => {
            rect(0., 55., 50., 7., accent);
            for u in [3., 26.] {
                rect(u, 64., 20., 35., steel);
                rect(u + 3., 67., 14., 10., css("#26557f"));
                rect(u + 5., 69., 8., 1.5, css("#d8ecf8"));
                rect(u + 5., 72., 10., 1.5, css("#9cc5e0"));
                rect(u + 3., 79., 14., 6., css("#8d989d"));
                rect(u + 5., 81., 6., 1.5, dark);
                rect(u + 13., 80., 3., 3., css("#58c08a"));
                rect(u + 1., 87., 18., 10., css("#e7eae8"));
            }
        }
        ShopKind::Bank => {
            rect(4., 60., 34., 9., dark);
            rect(7., 62., 9., 5., css("#ff8a4c"));
            rect(20., 63., 14., 2., css("#e9eef0"));
            for u in [9., 32.] {
                disc(u, 77., 3., css("#caa184"));
                rect(u - 4., 80., 8., 5., css("#394b66"));
            }
            rect(0., 84., 50., 15., wood);
            rect(0., 83., 50., 2., css("#f3f1ea"));
            rect(20., 77., 1.5, 7., css("#eef6f8"));
        }
        ShopKind::Clinic if bay % 2 == 0 => {
            rect(5., 60., 26., 14., css("#f7f8f5"));
            rect(16., 62., 4., 10., accent);
            rect(13., 65., 10., 4., accent);
            disc(39., 78., 3., css("#caa184"));
            rect(35., 81., 8., 4., css("#f7fafa"));
            rect(0., 84., 50., 15., css("#eceee9"));
            rect(0., 83., 50., 2., wood);
            rect(0., 95., 50., 2., accent);
        }
        ShopKind::Clinic => {
            rect(6., 59., 15., 18., css("#f3efe2"));
            rect(8., 62., 11., 7., css("#93b8a5"));
            rect(27., 58., 17., 41., css("#b9a68d"));
            rect(40., 78., 2., 4., dark);
            for u in [2., 12.] {
                seat(u, css("#5f8d8a"));
            }
        }
        ShopKind::Laundry => {
            for (u, y) in [(1., 56.), (24., 56.), (1., 78.), (24., 78.)] {
                rect(u, y, 21., 20., css("#eef1f1"));
                rect(u + 2., y + 1.5, 12., 2., css("#9aa7ad"));
                disc(u + 10.5, y + 11.5, 7.5, steel);
                disc(u + 10.5, y + 11.5, 5.8, css("#33434d"));
                disc(u + 9.5, y + 13., 3.4, if (u + y) as usize % 4 == bay % 4 { css("#8ea9bb") } else { css("#c98f76") });
            }
        }
        _ => {
            // Desks under a map or a notice board.
            if bay % 2 == 0 {
                rect(4., 58., 38., 18., css("#f2ecd4"));
                rect(6., 60., 34., 14., css("#bcd2b4"));
                rect(6., 66., 34., 2., css("#f8f4e4"));
                rect(21., 60., 2., 14., css("#f8f4e4"));
                rect(27., 69., 8., 3., css("#8fb6d0"));
            } else {
                rect(5., 57., 16., 24., css("#8a7a66"));
                for k in (0..3).map(f64::from) {
                    rect(6., 58. + k * 8., 14., 6., css("#5d6468"));
                    rect(7., 59. + k * 8., 11., 5., accent);
                }
            }
            rect(27., 77., 11., 8., dark);
            rect(28., 78., 9., 6., css("#a9cbe0"));
            rect(31., 85., 3., 2., dark);
            rect(2., 87., 44., 3., wood);
            rect(4., 90., 2., 10., dark);
            rect(42., 90., 2., 10., dark);
            seat(13., css("#46505c"));
        }
    }
}

/// AppleMyungjo has its ink 0.13 em above the middle of the em box (measured
/// over the made-up names), where the sans is centred. Signs have their words
/// in the middle of the panel.
pub(super) const SERIF_DROP: f64 = 0.13;

fn lettering(c: &Pen, s: &Front) {
    let [base, fg, accent] = palette(s).map(hex);
    let Front { kind, name, seed, floor, .. } = *s;
    // A preset gives the chains their own words, which start with the title.
    let name = operators::sign(name).0[0];
    let dining = matches!(kind, ShopKind::Restaurant | ShopKind::Fastfood | ShopKind::Bar);
    let rect = |x: f64, y: f64, w: f64, h: f64, color: Ink| {
        c.set_fill_style(color);
        c.fill_rect(x, y, w, h);
    };
    let label = |x: f64, y: f64, size: f64, width: f64, color: Ink, text: &str, serif: bool| {
        c.set_font(if serif {
            Font::new(&["AppleMyungjo", "Batang", "serif"], 800, size)
        } else {
            Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 900, size)
        });
        c.set_fill_style(color);
        c.fill_text(text, x, y + if serif { size * SERIF_DROP } else { 0. }, width);
    };
    let circle = |x: f64, y: f64, r: f64, color: Ink| {
        c.set_fill_style(color);
        c.begin_path();
        c.arc(x, y, r, 0., 2. * js::PI);
        c.fill();
    };
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    rect(0., 0., CELL_W, if floor == 1. { CELL_H } else { CELL_H * 0.5 }, base);
    let title = descriptor(name).unwrap_or(category(kind));
    rect(0., 0., 240., 4., css("#ffffff1d"));
    rect(0., 36., 240., 4., css("#10142135"));
    if kind == ShopKind::Clinic || kind == ShopKind::Pharmacy {
        circle(23., 20., 14., accent);
        rect(14., 17., 18., 6., css("#fff"));
        rect(20., 11., 6., 18., css("#fff"));
    } else if dining || kind == ShopKind::Market {
        let x = if seed % 2. != 0. || (s.known && floor > 1.) { 20. } else { 220. };
        circle(x, 20., 14., accent);
        if kind == ShopKind::Restaurant {
            c.set_fill_style(css("#fffae7"));
            c.begin_path();
            c.arc(x, 20., 9., 0., js::PI);
            c.fill();
            rect(x - 10., 19., 20., 2., css("#fffae7"));
            rect(x - 4., 28., 8., 1.5, css("#fffae7"));
            for q in [-5., 0., 5.] {
                rect(x + q, 11. + js::abs(q) * 0.5, 1.8, 5., css("#fffae7"));
            }
        } else {
            label(x, 20., 14., 23., css("#fff7dc"), if kind == ShopKind::Bar { "BAR" } else { title }, true);
        }
    } else {
        rect(2., 34., 236., 4., accent);
        rect(4., 3., 54., 2., accent);
    }
    let right = s.known && floor > 1.;
    let center = if (dining || kind == ShopKind::Market) && seed % 2. == 0. && !right {
        103.
    } else if kind == ShopKind::Pharmacy || kind == ShopKind::Clinic || dining || kind == ShopKind::Market {
        138.
    } else {
        120.
    };
    let title_at = |y: f64, color: Ink| {
        label(
            center - (if right { 13. } else { 0. }),
            y,
            if js::length(name) <= 6 { 29. } else { 25. },
            if right { 155. } else { 185. },
            color,
            name,
            dining && seed % 3. != 0.,
        )
    };
    title_at(21.7, css("#10131888"));
    title_at(20., fg);
    if right {
        rect(208., 6., 28., 28., accent);
        label(222., 20., 17., 24., css("#fff"), &format!("{}F", js::string(floor)), false);
    }
    // The tall side sign uses the category for long names, avoiding clipped
    // branch names and unreadable strings of tiny syllables at rail speed.
    if floor > 1. {
        c.scale(1., 0.5);
    }
    rect(246., 0., 42., 116., base);
    rect(248., 2., 38., 5., accent);
    rect(248., 109., 38., 5., accent);
    let short = name.replace(|c: char| c.is_whitespace() || c == '\u{feff}', "");
    if (title == "매장" || title == "서비스") && js::length(&short) > 5 {
        c.save();
        c.translate(267., 58.);
        c.rotate(-js::PI / 2.);
        label(0., 0., 20., 94., fg, name, false);
        c.restore();
    } else {
        let hangul = !short.is_empty() && short.chars().all(|c| ('가'..='힣').contains(&c));
        let blade: Vec<String> =
            if js::length(&short) <= 5 && hangul { &short } else { title }.chars().map(String::from).collect();
        let length = blade.len() as f64;
        let step = js::min(30., 98. / length);
        for (i, letter) in blade.iter().enumerate() {
            label(267., 59. + (i as f64 - (length - 1.) * 0.5) * step, step * 0.94, 32., fg, letter, dining);
        }
    }
    if floor > 1. {
        return;
    }
    let warm = dining || kind == ShopKind::Beauty;
    rect(0., 41., 242., 75., if warm { css("#433832") } else { css("#7d878b") });
    rect(0., 48., 242., 56., if warm { css("#76513b") } else { css("#afbab8") });
    if dining {
        rect(0., 60., 242., 8., css("#463429"));
        for j in (0..21).map(f64::from) {
            let x = 7. + 11. * j;
            rect(x, 61., 9., 6., css("#c4aa82"));
            rect(x + 1., 62., 7., 1.5, css("#faf6e3"));
            rect(x + 2., 65., 5., 1., css("#4b3e33"));
        }
        let tables = 4. + seed % 3.;
        for j in (0..js::ceil(tables) as i32).map(f64::from) {
            let x = 12. + j * 220. / tables;
            circle(x, 56., 12., css("#ffb2473d"));
            circle(x, 56., 7., css("#ffba4c66"));
            rect(x, 42., 1., 13., css("#191c20"));
            circle(x, 57., 4., css("#ffdc93"));
            rect(x - 7., 53., 14., 5., css("#272424"));
            rect(x - 9., 80., 18., 23., css("#392b26"));
            rect(x + 12., 71., 12., 23., css("#e9dabc"));
            rect(x + 15., 74., 6., 10., css("#b33c2a"));
            rect(x + 3., 81., 4., 6., css("#213f33"));
            rect(x + 4., 78., 2., 4., css("#213f33"));
            rect(x + 3., 82., 4., 3., css("#e4dbcb"));
            rect(x + 32., 72., 11., 15., css("#312e2b"));
            rect(x + 33., 73., 9., 12., css("#d9be8c"));
        }
        rect(0., 87., 242., 4., css("#bc925c"));
        rect(0., 91., 242., 21., css("#4a332b"));
        for i in (0..20).map(f64::from) {
            rect(i * 12., 92., 1., 20., css("#362c29"));
        }
    } else {
        for j in (0..5).map(f64::from) {
            rect(10. + j * 49., 47., 25., 2., css("#fffce9"));
        }
        for i in (0..5).map(f64::from) {
            let x = i * 50.;
            if matches!(kind, ShopKind::Bank | ShopKind::Clinic | ShopKind::Estate | ShopKind::Laundry | ShopKind::Service) {
                room(c, kind, x, i as usize, accent);
                continue;
            }
            rect(x, 55., 43., 48., css("#51575b"));
            if kind == ShopKind::Beauty || kind == ShopKind::Fashion {
                rect(x + 4., 57., 35., 39., css("#ab988a"));
                rect(x + 1., 87., 41., 16., css("#573e36"));
                rect(x + 7., 59., 1., 25., css("#ffe7ba"));
            } else {
                for j in (0..4).map(f64::from) {
                    let y = 58. + j * 11.;
                    for k in (0..7).map(f64::from) {
                        let u = x + k * 6. + 2.;
                        let code = (k * (j + 3.) + i + seed) % 6.;
                        let color =
                            [css("#d49e85"), css("#4773a0"), css("#f8ebd9"), css("#4b957e"), css("#e1ad40"), css("#bd4943")]
                                [code as usize];
                        rect(u, y + code % 3., 5., 8. - code % 3., color);
                        rect(u, y + 3., 4., 3., css("#ffffffbf"));
                        rect(u + 1., y + 4., 2., 1., css("#1d202560"));
                    }
                    rect(x, y + 8., 43., 2., css("#ece0cc"));
                }
            }
        }
    }
    // Diagonal reflection and window decals are behind the mullions.
    c.begin_path();
    c.move_to(0., 41.);
    c.line_to(205., 41.);
    c.line_to(0., 90.);
    c.set_fill_style(css("#dcefff2b"));
    c.fill();
    if kind == ShopKind::Estate {
        for j in (0..3).map(f64::from) {
            for i in (0..6).map(f64::from) {
                let x = 5. + i * 17.;
                let y = 71. + j * 12.;
                rect(x, y, 16., 11., css("#f6f0d4"));
                rect(x, y, 16., 3., if i % 2. != 0. { accent } else { css("#3581ad") });
                rect(x + 2., y + 5., 12., 1., css("#6f6f68"));
                rect(x + 2., y + 7., 8., 1., css("#6f6f68"));
            }
        }
    } else {
        rect(11., 67., 32., 30., css("#eeeeeb"));
        rect(12., 68., 30., 28., base);
        label(
            27.,
            82.,
            if kind == ShopKind::Pharmacy { 23. } else { 13. },
            27.,
            fg,
            if kind == ShopKind::Pharmacy { "약" } else { title },
            false,
        );
        if dining && seed % 3. != 1. {
            for j in (0..2).map(f64::from) {
                let x = 188. + j * 27.;
                rect(x, 67., 24., 31., css("#faf1db"));
                rect(x + 1., 68., 22., 5., accent);
                circle(x + 12., 84., 9., css("#422e23"));
                circle(x + 12., 84., 7., if j != 0. { css("#cb5d34") } else { css("#e69b4f") });
                for k in (0..6).map(f64::from) {
                    circle(
                        x + 12. + js::cos(k) * 5.,
                        84. + js::sin(k) * 4.,
                        1.5,
                        if k % 2. != 0. { css("#479048") } else { css("#fdefb3") },
                    );
                }
                rect(x + 5., 94., 14., 2., css("#402f2c"));
            }
        }
    }
}
static SHADE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
// Continue the threshold to the limit of the cleared frontage. Follow
// both components of the local pavement gradient on hillside streets.
fn apron(b: &Batch, s: &Front, land: &dyn Land, start: f64) {
    let Front { x, z, angle, width, .. } = *s;
    let c = js::cos(angle);
    let d = js::sin(angle);
    let ax = |u: f64, v: f64| x + c * u - d * v;
    let az = |u: f64, v: f64| z + d * u + c * v;
    let end = 1.96;
    if [-width / 2., 0., width / 2.].into_iter().any(|u| b.on_street(ax(u, end), az(u, end), 0.04)) {
        return;
    }
    let y = |u: f64, v: f64| pavement(land, ax(u, v), az(u, v));
    let depth = end - start;
    let mid = (start + end) * 0.5;
    let span = (width + 0.2) / 4.;
    let mut matrix = Matrix4::new();
    for i in (0..4).map(f64::from) {
        let u = (i - 1.5) * span;
        let dh = y(u + span * 0.5, mid) - y(u - span * 0.5, mid);
        let dv = y(u, end) - y(u, start);
        matrix.set([
            c * span,
            0.,
            -d * depth,
            ax(u, mid),
            dh,
            0.18,
            dv,
            y(u, mid) - 0.033,
            d * span,
            0.,
            c * depth,
            az(u, mid),
            0.,
            0.,
            0.,
            1.,
        ]);
        b.add(&SHADE, Mat::BASE, &matrix, if i % 2. != 0. { 0xb7b4ae } else { 0xbcbab4 });
    }
}
/// The canvas of a tile and the cell of each tenant on it.
struct Sheet {
    width: f64,
    height: f64,
    origins: Vec<[f64; 2]>,
}
#[derive(Default)]
pub struct Shopfronts {
    coffee: CafeFronts,
    /// Each tenant with the index of its first vertex.
    tenants: Vec<(Front, usize)>,
    /// 간판이 꺼진 가게들의 `tenants` 안의 자리.
    dark: Vec<usize>,
    vertices: Vec<Vertex>,
    uv: Vec<[f64; 2]>,
    mode: Option<LightMode>,
    /// Projecting signs of this tile with their heights.
    blades: Vec<(Vector3, f64)>,
}
impl Shopfronts {
    pub fn add(&mut self, b: &Batch, sites: &[Front], skirt: f64, pitch: f64, land: &dyn Land, (mode, trade): (LightMode, Option<Trade>)) {
        self.mode = Some(mode);
        for s in sites {
            let ceiling = skirt + s.floor * pitch - 0.05;
            // 카페에는 셔터가 없다. 영업이 끝나면 불만 꺼진다.
            let open = || trade.is_none_or(|now| !after_hours(s.kind, s.seed, now));
            if s.floor == 1. && cafes(s.kind) && self.coffee.add(b, &cafe(s), ceiling, land, mode, open()) {
                apron(b, s, land, 1.42);
                continue;
            }
            self.shop(b, s, ceiling, pitch, land, (mode, trade));
        }
    }
    fn shop(&mut self, b: &Batch, s: &Front, mut ceiling: f64, pitch: f64, land: &dyn Land, (mode, trade): (LightMode, Option<Trade>)) {
        let Front { x, z, width: w, angle, floor, seed, density, .. } = *s;
        if land.on_track(x, z, w + 0.5, 3.4, angle) || land.water(x, z) {
            return;
        }
        let dx = js::cos(angle);
        let dz = js::sin(angle);
        let ax = |u: f64, v: f64| x + dx * u - dz * v;
        let az = |u: f64, v: f64| z + dz * u + dx * v;
        let clear = |v: f64| [-w / 2., 0., w / 2.].into_iter().all(|u| !b.on_street(ax(u, v), az(u, v), 0.09));
        if !clear(0.48) {
            return;
        }
        let ground = floor == 1.;
        let raw = ceiling;
        let open = || !ground || crate::material::WEB_LOOK || placing::open_front(land, w, &|u, v| [ax(u, v), az(u, v)]);
        let wide = clear(1.52) && open();
        let [tone, _, accent] = palette(s);
        let frame = if seed % 3. == 1. { 0x34373b } else { 0x514941 };
        let start = self.uv.len();
        let box_ = |u: f64, v: f64, y: f64, width: f64, depth: f64, height: f64, color: u32, key: Mat| {
            b.block(key, ax(u, v), y, az(u, v), width, height, depth, color, -angle)
        };
        let mut panel = |u: f64, v: f64, y: f64, width: f64, height: f64, [a, r, c, d]: [f64; 4], turn: f64| {
            let cx = ax(u, v);
            let cz = az(u, v);
            let e = js::cos(angle + turn) * width * 0.5;
            let f = js::sin(angle + turn) * width * 0.5;
            for q in [-1., 1.] {
                for k in [-1., 1.] {
                    self.vertices.push(Vertex::at([cx + e * k, y + q * height * 0.5, cz + f * k], [0.; 2]));
                    self.uv.push([a + if k < 0. { 0. } else { c }, r + if q > 0. { 0. } else { d }]);
                }
            }
        };
        let mut high = 0.;
        let mut low = 0.;
        if ground {
            let mut grades = vec![];
            for u in [-w / 2., 0., w / 2.] {
                for v in [0., if wide { 0.84 } else { 0.39 }] {
                    grades.push(pavement(land, ax(u, v), az(u, v)));
                }
            }
            low = js::min_of(grades.iter().copied());
            high = js::max_of(grades) + 0.105;
            if high - low > 0.84 || ceiling - high < 2.46 {
                return;
            }
            ceiling = js::min(ceiling, high + 4.1);
        } else if pitch < 1.9 {
            return;
        }
        self.tenants.push((s.clone(), start));
        let tones = [tone, accent, frame];
        let wall = Wall { high, ceiling, raw, pitch, wide, tones, mode, trade, land };
        let dressed = if crate::material::WEB_LOOK { None } else { placing::front(b, s, &wall, &mut self.blades, &mut panel) };
        let awning = dressed.as_ref().is_some_and(|d| d.awning);
        // 위층은 영업이 끝나면 간판만 꺼진다. 꾸미지 않은 1층은 셔터가 없어 간판과 안이 함께 꺼진다. 낮의 간판은 나누지 않는다.
        let off = mode != LightMode::Day
            && trade.is_some_and(|now| match ground {
                true => dressed.is_none() && !open_all_night(s.name) && after_hours(s.kind, seed, now) && timer_off(seed, now),
                false => sign_off(s.kind, s.name, seed, now),
            });
        if off || dressed.as_ref().is_some_and(|d| d.dark) {
            self.dark.push(self.tenants.len() - 1);
        }
        let h = match &dressed {
            Some(d) => d.h,
            None if ground => js::min(0.93, (ceiling - high) * 0.25),
            None => js::min(0.95, pitch * 0.31),
        };
        let head = ceiling - h;
        let v = if ground { 0.37 } else { 0.21 };
        if dressed.is_none() {
            box_(0., v * 0.5 - 0.01, ceiling - h / 2., w, v + 0.02, h, tone, Mat::BASE);
            panel(0., v + 0.009, ceiling - h / 2., w - 0.06, h - 0.035, [3., 2., 234., 36.], 0.);
        }
        box_(0., v - 0.11, ceiling - h - 0.036, w + 0.04, 0.27, 0.072, frame, Mat::BASE);
        if dressed.is_none() && wide && (density == 2. || (density == 1. && seed % 3. != 0.) || s.kind == ShopKind::Pharmacy) {
            // Anchor the blade within its storey, with room for a neighbour above.
            let extent = if ground { js::min(1.38, ceiling - high - 2.07) } else { js::min(2.56, pitch - 0.42) };
            let offset = (if ground && seed % 2. != 0. { 1. } else { -1. }) * (w * 0.5 - 0.24);
            // In the app a sign ends 1 m from the wall, as the city asks and
            // photographs 21409 and 21695 suggest. The web has it 35 to 47 cm farther.
            let (span, out) = match (WEB_LOOK, ground) {
                (true, true) => (0.65, 1.02),
                (true, false) => (0.89, 1.02),
                (false, true) => (0.58, 0.71),
                (false, false) => (0.72, 0.64),
            };
            let arm = if WEB_LOOK { (0.38, 0.79) } else { (out / 2., out) };
            let mid = ceiling - 0.11 - extent * 0.5;
            if extent > 0.6 {
                box_(offset, arm.0, mid, 0.091, arm.1, extent * 0.66, frame, Mat::BASE);
                box_(offset, out, mid, 0.173, span, extent, tone, Mat::BASE);
                for side in [-1., 1.] {
                    panel(
                        offset + side * 0.092,
                        out,
                        mid,
                        span - 0.035,
                        extent - 0.036,
                        if ground { [248., 2., 38., 112.] } else { [248., 1., 38., 56.] },
                        -side * js::PI * 0.5,
                    );
                }
            }
        }
        if !ground {
            return;
        }
        let height = head - high;
        let mid = high + height * 0.5;
        let glass = if wide && !awning { 0.47 } else { 0.28 };
        let door = (seed % 3. - 1.) * js::min(2.1, w * 0.5 - 1.32);
        let depth = if wide { 0.91 } else { 0.39 };
        box_(
            0.,
            depth * 0.5 - 0.02,
            (high + low - 0.21) * 0.5,
            w + 0.08,
            depth + 0.04,
            high - low + 0.21,
            0x99968f,
            Mat::BASE,
        );
        if dressed.is_some_and(|d| d.closed) {
            if wide {
                apron(b, s, land, 0.86);
            }
            return;
        }
        panel(0., 0.052, mid, w - 0.03, height, [3., 43., 234., 70.], 0.);
        box_(0., glass - 0.04, mid, w - 0.09, 0.015, height - 0.025, 0x9db2c1, Mat::GLASS);
        for side in [-1., 1.] {
            let jamb = door + side * 0.79;
            let span = w * 0.5 - side * jamb;
            box_(side * (w * 0.5 - 0.065), glass * 0.5, mid, 0.13, glass + 0.13, height, frame, Mat::BASE);
            box_(jamb, glass, mid, 0.074, 0.095, height, frame, Mat::BASE);
            box_(jamb + side * span * 0.5, glass, high + 0.14, span, 0.12, 0.28, frame, Mat::BASE);
            let bays = js::ceil(span / 1.67);
            for j in (1..js::ceil(bays) as i32).map(f64::from) {
                box_(jamb + side * span * j / bays, glass, mid, 0.049, 0.08, height, frame, Mat::BASE);
            }
            box_(door + side * 0.09, glass + 0.06, high + 1.04, 0.032, 0.039, 0.56, 0xc7cbcb, Mat::STEEL);
        }
        box_(door, glass, mid, 0.037, 0.061, height, frame, Mat::BASE);
        box_(0., glass, head - 0.19, w, 0.1, 0.065, frame, Mat::BASE);
        if !wide {
            return;
        }
        apron(b, s, land, 0.86);
        if awning {
            return;
        }
        if (seed % 4. != 0. || s.kind == ShopKind::Market) && height > 2.34 {
            let overhang = if seed % 2. != 0. { 1.32 } else { 1.05 };
            let center = v3(ax(0., 0.12 + overhang / 2.), head - 0.13, az(0., 0.12 + overhang / 2.));
            let rotation = *Quaternion::default().set_from_euler(Euler::ordered(0.24, -angle, 0., Order::YXZ));
            let cloth = if seed % 3. == 0. { accent } else { tone };
            let matrix = *Matrix4::new().compose(center, rotation, v3(w + 0.12, 0.082, overhang));
            b.add(&SHADE, Mat::BASE, &matrix, cloth);
            box_(0., 0.12 + overhang, head - 0.34, w + 0.12, 0.058, 0.17, cloth, Mat::BASE);
            box_(0., 0.12 + overhang, head - 0.405, w + 0.1, 0.065, 0.029, 0xe9d8ba, Mat::BASE);
        } else {
            box_(0., 0.48, head - 0.061, w, 0.98, 0.12, frame, Mat::BASE);
        }
        let (tube, tone) = if off { (Mat::BASE, 0xb8b8ae) } else { strip(&b.kit, mode, 0xb8b8ae, 0xffeec5) };
        box_(0., 0.63, head - 0.25, w * 0.84, 0.09, 0.04, tone, tube);
    }
    fn sheet(&self) -> Sheet {
        // Upper floors have no interior, so two sets of signs share one cell.
        // Keep the fascia at full resolution even on a dense commercial block.
        let ground = self.tenants.iter().filter(|t| t.0.floor == 1.).count() as f64;
        let cells = ground + js::ceil((self.tenants.len() as f64 - ground) / 2.);
        let cols = js::ceil(js::sqrt(cells * CELL_H / CELL_W));
        let (width, height) = (cols * CELL_W, js::ceil(cells / cols) * CELL_H);
        let (mut lower, mut upper) = (0., 0.);
        let origins: Vec<[f64; 2]> = self
            .tenants
            .iter()
            .map(|(front, _)| {
                let cell = if front.floor == 1. {
                    lower += 1.;
                    lower - 1.
                } else {
                    upper += 1.;
                    ground + (upper - 1.) * 0.5
                };
                [js::floor(cell % cols) * CELL_W, (js::floor(cell / cols) + cell % 1.) * CELL_H]
            })
            .collect();
        Sheet { width, height, origins }
    }
    fn draw(&self, c: &Pen, origins: &[[f64; 2]]) {
        for ((front, _), origin) in self.tenants.iter().zip(origins) {
            c.set_transform(1., 0., 0., 1., origin[0], origin[1]);
            lettering(c, front);
        }
    }
    pub fn finish(&mut self, b: &Batch) {
        self.coffee.finish(b);
        if self.tenants.is_empty() {
            return;
        }
        let Sheet { width, height, origins } = self.sheet();
        // Patches are local to each tenant until the tile's final size is known.
        let mut g = Geometry { vertices: std::mem::take(&mut self.vertices), ..Geometry::default() };
        g.has.uv = true;
        let ends = self.tenants.iter().skip(1).map(|t| t.1).chain([g.vertices.len()]);
        for (((_, start), end), origin) in self.tenants.iter().zip(ends).zip(&origins) {
            for (v, uv) in g.vertices[*start..end].iter_mut().zip(&self.uv[*start..end]) {
                v.uv = [((uv[0] + origin[0]) / width) as f32, (1. - (uv[1] + origin[1]) / height) as f32];
            }
        }
        // 꺼진 간판은 같은 그림을 쓰되 따로 그린다.
        let mut dark = Geometry { has: g.has, ..Geometry::default() };
        for i in self.dark.drain(..).rev() {
            let end = self.tenants.get(i + 1).map_or(g.vertices.len(), |t| t.1);
            dark.vertices.extend(g.vertices.drain(self.tenants[i].1..end));
        }
        let map = canvas_map(width, height, |c, _, _| self.draw(c, &origins));
        let map = Arc::new(map);
        let emissive_intensity = sign_light(self.mode.unwrap_or(LightMode::Day));
        let shut_intensity = shut_sign_light(self.mode.unwrap_or(LightMode::Day));
        // Each tile has its own sheet, released with the tile.
        for (mut g, emissive_intensity, glow, tail) in [(g, emissive_intensity, Glow::Sign, ""), (dark, shut_intensity, Glow::ShutSign, SHUT)] {
            if g.vertices.is_empty() {
                continue;
            }
            for k in (0..g.vertices.len() as u32).step_by(4) {
                g.indices.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
            }
            let name = format!("{SIGNS} {}{tail}", map.id);
            let lit = Material { map: Some(map.clone()), roughness: 0.56, emissive_map: Some(map.clone()), ..Material::standard() };
            let key = own_material(b, &name, Material { name: SIGNS.into(), emissive: color(0xffffff), emissive_intensity, ..lit });
            follow(&b.kit, key, glow);
            b.push(Draw::new(g.compute_vertex_normals().bound(), key));
        }
        self.tenants.clear();
        self.blades.clear();
        self.uv.clear();
    }
}
/// How bright the signs are, flat or raised.
pub(super) fn sign_light(mode: LightMode) -> f64 {
    match mode {
        LightMode::Night => 1.19,
        LightMode::Dusk => 0.73,
        LightMode::Day => 0.2,
    }
}
/// 영업이 끝난 간판. 낮에는 연 가게와 같고 저녁부터 꺼진다.
pub(super) fn shut_sign_light(mode: LightMode) -> f64 {
    if mode == LightMode::Day { sign_light(mode) } else { 0. }
}
/// 칸마다 제 그림을 갖는 재질의 이름. 그림의 번호가 붙고, 꺼진 것은 `SHUT`으로 끝난다.
pub(super) const SIGNS: &str = "Seoul shop signs";
pub(super) const SHUT: &str = " shut";
/// A material outside the shared table of the web: it keeps its own name and
/// side, and goes with the model that shows it. `name` tells it from others.
pub(super) fn own_material(b: &Batch, name: &str, material: Material) -> Mat {
    let (side, title) = (material.side, material.name.clone());
    let key = b.kit.set(name, material);
    b.kit.edit(key, false, |m| {
        m.name = title;
        m.side = side;
        m.force_single_pass = false;
    });
    b.own_sign(key);
    key
}
fn cafe(s: &Front) -> korean_cafes::Site {
    korean_cafes::Site { x: s.x, z: s.z, angle: s.angle, width: s.width, name: s.name, kind: s.kind, floors: Some(s.floors) }
}

#[cfg(test)]
impl Front {
}
#[cfg(test)]
impl Shopfronts {
}

#[cfg(test)]
mod shutting {
    use super::*;
    use crate::material::{Surfaces, mat};
    use crate::model::Shape;
    use crate::scene::shop_hours::testing::{DECEMBER, at};
    use crate::scene::storefronts::testing::{Ground, batch};
    use crate::scene::subway_entrances::entrances;

    /// 용산의 한 벽에 선 가게와 카페를 그린 칸의 재질들.
    fn street(mode: LightMode, trade: Option<Trade>) -> (Arc<Surfaces>, Vec<Mat>, Vec<Mat>) {
        let e = entrances().find(|e| e.station == "용산").unwrap();
        let land = Ground::new(true);
        let front = |i: usize, kind: ShopKind| Front {
            x: e.x + 9. * i as f64, z: e.z, angle: 0., width: 7., offset: 0., edge: 0., name: "느티상점", kind, density: 0., floor: 1., floors: 1.,
            known: true, seed: 1000. + i as f64,
        };
        let sites = [ShopKind::Estate, ShopKind::Bar, ShopKind::Cafe].into_iter().enumerate().map(|(i, k)| front(i, k)).collect::<Vec<_>>();
        let b = batch();
        let mut shops = Shopfronts::default();
        for s in &sites {
            // 땅이 기울어 가게마다 제 바닥에 세운다.
            shops.add(&b, std::slice::from_ref(s), pavement(&land, s.x, s.z), 3.6, &land, (mode, trade));
        }
        shops.finish(&b);
        let kit = b.kit.clone();
        let m = b.finish();
        (kit, m.draws.iter().map(|d| d.material).collect(), m.signs)
    }
    /// 낮에는 간판의 그림이 하나씩이고, 밤에 닫힌 가게가 있으면 꺼진 것이 같은 그림으로 더해진다.
    #[test]
    fn shut_signs_share_the_sheet_of_the_tile() {
        if WEB_LOOK {
            return;
        }
        let dark = |kit: &Surfaces, keys: &[Mat]| {
            keys.iter().filter(|k| kit.material(**k).map.as_ref().is_some_and(|m| [SIGNS, korean_cafes::SHEET].iter().any(|t| mat(&format!("{t} {}{SHUT}", m.id)) == **k))).count()
        };
        for (mode, trade, want) in [
            (LightMode::Day, None, 0),
            (LightMode::Day, Some(at(DECEMBER, 12.)), 0),
            (LightMode::Night, None, 0),
            // 술집만 열려 있다.
            (LightMode::Night, Some(at(DECEMBER, 24.5)), 2),
        ] {
            let (kit, draws, signs) = street(mode, trade);
            assert_eq!(dark(&kit, &draws), want, "{mode:?} {trade:?}");
            assert!(signs.len() >= 2 && signs.iter().all(|k| kit.has(*k)), "{mode:?} {trade:?}");
            // 칸과 함께 놓으면 남지 않는다.
            let before = kit.names().len();
            signs.iter().for_each(|k| kit.drop_sign(*k));
            assert_eq!(kit.names().len(), before - signs.len());
        }
    }
    /// 위층 간판은 새벽에 일부만 켜져 있고, 정오에는 시각이 없을 때와 정점까지 같다.
    #[test]
    fn signs_upstairs_are_split_after_hours_only() {
        if WEB_LOOK {
            return;
        }
        // 가게를 꾸미는 곳과 그렇지 않은 곳.
        let e = entrances().find(|e| e.station == "용산").unwrap();
        for [x, z] in [[e.x, e.z], [0., 0.]] {
            let build = |mode: LightMode, trade: Option<Trade>| {
                let land = Ground::new(true);
                let b = batch();
                let mut shops = Shopfronts::default();
                for i in 0..40 {
                    let s = Front {
                        x: x + 9. * f64::from(i), z, angle: 0., width: 7., offset: 0., edge: 0., name: "느티의원", kind: ShopKind::Clinic,
                        density: 2., floor: 2., floors: 3., known: true, seed: 1000. + f64::from(i * 7919),
                    };
                    shops.add(&b, std::slice::from_ref(&s), pavement(&land, s.x, s.z), 3.6, &land, (mode, trade));
                }
                shops.finish(&b);
                let kit = b.kit.clone();
                let sheets: Vec<_> = b.finish().draws.into_iter().filter(|d| &*kit.material(d.material).name == SIGNS).collect();
                let maps: Vec<u64> = sheets.iter().map(|d| kit.material(d.material).map.as_ref().unwrap().id).collect();
                (sheets.into_iter().map(|d| d.shape).collect::<Vec<_>>(), maps)
            };
            let (noon, maps) = build(LightMode::Day, Some(at(DECEMBER, 12.)));
            assert_eq!(maps.len(), 1);
            assert!(noon == build(LightMode::Day, None).0);
            let (_, maps) = build(LightMode::Night, Some(at(DECEMBER, 5.)));
            assert!(maps.len() == 2 && maps[0] == maps[1], "{maps:?}");
            assert_eq!(build(LightMode::Night, Some(at(DECEMBER, 18.))).1.len(), 1);
        }
    }
    /// 꾸미지 않은 1층은 정오와 22시에 시각이 없을 때와 정점까지 같고, 그 뒤 나뉘어 꺼져 새벽에는 띠등까지 모두 꺼진다.
    #[test]
    fn plain_shops_go_dark_after_their_hours() {
        if WEB_LOOK {
            return;
        }
        let build = |mode: LightMode, trade: Option<Trade>| {
            let land = Ground::new(true);
            let b = batch();
            let mut shops = Shopfronts::default();
            for i in 0..40 {
                let s = Front {
                    x: 9. * f64::from(i % 8), z: 30. * f64::from(i / 8), angle: 0., width: 7., offset: 0., edge: 0., name: "느티상점", kind: ShopKind::Retail,
                    density: 2., floor: 1., floors: 3., known: true, seed: 1000. + f64::from(i * 7919),
                };
                shops.add(&b, std::slice::from_ref(&s), pavement(&land, s.x, s.z), 3.6, &land, (mode, trade));
            }
            shops.finish(&b);
            let kit = b.kit.clone();
            let draws = b.finish().draws;
            let tubes = draws.iter().any(|d| d.material == Mat::LIGHT);
            // 간판마다 정점의 수와 밝기.
            let sheets: Vec<(usize, f64, u64)> = draws
                .iter()
                .filter(|d| &*kit.material(d.material).name == SIGNS)
                .map(|d| {
                    let (Shape::Standard(g), m) = (&d.shape, kit.material(d.material)) else { panic!() };
                    (g.vertices.len(), m.emissive_intensity, m.map.as_ref().unwrap().id)
                })
                .collect();
            (draws.into_iter().map(|d| d.shape).collect::<Vec<_>>(), sheets, tubes)
        };
        let [day, night] = [LightMode::Day, LightMode::Night].map(|mode| build(mode, None));
        assert!(day.1.len() == 1 && night.1.len() == 1 && night.2);
        assert!(day.0 == build(LightMode::Day, Some(at(DECEMBER, 12.))).0);
        let ten = build(LightMode::Night, Some(at(DECEMBER, 22.)));
        assert!(night.0 == ten.0 && ten.1.len() == 1 && ten.1[0].1 == sign_light(LightMode::Night) && ten.2);
        let mut lit = night.1[0].0;
        for hour in [23., 24.5] {
            let (_, sheets, _) = build(LightMode::Night, Some(at(DECEMBER, hour)));
            assert!(sheets.len() == 2 && sheets[0].2 == sheets[1].2 && sheets[1].1 == 0., "{hour}: {sheets:?}");
            assert!(sheets[0].0 < lit && sheets[0].0 + sheets[1].0 == night.1[0].0, "{hour}: {sheets:?}");
            lit = sheets[0].0;
        }
        let (_, sheets, tubes) = build(LightMode::Night, Some(at(DECEMBER, 5.)));
        assert!(sheets.len() == 1 && sheets[0].0 == night.1[0].0 && sheets[0].1 == 0. && !tubes, "{sheets:?}");
    }
}

#[cfg(test)]
mod cost {
    use super::*;
    use crate::scene::shop_map::{load_shop_map, shops_at};

    /// `cargo test -p seoul-port --release -- --ignored --nocapture shopfronts::cost`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_the_signs() {
        unsafe extern "C" {
            fn clock_gettime_nsec_np(clock: u32) -> u64;
        }
        // Time this thread has really worked, whatever else the machine does.
        let now = || unsafe { clock_gettime_nsec_np(16) } as f64 / 1e6;
        use crate::seoul::city::{read, unzip};
        load_shop_map(&read("data/seoul-shops.bin").unwrap()).unwrap();
        let rows = crate::scene::infill::parse_blocks(&unzip("data/seoul-buildings.bin").unwrap()).unwrap();
        let mut fronts = rows.iter().flat_map(|b| {
            let floors = js::floor(b.h / 3.35);
            shop_layout(b, shops_at(b.x, b.z), floors)
        });
        for pass in 0..4 {
            let mut signs = Shopfronts::default();
            signs.tenants = fronts.by_ref().filter(|f| !cafes(f.kind)).take(60).map(|f| (f, 0)).collect();
            let Sheet { width, height, origins } = signs.sheet();
            let a = now();
            let pen = Pen::new(width, height);
            let b = now();
            signs.draw(&pen, &origins);
            let c = now();
            let map = pen.finish();
            let d = now();
            std::hint::black_box(map);
            println!("pass {pass}: {width} x {height}, canvas {:.2} ms, 60 signs {:.2} ms, read back {:.2} ms", b - a, c - b, d - c);
        }
    }
}
