//! What still differed from the photographs at the Airport Railroad stations
//! from Cheongna International City to Incheon Airport Terminal 2: name plates
//! round the columns, numbers of the platforms, lit pictures and telephones on
//! the platforms, machines and shops along the walls of two ticket halls, exit 2
//! of Yeongjong beyond the expressway, and the white arches with glass barrels over the exits of the Cargo Terminal.
//! Colours and kinds of things are read off the photographs named at each
//! piece. Where a piece stands and how large it is are estimates. The words
//! and pictures are our own.
use super::arex_city_sites::Deck;
use super::arex_hall_parts::{ground, mass, panel, pillar as column, title};
use super::arex_parts::{Shed, across, along};
use super::canopies::vendors;
use super::exit_form::{Site, TINTED};
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::k9_survey::stand;
use super::line2_halls::Upper;
use crate::canvas::{Pen, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{arrow, rect, write};
use crate::scene::korean_signs::airport_mark;
use crate::scene::exit_shape::prism;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::subway_entrances::Entrance;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Ke"
}
fn disc(p: &Pen, [x, y]: [f64; 2], r: f64, color: &str) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}
/// A plain front view of a train in a blue round.
fn train(p: &Pen, [x, y]: [f64; 2], r: f64) {
    disc(p, [x, y], r, "#2f9ad8");
    rect(p, "#fff", x - r * 0.42, y - r * 0.55, r * 0.84, r * 0.9);
    rect(p, "#2f9ad8", x - r * 0.3, y - r * 0.4, r * 0.6, r * 0.32);
    rect(p, "#fff", x - r * 0.56, y + r * 0.5, r * 1.12, r * 0.1);
}
/// A square plate read from both ends of the platform.
fn cross_plate(b: &Batch, key: Mat, [d, x, y]: [f64; 3], [wide, high]: [f64; 2], back: u32) {
    b.box_(Mat::PAINT, d, x, y, wide + 0.03, high + 0.03, 0.07, back);
    for o in [-1., 1.] {
        b.face(key, d + o * (0.041 + b.print_gap(d)), x, y, wide, high, if o > 0. { PI } else { 0. }, WHITE, 0.);
    }
}
/// The black dice with the number of a platform (6801, 7976, 24756, 44808).
fn number(b: &Batch, n: i32, at: [f64; 3]) {
    let key = print(b, &format!("Airport line platform {n}"), 128., 128., 1.05, |p| {
        rect(p, "#1b1c1f", 0., 0., 128., 128.);
        write(p, &n.to_string(), 64., 68., 96., 100., "#f5f5f2", 700);
    });
    cross_plate(b, key, at, [0.4, 0.4], 0x1b1c1f);
}
/// The red sign of the emergency telephone (3064, 18826, 24756, 24890).
fn red_phone(b: &Batch, at: [f64; 3]) {
    let key = print(b, "Airport line emergency telephone", 256., 288., 1.1, |p| {
        rect(p, "#c42a24", 0., 0., 256., 288.);
        p.save();
        p.translate(128., 108.);
        p.rotate(-0.7);
        rect(p, "#fff", -78., -14., 156., 26.);
        rect(p, "#fff", -88., -14., 44., 58.);
        rect(p, "#fff", 44., -14., 44., 58.);
        p.restore();
        write(p, "비상전화", 128., 244., 48., 220., "#fff", 700);
    });
    cross_plate(b, key, at, [0.48, 0.54], 0xa3221d);
}

// Cheongna International City.

