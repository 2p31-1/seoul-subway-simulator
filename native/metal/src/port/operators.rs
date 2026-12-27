//! 철도 운영사의 이름과 마크. 앱의 모든 글과 그림이 여기서 받는다.
//!
//! 앱에 든 것은 어느 회사의 것도 아닌 평범한 이름뿐이고 그림은 없다. 사용자가
//! 설정에서 이름을 고치고 그림을 넣거나, 프리셋 파일(.railmarks)을 불러온다.
use crate::canvas::{Align, Baseline, Font, Ink, Pen, Picture, Stack};
use crate::train::geometry::{CoachMesh, PAINT, Surface};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, RwLock};

macro_rules! operators {
    ($($name:ident $id:literal $what:literal $ko:literal $en:literal;)+) => {
        /// 이름이나 마크를 따로 가지는 회사와 상품.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Operator { $($name,)+ }
        impl Operator {
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];
            /// 프리셋 파일에서 쓰는 이름.
            pub const fn id(self) -> &'static str { match self { $(Self::$name => $id,)+ } }
            /// 설정에서 무엇을 고치는지 알려 주는 말.
            pub const fn what(self) -> &'static str { match self { $(Self::$name => $what,)+ } }
            /// 앱에 든 한글과 영문 이름.
            pub const fn plain(self) -> [&'static str; 2] { match self { $(Self::$name => [$ko, $en],)+ } }
        }
    };
}
operators! {
    City "city" "1~8호선 도심 구간" "서울지하철" "Seoul Subway";
    Rail "rail" "광역전철" "수도권 전철" "Metropolitan Rail";
    Nine "nine" "9호선" "9호선" "Line 9";
    Incheon "incheon" "인천 1·2호선" "인천지하철" "Incheon Subway";
    Airport "airport" "공항철도" "공항철도" "Airport Railroad";
    AirportExpress "airport-express" "공항철도 직통열차" "직통열차" "Express";
    Shinbundang "shinbundang" "신분당선" "신분당선" "Shinbundang";
    Uijeongbu "uijeongbu" "의정부경전철" "의정부경전철" "Uijeongbu Light Rail";
    Yongin "yongin" "용인경전철" "용인경전철" "Yongin Light Rail";
    Ui "ui" "우이신설선" "우이신설선" "Ui–Sinseol";
    Gimpo "gimpo" "김포 도시철도" "김포 도시철도" "Gimpo Line";
    Sillim "sillim" "신림선" "신림선" "Sillim";
    Maglev "maglev" "공항 자기부상" "공항 자기부상" "Airport Maglev";
    Gtx "gtx" "GTX-A" "GTX-A" "GTX-A";
    HighSpeed "high-speed" "KTX 차체" "고속열차" "High-speed Train";
    HighSpeedEmu "high-speed-emu" "KTX-이음 차체" "고속열차" "High-speed Train";
    HighSpeedDragon "high-speed-dragon" "KTX-청룡 차체" "고속열차" "High-speed Train";
    Intercity "intercity" "일반열차 차체" "일반열차" "Intercity Train";
    IntercityCheongchun "intercity-cheongchun" "ITX-청춘 차체" "일반열차" "Intercity Train";
    IntercityMaeum "intercity-maeum" "ITX-마음 차체" "일반열차" "Intercity Train";
}
impl Operator {
    /// 노선 코드(K1, KcS …)를 운행하는 곳. 1호선은 둘이 함께 하므로 없다.
    pub fn of_line(code: &str) -> Option<Self> {
        Some(match code.as_bytes() {
            [b'K', b'2'..=b'8', ..] => Self::City,
            [b'K', b'9', ..] => Self::Nine,
            [b'K', b'a' | b'b', ..] => Self::Incheon,
            [b'K', b'c' | b'd' | b'f' | b'h' | b'i', ..] => Self::Rail,
            [b'K', b'e', ..] => Self::Airport,
            [b'K', b'g', ..] => Self::Shinbundang,
            [b'K', b'j', ..] => Self::Uijeongbu,
            [b'K', b'k', ..] => Self::Yongin,
            [b'K', b'l', ..] => Self::Ui,
            [b'K', b'm', ..] => Self::Gimpo,
            [b'K', b'n', ..] => Self::Sillim,
            [b'K', b'p', ..] => Self::Maglev,
            [b'K', b'o', ..] => Self::Gtx,
            _ => return None,
        })
    }
    fn parse(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|o| o.id() == id)
    }
}

