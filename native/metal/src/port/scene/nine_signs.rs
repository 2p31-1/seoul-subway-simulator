//! Line 9 signs (src/scene/nine-signs.ts).
use super::korean_signs::{address, hue, same, station_font};
use super::sign_readings::readings;
use crate::canvas::{hex, Align, Baseline, Font, Gradient, Ink, Join, Pen};
use crate::course::{Course, Platform};
use crate::identity::display_line;
use crate::js;
use crate::lines::{Dir, Line, Stop};
use crate::material::{Mat, WEB_LOOK};
use crate::seoul::network::boardable;
use std::sync::Arc;

/// The material of a sign.
pub type SignKey = Mat;
pub type Painter = Box<dyn Fn(&Pen) + Send + Sync>;
/// Registers a drawing under a name: width, height, brightness and painter.
pub type Make<'a> = &'a mut dyn FnMut(&'static str, usize, usize, f64, Painter) -> SignKey;
#[derive(Clone, Copy, Default)]
struct Pair<'a> {
    prev: Option<&'a Stop>,
    next: Option<&'a Stop>,
}
/// The signs of both islands where local and express trains stop apart.
#[derive(Clone, Copy, Debug)]
pub struct IslandSigns {
    pub local_name: SignKey,
    pub express_name: SignKey,
    pub far_local_name: SignKey,
    pub far_express_name: SignKey,
    pub local_header: SignKey,
    pub express_header: SignKey,
    pub far_local_header: SignKey,
    pub far_express_header: SignKey,
    pub local_platform: SignKey,
    pub express_platform: SignKey,
    pub far_local_platform: SignKey,
    pub far_express_platform: SignKey,
    pub local_band: SignKey,
    pub express_band: SignKey,
}
#[derive(Clone, Copy, Debug)]
pub struct NineSigns {
    pub name: SignKey,
    pub opposite: SignKey,
    pub header: SignKey,
    pub far_header: SignKey,
    pub platform: SignKey,
    pub far_platform: SignKey,
    pub exit: SignKey,
    pub pole: SignKey,
    /// Screens over the doors of the later phases, on this face and the other.
    pub screen: Option<SignKey>,
    pub far_screen: Option<SignKey>,
    /// Boarding guides round island columns: the express track on the left or on the right.
    pub grades: Option<[SignKey; 2]>,
    pub islands: Option<IslandSigns>,
}
/// What the painters share.
struct Nine {
    s: Stop,
    phase1: bool,
    split: bool,
    /// The calls of the local and of the express trains.
    sorted: Vec<Stop>,
    rapid: Vec<Stop>,
    links: Vec<Arc<Line>>,
}
impl Nine {
    fn list(&self, rapid: bool) -> &[Stop] {
        if rapid {
            &self.rapid
        } else {
            &self.sorted
        }
    }
    fn pair(&self, rapid: bool, dir: Dir) -> Pair<'_> {
        let list = self.list(rapid);
        let Some(i) = list.iter().position(|stop| stop.code == self.s.code) else { return Pair::default() };
        let (before, after) = (i.checked_sub(1).and_then(|i| list.get(i)), list.get(i + 1));
        if dir > 0. {
            Pair { prev: before, next: after }
        } else {
            Pair { prev: after, next: before }
        }
    }
    fn board(self: &Arc<Self>, make: Make, id: &'static str, dir: Dir, side: f64, x: bool) -> SignKey {
        let nine = self.clone();
        make(
            id,
            1024,
            512,
            BRIGHTNESS,
            Box::new(move |p| {
                let adjacent = nine.pair(nine.split && x, dir);
                if nine.phase1 {
                    ceramic(p, &nine.s, adjacent, side)
                } else {
                    illuminated(p, &nine.s, adjacent, side)
                }
            }),
        )
    }
    fn strip(self: &Arc<Self>, make: Make, id: &'static str, dir: Dir, side: f64, x: bool) -> SignKey {
        let nine = self.clone();
        make(
            id,
            960,
            160,
            BRIGHTNESS,
            Box::new(move |p| lintel(p, &nine.s, nine.pair(false, dir), nine.pair(true, dir), side, nine.split, x)),
        )
    }
    fn guide(self: &Arc<Self>, make: Make, id: &'static str, dir: Dir, x: bool) -> SignKey {
        let nine = self.clone();
        make(
            id,
            1280,
            256,
            1.12,
            Box::new(move |p| {
                let list = nine.list(x);
                let last = if dir > 0. { list.last() } else { list.first() };
                platform(p, nine.pair(x, dir), last.unwrap(), x)
            }),
        )
    }
}
const CHARCOAL: Ink = hex(0x383939);
const WHITE: Ink = hex(0xfffef8);
const RED: Ink = hex(0xcc2534);
const GOLD: Ink = hex(0xd29c4c);
const INK: Ink = hex(0x1e2228);
const YELLOW: Ink = hex(0xffce32);
const HALF: f64 = js::PI * 0.5;
const BRIGHTNESS: f64 = 0.97;
// Names as photographed, not a live list of naming-rights contracts.
// Commons: 20250508 가양역 급행 역명판, 20250702 등촌역 역명판,
// 20250720 9호선 여의도역 역명판, 20230326 샛강역 역명판, 20230325 9호선 석촌역 역명판.
fn suffix(s: &Stop) -> Option<(&'static str, &'static str)> {
    Some(match &*s.code {
        "905" => ("서울식물원", "Seoul Botanic Park"),
        "907" => ("부민병원", "Bumin Hospital"),
        "909" => ("강서대학교", "Gangseo University"),
        "915" => ("신한투자증권", "Shinhan Securities"),
        "916" => ("KB금융타운", "KB Financial Town"),
        "920" => ("현충원", "National Cemetery"),
        "933" => ("한솔병원", "Hansol Hospital"),
        _ => return None,
    })
}
fn reading(s: &Stop) -> &'static str {
    match &*s.code {
        "905" => "麻谷渡口   マゴンナル",
        "906" => "阳川乡校   ヤンチョンヒャンギョ",
        "907" => "加阳   カヤン",
        "910" => "盐仓   ヨムチャン",
        "914" => "国会议事堂   ククェウィサダン",
        "915" => "汝矣岛   ヨイド",
        "916" => "赛江   セッカン",
        "928" => "三成中央   サムソンジュンアン",
        "929" => "奉恩寺   ポンウンサ",
        _ => readings(&s.name).unwrap_or_default(),
    }
}
fn fast(s: &Stop) -> bool {
    boardable("K9X", &s.name)
}
fn text(p: &Pen, t: &str, x: f64, y: f64, h: f64, w: f64, color: Ink, weight: u16, align: Align) {
    p.set_fill_style(color);
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, t), weight, h));
    p.fill_text(t, x, y, w);
}
fn circle(p: &Pen, x: f64, y: f64, r: f64, color: Ink) {
    p.begin_path();
    p.arc(x, y, r, 0., js::PI * 2.);
    p.set_fill_style(color);
    p.fill();
}
fn arrow(p: &Pen, x: f64, y: f64, angle: f64, size: f64, color: Ink) {
    p.save();
    p.translate(x, y);
    p.rotate(angle);
    p.scale(size, size);
    p.set_stroke_style(color);
    p.set_line_width(0.105);
    p.begin_path();
    p.move_to(-0.81, 0.);
    p.line_to(0.79, 0.);
    p.move_to(0.16, -0.67);
    p.line_to(0.83, 0.);
    p.line_to(0.16, 0.67);
    p.stroke();
    p.restore();
}
fn triangle(p: &Pen, x: f64, y: f64, side: f64, size: f64, color: Ink) {
    p.set_fill_style(color);
    p.begin_path();
    p.move_to(x + size * side, y);
    p.line_to(x - size * 0.64 * side, y - size);
    p.line_to(x - size * 0.64 * side, y + size);
    p.fill();
}
fn badge(p: &Pen, x: f64, y: f64, r: f64, code: &str) {
    circle(p, x, y, r, WHITE);
    circle(p, x, y, r - 0.052 * r, GOLD);
    text(p, code, x, y + 1., r * 0.84, r * 1.73, WHITE, 600, Align::Center);
}
fn express(p: &Pen, x: f64, y: f64, w: f64) {
    p.set_fill_style(RED);
    p.fill_rect(x - w / 2., y - w / 2., w, w);
    text(p, "급행", x, y - w * 0.14, w * 0.38, w * 0.9, WHITE, 600, Align::Center);
    text(p, "Express", x, y + w * 0.2, w * 0.205, w * 0.9, WHITE, 600, Align::Center);
}
// Phase 1 uses the same pale ceramic panel as the wall. The station code
// and small triangle sit on the side of the departing train.
fn ceramic(p: &Pen, s: &Stop, Pair { prev, next }: Pair, sign: f64) {
    p.set_fill_style(hex(0xeeeae5));
    p.fill_rect(0., 0., 1024., 512.);
    let side = if next.is_some() { sign } else { -sign };
    let alt = suffix(s);
    let w = js::min(568., js::length(&s.name) as f64 * 134.);
    let sub = alt.map_or(0., |(ko, _)| js::min(338., (js::length(ko) as f64 + 1.) * 56.));
    let l = 512. - side * 37. - js::min(761., w + sub) / 2.;
    let width = if alt.is_some() { js::min(w, 761. - sub) } else { w };
    let code_x = if side > 0. { l + width + sub + 49. } else { l - 49. };
    text(p, &s.code, code_x, 63., 43., 88., INK, 500, Align::Center);
    triangle(p, code_x + side * 39., 163., side, 18., INK);
    text(p, &s.name, l + width / 2., 110., 137., width, INK, 500, Align::Center);
    if let Some((ko, _)) = alt {
        text(p, &format!("({ko})"), l + width + sub * 0.5, 141., 68., sub, INK, 500, Align::Center);
    }
    let anchor = if side > 0. { l } else { l + width + sub };
    let align = if side > 0. { Align::Left } else { Align::Right };
    text(p, &format!("{}{}", s.en, alt.map_or(String::new(), |(_, en)| format!(" ({en})"))), anchor, 219., 48., 760., INK, 500, align);
    text(p, reading(s), anchor, 274., 37., 756., INK, 500, align);
    for (stop, d, color) in [(prev, -sign, hex(0x838385)), (next, sign, INK)] {
        let Some(stop) = stop else {
            continue;
        };
        let long = stop.code == "905";
        let x = 512. + d * (if long { 290. } else { 353. });
        text(
            p,
            &suffix(stop).filter(|_| long).map_or(stop.name.clone(), |(ko, _)| format!("{} ({ko})", stop.name)),
            x,
            385.,
            64.,
            if long { 415. } else { 290. },
            color,
            500,
            Align::Center,
        );
        text(p, &stop.en, x, 439., 34., if long { 414. } else { 291. }, color, 500, Align::Center);
        text(p, reading(stop), x, 479., 25., if long { 408. } else { 295. }, color, 500, Align::Center);
    }
}
// Commons: 20260830 봉은사역 역명판 (phase 2) and 20230325 9호선 석촌역
// 역명판 (phase 3). Express badges indicate a call, even on a local train.
fn illuminated(p: &Pen, s: &Stop, Pair { prev, next }: Pair, side: f64) {
    // Khaki glass, not black: photos 3787, 3449 and 2647.
    p.set_fill_style(hex(if WEB_LOOK { 0x373735 } else { 0x4d483f }));
    p.fill_rect(0., 0., 1024., 512.);
    let alt = suffix(s);
    let w = js::min(542., js::length(&s.name) as f64 * 93.);
    let sub = if alt.is_some() { 179. } else { 0. };
    let l = 512. - (w + sub + (if fast(s) { 191. } else { 115. })) * 0.5;
    badge(p, l + 51., 79., 49., &s.code);
    if fast(s) {
        express(p, l + 139., 80., 61.);
    }
    let start = l + (if fast(s) { 191. } else { 115. });
    text(p, &s.name, start + w / 2., 80., 96., w, WHITE, 600, Align::Center);
    if let Some((ko, _)) = alt {
        text(p, &format!("({ko})"), start + w + sub / 2., 101., 42., sub, WHITE, 600, Align::Center);
    }
    text(
        p,
        &format!("{}{}", s.en, alt.map_or(String::new(), |(_, en)| format!(" ({en})"))),
        512.,
        168.,
        51.,
        814.,
        WHITE,
        600,
        Align::Center,
    );
    text(p, reading(s), 512., 222., 36., 862., WHITE, 500, Align::Center);
    p.set_stroke_style(WHITE);
    p.set_line_width(8.);
    p.set_line_dash(&[6., 6.]);
    p.begin_path();
    p.move_to(89., 281.);
    p.line_to(935., 281.);
    p.stroke();
    p.set_line_dash(&[]);
    circle(p, 512., 281., 19., WHITE);
    circle(p, 512., 281., 15., CHARCOAL);
    circle(p, 512., 281., 11., WHITE);
    if next.is_some() {
        arrow(p, 512. + side * 394., 281., if side > 0. { 0. } else { js::PI }, 41., WHITE);
    }
    for (stop, d) in [(prev, -side), (next, side)] {
        let Some(stop) = stop else {
            continue;
        };
        let x = 512. + d * 238.;
        circle(p, x, 281., 10., WHITE);
        let w = js::min(334., js::length(&stop.name) as f64 * 54.);
        if same(stop, next) {
            badge(p, x - w / 2. - 30., 349., 25., &stop.code);
        } else {
            p.set_stroke_style(WHITE);
            p.set_line_width(2.);
            p.begin_path();
            p.ellipse(x - w / 2. - 31., 349., 28., 23., 0., 0., js::PI * 2.);
            p.stroke();
            text(p, &stop.code, x - w / 2. - 31., 349., 22., 46., WHITE, 600, Align::Center);
        }
        text(p, &stop.name, x + 9., 348., 57., w, WHITE, if same(stop, next) { 700 } else { 500 }, Align::Center);
        text(p, &stop.en, x, 405., 40., 420., WHITE, 600, Align::Center);
        text(p, reading(stop), x, 457., 28., 443., WHITE, 500, Align::Center);
    }
}
// Separate door strips on the islands. At shared stops, e.g. Yeouido,
// the red upper strip shows the two express calls and skips local stops.
// The words are printed on the head itself, so the ground stays clear.
// https://commons.wikimedia.org/wiki/File:20250601_9호선_여의도역_스크린도어.jpg
fn lintel(p: &Pen, s: &Stop, local: Pair, rapid: Pair, side: f64, split: bool, is_express: bool) {
    let both = !split && fast(s);
    let pair = if is_express && split { rapid } else { local };
    if both {
        p.set_fill_style(RED);
        p.fill_rect(0., 0., 960., 51.);
        text(p, "급행  Express", 480., 27., 31., 218., WHITE, 600, Align::Center);
        if let Some(prev) = rapid.prev {
            text(p, &prev.name, 480. - 324. * side, 27., 30., 262., WHITE, 600, Align::Center);
        }
        if let Some(next) = rapid.next {
            text(p, &next.name, 480. + 324. * side, 27., 32., 262., WHITE, 600, Align::Center);
            triangle(p, 480. + 168. * side, 25., side, 10., WHITE);
        }
        p.set_fill_style(hex(0xe6e8e8));
        for d in [-1., 1.] {
            p.fill_rect(480. + d * 290. - 150., 60., 300., 2.);
        }
    } else if is_express {
        express(p, 480., 25., 49.);
    }
    let y = if both || is_express { 86. } else { 64. };
    text(p, &s.name, 480., y, 47., 302., WHITE, 600, Align::Center);
    text(p, &s.code, 480. - 179. * side, y, 22., 52., WHITE, 500, Align::Center);
    text(p, &s.en, 480., y + 43., 26., 305., WHITE, 500, Align::Center);
    for (stop, d) in [(pair.prev, -side), (pair.next, side)] {
        let Some(stop) = stop else {
            continue;
        };
        let x = 480. + 324. * d;
        let col = if same(stop, pair.next) { WHITE } else { hex(0xa4a7a9) };
        text(p, &stop.name, x, y, 34., 235., col, 600, Align::Center);
        text(p, &stop.en, x, y + 36., 22., 234., col, 500, Align::Center);
        if same(stop, pair.next) {
            triangle(p, 480. + d * 186., y, side, 10., if is_express { hex(0xfa4452) } else { hex(0xf3c23a) });
        }
    }
}
// Number ranges are limited to photographed approaches. Generic staircases
// without a surveyed number show only exit and transfer information.
// https://platfrom.tistory.com/entry/가양역서울
// https://www.youtube.com/watch?v=3AtYkI4Ha9A&t=56s
fn exit(p: &Pen, s: &Stop, links: &[Arc<Line>]) {
    p.set_fill_style(CHARCOAL);
    p.fill_rect(0., 0., 1440., 256.);
    if s.code == "907" {
        arrow(p, 109., 80., -HALF, 58., WHITE);
        for (x, n) in [(278., "2"), (440., "9")] {
            p.set_fill_style(YELLOW);
            p.fill_rect(x - 49., 31., 98., 98.);
            text(p, n, x, 85., 82., 85., INK, 600, Align::Center);
        }
        text(p, "~", 359., 80., 57., 55., YELLOW, 600, Align::Center);
        // Lift pictogram next to the exit range.
        p.set_fill_style(WHITE);
        p.fill_rect(690., 57., 69., 63.);
        p.set_fill_style(CHARCOAL);
        p.fill_rect(696., 63., 57., 51.);
        for x in [709., 724., 739.] {
            circle(p, x, 76., 5., WHITE);
            p.set_fill_style(WHITE);
            p.fill_rect(x - 5., 83., 10., 23.);
        }
        arrow(p, 713., 37., -HALF, 17., WHITE);
        arrow(p, 736., 37., HALF, 17., WHITE);
        text(p, "나가는 곳", 1048., 82., 85., 359., YELLOW, 600, Align::Center);
        p.set_fill_style(YELLOW);
        p.fill_rect(1241., 31., 3., 98.);
        text(p, "Exit", 1315., 53., 44., 109., YELLOW, 600, Align::Center);
        text(p, "出口", 1315., 107., 39., 109., YELLOW, 600, Align::Center);
        return;
    }
    let numbers = match &*s.code {
        "902" => Some(["1", "4"]),
        "933" => Some(["1", "8"]),
        _ => None,
    };
    let y = 128.;
    arrow(p, 105., y, -HALF, 82., WHITE);
    if let Some(numbers) = numbers {
        for (j, n) in numbers.into_iter().enumerate() {
            let x = 276. + j as f64 * 194.;
            p.set_fill_style(YELLOW);
            p.fill_rect(x - 61., 67., 122., 122.);
            text(p, n, x, 131., 101., 105., INK, 600, Align::Center);
        }
        text(p, "~", 373., 129., 62., 56., YELLOW, 600, Align::Center);
    }
    if numbers.is_none() {
        if links.is_empty() {
            text(p, "나가는 곳", 626., 131., 145., 684., YELLOW, 600, Align::Center);
            p.set_fill_style(YELLOW);
            p.fill_rect(1021., 40., 4., 176.);
            text(p, "Exit", 1217., 84., 81., 257., YELLOW, 600, Align::Center);
            text(p, "出口", 1217., 182., 64., 249., YELLOW, 600, Align::Center);
            return;
        }
        let x = 388.;
        text(p, "나가는 곳", x, 129., 108., 381., YELLOW, 600, Align::Center);
        p.set_fill_style(YELLOW);
        p.fill_rect(x + 220., 63., 3., 128.);
        text(p, "Exit", x + 313., 95., 55., 154., YELLOW, 600, Align::Center);
        text(p, "出口", x + 313., 162., 45., 149., YELLOW, 500, Align::Center);
    }
    if !links.is_empty() {
        let x = if numbers.is_some() { 763. } else { 955. };
        text(p, "갈아타는 곳", x, 95., 63., 302., WHITE, 600, Align::Center);
        text(p, "Transfer", x, 168., 42., 312., WHITE, 500, Align::Center);
        let start = x + 177.;
        let step = js::min(180., (1430. - start) / links.len() as f64);
        for (j, line) in links.iter().enumerate() {
            let j = j as f64;
            let cx = start + step * (j + 0.5);
            let r = js::min(76., step * 0.45);
            circle(p, cx, 128., r, hue(line));
            text(p, display_line(&line.code).short, cx, 128., r * 1.15, r * 1.77, WHITE, 600, Align::Center);
        }
    }
}
fn platform(p: &Pen, pair: Pair, last: &Stop, express: bool) {
    p.set_fill_style(CHARCOAL);
    p.fill_rect(0., 0., 1280., 256.);
    p.set_fill_style(if express { RED } else { hex(0x535453) });
    p.fill_rect(0., 0., 243., 256.);
    let n = pair.next;
    text(p, if express { "급행" } else { "일반" }, 121., 98., 82., 208., WHITE, 600, Align::Center);
    text(p, if express { "Express" } else { "Local" }, 121., 187., 41., 215., WHITE, 600, Align::Center);
    let via = n.filter(|n| n.code != last.code);
    text(
        p,
        &if n.is_some() {
            format!("{}{} 방면", via.map_or(String::new(), |n| format!("{} · ", n.name)), last.name)
        } else {
            "내리는 곳".into()
        },
        755.,
        84.,
        83.,
        940.,
        WHITE,
        600,
        Align::Center,
    );
    text(
        p,
        &if n.is_some() {
            format!("For {}{}", via.map_or(String::new(), |n| format!("{} · ", n.en)), last.en)
        } else {
            "Alighting only".into()
        },
        755.,
        179.,
        45.,
        935.,
        WHITE,
        500,
        Align::Center,
    );
}