/// The plate bent round a column at `d`, `x`, on the face towards the middle of
/// the platform `m`. It names the trains behind the reader, whose way is to the
/// left on either row (986, 3312, 23511, 46914). The addition to the name of
/// the station is left out, it is that of a company.
pub fn cheongna_plate(s: &Shed, d: f64, x: f64, m: f64) {
    let &Shed { b, f, .. } = s;
    const R: f64 = 0.18;
    const HIGH: f64 = 0.64;
    // The played track lies at 0, on the side of the airport if it goes there.
    let near = x * m < 0. || js::abs(x) < js::abs(m);
    let beside_airport = near == (b.course.dir > 0.);
    let (stop, en, end, last) =
        if beside_airport { ("검암", "Geomam", "서울역", "Seoul Station") } else { ("영종", "Yeongjong", "인천국제공항", "Incheon Int'l Airport") };
    let tall = js::round(256. * HIGH / ((R + 0.012) * WRAP_ANGLE));
    let key = print(b, &format!("Cheongna pole {stop}"), 256., tall, 1., |p| {
        let k = tall / 500.;
        rect(p, "#2c2826", 0., 0., 256., tall);
        train(p, [128., 62. * k], 40.);
        write(p, "청라국제도시", 128., 142. * k, 42., 236., "#fff", 700);
        write(p, "Cheongna Int'l City", 128., 184. * k, 24., 226., "#fff", 500);
        write(p, "靑羅國際都市", 128., 222. * k, 22., 200., "#fff", 500);
        write(p, "青罗国际城", 128., 250. * k, 22., 200., "#fff", 500);
        rect(p, "#fff", 22., 280. * k, 212., 3.);
        arrow(p, 62., 338. * k, 28., -PI / 2., "#fff");
        write(p, stop, 160., 330. * k, 38., 120., "#fff", 700);
        write(p, en, 160., 366. * k, 20., 120., "#fff", 500);
        write(p, end, 128., 422. * k, 34., 220., "#fff", 700);
        write(p, last, 128., 458. * k, 20., 220., "#fff", 500);
    });
    let yaw = if m > x { HALF } else { -HALF };
    b.wrap(key, d, x, f + 1.6, R + 0.012, HIGH, yaw, WHITE);
}

// Yeongjong.

/// Beside column `i` of the island with its middle at `m`. No plates hang on the
/// columns themselves (6705, 6800, 6801, 6804, 6805, 30612).
pub fn yeongjong_post(s: &Shed, m: f64, d: f64, i: f64) {
    let &Shed { b, st, f, gap, z, .. } = s;
    let middle = gap / 2.;
    // 1 and 3 for the airport, 2 and 4 for Seoul, the lower ones on the tracks
    // in the middle (6801, 44808).
    if i % 4. == 1. {
        let airport = (m < middle) == (b.course.dir > 0.);
        for o in [-1., 1.] {
            let inner = (middle - m) * o > 0.;
            let n = (if airport { 1 } else { 2 }) + (if inner { 0 } else { 2 });
            number(b, n, [d - 0.02, m + o * 0.44, f + 3.3]);
        }
    }
    // A long lit picture over a dark foot, with a basket at its end (6705, 6800,
    // 6801).
    let at = d + 2.35;
    if i % 6. != 3. || js::abs(at - st.d) < 15. || at + 2.2 > z {
        return;
    }
    const LONG: f64 = 2.7;
    const HIGH: f64 = 1.3;
    let key = print(b, "Yeongjong lit picture", 1024., 493., 1.12, |p| {
        rect(p, "#dff1f6", 0., 0., 1024., 493.);
        rect(p, "#bfe3ec", 0., 300., 1024., 193.);
        rect(p, "#8fc4cf", 0., 400., 1024., 93.);
        write(p, "바다를 건너는 기차", 512., 170., 82., 800., "#2f6f86", 700);
        write(p, "공항철도", 512., 270., 46., 400., "#3f8296", 500);
        for x in [341., 683.] {
            rect(p, "#8c9599", x - 3., 0., 6., 493.);
        }
    });
    b.box_(Mat::PAINT, at, m, f + 1.1, 0.3, 2.2, LONG + 0.12, 0x25282b);
    for k in js::range(0., 5.) {
        b.box_(Mat::STEEL, at, m, f + 0.12 + k * 0.13, 0.32, 0.03, LONG + 0.1, 0x4a4e51);
    }
    for o in [-1., 1.] {
        b.face(key, at, m + o * (0.156 + b.print_gap(at)), f + 1.47, LONG, HIGH, o * HALF, WHITE, 0.);
    }
    super::arex_city_sites::basket(b, at + LONG / 2. + 0.4, m, f);
}

