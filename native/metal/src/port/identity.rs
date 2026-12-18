//! Display identities only. Never use these strings as routing or feed keys
//! (src/identity.ts).
use crate::js;
use crate::seoul::stock::{seoul_label, stock};
use crate::three::{CanvasRenderingContext2D, Path2D};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Label<'a> {
    pub name: &'a str,
    pub en: &'a str,
    pub operator: &'a str,
    pub operator_en: &'a str,
    pub short: &'a str,
}
const ROUTES: [[&str; 6]; 14] = [
    ["G", "銀座線", "Ginza Line", "AY", "青山線", "Aoyama Line"],
    ["M", "丸ノ内線", "Marunouchi Line", "AK", "赤坂線", "Akasaka Line"],
    ["Mb", "丸ノ内線", "Marunouchi Branch Line", "HN", "方南町支線", "Honancho Branch"],
    ["H", "日比谷線", "Hibiya Line", "EB", "恵比寿線", "Ebisu Line"],
    ["T", "東西線", "Tozai Line", "FK", "深川線", "Fukagawa Line"],
    ["C", "千代田線", "Chiyoda Line", "YY", "代々木線", "Yoyogi Line"],
    ["Y", "有楽町線", "Yurakucho Line", "TY", "豊洲線", "Toyosu Line"],
    ["Z", "半蔵門線", "Hanzomon Line", "ST", "水天宮線", "Suitengu Line"],
    ["N", "南北線", "Namboku Line", "SK", "白金線", "Shirokane Line"],
    ["F", "副都心線", "Fukutoshin Line", "MJ", "明治通り線", "Meiji-dori Line"],
    ["A", "浅草線", "Asakusa Line", "NH", "日本橋線", "Nihombashi Line"],
    ["I", "三田線", "Mita Line", "HK", "白山線", "Hakusan Line"],
    ["S", "新宿線", "Shinjuku Line", "YS", "靖国通り線", "Yasukuni-dori Line"],
    ["E", "大江戸線", "Oedo Line", "TK", "都心環状線", "Toshin Loop Line"],
];
fn city(code: &str) -> bool {
    matches!(code, "A" | "I" | "S" | "E")
}
fn fictional(code: &str) -> Option<Label<'static>> {
    let [code, _, _, short, name, en] = *ROUTES.iter().find(|r| r[0] == code)?;
    let (operator, operator_en) =
        if city(code) { ("武蔵都市交通", "Musashi City Transit") } else { ("都心高速鉄道", "Toshin Rapid Railway") };
    Some(Label { name, en, operator, operator_en, short })
}

/// The last two digits of a station code, which the route is cut off from.
fn split(code: &str) -> (&str, Option<&str>) {
    let n = code.len();
    if n >= 2 && code.is_char_boundary(n - 2) && code[n - 2..].bytes().all(|c| c.is_ascii_digit()) {
        (&code[..n - 2], Some(&code[n - 2..]))
    } else {
        (code, None)
    }
}
/// `code.replace(/-?\d{2}$/, '')`
fn route_key(code: &str) -> &str {
    match split(code) {
        (key, Some(_)) => key.strip_suffix('-').unwrap_or(key),
        (key, None) => key,
    }
}
/// `/^K[1-9a-p][A-Z]?$/`
fn seoul_route(code: &str) -> bool {
    match code.as_bytes() {
        [b'K', n] => matches!(n, b'1'..=b'9' | b'a'..=b'p'),
        [b'K', n, branch] => matches!(n, b'1'..=b'9' | b'a'..=b'p') && branch.is_ascii_uppercase(),
        _ => false,
    }
}
/// `/^[A-Z]?\d{3}/`
fn seoul_station(code: &str) -> bool {
    let digits = code.strip_prefix(|c: char| c.is_ascii_uppercase()).unwrap_or(code).as_bytes();
    digits.len() >= 3 && digits[..3].iter().all(u8::is_ascii_digit)
}
pub fn display_line(code: &str) -> Label<'_> {
    if seoul_route(code) {
        return seoul_label(code);
    }
    fictional(route_key(code)).unwrap_or_else(|| Label { name: code, en: code, short: code, ..Label::default() })
}
pub fn display_code(code: &str) -> Cow<'_, str> {
    if seoul_station(code) {
        return code.into();
    }
    if seoul_route(code) {
        return seoul_label(code).short.into();
    }
    let key = route_key(code);
    match fictional(key) {
        Some(label) => (label.short.to_owned() + &code[key.len()..]).into(),
        None => code.into(),
    }
}