/// 그림을 넣는 자리. 없는 자리는 다른 자리의 그림이 대신한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slot {
    /// 정사각형에 가까운 마크.
    Symbol,
    SymbolOnDark,
    /// 옆으로 긴 글자 마크.
    Word,
    WordOnDark,
}
impl Slot {
    pub const ALL: [Self; 4] = [Self::Symbol, Self::SymbolOnDark, Self::Word, Self::WordOnDark];
    pub const fn id(self) -> &'static str {
        ["symbol", "symbolOnDark", "word", "wordOnDark"][self as usize]
    }
    pub const fn what(self) -> &'static str {
        ["마크", "마크 · 어두운 바탕", "글자 마크", "글자 마크 · 어두운 바탕"][self as usize]
    }
    /// 앞의 것부터 찾는다.
    const fn order(self) -> [Self; 4] {
        use Slot::*;
        match self {
            Symbol => [Symbol, SymbolOnDark, Word, WordOnDark],
            SymbolOnDark => [SymbolOnDark, Symbol, WordOnDark, Word],
            Word => [Word, WordOnDark, Symbol, SymbolOnDark],
            WordOnDark => [WordOnDark, Word, SymbolOnDark, Symbol],
        }
    }
}

/// 한 변이 이보다 큰 그림은 받지 않는다.
pub const MOST_PIXELS: u32 = 4096;
/// PNG 하나의 크기.
pub const MOST_BYTES: usize = 2 << 20;
/// 프리셋 파일의 크기.
pub const MOST_FILE: usize = 24 << 20;
/// 이름의 글자 수.
pub const MOST_LETTERS: usize = 40;
/// 바꿔 쓸 간판의 수.
pub const MOST_SIGNS: usize = 500;
/// 화면에 쓰는 크기. 큰 그림도 이만큼만 메모리에 둔다.
const KEPT: f64 = 768.;

