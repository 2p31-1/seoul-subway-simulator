//! src/train/printing.ts: the two textures of a train. The atlas holds
//! everything printed, the display everything that lights up.
use super::airport_display::airport_display;
use super::carriage_map::{ATLAS_HEIGHT, STRIP_HEIGHT, strip_map, system_map};
use super::carriage_signs::{line_nine_door, passenger_signs};
use super::fleet::{AIRPORT_CARS, TrainSpec, airport_car, airport_lead, line_two_reverse, metro_car, rear_number};
use super::lcd::{View, gangway_board, gangway_led, korail_led, passenger, passenger_page};
use super::line_two_decals::line_two_decals;
use super::line5::line_five_car;
use super::metro_display::*;
use super::passenger_art::{campaign, index_of, line_ink, line_of};
use crate::canvas::*;
use crate::i18n::tr;
use crate::identity::{display_code, display_line, display_text, draw_mark, draw_operator};
use crate::js;
use crate::lines::{Network, Stop};
use crate::seoul::brake_blend::BrakeBlend;
use crate::seoul::changeover::ChangeoverState;
use crate::seoul::dispatch::CabDisplay;
use crate::seoul::ko::sign_text;
use crate::texture::{Filter, Texture};
use std::sync::Arc;

/// A stop as labels need it.
pub type StopLabel = Stop;
#[derive(Clone, Debug, Default)]
pub struct RunLabels {
    pub network: Option<Arc<Network>>,
    pub vehicle: Option<String>,
    pub calls: Option<Arc<[StopLabel]>>,
    pub type_: Option<String>,
    pub low_detail: bool,
    /// The time of `PrintState::clock` when the prints are made.
    pub clock: Option<f64>,
}

/// Pixels of a texture: x, y, width, height.
pub type Region = [f64; 4];
/// The same in texture coordinates, inside of the edge.
pub type Rect = [f64; 4];

const fn inside(r: Region, pad: f64, width: f64, height: f64) -> Rect {
    [(r[0] + pad) / width, (r[1] + pad) / height, (r[2] - pad * 2.) / width, (r[3] - pad * 2.) / height]
}
const fn each<const N: usize>(r: [Region; N], pad: f64, width: f64, height: f64) -> [Rect; N] {
    let mut out = [[0.; 4]; N];
    let mut i = 0;
    while i < N {
        out[i] = inside(r[i], pad, width, height);
        i += 1;
    }
    out
}
/// A struct with one rectangle per print, its regions in pixels and the
/// same as texture coordinates.
macro_rules! sheet {
    ($name:ident $regions:ident $rects:ident ($w:expr, $h:expr) {
        $($one:ident $pad:literal = $region:expr;)+ $([$many:ident; $n:literal] $mpad:literal = $list:expr;)*
    }) => {
        #[derive(Clone, Copy, Debug)]
        pub struct $name {
            $(pub $one: Rect,)+
            $(pub $many: [Rect; $n],)*
        }
        /// In pixels.
        pub const $regions: $name = $name { $($one: $region,)+ $($many: $list,)* };
        /// In texture coordinates.
        pub const $rects: $name = $name {
            $($one: inside($regions.$one, $pad, $w, $h),)+
            $($many: each($regions.$many, $mpad, $w, $h),)*
        };
    };
}
/// Equal fields in rows of `across`.
const fn fields<const N: usize>(at: [f64; 2], step: [f64; 2], size: [f64; 2], across: usize) -> [Region; N] {
    let mut out = [[0.; 4]; N];
    let mut i = 0;
    while i < N {
        out[i] = [at[0] + (i % across) as f64 * step[0], at[1] + (i / across) as f64 * step[1], size[0], size[1]];
        i += 1;
    }
    out
}

sheet!(Placard A PLACARD (2048., ATLAS_HEIGHT) {
    // AREX uses a door LCD, leaving the strip row for the two static posters.
    strip 2. = [0., 3328., 2048., STRIP_HEIGHT];
    airport_chart 2. = [0., 3328., 792., 396.];
    airport_map 2. = [792., 3328., 1256., 396.];
    lean 2. = [0., 3724., 264., 264.];
    maternity 2. = [264., 3724., 264., 264.];
    maternity_floor 2. = [528., 3724., 264., 264.];
    access_bar 2. = [792., 3724., 590., 130.];
    korail 2. = [1382., 3724., 544., 130.];
    metro_strip 2. = [792., 3854., 1256., 242.];
    destination 7. = [0., 0., 768., 192.];
    service 2. = [768., 0., 256., 192.];
    number 16. = [1024., 0., 480., 192.];
    emblem 2. = [1504., 0., 192., 192.];
    line 2. = [1696., 0., 352., 192.];
    operator 2. = [896., 384., 384., 128.];
    doornote 2. = [0., 192., 256., 320.];
    map 2. = [256., 192., 640., 320.];
    access 2. = [896., 192., 384., 192.];
    call 2. = [1280., 192., 224., 320.];
    caution 2. = [1504., 192., 64., 320.];
    label 2. = [1568., 192., 480., 192.];
    tail_number 16. = [1568., 384., 480., 128.];
    set_number 2. = [1024., 1024., 236., 320.];
    cab_number 2. = [1260., 1024., 788., 512.];
    cab_strip 2. = [0., 2560., 1024., 256.];
    status 2. = [1024., 2560., 512., 256.];
    staff 2. = [1536., 2560., 512., 256.];
    run_sheet 2. = [0., 2816., 400., 512.];
    turn_label 2. = [400., 2816., 520., 88.];
    button_label 2. = [400., 2904., 520., 92.];
    lock_label 2. = [400., 2996., 520., 104.];
    register 2. = [400., 3100., 520., 228.];
    notch 2. = [920., 2816., 144., 512.];
    safety 2. = [1064., 2816., 560., 160.];
    key 2. = [1064., 2976., 560., 160.];
    driver 2. = [1064., 3136., 560., 192.];
    door_label 2. = [1624., 2816., 424., 224.];
    breakers 2. = [1624., 3040., 424., 288.];
    [ad; 8] 5. = fields([0., 512.], [1024., 512.], [1024., 512.], 2);
    [woojin; 8] 2. = fields([1024., 1024.], [256., 256.], [256., 256.], 4);
    // Line 9 uses LCDs over its doors, leaving the metro_strip area free.
    // `door9_1` of the web is the first.
    [door9; 8] 2. = fields([792., 3854.], [314., 121.], [314., 105.], 4);
    [switch; 6] 2. = fields([1024., 2560.], [170., 128.], [170., 128.], 3);
});
// On 223 the map is above the windows and the doors have LCDs. Reuse
// the KORAIL metro_strip area for the small prints on the inter-car wall.
sheet!(AirportPlacard AIRPORT_LABELS AIRPORT_PLACARD (2048., ATLAS_HEIGHT) {
    maker 2. = [792., 3854., 222., 124.];
    controller 2. = [792., 3978., 222., 118.];
    cctv 2. = [1014., 3854., 281., 176.];
    panto 2. = [1014., 4030., 184., 66.];
    intercom 2. = [1295., 3854., 285., 242.];
    extinguisher 2. = [1580., 3854., 305., 242.];
    priority_floor 2. = [1885., 3854., 163., 242.];
});
sheet!(Screen D SCREEN (1152., 628.) {
    speed 2. = [0., 0., 512., 340.];
    consist 2. = [512., 0., 512., 340.];
    travel 2. = [0., 340., 1024., 288.];
    door_lcd 2. = [0., 340., 512., 288.];
    door_ad 2. = [512., 340., 512., 288.];
    door_ad5 2. = [512., 340., 512., 224.];
    end_led5 2. = [512., 564., 512., 64.];
    speed_readout 2. = [1024., 214., 128., 60.];
    car 2. = [1024., 0., 128., 94.];
    hotline 2. = [1024., 94., 128., 34.];
    car_label 2. = [1024., 128., 128., 64.];
    changeover 2. = [512. + SWITCH_REGION[0], SWITCH_REGION[1], SWITCH_REGION[2], SWITCH_REGION[3]];
    [indicator; 6] 2. = fields([1024., 192.], [21., 0.], [21., 22.], 6);
    [dial; 3] 2. = fields([1024., 274.], [0., 118.], [118., 118.], 1);
});