/// Two screens beside each other over the doors of the later phases: the next
/// two trains on blue and a moving picture. Photos 33792, 33798 and 33773.
fn screens(p: &Pen, last: &Stop) {
    p.set_fill_style(hex(0x14171a));
    p.fill_rect(0., 0., 372., 192.);
    p.fill_rect(396., 0., 372., 192.);
    let mut sky = Gradient::linear(0., 0., 0., 110.);
    sky.add_color_stop(0., hex(0x1d86c8));
    sky.add_color_stop(1., hex(0x0c3f78));
    p.set_fill_style(&sky);
    p.fill_rect(8., 8., 356., 92.);
    p.set_fill_style(hex(0x07111c));
    p.fill_rect(8., 100., 356., 84.);
    let amber = hex(0xffe06a);
    text(p, "이번 열차", 18., 25., 18., 120., amber, 600, Align::Left);
    text(p, &last.name, 186., 62., 46., 330., WHITE, 600, Align::Center);
    text(p, "다음 열차", 18., 113., 18., 120., amber, 600, Align::Left);
    text(p, &last.name, 186., 144., 40., 330., WHITE, 600, Align::Center);
    p.set_fill_style(hex(0xd8a13c));
    p.fill_rect(20., 172., 332., 4.);
    for (x, color) in [(60., 0x58d35c), (186., 0x58d35c), (312., 0xe4444a)] {
        circle(p, x, 174., 6., hex(color));
    }
    // No real advertisement is copied.
    p.set_fill_style(hex(0xc9d3cf));
    p.fill_rect(404., 8., 356., 176.);
    p.set_fill_style(hex(0x8fa99c));
    p.fill_rect(404., 118., 356., 66.);
    for i in 0..5 {
        let odd = i % 2 == 1;
        p.set_fill_style(hex(if odd { 0xe8e4d8 } else { 0x5f7f8d }));
        p.fill_rect(432. + i as f64 * 62., if odd { 72. } else { 58. }, 44., 84.);
    }
}
/// The coloured lines are a pattern, not a copy of the operator's map.
pub fn network(p: &Pen) {
    p.set_fill_style(hex(0xf5f5f1));
    p.fill_rect(0., 0., 512., 384.);
    p.set_fill_style(hex(0x4b5056));
    p.fill_rect(0., 0., 512., 34.);
    text(p, "광역전철 노선도", 14., 18., 20., 300., WHITE, 600, Align::Left);
    p.set_fill_style(hex(0xcfe3ee));
    p.fill_rect(14., 222., 484., 20.);
    let routes: [(u32, &[[f64; 2]]); 10] = [
        (0x0052a4, &[[60., 60.], [150., 120.], [240., 150.], [262., 230.], [190., 300.], [110., 360.]]),
        (0x00a84d, &[[150., 130.], [330., 130.], [360., 200.], [330., 276.], [170., 276.], [140., 200.], [150., 130.]]),
        (0xef7c1c, &[[90., 70.], [200., 110.], [300., 170.], [340., 300.], [430., 350.]]),
        (0x00a5de, &[[420., 56.], [300., 110.], [266., 200.], [250., 360.]]),
        (0x996cac, &[[30., 150.], [130., 170.], [260., 160.], [400., 180.], [490., 150.]]),
        (0xcd7c2f, &[[60., 100.], [170., 90.], [280., 90.], [420., 110.]]),
        (0x747f00, &[[390., 60.], [390., 240.], [330., 310.], [120., 320.], [40., 290.]]),
        (0xe6186c, &[[450., 130.], [420., 240.], [440., 340.]]),
        (0xbdb092, &[[30., 214.], [150., 258.], [300., 262.], [400., 290.], [480., 310.]]),
        (0x77c4a3, &[[20., 120.], [200., 190.], [320., 190.], [494., 90.]]),
    ];
    p.set_line_width(4.);
    p.set_line_join(Join::Round);
    for (color, q) in routes {
        p.set_stroke_style(hex(color));
        p.begin_path();
        p.move_to(q[0][0], q[0][1]);
        for [x, y] in &q[1..] {
            p.line_to(*x, *y);
        }
        p.stroke();
        for pair in q.windows(2) {
            let ([x, y], [u, v]) = (pair[0], pair[1]);
            for k in [0., 1., 2., 3.] {
                circle(p, x + (u - x) * k / 4., y + (v - y) * k / 4., 2.4, WHITE);
            }
        }
    }
}

