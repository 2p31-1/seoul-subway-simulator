//! docs/photo-audit/k1.md, 140 and 141. The two running roads are not
//! necessarily neighbours, nor are they necessarily on the same island.
//! Web aprons supply the plan; canopy sections and heights are estimates.
use super::{
    Frame, LIT, Mesh, Route, Stop, block, hash, inscription, nameplate, offset, strip,
    suspended_sign, track,
};
use crate::mesh::GLASS;

const EDGE: f32 = 1.61;
const GREEN: u32 = 0x537b62;
const STEEL: u32 = 0x657982;

pub(super) struct Face {
    pub edge: f32,
    pub side: f32,
    pub deck: f32,
    centre: f32,
    half: f32,
    fenced: bool,
    number: usize,
}

// Reserve the whole yard for scenery clearance. This frame belongs only
// to Land; never pass it to the track, overhead or train builders.
pub(super) fn clearance(f: Frame, stop: &Stop) -> Frame {
    let mut left = 0_f32;
    let mut right = offset(f);
    for &[l, r, _] in &stop.aprons {
        left = left.min(l - EDGE);
        right = right.max(r + EDGE);
    }
    Frame {
        p: f.at(left, 0., 0.),
        gap: right - left,
        ..f
    }
}

pub(super) fn faces(route: &Route, stop: &Stop) -> Vec<Face> {
    let mut faces = Vec::new();
    let dir = route.dir as f32;
    for &[left, right, fence] in &stop.aprons {
        let half = (right - left) * 0.5;
        // North to south, independent of the cab. A fenced edge is not a
        // second boarding face (notably either side of Sindorim's up road).
        for side in [-dir, dir] {
            if side == -fence {
                continue;
            }
            faces.push(Face {
                edge: if side > 0. { left } else { right },
                side,
                deck: if fence == 0. { half } else { 2. * half },
                centre: (left + right) * 0.5,
                half,
                fenced: fence != 0.,
                number: faces.len() + 1,
            });
        }
    }
    // The common PSD builder reserves road zero for the moving leaves.
    if !faces.is_empty() {
        let active = faces
            .iter()
            .position(|f| (f.edge - stop.side * EDGE).abs() < 0.001)
            .expect("missing boarding face on the running road");
        faces.swap(0, active);
    }
    faces
}