/// One print: clipped to its place, on its own ground.
pub(super) fn draw(c: &Pen, region: Region, bg: Ink, paint: impl Fn(f64, f64)) {
    let [x, y, w, h] = region;
    c.save();
    c.translate(x, y);
    c.begin_path();
    c.rect(0., 0., w, h);
    c.clip();
    c.set_fill_style(bg);
    c.fill_rect(0., 0., w, h);
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    c.set_line_join(Join::Round);
    paint(w, h);
    c.restore();
}
const PRINT: Stack = &["Bahnschrift", "Inter Variable", "Noto Sans JP Variable", "Noto Sans JP", "Meiryo", "sans-serif"];
const CONDENSED: Stack = &["Barlow Condensed", "Inter Variable", "sans-serif"];
fn text(c: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, ink: Ink, weight: f64, width: impl Into<Option<f64>>) {
    c.set_fill_style(ink);
    c.set_font(Font::new(PRINT, weight as u16, size));
    c.fill_text(&sign_text(s.as_ref()), x, y, width);
}
// The English lettering has to fit the same physical panels. Use a real
// condensed face for narrow cells, keeping long station names complete.
fn legend(c: &Pen, s: impl AsRef<str>, x: f64, y: f64, size: f64, ink: Ink, width: f64) {
    c.set_fill_style(ink);
    c.set_font(Font::new(CONDENSED, 600, size));
    let measured = c.measure_text(s.as_ref()).width;
    if measured > width {
        c.set_font(Font::new(CONDENSED, 600, js::max(size * 0.72, js::floor(size * width / measured))));
    }
    c.fill_text(&sign_text(s.as_ref()), x, y, width);
}
fn block(c: &Pen, x: f64, y: f64, w: f64, h: f64, color: Ink, r: f64) {
    c.set_fill_style(color);
    c.begin_path();
    if r != 0. {
        c.round_rect(x, y, w, h, r);
    } else {
        c.rect(x, y, w, h);
    }
    c.fill();
}
fn stroke(c: &Pen, color: Ink, width: f64, pts: &[[f64; 2]]) {
    c.set_stroke_style(color);
    c.set_line_width(width);
    c.begin_path();
    for (i, &[x, y]) in pts.iter().enumerate() {
        if i == 0 {
            c.move_to(x, y)
        } else {
            c.line_to(x, y)
        };
    }
    c.stroke();
}
fn circle(c: &Pen, x: f64, y: f64, r: f64, color: Ink) {
    c.set_fill_style(color);
    c.begin_path();
    c.arc(x, y, r, 0., js::PI * 2.);
    c.fill();
}
fn badge(c: &Pen, code: &str, x: f64, y: f64, r: f64, color: Ink, led: bool) {
    draw_mark(c, code, x, y, r, color, led);
}
fn matrix(c: &Pen, w: f64, h: f64) {
    c.set_fill_style(rgba(0., 0., 0., 0.46));
    for i in js::upto(0., h, 5.) {
        c.fill_rect(0., i, w, 1.2);
    }
    for i in js::upto(0., w, 5.) {
        c.fill_rect(i, 0., 1.1, h);
    }
}
fn metro_mark(c: &Pen, x: f64, y: f64, r: f64, bg: Ink, fg: Ink) {
    circle(c, x, y, r, bg);
    c.save();
    c.translate(x, y);
    c.scale(r, r);
    c.transform(1., 0., -0.32, 1., 0., 0.);
    c.set_stroke_style(fg);
    c.set_line_width(0.22);
    c.begin_path();
    c.move_to(0.88, -0.46);
    c.line_to(-0.26, -0.46);
    c.bezier_curve_to(-0.65, -0.46, -0.65, 0., -0.26, 0.);
    c.line_to(0.26, 0.);
    c.bezier_curve_to(0.65, 0., 0.65, 0.46, 0.26, 0.46);
    c.line_to(-0.88, 0.46);
    c.stroke();
    c.restore();
}
const AMBER: Ink = css("#ff9a30");
const RED_LED: Ink = css("#ff4936");
const GREEN_LED: Ink = css("#c5ee8e");

