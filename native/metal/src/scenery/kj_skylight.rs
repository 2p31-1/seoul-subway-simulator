//! U112, U113 and U117: platform and window photos in docs/photo-audit/light-rail.md.
//! Bay spacing and the continuation across the far track are estimates.
use super::{Frame, LIT, Mesh, OUTDOOR_ROOF as TOP, Route, Stop, block, level, offset, strip};
use crate::mesh::GLASS;

const BLUE: u32 = 0x46779d;
const FRAME: u32 = 0xb6c2c7;
const WINDOW: u32 = GLASS | 0xaccbd5;
const SKY: u32 = GLASS | 0xbbdef6;

#[derive(Clone, Copy)]
pub(super) enum Hall {
    Beomgol,
    Uijeongbu,
    Jungang,
}

impl Hall {
    pub(super) fn at(route: &str, stop: &str) -> Option<Self> {
        match (route, stop) {
            ("Kj" | "KjD", "U112") => Some(Self::Beomgol),
            ("Kj" | "KjD", "U113") => Some(Self::Uijeongbu),
            ("Kj" | "KjD", "U117") => Some(Self::Jungang),
            _ => None,
        }
    }

    pub(super) fn bay(
        self,
        m: &mut Mesh,
        a: Frame,
        b: Frame,
        edge: f32,
        s: f32,
        deck: f32,
        floor: f32,
        post: bool,
        last: bool,
    ) {
        let x = |u| edge + s * u;
        let at = |u, y, t| a.at(x(u), y, 0.).lerp(b.at(x(u), y, 0.), t);
        let rail = |m: &mut Mesh, u, y, w, h, color| {
            m.beam(at(u, y, 0.), at(u, y, 1.), w, h, color);
        };

        // Both halves meet at the track midpoint. Only the strip above the
        // screen line is glazed; the aisle soffit and central spine are solid.
        let (left, right, panes) = match self {
            Self::Beomgol => (-1.25, 2.35, 3),
            Self::Uijeongbu => (-1.25, 2.95, 3),
            Self::Jungang => (-1.85, 2.95, 6),
        };
        m.quad(
            a.at(offset(a) * 0.5, TOP, 0.),
            b.at(offset(b) * 0.5, TOP, 0.),
            at(left, TOP, 1.),
            at(left, TOP, 0.),
            0x939ba0,
        );
        level(m, a, b, x(left), x(right), TOP, SKY);
        level(m, a, b, x(right), x(deck), TOP, 0xc4c9c9);
        for i in 0..=panes {
            let u = left + (right - left) * i as f32 / panes as f32;
            rail(m, u, TOP - 0.04, 0.09, 0.13, BLUE);
        }
        for i in 1..panes {
            let t = i as f32 / panes as f32;
            m.beam(
                at(left, TOP - 0.12, t),
                at(right, TOP - 0.12, t),
                0.09,
                0.15,
                BLUE,
            );
        }
        for f in [a, b].into_iter().take(if last { 2 } else { 1 }) {
            m.beam(
                f.at(offset(f) * 0.5, TOP - 0.18, 0.),
                f.at(x(deck), TOP - 0.18, 0.),
                0.23,
                0.36,
                BLUE,
            );
            block(
                m,
                f,
                [x(deck - 0.18), (TOP + floor) / 2., 0.],
                [0.38, TOP - floor, 0.45],
                FRAME,
            );
        }
        rail(m, 3.31, TOP - 0.39, 0.22, 0.1, 0x49545c);
        m.beam(
            at(3.31, TOP - 0.48, 0.05),
            at(3.31, TOP - 0.48, 0.95),
            0.16,
            0.08,
            LIT | 0xf1faf5,
        );

        // Blue braces are outside the curtain wall. Jungang's lower awning
        // sash tilts out independently of the overhead glazing.
        let sill = floor + 1.;
        let transom = sill + 0.64;
        let tilt = if matches!(self, Self::Jungang) {
            0.16
        } else {
            0.
        };
        strip(
            m,
            a,
            b,
            x(deck + tilt),
            x(deck + tilt),
            sill,
            sill,
            -s * tilt,
            transom - sill,
            WINDOW,
        );
        strip(
            m,
            a,
            b,
            x(deck),
            x(deck),
            transom,
            transom,
            0.,
            TOP - transom,
            WINDOW,
        );
        for t in [0.25, 0.5, 0.75] {
            m.beam(
                at(deck + tilt, sill, t),
                at(deck, transom, t),
                0.07,
                0.07,
                FRAME,
            );
            m.beam(at(deck, transom, t), at(deck, TOP, t), 0.07, 0.07, FRAME);
        }
        for (u, y) in [(deck + tilt, sill), (deck, transom), (deck, TOP - 0.55)] {
            rail(m, u, y, 0.1, 0.09, FRAME);
        }
        let (lo, hi) = if post { (0., 1.) } else { (1., 0.) };
        m.beam(
            at(deck + 0.14 + tilt, sill, lo),
            at(deck + 0.14, TOP, hi),
            0.21,
            0.21,
            BLUE,
        );
    }
}

