//! Surveyed full-height screens only. `run` receives the existing face sampler
//! and active-road decision; `leaf` receives the same travel (metres) as the
//! generic leaf. Neither decides where to install screens.
use super::{
    Frame, GATE, GLASS, LEAF, LIT, Mesh, Range, Route, SEAL, Stop, block, positions, strip,
};

const TOP: f32 = 3.45;
const SILVER: u32 = 0xc6c8c5;
const CHARCOAL: u32 = 0x393c43;
const WHITE: u32 = 0xf2f2ef;
const YELLOW: u32 = 0xffcf43;
const RED: u32 = 0xd93232;

#[derive(Clone, Copy)]
enum Finish {
    Split,
    Songtan,
    Namyeong,
    Downtown,
    Jongno5,
    Guui,
    Bongcheon,
    Sinseol,
}

// Commons filenames/dates keyed by station in docs/photo-audit/{k1,k2}.md.
// Dimensions, glass tint and back faces are estimates; signs are colour
// blocks, not transcriptions. Unseen platforms and later refits unverified.
fn finish(line: &str, station: &str) -> Option<Finish> {
    use Finish::*;
    Some(match (line, station) {
        // KORAIL surface: 143 개봉 2024-09-14. Split fixed sash and
        // yellow warning, single-light sliding pair. 117 녹천 2018-11-26,
        // 119 광운대 2018-11-22 and 123 회기 2026-08-01 show the same
        // mid-rail; warning detail on those three is an estimate.
        ("K1", "143") | ("K1" | "K1S" | "K1D", "117" | "119" | "123") => Split,
        // P162 송탄역_승강장_스크린도어.jpg 2026-09-16: white head,
        // deep blue station/division panels. Lower sash not confirmed.
        ("K1S", "P162") => Songtan,
        // 134 남영 Q137143_Namyeong_A01.JPG 2014-12-16: tall lights,
        // blue marks on clear glass rather than the split sash at 143.
        ("K1" | "K1S" | "K1D", "134") => Namyeong,
        // Seoul Metro subway, NOT a KORAIL underground preset. 124 청량리
        // 2019-10-23, 131 종각 2024-04-13: dark uprights, white fascia,
        // fine navy rule and gap warning. YouTube Oz-9dZBRG4E
        // 02:21:00–02:21:40 (131 vicinity, recording date unknown):
        // strong green cast through train glass; do not bake it into the PSD.
        // K1G P144-1 has no installation; no KORAIL subway face inferred.
        ("K1" | "K1S" | "K1D", "124" | "131") => Downtown,
        // 129 종로5가 2021-10-16: bright top light and dark waist strip.
        ("K1" | "K1S" | "K1D", "129") => Jongno5,
        // 213 Seoul-metro-213-Guui-station-platform-20181122-094816.jpg.
        // YouTube F3u_jO7YET8 (2026-09-29, 01:44 vs 04:12): compare
        // low edge at 212 with continuous high head at 213. Czq8wWoXfYY
        // (2022-10-07, 00:03–00:12) has a colour shift on departure;
        // use the platform photo for the red/yellow markings.
        // 212 건대입구 2025-07-08 is a low railing: leave its 1.65 m
        // hood, shorter stroke and yellow shoes entirely to special.rs.
        ("K2", "213") => Guui,
        // 229 봉천 2021-04-11 black head and continuous light;
        // 211-4 신설동 2018-11-22 reddish brown band below white lighting.
        ("K2", "229") => Bongcheon,
        ("K2S", "211-4") => Sinseol,
        _ => return None,
    })
}

impl Finish {
    fn frame(self) -> u32 {
        match self {
            Self::Split | Self::Songtan | Self::Namyeong => SILVER,
            Self::Guui => 0x454850,
            _ => CHARCOAL,
        }
    }

