//! Port of `src/scene/waysideBoards.ts`.
//!
//! Faces sit just in front of opaque pressed-metal backs. Transparent
//! corners allow discs and ovals to keep their outline at long range.
use super::geometry::{Batch, PI, WHITE as PLAIN};
use super::line_signs::{self, Face};
use super::painted::paint;
use super::props::placing::{LOW_PLATE, distance_post, low_plates};
use super::props::trackside_kr::CURVE_FACE;
use super::rail_ground::{AIR, ground_beside};
use super::rail_signals::places::mast;
use super::wayside::deck_post;
use super::wayside_plan::{Control, Marker, MarkerKind, PowerAction, Signal, SignalRole, WaysidePlan, WaysideSite};
use crate::canvas::{Align, Baseline, Font, Gradient, Outline, Pen, Stack, canvas_map, css};
use crate::course::Course;
use crate::geom::rgb;
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::seoul::changeover::Power;
use crate::texture::Texture;
use std::sync::{Arc, OnceLock};

const BLACK: &str = "#111214";
const WHITE: &str = "#f4f5ec";
pub(super) const FACE: Stack = &["Arial", "Rail", "Apple SD Gothic Neo", "sans-serif"];

/// Every printed face beside the track, with what is written on it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Board {
    Lens,
    Identifier(SignalRole, f64),
    Grade { gradient: f64, length: f64 },
    Metres(f64),
    /// The same on the national railway, on a brighter blue.
    Kilopost(f64),
    Speed(f64),
    Curve(f64),
    Cant(f64, f64),
    /// The radius on a concrete post.
    Stone(f64),
    Transition(Control),
    Power(PowerAction, Power),
    /// A sign of the national railway as it stands today.
    National(Face),
}
/// The kilometre digits, and the hundreds below a whole kilometre.
fn metres(hundreds: f64) -> (String, f64, f64) {
    let km = js::string((hundreds / 10.).floor());
    let part = hundreds % 10.;
    let cells = km.len() as f64 + if part != 0. { 1. } else { 0. };
    (km, part, cells)
}
fn letters(role: SignalRole, id: f64) -> String {
    match role {
        SignalRole::Block | SignalRole::Circuit => js::string(id),
        SignalRole::Departure => "출".into(),
        SignalRole::Home => "장".into(),
        SignalRole::Route => "진로".into(),
    }
}
/// Width and height in metres.
fn plate(role: SignalRole) -> (f64, f64) {
    match role {
        SignalRole::Circuit => (0.415, 0.278),
        SignalRole::Block => (0.305, 0.305),
        _ => (0.327, 0.244),
    }
}
impl Board {
    fn name(self) -> String {
        let n = js::string;
        match self {
            Board::Lens => "kr-way-lens".into(),
            Board::Identifier(role, id) => {
                let shape = match role {
                    SignalRole::Circuit => "oval",
                    SignalRole::Block => "disc",
                    _ => "plate",
                };
                format!("kr-way-{shape}{}", letters(role, id))
            }
            Board::Grade { gradient, length } => format!("kr-way-grade-{}-{}", n(gradient), n(length)),
            Board::Metres(hundreds) => format!("kr-way-km-{}", n(hundreds)),
            Board::Kilopost(hundreds) => format!("kr-way-kilopost-{}", n(hundreds)),
            Board::Speed(limit) => format!("kr-way-speed-{}", n(limit)),
            Board::Curve(radius) => format!("kr-way-curve-{}", n(radius)),
            Board::Cant(cant, _) => format!("kr-way-cant-{}", n(cant)),
            Board::Stone(radius) => format!("kr-way-stone-{}", n(radius)),
            Board::Transition(to) => format!("kr-way-control-{}", to.name()),
            Board::Power(action, to) => format!("kr-way-power-{}-{}", action.name(), to.name()),
            Board::National(face) => face.name(),
        }
    }
    fn aspect(self) -> f64 {
        match self {
            Board::Identifier(role, _) => {
                let (w, h) = plate(role);
                w / h
            }
            Board::Grade { .. } => 4. / 3.,
            Board::Metres(hundreds) | Board::Kilopost(hundreds) => 1. / metres(hundreds).2,
            Board::Curve(_) => 1.57,
            Board::Cant(_, aspect) => aspect,
            Board::Stone(_) => CURVE_FACE[1] / CURVE_FACE[2],
            Board::Transition(_) => 1.8,
            Board::Lens | Board::Speed(_) | Board::Power(..) | Board::National(_) => 1.,
        }
    }
    /// Pixels across and down.
    fn size(self) -> (f64, f64) {
        let aspect = self.aspect();
        (js::round(256. * js::min(1., aspect)), js::round(256. * js::min(1., 1. / aspect)))
    }
    /// The material, painted when no other chunk shows the same face.
    fn key(self, b: &Batch) -> Mat {
        let name = self.name();
        let key = mat(&name);
        if !b.kit.has(key) {
            b.kit.set(&name, self.look(self.picture()));
        }
        b.own_sign(key);
        key
    }
    /// Only the lens shines at night. The boards are painted.
    fn look(self, picture: Texture) -> Material {
        let map = Arc::new(picture);
        let look = match self {
            Board::Lens => Material { map: Some(map), color: rgb(0.78, 0.78, 0.78), ..Material::basic() },
            _ => paint(map, 0.78),
        };
        Material { alpha_test: 0.48, ..look }
    }
    fn picture(self) -> Texture {
        // Signals come and go all along the line, and the lens takes longer
        // to paint than any plate. Its pixels are kept.
        static LENS: OnceLock<Texture> = OnceLock::new();
        let (w, h) = self.size();
        let paint = || canvas_map(w, h, |p, w, h| self.paint(p, w, h));
        match self {
            Board::Lens => LENS.get_or_init(paint).copy(),
            _ => paint(),
        }
    }
    fn paint(self, p: &Pen, w: f64, h: f64) {
        match self {
            Board::National(face) => face.paint(p, w, h),
            Board::Lens => {
                let mut shade = Gradient::radial(w / 2., h / 2., 0., w / 2., h / 2., w / 2.);
                shade.add_color_stop(0., css("#dedede"));
                shade.add_color_stop(0.83, css("#bcbcbc"));
                shade.add_color_stop(1., css("#777"));
                p.set_fill_style(&shade);
                p.fill_rect(0., 0., w, h);
                p.set_fill_style(css("#fff"));
                for row in -10..=10 {
                    for col in -9..=9 {
                        p.begin_path();
                        p.arc(
                            w / 2. + (col * 14) as f64 + (row % 2 * 7) as f64,
                            h / 2. + (row * 12) as f64,
                            5.4,
                            0.,
                            2. * PI,
                        );
                        p.fill();
                    }
                }
            }
            Board::Identifier(role, id) => {
                let (circuit, round) = (role == SignalRole::Circuit, role == SignalRole::Block);
                if round || circuit {
                    oval(p, w, h, if circuit { WHITE } else { BLACK }, if circuit { BLACK } else { WHITE });
                } else {
                    p.set_fill_style(css(BLACK));
                    p.fill_rect(0., 0., w, h);
                    p.set_stroke_style(css(WHITE));
                    p.set_line_width(7.);
                    p.stroke_rect(5., 5., w - 10., h - 10.);
                }
                title(
                    p,
                    &letters(role, id),
                    w / 2.,
                    h / 2.,
                    h * 0.76,
                    w * 0.73,
                    if round { BLACK } else { WHITE },
                );
            }
            Board::Grade { gradient, length } => {
                p.set_fill_style(css(WHITE));
                p.fill_rect(0., 0., w, h);
                p.set_line_width(4.);
                p.set_stroke_style(css(BLACK));
                p.stroke_rect(2., 2., w - 4., h - 4.);
                p.set_fill_style(css(BLACK));
                p.fill_rect(0., 121., w, 4.);
                title(p, &js::string(gradient.abs()), 87., 63., 107., 150., BLACK);
                title(p, &format!("L = {}", js::string(length)), w / 2., 157., 53., 232., BLACK);
                p.translate(205., 55.);
                p.rotate(if gradient > 0. { -0.59 } else { 0.59 });
                p.fill_path(&Outline::svg("M-35 -10H9V-21L38 0L9 21V10H-35Z"));
            }
            Board::Metres(hundreds) | Board::Kilopost(hundreds) => {
                let (km, part, _) = metres(hundreds);
                p.set_fill_style(css(if matches!(self, Board::Kilopost(_)) { "#1650c8" } else { "#14265c" }));
                p.fill_rect(0., 0., w, h);
                if part != 0. {
                    p.set_fill_style(css("#ffcb04"));
                    p.fill_rect(0., 0., w, w);
                    title(p, &js::string(part), w * 0.5, w * 0.5, w * 0.98, w * 0.88, BLACK);
                }
                for j in 0..km.len() {
                    let cell = j as f64 + 0.5 + if part != 0. { 1. } else { 0. };
                    title(p, &km[j..j + 1], w * 0.5, w * cell, w * 0.98, w * 0.88, WHITE);
                }
            }
            Board::Speed(limit) => {
                oval(p, w, h, BLACK, "#ecaf28");
                p.set_fill_style(css(WHITE));
                p.begin_path();
                p.arc(w * 0.5, h * 0.5, 91., 0., 2. * PI);
                p.fill();
                title(p, &js::string(limit), w * 0.5, h * 0.5, 109., 153., BLACK);
            }
            Board::Curve(radius) => {
                p.set_fill_style(css("#50b3df"));
                p.fill_rect(0., 0., w, h);
                p.set_stroke_style(css("#315769"));
                p.set_line_width(3.);
                p.stroke_rect(1., 1., w - 2., h - 2.);
                title(p, &js::string(radius), w / 2., h / 2., h * 1.02, w * 0.87, "#fff");
            }
            Board::Cant(cant, _) => {
                p.set_fill_style(css(WHITE));
                p.fill_rect(0., 0., w, h);
                p.set_fill_style(css(BLACK));
                p.fill_rect(0., h / 2. - 2., w, 4.);
                title(p, &format!("C = {}", js::string(cant)), w / 2., h * 0.25, h * 0.42, w * 0.9, BLACK);
                title(p, "S = 0", w / 2., h * 0.75, h * 0.42, w * 0.9, BLACK);
            }
            Board::Stone(radius) => {
                // Lighter than the stone by what `look` takes away, so that the face has no edge.
                p.set_fill_style(css("#e6e3d7"));
                p.fill_rect(0., 0., w, h);
                title(p, "R", w / 2., h * 0.2, h * 0.3, w * 0.9, BLACK);
                // The figures take the whole width. Four are lower, or they would be too narrow.
                // No drawing gives their size: an estimate.
                let figures = js::string(radius);
                let high = 0.48 * js::min(1., 3. / figures.len() as f64);
                title(p, &figures, w / 2., h * 0.64, h * high, w * 0.94, BLACK);
            }
            Board::Transition(to) => {
                p.set_fill_style(css("#efd630"));
                p.fill_rect(0., 0., w, h);
                p.set_line_width(6.);
                p.set_stroke_style(css(BLACK));
                p.stroke_rect(5., 5., w - 10., h - 10.);
                title(p, &to.name().to_uppercase(), w / 2., h / 2., 89., 213., BLACK);
            }
            Board::Power(action, to) => {
                if action == PowerAction::Warning {
                    // Korean Railway Society KSR2015A288, 가선절연구간 예고표지.
                    oval(p, w, h, BLACK, "#ffac1c");
                    p.clip();
                    p.translate(w / 2., h / 2.);
                    p.rotate(-PI / 4.);
                    p.set_fill_style(css(BLACK));
                    for x in [-66., 26.] {
                        p.fill_rect(x, -h / 2., 40., h);
                    }
                } else {
                    let coast = action == PowerAction::Coast;
                    p.set_fill_style(css(if coast { "#ffc32a" } else { WHITE }));
                    p.fill_rect(0., 0., w, h);
                    p.set_stroke_style(css(BLACK));
                    p.set_line_width(8.);
                    p.stroke_rect(7., 7., w - 14., h - 14.);
                    title(p, if coast { "타행" } else { "역행" }, w / 2., h * 0.31, 90., w * 0.84, BLACK);
                    title(p, to.name(), w / 2., h * 0.73, 91., w * 0.84, BLACK);
                }
            }
        }
    }
}
/// One greyscale lens shared by every aspect. Its mipmaps average the
/// emitters into a solid disc at normal driving distances.
pub fn lens(b: &Batch) -> Mat {
    Board::Lens.key(b)
}
fn title(p: &Pen, t: &str, x: f64, y: f64, size: f64, w: f64, col: &str) {
    p.set_fill_style(css(col));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(FACE, 700, size));
    p.fill_text(t, x, y + size * 0.032, w);
}
fn oval(p: &Pen, w: f64, h: f64, edge: &str, bg: &str) {
    p.set_fill_style(css(bg));
    p.set_stroke_style(css(edge));
    p.set_line_width(7.);
    p.begin_path();
    p.ellipse(w * 0.5, h * 0.5, w * 0.5 - 4., h * 0.5 - 4., 0., 0., 2. * PI);
    p.fill();
    p.stroke();
}
pub fn identifier(b: &Batch, sig: &Signal, x: f64, y: f64) {
    let circuit = sig.role == SignalRole::Circuit;
    let round = sig.role == SignalRole::Block;
    let (width, height) = plate(sig.role);
    let key = Board::Identifier(sig.role, sig.id).key(b);
    let dir = if sig.reverse { -1. } else { 1. };
    if circuit || round {
        b.rod(
            Mat::BASE,
            b.coord(sig.d - dir * 0.106, x, y),
            b.coord(sig.d - dir * 0.146, x, y),
            height * 0.49,
            0x383d3f,
            0.,
        );
    } else {
        b.box_(Mat::PAINT, sig.d - dir * 0.126, x, y, width, height, 0.042, 0x393d42);
    }
    b.face(
        key,
        sig.d - dir * (0.152 + b.grid_gap(sig.d)),
        x,
        y,
        width,
        height,
        if sig.reverse { PI } else { 0. },
        PLAIN,
        0.,
    );
}
fn image(b: &Batch, m: &Marker) -> Mat {
    if let Some(face) = line_signs::face(&b.course, m) {
        return Board::National(face).key(b);
    }
    let board = match m.kind {
        MarkerKind::Grade { gradient, length } => Board::Grade { gradient, length },
        MarkerKind::Metres { hundreds } if low_plates(&b.course, m.post.unwrap_or(m.d)) => Board::Kilopost(hundreds),
        MarkerKind::Metres { hundreds } => Board::Metres(hundreds),
        MarkerKind::Speed { limit } => Board::Speed(limit),
        // SR 도시철도 시스템 일반, figure 8-22. The radius alone occupies
        // the blue face. The maintenance side shows cant and gauge widening.
        MarkerKind::Curve { radius, .. } => Board::Curve(radius),
        MarkerKind::Transition { to } => Board::Transition(to),
        MarkerKind::Power { action, to } => Board::Power(action, to),
    };
    board.key(b)
}
/// Concrete under a post whose foot, `wide` metres square, ends at `foot`, where
/// a lower road beside the bank takes the shoulder away under it.
fn footing(b: &Batch, d: f64, x: f64, foot: f64, wide: f64) {
    /// How far it goes into the ground. An estimate.
    const DEEP: f64 = 0.15;
    if let Some(ground) = ground_beside(&b.course, d, x, wide / 2.).filter(|y| *y < foot - AIR) {
        let low = ground - DEEP;
        b.box_(Mat::CEMENT, d, x, (foot + low) / 2., wide, foot - low, wide, 0x999892);
    }
}
/// A distance post on the bank, outside of the masts.
pub fn kilopost(b: &Batch, m: &Marker, x: f64) {
    if let MarkerKind::Metres { hundreds } = m.kind {
        distance_post(b, image(b, m), m.post.unwrap_or(m.d), x, [0.215, 0.215 * metres(hundreds).2]);
    }
}
/// Where the stone of the curve board at `d` stands: behind it, or before it where a mast or
/// the post of another board has that place.
fn stone_at(c: &Course, d: f64) -> f64 {
    let plan = WaysidePlan::of(c);
    let taken = |at: f64| {
        let post = |s: &WaysideSite| if let WaysideSite::Marker(m) = s { Some(m.post.unwrap_or(m.d)) } else { None };
        // A post stands up to 4.2 m from its own distance.
        plan.sites_in(at - 5., at + 5.).iter().filter_map(post).any(|p| p != d && js::abs(p - at) < 0.4)
    };
    [1.2, -1.2, 1.8, -1.8, 2.4, -2.4, 3., -3.].map(|o| d + o).into_iter().find(|at| !mast(c, *at) && !taken(*at)).unwrap_or(d + 1.2)
}
pub fn marker(b: &Batch, m: &Marker, x: f64) {
    let d = m.post.unwrap_or(m.d);
    let tube = b.course.tunnel(d);
    let face = line_signs::face(&b.course, m);
    let (width, height) = face.map(Face::plate).unwrap_or_else(|| match m.kind {
        MarkerKind::Metres { hundreds } => (0.215, 0.215 * metres(hundreds).2),
        MarkerKind::Grade { .. } => (0.592, 0.444),
        MarkerKind::Curve { .. } => (0.66, 0.42),
        MarkerKind::Speed { .. } => (0.547, 0.547),
        MarkerKind::Power { .. } => (0.64, 0.64),
        MarkerKind::Transition { .. } => (0.68, 0.378),
    });
    let scale = if tube { 0.77 } else { 1. };
    let (w, h) = (width * scale, height * scale);
    let y = if tube {
        1.62
    } else {
        match m.kind {
            _ if face.is_some() => 1.82,
            MarkerKind::Speed { .. } | MarkerKind::Power { .. } => 1.82,
            MarkerKind::Metres { .. } if low_plates(&b.course, d) => LOW_PLATE,
            MarkerKind::Metres { .. } => 1.56,
            _ => 1.31,
        }
    };
    // 고가의 난간 뒤에 서는 표지는 판이 난간의 윗대(1.19 m)를 넘게 올린다.
    let deck = deck_post(&b.course, d).is_some_and(|at| at[1] == x);
    let y = if deck { js::max(y, 1.25 + h / 2.) } else { y };
    let sign = image(b, m);
    let gap = b.grid_gap(d);
    if matches!(m.kind, MarkerKind::Speed { .. }) && face.is_none() && !tube && !deck && super::props::placing::speed_post(b, d, x) {
        footing(b, d, x, -0.44, 0.32);
        b.face(sign, d - 0.052 - gap, x, y, w, h, 0., PLAIN, 0.);
        return;
    }
    if deck {
        // 난간의 턱과 바닥판의 끝 사이가 10 cm다.
        b.box_(Mat::CEMENT, d, x, -0.216, 0.1, 0.446, 0.246, 0x999892);
    } else {
        b.box_(Mat::CEMENT, d, x, -0.216, 0.244, 0.446, 0.246, 0x999892);
        footing(b, d, x, -0.439, 0.244);
    }
    if let MarkerKind::Curve { cant, exit, .. } = m.kind {
        b.pole(Mat::STEEL, d, x, (y - h / 2.) * 0.5, 0.036, y - h / 2. + 0.012, 0xacafb2);
        b.box_(Mat::STEEL, d, x, y, w + 0.008, h + 0.008, 0.045, 0x727b80);
        let side = if exit { -1. } else { 1. };
        b.face(sign, d - side * (0.029 + gap), x, y, w, h, if exit { PI } else { 0. }, PLAIN, 0.);
        if let Some(cant) = cant {
            // Gauge is constant in the simulator, so slack is zero.
            let data = Board::Cant(cant, w / h).key(b);
            b.face(data, d + side * (0.029 + gap), x, y, w, h, if exit { 0. } else { PI }, PLAIN, 0.);
        }
        // Outdoors a stone with the radius marks the point itself, just past the board.
        let at = stone_at(&b.course, d);
        if let MarkerKind::Curve { radius, .. } = m.kind
            && !tube
            // 폭 0.34 m의 돌은 난간 뒤에 설 자리가 없다.
            && !deck
            && super::props::placing::curve_post(b, at, x)
        {
            footing(b, at, x, -0.465, 0.24);
            let [y, w, h] = CURVE_FACE;
            b.face(Board::Stone(radius).key(b), at - 0.075 - gap, x, -0.46 + y, w, h, 0., PLAIN, 0.);
        }
        return;
    }
    b.pole(Mat::STEEL, d, x, y * 0.5, 0.036, y + 0.084, 0xacafb2);
    let web = matches!(
        m.kind,
        MarkerKind::Speed { .. }
            | MarkerKind::Power {
                action: PowerAction::Warning,
                ..
            }
    );
    if face.map_or(web, Face::round) {
        b.rod(
            Mat::STEEL,
            b.coord(d - 0.012, x, y),
            b.coord(d - 0.062, x, y),
            w * 0.495,
            0x82888b,
            0.,
        );
    } else {
        let (wide, high) = face.map_or((1., 1.), Face::sheet);
        b.box_(Mat::BASE, d - 0.033, x, y, w * wide + 0.01, h * high + 0.01, 0.053, 0x666d72);
    }
    b.face(sign, d - 0.069 - gap, x, y, w, h, 0., PLAIN, 0.);
    if !tube {
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, d + 0.018, x, y + o * h * 0.29, w * 0.78, 0.028, 0.044, 0x777f81);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// No stone of a curve stands in the foot of a mast or of another board. Most stand just
    /// behind their own.
    #[test]
    fn stones_of_the_curves_have_their_own_place() {
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (mut wrong, mut behind, mut other): (Vec<String>, usize, usize) = (vec![], 0, 0);
        for line in ["K1", "K1S", "K4", "Kc", "Kd", "Kf", "Kh", "Ki"] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let plan = WaysidePlan::of(&c);
                let boards = plan.sites.iter().filter_map(|s| if let WaysideSite::Marker(m) = s { Some(*m) } else { None });
                let posts: Vec<(f64, bool)> = boards.map(|m| (m.post.unwrap_or(m.d), matches!(m.kind, MarkerKind::Curve { .. }))).collect();
                // Where to look at the boards that stand far from the origin.
                let far = posts.iter().filter(|p| p.1 && !c.tunnel(p.0)).filter(|p| {
                    let at = c.frame(p.0);
                    js::abs(at.x) > 32768.0_f64 || js::abs(at.z) > 32768.0_f64
                });
                for &(d, _) in far.take(3) {
                    let stop = c.nearest(d);
                    println!("far curve {line} {dir:+} {} {:+.1}", stop.stop.name, d - stop.d);
                }
                for &(d, _) in posts.iter().filter(|p| p.1 && !c.tunnel(p.0)) {
                    let at: f64 = stone_at(&c, d);
                    if at > d + 1.0_f64 && at < d + 1.4_f64 { behind += 1 } else { other += 1 }
                    let near: f64 = posts.iter().map(|p| js::abs(p.0 - at)).fold(f64::INFINITY, js::min);
                    if near < 0.4_f64 || mast(&c, at) {
                        wrong.push(format!("{line} {dir:+} {at:.1}: {near:.2} m from a post"));
                    }
                }
            }
        }
        println!("{behind} behind their boards, {other} elsewhere");
        assert!(behind > 100 && behind > 3 * other && wrong.is_empty(), "{behind} {other} {wrong:#?}");
    }

    /// The figures of a stone fill its width and stand clear of the R and of the edges. The
    /// ground of the face has the colour of the stone around it.
    #[test]
    fn figures_fill_the_stones_of_the_curves() {
        use crate::geom::Color;
        use crate::material::WEB_LOOK;
        use crate::scene::props::trackside_kr::CURVE_STONE;
        use crate::texture::Image;
        for radius in [300_f64, 465_f64, 1000_f64, 2000_f64] {
            let board = Board::Stone(radius);
            let picture = board.picture();
            let Image::Canvas(drawing) = &picture.image else { panic!("not painted") };
            let (w, h, pixels) = (drawing.width, drawing.height, drawing.pixels().unwrap());
            let dark = |x: usize, y: usize| pixels[(y * w + x) * 4] < 120_u8;
            // First and last row of each line of the lettering.
            let mut lines: Vec<[usize; 2]> = vec![];
            for y in (0..h).filter(|y| (0..w).any(|x| dark(x, *y))) {
                match lines.last_mut() {
                    Some(line) if line[1] + 1 == y => line[1] = y,
                    _ => lines.push([y, y]),
                }
            }
            assert_eq!(lines.len(), 2, "{radius}: {lines:?}");
            assert!(lines.iter().all(|[a, z]| *a > h / 20 && *z < h - h / 20), "{radius}: {lines:?} of {h}");
            let [top, foot] = *lines.iter().max_by_key(|[a, z]| z - a).unwrap();
            let inked: Vec<usize> = (0..w).filter(|x| (top..=foot).any(|y| dark(*x, y))).collect();
            let wide = (inked[inked.len() - 1] + 1 - inked[0]) as f64 / w as f64;
            assert!(wide > 0.84_f64 && wide < 0.96_f64, "{radius}: {wide:.2} of the width");
            let high = (foot + 1 - top) as f64 / h as f64;
            assert!(high > 0.24_f64, "{radius}: {high:.2} of the height");
            if WEB_LOOK {
                continue;
            }
            let ground = u32::from_be_bytes([0, pixels[0], pixels[1], pixels[2]]);
            let [face, stone] = [ground, CURVE_STONE].map(|c| *Color::default().set_hex(f64::from(c)));
            let light = board.look(board.picture()).color;
            for (a, b) in [(face.r * light.r, stone.r), (face.g * light.g, stone.g), (face.b * light.b, stone.b)] {
                assert!(js::abs(a - b) < 0.01_f64, "{radius}: {a:.3} beside {b:.3}");
            }
        }
    }

    #[test]
    fn only_the_lens_shines_at_night() {
        use crate::material::{Lighting, WEB_LOOK};
        let boards = [
            Board::Lens,
            Board::Identifier(SignalRole::Block, 7_f64),
            Board::Grade { gradient: -3.5_f64, length: 210_f64 },
            Board::Metres(57_f64),
            Board::Kilopost(57_f64),
            Board::Speed(80_f64),
            Board::Curve(140_f64),
            Board::Stone(140_f64),
            Board::Transition(Control::Atc),
            Board::Power(PowerAction::Coast, Power::Ac),
        ];
        for board in boards {
            let m = board.look(board.picture());
            let shines = board == Board::Lens || WEB_LOOK;
            assert_eq!(m.lighting == Lighting::Basic, shines, "{board:?}");
            // The corners of discs and ovals stay cut out.
            assert_eq!(m.alpha_test, 0.48_f64, "{board:?}");
        }
    }

    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_a_face() {
        unsafe extern "C" {
            fn clock_gettime_nsec_np(clock: u32) -> u64;
        }
        let cpu = || unsafe { clock_gettime_nsec_np(16) as f64 / 1e6 };
        let faces = [
            Board::Lens,
            Board::Metres(57.),
            Board::Metres(58.),
            Board::Identifier(SignalRole::Circuit, 7.),
            Board::Identifier(SignalRole::Home, 1.),
            Board::Identifier(SignalRole::Route, 1.),
            Board::Grade { gradient: -3.5, length: 210. },
            Board::Curve(140.),
            Board::Power(PowerAction::Coast, Power::Ac),
        ];
        for thread in 0..2 {
            let run = || {
                for round in 0..2 {
                    for face in faces {
                        let (w, h) = face.size();
                        let start = cpu();
                        let pen = Pen::new(w, h);
                        let made = cpu();
                        face.paint(&pen, w, h);
                        let drawn = cpu();
                        std::hint::black_box(pen.finish());
                        let end = cpu();
                        println!(
                            "thread {thread} round {round} {face:?}: new {:.2} paint {:.2} finish {:.2} ms",
                            made - start,
                            drawn - made,
                            end - drawn
                        );
                    }
                }
            };
            std::thread::scope(|s| s.spawn(run).join().unwrap());
        }
    }
}