// Stickers on the fixed glass. The verse and the notice are our own.
/// White verse straight on the dark glass. Photos 30257 and 30197.
pub fn verse(p: &Pen) {
    text(p, "첫차를 기다리며", 128., 40., 30., 240., WHITE, 600, Align::Center);
    let lines = ["아직 어두운 창에", "내 얼굴이 먼저 도착한다", "", "먼 데서 바람이 불면", "불빛이 뒤따라오고", "", "오늘도 나는", "한 칸의 아침을 탄다"];
    for (i, line) in lines.into_iter().enumerate().filter(|(_, line)| !line.is_empty()) {
        text(p, line, 128., 104. + i as f64 * 34., 20., 236., WHITE, 500, Align::Center);
    }
}
pub const GATE_NOTICE: (usize, usize) = (1024, 820);
pub const GATE_BOX: (usize, usize) = (1024, 200);
/// Golden notice as high as the doors, and the lit box above it.
/// Photos 30243, 30218 and 32426.
pub fn gate_notice(p: &Pen) {
    let (w, h) = (GATE_NOTICE.0 as f64, GATE_NOTICE.1 as f64);
    let mut glow = Gradient::linear(0., 0., 0., h);
    glow.add_color_stop(0., hex(0xe9b83c));
    glow.add_color_stop(0.55, hex(0xc9821b));
    glow.add_color_stop(1., hex(0x8d4f10));
    p.set_fill_style(&glow);
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(hex(0xffe9a0).alpha(0x33 as f32 / 255.));
    let (x, y) = (w * 0.27, h * 0.4);
    for i in js::range(0., 14.) {
        let t = i * js::PI / 7.;
        p.begin_path();
        p.move_to(x, y);
        p.line_to(x + js::cos(t) * w, y + js::sin(t) * w);
        p.line_to(x + js::cos(t + 0.2) * w, y + js::sin(t + 0.2) * w);
        p.fill();
    }
    circle(p, x, y, w * 0.14, hex(0xfff3c4));
    p.set_fill_style(hex(0x6d3b0c));
    for i in js::range(0., 9.) {
        p.fill_rect(w * (0.03 + i * 0.055), h * (0.8 - 0.05 * (i * 5. % 4.)), w * 0.045, h * 0.2);
    }
    p.set_fill_style(hex(0xf6c945));
    p.fill_rect(w * 0.53, 0., w * 0.47, h);
    p.set_fill_style(hex(0x8d4f10));
    p.fill_rect(w * 0.525, 0., w * 0.01, h);
    let brown = hex(0x4a2a0a);
    text(p, "강변의", w * 0.765, h * 0.24, h * 0.1, w * 0.4, brown, 700, Align::Center);
    text(p, "아침", w * 0.765, h * 0.42, h * 0.17, w * 0.42, hex(0x7d1f12), 800, Align::Center);
    text(p, "걸어서 5분", w * 0.765, h * 0.62, h * 0.075, w * 0.4, brown, 600, Align::Center);
    p.set_fill_style(hex(0xfff6d8));
    p.fill_rect(w * 0.58, h * 0.8, w * 0.37, h * 0.1);
    text(p, "한강공원 산책길", w * 0.765, h * 0.85, h * 0.05, w * 0.35, brown, 600, Align::Center);
}
pub fn gate_box(p: &Pen) {
    let (w, h) = (GATE_BOX.0 as f64, GATE_BOX.1 as f64);
    p.set_fill_style(hex(0xfffbe9));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(hex(0xe8b52e));
    p.fill_rect(0., h * 0.84, w, h * 0.16);
    text(p, "강변의 아침을 걷다", w / 2., h * 0.44, h * 0.5, w * 0.9, hex(0x3a2a12), 800, Align::Center);
}

