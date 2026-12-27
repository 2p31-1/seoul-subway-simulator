//! `src/seoul/line1-boards.ts`.
use crate::lines::Dir;

// Hanging direction boards on the Korail platforms of Line 1, read from
// photographs of 2021-2024. See docs/seoul-line1-surface-stations.md.
// up = towards Yeoncheon, down = towards Incheon, Sinchang and Seodongtan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ground {
    Blue,
    Light,
    Navy,
    Black,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardLook {
    pub ground: Ground,
    /// Outlined box, or a large bare figure.
    pub boxed: bool,
    /// Line 1 roundel, and whether the names are parted by dots.
    pub roundel: bool,
    pub dots: bool,
    /// One long board for both tracks of an island.
    pub joined: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub names: Vec<&'static str>,
    pub number: Option<String>,
}
#[derive(Clone, Copy, PartialEq)]
enum Far {
    Pass,
    Express,
    Same,
    Names(&'static [&'static str]),
}
type Names = Option<&'static [&'static str]>;
#[derive(Clone, Copy)]
struct Row {
    look: BoardLook,
    /// Another make of board on the trains towards Incheon.
    down_look: Option<BoardLook>,
    up: Names,
    down: Names,
    /// Other face of an island whose two tracks run the same way.
    far: Option<Far>,
}
const BOX: BoardLook = BoardLook { ground: Ground::Blue, boxed: true, roundel: false, dots: false, joined: false };
const DOTS: BoardLook = BoardLook { dots: true, ..BOX };
const BIG: BoardLook = BoardLook { boxed: false, ..BOX };
const BIG_ROUNDEL: BoardLook = BoardLook { roundel: true, ..BIG };
const NAVY_BIG: BoardLook = BoardLook { ground: Ground::Navy, ..BIG };
const NAVY: BoardLook = BoardLook { roundel: true, ..NAVY_BIG };
const NAVY_BOX: BoardLook = BoardLook { ground: Ground::Navy, ..BOX };
const NORTH: &[&str] = &["의정부", "서울", "인천"];
const CITY: &[&str] = &["구로", "서울", "연천"];
const SOUTH: &[&str] = &["서울역", "청량리", "광운대"];
const PLAIN: Row = Row { look: BOX, down_look: None, up: None, down: None, far: None };
const fn up(look: BoardLook, names: &'static [&'static str]) -> Row {
    Row { look, up: Some(names), ..PLAIN }
}
const fn down(look: BoardLook, names: &'static [&'static str]) -> Row {
    Row { look, down: Some(names), ..PLAIN }
}
const fn both(look: BoardLook, up: &'static [&'static str], down: &'static [&'static str]) -> Row {
    Row { look, up: Some(up), down: Some(down), ..PLAIN }
}
const fn gyeongin(far: Far, look: BoardLook, up: &'static [&'static str]) -> Row {
    Row { look, up: Some(up), far: Some(far), ..PLAIN }
}
fn row(code: &str) -> Row {
    use Far::*;
    match code {
        "100-3" | "100-2" => down(NAVY, NORTH),
        "100-1" => down(NAVY, &["인천", "서울", "의정부"]),
        "100" => down(NAVY, &["동두천", "청량리", "인천"]),
        "101" | "103" | "104" | "105" => Row { far: Some(Same), ..down(BOX, NORTH) },
        "102" | "106" | "108" | "109" => down(BOX, NORTH),
        "107" => Row { far: Some(Same), ..PLAIN },
        "110" => down(NAVY, &["회룡", "인천"]),
        "111" => down(NAVY, &["망월사", "인천", "구로"]),
        "112" => down(NAVY_BIG, &["인천", "서울역"]),
        "114" => down(BOX, &["방학", "구로", "인천"]),
        "116" => down(NAVY, &["서동탄", "구로", "인천", "녹천"]),
        "119" => down(DOTS, &["석계", "구로", "병점", "서동탄"]),
        "121" => down(NAVY_BOX, &["구로", "인천", "서동탄"]),
        "122" => down(BIG_ROUNDEL, &["서동탄", "인천", "구로"]),
        "123" => both(DOTS, &["외대앞", "광운대", "의정부", "소요산"], &["청량리", "인천", "서동탄"]),
        "134" => both(BIG, &["의정부", "서울역", "연천", "동두천"], &["부천", "인천", "천안", "신창"]),
        "136" => down(BIG_ROUNDEL, &["인천", "신창"]),
        "139" => down(BIG, &["인천", "천안", "신창"]),
        "140" => down(NAVY, &["신창", "천안", "병점", "인천"]),
        "141" => up(DOTS, &["서울역", "청량리", "소요산"]),
        "142" => up(NAVY, &["연천", "서울역", "구로"]),
        "146" | "150" | "158" => gyeongin(Express, BOX, CITY),
        "143" | "148" | "152" | "154" | "160" => gyeongin(Express, DOTS, CITY),
        "156" => Row {
            down: Some(&["제물포", "인천"]),
            down_look: Some(BoardLook { joined: true, ..NAVY_BIG }),
            ..gyeongin(Express, DOTS, CITY)
        },
        "147" => gyeongin(Pass, BIG_ROUNDEL, &["구로", "서울역", "연천"]),
        "155" => gyeongin(Pass, NAVY_BIG, &["연천", "서울역", "구로"]),
        "159" => gyeongin(Pass, BOX, CITY),
        "144" | "145" | "149" | "151" | "153" | "157" => gyeongin(Pass, DOTS, CITY),
        "161" => up(NAVY, &["연천", "구로"]),
        "P142" => up(BOX, &["서울역", "청량리"]),
        "P143" => up(BoardLook { ground: Ground::Light, ..DOTS }, &["가산디지털단지", "서울역", "광운대"]),
        "P144" => up(DOTS, &["구로", "서울역", "청량리"]),
        "P145" => up(DOTS, &["금천구청", "서울역", "청량리", "광운대"]),
        "P146" => up(DOTS, &["석수", "서울역", "청량리", "광운대"]),
        "P147" => down(BIG, &["병점", "천안", "신창"]),
        "P148" => up(DOTS, &["광운대", "청량리", "서울역", "안양"]),
        "P149" => up(BIG, &["구로", "광운대", "청량리"]),
        "P150" => up(DOTS, SOUTH),
        "P151" => up(DOTS, &["군포", "서울역", "청량리", "광운대"]),
        "P152" => Row { far: Some(Names(&["서울 급행"])), ..up(BIG, &["구로", "서울", "광운대", "청량리"]) },
        "P153" => up(BIG, &["서울", "광운대", "청량리"]),
        "P157" => down(BoardLook { roundel: true, ..DOTS }, &["평택", "천안", "신창"]),
        // Both platforms have the same words (#30610).
        "P157-1" => both(DOTS, &["병점", "천안", "청량리"], &["병점", "천안", "청량리"]),
        "P159" | "P161" => up(DOTS, &["수원", "구로", "서울역", "청량리"]),
        "P163" => up(BOX, &["송탄", "오산", "수원", "서울"]),
        "P167" => up(BIG_ROUNDEL, &["청량리", "서울", "구로", "수원"]),
        "P168" => up(BoardLook { ground: Ground::Black, ..BIG_ROUNDEL }, &["구로", "서울", "청량리"]),
        "P173" => up(NAVY_BOX, &["청량리", "천안", "아산"]),
        _ => PLAIN,
    }
}
/// Stations with a blue name board standing on the roof of the hall.
#[rustfmt::skip]
pub fn roof_names(code: &str) -> bool {
    matches!(
        code,
        "100" | "101" | "103" | "104" | "105" | "106" | "107" | "108" | "109" | "112" | "114" | "115" | "110" | "118" | "121" | "122" | "123"
            | "143" | "144" | "145" | "146" | "149" | "151" | "153" | "154" | "155" | "156" | "152" | "157" | "158" | "159"
            | "160" | "P144" | "P146" | "P153" | "P154" | "P159" | "P160" | "P152" | "P157" | "P161" | "P162" | "P164" | "P166" | "P167" | "P168" | "P158" | "P171" | "P173" | "P174"
    )
}
/// Blue upright name beside the approach: Wolgye (#20242), Uijeongbu (#36074),
/// Dangjeong (#18867), Osan Univ. (#18868), Seonghwan (#19098), Bongmyeong (#37390).
pub fn name_blades(code: &str) -> bool {
    matches!(code, "118" | "110" | "P151" | "P159" | "P166" | "P170")
}
pub fn board_english(name: &str) -> &'static str {
    match name {
        "의정부" => "Uijeongbu",
        "서울" => "Seoul",
        "서울역" => "Seoul Station",
        "인천" => "Incheon",
        "동두천" => "Dongducheon",
        "청량리" => "Cheongnyangni",
        "소요산" => "Soyosan",
        "연천" => "Yeoncheon",
        "회룡" => "Hoeryong",
        "망월사" => "Mangwolsa",
        "구로" => "Guro",
        "방학" => "Banghak",
        "서동탄" => "Seodongtan",
        "녹천" => "Nokcheon",
        "석계" => "Seokgye",
        "병점" => "Byeongjeom",
        "외대앞" => "Hankuk Univ. of Foreign Studies",
        "광운대" => "Kwangwoon Univ.",
        "부천" => "Bucheon",
        "제물포" => "Jemulpo",
        "천안" => "Cheonan",
        "신창" => "Sinchang",
        "부평" => "Bupyeong",
        "주안" => "Juan",
        "동인천" => "Dongincheon",
        "가산디지털단지" => "Gasan Digital Complex",
        "금천구청" => "Geumcheon-gu Office",
        "석수" => "Seoksu",
        "안양" => "Anyang",
        "군포" => "Gunpo",
        "평택" => "Pyeongtaek",
        "수원" => "Suwon",
        "송탄" => "Songtan",
        "오산" => "Osan",
        "아산" => "Asan",
        "서울 급행" => "Seoul Rapid",
        "용산 급행" => "Yongsan Rapid",
        "동인천 급행" => "Dongincheon Rapid",
        "동인천(특급·급행)" => "Dongincheon (Express · Rapid)",
        "급행열차 통과선" => "Non-Boarding Track(Express Train)",
        _ => "",
    }
}
/// Boards which were not photographed name the hubs still ahead.
fn ahead(code: &str, down: bool) -> Vec<&'static str> {
    let rail = code.starts_with('P');
    let digits = code.trim_start_matches('P');
    let (main, sub) = digits.split_once('-').map_or((digits, None), |(main, sub)| (main, Some(sub)));
    let number = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
    let n = number(main) - sub.filter(|_| !rail).map_or(0., |sub| number(sub) / 10.);
    let pick = |list: &[(f64, &'static str)], size: usize| -> Vec<_> {
        list.iter().filter(|(at, _)| if down { *at > n } else { *at < n }).take(size).map(|(_, name)| *name).collect()
    };
    if rail {
        return if down {
            pick(&[(157., "병점"), (169., "천안"), (177., "신창")], 3)
        } else if n > 156. {
            pick(&[(155., "수원"), (141., "구로"), (133., "서울역"), (124., "청량리")], 4)
        } else {
            SOUTH.to_vec()
        };
    }
    if n < 124. {
        if down {
            return pick(&[(110., "의정부"), (141., "구로"), (161., "인천")], 3);
        }
        let list = pick(&[(110., "의정부"), (101., "동두천"), (100., "소요산"), (99.7, "연천")], 3);
        return list[list.len().saturating_sub(2)..].to_vec();
    }
    if n < 142. {
        return if down { vec!["인천", "천안", "신창"] } else { vec!["서울역", "청량리", "연천"] };
    }
    if down { pick(&[(152., "부평"), (156., "주안"), (161., "인천")], 3) } else { CITY.to_vec() }
}
/// Boards over the near edge for trains running `dir`, over the other edge of
/// an island, and over a parallel track of the same direction.
pub struct Line1Boards {
    pub look: BoardLook,
    pub near: Board,
    pub opposite: Option<Board>,
    pub far: Option<Board>,
}
/// The names towards one end of the line, for the boards in the ticket halls.
pub fn board_names(code: &str, down: bool) -> Option<Vec<&'static str>> {
    let row = row(code);
    let names = if down { row.down } else { row.up }.map_or_else(|| ahead(code, down), <[_]>::to_vec);
    (listed(code) && !names.is_empty()).then_some(names)
}
pub fn line1_boards(code: &str, dir: Dir, number: Option<&str>) -> Option<Line1Boards> {
    if !listed(code) {
        return None;
    }
    let row = row(code);
    let down = dir > 0.;
    // At a terminus every track is signed for the way back.
    let side = |down: bool| if down { row.down } else { row.up }.map_or_else(|| ahead(code, down), <[_]>::to_vec);
    let (other, own) = (side(!down), side(down));
    let near = Board { names: if own.is_empty() { other.clone() } else { own }, number: number.map(Into::into) };
    let track = Some(if down { "3" } else { "2" }.to_string());
    let far = match row.far {
        Some(Far::Pass) => Some(Board { names: vec!["급행열차 통과선"], number: track }),
        Some(Far::Express) => {
            let names = match (down, code) {
                (true, "156") => vec!["동인천(특급·급행)"],
                (true, _) => vec!["동인천 급행"],
                (_, "146") => vec!["구로", "용산 급행"],
                _ => vec!["용산 급행"],
            };
            Some(Board { names, number: track })
        }
        Some(Far::Same) => {
            let next = match number {
                Some("3") => Some("4".into()),
                Some("2") => Some("1".into()),
                _ => None,
            };
            Some(Board { names: near.names.clone(), number: next })
        }
        Some(Far::Names(names)) if !down => Some(Board { names: names.to_vec(), number: None }),
        _ => None,
    };
    let opposite = (!other.is_empty()).then_some(Board { names: other, number: None });
    Some(Line1Boards { look: row.down_look.filter(|_| down).unwrap_or(row.look), near, opposite, far })
}
/// Numbers of Line 1 outside the tunnel between Jongno and Seoul Station.
fn listed(code: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    let (main, sub) = code.split_once('-').map_or((code, None), |(main, sub)| (main, Some(sub)));
    let named = match main.strip_prefix('P') {
        Some(number) => digits(number),
        None => main.len() == 3 && main.starts_with('1') && digits(main),
    };
    named && sub.is_none_or(|s| s.len() == 1 && digits(s)) && !(sub.is_none() && matches!(main.parse(), Ok(124..=133)))
}