/// The destination board and the train number beside it.
fn led_colors(code: &str) -> Option<[Ink; 2]> {
    const WHITE: Ink = css("#fff");
    Some(match code {
        "K3" => [css("#ff6134"); 2],
        "K4" => [GREEN_LED, css("#ffce58")],
        "K6" | "K7" | "K8" | "K9" | "Kb" | "Kc" | "Kf" | "Kh" | "Kl" | "Km" => [AMBER; 2],
        "Ka" => [WHITE; 2],
        "Kd" => [RED_LED, GREEN_LED],
        "KeX" => [GREEN_LED; 2],
        "Kg" => [RED_LED; 2],
        "Ki" | "Kp" => [AMBER, RED_LED],
        "Ko" => [RED_LED, css("#ffdf48")],
        _ => return None,
    })
}
/// The digits of a service number.
fn digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}
/// `text.slice(-n)` of plain digits.
fn tail(text: &str, n: usize) -> &str {
    &text[text.len().saturating_sub(n)..]
}
fn exterior_identity(c: &Pen, spec: &TrainSpec, destination: &str, service: &str, express: bool) {
    let code = spec.code.as_str();
    let Some(colors) = led_colors(code) else { return };
    let all = digits(service);
    let digits = tail(&all, 4);
    let train = if digits.len() >= 3 && service != spec.number {
        format!("{digits:0>4}")
    } else if code == "Kl" {
        "0606".to_owned()
    } else {
        String::new()
    };
    let dark = matches!(code, "Ka" | "Kc" | "Kd" | "Ki" | "KeX");
    let plate = if code == "KeX" {
        css("#bfc1c5")
    } else if dark {
        css("#fafafa")
    } else if code == "Ko" {
        css("#121823")
    } else {
        css("#11151b")
    };
    for (region, id, tail) in [(A.number, &spec.number, false), (A.tail_number, &rear_number(spec), true)] {
        draw(c, region, plate, |w, h| {
            if code == "K9" {
                c.transform(1., 0., -0.16, 1., 0.08 * h, 0.);
            }
            if code == "KeX" && tail {
                c.translate(-0.05 * w, 0.);
                c.scale(1.1, 1.);
            }
            // These models use the same geometry at each end. Match the front
            // letter width even though the rear slot has only 96 drawable rows.
            let stretch = if matches!(code, "Kg" | "Kl" | "Km" | "Kp") && tail { 5. / 3. } else { 1. };
            if stretch != 1. {
                c.translate(w * (1. - stretch) / 2., 0.);
                c.scale(stretch, 1.);
            }
            text(
                c,
                id,
                w / 2.,
                h * 0.53,
                (h - 32.) * 0.95,
                if dark { css("#101827") } else { css("#ffffff") },
                740.,
                (w - 44.) / stretch,
            );
        });
    }
    draw(c, A.destination, css("#080d14"), |w, h| {
        if (code == "K3" || code == "K4") && !train.is_empty() {
            text(c, destination, 242., 98., 131., colors[0], 680., 455.);
            text(c, &train, 622., 98., 110., colors[1], 590., 249.);
        } else {
            text(c, if code == "Kl" { &train } else { destination }, w / 2., 98., 146., colors[0], 700., w - 48.);
        }
        matrix(c, w, h);
    });
    draw(c, A.service, css("#080d14"), |w, h| {
        text(
            c,
            if code != "K9" {
                &train
            } else if express {
                "급행"
            } else {
                "일반"
            },
            w / 2.,
            100.,
            131.,
            colors[1],
            650.,
            w - 18.,
        );
        matrix(c, w, h);
    });
    if matches!(code, "K3" | "K4" | "K6" | "K7" | "K8") {
        draw(c, A.emblem, css("#080d14"), |_, _| {
            if code == "K4" {
                c.scale(0.25, 1.);
                text(c, "Seoul", 162., 105., 128., css("#fff"), 740., 285.);
                metro_mark(c, 376., 96., 72., css("#fff"), css("#10131c"));
                text(c, "Metro", 604., 105., 128., css("#fff"), 740., 288.);
            } else {
                metro_mark(c, 96., 96., 82., css("#fff"), css("#10131c"));
            }
        });
        draw(c, A.operator, css("#fff"), |_, _| {
            metro_mark(c, 65., 64., 53., css("#173e99"), css("#fff"));
            text(c, "서울교통공사", 248., 50., 42., css("#233354"), 750., 233.);
            text(c, "Seoul Metro", 248., 94., 29., css("#233354"), 630., 229.);
        });
    }
    if code == "K9" {
        draw(c, A.operator, css("#050809"), |_, _| {
            c.transform(1., 0., -0.19, 1., 13., 0.);
            text(c, "METRO 9", 192., 69., 114., css("#fff"), 800., 352.);
        });
    }
    if code == "KeX" {
        draw(c, A.operator, css("#101419"), |_, _| {
            c.set_fill_style(css("#fafbf8"));
            c.begin_path();
            c.ellipse(192., 64., 180., 61., -0.04, 0., js::PI * 2.);
            c.fill();
            c.transform(1., 0., -0.21, 1., 14., 0.);
            c.set_fill_style(css("#0978bd"));
            c.begin_path();
            c.move_to(38., 72.);
            c.quadratic_curve_to(53., 39., 123., 29.);
            c.quadratic_curve_to(93., 50., 109., 95.);
            c.quadratic_curve_to(42., 89., 38., 72.);
            c.fill();
            text(c, "A R E X", 218., 69., 75., css("#142d70"), 800., 197.);
        });
        draw(c, A.service, css("#0754ba"), |_, _| {
            c.scale(0.25, 1.);
            c.set_fill_style(css("#fff"));
            c.begin_path();
            c.move_to(17., 73.);
            c.quadratic_curve_to(29., 32., 153., 20.);
            c.quadratic_curve_to(96., 52., 130., 119.);
            c.quadratic_curve_to(22., 110., 17., 73.);
            c.fill();
            text(c, "A’REX", 279., 85., 111., css("#fff"), 800., 261.);
            text(c, "Airport Express", 280., 155., 34., css("#fff"), 680., 262.);
            text(c, "EXPRESS", 725., 102., 176., css("#ffcf57"), 840., 555.);
        });
    }
    if code == "Kg" {
        for (region, operator) in [(A.emblem, false), (A.operator, true)] {
            draw(c, region, css("#fff"), |w, h| {
                c.transform(1., 0., -0.2, 1., h * 0.1, 0.);
                text(c, "DX", if operator { 94. } else { 96. }, h * 0.54, h * 0.88, css("#d71937"), 900., 170.);
                if operator {
                    text(c, "LINE", 275., 72., 85., css("#313d47"), 800., w - 209.);
                }
            });
        }
    }
    if code == "Ko" {
        draw(c, A.emblem, css("#56a5de"), |_, _| {
            c.translate(96., 96.);
            c.rotate(-js::PI / 2.);
            c.scale(0.25, 1.);
            c.transform(1., 0., -0.2, 1., 0., 0.);
            text(c, "GTX-A", 0., 6., 163., css("#ffffff"), 850., 700.);
        });
    }
    if matches!(code, "Kc" | "Kd" | "Kf" | "Kh" | "Ki") {
        for (region, side) in [(A.operator, true), (A.emblem, false)] {
            draw(
                c,
                region,
                if side {
                    css("#fff")
                } else if code == "Ki" {
                    css("#555864")
                } else {
                    css("#08090a")
                },
                |w, h| {
                    let fg = if side { css("#10469a") } else { css("#f7f5ed") };
                    c.scale(w / 384., h / 128.);
                    c.transform(1., 0., -0.17, 1., 12., 0.);
                    text(c, "KORAIL", 192., 68., 104., fg, 900., 352.);
                    c.set_stroke_style(fg);
                    c.set_line_width(5.);
                    c.begin_path();
                    c.ellipse(124., 64., 44., 36., -0.37, 0., js::PI * 2.);
                    c.stroke();
                },
            );
        }
    }
}
fn print_ink(code: &str) -> Ink {
    line_ink(if code == "KeX" { "Ke" } else { code }).unwrap_or(Ink::BLACK)
}
/// Everything printed on and in a train.
fn atlas(spec: &TrainSpec, destination: &str, service: &str, stops: &[StopLabel], run: &RunLabels, code: &str) -> Pen {
    let scale = if run.low_detail { 0.5 } else { 1. };
    let pen = Pen::opaque(2048. * scale, ATLAS_HEIGHT * scale);
    let c = &pen;
    c.scale(scale, scale);
    let network = run.network.as_deref();
    let st = stops.iter().find(|s| s.name == destination);
    let st_en = st.map_or("", |s| &s.en);
    let line = print_ink(&spec.code);
    let route = display_line(code);
    let name = route.name;
    let generic = led_colors(&spec.code).is_none() && !matches!(spec.code.as_str(), "K2" | "K5" | "Ke");
    if generic {
        draw(c, A.destination, css("#070b11"), |w, h| {
            if spec.code == "K1" {
                text(
                    c,
                    destination,
                    384.,
                    94.,
                    147.,
                    if spec.number == "5111" { css("#ff4737") } else { css("#b5ff9b") },
                    750.,
                    695.,
                );
                matrix(c, w, h);
                return;
            }
            badge(c, st.map(|s| s.code.as_str()).filter(|s| !s.is_empty()).unwrap_or(code), 99., 96., 78., line, true);
            text(c, destination, 464., if !st_en.is_empty() { 70. } else { 99. }, 103., css("#fff9e2"), 650., 540.);
            if !st_en.is_empty() {
                text(c, st_en.to_uppercase(), 465., 155., 41., css("#e1eaf7"), 530., 515.);
            }
            matrix(c, w, h);
        });
    }
    if generic {
        draw(c, A.service, css("#080d14"), |w, h| {
            if spec.code == "K1" {
                let all = digits(service);
                let digits = tail(&all, 4);
                text(
                    c,
                    if digits.len() >= 3 && digits != tail(&spec.number, 4) { digits } else { "0107" },
                    128.,
                    99.,
                    111.,
                    css("#c5ee8e"),
                    600.,
                    232.,
                );
                matrix(c, w, h);
                return;
            }
            let shown: String = display_text(service).split_whitespace().collect();
            let last: Vec<char> = shown.rsplit(['-', '／']).next().unwrap_or("").chars().collect();
            let id: String = last[last.len().saturating_sub(6)..].iter().collect();
            let id = if id.is_empty() { "01" } else { &id };
            text(c, id, 128., 103., 107., css("#f1f3ff"), 540., 227.);
            matrix(c, w, h);
        });
    }
    let historic = spec.code == "K1" && matches!(spec.number.as_str(), "5111" | "311047");
    if generic {
        draw(
            c,
            A.number,
            if historic {
                css("#ffffff")
            } else if spec.code == "K1" {
                css("#030303")
            } else {
                css("#192329")
            },
            |_, _| {
                text(c, &spec.number, 241., 107., 139., if historic { css("#141516") } else { css("#eeeedd") }, 700., 433.);
            },
        );
    }
    draw(c, A.emblem, css("#f2f5f2"), |_, _| {
        draw_operator(c, code, 96., 96., 92.);
    });
    draw(c, A.operator, css("#f8faf7"), |_, _| {
        draw_operator(c, code, 65., 64., 55.);
        text(c, route.operator, 248., 47., 39., css("#172732"), 800., 235.);
        text(c, route.operator_en, 248., 91., 21., css("#344651"), 600., 235.);
    });
    if spec.code == "K2" {
        line_two_decals(c, spec, destination, service, code, run.calls.as_deref().unwrap_or(stops));
    } else {
        exterior_identity(c, spec, destination, service, code == "K9X" || run.type_.as_deref() == Some("급행"));
    }
    if spec.code == "Ke" {
        // Reuse the generic exterior regions, leaving all eight ad slots intact.
        for (region, id) in [(A.number, spec.number.as_str()), (A.service, airport_car(&spec.number, 5.))] {
            draw(c, region, css("#04080e"), |w, h| text(c, id, w / 2., h * 0.54, 142., css("#f6f7fc"), 750., w - 40.));
        }
        draw(c, A.destination, css("#091315"), |w, h| {
            // Unscheduled services pass a cab number in place of the A-prefixed run.
            let train = service.strip_prefix('A').filter(|s| s.len() == 4 && digits(s).len() == 4);
            text(
                c,
                destination,
                if train.is_some() { 262. } else { w / 2. },
                99.,
                126.,
                css("#e3f895"),
                670.,
                if train.is_some() { 469. } else { 665. },
            );
            if let Some(train) = train {
                text(c, train, 638., 99., 109., css("#e3f895"), 560., 202.);
            }
            matrix(c, w, h);
        });
        for (region, front) in [(A.operator, true), (A.emblem, false)] {
            draw(c, region, if front { css("#081117") } else { css("#fff") }, |w, h| {
                c.scale(w / 384., h / 128.);
                c.set_fill_style(if front { css("#f9fbff") } else { css("#0389d4") });
                c.begin_path();
                c.move_to(8., 83.);
                c.quadratic_curve_to(29., 37., 150., 19.);
                c.quadratic_curve_to(94., 43., 103., 103.);
                c.quadratic_curve_to(39., 106., 8., 83.);
                c.fill();
                c.transform(1., 0., -0.21, 1., 14., 0.);
                text(c, "A R E X", 242., 73., 86., if front { css("#f9fbff") } else { css("#142d70") }, 800., 263.);
                stroke(c, if front { css("#f9fbff") } else { css("#f29736") }, 5., &[[166., 22.], [178., 33.], [193., 12.]]);
            });
        }
    }
    if spec.code == "K5" {
        for (region, index) in [(A.number, 0.), (A.service, 7.)] {
            draw(c, region, css("#10141a"), |w, h| {
                text(c, line_five_car(&spec.number, index), w / 2., h * 0.53, h * 0.83, css("#f5f6f5"), 620., w * 0.94)
            });
        }
        draw(c, A.destination, css("#0c171d"), |w, h| {
            let id = digits(service);
            let train = if id.len() == 4 && id != "5001" && id != "5101" { id } else { String::new() };
            if !train.is_empty() {
                text(c, &train, 111., 96., 87., css("#f2ba6c"), 560., 195.);
            }
            text(
                c,
                destination,
                if !train.is_empty() { 481. } else { 384. },
                97.,
                131.,
                css("#dfedcd"),
                640.,
                if !train.is_empty() { 507. } else { 715. },
            );
            matrix(c, w, h);
        });
        draw(c, A.emblem, css("#12161a"), |_, _| {
            circle(c, 96., 96., 83., css("#e4e5e6"));
            circle(c, 96., 96., 70., css("#262d36"));
            text(c, "S", 96., 102., 139., css("#f5f5f5"), 840., 113.);
        });
        draw(c, A.operator, css("#f5f5f2"), |_, _| {
            text(c, "서울교통공사", 192., 49., 56., css("#283a53"), 780., 367.);
            text(c, "Seoul Metro", 192., 97., 29., css("#364754"), 600., 310.);
        });
    }
    if spec.code == "Kj" {
        draw(c, A.operator, css("#eeefed"), |_, _| text(c, "U LINE", 192., 69., 114., css("#144079"), 790., 362.));
        for (label, region) in [(&spec.number, A.number), (&rear_number(spec), A.service)] {
            draw(c, region, css("#fff"), |w, h| text(c, label, w / 2., h / 2., 172., css("#15171a"), 850., w * 0.92));
        }
    }
    if spec.code == "Kn" {
        draw(c, A.operator, css("#080b11"), |w, h| text(c, "신 림 선", w / 2., h / 2., 111., css("#ffaf31"), 690., w * 0.95));
        for (label, region) in [(&spec.number, A.number), (&rear_number(spec), A.tail_number)] {
            draw(c, region, css("#080b11"), |w, h| {
                c.scale(1., h / 192.);
                text(c, label, w / 2., 96., 143., css("#a7daff"), 660., w * 0.94);
            });
        }
    }
    if spec.code == "Kk" {
        draw(c, A.operator, css("#fff"), |w, h| text(c, "Yongin EverLine", w / 2., h / 2., 99., css("#5baf36"), 580., w * 0.9));
        draw(c, A.number, css("#030404"), |w, h| text(c, &spec.number, w / 2., h / 2., 177., css("#fff"), 730., 423.));
        draw(c, A.service, css("#fff"), |w, h| text(c, &spec.number, w / 2., h / 2., 163., css("#131619"), 730., 233.));
    }
    if spec.code == "K1" {
        // Exterior print is needed on distant trains as well as the driver's car.
        let wordmark = |region: Region, bg: Ink, fg: Ink| {
            draw(c, region, bg, |w, h| {
                c.translate(w / 2., h / 2.);
                c.transform(1., 0., -0.18, 1., 0., 0.);
                text(c, "KORAIL", 0., 18., 375., fg, 900., w * 0.94);
                c.set_stroke_style(fg);
                c.set_line_width(18.);
                c.begin_path();
                c.ellipse(-193., 14., 177., 143., -0.36, 0., js::PI * 2.);
                c.stroke();
            })
        };
        wordmark(A.ad[7], css("#eeeeec"), css("#10469a"));
        wordmark(A.ad[4], css("#08090a"), css("#f7f5ed"));
        draw(c, A.set_number, css("#030404"), |w, h| {
            text(c, tail(&spec.number, 2), w / 2., h / 2., 256., css("#fff"), 750., 215.)
        });
        draw(c, A.tail_number, if historic { css("#fff") } else { css("#030303") }, |w, h| {
            // Preserve the original 236 × 192 plate proportions inside the UV inset.
            c.translate(16., 16.);
            c.scale((w - 32.) / 204., (h - 32.) / 160.);
            text(c, rear_number(spec), 102., 91., 139., if historic { css("#141516") } else { css("#eeeedd") }, 700., 199.);
        });
        draw(c, A.cab_number, css("#e3e4dc"), |w, h| text(c, &spec.number, w / 2., h / 2., 304., css("#17191d"), 650., w * 0.88));
    }
    if run.low_detail {
        return pen;
    }
    draw(c, A.line, css("#f9fafa"), |_, _| {
        badge(c, code, 66., 96., 56., line, false);
        text(c, name, 239., 76., 44., css("#273d54"), 700., 190.);
        text(c, &route.en, 233., 133., 26., css("#273d54"), 610., 205.);
    });
    {
        if spec.code == "Ke" {
            draw(c, A.airport_map, css("#fafaf8"), |w, h| {
                c.scale(w / 640., h / 320.);
                system_map(c, code, stops, network, false);
            });
        } else {
            draw(c, A.strip, css("#fafaf8"), |_, _| strip_map(c, code, stops, network));
        }
        if matches!(line_of(&spec.code), "K1" | "Kc" | "Kd" | "Kf" | "Kg" | "Kh" | "Ki") {
            draw(c, A.metro_strip, css("#fafaf8"), |w, h| {
                c.scale(w / 640., h / 320.);
                system_map(c, code, stops, network, true);
            });
        }
        draw(c, A.map, css("#fafaf8"), |_, _| system_map(c, code, stops, network, false));
    }
    cab_prints(c, spec, destination, service, stops, run, code);
    {
        for i in 0..if spec.code == "K1" || spec.code == "K2" { 3 } else { 8 } {
            draw(c, A.ad[i], css("#fff"), |w, h| campaign(c, i as f64, w, h));
        }
        if spec.code == "K5" {
            for i in 0..8 {
                draw(c, A.woojin[i], css("#fff"), |w, h| {
                    text(c, line_five_car(&spec.number, i as f64), w / 2., h * 0.53, 203., css("#171d25"), 650., 231.);
                });
            }
            // Etched silver branches across both moving door leaves.
            draw(c, A.ad[7], css("#afb3b5"), |_, _| {
                c.scale(2., 1.);
                for n in 0..3 {
                    let n = n as f64;
                    let u = 82. + n * 180.;
                    let h = 165. + n * 88.;
                    c.set_stroke_style(css("#d6dadc"));
                    c.set_line_width(3.);
                    c.begin_path();
                    c.move_to(u + 6., 512.);
                    c.bezier_curve_to(u - 131., 369., u + 63., 278., u - 11., h - 126.);
                    c.stroke();
                    for j in 0..6 {
                        let j = j as f64;
                        let x = u - 16. * js::sin(j * 0.9);
                        let y = h - 86. + j * 39.;
                        let d = if j % 2. != 0. { -1. } else { 1. };
                        c.begin_path();
                        c.move_to(x, y);
                        c.quadratic_curve_to(x + d * 69., y - 13., x + d * 97., y - 68.);
                        c.quadratic_curve_to(x + d * 34., y - 72., x, y);
                        c.stroke();
                    }
                }
            });
        }
        passenger_signs(c, &spec.code);
        if spec.code == "K2" {
            draw(c, A.ad[3], css("#e3e4dc"), |w, h| text(c, &spec.number, w / 2., h / 2., 304., css("#17191d"), 650., w * 0.88));
        }
    }
    if spec.code == "K9" {
        for n in 0..8 {
            draw(c, A.door9[n], DOOR_NOTE, |_, _| line_nine_door(c, &spec.number, n as f64 + 1.));
        }
    }
    pen
}
const DOOR_NOTE: Ink = css("#f5f5f3");

