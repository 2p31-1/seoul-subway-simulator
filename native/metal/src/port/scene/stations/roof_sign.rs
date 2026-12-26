//! Name sign of KORAIL on the roof edge or the bridge of a station: a dark box with
//! shoulders, a panel that stands proud of it and the operator's name below the panel.
//! Read from Guil (19472, 25641) and Jukjeon (24893, 25477), where the panel is about
//! 2:1. The width of 6.5 m comes from the spacing of the piers of Guil, 5.9 m.
use crate::canvas::{Align, Baseline, Font, Ink, Pen, canvas_map, hex};
use crate::js;
use crate::material::{Mat, mat};
use crate::operators::{self, Operator, Slot};
use crate::scene::geometry::{Batch, WHITE};
use crate::scene::korean_signs::station_font;
use crate::scene::painted::painted;
use crate::geom::v3;

pub struct RoofSign {
    /// Name of the material.
    pub id: &'static str,
    pub name: &'static str,
    pub college: &'static str,
    pub latin: &'static str,
    pub panel: u32,
    pub case: u32,
}
const WIDE: f64 = 6.5;
const HIGH: f64 = 3.2;
const DEEP: f64 = 0.9;
const PANEL: [f64; 2] = [5.7, 2.8];

fn text(p: &Pen, t: &str, y: f64, size: f64, wide: f64, ink: Ink) {
    p.set_font(Font::new(station_font(true, t), 700, size));
    p.set_fill_style(ink);
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.fill_text(t, 512., y, Some(wide));
}
impl RoofSign {
    fn face(&self, b: &Batch) -> [Mat; 2] {
        let (panel, word) = (mat(self.id), mat(&format!("{} operator", self.id)));
        if !b.kit.has(panel) {
            let pale = hex(0xd9dcdf);
            let map = canvas_map(1024., 503., |p, w, h| {
                p.set_fill_style(hex(self.panel));
                p.fill_rect(0., 0., w, h);
                let spread: Vec<String> = self.name.chars().map(String::from).collect();
                text(p, &spread.join(" "), 128., 190., 640., pale);
                text(p, self.college, 300., 108., 720., pale);
                text(p, self.latin, 432., 76., 720., pale);
            });
            painted(&b.kit, self.id, map, 0.9);
            let map = canvas_map(512., 128., |p, w, h| {
                p.set_fill_style(hex(self.case));
                p.fill_rect(0., 0., w, h);
                operators::word(p, Operator::Rail, Slot::WordOnDark, [16., 14., w - 32., h - 28.], hex(0xf4f4f2));
            });
            painted(&b.kit, &format!("{} operator", self.id), map, 0.9);
        }
        b.own_sign(panel);
        b.own_sign(word);
        [panel, word]
    }
    /// `at` is the middle of the lower edge of the box and `yaw` the way it faces,
    /// 0 for +z and a quarter turn for +x.
    pub fn stand(&self, b: &Batch, at: [f64; 3], yaw: f64) {
        let [x, y, z] = at;
        let (s, c) = js::sin_cos(yaw);
        // Along the face, up and out of it.
        let place = |u: f64, v: f64, out: f64| v3(x + u * c + out * s, y + v, z - u * s + out * c);
        let solid = |u: f64, v: f64, out: f64, w: f64, h: f64, l: f64, tone: u32| {
            let p = place(u, v, out);
            b.block(Mat::PAINT, p.x, p.y, p.z, w, h, l, tone, yaw);
        };
        let shoulder = HIGH - 1.;
        solid(0., shoulder / 2., 0., WIDE, shoulder, DEEP, self.case);
        solid(0., (shoulder + HIGH) / 2., 0., PANEL[0] + 0.06, HIGH - shoulder, DEEP, self.case);
        let low = HIGH - PANEL[1] + 0.02;
        let front = DEEP / 2. + 0.14;
        solid(0., low + PANEL[1] / 2., front - 0.08, PANEL[0], PANEL[1], 0.16, self.panel);
        for u in [-2.4, 2.4] {
            solid(u, -0.2, 0., 0.25, 0.4, 0.4, self.case);
        }
        let [panel, word] = self.face(b);
        let quad = |key: Mat, half: f64, low: f64, high: f64, out: f64| {
            let corners = [(-half, low, [0., 0.]), (half, low, [1., 0.]), (half, high, [1., 1.]), (-half, high, [0., 1.])];
            b.quad_uv(key, corners.map(|(u, v, uv)| (place(u, v, out), uv)), WHITE);
        };
        quad(panel, PANEL[0] / 2. - 0.03, low + 0.03, low + PANEL[1] - 0.03, front + 0.012);
        quad(word, 0.72, 0.03, 0.39, DEEP / 2. + 0.012);
    }
}