    fn header(self, m: &mut Mesh, a: Frame, b: Frame) {
        // These are contiguous faces, not decals on a second generic box.
        let (body, accent, start, height) = match self {
            Self::Split => (SILVER, 0x747a80, 3.82, 0.018),
            Self::Songtan => (WHITE, 0x255694, 3.49, 0.063),
            Self::Namyeong => (0xd2cec6, 0x686969, 3.75, 0.014),
            Self::Downtown => (WHITE, 0x243d77, 3.55, 0.028),
            Self::Jongno5 => (WHITE, LIT | WHITE, 3.76, 0.11),
            Self::Guui => (0xeeeeec, 0x348364, 3.79, 0.042),
            Self::Bongcheon => (0x29292e, LIT | WHITE, 3.79, 0.08),
            Self::Sinseol => (0x75453e, LIT | WHITE, 3.78, 0.09),
        };
        for x in [-0.10, 0.10] {
            for (y, h, color) in [
                (TOP, 0.035, self.frame()),
                (TOP + 0.035, start - TOP - 0.035, body),
                (start, height, accent),
                (start + height, 3.9 - start - height, body),
            ] {
                strip(m, a, b, x, x, y, y, 0., h, color);
            }
        }
        for y in [TOP, 3.9] {
            strip(m, a, b, -0.10, -0.10, y, y, 0.20, 0., 0x697275);
        }
    }

    fn fixed(self, m: &mut Mesh, a: Frame, b: Frame, floor: f32) {
        let rail = |m: &mut Mesh, y, h, color| strip(m, a, b, 0., 0., y, y, 0., h, color);
        let sill = floor + 0.18;
        rail(m, floor, 0.14, SILVER);
        rail(m, floor + 0.14, 0.04, SEAL);
        rail(m, TOP - 0.06, 0.06, SEAL);
        let glass = GLASS | 0xabc9c6;
        let waist = floor + 1.10;
        if matches!(self, Self::Split) {
            rail(m, sill, waist - sill, glass);
            rail(m, waist, 0.035, SEAL);
            rail(m, waist + 0.035, 0.075, SILVER);
            rail(m, waist + 0.11, 0.035, SEAL);
            rail(m, waist + 0.145, TOP - 0.06 - waist - 0.145, glass);
        } else {
            rail(m, sill, TOP - 0.06 - sill, glass);
        }
        let badge = |m: &mut Mesh, fraction: f32, y, h, color| {
            let point = |t, y| a.at(0., y, 0.).lerp(b.at(0., y, 0.), t);
            // Printed directly in the glazing plane (opaque pass first).
            let l = 0.5 - fraction * 0.5;
            let r = 1. - l;
            m.quad(
                point(l, y),
                point(r, y),
                point(r, y + h),
                point(l, y + h),
                color,
            );
        };
        match self {
            Self::Split => {
                badge(m, 0.78, sill + 0.045, 0.102, 0xe6bd55);
                badge(m, 0.84, waist - 0.126, 0.042, 0xa25450);
            }
            Self::Songtan => badge(m, 0.72, TOP - 0.32, 0.20, 0x255694),
            Self::Namyeong => badge(m, 0.38, waist, 0.078, 0x3274a9),
            Self::Downtown => {
                badge(m, 0.92, waist, 0.063, CHARCOAL);
                badge(m, 0.74, waist + 0.28, 0.065, 0x38373e);
                badge(m, 0.48, waist + 0.345, 0.052, YELLOW);
                badge(m, 0.74, waist + 0.397, 0.078, 0x38373e);
            }
            Self::Guui => badge(m, 0.95, waist + 0.06, 0.11, 0x777e90),
            _ => badge(m, 0.93, waist, 0.065, CHARCOAL),
        }
    }