/// Exit 2 beyond the expressway: a box in sea green with the name on a trunk of
/// concrete, a gallery to a landing and stairs that come down in front of both
/// (44518, 44520, 44521, 44522). Seen from outside the landing lies on the left.
pub fn yeongjong_far_exit(s: &Shed, floor: f64, top: f64) {
    const GREEN: u32 = 0x83aaa7;
    const DARK: u32 = 0x3f565b;
    let foot = ground(s, 31., -73.);
    // `q` and height from one end of a passage to the other.
    let passage = |[q0, q1]: [f64; 2], [t, y]: [f64; 2], [u, v]: [f64; 2]| {
        for q in [q0, q1] {
            let k = if q == q0 { -0.03 } else { 0.03 };
            let band = |q: f64, low: f64, high: f64, color: u32| {
                panel(s, Mat::BASE, [t, q, y + low], [u, q, v + low], [u, q, v + high], [t, q, y + high], color);
            };
            band(q, -0.5, 3.1, GREEN);
            band(q + k, 1.1, 2.1, DARK);
            band(q + k, 2.25, 2.45, 0xb9b3a4);
            let n = js::max(1., js::round((u - t) / 1.7));
            for i in js::range_to(0., n) {
                let e = i / n;
                mass(s, Mat::PAINT, t + (u - t) * e, q + k * 1.6, y + (v - y) * e + 1.6, 0.06, 1.05, 0.08, 0xc9c2b2);
            }
        }
        for (h, color) in [(-0.5, 0x8fa89a), (0., 0x9a9c98), (3.0, 0xdededa), (3.1, 0x7b8387)] {
            panel(s, Mat::BASE, [t, q0, y + h], [u, q0, v + h], [u, q1, v + h], [t, q1, y + h], color);
        }
    };
    let low = floor - 1.2;
    // The box, wider than its trunk.
    let (from, to) = (floor - 0.7, top + 1.5);
    mass(s, Mat::BASE, 30.6, -73.5, (from + to) / 2., 6.8, to - from, 7.4, GREEN);
    for h in [1.3, 2.2, 3.1] {
        mass(s, Mat::BASE, 30.6, -73.5, floor + h, 6.86, 0.74, 7.1, DARK);
        mass(s, Mat::PAINT, 30.6, -73.5, floor + h + 0.42, 6.9, 0.07, 7.44, 0xc9c2b2);
    }
    title(s, 30.6, -76.94, top + 0.85, 5., -1.);
    mass(s, Mat::CEMENT, 31.8, -72.8, (foot - 0.4 + from) / 2., 4.4, from - foot + 0.4, 4., 0xb5aa9c);
    passage([-73.8, -70.6], [34.3, floor], [45., low]);
    passage([-80.4, -70.6], [45., low], [48.6, low]);
    for t in [45., 48.6] {
        panel(s, Mat::BASE, [t, -80.4, low - 0.5], [t, if t < 46. { -77.2 } else { -70.6 }, low - 0.5], [t, if t < 46. { -77.2 } else { -70.6 }, low + 3.1], [t, -80.4, low + 3.1], GREEN);
    }
    let end = ground(s, 25., -78.8) + 0.1;
    passage([-80.4, -77.2], [26., end], [45., low]);
    for (t, q, h) in [(46.8, -79., low), (46.8, -72., low), (39.5, -78.8, end + (low - end) * 0.71), (39.5, -72.2, floor - 0.6)] {
        column(s, Mat::PAINT, t, q, ground(s, t, q) - 0.4, h - 0.5, 0.28, 0x93b79a);
    }
    // The pillar with the name before the foot of the stairs (44514, 44518, 44522).
    let (t, q) = (22.6, -81.2);
    let y = ground(s, t, q);
    let key = print(s.b, "Yeongjong exit pillar", 128., 760., 0.92, |p| {
        rect(p, "#2b2c2f", 0., 0., 128., 760.);
        rect(p, "#d9952a", 28., 22., 72., 72.);
        rect(p, "#2b2c2f", 46., 38., 36., 38.);
        rect(p, "#d9952a", 51., 44., 26., 14.);
        write(p, "공항철도", 64., 118., 22., 110., "#fff", 700);
        disc(p, [64., 206.], 40., "#4aa3d8");
        write(p, "A072", 64., 208., 28., 74., "#fff", 700);
        write(p, "영", 64., 322., 84., 100., "#f5f4ee", 700);
        write(p, "종", 64., 436., 84., 100., "#f5f4ee", 700);
        write(p, "Yeongjong", 64., 536., 23., 116., "#f5f4ee", 500);
        write(p, "永宗", 64., 574., 23., 90., "#f5f4ee", 500);
        rect(p, "#d9952a", 28., 640., 50., 50.);
        write(p, "2", 53., 667., 44., 40., "#26282b", 700);
    });
    let (d, x) = (along(s, t), across(s, q));
    s.b.box_(Mat::PAINT, d, x, y + 2.3, 0.5, 4.6, 0.5, 0x2f3033);
    s.b.box_(key, d, x, y + 3.05, 0.515, 3., 0.515, WHITE);
}