fn cab_prints(c: &Pen, spec: &TrainSpec, destination: &str, service: &str, stops: &[StopLabel], run: &RunLabels, code: &str) {
    let line = print_ink(&spec.code);
    let route = display_line(code);
    draw(c, A.cab_strip, css("#262e31"), |_, _| {
        let labels = ["전조등", "객실등", "송풍", "냉방", "난방", "방송", "부저", "기적"];
        for (i, s) in labels.into_iter().enumerate() {
            let i = i as f64;
            block(c, 5. + 128. * i, 21., 117., 86., css("#12171d"), 4.);
            legend(c, s, 64. + 128. * i, 65., 34., css("#e4e1d2"), 107.);
            text(c, tr("入", "ON"), 64. + 128. * i, 152., 26., css("#e4e1d2"), 700., None);
            text(c, tr("切", "OFF"), 64. + 128. * i, 222., 26., css("#e4e1d2"), 700., None);
        }
    });
    draw(c, A.status, css("#151b20"), |_, _| {
        let labels = ["문닫힘", "제동", "정상", "회생", "비상", "가속"];
        for (i, s) in labels.into_iter().enumerate() {
            let i = i as f64;
            let x = 12. + i % 3. * 164.;
            let y = 15. + 113. * js::floor(i / 3.);
            block(
                c,
                x,
                y,
                151.,
                96.,
                [css("#1b7c5c"), css("#3e4445"), css("#704419"), css("#1d312d"), css("#592420"), css("#273331")][i as usize],
                5.,
            );
            legend(c, s, x + 76., y + 49., 38., if i == 0. { css("#e3fff1") } else { css("#aaa79c") }, 137.);
        }
    });
    if metro_desk(&spec.code) || spec.code == "K1" {
        let lamps = if spec.code == "K2" || spec.code == "K1" {
            CAB_LAMPS
        } else {
            ["비상제동", "출입문 닫힘", "제동완해", "확인", "운전모드", "경보"]
        };
        for (i, s) in lamps.into_iter().enumerate() {
            draw(c, A.switch[i], css("#191d21"), |w, h| {
                c.set_fill_style(css("#efeee6"));
                c.set_font(Font::new(
                    &["Seoul", "sans-serif"],
                    600,
                    if spec.code == "K2" || spec.code == "K1" { 54. } else { 41. },
                ));
                c.fill_text(s, w / 2., h / 2., w - 8.);
            });
        }
    }
    draw(c, A.run_sheet, css("#e8e4d6"), |w, h| {
        block(c, 0., 0., w, 11., line, 0.);
        let kind = run.type_.as_deref().unwrap_or("");
        {
            let train = if service == spec.number && kind.is_empty() {
                "자유 운전".to_owned()
            } else {
                format!("제 {} 열차", service)
            };
            text(c, &format!("{}   정차역 일람표", route.name), w / 2., 46., 30., css("#192124"), 750., 368.);
            text(
                c,
                [train.as_str(), kind, &format!("{destination}행")]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("    "),
                w / 2.,
                82.,
                23.,
                css("#1a3947"),
                650.,
                368.,
            );
        }
        let arr: Vec<&StopLabel> = match run.calls.as_deref() {
            Some(calls) if !calls.is_empty() => calls.iter().collect(),
            _ if stops.first().is_some_and(|s| s.name == destination) => stops.iter().rev().collect(),
            _ => stops.iter().collect(),
        };
        let cols = if arr.len() as f64 > 15. { 2. } else { 1. };
        let n = js::ceil(arr.len() as f64 / cols);
        let step = js::min(36., 364. / js::max(n, 1.));
        for k in 0..cols as usize {
            let k = k as f64;
            let x = 13. + k * 188.;
            legend(c, "역번호", x + 27., 110., 17., css("#313e40"), 46.);
            legend(c, "역  명", x + (if cols == 1. { 175. } else { 118. }), 110., 17., css("#313e40"), 90.);
        }
        if cols == 1. {
            legend(c, "km", 346., 110., 17., css("#313e40"), 44.);
        }
        for (i, s) in arr.iter().enumerate() {
            let i = i as f64;
            let a = i % n;
            let k = js::floor(i / n);
            let x = 13. + k * 188.;
            let y = 128. + a * step;
            let span = if cols == 1. { 374. } else { 185. };
            block(c, x, y, span, step, if a % 2. == 0. { css("#d1d8cc") } else { css("#edebdf") }, 0.);
            stroke(c, css("#8d999b"), 1., &[[x, y], [x + span, y]]);
            let font = js::min(24., step * 0.82);
            legend(c, display_code(&s.code), x + 27., y + step / 2., font, css("#38495a"), 44.);
            legend(
                c,
                &s.name,
                x + (if cols == 1. { 175. } else { 118. }),
                y + step / 2.,
                font,
                css("#141b24"),
                if cols == 1. { 235. } else { 126. },
            );
            if cols == 1. {
                legend(c, js::to_fixed(s.d / 1000., 1), x + 333., y + step / 2., font, css("#243a4a"), 58.);
            }
            if s.name == destination {
                stroke(c, css("#be3323"), 3., &[[x + 8., y + step - 3.], [x + span - 6., y + step - 5.]]);
            }
        }
        stroke(c, css("#3a4846"), 2., &[[11., 121.], [11., h - 13.], [w - 11., h - 13.], [w - 11., 121.], [11., 121.]]);
    });
    draw(c, A.turn_label, css("#ddd8c3"), |_, _| {
        text(c, tr("前進　　切　　後進", "FWD     OFF     REV"), 260., 48., 49., css("#172021"), 700., 498.)
    });
    draw(c, A.button_label, css("#252c31"), |_, _| {
        text(c, tr("停 車　 確 認　 出 発", "STOP    ACK    START"), 260., 50., 47., css("#d7d8cc"), 700., 498.)
    });
    draw(c, A.lock_label, css("#efc426"), |_, _| {
        text(c, tr("発車時　戸閉確認", "CHECK DOORS"), 260., 55., 54., css("#261e16"), 700., 498.)
    });
    draw(c, A.register, css("#ebe9dc"), |_, _| {
        text(c, tr("車　両　番　号", "CAR NUMBER"), 260., 49., 37., css("#282b2a"), 700., None);
        text(c, &spec.number, 260., 139., 101., css("#181e29"), 550., None);
    });
    draw(c, A.notch, css("#11181e"), |_, _| {
        for i in -8..=5 {
            let i = i as f64;
            let y = 17. + (i + 8.) * 36.;
            block(c, 4., y, 34., 4., if i == 0. { css("#ffd124") } else { css("#aaadac") }, 0.);
            text(
                c,
                if i == 0. { "N".to_owned() } else { format!("{}{}", if i > 0. { "P" } else { "B" }, js::string(js::abs(i))) },
                96.,
                y + 4.,
                30.,
                if i == 0. { css("#ffd124") } else { css("#e3e2d5") },
                700.,
                None,
            );
        }
    });
    draw(c, A.safety, css("#f5c837"), |_, _| {
        text(c, tr("計器・進路　確認", "CHECK GAUGES & ROUTE"), 280., 83., 42., css("#211e1c"), 700., 536.)
    });
    draw(c, A.key, css("#171c24"), |_, _| {
        text(c, tr("停　止　　　運　転", "STOP        RUN"), 280., 44., 44., css("#eeeae1"), 700., None);
        text(c, tr("起 動　　中 立　　入", "START     NEUTRAL     ON"), 280., 118., 36., css("#eeeae1"), 700., 538.);
    });
    draw(c, A.driver, css("#eaebe2"), |_, _| {
        if spec.code == "K2" {
            c.translate(280., 96.);
            c.rotate(js::PI / 2.);
            text(c, "출입문 확인", 0., -42., 64., css("#c53124"), 750., 495.);
            text(c, "진로 및 계기 확인", 0., 39., 54., css("#202329"), 600., 517.);
            return;
        }
        text(c, tr("指差確認", "POINT & CALL"), 280., 56., 59., css("#af2925"), 750., 530.);
        text(c, tr("戸閉よし　進路よし", "Check doors and route"), 280., 141., 41., css("#1d2632"), 700., 532.);
    });
    draw(c, A.breakers, css("#cccbbd"), |_, _| {
        let labels = ["객실등", "전조등", "표지등", "차내방송", "행선표시", "안내표시"];
        block(c, 10., 14., 404., 99., css("#262925"), 0.);
        for (i, label) in labels.into_iter().enumerate() {
            let i = i as f64;
            let x = 47. + i * 66.;
            block(c, x - 28., 120., 56., 152., css("#eeecdf"), 0.);
            for (k, letter) in label.chars().enumerate() {
                let k = k as f64;
                text(c, letter.to_string(), x, 151. + 31. * k, 26., css("#323637"), 600., None);
            }
        }
    });
}
// Compact consist and equipment pages, using only live simulation inputs.
fn tgis(
    c: &Pen,
    f: &TrainSpec,
    next: &str,
    number: &str,
    speed: f64,
    notch: f64,
    left: f64,
    right: f64,
    at_station: bool,
    limit: f64,
    brakes: Option<&BrakeBlend>,
    now: Option<f64>,
) {
    let bg = css("#21263a");
    let frame = css("#718094");
    let cyan = css("#98e5ff");
    let active = css("#7ceaac");
    let warn = css("#ffb349");
    block(c, 0., 0., 512., 340., bg, 0.);
    let cell = |x: f64, y: f64, w: f64, h: f64, label: &str, color: Ink, fill: Ink, size: f64| {
        block(c, x, y, w, h, frame, 0.);
        block(c, x + 1., y + 1., w - 2., h - 2., fill, 0.);
        text(c, label, x + w / 2., y + h * 0.52, size, color, 500., w - 5.);
    };
    // The header carries the time of day, as on the monitors of Lines 2-8.
    cell(3., 3., 85., 33., "종합 정보", css("#fff"), css("#415775"), 17.);
    cell(88., 3., 98., 33., &format!("차량 {}", f.number), cyan, bg, 16.);
    cell(
        186.,
        3.,
        98.,
        33.,
        &if number == f.number { "자유 운전".to_owned() } else { format!("열번 {number}") },
        cyan,
        bg,
        16.,
    );
    cell(284., 3., 82., 33., &now.map(cab_time).unwrap_or_default(), css("#fbef98"), bg, 16.);
    cell(366., 3., 143., 33., &format!("{}{}", if at_station { "정차 " } else { "다음 " }, next), css("#ffdc8a"), bg, 18.);
    let dx = 438. / f.count;
    cell(3., 44., 64., 26., "호차", cyan, bg, 16.);
    let lamps = |y: f64, x: f64, opened: bool| {
        for k in 0..f.doors.len() {
            let k = k as f64;
            let w = (dx - 6.) / f.doors.len() as f64;
            block(c, x + 3. + k * w, y, w - 2., 9., if opened { warn } else { active }, 0.);
        }
    };
    for i in 0..f.count as usize {
        let i = i as f64;
        let x = 68. + i * dx;
        cell(
            x,
            44.,
            dx - 1.,
            26.,
            &js::string(i + 1.),
            if i == 0. { css("#232434") } else { css("#fff") },
            if i == 0. { cyan } else { bg },
            16.,
        );
        lamps(76., x, left > 0.01);
        block(c, x + 1., 88., dx - 3., 24., css("#cbd2dc"), if i == 0. || i == f.count - 1. { 6. } else { 1. });
        for j in 0..4 {
            let j = j as f64;
            block(c, x + 5. + j * (dx - 8.) / 4., 92., (dx - 12.) / 4., 8., css("#263445"), 0.);
        }
        for k in [0.22, 0.78] {
            circle(c, x + dx * k, 112., 4., frame);
        }
        lamps(121., x, right > 0.01);
    }
    text(c, "출입문", 34., 102., 17., css("#d7dbdb"), 500., None);
    if let Some(brakes) = brakes {
        let doors = if left > 0.01 {
            if right > 0.01 { "양쪽 열림" } else { "왼쪽 열림" }
        } else if right > 0.01 {
            "오른쪽 열림"
        } else {
            "닫힘"
        };
        brake_matrix(c, brakes, false, notch, doors);
    } else {
        for (j, label) in ["좌측문", "우측문", "제동"].into_iter().enumerate() {
            let j = j as f64;
            let y = 137. + j * 28.;
            cell(3., y, 64., 27., label, cyan, bg, 16.);
            let on = if j == 2. {
                notch < 0.
            } else if j == 0. {
                left > 0.01
            } else {
                right > 0.01
            };
            for i in 0..f.count as usize {
                let i = i as f64;
                cell(
                    68. + i * dx,
                    y,
                    dx - 1.,
                    27.,
                    if j == 2. {
                        if on { "체결" } else { "완해" }
                    } else if on {
                        "열림"
                    } else {
                        "닫힘"
                    },
                    if on { warn } else { active },
                    bg,
                    15.,
                );
            }
        }
        let handle = if notch == -9. {
            "EB".to_owned()
        } else if notch < 0. {
            format!("B{}", js::string(-notch))
        } else if notch > 0. {
            format!("P{}", js::string(notch))
        } else {
            "N".to_owned()
        };
        let doors = if left != 0. || right != 0. { "열림" } else { "전체 닫힘" };
        let (kmh, limit) = (format!("{} km/h", js::string(js::round(speed))), format!("{} km/h", js::string(limit)));
        for (j, (label, value)) in
            [("속도", kmh.as_str()), ("제한", &limit), ("주간제어기", &handle), ("출입문", doors)].into_iter().enumerate()
        {
            let j = j as f64;
            cell(3. + j * 127., 226., 125., 24., label, cyan, bg, 16.);
            cell(3. + j * 127., 250., 125., 36., value, css("#fbef98"), bg, 21.);
        }
    }
    for (i, title) in ["종합", "차량", "출입문", "고장", "공조", "운전", "설정"].into_iter().enumerate() {
        let i = i as f64;
        cell(3. + i * 72.5, 296., 71., 40., title, css("#f8f9fa"), if i != 0. { css("#374760") } else { css("#16669c") }, 17.);
    }
}
fn speed_dial(c: &Pen, speed: f64, notch: f64, old: bool, limit: f64) {
    let cx = 220.;
    let cy = 180.;
    let r = 126.;
    let angle = |n: f64| js::PI * (0.78 + n / 120. * 1.44);
    let pos = |i: f64, k: f64| [cx + k * js::cos(angle(i)), cy + k * js::sin(angle(i))];
    if old {
        circle(c, cx, cy, 154., css("#080b0e"));
        circle(c, cx, cy, 145., css("#d7d4c3"));
        circle(c, cx, cy, 139., css("#edead9"));
    } else {
        circle(c, cx, cy, 148., css("#172439"));
        circle(c, cx, cy, 142., css("#101c2a"));
    }
    let fg = if old { css("#1d2528") } else { css("#dae9f7") };
    let over = limit > 0. && speed > limit + 0.4;
    if limit > 0. {
        c.begin_path();
        c.arc(cx, cy, r + 13., angle(limit), angle(120.));
        c.set_stroke_style(if over { css("#ff563e") } else { css("#a44a39") });
        c.set_line_width(6.);
        c.stroke();
        stroke(c, if over { css("#ff4221") } else { css("#ffd13a") }, 5., &[pos(limit, r + 20.), pos(limit, r - 9.)]);
        block(c, 8., 98., 68., 96., if over { css("#bf2814") } else { css("#202931") }, 5.);
        text(c, tr("制限", "LIMIT"), 42., 124., 20., css("#ffe594"), 700., 60.);
        text(c, js::string(limit), 42., 164., 36., css("#fff29a"), 700., 62.);
    }
    for i in js::through(0., 120., 2.) {
        let major = i % 10. == 0.;
        stroke(c, fg, if major { 3. } else { 1.2 }, &[pos(i, r - (if major { 15. } else { 7. })), pos(i, r + 1.)]);
        if major {
            let [x, y] = pos(i, r - 32.);
            text(c, &format!("{}", js::string(i)), x, y, 19., fg, 500., None);
        }
    }
    if !old {
        c.begin_path();
        c.arc(cx, cy, r + 7., angle(0.), angle(js::min(120., speed)));
        c.set_stroke_style(css("#5ad9c1"));
        c.set_line_width(7.);
        c.stroke();
    }
    text(c, "km/h", cx, cy - 41., 15., fg, 500., None);
    stroke(c, if old { css("#9d2314") } else { css("#ffc55b") }, 5., &[[cx, cy], pos(speed, r - 14.)]);
    circle(c, cx, cy, 13., if old { css("#263035") } else { css("#ffcd77") });
    block(c, 168., 219., 103., 55., css("#050a0f"), 5.);
    text(c, js::string(js::round(speed)), cx, 250., 48., if over { css("#ff6242") } else { css("#fff6d8") }, 500., None);
    let power = notch > 0.;
    let brake = notch < 0.;
    let name = if power {
        format!("P{}", js::string(notch))
    } else if brake {
        if notch <= -9. { "EB".to_owned() } else { format!("B{}", js::string(-notch)) }
    } else {
        "N".to_owned()
    };
    text(c, tr("運転", "NOTCH"), 441., 47., 22., css("#becbdc"), 700., 112.);
    block(
        c,
        390.,
        71.,
        102.,
        62.,
        if power {
            css("#14684e")
        } else if brake {
            css("#835124")
        } else {
            css("#3a4654")
        },
        4.,
    );
    text(c, name, 441., 105., 36., css("#fff"), 700., None);
    for i in -8..=5 {
        let i = i as f64;
        let active = if i > 0. {
            i <= notch
        } else if i < 0. {
            i >= notch
        } else {
            true
        };
        block(
            c,
            405.,
            207. - i * 11.,
            72.,
            8.,
            if !active {
                css("#324055")
            } else if i > 0. {
                css("#73f6c6")
            } else if i < 0. {
                css("#ffaf54")
            } else {
                css("#f0f0eb")
            },
            1.,
        );
    }
    text(
        c,
        if brake {
            tr("ブレーキ", "BRAKE")
        } else if power {
            tr("力 行", "POWER")
        } else {
            tr("惰 行", "COAST")
        },
        442.,
        310.,
        17.,
        css("#c8deeb"),
        700.,
        108.,
    );
}