/// 사용자가 넣은 그림 하나. 비어 있는 가장자리는 잘라 냈다.
pub struct Mark {
    /// 내보낼 때 쓰는 원래 파일.
    png: Vec<u8>,
    picture: Shared,
    pub width: f64,
    pub height: f64,
    /// 그림마다 다른 수. 화면이 그려 둔 것을 견준다.
    serial: u64,
}
struct Shared(Picture);
// SAFETY: CGImage는 만든 뒤 바뀌지 않으며 여러 스레드에서 읽어도 된다.
unsafe impl Sync for Shared {}
impl PartialEq for Mark {
    fn eq(&self, other: &Self) -> bool {
        self.png == other.png
    }
}
impl std::fmt::Debug for Mark {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Mark({}x{})", self.width, self.height)
    }
}
/// PNG 머리에 적힌 크기. 압축을 풀기 전에 본다.
fn png_size(bytes: &[u8]) -> Option<[u32; 2]> {
    let head: &[u8; 24] = bytes.first_chunk()?;
    let number = |i: usize| u32::from_be_bytes(head[i..i + 4].try_into().unwrap());
    (head.starts_with(b"\x89PNG\r\n\x1a\n") && &head[12..16] == b"IHDR").then(|| [number(16), number(20)])
}
impl Mark {
    pub fn read(png: &[u8]) -> Result<Self, &'static str> {
        if png.len() > MOST_BYTES {
            return Err("그림 파일이 2 MB보다 큽니다.");
        }
        let [w, h] = png_size(png).ok_or("PNG 그림이 아닙니다.")?;
        if w == 0 || h == 0 || w > MOST_PIXELS || h > MOST_PIXELS {
            return Err("그림의 한 변은 4096픽셀까지입니다.");
        }
        let whole = Picture::decode(png).ok_or("그림을 읽을 수 없습니다.")?;
        if [whole.width(), whole.height()] != [w as usize, h as usize] {
            return Err("그림을 읽을 수 없습니다.");
        }
        let scale = (KEPT / f64::from(w.max(h))).min(1.);
        let [w, h] = [w, h].map(|v| (f64::from(v) * scale).round().max(1.));
        let pen = Pen::new(w, h);
        pen.draw_image_sized(&whole, 0., 0., w, h);
        let (w, h) = (w as usize, h as usize);
        let all = pen.read(0, 0, w, h);
        let seen = |x: usize, y: usize| all[(y * w + x) * 4 + 3] > 8;
        let rows: Vec<usize> = (0..h).filter(|&y| (0..w).any(|x| seen(x, y))).collect();
        let columns: Vec<usize> = (0..w).filter(|&x| (0..h).any(|y| seen(x, y))).collect();
        let ([top, .., bottom], [left, .., right]) = (&rows[..], &columns[..]) else {
            return Err("그림이 비어 있습니다.");
        };
        let (w, h) = (right - left + 1, bottom - top + 1);
        let pixels = pen.read(*left as i32, *top as i32, w, h);
        let cut = Pen::new(w as f64, h as f64);
        cut.write_pixels(&pixels, 0, 0, w);
        let picture = Shared(cut.into_surface().image());
        static SERIAL: AtomicU64 = AtomicU64::new(1);
        Ok(Self { png: png.into(), picture, width: w as f64, height: h as f64, serial: SERIAL.fetch_add(1, Ordering::Relaxed) })
    }
    /// 화면에 보일 그림과 그 번호.
    pub fn picture(&self) -> (Picture, u64) {
        (self.picture.0.clone(), self.serial)
    }
    pub fn png(&self) -> &[u8] {
        &self.png
    }
    /// 비율을 지키며 가운데에 맞춘 자리.
    fn fitted(&self, [x, y, w, h]: [f64; 4]) -> [f64; 4] {
        let k = (w / self.width).min(h / self.height);
        let (u, v) = (self.width * k, self.height * k);
        [x + (w - u) / 2., y + (h - v) / 2., u, v]
    }
    pub fn draw(&self, p: &Pen, place: [f64; 4]) {
        let [x, y, w, h] = self.fitted(place);
        p.draw_image_sized(&self.picture.0, x, y, w, h);
    }
    /// 그림을 `rows`줄로 줄여, 같은 색이 이어지는 만큼을 한 칸으로 묶는다.
    /// 칸은 0에서 1까지의 왼쪽, 위, 오른쪽, 아래와 색.
    fn strips(&self, rows: usize) -> Vec<([f64; 4], u32)> {
        let rows = rows.min(self.height as usize).max(1);
        let columns = ((rows as f64 * self.width / self.height).round() as usize).clamp(1, 4 * rows.max(64));
        let pen = Pen::new(columns as f64, rows as f64);
        pen.draw_image_sized(&self.picture.0, 0., 0., columns as f64, rows as f64);
        let small = pen.read(0, 0, columns, rows);
        // 거의 같은 색은 한 색으로 본다. 가장자리의 섞인 색도 여기서 준다.
        let color = |x: usize, y: usize| {
            let p = &small[(y * columns + x) * 4..][..4];
            (p[3] >= 128).then(|| [p[0], p[1], p[2]].iter().fold(0, |c, &v| c << 8 | ((u32::from(v) + 12) / 24 * 24).min(255)))
        };
        let mut out = vec![];
        for y in 0..rows {
            let mut x = 0;
            while x < columns {
                let (from, ink) = (x, color(x, y));
                while x < columns && color(x, y) == ink {
                    x += 1;
                }
                if let Some(ink) = ink {
                    let [a, b] = [from, x].map(|v| v as f64 / columns as f64);
                    out.push(([a, y as f64 / rows as f64, b, (y + 1) as f64 / rows as f64], ink));
                }
            }
        }
        out
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Identity {
    pub ko: &'static str,
    pub en: &'static str,
    /// 표지판과 노선도의 글꼴. 기기에 깔린 것의 PostScript 이름으로 굵은 것과 보통. 광역전철만 쓴다.
    pub font: [&'static str; 2],
    marks: [Option<Arc<Mark>>; 4],
}
impl Identity {
    /// 이 자리에 넣은 그림. 다른 자리로 대신하지 않는다.
    pub fn own(&self, slot: Slot) -> Option<&Arc<Mark>> {
        self.marks[slot as usize].as_ref()
    }
    pub fn mark(&self, slot: Slot) -> Option<&Arc<Mark>> {
        slot.order().into_iter().find_map(|s| self.own(s))
    }
}
/// 이름은 노선 정보에 `'static`으로 들어가므로 버리지 않고 같은 글은 한 번만 둔다.
fn keep(text: &str) -> &'static str {
    static KEPT: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let all = kept.get_or_insert_default();
    if let Some(known) = all.get(text) {
        return known;
    }
    let new: &'static str = Box::leak(text.into());
    all.insert(new);
    new
}
/// 한 줄로 쓸 수 있는 이름. 비었으면 없다.
fn tidy(name: &str) -> Option<String> {
    let hidden = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
    let words: String = name.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|&c| !hidden(c)).take(MOST_LETTERS).collect();
    Some(words.trim().to_owned()).filter(|s| !s.is_empty())
}

