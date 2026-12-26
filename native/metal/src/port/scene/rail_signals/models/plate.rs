//! Number and name plates of the heads, and the letters of route indicators.
//! Numbers stand on a disc left of the post, other words on a plate before it.
use super::super::{Kind, Mount, Plate, Site};
use super::Stand;
use super::layout::{Layout, layout};
use super::mount::{JOINT, joint, post};
use crate::canvas::{Align, Baseline, Font, Pen, Stack, canvas_map, css};
use crate::geom::rgb;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::{Batch, PI, UNITS, WHITE as PLAIN};
use std::sync::Arc;

const BLACK: &str = "#111214";
const WHITE: &str = "#f4f5ec";
const FACE: Stack = &["Arial", "Rail", "Apple SD Gothic Neo", "sans-serif"];
/// Clear of the head and of the post.
const GAP: f64 = 0.06;
/// How much lower a sign hangs. From the head to the sign photographs show 0.6 to 1.4
/// of the width of the plate, 0.8 to 0.9 at Geumjeong, Daegok and Cheonan.
const LOWER: f64 = 0.17;
/// The same for the plate of a changeover: its middle is 2.6 m under the lowest lamp at
/// Geumjeong, with an indicator between the two.
const FAR_DOWN: f64 = 1.07;

/// Sizes from 철도건설공사 전문시방서 (신호편, 2017.7), EG010108, except where est.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Style {
    /// Number of a block signal, black on white. A disc left of the post at Hoegi is
    /// 0.37 of the pill across, give or take 0.05; the size here is est.
    Disc,
    /// Words in black on white. Est.
    Board,
    /// Lit identification sign of a running signal, white on black: the number of
    /// the road at a starting signal, the name of the line at a home signal. It is
    /// 0.50 m across there, but 0.86 of the plate of the signal in photographs. The
    /// plate is est. smaller than it may be, and the sign keeps its proportion.
    Sign,
    /// The small plate of a shunting road, white on black.
    Road,
    /// Where the trains change over to other equipment, black on pale grey within a black
    /// rim. Seen at Geumjeong, 1.1 of the plate of the signal across.
    Change,
}
impl Style {
    fn of(site: &Site, plate: &Plate) -> Self {
        let digits = !plate.text.is_empty() && plate.text.chars().all(|c| c.is_ascii_digit());
        // Est.: a low head on the ground has the small plate too.
        let small = matches!(site.kind, Kind::Shunt { .. }) || site.mount == Mount::Ground;
        match (plate.dark, digits) {
            (true, _) if small => Self::Road,
            (true, _) => Self::Sign,
            (_, true) => Self::Disc,
            _ if matches!(&*plate.text, "ATS" | "ATC") => Self::Change,
            _ => Self::Board,
        }
    }
    /// Width, height and thickness.
    fn size(self) -> [f64; 3] {
        match self {
            Self::Disc => [0.16, 0.16, 0.014],
            Self::Board => [0.25, 0.15, 0.014],
            Self::Sign => [0.40, 0.40, 0.13],
            Self::Road => [0.20, 0.20, 0.014],
            Self::Change => [0.46, 0.46, 0.014],
        }
    }
}
/// The middle of the face from the axis of the post at the height of the lowest lamp.
fn middle(site: &Site, shape: &Layout, plate: &Plate) -> [f64; 3] {
    let [_, low, high] = shape.body.edges();
    let style = Style::of(site, plate);
    let [_, height, deep] = style.size();
    let half = height / 2.;
    let radius = post(site.kind, site.mount).map_or(0.065, |p| p.radius);
    match site.mount {
        // There is no room below.
        Mount::Ground => [0., high + GAP + half, radius + 0.016 + deep],
        Mount::Hung => [0., low - GAP - half, super::head::BACK + 0.006 + deep],
        _ if style == Style::Disc => [-(radius + 0.01 + half), low - GAP - half, 0.03],
        _ => {
            let joint = if joint(site) { JOINT } else { 0. };
            let lower = match style {
                Style::Sign => LOWER,
                Style::Change => FAR_DOWN,
                _ => 0.,
            };
            [0., low - GAP - joint - lower - half, radius + 0.016 + deep]
        }
    }
}
/// How far the plate reaches to the side.
pub fn reach(site: &Site, plate: &Plate) -> f64 {
    middle(site, &layout(site.kind, site.mount), plate)[0].abs() + Style::of(site, plate).size()[0] / 2.
}
/// The height of a plate over the head, which the post has to reach.
pub fn over(site: &Site) -> f64 {
    match &site.plate {
        Some(p) if site.mount == Mount::Ground => GAP + Style::of(site, p).size()[1],
        _ => 0.,
    }
}
fn title(p: &Pen, t: &str, [x, y]: [f64; 2], size: f64, w: f64, weight: u16, col: &str) {
    p.set_fill_style(css(col));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(FACE, weight, size));
    p.fill_text(t, x, y + size * 0.032, w);
}
/// The picture under this name, painted when no other chunk shows the same.
/// Only what is `lit` from within keeps its brightness at night.
fn picture(b: &Batch, name: &str, lit: bool, [w, h]: [f64; 2], paint: impl FnOnce(&Pen, f64, f64)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        let map = Some(Arc::new(canvas_map(w, h, paint)));
        let look = if lit {
            Material { color: rgb(0.78, 0.78, 0.78), ..Material::basic() }
        } else {
            Material { roughness: 0.64, ..Material::standard() }
        };
        b.kit.set(name, Material { map, alpha_test: 0.48, ..look });
    }
    b.own_sign(key);
    key
}
fn face(b: &Batch, style: Style, plate: &Plate) -> Mat {
    let [ink, ground] = if plate.dark { [WHITE, BLACK] } else { [BLACK, WHITE] };
    let [wide, high, _] = style.size();
    let name = format!("kr-rail-{style:?}-{}-{}", if plate.dark { "dark" } else { "light" }, plate.text);
    picture(b, &name, style == Style::Sign, [256., (256. * high / wide).round()], |p, w, h| {
        p.set_fill_style(css(ground));
        p.set_stroke_style(css(ink));
        p.set_line_width(7.);
        let middle = [w / 2., h / 2.];
        match style {
            Style::Disc => {
                p.begin_path();
                p.ellipse(w * 0.5, h * 0.5, w * 0.5 - 4., h * 0.5 - 4., 0., 0., 2. * PI);
                p.fill();
                p.stroke();
                title(p, &plate.text, middle, h * 0.72, w * 0.7, 700, ink);
            }
            Style::Board | Style::Road => {
                p.fill_rect(0., 0., w, h);
                p.stroke_rect(5., 5., w - 10., h - 10.);
                title(p, &plate.text, middle, h * 0.72, w * 0.88, 700, ink);
            }
            Style::Change => {
                p.set_fill_style(css("#c4c8c8"));
                p.fill_rect(0., 0., w, h);
                p.set_line_width(12.);
                p.stroke_rect(6., 6., w - 12., h - 12.);
                title(p, &plate.text, middle, h * 0.42, w * 0.8, 700, ink);
            }
            // Characters 0.7 of the sign high, bold in the photographs.
            Style::Sign => {
                p.fill_rect(0., 0., w, h);
                title(p, &plate.text, middle, h * 0.97, w * 0.9, 700, ink);
            }
        }
    })
}
/// The lit letter of a route indicator, white on nothing. Its instance colour
/// lights it as it does the glass of a lamp. A square of twice `Lens::radius`.
pub fn letter(b: &Batch, text: &str) -> Mat {
    picture(b, &format!("kr-rail-letter-{text}"), true, [256., 256.], |p, w, h| {
        title(p, text, [w / 2., h / 2.], h * 1.15, w * 0.9, 700, "#fff");
    })
}
pub fn draw(s: &Stand, site: &Site, shape: &Layout, plate: &Plate) {
    let style = Style::of(site, plate);
    let [x, y, z] = middle(site, shape, plate);
    let y = y + site.low;
    let [w, h, deep] = style.size();
    let key = face(s.b, style, plate);
    match style {
        Style::Disc => s.b.rod(Mat::PAINT, s.at([x, y, z - 0.015]), s.at([x, y, z - 0.002]), h * 0.49, 0xc9ccc8, 0.),
        Style::Sign => s.block(Mat::PAINT, [x, y, z - 0.002 - deep / 2.], [w, h, deep], 0x191d20),
        _ => s.block(Mat::PAINT, [x, y, z - 0.002 - deep / 2.], [w, h, deep], 0xc9ccc8),
    }
    s.shape(&UNITS.plane, key, [x, y, z], [w, h, 1.], PLAIN);
    hold(s, site, shape, [x, y, z - deep - 0.001]);
}
/// The plate from afar, without straps and arm. A square within its rim backs a disc.
pub fn plain(s: &Stand, site: &Site, shape: &Layout, plate: &Plate) {
    let style = Style::of(site, plate);
    let [x, y, z] = middle(site, shape, plate);
    let y = y + site.low;
    let [w, h, deep] = style.size();
    let side = if style == Style::Disc { std::f64::consts::FRAC_1_SQRT_2 * 0.98 } else { 1. };
    let tint = if style == Style::Sign { 0x191d20 } else { 0xc9ccc8 };
    // Further back than close by: from afar 2 mm are less than the depth buffer can tell.
    s.block(Mat::PAINT, [x, y, z - 0.02 - deep / 2.], [w * side, h * side, deep], tint);
    s.shape(&UNITS.plane, face(s.b, style, plate), [x, y, z], [w, h, 1.], PLAIN);
    // The post of another head: the stub reaches back to its axis.
    if x == 0. && site.mount == Mount::Shared {
        hold(s, site, shape, [x, y, z - deep - 0.001]);
    }
}
/// What holds a plate whose back is at `behind`.
fn hold(s: &Stand, site: &Site, shape: &Layout, [x, y, behind]: [f64; 3]) {
    match site.mount {
        // Two straps from the head above.
        Mount::Hung => {
            let top = site.low + shape.body.edges()[1];
            for o in [-0.06, 0.06] {
                s.block(Mat::BASE, [x + o, (top + 0.04 + y) / 2., behind - 0.004], [0.025, top + 0.04 - y, 0.008], 0x74797b);
            }
        }
        // An arm across the post, or a stub behind the plate.
        _ if x != 0. => s.block(Mat::BASE, [x / 2., y, behind - 0.01], [x.abs(), 0.035, 0.02], 0xc9ccc8),
        _ => s.block(Mat::BASE, [x, y, behind / 2.], [0.05, 0.05, behind], 0x74797b),
    }
}
