//! The ticket halls of the airport maglev at 102 to 106, on the floor below the
//! platforms. They fill the end of the white box of maglev_body.rs that the
//! escalators lead to. Numbers are photographs in the ledger. 101 has its
//! gates on the platform itself (20090, 43822, 52908) and no hall below.
//! Colours and what stands there are read from the photographs. The length, the
//! places along the walls and all sizes are estimates.
use super::bridge_hall::end_hall;
use super::hall_fittings::print;
use super::line2_halls::Upper;
use super::maglev::{form, maglev_stop};
use crate::canvas::{Pen, css};
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, MOUTH_WIDTH, keep_hall, rect, write};
use crate::scene::geometry::*;
use crate::scene::open_station::{Apron, well_centre};
use crate::scene::platform_access::UNDERPASS_DROP;
use crate::scene::platform_finish::finish_materials;

/// Underside of the box, below the floor of the hall.
pub const SHELL_FLOOR: f64 = -5.25;
/// From the middle of the stairs to the doors at their foot, and along the steps.
const FOOT: f64 = 6.82;
const RUN: f64 = 13.82;
/// Between the walls of the hall and those of the box.
const INSET: f64 = 0.35;
/// The girders end 2.02 m below the rails, just over this ceiling.
const HIGH: f64 = 2.9;

pub fn here(line: &str) -> bool {
    !WEB_LOOK && line == "Kp"
}
/// Whether a point of the line lies over the box. Its girders rest on the walls
/// there, so no pier goes up through the hall.
pub fn in_shell(c: &Course, d: f64) -> bool {
    here(&c.line.code)
        && c.stations.iter().any(|st| {
            let t = (d - st.d) * c.dir;
            form(&st.stop.code).is_some_and(|form| t > form.from - 1. && t < form.to + 1.)
        })
}
/// The hall ahead of the foot of the stairs, cut short at the end wall.
pub fn plan(c: &Course, st: &Platform, aprons: &[Apron], f: f64, access: f64) {
    if WEB_LOOK || !maglev_stop(c, st) {
        return;
    }
    let Some(form) = form(&st.stop.code) else { return };
    let at = access + FOOT;
    let length = st.d + (if c.dir > 0. { form.to } else { -form.from }) - at;
    let left = js::min_of(aprons.iter().map(|p| p.left)) + INSET;
    let right = js::max_of(aprons.iter().map(|p| p.right)) - INSET;
    let stairs: Vec<f64> = aprons.iter().map(|p| well_centre(c, st, p.left, p.right)).collect();
    // The box of Government Complex is shorter than the common plan allows.
    let Some(hall) = end_hall(at, 1., js::max(length, 17.), left, right, &stairs, RUN, Some(f - UNDERPASS_DROP), 2.3) else { return };
    let gate = hall.a + js::min(8.6, (length - 2.6) * 0.36);
    let z = js::min(gate + 17.5, at + length - 2.3);
    keep_hall(c, st, Hall { gate, z, high: Some(HIGH), ..hall });
}