/// A part of a texture which has been drawn again.
#[derive(Clone, Debug)]
pub struct Repaint {
    pub texture: Arc<Texture>,
    pub x: u32,
    pub y: u32,
    pub bitmap: Bitmap,
}
/// What the simulation tells the displays of a train.
#[derive(Clone, Copy)]
pub struct PrintState<'a> {
    /// km/h.
    pub speed: f64,
    pub notch: f64,
    /// How far the doors of each side are open.
    pub left: f64,
    pub right: f64,
    pub next: &'a str,
    pub at_station: bool,
    /// 0 without a limit.
    pub line_speed: f64,
    /// Seconds.
    pub time: f64,
    /// -1 left, 1 right, 0 unknown.
    pub door_side: f64,
    /// Metres to the stop.
    pub remaining: f64,
    /// Seconds of the day, for runs without a `display`.
    pub clock: Option<f64>,
    pub display: Option<&'a CabDisplay>,
    pub changeover: Option<&'a ChangeoverState>,
    pub brakes: Option<&'a BrakeBlend>,
}

/// The situation a sequence of pages belongs to.
#[derive(Clone, Debug, PartialEq)]
struct Phase {
    next: String,
    at_station: bool,
    near: bool,
    visit: Option<usize>,
}
/// All the passenger displays depend on.
#[derive(Clone, Debug, PartialEq)]
struct TravelKey {
    phase: Phase,
    door_side: f64,
    page: f64,
    english_led: bool,
    open: [bool; 2],
    minute: Option<f64>,
    ad: f64,
    speed: Option<f64>,
}
/// All the displays of the cab depend on.
#[derive(Clone, Debug, PartialEq)]
struct CabKey {
    speed: f64,
    over: bool,
    notch: f64,
    open: [bool; 2],
    limit: f64,
    now: Option<f64>,
    ato: Option<bool>,
    /// The clock of the monitors other than those of Lines 2-8.
    second: Option<f64>,
    changeover: Option<ChangeoverKey>,
    brakes: Option<Vec<i32>>,
}