impl Face {
    pub(super) fn bay(
        &self,
        m: &mut Mesh,
        route: &Route,
        stop: &Stop,
        a: Frame,
        b: Frame,
        floor: f32,
        bay: i32,
    ) {
        let s = self.side;
        let q = self.centre;
        let guro = stop.code == "141";
        let axis = self.edge - s * EDGE;
        // Additional yard roads are scenery, never new simulation axes.
        if axis.abs() > 0.01 && (axis - offset(a)).abs() > 0.01 {
            let shift = |f: Frame| Frame {
                p: f.at(axis, 0., 0.),
                ..f
            };
            track(
                m,
                shift(a),
                shift(b),
                0.,
                false,
                hash(bay, self.number as i32),
            );
        }
        let (h, ridge, paint) = if guro {
            (4.77, 5.23, GREEN)
        } else {
            (4.98, 5.54, STEEL)
        };
        let span = self.half + if guro { 0.32 } else { 0.21 };
        let run = |m: &mut Mesh, x, y, w, depth, color| {
            m.beam(a.at(x, y, 0.), b.at(x, y, 0.), w, depth, color);
        };
        // One roof and one post line per physical deck, even where two
        // independently screened faces meet at the ridge.
        if self.fenced || s > 0. {
            if self.fenced {
                let x = q + s * self.half;
                strip(m, a, b, x, x, -0.46, -0.46, 0., floor + 0.46, 0xb6b8b5);
                if guro {
                    for y in [0.38, 0.73, 1.09] {
                        run(m, x, floor + y, 0.05, 0.05, STEEL);
                    }
                    block(m, a, [x, floor + 0.56, 0.], [0.08, 1.12, 0.08], STEEL);
                } else {
                    let height = if self.number == 1 { 3.23 } else { 2.09 };
                    strip(m, a, b, x, x, floor, floor, 0., 1.28, 0xd9dcd7);
                    strip(
                        m,
                        a,
                        b,
                        x,
                        x,
                        floor + 1.28,
                        floor + 1.28,
                        0.,
                        height - 1.28,
                        GLASS | 0xbad1d7,
                    );
                    run(m, x, floor + height, 0.12, 0.08, STEEL);
                    block(
                        m,
                        a,
                        [x, floor + height * 0.5, 0.],
                        [0.15, height, 0.1],
                        STEEL,
                    );
                }
            }
            let post = bay % 2 == 0;
            run(m, q, ridge - 0.16, 0.27, 0.32, paint);
            if post {
                block(
                    m,
                    a,
                    [q, (floor + ridge) * 0.5, 0.],
                    [0.33, ridge - floor, 0.35],
                    if guro { GREEN } else { 0xc2c0b8 },
                );
                block(m, a, [q, floor + 0.22, 0.], [0.41, 0.44, 0.43], STEEL);
            }
            for sign in [-1., 1.] {
                let eave = q + sign * span;
                strip(
                    m,
                    a,
                    b,
                    q,
                    q,
                    ridge,
                    ridge,
                    sign * span,
                    h - ridge,
                    if guro { 0x6587a1 } else { 0x919cac },
                );
                run(m, eave, h - 0.09, 0.1, 0.24, 0x305585);
                run(
                    m,
                    (q + eave) * 0.5,
                    (ridge + h) * 0.5 - 0.07,
                    0.1,
                    0.14,
                    paint,
                );
                let lamp = eave - sign * 1.16;
                run(m, lamp, h - 0.13, 0.2, 0.21, paint);
                block(
                    m,
                    a,
                    [lamp, h - 0.27, 2.5],
                    [0.14, 0.06, 4.57],
                    LIT | 0xeaf5ee,
                );
                let joint = |t, y| a.at(q + sign * t, y, 0.);
                m.beam(
                    joint(0., ridge - 0.12),
                    joint(span, h - 0.12),
                    0.15,
                    0.21,
                    paint,
                );
                if post {
                    m.beam(
                        joint(0., h - 1.),
                        joint(1.66, ridge - 0.33),
                        0.14,
                        0.18,
                        paint,
                    );
                }
                if !guro {
                    // Open triangular web running above the door heads.
                    let x = eave - sign * 0.24;
                    let point = |t, y| a.at(x, y, 0.).lerp(b.at(x, y, 0.), t);
                    run(m, x, h - 0.75, 0.08, 0.08, STEEL);
                    run(m, x, h - 0.08, 0.08, 0.08, STEEL);
                    for j in 0..3 {
                        let t = j as f32 / 3.;
                        let foot = point(t + 1. / 6., h - 0.75);
                        for end in [t, t + 1. / 3.] {
                            m.beam(foot, point(end, h - 0.08), 0.055, 0.055, STEEL);
                        }
                    }
                }
            }
        }
        if bay % 8 == 4 {
            nameplate(m, route, stop, a, q - s * 0.225, s, true);
        }
        let x = self.edge + s * 1.91;
        let mounts = [-1.04, 1.04].map(|dx| {
            let rod = x + dx;
            (rod, ridge - (ridge - h) * (rod - q).abs() / span)
        });
        if bay % 8 == 3 {
            if !super::korail_signs::suspended_sign(
                m,
                route,
                stop,
                a,
                x,
                3.96,
                1.64,
                mounts,
                Some(self.number),
            ) {
                suspended_sign(m, route, stop, a, x, 3.96, 1.64, mounts, false);
            }
        } else if bay % 8 == 6 && guro {
            self.direction_sign(m, a, x, mounts);
        } else if bay % 8 == 7 && axis.abs() < 0.01 {
            // Running road only: the LED carries the real terminus of a
            // served stop. Otherwise keep the fixed printed board.
            if let Some(service) = super::korail_led::running(route, stop) {
                // No platform-number prefix until a photo shows one on this LED;
                // the fixed number plate above stays.
                if guro
                    && self.number == 5
                    && super::korail_led::guro_five_shuttle(
                        m,
                        route,
                        stop,
                        a,
                        [x, 3.92, 2.5],
                        mounts,
                    )
                {
                    // 영등포-bound K1G only; other 5번 services keep `board`.
                } else if guro && self.number == 4 {
                    super::korail_led::board_two_rows(m, a, [x, 3.92, 2.5], mounts, service);
                } else {
                    super::korail_led::board(m, a, [x, 3.92, 2.5], mounts, None, service);
                }
                return;
            }
            // No platform-number prefix: 구로's numbered direction sign is
            // a passage sign, not this hanging board.
            let destination = &route.stops.last().unwrap().name;
            for (rod, top) in mounts {
                m.beam(a.at(rod, 4.21, 2.5), a.at(rod, top, 2.5), 0.05, 0.05, STEEL);
            }
            block(m, a, [x, 3.92, 2.5], [2.65, 0.65, 0.14], 0x172128);
            let text = format!("{}행", destination);
            for sign in [-1., 1.] {
                inscription(
                    m,
                    &text,
                    a.at(x, 3.92, 2.5 - sign * 0.08),
                    a.r * sign,
                    a.up,
                    2.42,
                    0.31,
                    LIT | 0xfeb449,
                );
            }
        }
    }
}