// Unseo.

/// Bay `i` of a side platform, `k` points from the track at `edge` to the wall.
pub fn unseo_bay(b: &Batch, i: f64, d: f64, edge: f64, wall: f64, k: f64, f: f64) {
    if !ours(b) {
        return;
    }
    // Before the fluted band over the doors: 7973, 7976, 24756. The number of
    // the other platform is an estimate.
    if i % 4. == 0. {
        let x = edge + k * 0.62;
        number(b, if (k < 0.) == (b.course.dir > 0.) { 1 } else { 2 }, [d, x, f + 3.24]);
        b.box_(Mat::STEEL, d, x, f + 3.54, 0.03, 0.2, 0.03, 0x33383c);
    }
    // 24756.
    if i % 8. == 6. {
        let x = wall - k * 0.44;
        b.box_(Mat::PAINT, d + 0.5, x, f + 1.5, 0.05, 3., 0.05, 0xc5cacc);
        red_phone(b, [d + 0.5, x - k * 0.3, f + 2.75]);
        b.box_(Mat::RUBBER, d + 0.5, x - k * 0.08, f + 1.45, 0.12, 0.42, 0.22, 0x2a2d30);
    }
}

// The platforms below the ground.

/// Called after the fittings of the platform in fitout.rs.
pub fn platform(b: &Batch, st: &Platform, deck: &Deck, aprons: &[Apron]) {
    if !ours(b) {
        return;
    }
    let f = deck.floor;
    let [a, z] = deck.ends;
    let well = |d: f64, margin: f64| deck.flights.iter().any(|&[q, e, l]| (d - q) * e > -margin && (d - q) * e < l + margin);
    let marks = |pitch: f64, offset: f64| {
        let from = st.d + offset;
        js::upto(from + js::ceil((a + 0.4 - from) / pitch) * pitch, z - 0.4, pitch).enumerate().collect::<Vec<_>>()
    };
    for &Apron { left, right, fence } in aprons {
        match &*st.stop.code {
            // Over the small sign that fitout.rs hangs on the wall, a large one
            // that is read along the platform (3064, 18826, 24888, 24890).
            "A09" if fence != 0. => {
                let wall = if fence > 0. { right } else { left };
                for (_, d) in marks(16., 0.).into_iter().filter(|(i, d)| i % 2 == 0 && !well(*d, 1.4)) {
                    red_phone(b, [d + 1.2, wall - fence * 0.42, f + 2.62]);
                    b.box_(Mat::STEEL, d + 1.2, wall - fence * 0.09, f + 2.62, 0.18, 0.05, 0.05, 0x8d9295);
                }
            }
            // Between the columns of Terminal 1, whose places are those of
            // arex_underground.rs. Stone seats stand before the even ones.
            "A10" if fence == 0. => {
                let x = (left + right) / 2.;
                for (i, d) in marks(12., 6.).into_iter().filter(|(i, _)| i % 2 == 1) {
                    let at = d + 2.1;
                    if well(at, 2.2) || at + 2.6 > z {
                        continue;
                    }
                    if i % 4 == 1 {
                        // 24760, 28488.
                        lit_stand(b, at, x, f);
                    } else {
                        // 19220.
                        vendors(b, at + 0.62, x, f, if i % 8 == 3 { 1. } else { -1. }, &[0xe9ecee], false);
                        b.box_(Mat::PAINT, at + 1.12, x, f + 0.85, 0.7, 1.7, 0.86, 0x55585a);
                    }
                }
            }
            _ => {}
        }
    }
}
/// The tubes across the platform of Terminal 2 are narrow (526).
pub fn slim_tubes(b: &Batch, code: &str) -> bool {
    ours(b) && code == "A11"
}
/// The dark sheets bent round the columns of the two terminals: the name, and the
/// next stop with an arrow to it (3818 and 2216). `o` is the side of the column.
/// The size is read against the shaft.
pub fn column_sheet(b: &Batch, code: &str, [d, x, f]: [f64; 3], r: f64, o: f64) -> bool {
    if !ours(b) || !matches!(code, "A10" | "A11") {
        return false;
    }
    // The other terminal lies on this side along the line.
    let ahead = if code == "A11" { -b.course.dir } else { b.course.dir };
    let to_right = ahead * o * b.layout_sign(d) > 0.;
    let [here, there] = if code == "A11" { ["2", "1"] } else { ["1", "2"] };
    let name = format!("Airport terminal {here} column {}", if to_right { "right" } else { "left" });
    let key = print(b, &name, 768., 560., 1., |p| {
        let line = |text: &str, x: f64, y: f64, size: f64, wide: f64, weight: u16| write(p, text, x, y, size, wide, "#f6f7f7", weight);
        rect(p, "#2b303a", 0., 0., 768., 560.);
        airport_mark(p, 116., 160., 78.);
        line(&format!("인천공항 {here}터미널"), 480., 92., 82., 500., 700);
        line(&format!("Incheon Int'l Airport Terminal {here}"), 480., 176., 46., 500., 600);
        line(&format!("仁川国際空港 {here}ターミナル · 仁川国际机场 {here}号航站楼"), 480., 236., 28., 500., 500);
        rect(p, "#f6f7f7", 32., 296., 704., 5.);
        let [mark, words] = if to_right { [660., 300.] } else { [108., 470.] };
        arrow(p, mark, 420., 62., if to_right { HALF } else { -HALF }, "#f6f7f7");
        // Trains from Terminal 2 run on to Seoul Station.
        let rows: &[[&str; 3]] = if there == "1" {
            &[["인천공항 1터미널", "Incheon Int'l Airport Terminal 1", "仁川国際空港 1ターミナル"], ["서울역", "Seoul Station", "ソウル駅 · 首尔站"]]
        } else {
            &[["인천공항 2터미널", "Incheon Int'l Airport Terminal 2", "仁川国際空港 2ターミナル"]]
        };
        for (i, [korean, english, other]) in rows.iter().enumerate() {
            let y = if rows.len() == 1 { 412. } else { 368. + 92. * i as f64 };
            line(korean, words - 110., y, 50., 270., 700);
            line(english, words + 140., y - 14., 25., 216., 500);
            line(other, words + 140., y + 16., 21., 216., 500);
        }
    });
    let q = r + 0.012;
    let tall = q * WRAP_ANGLE * 560. / 768.;
    b.wrap(Mat::BASE, d, x, f + 1.5, r + 0.006, tall + 0.02, o * HALF, 0x20242b);
    b.wrap(key, d, x, f + 1.5, q, tall, o * HALF, WHITE);
    true
}
/// Benches of narrow oak strips with bent steel loops, on pale legs, beside the
/// columns of Terminal 2 (526). Their length is an estimate.
pub fn slatted_seat(b: &Batch, code: &str) -> bool {
    ours(b) && code == "A11"
}
pub fn slatted(b: &Batch, [d, x, f]: [f64; 3]) {
    const LONG: f64 = 1.5;
    for o in [-1., 1.] {
        b.box_(Mat::PAINT, d + o * (LONG / 2. - 0.24), x, f + 0.2, 0.42, 0.4, 0.07, 0xa9a89f);
    }
    for i in 0..9 {
        let tone = [0xb58a5c, 0xc79f70, 0xa67a4e, 0xbd9466][i * 7 % 4];
        b.box_(Mat::PAINT, d, x - 0.22 + 0.055 * i as f64, f + 0.435, 0.053, 0.08, LONG, tone);
    }
    for o in [-1., 0., 1.] {
        let at = |t: f64, y: f64| b.coord(d + o * (LONG / 2. - 0.16), x + t, f + y);
        for [p, q] in [[at(-0.15, 0.47), at(-0.15, 0.58)], [at(-0.15, 0.58), at(0.15, 0.58)], [at(0.15, 0.58), at(0.15, 0.47)]] {
            b.rod(Mat::STEEL, p, q, 0.011, 0xc3c6c7, 0.);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.026, 0.9, LONG + 0.4, 0., WHITE, -HALF);
}
/// A bright picture on both faces of a dark case, seen along the platform.
fn lit_stand(b: &Batch, d: f64, x: f64, f: f64) {
    let key = print(b, "Terminal lit stand", 640., 760., 1.12, |p| {
        rect(p, "#1f2a44", 0., 0., 640., 760.);
        rect(p, "#5fb0dc", 24., 24., 592., 420.);
        rect(p, "#e9f4f8", 24., 330., 592., 114.);
        write(p, "반갑습니다", 320., 190., 96., 560., "#fff", 700);
        write(p, "Welcome", 320., 530., 84., 560., "#fff", 700);
        write(p, "광고 문의", 320., 660., 44., 400., "#b9c8e0", 500);
    });
    b.box_(Mat::PAINT, d, x, f + 1.02, 1.36, 2.04, 0.34, 0x24282d);
    for o in [-1., 1.] {
        b.face(key, d + o * (0.176 + b.print_gap(d)), x, f + 1.12, 1.26, 1.5, if o > 0. { PI } else { 0. }, WHITE, 0.);
    }
}

// Ticket halls.

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || !matches!(id, "A09" | "A11") {
        return;
    }
    let hall = upper.hall;
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    // The desk of own_halls.rs.
    room.reserve(Right, [4.5, 60.]);
    if id == "A09" {
        crescent(&Spot { b, y: hall.y, face: Right, at: (hall.gate + hall.z) / 2. - 0.3, line: hall.right });
        cargo(&mut room);
    } else {
        terminal(&mut room);
    }
}
fn shop(room: &mut Room, face: Face, near: f64, wide: f64, board: &str, text: &str, frame: u32) {
    if let Some(s) = room.slot(face, near, wide) {
        s.shop(wide, board, text, frame);
    }
}
fn cargo(room: &mut Room) {
    // 40830.
    stand(room, Left, -1.65, 0.82, |s| s.cabinet(0xb5b3ae, "#e8772e", "정산 · 충전"));
    // 40829.
    stand(room, Left, 1.6, 0.82, |s| s.cabinet(0x8f9396, "#3f7fc8", "보증금 환급"));
    // 40835.
    room.vending(Left, 13.2, &[0xe4e0d8, 0xa9242a]);
    // 24880, 24889.
    stand(room, Left, 16.2, 1.6, wall_picture);
    // 19753.
    shop(room, End, -1.3, 2.4, "#3a6ea5", "편의점", 0x9da3a6);
    // 18900.
    stand(room, End, 1.3, 2.5, grey_seats);
}
fn terminal(room: &mut Room) {
    // 27342.
    stand(room, Left, 1.6, 0.82, |s| s.cabinet(0x2b3b57, "#2f6fbf", "승차권 발매"));
    // 27343.
    stand(room, End, 0., 4.8, picture_band);
}
/// The blue half moon beside the information desk (19752, 30750, 40826).
fn crescent(s: &Spot) {
    const R: f64 = 1.28;
    const INNER: f64 = 1.12;
    const SHIFT: f64 = 0.72;
    const OUT: f64 = 0.34;
    const ROWS: f64 = 20.;
    let (u0, mid) = (-2.35, 1.4);
    let edge = |h: f64| js::sqrt(js::max(0., R * R - h * h));
    // The right side follows the hollow, near the horns the outer round.
    let hollow = |h: f64| {
        let round = edge(h);
        if js::abs(h) < INNER { js::max(-round, js::min(round, SHIFT - js::sqrt(INNER * INNER - h * h))) } else { round }
    };
    let at = |u: f64, h: f64, out: f64| s.point(u0 + u, mid + h, out);
    for i in js::range(0., ROWS) {
        let [h, g] = [i, i + 1.].map(|i| -R + 2. * R * i / ROWS);
        let (l, m, r, q) = (-edge(h), -edge(g), hollow(h), hollow(g));
        both(s.b, Mat::PAINT, [at(l, h, OUT), at(r, h, OUT), at(q, g, OUT), at(m, g, OUT)], 0x2583c0);
        both(s.b, Mat::PAINT, [at(l, h, 0.), at(l, h, OUT), at(m, g, OUT), at(m, g, 0.)], 0x1f6fa6);
        both(s.b, Mat::PAINT, [at(r, h, 0.), at(r, h, OUT), at(q, g, OUT), at(q, g, 0.)], 0x1f6fa6);
    }
    let title = print(s.b, "Cargo Terminal desk", 512., 176., 1.05, |p| {
        rect(p, "#2583c0", 0., 0., 512., 176.);
        write(p, "고객안내센터", 256., 62., 72., 490., "#fff", 700);
        write(p, "INFORMATION", 256., 134., 44., 440., "#fff", 700);
    });
    s.face(title, [u0 - 0.83, mid, OUT + 0.006], [0.72, 0.2475]);
}
fn wall_picture(s: &Spot) {
    let key = print(s.b, "Cargo Terminal lit picture", 640., 860., 1.1, |p| {
        rect(p, "#3a4f8f", 0., 0., 640., 860.);
        rect(p, "#c9628f", 0., 260., 640., 180.);
        rect(p, "#e9a57a", 0., 440., 640., 120.);
        rect(p, "#2b2f4a", 0., 560., 640., 300.);
        write(p, "하늘길 가는 길", 320., 150., 80., 560., "#fff", 700);
        write(p, "공항철도", 320., 720., 60., 400., "#f2e4d8", 500);
    });
    s.block(Mat::PAINT, [0., 1.22, 0.], [1.56, 2.06, 0.1], 0x9da3a6);
    s.face(key, [0., 1.22, 0.106], [1.46, 1.96]);
}
/// Pale metal seats on one beam (18900).
fn grey_seats(s: &Spot) {
    const PALE: u32 = 0xb9bcbf;
    s.block(Mat::STEEL, [0., 0.34, 0.4], [2.3, 0.06, 0.08], 0x8d9296);
    for i in 0..4 {
        let u = (f64::from(i) - 1.5) * 0.57;
        s.block(Mat::STEEL, [u, 0.42, 0.22], [0.53, 0.04, 0.46], PALE);
        let at = |k: f64, h: f64, out: f64| s.point(u + k * 0.265, h, out);
        both(s.b, Mat::STEEL, [at(-1., 0.44, 0.24), at(1., 0.44, 0.24), at(1., 0.9, 0.1), at(-1., 0.9, 0.1)], PALE);
    }
    for u in [-0.86, 0.86] {
        for out in [0.16, 0.68] {
            s.b.rod(Mat::STEEL, s.point(u, 0.34, 0.44), s.point(u, 0.02, out), 0.022, 0x8d9296, 0.05);
        }
    }
}
/// Screens in one row high on the wall (27343).
fn picture_band(s: &Spot) {
    let key = print(s.b, "Terminal picture band", 2048., 299., 1.12, |p| {
        for i in 0..6 {
            let l = f64::from(i) * 341.;
            rect(p, ["#dfeaf6", "#2f55a8"][i as usize % 2], l, 0., 342., 299.);
            let (ink, text) = if i % 2 == 0 { ("#2f55a8", "어서 오세요") } else { ("#fff", "Welcome") };
            write(p, text, l + 171., 154., 58., 300., ink, 700);
        }
    });
    s.block(Mat::PAINT, [0., 2.25, 0.], [4.76, 0.78, 0.12], 0x24282d);
    s.face(key, [0., 2.25, 0.126], [4.7, 0.686]);
}