/// The prints and displays of one train. `Send`, so it can be made on a
/// worker thread.
pub struct Prints {
    pub atlas: Arc<Texture>,
    pub display: Arc<Texture>,
    pen: Pen,
    scale: f64,
    spec: TrainSpec,
    destination: String,
    service: String,
    code: String,
    stops: Arc<[StopLabel]>,
    calls: Arc<[StopLabel]>,
    run: RunLabels,
    car: f64,
    /// Car whose number is on the notes at the doors of line 9.
    printed_car: String,
    phase: Option<Phase>,
    since: f64,
    call_index: f64,
    travel: Option<TravelKey>,
    cab: Option<CabKey>,
    dirty: Vec<Region>,
}

/// `printing` of the web. Korean lines only.
pub fn printing(spec: &TrainSpec, destination: &str, service: &str, stops: &[StopLabel], run: &RunLabels, code: &str) -> Prints {
    let (spec, service) = reversed(spec, destination, service, stops, run, code);
    let mut out = Prints::new(spec, destination, service, stops, run, code);
    let mut atlas = Texture::canvas(atlas(&out.spec, destination, service, stops, run, code).finish());
    (atlas.srgb, atlas.anisotropy) = (true, 4.);
    out.atlas = Arc::new(atlas);
    if !run.low_detail {
        let next = stops.first().map_or(destination, |s| &s.name);
        out.redraw(&PrintState { clock: run.clock, ..PrintState::standing(next) });
    }
    let mut display = Texture::canvas(out.pen.bitmap(0, 0, out.pen.width() as usize, out.pen.height() as usize));
    (display.srgb, display.anisotropy, display.min, display.mipmaps) = (true, 4., Filter::Linear, false);
    out.display = Arc::new(display);
    out.dirty.clear();
    out
}
/// The set as it stands on the track: its lead car depends on the direction.
fn reversed<'a>(
    spec: &TrainSpec,
    destination: &str,
    service: &'a str,
    stops: &[StopLabel],
    run: &RunLabels,
    code: &str,
) -> (TrainSpec, &'a str) {
    let mut spec = spec.clone();
    let calls = run.calls.as_deref().unwrap_or_default();
    if spec.code == "Ke" {
        let route: Vec<&str> = stops.iter().map(|s| s.name.as_str()).collect();
        let calls: Vec<&str> = calls.iter().map(|s| s.name.as_str()).collect();
        spec.number = airport_lead(&route, &calls, destination).into();
    }
    if spec.code == "K2" {
        let codes: Vec<&str> = calls.iter().map(|s| s.code.as_str()).collect();
        if line_two_reverse(code, &codes, destination) {
            let free = service == spec.number;
            spec.number = rear_number(&spec);
            return (spec, if free { "" } else { service });
        }
    }
    (spec, service)
}

impl PrintState<'_> {
    /// At rest with closed doors.
    pub fn standing(next: &str) -> PrintState<'_> {
        PrintState {
            speed: 0.,
            notch: 0.,
            left: 0.,
            right: 0.,
            next,
            at_station: false,
            line_speed: 0.,
            time: 0.,
            door_side: 0.,
            remaining: f64::INFINITY,
            clock: None,
            display: None,
            changeover: None,
            brakes: None,
        }
    }
}

impl Prints {
    fn new(spec: TrainSpec, destination: &str, service: &str, stops: &[StopLabel], run: &RunLabels, code: &str) -> Self {
        let scale: f64 = if run.low_detail { 0.125 } else { 1. };
        let pen = Pen::opaque((1152. * scale).floor(), (628. * scale).floor());
        pen.scale(scale, scale);
        let empty = Arc::new(Texture::canvas(Bitmap { width: 0, height: 0, pixels: Vec::new() }));
        let stops: Arc<[StopLabel]> = stops.into();
        Self {
            atlas: empty.clone(),
            display: empty,
            pen,
            scale,
            printed_car: spec.number.clone(),
            spec,
            destination: destination.into(),
            service: service.into(),
            code: code.into(),
            calls: run.calls.clone().unwrap_or_else(|| stops.clone()),
            stops,
            run: run.clone(),
            car: 0.,
            phase: None,
            since: 0.,
            call_index: 0.,
            travel: None,
            cab: None,
            dirty: Vec::new(),
        }
    }
    fn draw(&mut self, region: Region, bg: Ink, paint: impl Fn(&Pen, f64, f64)) {
        draw(&self.pen, region, bg, |w, h| paint(&self.pen, w, h));
        self.dirty.push(region);
    }
    /// The regions drawn since the last call.
    fn repaints(&mut self) -> Vec<Repaint> {
        let (width, height, k) = (self.pen.width(), self.pen.height(), self.scale);
        std::mem::take(&mut self.dirty)
            .into_iter()
            .filter_map(|[x, y, w, h]| {
                let (l, t) = ((x * k).floor(), (y * k).floor());
                let (r, b) = (((x + w) * k).ceil().min(width), ((y + h) * k).ceil().min(height));
                let size = (r > l && b > t).then_some(((r - l) as usize, (b - t) as usize))?;
                let bitmap = self.pen.bitmap(l as usize, t as usize, size.0, size.1);
                Some(Repaint { texture: self.display.clone(), x: l as u32, y: t as u32, bitmap })
            })
            .collect()
    }

    /// The camera went to another car.
    pub fn set_car(&mut self, index: f64) -> Vec<Repaint> {
        let mut out = self.car_labels(index);
        out.extend(self.repaints());
        out
    }
    /// The wording is always Korean, so nothing changes.
    pub fn refresh_language(&mut self) -> Vec<Repaint> {
        Vec::new()
    }
    pub fn update(&mut self, s: &PrintState) -> Vec<Repaint> {
        self.redraw(s);
        self.repaints()
    }

