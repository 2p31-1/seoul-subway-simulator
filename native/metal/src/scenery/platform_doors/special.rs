//! Doorways cut into the surveyed walls. Keep the existing headers, end
//! returns and columns in the station modules; don't add a generic PSD.
use super::super::{Frame, Mesh, REFLECT, Route, STEEL, Stop, block, k2_konkuk, offset, strip};
use super::positions;
use crate::mesh::PLATFORM_GLASS;

const FLOOR: f32 = 1.13;

struct Profile {
    top: f32,
    sill: f32,
    half: f32,
    glass: u32,
    metal: u32,
    stripe: Option<(f32, f32, u32)>,
    railing: bool,
}

fn profile(route: &Route, stop: &Stop) -> Option<Profile> {
    Some(match (route.code.as_str(), stop.code.as_str()) {
        // Commons 212_KonUniv_Platform_Clockwise.JPG: yellow shoes and
        // thin top bars slide with the glass, below the 1.65 m railing.
        ("K2", "212") => Profile {
            top: FLOOR + 1.65,
            sill: 0.27,
            half: 0.8,
            glass: PLATFORM_GLASS | 0x413e40,
            metal: 0xe6e4dc,
            stripe: None,
            railing: true,
        },
        // Incheon-Rapid-Transit-1-Gyeyang-station-platform.jpg
        ("Ka", "I110") => Profile {
            top: 3.46,
            sill: 0.14,
            half: 0.82,
            glass: PLATFORM_GLASS | 0x91abae,
            metal: 0xc4c9c8,
            stripe: Some((2.53, 0.11, 0x4066a9)),
            railing: false,
        },
        // 202403 AREX Local Platform 1,2 of Incheon International Airport Terminal 1 Station.jpg
        ("Ke", "A10") => Profile {
            top: 3.43,
            sill: 0.12,
            half: 0.825,
            glass: PLATFORM_GLASS | 0xaab9bd,
            metal: REFLECT | 0xb9b9b6,
            stripe: Some((2.3135, 0.047, 0xb36c69)),
            railing: false,
        },
        // 20240330 gtx 수서역 승강장.jpg
        ("KoS", "X108") => Profile {
            top: 3.36,
            sill: 0.11,
            half: 0.882,
            glass: PLATFORM_GLASS | 0x9fa6ac,
            metal: REFLECT | STEEL,
            stripe: None,
            railing: false,
        },
        _ => return None,
    })
}

pub(in crate::scenery) fn install(m: &mut Mesh, route: &Route, stop: &Stop) {
    let p = profile(route, stop).expect("dedicated station door profile");
    let end = |sign: f32| {
        let d = stop.d + sign * stop.length * 0.5;
        if p.railing {
            (d / 5.).round() * 5.
        } else if route.code == "Ka" {
            d - sign * 0.92 // service gate
        } else {
            d
        }
    };
    for active in [true, false] {
        let side = if active { stop.side } else { -stop.side };
        let frame = |d| {
            let f = route.sample(d);
            let rail = if active { 0. } else { offset(f) };
            Frame {
                p: f.at(rail + side * 1.77, 0., 0.),
                ..f
            }
        };
        let mut cursor = end(-1.);
        for d in positions(route, stop) {
            let fixed_end = if p.railing { 1.64 } else { p.half };
            p.fixed(m, frame(cursor), frame(d - fixed_end));
            cursor = d + fixed_end;
            let f = frame(d);
            if p.railing {
                k2_konkuk::door(m, f, 0., FLOOR, side);
            } else {
                for sign in [-1., 1.] {
                    block(
                        m,
                        f,
                        [0., (FLOOR + p.top) * 0.5, sign * (p.half + 0.05)],
                        [0.13, p.top - FLOOR, 0.1],
                        p.metal,
                    );
                }
            }
            if !active || !stop.serve {
                p.pair(m, f, side, 0.);
            }
        }
        p.fixed(m, frame(cursor), frame(end(1.)));
    }
}

pub(super) fn leaves(m: &mut Mesh, route: &Route, stop: &Stop, opening: f32) -> bool {
    let Some(p) = profile(route, stop) else {
        return false;
    };
    for d in positions(route, stop) {
        let mut f = route.sample(d);
        f.p = f.at(stop.side * 1.77, 0., 0.);
        p.pair(m, f, stop.side, opening);
    }
    true
}

impl Profile {
    fn fixed(&self, m: &mut Mesh, a: Frame, b: Frame) {
        if self.railing {
            k2_konkuk::screens(m, a, b, 0., FLOOR);
            return;
        }
        let y = FLOOR + self.sill;
        strip(m, a, b, 0., 0., FLOOR, FLOOR, 0., self.sill, self.metal);
        strip(m, a, b, 0., 0., y, y, 0., self.top - y, self.glass);
        if let Some((mid, h, color)) = self.stripe {
            for x in [-0.012, 0.012] {
                strip(m, a, b, x, x, mid - h * 0.5, mid - h * 0.5, 0., h, color);
            }
        }
    }

    fn pair(&self, m: &mut Mesh, f: Frame, side: f32, opening: f32) {
        if self.railing {
            k2_konkuk::leaves(m, f, FLOOR, opening);
            return;
        }
        let x = side * 0.045;
        let bottom = FLOOR + self.sill;
        let top = self.top;
        let width = self.half;
        for sign in [-1., 1.] {
            let z = |u| sign * width * (opening + u);
            let point = |u, y| f.at(x, y, z(u));
            m.quad(
                point(0., bottom),
                point(1., bottom),
                point(1., top),
                point(0., top),
                self.glass,
            );
            for u in [0.025, 0.975] {
                block(
                    m,
                    f,
                    [x, (bottom + top) * 0.5, z(u)],
                    [0.039, top - bottom, width * 0.05],
                    super::SEAL,
                );
            }
            let metal = self.metal;
            block(
                m,
                f,
                [x, FLOOR + self.sill * 0.5, z(0.5)],
                [0.046, self.sill, width],
                metal,
            );
            block(m, f, [x, top - 0.032, z(0.5)], [0.047, 0.064, width], metal);
            if let Some((mid, h, color)) = self.stripe {
                block(m, f, [x, mid, z(0.5)], [0.028, h, width * 0.95], color);
            }
        }
    }
}