// Exits of the Cargo Terminal.

/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && e.station == "공항화물청사"
}
/// A broad white arch before a barrel of sea-green glass on white ribs, between
/// two stones with the name (2569, 19754, 24882, 24883, 24884, 24886, 42750).
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    const N: f64 = 14.;
    const WHITE_RIM: u32 = 0xdedfdc;
    const FOOT: f64 = 0.72;
    let (front, back) = (-e.length / 2., e.length / 2.);
    // It keeps clear of whatever stands close beside the exit.
    let half = e.width / 2. + js::max(0., js::min(0.34, js::min(e.apron[0], e.apron[1]) - 0.05));
    let v0 = front - js::max(0., js::min(0.7, e.apron[2] - 0.4));
    let v1 = back + js::max(0., js::min(0.3, e.apron[3] - 0.1));
    // The round is flatter than a circle: `grow` moves it outwards.
    let at = |i: f64, grow: f64| {
        let t = PI * (1. - i / N);
        [(half + grow) * js::cos(t), FOOT + (2.5 + grow) * js::pow(js::sin(t), 0.8)]
    };
    let rib = |[from, to]: [f64; 2], thick: f64, color: u32| {
        for i in js::range(0., N) {
            let ring = |i: f64| {
                let ([ou, oh], [iu, ih]) = (at(i, 0.), at(i, -thick));
                [[ou, oh, from], [iu, ih, from], [iu, ih, to], [ou, oh, to]]
            };
            prism(b, s, Mat::PAINT, ring(i), ring(i + 1.), color);
        }
    };
    rib([v0, front + 0.3], 0.26, WHITE_RIM);
    rib([v1 - 0.4, v1], 0.26, WHITE_RIM);
    let rows = js::max(2., js::round((v1 - v0) / 1.1));
    for i in js::range(1., rows) {
        let v = front + 0.3 + (v1 - front - 0.7) * i / rows;
        rib([v - 0.05, v + 0.05], 0.12, 0xe6e7e4);
    }
    let point = s.point;
    for i in js::range(0., N) {
        let ([u, h], [w, g]) = (at(i, -0.05), at(i + 1., -0.05));
        let (p, q) = (front + 0.3, v1 - 0.4);
        both(b, TINTED, [point(u, h, p), point(u, h, q), point(w, g, q), point(w, g, p)], 0x6fb8aa);
        // The far end is closed with the same glass.
        let end = v1 - 0.2;
        both(b, TINTED, [point(u, FOOT, end), point(w, FOOT, end), point(w, g, end), point(u, h, end)], 0x6fb8aa);
    }
    for side in [-1., 1.] {
        let u = side * (half - 0.14);
        (s.block)(Mat::PAINT, u, FOOT / 2., (front + v1) / 2. + 0.15, 0.2, FOOT, v1 - front - 0.3, 0xb9b8b2);
        (s.block)(Mat::GRANITE, u, 0.62, v0 + 0.32, 0.34, 1.24, 0.6, 0xb4b1aa);
    }
    let name = print(b, "Cargo Terminal exit stone", 128., 480., 1., |p| {
        rect(p, "#b8b5ae", 0., 0., 128., 480.);
        train(p, [64., 52.], 32.);
        for (i, t) in e.station.chars().enumerate() {
            write(p, &t.to_string(), 64., 130. + i as f64 * 58., 50., 90., "#3a4a66", 700);
        }
    });
    (s.block)(name, half - 0.14, 0.66, v0 + 0.016, 0.28, 1.05, 0.008, 0xffffff);
    pillar(b, e, s, front);
}
/// The black pillar beside the exit (2568, 2569, 24886, 30749).
fn pillar(b: &Batch, e: &Entrance, s: &Site, front: f64) {
    const TALL: f64 = 4.4;
    const FOOT: f64 = 1.1;
    let side = if e.apron[1] > e.apron[0] { 1. } else { -1. };
    let (u, v) = (side * (e.width / 2. + 1.7), front - 1.4);
    let y = (s.ground)(u, v);
    if !y.is_finite() {
        return;
    }
    let key = print(b, &format!("Seoul exit pole {}", e.node), 128., 980., 0.92, |p| {
        rect(p, "#232428", 0., 0., 128., 980.);
        train(p, [64., 66.], 42.);
        disc(p, [64., 168.], 36., "#2f8fd6");
        write(p, "공항철도", 64., 170., 18., 66., "#fff", 700);
        for (i, t) in e.station.chars().enumerate() {
            write(p, &t.to_string(), 64., 256. + i as f64 * 70., 62., 100., "#f5f4ee", 700);
        }
        write(p, e.en, 64., 680., 19., 116., "#f5f4ee", 500);
        rect(p, "#f2b62a", 24., 780., 80., 130.);
        write(p, e.exit, 64., 830., 78., 60., "#26282b", 700);
        write(p, "EXIT", 64., 888., 26., 70., "#26282b", 700);
    });
    let block = s.block;
    block(Mat::PAINT, u, y + TALL / 2., v, 0.42, TALL, 0.42, 0x2b2c30);
    block(key, u, y + (FOOT + TALL) / 2., v, 0.435, TALL - FOOT, 0.435, 0xffffff);
    block(Mat::PAINT, u, y + TALL + 0.02, v, 0.45, 0.05, 0.45, 0x232428);
}