    /// Returns what changed in the atlas. The display is marked.
    fn car_labels(&mut self, index: f64) -> Vec<Repaint> {
        self.car = index;
        self.cab = None;
        self.travel = None;
        let spec = self.spec.clone();
        let last = spec.count - 1.;
        // KORAIL's six-digit EMU number has a single position digit between
        // the series and set. Only interpolate a complete ten-car formation.
        // https://k-raildex.com/trains/?group=all
        let mut number = metro_car(&spec, index);
        if spec.code == "K1" {
            let series = spec.number.len() == 6 && (spec.number.starts_with("3110") || spec.number.starts_with("3120"));
            if spec.count == 10. && series && digits(&spec.number).len() == 6 {
                number = Some(format!("{}{index}{}", &spec.number[..3], &spec.number[4..]));
            } else if index == 0. {
                number = Some(spec.number.clone());
            } else if index == last {
                number = Some(rear_number(&spec));
            }
        }
        // Four-digit VVVF sets 217, 245, 258, 316 and 458 have consecutive
        // position digits. On a reversed Line 2 run the first cab is 29xx,
        // 25xx or 23xx and the labels must count down from that end.
        // https://m.namu.moe/w/서울교통공사/차량번호
        let mut notes = Vec::new();
        if matches!(spec.code.as_str(), "K2" | "K3" | "K4" | "K9") {
            let position = if spec.number[1..].starts_with('0') { index } else { last - index };
            let id = format!("{}{position}{}", &spec.number[..1], &spec.number[2..]);
            if spec.code == "K9" && !self.run.low_detail && id != self.printed_car {
                notes = self.door_notes(&id);
                self.printed_car = id.clone();
            }
            number = Some(id);
        }
        self.draw(D.car, css("#112139"), |c, _, h| {
            c.scale(1., h / 128.);
            text(c, js::string(index + 1.), 64., 69., 91., css("#f6f6ec"), 700., 109.);
        });
        if spec.code == "Ke" {
            // 2823 ② above the inter-car doorway. The front and rear cab
            // meshes have opposite local orientations.
            let reversed = (spec.number == AIRPORT_CARS[5]) != (index == last);
            for (i, area) in [D.car_label, D.hotline].into_iter().enumerate() {
                let i = i as f64;
                self.draw(area, css("#97cc9e"), |c, _, h| {
                    c.scale(1., h / 34.);
                    c.set_stroke_style(css("#19371f"));
                    c.set_line_width(1.1);
                    c.stroke_rect(3., 2.5, 122., 29.);
                    text(c, airport_car(&spec.number, index), 47., 18., 28., css("#141b1e"), 690., 83.);
                    c.begin_path();
                    c.arc(108., 17., 12., 0., 2. * js::PI);
                    c.stroke();
                    text(c, js::string(if reversed { 2. - i } else { i + 1. }), 108., 18., 19., css("#141b1e"), 650., 19.);
                });
            }
            return notes;
        }
        self.draw(D.hotline, css("#f5f5f1"), |c, _, _| {
            let end = if index == 0. {
                spec.number.clone()
            } else if index == last {
                rear_number(&spec)
            } else {
                String::new()
            };
            let id = number.clone().unwrap_or(end);
            block(c, 3., 2., 86., 10., css("#164c3b"), 0.);
            text(c, "전동차 내 화재발생 시", 45., 7., 7., css("#fff"), 700., None);
            text(c, "알림     통보     대피", 45., 19., 8., css("#253031"), 700., None);
            block(c, 3., 25., 86., 6., css("#19657a"), 0.);
            circle(c, 108., 17., 14., css("#152b31"));
            circle(c, 108., 17., 12.7, css("#fff"));
            let label = if id.is_empty() { format!("{}호차", index + 1.) } else { format!("{id}호") };
            text(c, label, 108., 17., 10., css("#121c1b"), 800., 24.);
        });
        let ground = if matches!(spec.code.as_str(), "K5" | "K6") { css("#e1e1db") } else { css("#c9cbc6") };
        self.draw(D.car_label, ground, |c, _, _| match number.as_deref().filter(|n| !n.is_empty()) {
            Some(number) if spec.code == "K1" => {
                c.set_fill_style(css("#1a2129"));
                c.set_font(Font::new(&["Korail", "Barlow Condensed", "sans-serif"], 750, 39.));
                c.fill_text(number, 64., 34., 118.);
            }
            Some(number) => text(c, number, 64., 34., 48., css("#1a2129"), 750., 121.),
            None => text(c, format!("{}호차", index + 1.), 64., 34., 34., css("#1a2129"), 700., 105.),
        });
        notes
    }
    /// The notes at the doors of line 9 bear the number of the car.
    fn door_notes(&self, number: &str) -> Vec<Repaint> {
        let note = |(n, [x, y, w, h]): (usize, Region)| {
            let pen = Pen::opaque(w, h);
            pen.translate(-x, -y);
            draw(&pen, [x, y, w, h], DOOR_NOTE, |_, _| line_nine_door(&pen, number, n as f64 + 1.));
            Repaint { texture: self.atlas.clone(), x: x as u32, y: y as u32, bitmap: pen.finish() }
        };
        A.door9.into_iter().enumerate().map(note).collect()
    }

    fn redraw(&mut self, s: &PrintState) {
        let PrintState { speed, notch, left, right, next, at_station, line_speed: limit, time, door_side, remaining, .. } = *s;
        let spec = self.spec.clone();
        let line = line_of(&spec.code);
        let near = remaining < 350.;
        let open = [left > 0.01, right > 0.01];
        let visit = s.display.and_then(|d| d.call_index);
        let phase = Phase { next: next.into(), at_station, near, visit };
        if self.phase.as_ref() != Some(&phase) || time < self.since {
            self.phase = Some(phase.clone());
            self.since = time;
        }
        let page = passenger_page(&spec.code, time - self.since, at_station || near);
        let now = s.display.map(|d| d.now).or(s.clock);
        let by_minute =
            matches!(spec.code.as_str(), "K6" | "K7" | "K8" | "K9" | "Kb" | "Kg" | "Ki" | "Kl" | "Km" | "Kn" | "Ko" | "Kp");
        let end_led = gangway_led(&self.code, &spec.number);
        let kmh = js::round(speed);
        let english_led = end_led && ((time - self.since) / 3.).floor() % 2. == 1.;
        let ad = (time / 12.).floor() % 4.;
        let travel = TravelKey {
            phase,
            door_side,
            page,
            english_led,
            open,
            minute: now.filter(|_| by_minute).map(|now| (now / 60.).floor()),
            ad,
            speed: matches!(spec.code.as_str(), "Kl" | "Ko" | "Kp").then_some(kmh),
        };
        // Only what can be seen makes a difference.
        let repeaters = matches!(spec.code.as_str(), "K1" | "K2");
        let cab = CabKey {
            speed: kmh,
            over: repeaters && speed > limit + 0.4,
            notch,
            open,
            limit,
            now: s.display.map(|d| d.now),
            ato: s.display.map(|d| d.ato),
            second: now.filter(|_| spec.code.starts_with('K') && !metro_desk(&spec.code)).map(f64::floor),
            changeover: s.changeover.map(changeover_key),
            brakes: s.brakes.map(brake_key),
        };
        let same = self.travel.as_ref() == Some(&travel);
        if same && self.cab.as_ref() == Some(&cab) {
            return;
        }
        self.cab = Some(cab);
        if spec.code == "Ke" && !self.run.low_detail {
            airport_display(&self.pen, &spec, speed, limit, notch, left, right, next, at_station, s.brakes);
            self.dirty.push([0., 0., 1024., 340.]);
        } else {
            self.cab_displays(&spec, s, open[0] || open[1]);
        }
        if same {
            return;
        }
        self.travel = Some(travel);
        let door = if door_side != 0. { door_side } else { f64::from(open[1] && !open[0]) - f64::from(open[0]) };
        let station = self.stops.iter().find(|s| s.name == next).map(|s| s.en.clone());
        if matches!(spec.number.as_str(), "311047" | "5111") {
            let destination = self.destination.clone();
            self.draw(D.travel, css("#f9faf5"), |c, w, height| {
                let h = 172.;
                c.scale(1., height / h);
                korail_led(c, w, h, next, station.as_deref().unwrap_or(next), at_station || near, door, page, &destination);
                matrix(c, w, h);
            });
            return;
        }
        // Circular and returning services can visit a named station twice.
        let calls = self.calls.clone();
        if let Some(visit) = visit.filter(|v| calls.get(*v).is_some_and(|s| s.name == next)) {
            self.call_index = visit as f64;
        }
        let here = |i: f64| super::passenger_art::at(&calls, i);
        if here(self.call_index).is_none_or(|s| s.name != next) {
            let from = self.call_index.max(0.) as usize;
            let forward = calls.iter().skip(from).position(|s| s.name == next);
            self.call_index = forward.map_or_else(|| index_of(&calls, |s| s.name == next), |i| (from + i) as f64);
        }
        let i = self.call_index;
        let car = if line == "Ke" { airport_car(&spec.number, self.car).to_owned() } else { js::string(self.car + 1.) };
        let turned = if self.car == spec.count - 1. { -1. } else { 1. };
        let opened = if open[0] {
            -1.
        } else if open[1] {
            1.
        } else {
            0.
        } * turned;
        let (run, code, destination) = (self.run.clone(), self.code.clone(), self.destination.clone());
        self.draw(D.travel, css("#f9faf5"), |c, w, height| {
            c.scale(w / 1280., height / 360.);
            passenger(
                c,
                &View {
                    code: &code,
                    stops: &calls,
                    network: run.network.as_deref(),
                    next: if next.is_empty() { &destination } else { next },
                    destination: &destination,
                    side: door,
                    stopped: at_station,
                    near,
                    page,
                    i,
                    now,
                    ad: Some(ad),
                    car: &car,
                    opened,
                    vehicle: &spec.number,
                    service_type: run.type_.as_deref().unwrap_or(""),
                    speed_kmh: kmh,
                    remaining,
                },
            );
            if end_led {
                // The narrow gangway LED shares the bottom of the ad texture.
                c.translate(640., 280.);
                let en = here(i).map(|s| s.en.as_str()).or(station.as_deref()).unwrap_or(next);
                gangway_board(c, &code, next, en, door, at_station || near, english_led);
                matrix(c, 640., 80.);
            }
        });
    }