pub(super) fn post_sign(m: &mut Mesh, route: &Route, stop: &Stop, f: Frame, wall: f32, s: f32) {
    let x = wall - s * 0.39;
    block(m, f, [x, 2.89, 0.], [0.05, 1.98, 0.38], 0x68262b);
    let label = |m: &mut Mesh, text: &str, y, h| {
        crate::fonts::lettering(
            m,
            crate::fonts::station(&route.code, false),
            text,
            f.at(x - s * 0.03, y, 0.),
            -f.f * s,
            f.up,
            0.28,
            h,
            0xfff8eb,
            24.,
        );
    };
    label(m, &stop.code, 3.68, 0.11);
    let pitch = 1.5 / stop.name.chars().count() as f32;
    for (i, ch) in stop.name.chars().enumerate() {
        label(
            m,
            &ch.to_string(),
            3.52 - (i as f32 + 0.5) * pitch,
            pitch * 0.8,
        );
    }
}

// Keep the longitudinal service gate. The transverse glass door starts
// beside its end post, with no generic railing through the doorway.
pub(super) fn end_wall(m: &mut Mesh, f: Frame, panel: f32, wall: f32, floor: f32) {
    let at = |x, y| f.at(x, y, 0.);
    let jamb = panel + (wall - panel).signum() * 1.14;
    let head = 3.9;
    for (l, r, low, high, color) in [
        (panel, jamb, floor, head, WINDOW),
        (jamb, wall, floor, head, 0xd1d7d9),
        (panel, wall, head, TOP, WINDOW),
    ] {
        m.quad(at(l, low), at(r, low), at(r, high), at(l, high), color);
    }
    for x in [panel, jamb, (jamb + wall) * 0.5] {
        m.beam(
            at(x, if x == jamb { floor } else { head }),
            at(x, TOP),
            0.11,
            0.11,
            FRAME,
        );
    }
    for y in [floor + 0.09, floor + 1., head - 0.09] {
        m.beam(at(panel, y), at(jamb, y), 0.08, 0.08, 0x414b52);
    }
    m.beam(at(panel, head), at(wall, head), 0.16, 0.16, FRAME);
}

#[test]
fn glazed_bays_replace_the_generic_canopy_on_both_services() {
    use super::station;

    let mut runs = 0;
    for route in Route::catalog() {
        for stop in &route.stops {
            let expected = matches!(route.code.as_str(), "Kj" | "KjD")
                && matches!(stop.code.as_str(), "U112" | "U113" | "U117");
            assert_eq!(Hall::at(&route.code, &stop.code).is_some(), expected);
            if !expected {
                continue;
            }
            runs += 1;
            let mut m = Mesh::default();
            assert!(station(&mut m, &route, stop));
            let start = ((stop.d - stop.length / 2.) / 5.).round();
            let end = ((stop.d + stop.length / 2.) / 5.).round();
            let bays = (end - start) as usize;
            let mut sky = 0;
            let mut windows = 0;
            for quad in m.vertices.chunks_exact(4) {
                let words: &[u32] = bytemuck::cast_slice(&quad[..1]);
                match words[6] {
                    SKY => sky += 1,
                    WINDOW => windows += 1,
                    0x8b9493 | 0x698792 => panic!("default canopy or side panel at {}", stop.name),
                    _ => {}
                }
            }
            assert_eq!(sky, 2 * bays);
            // Two lights per side bay and two glazed panels at each of four ends.
            assert_eq!(windows, 4 * bays + 8);
        }
    }
    assert_eq!(runs, 12);
}