/// Which side the expresses and the all-stop trains leave from. A slim strip
/// in the first phase (photos 26546, 26553), a tall band later (39124, 2955).
fn grade(p: &Pen, w: f64, h: f64, hand: f64, slim: bool) {
    let half = w / 2.;
    p.set_fill_style(hex(if slim { 0xece9e4 } else { 0xa9aba8 }));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(hex(0xc8202f));
    p.fill_rect(if hand < 0. { 0. } else { half }, 0., half, h);
    for fast in [true, false] {
        let side = if fast { hand } else { -hand };
        let color = if fast { WHITE } else { INK };
        let angle = if side > 0. { 0. } else { js::PI };
        let at = |u: f64| half + side * u * half;
        let name = if fast { "급행" } else { "일반" };
        if slim {
            text(p, name, at(0.2), h * 0.52, h * 0.62, half * 0.34, color, 700, Align::Center);
            text(p, if fast { "Express" } else { "All Stop" }, at(0.52), h * 0.32, h * 0.3, half * 0.28, color, 600, Align::Center);
            text(p, if fast { "急行" } else { "一般" }, at(0.52), h * 0.72, h * 0.26, half * 0.28, color, 600, Align::Center);
            arrow(p, at(0.8), h * 0.52, angle, h * 0.3, color);
        } else {
            arrow(p, at(0.66), h * 0.25, angle, h * 0.14, color);
            text(p, name, at(0.52), h * 0.62, h * 0.24, half * 0.6, color, 700, Align::Center);
            let foreign = if fast { "急行  Express" } else { "All Stop  一般" };
            text(p, foreign, at(0.48), h * 0.84, h * 0.11, half * 0.72, color, 600, Align::Center);
        }
    }
}