    /// The instruments of every cab but that of the airport line.
    fn cab_displays(&mut self, spec: &TrainSpec, s: &PrintState, side: bool) {
        let PrintState { speed, notch, left, right, next, at_station, line_speed: limit, display, changeover, brakes, .. } = *s;
        let desk = metro_desk(&spec.code);
        let now = display.map(|d| d.now).or(s.clock);
        self.draw(D.speed, css("#0c1522"), |c, _, _| {
            if spec.code == "K6" {
                arc_speed(c, speed, limit, notch, display);
            } else if desk {
                metro_speed(c, speed, limit, notch, side, display);
            } else {
                speed_dial(c, speed, notch, false, limit);
            }
            if let Some(changeover) = changeover {
                changeover_alert(c, changeover, spec.code == "K4");
            }
        });
        for i in 0..if desk || spec.code == "K1" { 3 } else { 2 } {
            self.draw(D.dial[i], css("#191b1c"), |c, _, _| pressure_gauge(c, i, brakes));
        }
        if matches!(spec.code.as_str(), "K1" | "K2") {
            self.draw(D.speed_readout, css("#150c10"), |c, _, _| digital_repeater(c, speed));
            for (i, on) in cab_indicators(speed, limit, notch, side, at_station).into_iter().enumerate() {
                self.draw(D.indicator[i], css("#141517"), |c, _, _| annunciator(c, i, on));
            }
        } else {
            self.draw(D.speed_readout, css("#100f16"), |c, w, h| {
                text(c, format!("{:0>3}", js::string(js::round(speed))), w / 2., h / 2., 49., css("#ff3860"), 700., None);
            });
        }
        let number = self.service.clone();
        self.draw(D.consist, css("#101b25"), |c, _, _| {
            if desk {
                metro_tgis(c, spec, next, &number, speed, notch, left, right, at_station, display, brakes);
            } else {
                tgis(c, spec, next, &number, speed, notch, left, right, at_station, limit, brakes, now);
            }
            if matches!(spec.code.as_str(), "K1" | "K4") {
                changeover_strip(c, changeover);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::fleet::get_train_spec;
    use crate::train::lcd::cases::{calls, network, num, text as word};
    use seoul_canvas::trace::{Web, tracing};
    use serde_json::Value;

    fn same(rect: Rect, web: &Value, name: &str) {
        let list: Vec<f64> = web.as_array().unwrap_or_else(|| panic!("{name}")).iter().map(num).collect();
        assert_eq!(rect[..], list[..], "{name}");
    }

    #[test]
    fn places_equal_the_web() {
        let web = Web::run("printing");
        let v = &web.values["placard"];
        macro_rules! check {
            ($rects:expr, $web:expr, $($field:ident $name:literal),+ $(,)?) => { $(same($rects.$field, &$web[$name], $name);)+ };
        }
        let p = &v["placard"];
        check!(PLACARD, p, strip "strip", airport_chart "airportChart", airport_map "airportMap", lean "lean", maternity "maternity",
            maternity_floor "maternityFloor", access_bar "accessBar", korail "korail", metro_strip "metroStrip", destination "destination",
            service "service", number "number", emblem "emblem", line "line", operator "operator", doornote "doornote", map "map",
            access "access", call "call", caution "caution", label "label", tail_number "tailNumber", set_number "setNumber",
            cab_number "cabNumber", cab_strip "cabStrip", status "status", staff "staff", run_sheet "runSheet", turn_label "turnLabel",
            button_label "buttonLabel", lock_label "lockLabel", register "register", notch "notch", safety "safety", key "key",
            driver "driver", door_label "doorLabel", breakers "breakers");
        for i in 0..8 {
            same(PLACARD.ad[i], &p[format!("ad{i}")], "ad");
            same(PLACARD.woojin[i], &p[format!("woojin{i}")], "woojin");
            same(PLACARD.door9[i], &p[format!("door9_{}", i + 1)], "door9");
        }
        check!(AIRPORT_PLACARD, v["airportPlacard"], maker "maker", controller "controller", cctv "cctv", panto "panto",
            intercom "intercom", extinguisher "extinguisher", priority_floor "priorityFloor");
        let s = &v["screen"];
        check!(SCREEN, s, speed "speed", consist "consist", travel "travel", door_lcd "doorLcd", door_ad "doorAd", door_ad5 "doorAd5",
            end_led5 "endLed5", speed_readout "speedReadout", car "car", hotline "hotline", car_label "carLabel", changeover "changeover");
        for i in 0..6 {
            same(PLACARD.switch[i], &p[format!("switch{i}")], "switch");
            same(SCREEN.indicator[i], &s[format!("indicator{i}")], "indicator");
        }
        for i in 0..3 {
            same(SCREEN.dial[i], &s[format!("dial{i}")], "dial");
        }
    }

    /// One set made and used as in `scripts/port/canvas/printing.mjs`:
    /// the pens of the atlas and of the display.
    fn run(v: &Value, net: &Arc<Network>) -> [Pen; 2] {
        let code = word(&v["code"]);
        let number = word(&v["spec"]["number"]);
        let mut spec = get_train_spec(code, Some(number));
        spec.number = number.into();
        let all = serde_json::json!({"code": code, "from": 0, "to": route_length(net, code), "back": v["back"]});
        let stops = calls(net, &all);
        let booked = (num(&v["to"]) > 0.).then(|| stops[..num(&v["to"]) as usize].into());
        let run = RunLabels {
            network: Some(net.clone()),
            vehicle: None,
            calls: booked,
            type_: v["type"].as_str().map(str::to_owned),
            low_detail: v["low"] == true,
            clock: v["clock"].as_f64(),
        };
        let (destination, service) = (word(&v["destination"]), word(&v["service"]));
        let mut brakes = BrakeBlend::new(&spec);
        let (spec, service) = reversed(&spec, destination, service, &stops, &run, code);
        let sheet = atlas(&spec, destination, service, &stops, &run, code);
        let mut prints = Prints::new(spec, destination, service, &stops, &run, code);
        if !run.low_detail {
            prints.redraw(&PrintState { clock: run.clock, ..PrintState::standing(&stops[0].name) });
        }
        for step in v["steps"].as_array().unwrap() {
            if let Some(car) = step["car"].as_f64() {
                let before = prints.printed_car.clone();
                let notes = prints.set_car(car);
                assert_eq!(notes.iter().filter(|n| Arc::ptr_eq(&n.texture, &prints.atlas) && n.bitmap.width == 314).count(), if before == prints.printed_car { 0 } else { 8 });
                if before != prints.printed_car {
                    for n in 0..8 {
                        draw(&sheet, A.door9[n], DOOR_NOTE, |_, _| line_nine_door(&sheet, &prints.printed_car, n as f64 + 1.));
                    }
                }
                continue;
            }
            let force = &step["force"];
            for _ in 0..5 {
                brakes.update(0.4, num(&force[0]), num(&force[1]), force[2] == true, force[3] == true);
            }
            let d = &step["dispatch"];
            let display = d.is_object().then(|| CabDisplay {
                stations: Vec::new(),
                position: 0.,
                dir: 1.,
                others: Vec::new(),
                calls: Vec::new(),
                number: word(&d["number"]).into(),
                now: num(&d["now"]),
                ato: d["ato"] == true,
                call_index: d["callIndex"].as_u64().map(|i| i as usize),
                itinerary: Vec::new(),
                marker_dir: 1.,
                stopped: false,
                delay_seconds: None,
            });
            prints.update(&PrintState {
                speed: num(&step["speed"]),
                notch: num(&step["notch"]),
                left: num(&step["left"]),
                right: num(&step["right"]),
                next: word(&step["next"]),
                at_station: step["atStation"] == true,
                line_speed: num(&step["limit"]),
                time: num(&step["time"]),
                door_side: num(&step["side"]),
                remaining: num(&step["remaining"]),
                clock: run.clock,
                display: display.as_ref(),
                changeover: None,
                brakes: (step["brakes"] == true).then_some(&brakes),
            });
        }
        [sheet, prints.pen]
    }
    fn route_length(net: &Network, code: &str) -> usize {
        super::super::passenger_art::route(Some(net), code).unwrap().stops.len()
    }

    #[test]
    fn trains_equal_the_web() {
        let web = Web::run("printing");
        let net = Arc::new(network(&web.values["network"]));
        let mut errors = Vec::new();
        for (n, v) in web.values["sets"].as_array().unwrap().iter().enumerate() {
            let pens = tracing(|| run(v, &net));
            for (i, pen) in pens.iter().enumerate() {
                let name = format!("set.{n}.{i}");
                let d = web.drawings.iter().find(|d| d["name"] == name).unwrap();
                if let Err(e) = Web::same(d, pen) {
                    errors.push(format!("{name} {} {} low {}: {e}", v["code"], v["spec"]["number"], v["low"]));
                }
            }
        }
        println!("{} drawings, {} differ", web.drawings.len(), errors.len());
        assert!(errors.is_empty(), "{}", errors[..errors.len().min(12)].join("\n"));
    }

    /// CPU time of this thread in milliseconds.
    fn spent() -> f64 {
        unsafe extern "C" {
            fn clock_gettime_nsec_np(clock: i32) -> u64;
        }
        // CLOCK_THREAD_CPUTIME_ID of macOS.
        unsafe { clock_gettime_nsec_np(16) as f64 * 1e-6 }
    }
    /// A new train as the app makes it: on a thread which may be new too.
    /// `cargo test --release -p seoul-port --lib first_print_time -- --ignored --nocapture`
    #[test]
    #[ignore = "measures time"]
    fn first_print_time() {
        let web = Web::run("printing");
        let net = Arc::new(network(&web.values["network"]));
        let sets = web.values["sets"].as_array().unwrap();
        for code in ["K3", "K9", "K2"] {
            let v = sets.iter().find(|v| v["code"] == code && v["low"] != true).unwrap();
            for thread in 1..=std::env::var("THREADS").map_or(3, |n| n.parse().unwrap()) {
                let (net, v) = (net.clone(), v.clone());
                let times = std::thread::spawn(move || {
                    [(); 3].map(|()| {
                        let t = spent();
                        drop(run(&v, &net));
                        spent() - t
                    })
                });
                println!("{code} thread {thread}: CPU {:.1?} ms", times.join().unwrap());
            }
        }
    }

    /// `cargo test --release -p seoul-port --lib display_time -- --ignored --nocapture`
    #[test]
    #[ignore = "measures time"]
    fn display_time() {
        for code in ["K2", "K3", "K7", "Ke"] {
            let spec = get_train_spec(code, None);
            let stop = |name: &str| StopLabel { name: name.into(), en: name.into(), ..StopLabel::default() };
            let stops = [stop("가"), stop("나"), stop("다")];
            let mut made = std::time::Duration::MAX;
            for _ in 0..5 {
                let t = std::time::Instant::now();
                drop(printing(&spec, "다", "1234", &stops, &RunLabels::default(), code));
                made = made.min(t.elapsed());
            }
            let mut prints = printing(&spec, "다", "1234", &stops, &RunLabels::default(), code);
            // The second round shows the same pages, whose letters are known.
            for round in ["first", "again"] {
                let mut times: Vec<_> = (0..200)
                    .map(|i| {
                        // Another speed each time, and another page now and then.
                        let state = PrintState { speed: f64::from(i % 80), time: f64::from(i) * 0.1, ..PrintState::standing("나") };
                        let t = std::time::Instant::now();
                        drop(prints.update(&state));
                        t.elapsed()
                    })
                    .collect();
                times.sort();
                println!("{code} {round}: update median {:?}, 95% {:?}, worst {:?}", times[100], times[190], times[199]);
            }
            println!("{code}: made in {made:?}");
        }
    }
}