    fn leaf(self, m: &mut Mesh, f: Frame, side: f32, floor: f32, sign: f32, slide: f32) {
        let x = side * 0.082;
        let z = |u| sign * (slide + u);
        let h = TOP - floor;
        let mid = z(LEAF * 0.5);
        for edge in [0.031, LEAF - 0.031] {
            block(
                m,
                f,
                [x, floor + h * 0.5, z(edge)],
                [0.05, h, 0.062],
                self.frame(),
            );
        }
        for (y, height, color) in [
            (0., 0.15, SILVER),
            (0.15, 0.05, SEAL),
            (h - 0.07, 0.07, SEAL),
        ] {
            block(
                m,
                f,
                [x, floor + y + height * 0.5, mid],
                [0.044, height, LEAF - 0.124],
                color,
            );
        }
        let panel = |m: &mut Mesh, width, y, height, color| {
            let point = |u, v| f.at(x, floor + v, z(u));
            let l = (LEAF - width) * 0.5;
            let r = LEAF - l;
            m.quad(
                point(l, y),
                point(r, y),
                point(r, y + height),
                point(l, y + height),
                color,
            );
        };
        panel(m, LEAF - 0.124, 0.20, h - 0.27, GLASS | 0x99b9c3);
        match self {
            Self::Split => {
                panel(m, 0.78, 1.97, 0.117, YELLOW);
                panel(m, 0.37, 1.11, 0.075, 0x328bb9);
            }
            Self::Songtan => panel(m, 0.63, 1.94, 0.21, 0x255694),
            Self::Namyeong => panel(m, 0.41, 1.1, 0.078, 0x3274a9),
            Self::Jongno5 | Self::Bongcheon | Self::Sinseol => {
                panel(m, 0.84, 1.10, 0.065, CHARCOAL)
            }
            Self::Guui | Self::Downtown => {
                // Split the warning into adjacent spans so the yellow
                // centre never depth-fights a red backing during motion.
                let y = if matches!(self, Self::Guui) {
                    0.98
                } else {
                    1.10
                };
                let edge = if matches!(self, Self::Guui) {
                    RED
                } else {
                    CHARCOAL
                };
                let wing = (LEAF - 0.124 - 0.39) * 0.5;
                for (u, w, color) in [
                    (0.062, wing, edge),
                    (0.062 + wing, 0.39, YELLOW),
                    (LEAF - 0.062 - wing, wing, edge),
                ] {
                    let p = |offset, v| f.at(x, floor + y + v, z(offset));
                    m.quad(p(u, 0.), p(u + w, 0.), p(u + w, 0.046), p(u, 0.046), color);
                }
            }
        }
    }
}

pub(super) fn leaf(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    f: Frame,
    side: f32,
    floor: f32,
    sign: f32,
    slide: f32,
) -> bool {
    let Some(p) = finish(&route.code, &stop.code) else {
        return false;
    };
    p.leaf(m, f, side, floor, sign, slide);
    true
}