impl Face {
    /// Separate blue signs on 구로's shared island:
    /// https://m.blog.naver.com/overroad89/90144310545 IMG_3801.jpg (2012).
    /// 4번 also in 16.jpg of https://m.blog.naver.com/digmon2001/220030351698.
    /// The old 5번 영등포(종착)·용산(종착) is partly obscured in the 2013
    /// Commons photo 141 Guro Platform 4 and 5.JPG. Use the fixed 영등포(4량)
    /// seen in https://youtu.be/14DGheZFL3c (2023, 0:00 and 0:48), not the LED.
    /// Size, height and the bay are estimates.
    fn direction_sign(&self, m: &mut Mesh, a: Frame, x: f32, mounts: [(f32, f32); 2]) {
        let (number, label, width) = match self.number {
            4 => ("4", "부평·주안·인천", 1.4),
            5 => ("5", "영등포(4량)", 1.12),
            _ => return,
        };
        let s = self.side;
        let y = 3.96;
        for (rod, top) in mounts {
            m.beam(
                a.at(rod, y + 0.24, 2.5),
                a.at(rod, top, 2.5),
                0.04,
                0.04,
                STEEL,
            );
        }
        block(m, a, [x, y, 2.5], [2.4, 0.48, 0.1], 0x1d4f9c);
        for sign in [-1., 1.] {
            // The arrow stays on the track side (-s * a.r) on both faces.
            let lead = sign * s;
            let at = |t: f32| a.at(x + s * t, y, 2.5 - sign * 0.052);
            let right = a.r * sign;
            let head = -0.93;
            inscription(
                m,
                if lead > 0. { "←" } else { "→" },
                at(head),
                right,
                a.up,
                0.3,
                0.3,
                0xffffff,
            );
            // White square frame around the number.
            let c = at(head + 0.4);
            let r = right * 0.17;
            let u = a.up * 0.17;
            let t = 0.025;
            for (p, h, v) in [
                (c + u, r, a.up * t),
                (c - u, r, a.up * t),
                (c + r, right * t, u),
                (c - r, right * t, u),
            ] {
                m.quad(p - h - v, p + h - v, p + h + v, p - h + v, 0xffffff);
            }
            inscription(m, number, c, right, a.up, 0.22, 0.26, 0xffffff);
            inscription(
                m,
                label,
                at(head + 0.65 + width * 0.5),
                right,
                a.up,
                width,
                0.27,
                0xffffff,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Drive, View};
    use glam::Vec3;

    #[test]
    fn boarding_road_and_detached_camera_follow_each_service() {
        let mut checked = 0;
        for route in Route::catalog() {
            for stop in &route.stops {
                // Face order from sindorimAprons / guroPlayer, not screen left/right.
                let (down, up, width) = match (route.code.as_str(), stop.code.as_str()) {
                    ("K1" | "K1S" | "K1D", "140") => (2, 1, [10.55, 11.57]),
                    ("K1G", "140") => (4, 3, [10.78, 10.78]),
                    ("K1", "141") => (4, 2, [7.98, 7.48]),
                    ("K1S" | "K1D", "141") => (3, 1, [7.48, 7.55]),
                    ("K1G", "141") => (9, 5, [8.38, 7.98]),
                    _ => {
                        assert!(stop.aprons.is_empty());
                        continue;
                    }
                };
                checked += 1;
                let yard = faces(&route, stop);
                let active = &yard[0];
                let reverse = route.dir < 0;
                assert_eq!(active.number, if reverse { up } else { down });
                assert!((active.half * 2. - width[reverse as usize]).abs() < 0.001);
                assert_eq!(active.side, stop.side);
                assert_eq!(active.edge, stop.side * EDGE);
                assert_eq!(
                    super::super::platform_side(route.sample(stop.d), stop),
                    stop.side
                );
                for face in &yard {
                    let rail = face.edge - face.side * EDGE;
                    for &[l, r, _] in &stop.aprons {
                        assert!(rail <= l - 1.60 || rail >= r + 1.60);
                    }
                }

                let mut drive = Drive::new(stop);
                drive.view(View::Platform);
                let (eye, _, _) = drive.camera(&route);
                let frame = route.sample(stop.d - stop.length * 0.3);
                let inset = ((eye - frame.p).dot(frame.r) - active.edge) * active.side;
                assert!(inset > 0.4 && inset < active.half - 0.25);
                for mode in [6, 7] {
                    drive.select_camera(&route, mode);
                    let start = drive.camera(&route).0;
                    drive.fly(&route, Vec3::Z, 0.2);
                    assert_eq!(drive.camera_index(), mode);
                    assert!(drive.camera(&route).0.distance(start) > 2.);
                    assert_eq!(drive.position, stop.d as f64);
                    assert_eq!(drive.nearby(&route).unwrap().code, stop.code);
                }
                drive.view(View::Platform);
                assert_eq!(drive.camera(&route).0, eye);
                drive.view(View::Cab);
                drive.select_camera(&route, 7);
                let (eye, look, _) = drive.camera(&route);
                let centre = route.sample(stop.d);
                assert!((eye - centre.p).dot(centre.r).abs() < 7.);
                assert!(look.dot(centre.f) > 0.65 && look.y < -0.4);
            }
        }
        assert_eq!(checked, 16);
    }

    #[test]
    fn one_canopy_per_apron_and_signs_per_face() {
        for route in Route::catalog() {
            for stop in route.stops.iter().filter(|s| !s.aprons.is_empty()) {
                let mut m = Mesh::default();
                assert!(super::super::station(&mut m, &route, stop));
                let mut roofs = 0;
                let mut signs = 0;
                let mut directions = 0;
                let mut boards = 0;
                for quad in m.vertices.chunks_exact(4) {
                    let words: &[u32] = bytemuck::cast_slice(&quad[..1]);
                    match words[6] {
                        0x77766f | 0x8b9493 => panic!("generic roof at {}", stop.name),
                        0x6587a1 | 0x919cac => roofs += 1,
                        0x22272e => signs += 1,
                        0x1d4f9c => directions += 1,
                        0x172128 => boards += 1,
                        _ => {}
                    }
                }
                let bays = (stop.length / 5.).round() as usize;
                assert_eq!(roofs, 2 * bays * stop.aprons.len());
                assert_eq!(
                    signs,
                    6 * (3..bays).step_by(8).count() * faces(&route, stop).len()
                );
                assert_eq!(boards, 6 * (7..bays).step_by(8).count());
                let numbered_faces = if stop.code == "141" { 2 } else { 0 };
                assert_eq!(
                    directions,
                    6 * (6..bays).step_by(8).count() * numbered_faces
                );
            }
        }
    }
}