/// What the common plan of the halls does not have.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !here(&b.course.line.code) || !upper.hall.under {
        return;
    }
    let hall = upper.hall;
    // The tiles of the columns, which stations in the open do without.
    finish_materials(&b.kit);
    ceiling(b, hall, upper.top);
    if id == "105" {
        // Two dark strips lead in between the gates (43221).
        for x in [0.4, 0.45].map(|e| hall.left + (hall.right - hall.left) * e) {
            b.sweep(Mat::BASE, hall.a + 0.6, hall.z - 0.8, &[P(x - 0.17, hall.y + 0.006), P(x + 0.17, hall.y + 0.006)], 0x3a393b, 1., 3.2);
        }
    }
    let fits = |d: f64, half: f64| d + half < hall.z - 0.05 && (upper.bare)(d, half, 0);
    if fits(hall.gate + 3.5, 0.7) {
        flights(b, hall, hall.gate + 3.5);
    }
    if fits(hall.gate + 4.9, 0.4) {
        kiosk(b, hall, hall.gate + 4.9);
    }
    if fits(hall.gate + 6.1, 1.1) {
        route(b, hall, hall.gate + 6.1);
    }
    doors(b, hall);
}
/// Ochre panels here and there between the lamps (6453, 6442, 6546, 44096, 44104).
fn ceiling(b: &Batch, hall: &Hall, top: f64) {
    let wide = hall.right - hall.left;
    let rows = js::max(3., js::round(wide / 3.4));
    let first = -js::floor((hall.gate - hall.a - 2.4) / 3.);
    for k in js::range_to(first, js::floor((hall.z - hall.gate - 2.4) / 3.)) {
        let d = hall.gate + 1.5 + k * 3.;
        for i in js::range(0., rows) {
            if (k + i * 2.).rem_euclid(3.) != 0. {
                continue;
            }
            let x = hall.left + wide * (i + 0.5) / rows;
            b.sweep(Mat::PAINT, d - 0.6, d + 0.6, &[P(x - 0.9, top - 0.006), P(x + 0.9, top - 0.006)], tint(0xb9a469, 1.4), 1., 3.2);
        }
    }
}
/// Arrivals and departures on two screens in a blue frame over a grey foot
/// (43222, 43785, 44104). The rows are made up.
fn flights(b: &Batch, hall: &Hall, d: f64) {
    let (x, y) = (hall.left, hall.y);
    b.box_(Mat::PAINT, d, x + 0.24, y + 0.42, 0.44, 0.84, 1.24, 0x9b9da1);
    b.box_(Mat::PAINT, d, x + 0.23, y + 1.44, 0.42, 1.2, 1.24, 0x3d6fc0);
    for h in [0.24, 0.46, 0.68] {
        b.box_(Mat::RUBBER, d, x + 0.462, y + h, 0.006, 0.012, 1.24, 0x5f6266);
    }
    let front = print(b, "Maglev hall flights", 496., 480., 1., |p| {
        rect(p, "#3d6fc0", 0., 0., 496., 480.);
        for (x, text, ink) in [(20., "도착", "#b8455c"), (260., "출발", "#4d86c8")] {
            write(p, text, x + 108., 38., 40., 180., "#fff", 700);
            rect(p, "#eef2f6", x, 76., 216., 384.);
            for i in 0..14 {
                let y = 84. + f64::from(i) * 26.5;
                rect(p, ink, x + 8., y, 200., 20.);
                for (u, w) in [(14., 34.), (58., 62.), (132., 30.), (172., 28.)] {
                    rect(p, "#f3f5f7", x + u, y + 7., w, 6.);
                }
            }
        }
    });
    b.face(front, d, x + 0.444, y + 1.44, 1.2, 1.16, HALF, WHITE, 0.);
}
/// A tilted screen on a grey foot with a question mark in a yellow ring (43785, 44104).
fn kiosk(b: &Batch, hall: &Hall, d: f64) {
    let (x, y) = (hall.left, hall.y);
    b.box_(Mat::PAINT, d, x + 0.34, y + 0.03, 0.56, 0.06, 0.66, 0x3c3f43);
    b.box_(Mat::PAINT, d, x + 0.3, y + 0.44, 0.34, 0.8, 0.46, 0x55595e);
    b.box_r(Mat::PAINT, d, x + 0.34, y + 1.06, 0.07, 0.5, 0.74, 0xb9bcbf, 0., 0., 0.5);
    let mark = print(b, "Maglev hall question", 128., 128., 0.95, |p| {
        rect(p, "#55595e", 0., 0., 128., 128.);
        p.set_stroke_style(css("#e8b82c"));
        p.set_line_width(10.);
        p.begin_path();
        p.arc(64., 64., 48., 0., PI * 2.);
        p.stroke();
        write(p, "?", 64., 68., 76., 70., "#e8b82c", 700);
    });
    b.face(mark, d, x + 0.474, y + 0.5, 0.3, 0.3, HALF, WHITE, 0.);
}
/// White board with the stops along an orange line (43222, 44104). The mark of
/// the operator is left out.
fn route(b: &Batch, hall: &Hall, d: f64) {
    let (x, y) = (hall.left, hall.y + 2.05);
    // Trains of either direction see the stops in the same order.
    let mut names: Vec<String> = b.course.stations.iter().map(|st| st.stop.name.to_string()).collect();
    if b.course.dir < 0. {
        names.reverse();
    }
    let key = print(b, "Maglev hall route", 1024., 360., 0.95, |p| draw_route(p, &names));
    b.box_(Mat::STEEL, d, x + 0.02, y, 0.04, 0.74, 2.06, 0xc4c7c9);
    b.face(key, d, x + 0.044, y, 2., 0.7, HALF, WHITE, 0.);
}
fn draw_route(p: &Pen, names: &[String]) {
    rect(p, "#f4f5f5", 0., 0., 1024., 360.);
    write(p, "인천공항 자기부상철도", 512., 62., 46., 700., "#26408a", 700);
    rect(p, "#d9742c", 90., 184., 844., 14.);
    let step = 844. / js::max(1., names.len() as f64 - 1.);
    for (i, name) in names.iter().enumerate() {
        let x = 90. + step * i as f64;
        for (r, ink) in [(17., "#d9742c"), (10., "#ffffff")] {
            p.set_fill_style(css(ink));
            p.begin_path();
            p.arc(x, 191., r, 0., PI * 2.);
            p.fill();
        }
        write(p, name, x, 250., 27., step - 12., "#2b2d31", 700);
    }
}
/// Green glass in steel frames with a pale blue band closes both ways out
/// (44088, 44098, 43219, 43787, 44036). It hides the blank end of the lobby.
fn doors(b: &Batch, hall: &Hall) {
    let key = print(b, "Maglev hall doors", 560., 460., 0.9, |p| {
        rect(p, "#1f4f49", 0., 0., 560., 460.);
        rect(p, "#8fb7b4", 0., 60., 560., 90.);
        rect(p, "#4f827c", 0., 150., 560., 70.);
        for x in [60., 330.] {
            rect(p, "#b9d6d2", x, 72., 120., 60.);
        }
        rect(p, "#55a8e0", 0., 252., 560., 24.);
        for x in [0., 136., 272., 408., 548.] {
            rect(p, "#c3c7c8", x, 0., 12., 460.);
        }
        rect(p, "#e4e7e8", 264., 90., 8., 300.);
        rect(p, "#e4e7e8", 288., 90., 8., 300.);
        for y in [0., 44., 446.] {
            rect(p, "#c3c7c8", 0., y, 560., 14.);
        }
    });
    for x in hall.mouths {
        b.face(key, hall.z + hall.mouth_run() - 0.045, x, hall.y + 1.15, MOUTH_WIDTH - 0.02, 2.3, 0., WHITE, 0.);
    }
}