/// `text.replace(/find/gi, to)` for ASCII words.
fn replace_any_case(text: &str, find: &str, to: &str) -> String {
    let (mut out, mut i) = (String::new(), 0);
    while i < text.len() {
        if text.as_bytes()[i..].get(..find.len()).is_some_and(|w| w.eq_ignore_ascii_case(find.as_bytes())) {
            out += to;
            i += find.len();
        } else {
            let c = text[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}
/// Operate on rendered notices, never on source records, stop names, licences
/// or the credits page. Preserve vehicle numbers and ordinary place names.
pub fn display_text(text: &str) -> String {
    let (a, b) = (fictional("G").unwrap(), fictional("A").unwrap());
    let mut converted = text.to_owned();
    for name in ["東京地下鉄株式会社", "東京メトロ", "東京地下鉄"] {
        converted = converted.replace(name, a.operator);
    }
    for name in ["東京都交通局", "都営地下鉄", "都営交通", "都営"] {
        converted = converted.replace(name, b.operator);
    }
    converted = replace_any_case(&converted, "Tokyo Metro", a.operator_en);
    converted = replace_any_case(&converted, "Toei Subway", b.operator_en);
    converted = replace_any_case(&converted, "Toei", b.operator_en);
    for (from, to) in [
        ("丸の内線", "丸ノ内線"),
        ("Fライナー", "直通急行"),
        ("Ｆライナー", "直通急行"),
        ("S-TRAIN", "座席指定急行"),
        ("Ｓトレイン", "座席指定急行"),
        ("THライナー", "座席指定特急"),
        ("ＴＨライナー", "座席指定特急"),
        ("特急ロマンスカー", "座席指定特急"),
        ("アクセス特急", "空港特急"),
        ("エアポート快特", "空港快特"),
    ] {
        converted = converted.replace(from, to);
    }
    for [code, name, en, _, photo_name, photo_en] in ROUTES {
        if code != "Mb" {
            converted = converted.replace(name, photo_name);
        }
        converted = converted.replace(en, photo_en);
    }
    station_codes(&converted)
}
/// `/(?<![A-Za-z0-9_])(?:Mb|[GMHTCYZNFAISE])-?\d{2}(?![A-Za-z0-9_])/g` through `displayCode`.
fn station_codes(text: &str) -> String {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let bytes = text.as_bytes();
    let end_of_code = |at: usize| {
        if at > 0 && word(bytes[at - 1]) {
            return None;
        }
        let rest = &bytes[at..];
        let key = if rest.starts_with(b"Mb") {
            2
        } else if b"GMHTCYZNFAISE".contains(&rest[0]) {
            1
        } else {
            return None;
        };
        let key = key + usize::from(rest.get(key) == Some(&b'-'));
        let digits = rest.get(key..key + 2)?;
        (digits.iter().all(u8::is_ascii_digit) && !rest.get(key + 2).is_some_and(|c| word(*c))).then_some(at + key + 2)
    };
    let (mut out, mut i) = (String::new(), 0);
    while i < text.len() {
        if let Some(end) = end_of_code(i) {
            out += &display_code(&text[i..end]);
            i = end;
        } else {
            let c = text[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

const FONT: &str = r#""Inter Variable","Helvetica Neue",Arial,sans-serif"#;
const DARK: &str = "#0b1521";
fn mark_ink(color: &str) -> &'static str {
    let Some(value) = color.strip_prefix('#').filter(|c| c.len() == 6).and_then(|c| u32::from_str_radix(c, 16).ok()) else {
        return DARK;
    };
    let luma = 0.213 * (value >> 16) as f64 + 0.715 * (value >> 8 & 255) as f64 + 0.072 * (value & 255) as f64;
    if luma < 103. { "#fff" } else { DARK }
}

/// `led` is false where the web leaves it out.
pub fn draw_mark(c: &CanvasRenderingContext2D, code: &str, x: f64, y: f64, r: f64, color: &str, led: bool) {
    if seoul_route(code) || seoul_station(code) {
        c.save();
        c.begin_path();
        c.arc(x, y, r, 0., 2. * js::PI);
        c.set_fill_style(color);
        c.fill();
        c.set_fill_style("#fff");
        c.set_text_align("center");
        c.set_text_baseline("middle");
        c.set_font(&format!("800 {}px {FONT}", js::string(r * (if code.starts_with('K') { 1.25 } else { 0.82 }))));
        c.fill_text(&display_code(code), x, y + r * 0.05, 1.62 * r);
        c.restore();
        return;
    }
    let short = display_line(code).short;
    let number = split(code).1;
    c.save();
    c.translate(x, y);
    c.scale(r, r);
    c.set_text_align("center");
    c.set_text_baseline("middle");
    c.begin_path();
    c.round_rect(-1., -1., 2., 2., 0.365);
    c.set_fill_style(if led { "#090f15" } else { color });
    c.fill();
    if led {
        c.set_line_width(0.09);
        c.set_stroke_style(color);
        c.stroke();
    }
    let ink = if led { "#f8fafc" } else { mark_ink(color) };
    c.set_fill_style(if led { color } else { ink });
    c.begin_path();
    c.move_to(-0.705, 0.63);
    c.line_to(0.21, 0.63);
    c.line_to(0.11, 0.772);
    c.line_to(-0.705, 0.772);
    c.close_path();
    c.move_to(0.345, 0.63);
    c.line_to(0.705, 0.63);
    c.line_to(0.705, 0.772);
    c.line_to(0.245, 0.772);
    c.close_path();
    c.fill();
    c.set_fill_style(ink);
    if let Some(number) = number {
        c.set_font(&format!("800 .55px {FONT}"));
        c.fill_text(short, 0., -0.455, 1.24);
        c.set_font(&format!("850 .77px {FONT}"));
        c.fill_text(number, 0., 0.188, 1.31);
    } else {
        c.set_font(&format!("850 .945px {FONT}"));
        c.fill_text(short, 0., -0.06, 1.62);
    }
    c.restore();
}

// Independent insignia for the two fictional operators. Points use a 100-unit
// drawing grid so the SVG used on the map and the printed canvas signs agree.
fn symbol(code: &str) -> (&'static str, [&'static str; 2]) {
    if fictional(route_key(code)).is_some_and(|l| l.operator == "武蔵都市交通") {
        ("#384395", ["M9 73L35 24H47L61 51L54 64L41 39L24 73Z", "M38 73L64 24H74L92 73H78L68 42L52 73Z"])
    } else {
        ("#006c68", ["M20 23H89L82 36H60L38 78H24L46 36H13Z", "M66 42H79L60 78H47Z"])
    }
}
fn seoul_stock(code: &str) -> Option<&'static crate::seoul::stock::Stock> {
    stock(code.get(..2).unwrap_or(code))
}
pub fn operator_svg(code: &str) -> String {
    if seoul_stock(code).is_some() {
        return format!(r#"<span class="operator-symbol">{}</span>"#, seoul_label(code).short);
    }
    let (color, paths) = symbol(code);
    let paths = paths.map(|path| format!(r#"<path d="{path}" fill="white"/>"#)).concat();
    format!(
        r##"<svg class="operator-symbol" aria-hidden="true" width="18" height="18" viewBox="0 0 100 100"><rect x="2" y="2" width="96" height="96" rx="20" fill="{color}" stroke="#ffffff80" stroke-width="3"/>{paths}</svg>"##
    )
}
pub fn draw_operator(c: &CanvasRenderingContext2D, code: &str, x: f64, y: f64, half_size: f64) {
    if let Some(stock) = seoul_stock(code) {
        return draw_mark(c, code, x, y, half_size, stock.color, false);
    }
    let (color, paths) = symbol(code);
    c.save();
    c.translate(x - half_size, y - half_size);
    c.scale(half_size / 50., half_size / 50.);
    c.begin_path();
    c.round_rect(2., 2., 96., 96., 20.);
    c.set_fill_style(color);
    c.fill();
    c.set_line_width(3.);
    c.set_stroke_style("#ffffffbc");
    c.stroke();
    c.set_fill_style("#fff");
    for path in paths {
        c.fill_path(&Path2D::new(path));
    }
    c.restore();
}
