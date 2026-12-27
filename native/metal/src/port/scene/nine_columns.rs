//! The columns on the platform of Dangsan on Line 9.
//!
//! They stand in two rows with the escalators between them (24496, 24499,
//! 10121, 20177), round towards the doors and flat towards the middle (10255,
//! 10263). The width is by the scale of the people beside them. The distance
//! from the doors follows from that of the flights and is an estimate.
use super::concourse::rect;
use super::geometry::{Batch, WHITE, WRAP_ANGLE};
use super::korean_signs::station_font;
use super::signs::SignKey;
use super::stations::nine_desk::sign;
use crate::canvas::{Align, Baseline, Font, css};
use crate::geom::Color;
use crate::js::PI;
use crate::material::Mat;

/// Half the width of a column.
pub const HALF_WIDTH: f64 = 0.68;
/// From the middle of the round part to the flat side.
const BACK: f64 = 0.5;

/// How far from the middle of the island the round parts stand, beside flights `span` wide.
pub fn off(span: f64) -> f64 {
    span / 2. + 0.15 + BACK
}

pub struct Column {
    pub d: f64,
    pub x: f64,
    /// The side of the doors.
    pub out: f64,
    pub floor: f64,
    pub height: f64,
    pub paint: Color,
    pub name: SignKey,
}
impl Column {
    pub fn draw(&self, b: &Batch) {
        let &Column { d, x, out, floor: f, height: h, paint, name } = self;
        b.pole(Mat::PAINT, d, x, f + h / 2., HALF_WIDTH, h, paint);
        b.box_(Mat::PAINT, d, x - out * BACK / 2., f + h / 2., BACK, h, 2. * HALF_WIDTH, paint);
        let ring = |key: Mat, y: f64, tall: f64, more: f64, color: u32| {
            let r = HALF_WIDTH + more;
            b.pole(key, d, x, f + y, r, tall, color);
            b.box_(key, d, x - out * (BACK + more) / 2., f + y, BACK + more, tall, 2. * r, color);
        };
        for y in [0.79, 1.46, 2.13] {
            ring(Mat::STEEL, y, 0.014, 0.004, 0x757677);
        }
        ring(Mat::STEEL, 0.05, 0.1, 0.012, 0x98968f);
        ring(Mat::STEEL, 2.8, 0.09, 0.012, 0xbab9b5);
        // A joint down the middle of the flat side.
        b.box_(Mat::STEEL, d, x - out * (BACK + 0.002), f + 1.45, 0.008, 2.6, 0.014, 0x757677);
        // The name towards the doors, flush with the panels: 5389 and 6090.
        let r = HALF_WIDTH + 0.012;
        b.wrap(name, d, x, f + 1.795, r, r * WRAP_ANGLE / 2., out * PI / 2., WHITE);
    }

    /// The dark sheet beside the flights with the way to Line 2, seen from the
    /// middle of the platform. `way` is that of the flights along the line.
    pub fn to_line_two(&self, b: &Batch, way: f64) {
        let &Column { d, x, out, floor: f, .. } = self;
        let (wide, tall) = (1.02, 2.2);
        // Which way the flights lie for those who look at it.
        let right = out * way * b.course.layout_sign(d) < 0.;
        let sheet = sign(b, if right { "dangsan-two-right" } else { "dangsan-two-left" }, 470., 1024., 0.35, |p| {
            let (w, h) = (470., 1024.);
            let write = |text: &str, x: f64, y: f64, size: f64, side: Align| {
                p.set_fill_style(css("#f3f4f5"));
                p.set_font(Font::new(station_font(false, text), 700, size));
                p.set_text_align(side);
                p.set_text_baseline(Baseline::Middle);
                p.fill_text(text, x, y, Some(390.));
            };
            rect(p, "#2b2c34", 0., 0., w, h);
            let at = |u: f64| if right { w - u } else { u };
            p.set_stroke_style(css("#f3f4f5"));
            p.set_line_width(20.);
            p.begin_path();
            p.move_to(at(150.), 250.);
            p.line_to(at(56.), 156.);
            p.move_to(at(56.), 236.);
            p.line_to(at(56.), 156.);
            p.line_to(at(136.), 156.);
            p.stroke();
            let side = if right { Align::Right } else { Align::Left };
            write("갈아타는 곳", at(46.), 330., 74., side);
            write("Transfer", at(46.), 396., 36., side);
            p.set_fill_style(css("#f3f4f5"));
            p.begin_path();
            p.arc(at(132.), 520., 88., 0., PI * 2.);
            p.fill();
            p.set_fill_style(css("#23913f"));
            p.begin_path();
            p.arc(at(132.), 520., 78., 0., PI * 2.);
            p.fill();
            write("2", at(132.), 526., 120., Align::Center);
        });
        // On a flat board in front of the round part, so that it reads from afar.
        let front = d - way * (HALF_WIDTH + 0.03);
        b.box_(Mat::BASE, front, x - out * 0.02, f + 1.24, wide, tall, 0.05, 0x2b2c34);
        b.face(sheet, front - way * 0.028, x - out * 0.02, f + 1.24, wide, tall, if way > 0. { 0. } else { PI }, WHITE, 0.);
    }
}