/// 모든 운영사의 이름과 마크, 그리고 거리의 간판.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub name: String,
    list: Vec<Identity>,
    /// 앱에 든 지어낸 간판과 그 자리에 쓸 글.
    signs: BTreeMap<String, &'static str>,
}
impl Default for Book {
    fn default() -> Self {
        let plain = |o: &Operator| {
            let [ko, en] = o.plain();
            Identity { ko, en, ..Identity::default() }
        };
        Self { name: String::new(), list: Operator::ALL.iter().map(plain).collect(), signs: BTreeMap::new() }
    }
}
#[derive(Serialize, Deserialize)]
struct File {
    format: String,
    version: u32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    operators: BTreeMap<String, Entry>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    signs: BTreeMap<String, String>,
}
#[derive(Default, Serialize, Deserialize)]
struct Entry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ko: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    font: Option<[String; 2]>,
    /// [`Slot::id`]와 base64로 적은 PNG.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    marks: BTreeMap<String, String>,
}
const FORMAT: &str = "railmarks";
impl Book {
    pub fn get(&self, who: Operator) -> &Identity {
        &self.list[who as usize]
    }
    /// 비우면 앱에 든 이름으로 돌아간다.
    pub fn rename(&mut self, who: Operator, ko: &str, en: &str) {
        let plain = who.plain();
        let new = |text: &str, i: usize| tidy(text).map_or(plain[i], |t| keep(&t));
        let one = &mut self.list[who as usize];
        (one.ko, one.en) = (new(ko, 0), new(en, 1));
    }
    /// 프리셋의 이름. 비우면 그대로 둔다.
    pub fn entitle(&mut self, name: &str) {
        if let Some(name) = tidy(name) {
            self.name = name;
        }
    }
    pub fn set_mark(&mut self, who: Operator, slot: Slot, mark: Option<Mark>) {
        self.list[who as usize].marks[slot as usize] = mark.map(Arc::new);
    }
    pub fn reset(&mut self, who: Operator) {
        self.list[who as usize] = Self::default().list.swap_remove(who as usize);
    }
    /// 아무것도 바꾸지 않은 상태.
    pub fn is_plain(&self) -> bool {
        self.signs.is_empty() && self.list == Self::default().list
    }
    /// 바뀐 것만 적은 프리셋 파일.
    pub fn write(&self) -> String {
        let mut operators = BTreeMap::new();
        for (&who, one) in Operator::ALL.iter().zip(&self.list) {
            let [ko, en] = who.plain();
            let entry = Entry {
                ko: (one.ko != ko).then(|| one.ko.into()),
                en: (one.en != en).then(|| one.en.into()),
                font: (one.font != [""; 2]).then(|| one.font.map(Into::into)),
                marks: Slot::ALL.iter().filter_map(|&s| Some((s.id().into(), encode(one.own(s)?.png())))).collect(),
            };
            if entry.ko.is_some() || entry.en.is_some() || entry.font.is_some() || !entry.marks.is_empty() {
                operators.insert(who.id().into(), entry);
            }
        }
        let signs = self.signs.iter().map(|(sign, &text)| (sign.clone(), text.into())).collect();
        serde_json::to_string_pretty(&File { format: FORMAT.into(), version: 1, name: self.name.clone(), operators, signs }).unwrap_or_default()
    }
    /// 밖에서 온 파일이므로 아무것도 믿지 않는다. 하나라도 어긋나면 전부 버린다.
    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MOST_FILE {
            return Err("프리셋 파일이 24 MB보다 큽니다.".into());
        }
        let file: File = serde_json::from_slice(bytes).map_err(|_| "프리셋 파일이 아니거나 깨졌습니다.")?;
        if file.format != FORMAT {
            return Err("프리셋 파일이 아닙니다.".into());
        }
        if file.version != 1 {
            return Err("더 새로운 앱에서 만든 프리셋입니다.".into());
        }
        let mut book = Self { name: tidy(&file.name).unwrap_or_default(), ..Self::default() };
        if file.signs.len() > MOST_SIGNS {
            return Err(format!("간판이 {MOST_SIGNS}개보다 많습니다."));
        }
        for (sign, text) in &file.signs {
            if let (Some(sign), Some(text)) = (tidy(sign), tidy(text)) {
                book.signs.insert(sign, keep(&text));
            }
        }
        for (id, entry) in &file.operators {
            // 다음 판에서 생긴 운영사는 지나간다.
            let Some(who) = Operator::parse(id) else { continue };
            book.rename(who, entry.ko.as_deref().unwrap_or(""), entry.en.as_deref().unwrap_or(""));
            if let Some(font) = &entry.font {
                book.list[who as usize].font = [0, 1].map(|i| tidy(&font[i]).map_or("", |name| keep(&name)));
            }
            for (slot, png) in &entry.marks {
                let Some(&slot) = Slot::ALL.iter().find(|s| s.id() == slot) else { continue };
                let wrong = |why: &str| format!("{} {}: {why}", who.what(), slot.what());
                let png = decode(png).ok_or_else(|| wrong("그림이 깨졌습니다."))?;
                book.set_mark(who, slot, Some(Mark::read(&png).map_err(wrong)?));
            }
        }
        Ok(book)
    }
}

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let n = part.iter().fold(0, |n, &b| n << 8 | u32::from(b)) << (8 * (3 - part.len()));
        for i in 0..4 {
            out.push(if i <= part.len() { LETTERS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}
fn decode(text: &str) -> Option<Vec<u8>> {
    if text.len() > MOST_BYTES.div_ceil(3) * 4 || !text.len().is_multiple_of(4) {
        return None;
    }
    let text = text.strip_suffix("==").or(text.strip_suffix('=')).unwrap_or(text).as_bytes();
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for part in text.chunks(4) {
        let mut n = 0;
        for i in 0..4 {
            let digit = part.get(i).map_or(Some(0), |c| LETTERS.iter().position(|l| l == c))?;
            n = n << 6 | digit as u32;
        }
        out.extend_from_slice(&n.to_be_bytes()[1..part.len()]);
    }
    Some(out)
}

static BOOK: LazyLock<RwLock<Arc<Book>>> = LazyLock::new(Default::default);
static EDITION: AtomicU64 = AtomicU64::new(0);

/// 지금 쓰는 이름과 마크.
pub fn book() -> Arc<Book> {
    BOOK.read().unwrap_or_else(|e| e.into_inner()).clone()
}
/// 바꾼다. 다음에 만드는 글과 그림부터 쓴다.
pub fn install(book: Book) {
    seoul_canvas::font::set_rail(book.get(Operator::Rail).font);
    *BOOK.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(book);
    EDITION.fetch_add(1, Ordering::Release);
}
/// 바뀔 때마다 커지는 수. 이름이 든 것을 간직하는 곳이 견준다.
pub fn edition() -> u64 {
    EDITION.load(Ordering::Acquire)
}
/// 목적격 조사를 붙인 이름. "서울지하철을", "공항철도를".
pub fn with_object(name: &str) -> String {
    let closed = name.trim_end().chars().next_back().is_some_and(|c| match c {
        '가'..='힣' => !(c as u32 - '가' as u32).is_multiple_of(28),
        // 숫자는 한자음, 로마자는 글자 이름으로 읽는다.
        _ => "013678LMNRlmnr".contains(c),
    });
    format!("{name}{}", if closed { "을" } else { "를" })
}
/// 한글 이름.
pub fn ko(who: Operator) -> &'static str {
    book().get(who).ko
}
pub fn en(who: Operator) -> &'static str {
    book().get(who).en
}
/// 표지의 동그라미에 쓰는 짧은 이름. 그 노선을 부르는 말을 고른다.
pub fn badge(who: Operator) -> &'static str {
    short(ko(who))
}
fn short(name: &'static str) -> &'static str {
    if name.contains("골드") {
        return "골드";
    }
    &name[..name.char_indices().nth(2).map_or(name.len(), |(at, _)| at)]
}
/// 좁은 자리에 두 줄로 나눈 이름. "의정부경전철"은 "의정부"와 "경전철".
pub fn halves(name: &'static str) -> [&'static str; 2] {
    let at = name.strip_suffix("경전철").map(str::len).filter(|&at| at > 0).or_else(|| name.find(' '));
    at.map_or([name, ""], |at| [name[..at].trim(), name[at..].trim()])
}
/// 거리의 간판에 쓰는 글. 앱에는 지어낸 이름만 있고, 프리셋이 정하면 그것을 `true`와 함께 준다.
/// 한 간판에 글이 여럿이면 `|`로 나눈다.
pub fn sign(plain: &'static str) -> (Vec<&'static str>, bool) {
    let own = book().signs.get(plain).copied();
    (own.unwrap_or(plain).split('|').collect(), own.is_some())
}
pub fn has_mark(who: Operator) -> bool {
    book().get(who).mark(Slot::Symbol).is_some()
}

const PLAIN: Stack = &["Apple SD Gothic Neo", "Noto Sans KR", "sans-serif"];
fn line(p: &Pen, text: &str, [x, y, w, h]: [f64; 4], size: f64, weight: u16, ink: Ink) {
    p.set_fill_style(ink);
    p.set_font(Font::new(PLAIN, weight, size));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.fill_text(text, x + w / 2., y + h / 2. + size * 0.04, w);
}
/// 그림이 있으면 `place`에 그린다. 없으면 자리를 비워 둔다.
pub fn symbol(p: &Pen, who: Operator, slot: Slot, place: [f64; 4]) -> bool {
    let book = book();
    let mark = book.get(who).mark(slot);
    if let Some(mark) = mark {
        mark.draw(p, place);
    }
    mark.is_some()
}
/// 글자 마크를 그리고, 그림이 없으면 이름을 평범한 글자로 쓴다. `ink`는 그 글자의 색.
pub fn word(p: &Pen, who: Operator, slot: Slot, place: [f64; 4], ink: Ink) {
    if !symbol(p, who, slot, place) {
        let [x, y, w, h] = place;
        p.save();
        // 도안이 있던 자리를 채운다. 긴 이름은 눌러 쓰지 않고 줄인다.
        p.set_font(Font::new(PLAIN, 700, 100.));
        let size = (h * 0.84).min(w * 0.96 / p.measure_text(ko(who)).width.max(1.) * 100.);
        line(p, ko(who), [x + w * 0.01, y, w * 0.98, h], size, 700, ink);
        p.restore();
    }
}
/// 한글 이름 아래에 영문 이름을 쓴 명판. `with_symbol`이면 왼쪽에 마크를 두고, 그림이 없으면 이름만 가운데에 쓴다.
pub fn names(p: &Pen, who: Operator, slot: Slot, [x, y, w, h]: [f64; 4], inks: [Ink; 2], with_symbol: bool) {
    p.save();
    let left = if with_symbol && symbol(p, who, slot, [x, y, h, h]) { h * 1.06 } else { 0. };
    let one = book().get(who).clone();
    // 이름만 있으면 마크가 비운 자리까지 쓴다.
    let [k, small] = if left > 0. { [1., 1.] } else { [1.2, 1.35] };
    line(p, one.ko, [x + left, y, w - left, h * 0.66], h * 0.42 * k, 600, inks[0]);
    // 판 없이 차체에 바로 붙으면 가는 획은 끊긴다.
    line(p, one.en, [x + left, y + h * 0.61, w - left, h * 0.36], h * 0.25 * small, 700, inks[1]);
    p.restore();
}
/// 글자판이 없는 차체에 그림을 면으로 붙인다. `S`의 가로가 보는
/// 사람의 왼쪽으로 자라면 `w`를 음수로 준다.
/// 그림이 없으면 아무것도 붙이지 않아 도장이 이어진다.
#[allow(non_snake_case)]
pub fn paint(m: &CoachMesh, who: Operator, slot: Slot, S: Surface, x: f64, y: f64, w: f64, h: f64) {
    let book = book();
    let Some(mark) = book.get(who).mark(slot) else { return };
    let [u, v, wide, h] = mark.fitted([x - w.abs() / 2., y - h / 2., w.abs(), h]);
    let (u, w) = if w < 0. { (u + wide, -wide) } else { (u, wide) };
    let top = v + h;
    // 멀리서 보는 차는 적은 면으로 충분하다.
    for ([a, b, c, d], ink) in mark.strips(if m.distant { 12 } else { 56 }) {
        m.sheet(PAINT, f64::from(ink), S, u + a * w, top - d * h, u + c * w, top - b * h, None);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// 반쯤 투명한 테두리 안에 색 하나.
    fn png(w: usize, h: usize) -> Vec<u8> {
        fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
            out.extend((data.len() as u32).to_be_bytes());
            let mut crc = flate2::Crc::new();
            crc.update(kind);
            crc.update(data);
            out.extend(kind);
            out.extend(data);
            out.extend(crc.sum().to_be_bytes());
        }
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut head = [w, h].map(|v| (v as u32).to_be_bytes()).concat();
        head.extend([8, 6, 0, 0, 0]);
        chunk(&mut out, b"IHDR", &head);
        let mut raw = vec![];
        for y in 0..h {
            raw.push(0);
            for x in 0..w {
                let inside = x >= w / 4 && x < w / 2 && y >= h / 4 && y < h / 2;
                raw.extend(if inside { [240, 48, 24, 255] } else { [0; 4] });
            }
        }
        let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::fast());
        std::io::Write::write_all(&mut z, &raw).unwrap();
        chunk(&mut out, b"IDAT", &z.finish().unwrap());
        chunk(&mut out, b"IEND", &[]);
        out
    }
    #[test]
    fn a_preset_comes_back_as_it_was() {
        let mut book = Book { name: "가상 회사".into(), ..Book::default() };
        assert!(book.is_plain() && Book::read(book.write().as_bytes()).unwrap() == book);
        book.rename(Operator::City, " 한빛\n도시철도 ", "");
        book.set_mark(Operator::City, Slot::Word, Some(Mark::read(&png(80, 40)).unwrap()));
        book.signs.insert("골목커피".into(), "가온커피|GAON");
        let again = Book::read(book.write().as_bytes()).unwrap();
        assert_eq!(again, book);
        let city = again.get(Operator::City);
        assert_eq!((city.ko, city.en), ("한빛 도시철도", "Seoul Subway"));
        // 다른 자리도 같은 그림을 쓰고, 빈 가장자리는 없다.
        let mark = city.mark(Slot::SymbolOnDark).unwrap();
        assert_eq!((mark.width, mark.height), (20., 10.));
        assert!(city.own(Slot::Symbol).is_none() && again.get(Operator::Rail).mark(Slot::Word).is_none());
        assert_eq!(mark.strips(5).len(), 5);
        let mut reset = again;
        reset.reset(Operator::City);
        assert!(!reset.is_plain());
        reset.signs.clear();
        assert!(reset.is_plain());
    }
    #[test]
    fn a_wrong_file_changes_nothing() {
        let with = |mark: &str| format!(r#"{{"format":"railmarks","version":1,"operators":{{"rail":{{"marks":{{"word":"{mark}"}}}}}}}}"#);
        let mut huge = png(8, 8);
        huge[16..20].copy_from_slice(&60_000_u32.to_be_bytes());
        let mut cut = png(64, 64);
        cut.truncate(40);
        for bad in [
            String::new(),
            "{}".into(),
            r#"{"format":"other","version":1}"#.into(),
            r#"{"format":"railmarks","version":2}"#.into(),
            with("%%%%"),
            with("AAA"),
            with(&encode(b"GIF89a, not a picture at all")),
            with(&encode(&huge)),
            with(&encode(&cut)),
        ] {
            assert!(Book::read(bad.as_bytes()).is_err(), "{bad:.90}");
        }
        assert!(Book::read(&vec![b' '; MOST_FILE + 1]).is_err());
        assert!(Mark::read(&vec![0; MOST_BYTES + 1]).is_err());
        // 모르는 것은 지나가고, 경로처럼 보이는 이름도 글일 뿐이다.
        let odd = r#"{"format":"railmarks","version":1,"path":"/etc","operators":{"../x":{"ko":"a"},"nine":{"ko":"../../a","marks":{"other":"x"}}}}"#;
        assert_eq!(Book::read(odd.as_bytes()).unwrap().get(Operator::Nine).ko, "../../a");
        let long = format!(r#"{{"format":"railmarks","version":1,"operators":{{"nine":{{"ko":"{}"}}}}}}"#, "가".repeat(999));
        assert_eq!(Book::read(long.as_bytes()).unwrap().get(Operator::Nine).ko.chars().count(), MOST_LETTERS);
    }
    /// 저장소에 둔 보기. 지어낸 회사 둘이 들어 있다.
    #[test]
    fn the_example_is_a_preset() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/example.railmarks");
        let book = Book::read(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!([Operator::City, Operator::Rail].map(|o| book.get(o).ko), ["한빛도시철도", "가온철도"]);
        for (who, slot) in [Operator::City, Operator::Rail].into_iter().flat_map(|o| Slot::ALL.map(|s| (o, s))) {
            assert!(book.get(who).own(slot).is_some(), "{} {}", who.what(), slot.what());
        }
        assert!(book.get(Operator::Nine).ko == Operator::Nine.plain()[0]);
    }
    #[test]
    fn a_name_takes_its_particle() {
        for (name, said) in [("서울지하철", "서울지하철을"), ("공항철도", "공항철도를"), ("GTX-A", "GTX-A를"), ("노선 7", "노선 7을"), ("김포 도시철도", "김포 도시철도를")] {
            assert_eq!(with_object(name), said);
        }
    }
    #[test]
    fn base64_comes_back() {
        for n in 0..9 {
            let bytes: Vec<u8> = (0..n).map(|i| i * 37 + 200).collect();
            assert_eq!(decode(&encode(&bytes)).unwrap(), bytes);
        }
        assert_eq!(encode(b"Man"), "TWFu");
        assert_eq!(encode(b"Ma"), "TWE=");
    }
    #[test]
    fn every_line_has_an_operator() {
        for (code, _) in crate::seoul::stock::all() {
            assert_eq!(Operator::of_line(code).is_none(), code.starts_with("K1"), "{code}");
        }
    }
    /// 지어 붙인 상표 같은 이름은 앱에 두지 않고, 노선의 이름은 이 표를 따른다.
    #[test]
    fn lines_have_plain_names() {
        let label = |code| {
            let l = crate::seoul::stock::seoul_label(code);
            [l.name, l.en, l.short]
        };
        assert_eq!(label("Kj"), ["의정부경전철", "Uijeongbu Light Rail", "의정"]);
        assert_eq!(label("Kk"), ["용인경전철", "Yongin Light Rail", "용인"]);
        assert_eq!(label("Km"), ["김포 도시철도", "Gimpo Line", "김포"]);
    }
    #[test]
    fn a_name_fits_narrow_places() {
        assert_eq!([short("김포 도시철도"), short("가온골드"), short("한")], ["김포", "골드", "한"]);
        assert_eq!(halves("의정부경전철"), ["의정부", "경전철"]);
        assert_eq!(halves("Uijeongbu Light Rail"), ["Uijeongbu", "Light Rail"]);
        assert_eq!([halves("한빛선"), halves("경전철")], [["한빛선", ""], ["경전철", ""]]);
    }

    /// 글과 주석, 문자를 가려 따옴표 안의 글과 그 줄만 모은다. 시험 묶음은 뺀다.
    fn literals(source: &str) -> Vec<(usize, String)> {
        let source = source.split("#[cfg(test)]\nmod tests {").next().unwrap();
        let c: Vec<char> = source.chars().collect();
        let at = |i: usize| c.get(i).copied().unwrap_or('\0');
        let (mut i, mut line, mut out) = (0, 1, vec![]);
        while i < c.len() {
            match c[i] {
                '\n' => line += 1,
                '/' if at(i + 1) == '/' => {
                    while i + 1 < c.len() && at(i + 1) != '\n' {
                        i += 1;
                    }
                }
                '/' if at(i + 1) == '*' => {
                    i += 2;
                    while i < c.len() && !(at(i) == '*' && at(i + 1) == '/') {
                        line += usize::from(c[i] == '\n');
                        i += 1;
                    }
                    i += 1;
                }
                // 따옴표나 역슬래시 문자. 수명 표시는 그냥 지나간다.
                '\'' if at(i + 1) == '\\' => {
                    i += 3;
                    while i < c.len() && c[i] != '\'' {
                        i += 1;
                    }
                }
                '\'' if at(i + 2) == '\'' => i += 2,
                '"' => {
                    let hashes = c[..i].iter().rev().take_while(|&&h| h == '#').count();
                    let raw = i > hashes && c[i - hashes - 1] == 'r';
                    let (from, mut text) = (line, String::new());
                    i += 1;
                    while i < c.len() {
                        if c[i] == '"' && (!raw || (1..=hashes).all(|k| at(i + k) == '#')) {
                            break;
                        }
                        if c[i] == '\\' && !raw {
                            text.push(c[i]);
                            i += 1;
                        }
                        line += usize::from(at(i) == '\n');
                        text.push(at(i));
                        i += 1;
                    }
                    out.push((from, text));
                }
                _ => {}
            }
            i += 1;
        }
        out
    }
    /// 전화번호처럼 보이는 것. 지어낸 번호도 누군가의 번호일 수 있다.
    fn telephone(text: &str) -> bool {
        text.split(|c: char| !c.is_ascii_digit() && c != '-').any(|run| {
            let parts: Vec<&str> = run.split('-').collect();
            let long: Vec<usize> = parts.iter().map(|p| p.len()).collect();
            match long[..] {
                [2..=3, 3..=4, 4] => run.starts_with('0'),
                [4, 4] => ["15", "16", "18"].iter().any(|n| run.starts_with(n)),
                _ => false,
            }
        })
    }
    /// 운영사가 쓰는 실제 이름. 따옴표를 지운 대문자로 견주고, 로마자는 낱말이 떨어진 것만 센다.
    const REAL: &[&str] = &[
        "METRO9", "METRO 9", "AREX", "GOLDLINE", "GOLD LINE", "골드라인", "U-LINE", "U LINE", "EVERLINE", "EVER LINE", "에버라인", "KORAIL", "코레일", "NEOTRANS", "네오트랜스",
        "서울교통공사", "서울메트로", "도시철도공사", "인천교통공사", "한국철도공사", "메트로9호선", "메트로 9호선", "남서울경전철", "용인경량전철", "의정부경량전철",
    ];
    fn real(text: &str) -> Option<&'static str> {
        // 주소의 korail.com은 자료의 출처다.
        if text.contains("korail.com") || text.contains("korailtalk") {
            return None;
        }
        // 소문자로만 쓴 것은 재질과 갈래의 이름이다.
        if !text.chars().any(|c| c.is_uppercase() || ('가'..='힣').contains(&c)) {
            return None;
        }
        let plain: String = text.chars().filter(|c| !matches!(c, '\'' | '’' | '‘' | '`' | '\\')).flat_map(char::to_uppercase).collect();
        let letter = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphabetic());
        let apart = |name: &str, at: usize| !name.is_ascii() || !letter(plain[..at].chars().next_back()) && !letter(plain[at + name.len()..].chars().next());
        REAL.iter().copied().find(|&name| plain.match_indices(name).any(|(at, _)| apart(name, at)))
    }
    #[test]
    fn the_search_sees_what_it_should() {
        let source = r##"let a = 'x'; let q = '"'; // "주석"
            label(p, "A’REX", 1.); /* "코레일" */ f(r#"KORAIL "안""#); g("끝\" METRO 9");"##;
        let found: Vec<_> = literals(source).into_iter().map(|(line, text)| (line, real(&text))).collect();
        assert_eq!(found, [(2, Some("AREX")), (2, Some("KORAIL")), (2, Some("METRO 9"))]);
        assert!(telephone("(TEL) 02-123-4567") && telephone("콜센터 1588-0000") && telephone("(02-1234-5678)"));
        assert!(!telephone("2025-12-24") && !telephone("1998-2005") && !telephone("L-1500-2000Z"));
        assert!(real("Gimpo Goldline").is_some() && real("sign-farExit").is_none() && real("Far exit").is_none());
        assert!(real("arex-skylight").is_none() && real("Rail hall").is_none());
    }
    /// 화면, 표지, 방송에 쓰는 글에는 운영사의 실제 이름과 전화번호를 적지 않는다. 이름은 이 모듈에서 받는다.
    #[test]
    fn no_real_name_or_telephone_is_written_out() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut folders = vec![root.to_path_buf()];
        let (mut files, mut found) = (0, vec![]);
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()) {
                let name = entry.file_name().unwrap().to_str().unwrap().to_owned();
                let shown = entry.strip_prefix(root).unwrap().display().to_string();
                if entry.is_dir() {
                    if !matches!(&*name, "tests" | "target" | "examples") {
                        folders.push(entry);
                    }
                } else if name.ends_with(".rs") && name != "tests.rs" && shown != "port/operators.rs" {
                    files += 1;
                    for (line, text) in literals(&std::fs::read_to_string(&entry).unwrap()) {
                        // 간선 열차의 제원에는 자료를 낸 곳을 적는다.
                        let source = shown.starts_with("port/train/express") && real(&text) == Some("한국철도공사");
                        if real(&text).is_some() && !source || telephone(&text) {
                            found.push(format!("{shown}:{line} {text}"));
                        }
                    }
                }
            }
        }
        assert!(files > 500, "{files}");
        assert!(found.is_empty(), "운영사의 실제 이름이나 전화번호: {found:#?}");
    }
}