pub(super) fn run(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    side: f32,
    floor: f32,
    bays: Range<i32>,
    frame: &impl Fn(f32) -> Frame,
    moving: bool,
) -> bool {
    let Some(p) = finish(&route.code, &stop.code) else {
        return false;
    };
    let start = bays.start as f32 * 5.;
    let end = bays.end as f32 * 5.;
    for i in bays {
        p.header(m, frame(i as f32 * 5.), frame((i + 1) as f32 * 5.));
    }
    // The service-gate glass, post and return belong to scenery::station.
    for (d, inward) in [(start, 1.), (end, -1.)] {
        let f = frame(d);
        let z = inward * GATE * 0.5;
        block(m, f, [0., 3.675, 0.], [0.21, 0.45, 0.04], p.frame());
        block(
            m,
            f,
            [0., (floor + 1.49) * 0.5, z],
            [0.12, 1.49 - floor, GATE],
            p.frame(),
        );
        block(m, f, [0., 3.46, z], [0.12, 0.08, GATE], SEAL);
    }
    let post = |m: &mut Mesh, f, z, width| {
        block(
            m,
            f,
            [0., (TOP + floor) * 0.5, z],
            [0.096, TOP - floor, width],
            p.frame(),
        );
    };
    let fixed = |m: &mut Mesh, lo: f32, hi: f32| {
        let pitch = if matches!(p, Finish::Split) {
            1.24
        } else {
            1.68
        };
        let n = ((hi - lo) / pitch).round().max(1.) as i32;
        let mut a = frame(lo);
        for i in 1..=n {
            let b = frame(lo + (hi - lo) * i as f32 / n as f32);
            p.fixed(m, a, b, floor);
            if i < n {
                post(m, b, 0., 0.075);
            }
            a = b;
        }
    };
    let mut cursor = start + GATE;
    for d in positions(route, stop) {
        fixed(m, cursor, d - LEAF);
        cursor = d + LEAF;
        let f = frame(d);
        for sign in [-1., 1.] {
            post(m, f, sign * (LEAF + 0.04), 0.08);
            block(
                m,
                f,
                [sign * 0.11, 3.62, 0.],
                [0.024, 0.082, 0.26],
                LIT | 0xf5ae32,
            );
            if !moving {
                p.leaf(m, f, side, floor, sign, 0.);
            }
        }
    }
    fixed(m, cursor, end - GATE);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn vertex(m: &Mesh, i: u32) -> Vec3 {
        let words: &[f32] = bytemuck::cast_slice(std::slice::from_ref(&m.vertices[i as usize]));
        Vec3::from_slice(words)
    }

    #[test]
    fn no_fixed_rail_badge_or_pane_spans_a_doorway() {
        for route in Route::catalog().into_iter().filter(|r| r.dir == 1) {
            for stop in &route.stops {
                if finish(&route.code, &stop.code).is_none() {
                    continue;
                }
                // Straighten the face to measure exact chainage at each jamb.
                let base = route.sample(stop.d);
                let frame = |d| Frame {
                    p: base.f * (d - stop.d),
                    ..base
                };
                let start = ((stop.d - stop.length * 0.5) / 5.).round() as i32;
                let end = ((stop.d + stop.length * 0.5) / 5.).round() as i32;
                let mut m = Mesh::default();
                assert!(run(
                    &mut m,
                    &route,
                    stop,
                    stop.side,
                    1.13,
                    start..end,
                    &frame,
                    true
                ));
                let doors: Vec<_> = positions(&route, stop).map(|d| d - stop.d).collect();
                for face in m.indices.chunks_exact(6).chain(m.glazing.chunks_exact(6)) {
                    let mut lo = f32::INFINITY;
                    let mut hi = f32::NEG_INFINITY;
                    let mut bottom = f32::INFINITY;
                    for &i in face {
                        let v = vertex(&m, i);
                        lo = lo.min(v.dot(base.f));
                        hi = hi.max(v.dot(base.f));
                        bottom = bottom.min(v.dot(base.up));
                    }
                    if bottom < TOP - 0.01 {
                        assert!(
                            doors
                                .iter()
                                .all(|d| hi <= d - LEAF + 0.01 || lo >= d + LEAF - 0.01),
                            "{} {lo}..{hi}",
                            stop.code
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn dedicated_and_uninstalled_faces_stay_out_of_the_generic_hooks() {
        for (line, code) in [
            ("K1G", "P144-1"),
            ("K2", "209"),
            ("K2", "212"),
            ("K5", "547"),
        ] {
            assert!(finish(line, code).is_none());
        }
    }

    #[test]
    fn all_leaf_parts_including_markings_travel_inside_one_leaf_width() {
        let mut seen = std::collections::BTreeSet::new();
        for route in Route::catalog() {
            for stop in &route.stops {
                if finish(&route.code, &stop.code).is_none() {
                    continue;
                }
                seen.insert(stop.code.clone());
                let f = route.sample(stop.d);
                for sign in [-1., 1.] {
                    for slide in [0., LEAF * 0.5, LEAF] {
                        let mut m = Mesh::default();
                        assert!(leaf(&mut m, &route, stop, f, stop.side, 1.13, sign, slide));
                        assert_eq!(m.glazing.len(), 6);
                        for i in 0..m.vertices.len() {
                            let local = vertex(&m, i as u32) - f.p;
                            let z = sign * local.dot(f.f) - slide;
                            assert!((-0.01..=LEAF + 0.01).contains(&z), "{} {z}", stop.code);
                            assert!((1.12..=TOP + 0.01).contains(&local.dot(f.up)));
                        }
                    }
                }
            }
        }
        assert_eq!(seen.len(), 12);
    }
}
