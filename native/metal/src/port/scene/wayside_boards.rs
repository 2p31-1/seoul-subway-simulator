//! Port of `src/scene/waysideBoards.ts`.
//!
//! Faces sit just in front of opaque pressed-metal backs. Transparent
//! corners allow discs and ovals to keep their outline at long range.
use super::geometry::{Batch, PI, WHITE as PLAIN};
use super::wayside_plan::{Marker, MarkerKind, PowerAction, Signal, SignalRole};
use crate::canvas::{Context2d as Ctx, canvas_map};
use crate::geom::rgb;
use crate::js;
use crate::material::{Mat, Material, mat};
use std::sync::Arc;

const BLACK: &str = "#111214";
const WHITE: &str = "#f4f5ec";
fn board(b: &Batch, id: &str, aspect: f64, paint: impl FnOnce(&mut Ctx, f64, f64)) -> Mat {
    let name = format!("kr-way-{id}");
    let key = mat(&name);
    if !b.kit.has(key) {
        let texture = canvas_map(js::round(256. * js::min(1., aspect)), js::round(256. * js::min(1., 1. / aspect)), paint);
        let color = rgb(0.78, 0.78, 0.78);
        b.kit.set(&name, Material { map: Some(Arc::new(texture)), color, alpha_test: 0.48, ..Material::basic() });
    }
    b.own_sign(key);
    key
}
/// One greyscale lens shared by every aspect. Its mipmaps average the
/// emitters into a solid disc at normal driving distances.
pub fn lens(b: &Batch) -> Mat {
    board(b, "lens", 1., |p, w, h| {
        let mut shade = p.create_radial_gradient(w / 2., h / 2., 0., w / 2., h / 2., w / 2.);
        shade.add_color_stop(0., "#dedede");
        shade.add_color_stop(0.83, "#bcbcbc");
        shade.add_color_stop(1., "#777");
        p.set_fill_style(&shade);
        p.fill_rect(0., 0., w, h);
        p.set_fill_style("#fff");
        for row in -10..=10 {
            for col in -9..=9 {
                p.begin_path();
                p.arc(w / 2. + (col * 14) as f64 + (row % 2 * 7) as f64, h / 2. + (row * 12) as f64, 5.4, 0., 2. * PI);
                p.fill();
            }
        }
    })
}
fn title(p: &mut Ctx, t: &str, x: f64, y: f64, size: f64, w: f64, col: &str) {
    p.set_fill_style(col);
    p.set_text_align("center");
    p.set_text_baseline("middle");
    p.set_font(&format!("bold {}px Arial,\"Korail\",\"Apple SD Gothic Neo\",sans-serif", js::string(size)));
    p.fill_text_max(t, x, y + size * 0.032, w);
}
fn oval(p: &mut Ctx, w: f64, h: f64, edge: &str, bg: &str) {
    p.set_fill_style(bg);
    p.set_stroke_style(edge);
    p.set_line_width(7.);
    p.begin_path();
    p.ellipse(w * 0.5, h * 0.5, w * 0.5 - 4., h * 0.5 - 4., 0., 0., 2. * PI);
    p.fill();
    p.stroke();
}
pub fn identifier(b: &Batch, sig: &Signal, x: f64, y: f64) {
    let circuit = sig.role == SignalRole::Circuit;
    let round = sig.role == SignalRole::Block;
    let text = match sig.role {
        SignalRole::Block | SignalRole::Circuit => js::string(sig.id),
        SignalRole::Departure => "출".into(),
        SignalRole::Home => "장".into(),
        SignalRole::Route => "진로".into(),
    };
    let (shape, width, height) = if circuit {
        ("oval", 0.415, 0.278)
    } else if round {
        ("disc", 0.305, 0.305)
    } else {
        ("plate", 0.327, 0.244)
    };
    let key = board(b, &format!("{shape}{text}"), width / height, |p, w, h| {
        if round || circuit {
            oval(p, w, h, if circuit { WHITE } else { BLACK }, if circuit { BLACK } else { WHITE });
        } else {
            p.set_fill_style(BLACK);
            p.fill_rect(0., 0., w, h);
            p.set_stroke_style(WHITE);
            p.set_line_width(7.);
            p.stroke_rect(5., 5., w - 10., h - 10.);
        }
        title(p, &text, w / 2., h / 2., h * 0.76, w * 0.73, if round { BLACK } else { WHITE });
    });
    let dir = if sig.reverse { -1. } else { 1. };
    if circuit || round {
        b.rod(Mat::BASE, b.coord(sig.d - dir * 0.106, x, y), b.coord(sig.d - dir * 0.146, x, y), height * 0.49, 0x383d3f, 0.);
    } else {
        b.box_(Mat::PAINT, sig.d - dir * 0.126, x, y, width, height, 0.042, 0x393d42);
    }
    b.face(key, sig.d - dir * 0.152, x, y, width, height, if sig.reverse { PI } else { 0. }, PLAIN, 0.);
}
/// The kilometre digits, and the hundreds below a whole kilometre.
fn metres(hundreds: f64) -> (String, f64, f64) {
    let km = js::string((hundreds / 10.).floor());
    let part = hundreds % 10.;
    let cells = km.len() as f64 + if part != 0. { 1. } else { 0. };
    (km, part, cells)
}
fn image(b: &Batch, m: &Marker) -> Mat {
    match m.kind {
        MarkerKind::Grade { gradient, length } => board(b, &format!("grade-{}-{}", js::string(gradient), js::string(length)), 4. / 3., |p, w, h| {
            p.set_fill_style(WHITE);
            p.fill_rect(0., 0., w, h);
            p.set_line_width(4.);
            p.set_stroke_style(BLACK);
            p.stroke_rect(2., 2., w - 4., h - 4.);
            p.set_fill_style(BLACK);
            p.fill_rect(0., 121., w, 4.);
            title(p, &js::string(gradient.abs()), 87., 63., 107., 150., BLACK);
            title(p, &format!("L = {}", js::string(length)), w / 2., 157., 53., 232., BLACK);
            p.translate(205., 55.);
            p.rotate(if gradient > 0. { -0.59 } else { 0.59 });
            p.fill_path("M-35 -10H9V-21L38 0L9 21V10H-35Z");
        }),
        MarkerKind::Metres { hundreds } => {
            let (km, part, cells) = metres(hundreds);
            board(b, &format!("km-{}", js::string(hundreds)), 1. / cells, |p, w, h| {
                p.set_fill_style("#14265c");
                p.fill_rect(0., 0., w, h);
                if part != 0. {
                    p.set_fill_style("#ffcb04");
                    p.fill_rect(0., 0., w, w);
                    title(p, &js::string(part), w * 0.5, w * 0.5, w * 0.98, w * 0.88, BLACK);
                }
                for j in 0..km.len() {
                    let cell = j as f64 + 0.5 + if part != 0. { 1. } else { 0. };
                    title(p, &km[j..j + 1], w * 0.5, w * cell, w * 0.98, w * 0.88, WHITE);
                }
            })
        }
        MarkerKind::Speed { limit } => board(b, &format!("speed-{}", js::string(limit)), 1., |p, w, h| {
            oval(p, w, h, BLACK, "#ecaf28");
            p.set_fill_style(WHITE);
            p.begin_path();
            p.arc(w * 0.5, h * 0.5, 91., 0., 2. * PI);
            p.fill();
            title(p, &js::string(limit), w * 0.5, h * 0.5, 109., 153., BLACK);
        }),
        // SR 도시철도 시스템 일반, figure 8-22. The radius alone occupies
        // the blue face. The maintenance side shows cant and gauge widening.
        MarkerKind::Curve { radius, .. } => board(b, &format!("curve-{}", js::string(radius)), 1.57, |p, w, h| {
            p.set_fill_style("#50b3df");
            p.fill_rect(0., 0., w, h);
            p.set_stroke_style("#315769");
            p.set_line_width(3.);
            p.stroke_rect(1., 1., w - 2., h - 2.);
            title(p, &js::string(radius), w / 2., h / 2., h * 1.02, w * 0.87, "#fff");
        }),
        MarkerKind::Transition { to } => board(b, &format!("control-{}", to.name()), 1.8, |p, w, h| {
            p.set_fill_style("#efd630");
            p.fill_rect(0., 0., w, h);
            p.set_line_width(6.);
            p.set_stroke_style(BLACK);
            p.stroke_rect(5., 5., w - 10., h - 10.);
            title(p, &to.name().to_uppercase(), w / 2., h / 2., 89., 213., BLACK);
        }),
        MarkerKind::Power { action, to } => board(b, &format!("power-{}-{}", action.name(), to.name()), 1., |p, w, h| {
            if action == PowerAction::Warning {
                // Korean Railway Society KSR2015A288, 가선절연구간 예고표지.
                oval(p, w, h, BLACK, "#ffac1c");
                p.clip();
                p.translate(w / 2., h / 2.);
                p.rotate(-PI / 4.);
                p.set_fill_style(BLACK);
                for x in [-66., 26.] {
                    p.fill_rect(x, -h / 2., 40., h);
                }
            } else {
                let coast = action == PowerAction::Coast;
                p.set_fill_style(if coast { "#ffc32a" } else { WHITE });
                p.fill_rect(0., 0., w, h);
                p.set_stroke_style(BLACK);
                p.set_line_width(8.);
                p.stroke_rect(7., 7., w - 14., h - 14.);
                title(p, if coast { "타행" } else { "역행" }, w / 2., h * 0.31, 90., w * 0.84, BLACK);
                title(p, to.name(), w / 2., h * 0.73, 91., w * 0.84, BLACK);
            }
        }),
    }
}
pub fn marker(b: &Batch, m: &Marker, x: f64) {
    let d = m.post.unwrap_or(m.d);
    let tube = b.course.tunnel(d);
    let (width, height) = match m.kind {
        MarkerKind::Metres { hundreds } => (0.215, 0.215 * metres(hundreds).2),
        MarkerKind::Grade { .. } => (0.592, 0.444),
        MarkerKind::Curve { .. } => (0.66, 0.42),
        MarkerKind::Speed { .. } => (0.547, 0.547),
        MarkerKind::Power { .. } => (0.64, 0.64),
        MarkerKind::Transition { .. } => (0.68, 0.378),
    };
    let scale = if tube { 0.77 } else { 1. };
    let (w, h) = (width * scale, height * scale);
    let y = if tube {
        1.62
    } else {
        match m.kind {
            MarkerKind::Speed { .. } | MarkerKind::Power { .. } => 1.82,
            MarkerKind::Metres { .. } => 1.56,
            _ => 1.31,
        }
    };
    let sign = image(b, m);
    b.box_(Mat::CEMENT, d, x, -0.216, 0.244, 0.446, 0.246, 0x999892);
    if let MarkerKind::Curve { cant, exit, .. } = m.kind {
        b.pole(Mat::STEEL, d, x, (y - h / 2.) * 0.5, 0.036, y - h / 2. + 0.012, 0xacafb2);
        b.box_(Mat::STEEL, d, x, y, w + 0.008, h + 0.008, 0.045, 0x727b80);
        let side = if exit { -1. } else { 1. };
        b.face(sign, d - side * 0.026, x, y, w, h, if exit { PI } else { 0. }, PLAIN, 0.);
        if let Some(cant) = cant {
            // Gauge is constant in the simulator, so slack is zero.
            let data = board(b, &format!("cant-{}", js::string(cant)), w / h, |p, w, h| {
                p.set_fill_style(WHITE);
                p.fill_rect(0., 0., w, h);
                p.set_fill_style(BLACK);
                p.fill_rect(0., h / 2. - 2., w, 4.);
                title(p, &format!("C = {}", js::string(cant)), w / 2., h * 0.25, h * 0.42, w * 0.9, BLACK);
                title(p, "S = 0", w / 2., h * 0.75, h * 0.42, w * 0.9, BLACK);
            });
            b.face(data, d + side * 0.026, x, y, w, h, if exit { 0. } else { PI }, PLAIN, 0.);
        }
        return;
    }
    b.pole(Mat::STEEL, d, x, y * 0.5, 0.036, y + 0.084, 0xacafb2);
    if matches!(m.kind, MarkerKind::Speed { .. } | MarkerKind::Power { action: PowerAction::Warning, .. }) {
        b.rod(Mat::STEEL, b.coord(d - 0.012, x, y), b.coord(d - 0.062, x, y), w * 0.495, 0x82888b, 0.);
    } else {
        b.box_(Mat::BASE, d - 0.033, x, y, w + 0.01, h + 0.01, 0.053, 0x666d72);
    }
    b.face(sign, d - 0.069, x, y, w, h, 0., PLAIN, 0.);
    if !tube {
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, d + 0.018, x, y + o * h * 0.29, w * 0.78, 0.028, 0.044, 0x777f81);
        }
    }
}
