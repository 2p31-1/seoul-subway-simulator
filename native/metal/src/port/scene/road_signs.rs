//! `src/scene/road-signs.ts`.
use crate::canvas::{css, Align, Baseline, Font, Outline, Pen, Stack};
use crate::js;

// Projected station positions from native/assets/data/seoul.json in the same
// east/south metre grid as seoul-streets.bin. Limit the suggested destination
// to stations adjoining this named road. These are scenery, not a survey of
// the individual sign faces or a routing graph.
type Landmark = (&'static str, f64, f64);
const CORRIDORS: &[(&str, &[Landmark])] = &[
    ("한강대로", &[("숙대입구", -535., 2315.), ("삼각지", -448., 3502.), ("신용산", -899., 4091.)]),
    ("노량진로", &[("노량진", -3194., 5813.), ("노들", -2159., 5886.)]),
    (
        "평화로",
        &[
            ("보산", 7003., -38638.),
            ("양주", 5901., -23101.),
            ("녹양", 5687., -21465.),
            ("회룡", 6123., -17526.),
            ("망월사", 6134., -16017.),
        ],
    ),
    ("왕산로", &[("신설동", 4111., -1109.), ("제기동", 5015., -1364.), ("청량리", 5913., -1564.)]),
    (
        "종로",
        &[("종각", 458., -462.), ("종로3가", 1245., -490.), ("종로5가", 2133., -553.), ("동대문", 2922., -641.), ("동묘앞", 3460., -826.)],
    ),
    ("아차산로", &[("뚝섬", 6135., 2083.), ("성수", 6904., 2379.), ("건대입구", 8063., 2839.)]),
    (
        "올림픽로",
        &[
            ("잠실새내", 9503., 6038.),
            ("잠실", 10810., 5849.),
            ("몽촌토성", 11905., 5382.),
            ("천호", 12838., 3100.),
            ("암사", 13210., 1794.),
        ],
    ),
    ("테헤란로", &[("강남", 4385., 7556.), ("역삼", 5207., 7236.), ("선릉", 6268., 6830.), ("삼성", 7528., 6343.)]),
    ("강남대로", &[("신사", 3681., 5532.), ("논현", 3844., 6092.), ("신논현", 4125., 6817.), ("강남", 4385., 7556.)]),
    ("당산로", &[("당산", -6658., 3455.), ("영등포구청", -7199., 4516.), ("문래", -7349., 5283.)]),
    (
        "중앙로",
        &[
            ("대화", -20379., -12228.),
            ("주엽", -19162., -11559.),
            ("정발산", -18099., -10403.),
            ("마두", -17701., -9546.),
            ("백석", -16799., -8556.),
        ],
    ),
    (
        "통일로",
        &[
            ("연신내", -5049., -5934.),
            ("불광", -4205., -4873.),
            ("녹번", -3735., -3880.),
            ("홍제", -2986., -2519.),
            ("독립문", -1781., -947.),
        ],
    ),
    ("상계로", &[("불암산", 8935., -11570.), ("상계", 8435., -10511.), ("노원", 7553., -10029.)]),
    ("도봉로", &[("쌍문", 5001., -9147.), ("수유", 4218., -7989.), ("미아", 4253., -6719.), ("미아사거리", 4606., -5235.)]),
    (
        "공항대로",
        &[("송정", -14675., 525.), ("마곡", -13548., 638.), ("발산", -12421., 839.), ("등촌", -10025., 1641.), ("염창", -9066., 2105.)],
    ),
    (
        "천호대로",
        &[
            ("신설동", 4189., -948.),
            ("용두", 5321., -886.),
            ("답십리", 6602., -91.),
            ("장한평", 7655., 501.),
            ("군자", 8977., 983.),
            ("아차산", 9883., 1588.),
            ("광나루", 11095., 2297.),
        ],
    ),
    ("마포대로", &[("마포", -2831., 2928.), ("공덕", -2404., 2480.), ("애오개", -1883., 1394.)]),
    ("화랑로", &[("상월곡", 6210., -4464.), ("돌곶이", 6937., -4945.), ("태릉입구", 8532., -5688.)]),
    (
        "동일로",
        &[
            ("수락산", 6836., -12416.),
            ("마들", 7039., -11046.),
            ("노원", 7297., -9812.),
            ("중계", 7591., -8827.),
            ("하계", 7976., -7767.),
            ("태릉입구", 8604., -5835.),
        ],
    ),
    ("능동로", &[("군자", 8976., 975.), ("어린이대공원", 8522., 2040.), ("건대입구", 8232., 2775.)]),
    (
        "송파대로",
        &[("잠실", 11096., 5738.), ("송파", 11870., 7366.), ("가락시장", 12391., 8080.), ("문정", 12775., 8895.), ("장지", 13089., 9667.)],
    ),
    ("헌릉로", &[("복정", 13148., 10555.), ("남위례", 14253., 11458.)]),
    ("산성대로", &[("남한산성입구", 16074., 12700.), ("신흥", 14996., 13874.), ("수진", 14381., 14269.)]),
    ("경원대로", &[("선학", -24664., 15411.), ("신연수", -25118., 16427.), ("원인재", -25630., 17035.), ("동막", -26884., 18607.)]),
];

pub fn road_destination(road: &str, x: f64, z: f64, yaw: f64) -> String {
    let Some((_, list)) = CORRIDORS.iter().find(|c| c.0 == road) else { return String::new() };
    let (dx, dz) = (js::sin(yaw), js::cos(yaw));
    let (mut best, mut destination) = (1650., String::new());
    for &(name, u, v) in *list {
        let ahead = (u - x) * dx + (v - z) * dz;
        let offset = js::abs((u - x) * dz - (v - z) * dx);
        if ahead < 64. || ahead >= best || offset > js::min(143., 36. + ahead * 0.15) {
            continue;
        }
        best = ahead;
        destination = format!("{name}역");
    }
    destination
}

const NAMES: Stack = &["Seoul", "Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans KR", "sans-serif"];
/// 앞 교차로에서 만나는 길의 도로명표지. 왼쪽과 오른쪽 길의 이름과 로마자, 곧장 가면 나오는 역.
pub fn junction_sign([left, right]: [(&str, &str); 2], ahead: &str) -> Option<String> {
    let any = !left.0.is_empty() || !right.0.is_empty();
    any.then(|| format!("junction|{}|{}|{}|{}|{ahead}", left.0, left.1, right.0, right.1))
}
/// 도로명판. 도로표지의 한길체 대신 앱의 글꼴을 쓴다. 규격의 기초번호는 자료가 없어 적지 않고,
/// 앞으로 이어지는 길임을 나타내는 화살표만 그린다. `aspect`는 높이 100에 대한 폭이다.
fn draw_plate(c: &Pen, name: &str, latin: &str, aspect: f64) {
    let w = 0.64 * aspect;
    c.scale(256. / w, 1.);
    rounded(c, "#f7f9f6", [0., 0., w, 64.], 7.);
    rounded(c, "#17347c", [3.6, 3.6, w - 7.2, 56.8], 4.5);
    c.set_fill_style(css("#f7f9f6"));
    let (x, room) = ((w - 24.) / 2. + 2., w - 38.);
    let line = |s: &str, y: f64, h: f64| {
        c.set_font(Font::new(NAMES, 700, h));
        c.fill_text(s, x, y, room);
    };
    if latin.is_empty() {
        line(name, 33., 33.);
    } else {
        line(name, 22., 29.);
        line(latin, 47., 19.);
    }
    c.translate(w - 18., 32.);
    c.fill_path(&Outline::svg("M-2 15V-6L-7.5 0V-6L0 -14L7.5 -6V0L2 -6V15Z"));
}
/// 도로표지규칙 별표 4의 440-2. 파란 바탕에 가로지르는 길, 위의 초록 띠에 곧장 가는 방향.
fn draw_junction(c: &Pen, [left, right]: [(&str, &str); 2], ahead: &str) {
    // 450×140 cm를 폭 205.7, 높이 64로 그린다.
    let w = 64. * 4.5 / 1.4;
    c.scale(256. / w, 1.);
    rounded(c, "#f7f9f6", [0., 0., w, 64.], 6.);
    let top = if ahead.is_empty() { 1.6 } else { 20.8 };
    if !ahead.is_empty() {
        rounded(c, "#0b7a2f", [1.6, 1.6, w - 3.2, 18.], 4.);
        c.set_fill_style(css("#f7f9f6"));
        c.set_font(Font::new(NAMES, 700, 14.));
        c.fill_text(ahead, w / 2. + 7., 11., 110.);
        c.save();
        c.translate(w / 2. - 8. - ahead.chars().count() as f64 * 6.6, 10.6);
        c.scale(0.5, 0.5);
        c.fill_path(&Outline::svg("M-2.6 13V-4L-8 1V-6L0 -14L8 -6V1L2.6 -4V13Z"));
        c.restore();
    }
    rounded(c, "#1740b8", [1.6, top, w - 3.2, 62.4 - top], 4.);
    c.set_fill_style(css("#f7f9f6"));
    let middle = (top + 62.4) / 2.;
    let half = (62.4 - top) / 2.;
    let write = |(name, latin): (&str, &str), x: f64, room: f64, size: f64| {
        let lift = if latin.is_empty() { 0. } else { half * 0.34 };
        c.set_font(Font::new(NAMES, 700, half * 0.92 * size));
        c.fill_text(name, x, middle - lift, room);
        if !latin.is_empty() {
            c.set_font(Font::new(NAMES, 700, half * 0.56 * size));
            c.fill_text(latin, x, middle + half * 0.5, room);
        }
    };
    let chevron = |x: f64, way: f64| {
        c.save();
        c.translate(x, middle);
        c.scale(way, 1.);
        c.fill_path(&Outline::svg("M8 -13L-7 0L8 13V7L1.5 0L8 -7Z"));
        c.restore();
    };
    if !left.0.is_empty() {
        chevron(15., 1.);
    }
    if !right.0.is_empty() {
        chevron(w - 15., -1.);
    }
    if left.0 == right.0 || left.0.is_empty() || right.0.is_empty() {
        write(if left.0.is_empty() { right } else { left }, w / 2., w - 58., 1.);
    } else {
        write(left, w * 0.315, w * 0.34, 0.72);
        write(right, w * 0.685, w * 0.34, 0.72);
        c.set_fill_style(css("#f7f9f6"));
        c.fill_rect(w / 2. - 0.7, top, 1.4, 62.4 - top);
    }
}
fn rounded(c: &Pen, color: &str, [x, y, w, h]: [f64; 4], r: f64) {
    c.set_fill_style(css(color));
    c.begin_path();
    c.round_rect(x, y, w, h, r);
    c.fill();
}
/// Blue road-name plate and green destination strip, as at Mugyo-ro.
/// https://commons.wikimedia.org/wiki/File:Seoul_CBD_near_Mugyoro_and_Cheonggyecheonro.jpg
/// https://www.juso.go.kr/introduction/RoadAddress?section=section_04
pub fn draw_road_sign(c: &Pen, key: &str) {
    let mut parts = key.split('|');
    let mut part = || parts.next().unwrap_or("");
    let (kind, name, latin, destination) = (part(), part(), part(), part());
    let white = "#fcfffa";
    let text = |c: &Pen, s: &str, x: f64, y: f64, h: f64, w: f64| {
        c.set_font(Font::new(NAMES, 700, h));
        c.fill_text(s, x, y, w);
    };
    c.clear_rect(0., 0., 256., 64.);
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    if kind == "plate" {
        return draw_plate(c, name, latin, destination.parse().unwrap_or(260.));
    }
    if kind == "junction" {
        return draw_junction(c, [(name, latin), (destination, part())], part());
    }
    if kind == "speed" {
        c.scale(4., 1.);
        for (r, color) in [(30.5, "#cc211b"), (24.2, white)] {
            c.set_fill_style(css(color));
            c.begin_path();
            c.arc(32., 32., r, 0., 2. * js::PI);
            c.fill();
        }
        c.set_fill_style(css("#131922"));
        text(c, name, 32., 33., 33., 43.);
        return;
    }
    let overhead = kind == "overhead";
    let guide = overhead && !destination.is_empty();
    c.set_fill_style(css("#16429a"));
    c.fill_rect(0., 0., 256., 64.);
    if guide {
        c.set_fill_style(css("#006746"));
        c.fill_rect(0., 0., 256., 23.);
        c.set_fill_style(css(white));
        c.fill_rect(0., 22., 256., 1.6);
        text(c, destination, 135., 14., 16., 177.);
    }
    c.set_stroke_style(css(white));
    c.set_line_width(2.);
    c.begin_path();
    c.round_rect(8., 3., 240., 58., 5.);
    c.stroke();
    c.set_fill_style(css(white));
    if overhead {
        c.save();
        c.translate(30., if guide { 13. } else { 32. });
        c.scale(if guide { 0.55 } else { 1. }, if guide { 0.41 } else { 1. });
        c.fill_path(&Outline::svg("M-4 19V-5L-15 6V-3L0 -19L15 -3V6L4 -5V19Z"));
        c.restore();
    } else {
        c.fill_path(&Outline::svg("M12 32L26 11H34L21 32L34 53H26Z M244 32L230 11H222L235 32L222 53H230Z"));
    }
    let x = if overhead && !guide { 144. } else { 128. };
    let latin_name = !latin.is_empty();
    let size = if guide {
        if latin_name {
            36.
        } else {
            44.
        }
    } else if latin_name {
        23.
    } else {
        33.
    };
    text(c, name, x, size, if guide { 21. } else { 31. }, 185.);
    if latin_name {
        text(c, latin, x, if guide { 52. } else { 48. }, if guide { 14. } else { 18. }, 184.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvases_equal_the_web() {
        let web = seoul_canvas::trace::Web::run("road-signs");
        for key in web.names() {
            web.check(key, |c, _, _| draw_road_sign(c, key));
        }
    }
}