pub fn nine_signs(c: &Course, st: &Platform, stops: &[Stop], links: &[Arc<Line>], make: Make) -> NineSigns {
    let s = &st.stop;
    let phase1 = address(&s.code) <= 925.;
    let split = matches!(&*s.code, "905" | "907" | "920");
    let express = c.line.code == "K9X" && fast(s);
    let sorted: Vec<Stop> = stops.iter().filter(|stop| (901. ..=938.).contains(&address(&stop.code))).cloned().collect();
    let rapid = sorted.iter().filter(|stop| fast(stop)).cloned().collect();
    let nine = &Arc::new(Nine { s: s.clone(), phase1, split, sorted, rapid, links: links.to_vec() });
    let (dir, face) = (c.dir, c.layout_sign(st.d));
    // Gimpo has an airport railway face across the island. Its Line 9
    // wall is on the left at B3 and the right at B4.
    let orientation = if s.code == "902" {
        c.door_side(st)
    } else if split && !express {
        -face
    } else {
        face
    };
    let name = nine.board(make, "name", dir, orientation, express);
    let opposite = nine.board(make, "reverse", -dir, orientation, express);
    let toward = c.door_side(st);
    let header = nine.strip(make, "header", dir, toward, express);
    let far_header = nine.strip(make, "farHeader", -dir, toward, express);
    let active = nine.guide(make, "platform", dir, express);
    let far_platform = nine.guide(make, "farPlatform", -dir, express);
    let n = nine.clone();
    let out = make("exit", 1440, if s.code == "907" { 160 } else { 256 }, 1.12, Box::new(move |p| exit(p, &n.s, &n.links)));
    let n = nine.clone();
    let pole = make(
        "column",
        384,
        512,
        BRIGHTNESS,
        Box::new(move |p| {
            let (s, phase1) = (&n.s, n.phase1);
            let col = if phase1 { INK } else { WHITE };
            p.set_fill_style(if phase1 { hex(0xece9e4) } else { hex(0x373735) });
            p.fill_rect(0., 0., 384., 512.);
            if phase1 {
                text(p, &s.code, 192., 92., 64., 201., col, 500, Align::Center);
            } else {
                badge(p, 192., 99., 77., &s.code);
            }
            text(p, &s.name, 192., 251., 96., 337., col, 600, Align::Center);
            text(p, &s.en, 192., 349., 42., 343., col, 500, Align::Center);
            text(p, reading(s), 192., 411., 29., 344., col, 500, Align::Center);
        }),
    );
    let mut late = |id: &'static str, dir: Dir| {
        let n = nine.clone();
        let paint = move |p: &Pen| screens(p, if dir > 0. { n.sorted.last() } else { n.sorted.first() }.unwrap());
        (!phase1).then(|| make(id, 768, 192, 1.25, Box::new(paint)))
    };
    let screen = late("screen", dir);
    let far_screen = late("farScreen", -dir);
    let grades = matches!(&*s.code, "920" | "925" | "938").then(|| {
        let (w, h) = if phase1 { (1088, 128) } else { (1024, 512) };
        [("gradeLeft", -1.), ("gradeRight", 1.)]
            .map(|(id, hand)| make(id, w, h, BRIGHTNESS, Box::new(move |p| grade(p, w as f64, h as f64, hand, phase1))))
    });
    let base = NineSigns {
        name,
        opposite,
        header,
        far_header,
        platform: active,
        far_platform,
        exit: out,
        pole,
        screen,
        far_screen,
        grades,
        islands: None,
    };
    if !split {
        return base;
    }
    let other = nine.board(make, "other", dir, -orientation, !express);
    let far_other = nine.board(make, "farOther", -dir, -orientation, !express);
    let other_header = nine.strip(make, "otherHeader", dir, -toward, !express);
    let far_other_header = nine.strip(make, "farOtherHeader", -dir, -toward, !express);
    let other_platform = nine.guide(make, "otherPlatform", dir, !express);
    let far_other_platform = nine.guide(make, "farOtherPlatform", -dir, !express);
    let mut band = |x: bool| {
        make(
            if x { "expressBand" } else { "localBand" },
            500,
            100,
            BRIGHTNESS,
            Box::new(move |p| {
                p.set_fill_style(if x { hex(0xbf1e2b) } else { hex(0x444746) });
                p.fill_rect(0., 0., 500., 100.);
                text(p, if x { "급행" } else { "일반" }, 98., 51., 74., 165., WHITE, 600, Align::Center);
                text(p, if x { "Express" } else { "Local" }, 291., 32., 35., 171., WHITE, 600, Align::Center);
                text(p, if x { "急行" } else { "普通" }, 291., 73., 30., 163., WHITE, 600, Align::Center);
            }),
        )
    };
    let (local_band, express_band) = (band(false), band(true));
    // (local, express)
    let order = |own: SignKey, other: SignKey| if express { (other, own) } else { (own, other) };
    let (local_name, express_name) = order(name, other);
    let (far_local_name, far_express_name) = order(opposite, far_other);
    let (local_header, express_header) = order(header, other_header);
    let (far_local_header, far_express_header) = order(far_header, far_other_header);
    let (local_platform, express_platform) = order(active, other_platform);
    let (far_local_platform, far_express_platform) = order(far_platform, far_other_platform);
    let islands = IslandSigns {
        local_name,
        express_name,
        far_local_name,
        far_express_name,
        local_header,
        express_header,
        far_local_header,
        far_express_header,
        local_platform,
        express_platform,
        far_local_platform,
        far_express_platform,
        local_band,
        express_band,
    };
    NineSigns { islands: Some(islands), ..base }
}
