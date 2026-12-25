//! Train dimensions, liveries and line names (src/seoul/stock.ts).
use crate::canvas::{hex, Ink};
use crate::identity::Label;
use crate::operators::{self, Operator};

/// One row of `stock`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stock {
    pub series: &'static str,
    pub cars: usize,
    /// Destination badge, independent of the paint on the train.
    pub color: Ink,
    pub body: u32,
    pub band: u32,
    pub accent: u32,
    pub seats: u32,
}
// Dimensions and liveries are representative game models. Colour of the
// destination badge is independent of the paint on the train.
const STOCK: [(&str, Stock); 25] = [
    row("K1", "312000", 10, hex(0x1654ab), [0xe7e6e2, 0x074ca8, 0xd73f42, 0x305587]),
    row("K2", "2000", 10, hex(0x00a85a), [0xc5c1b8, 0x009754, 0x84ce42, 0x202e5e]),
    row("K3", "3000", 10, hex(0xee7b16), [0xe1e4e4, 0xf56917, 0x854231, 0xc65742]),
    row("K4", "4000", 10, hex(0x00a4d8), [0xf5f4f0, 0x168fcb, 0x60d5ef, 0x295695]),
    row("K5", "5000", 8, hex(0x9365c4), [0xf3f3ef, 0xa34499, 0xc27bb2, 0xb67bc2]),
    row("K6", "6000", 8, hex(0xb86628), [0xc7cdd2, 0xab592a, 0xf3ad42, 0x994c46]),
    row("K7", "7000", 8, hex(0x788424), [0xd2d9dd, 0x697421, 0xaec248, 0x37797a]),
    row("K8", "8000", 6, hex(0xec4278), [0xd4dadd, 0xd73369, 0xf695b5, 0x924771]),
    row("K9", "9000", 6, hex(0xba9e63), [0xc6cdd1, 0xb19862, 0x373840, 0x815854]),
    row("Ka", "1000", 8, hex(0x769ed0), [0xe9eff4, 0x769ed0, 0x304362, 0x35789e]),
    row("Kb", "2000", 2, hex(0xf6a947), [0xe9eff4, 0xf6a947, 0x304362, 0x35789e]),
    row("Kc", "321000", 8, hex(0x76bdae), [0xc6cdd3, 0x183880, 0xec4536, 0x35789e]),
    row("Kd", "351000", 6, hex(0xe6b112), [0xc6cdd3, 0xe6b112, 0xec4536, 0x35789e]),
    row("Ke", "2000", 6, hex(0x2494ca), [0xa4aab1, 0x126cc1, 0x67afe1, 0x35789e]),
    row("Kf", "361000", 8, hex(0x168979), [0xe5ebed, 0x3267bd, 0x47cde0, 0x35789e]),
    row("Kg", "D000", 6, hex(0xd42a3e), [0xe9eff4, 0xd42a3e, 0x304362, 0x35789e]),
    row("Kh", "371000", 4, hex(0x3174ca), [0xbcc1c4, 0x2c6ab2, 0xd5e4e4, 0x35789e]),
    row("Ki", "391000", 4, hex(0x84b641), [0xf2f3f3, 0x7dbb43, 0x394f5c, 0x35789e]),
    row("Kj", "U100", 2, hex(0xf29432), [0xe9eff4, 0xf29432, 0x304362, 0x35789e]),
    row("Kk", "Y100", 1, hex(0x64b750), [0xe9eff4, 0x72b94c, 0x294064, 0x35789e]),
    row("Kl", "UL000", 2, hex(0xabc844), [0xdad919, 0xabc844, 0x304362, 0x35789e]),
    row("Km", "1000", 2, hex(0xbb9145), [0xbb925d, 0xbb9145, 0x304362, 0x35789e]),
    row("Kn", "SL000", 3, hex(0x617eaa), [0xe9eff4, 0x617eaa, 0x304362, 0x35789e]),
    row("Ko", "A000", 8, hex(0x99589d), [0xf2f2f1, 0x165fb5, 0x81d3f0, 0x35789e]),
    row("Kp", "UTM", 2, hex(0xe9aa21), [0xf8ae1d, 0xe79b1a, 0x343546, 0x594e80]),
];
const fn row(
    code: &'static str,
    series: &'static str,
    cars: usize,
    color: Ink,
    [body, band, accent, seats]: [u32; 4],
) -> (&'static str, Stock) {
    (code, Stock { series, cars, color, body, band, accent, seats })
}
/// `stock[code]`.
pub fn stock(code: &str) -> Option<&'static Stock> {
    STOCK.iter().find(|(c, _)| *c == code).map(|(_, s)| s)
}
/// `Object.keys(stock)` with the values, in the order of the source.
pub fn all() -> impl Iterator<Item = (&'static str, &'static Stock)> {
    STOCK.iter().map(|(c, s)| (*c, s))
}
/// Name and English name of the lines without a number. Brand names are not in
/// the app: a preset may give them, so these lines take the name of their operator.
fn regional(n: char) -> Option<[&'static str; 2]> {
    Some(match n {
        'a' => ["인천1호선", "Incheon 1"],
        'b' => ["인천2호선", "Incheon 2"],
        'c' => ["경의중앙선", "Gyeongui–Jungang"],
        'd' => ["수인분당선", "Suin–Bundang"],
        'e' => ["공항철도", "Airport Railroad"],
        'f' => ["경춘선", "Gyeongchun"],
        'g' => ["신분당선", "Shinbundang"],
        'h' => ["경강선", "Gyeonggang"],
        'i' => ["서해선", "Seohae"],
        'j' => ["의정부경전철", operators::en(Operator::Uijeongbu)],
        'k' => ["용인경전철", operators::en(Operator::Yongin)],
        'l' => ["우이신설선", "Ui–Sinseol"],
        'm' => [operators::ko(Operator::Gimpo), operators::en(Operator::Gimpo)],
        'n' => ["신림선", "Sillim"],
        'p' => ["공항 자기부상", "Airport Maglev"],
        'o' => ["GTX-A", "GTX-A"],
        _ => return None,
    })
}
/// The badge text: two syllables, or the number within Incheon.
fn regional_short(n: char, name: &'static str) -> &'static str {
    match n {
        'a' => "인1",
        'b' => "인2",
        'o' => "A",
        _ => &name[..name.char_indices().nth(2).map_or(name.len(), |(at, _)| at)],
    }
}
/// A route code of the network, `K1` to `KoS`.
pub fn seoul_label(code: &str) -> Label<'static> {
    let n = code.chars().nth(1).unwrap_or_default();
    // Several companies share Line 1.
    let (operator, operator_en) = Operator::of_line(code).map_or(("수도권 전철", "Metropolitan Rail"), |who| {
        let book = operators::book();
        (book.get(who).ko, book.get(who).en)
    });
    if let Some([name, en]) = regional(n) {
        return Label { name, en, operator, operator_en, short: regional_short(n, name) };
    }
    let (name, en, short) = match n {
        '1' => ("1호선", "Line 1", "1"),
        '2' => ("2호선", "Line 2", "2"),
        '3' => ("3호선", "Line 3", "3"),
        '4' => ("4호선", "Line 4", "4"),
        '5' => ("5호선", "Line 5", "5"),
        '6' => ("6호선", "Line 6", "6"),
        '7' => ("7호선", "Line 7", "7"),
        '8' => ("8호선", "Line 8", "8"),
        '9' => ("9호선", "Line 9", "9"),
        _ => panic!("no line {code}"),
    };
    Label { name, en, operator, operator_en, short }
}
