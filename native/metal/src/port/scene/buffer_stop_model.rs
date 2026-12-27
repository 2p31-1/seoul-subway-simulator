//! `src/scene/buffer-stop-model.ts`.
use super::buffer_stop::BufferSite;
use super::catenary::dead_end;
use super::geometry::{Batch, WHITE};
use super::props::placing::incheon_stop;
use crate::canvas::{canvas_map, css};
use crate::js::PI;
use crate::material::{Mat, mat};
use crate::seoul::map::l1::seoul_bay;

// Common visual model. SR 도시철도 시스템 일반, fig. 6-11(g) and
// table 8-14: four black wedges on a 400 mm white end-of-track board.
pub(crate) fn finish(b: &Batch, striped: bool) -> Mat {
    let name = if striped { "buffer-stripes" } else { "buffer-marker" };
    let key = mat(name);
    if !b.kit.has(key) {
        let texture = canvas_map(256., if striped { 44. } else { 256. }, |p, w, h| {
            p.set_fill_style(css(if striped { "#edb32d" } else { "#fffef1" }));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(css("#151518"));
            if striped {
                let mut x = -22.;
                while x <= w {
                    p.begin_path();
                    p.move_to(x, h);
                    p.line_to(x + 23., 0.);
                    p.line_to(x + 44., 0.);
                    p.line_to(x + 21., h);
                    p.fill();
                    x += 42.;
                }
            } else {
                p.translate(128., 128.);
                for _ in 0..4 {
                    p.begin_path();
                    p.move_to(0., 0.);
                    p.line_to(-64., -128.);
                    p.line_to(64., -128.);
                    p.fill();
                    p.rotate(PI / 2.);
                }
            }
        });
        super::painted::painted(&b.kit, name, texture, 0.72);
    }
    b.own_sign(key);
    key
}

// d is the leading face of the rubber pads. All hardware is behind it.
// Dimensions and styles of the frames are estimates for the simulation.
pub fn stop(b: &Batch, d: f64, x: f64, dir: f64) {
    let tyre = b.course.line.train.code == "Kj";
    let compact = tyre || b.course.line.code == "Kk";
    let w = if tyre { 1.86 } else { 2.28 };
    let y = if compact { 0.83 } else { 1.03 };
    let at = |a: f64| d + dir * a;
    let yaw = if dir < 0. { PI } else { 0. };
    b.box_(Mat::CEMENT, at(1.15), x, -0.25, w + 0.22, 0.39, 2.22, 0x898a86);
    for side in [-1., 1.] {
        let axis = x + side * if tyre { 0.67 } else { 0.75 };
        b.box_(Mat::STEEL, at(1.14), axis, 0.11, 0.28, 0.22, 2.08, 0x3f4444);
        b.box_(Mat::STEEL, at(0.46), axis, y * 0.5, 0.24, y, 0.24, 0x55595b);
        b.rod(Mat::STEEL, b.coord(at(0.52), axis, y + 0.04), b.coord(at(2.06), axis, 0.18), 0.098, 0x545553, 0.19);
        b.box_(Mat::RUBBER, at(0.089), axis, y, 0.34, 0.4, 0.178, 0x282c2b);
        b.box_(Mat::STEEL, at(0.208), axis, y, 0.43, 0.445, 0.064, 0x6b6b61);
        for row in [0.77, 1.82] {
            b.box_(Mat::PAINT, at(row), axis, 0.213, 0.395, 0.115, 0.13, 0xd2a036);
            for u in [-1., 1.] {
                b.pole(Mat::STEEL, at(row), axis + u * 0.149, 0.284, 0.024, 0.04, 0x77736a);
            }
        }
    }
    b.box_(Mat::STEEL, at(0.395), x, y, w, 0.41, 0.36, 0x333633);
    b.face(finish(b, true), at(0.211), x, y, w - 0.025, 0.37, yaw, WHITE, 0.);
    b.pole(Mat::STEEL, at(0.48), x, y + 0.72, 0.042, 1.21, 0x7c827c);
    b.box_(Mat::STEEL, at(0.48), x, y + 0.68, 0.442, 0.442, 0.081, 0x3a3e3d);
    b.face(finish(b, false), at(0.435), x, y + 0.68, 0.4, 0.4, yaw, WHITE, 0.);
    b.box_(Mat::RUBBER, at(0.47), x, y + 1.08, 0.236, 0.205, 0.156, 0x272825);
    b.box_(Mat::RED, at(0.382), x, y + 1.08, 0.148, 0.106, 0.024, 0xe42118);
}

pub fn end_of_track(b: &Batch, site: BufferSite, gap: f64) {
    let BufferSite { face, dir } = site;
    if seoul_bay(&b.course).is_some() {
        // 선로 하나가 지상에서 끝난다. 실제 차막이의 꼴은 보지 못해, 코레일의 다른 끝에서 본 자갈 무더기로 추정한다.
        incheon_stop(b, face, 0., dir);
        dead_end(b, face + dir * 2.4, dir);
        return;
    }
    stop(b, face, 0., dir);
    stop(b, face, gap, dir);
    let back = face + dir * 2.4;
    if b.course.tunnel(face) {
        b.box_(Mat::CEMENT, back, gap / 2., 2.65, gap + 6.1, 6.64, 0.42, 0x797773);
        b.box_(Mat::STEEL, back - dir * 0.23, gap / 2., 4.48, gap + 5.74, 0.2, 0.15, 0x464441);
    } else if b.course.line.code != "K9" {
        // Seal the end of the elevated deck and return its handrails.
        b.box_(Mat::CEMENT, back, gap / 2., -0.83, gap + 4.36, 1.44, 0.43, 0xaca99d);
        for i in 0..=6 {
            b.pole(Mat::STEEL, back, (gap + 3.7) * i as f64 / 6. - 1.85, 0.49, 0.034, 1.28, 0x6c7679);
        }
        for h in [0.36, 0.72, 1.08] {
            b.box_(Mat::STEEL, back, gap / 2., h, gap + 3.78, 0.057, 0.065, 0x88969b);
        }
    }
}
