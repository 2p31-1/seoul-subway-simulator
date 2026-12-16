//! Korail Line 1 overhead LED, not the printed station name or the PSD strip.
//! https://ys223.blogspot.com/2023/12/korail-ledlcd-korail-seoul-metro.html
//! 영등포 platform: two stems, deep vented box, three rows of amber destination
//! + 행, green location, red status. 노량진: amber 용산 + green 급행 instead
//! of 행. Red platform numbers at 구로 are from the *transfer passage*.
//! https://commons.wikimedia.org/wiki/File:20260815_1호선_신도림역_승강장.jpg
//! https://commons.wikimedia.org/wiki/File:141_Guro_Platform_4_and_5.JPG
//! YouTube storyboard references (context only, not legible sign copy):
//! https://youtu.be/inzCWjJAM9I?t=661 (신도림; 구로 13:50, narrow window view)
//! https://youtu.be/vFRZRxV5zJ8 (Line 1 platform/ride before 13:09).
//! Static adaptation: enlarge one known destination, never fill the other
//! rows or location/status from guesses. Pitch, dimensions and RGB estimated.

use super::{Frame, LIT, Mesh, Route, Stop, block};
use ab_glyph::{Font, ScaleFont};
use std::{cell::RefCell, collections::HashMap};

const AMBER: u32 = LIT | 0xffbc56;
const GREEN: u32 = LIT | 0x49df75;
const RED: u32 = LIT | 0xf35238;
const CASE: u32 = 0x172128;

#[derive(Clone, Copy)]
pub(super) enum Service<'a> {
    Local(&'a str),
    // No call site yet: no line-1 express is verified for a running road.
    #[allow(dead_code)]
    Express(&'a str),
}

/// Only for the running road. The exported K1G shuttle isn't an express
/// just because it uses the express platform. Pass Express explicitly for
/// a separately verified service; never infer one from a platform number.
pub(super) fn running<'a>(route: &'a Route, stop: &Stop) -> Option<Service<'a>> {
    if !matches!(route.code.as_str(), "K1" | "K1S" | "K1D" | "K1G") || !stop.serve {
        return None;
    }
    let end = route.stops.iter().rfind(|s| s.serve)?;
    (stop.d < end.d).then_some(Service::Local(&end.name))
}

/// For station's running face only (k == 0), after the outer-face skip.
/// Photos establish the mounting pattern, not exact chainages or heights.
/// Keep the generic name signs in bay 3 and the signed posts in bay 4.
pub(super) fn platform_bay(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    f: Frame,
    edge: f32,
    side: f32,
    deck: f32,
    floor: f32,
    roof: f32,
    bay: i32,
) {
    if bay % 8 != 7 || f.tunnel || side != stop.side || (edge - side * 1.61).abs() > 0.01 {
        return;
    }
    // Only the documented flat-roof bays. No yard aprons, Gyeongin
    // twin islands, subway LCDs or station-specific sloping canopies.
    let (inset, height) = match stop.code.as_str() {
        // https://commons.wikimedia.org/wiki/File:Deokgye-pf.png
        "106" => (2.18, 3.07),
        // 회룡: single case over the boarding aisle. 영등포: paired rods.
        // https://ys223.blogspot.com/2023/12/korail-ledlcd-korail-seoul-metro.html
        // The K1G Gwangmyeong shuttle face at 영등포 has no photo of its own.
        "139" if route.code == "K1G" => return,
        "111" | "139" => (1.93, 2.96),
        // 광운대 and 남영 have separate cases either side of the post line.
        // Model only our side: the opposite service is unknown.
        // https://commons.wikimedia.org/wiki/File:Korail-119-Kwangwoon-university-station-platform-20181122-123400.jpg
        "119" | "134" => (1.98, 2.89),
        // 노량진 (136) keeps k12_yongsan's two-line board: green name, amber
        // destination, as in 20250815_1호선_노량진역_승강장.jpg. One board only.
        // https://commons.wikimedia.org/wiki/File:20260707_안양역_승강장.jpg
        "P147" => (2.38, 3.12),
        _ => return,
    };
    let Some(service) = running(route, stop) else {
        return;
    };
    if deck < inset + 1.4 || roof - floor < height + 0.85 {
        return;
    }
    // Across the aisle, halfway between transverse beams. Straddle the
    // continuous 190 mm lamp at inset 1.76; attach to the actual roof,
    // not the default name sign's y + 1.95 (above the outdoor canopy).
    let x = edge + side * inset;
    let mounts = [(x - 1.04, roof), (x + 1.04, roof)];
    board(m, f, [x, floor + height, 2.5], mounts, None, service);
}

// Rasterize the Korean face once per syllable on the scenery worker. Use
// one bit per column; preserve the full syllable cell including final jamo.
type Cell = [u16; 16];
thread_local! {
    static CELLS: RefCell<HashMap<char, Cell>> = RefCell::default();
}

fn raster(ch: char) -> Cell {
    // The face's colon fills the cell like a syllable. Two 2×2 dots at the
    // syllables' mid-band instead (구로 5번 “이번열차 : 영등포 행”).
    if ch == ':' {
        let mut cell = [0; 16];
        for row in [4, 5, 10, 11] {
            cell[row] = 0b11 << 7;
        }
        return cell;
    }
    let face = crate::fonts::station("K1", false);
    let font = face.as_scaled(64.);
    let mut cell = [0; 16];
    if let Some(shape) = font.outline_glyph(font.scaled_glyph(ch)) {
        let b = shape.px_bounds();
        let scale = 16. / b.width().max(b.height());
        let mut coverage = [[0.; 16]; 16];
        shape.draw(|x, y, a| {
            let bin = |p: u32, span: f32| (8. + (p as f32 + 0.5 - span * 0.5) * scale) as usize;
            coverage[bin(y, b.height())][bin(x, b.width())] += a * scale * scale;
        });
        for (row, samples) in cell.iter_mut().zip(coverage) {
            for (x, a) in samples.into_iter().enumerate() {
                if a >= 0.32 {
                    *row |= 1 << x;
                }
            }
        }
    }
    cell
}

/// Both faces carry the same service. `center` and the two (x, roof y)
/// mounts are frame-local, as in suspended_sign. Omit unverified numbers.
pub(super) fn board(
    m: &mut Mesh,
    f: Frame,
    center: [f32; 3],
    mounts: [(f32, f32); 2],
    platform: Option<usize>,
    service: Service<'_>,
) {
    let (name, suffix, ink) = match service {
        Service::Local(name) => (name, "행", AMBER),
        Service::Express(name) => (name, "급행", GREEN),
    };
    housing(m, f, center, mounts);
    let number = platform.map(|p| format!("{p}홈")).unwrap_or_default();
    let fields = [(number.as_str(), RED), (name, AMBER), (suffix, ink)];
    let count = fields.iter().map(|(s, _)| s.chars().count()).sum::<usize>();
    let width = 18 * count + if platform.is_some() { 6 } else { 0 };
    let pitch = (2.4 / width as f32).min(0.022);
    dots(m, f, center, pitch, &fields, platform.is_some());
}

/// 구로 4번 (인천 방면) only. https://m.blog.naver.com/overroad89/90144310545
/// IMG_3801.jpg, 2012-03-18: two rows of red characters behind the blue
/// fixed sign; the 5번 board beside it has one row. The photographed text is
/// unreadable, so the content is an estimate: the top row carries only this
/// service's real terminus + 행 and the lower row stays dark. No platform
/// number, arrival state or other dynamic text is synthesized.
pub(super) fn board_two_rows(
    m: &mut Mesh,
    f: Frame,
    center: [f32; 3],
    mounts: [(f32, f32); 2],
    service: Service<'_>,
) {
    let (name, suffix) = match service {
        Service::Local(name) => (name, "행"),
        Service::Express(name) => (name, "급행"),
    };
    housing(m, f, center, mounts);
    // Two 16-dot rows and a gap fit the 0.55 m face; estimated pitch.
    let [x, y, z] = center;
    let fields = [(name, RED), (suffix, RED)];
    let count = fields.iter().map(|(s, _)| s.chars().count()).sum::<usize>();
    let pitch = (2.4 / (18 * count) as f32).min(0.0145);
    dots(m, f, [x, y + 0.135, z], pitch, &fields, false);
}

/// 구로 5번, K1G shuttle bound for 영등포 only. https://www.youtube.com/watch?v=14DGheZFL3c
/// (posted 2023-11-30) at 00:00 shows a separate LED reading “이번열차 : 영등포 행”
/// in one row. Colour and dot pitch are not read from the clip: amber as on
/// the other Korail destination boards. False (nothing drawn) for any other
/// route, stop or terminus so the caller keeps its ordinary board.
pub(super) fn guro_five_shuttle(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    f: Frame,
    center: [f32; 3],
    mounts: [(f32, f32); 2],
) -> bool {
    if route.code != "K1G" || stop.code != "141" {
        return false;
    }
    let Some(Service::Local("영등포")) = running(route, stop) else {
        return false;
    };
    housing(m, f, center, mounts);
    let fields = [("이번열차 : ", AMBER), ("영등포", AMBER), (" 행", AMBER)];
    let count = fields.iter().map(|(s, _)| s.chars().count()).sum::<usize>();
    let pitch = (2.4 / (18 * count) as f32).min(0.022);
    dots(m, f, center, pitch, &fields, false);
    true
}

fn housing(m: &mut Mesh, f: Frame, center: [f32; 3], mounts: [(f32, f32); 2]) {
    let [x, y, z] = center;
    let mut part = |dx, dy, size, color| block(m, f, [x + dx, y + dy, z], size, color);
    part(0., 0., [2.65, 0.65, 0.19], CASE);
    part(0., 0., [2.55, 0.55, 0.202], 0x080c0e);
    for (rod, roof) in mounts {
        let length = roof - y - 0.325;
        if length > 0. {
            part(
                rod - x,
                0.325 + length * 0.5,
                [0.058, length, 0.058],
                0x606b71,
            );
            part(rod - x, 0.34, [0.12, 0.03, 0.12], 0x393f44);
        }
    }
    for side in [-1., 1.] {
        for i in 0..6 {
            part(
                side * (0.68 + 0.055 * i as f32),
                -0.327,
                [0.028, 0.005, 0.1],
                0x090d11,
            );
        }
    }
}

fn dots(
    m: &mut Mesh,
    f: Frame,
    center: [f32; 3],
    pitch: f32,
    fields: &[(&str, u32)],
    numbered: bool,
) {
    let [x, y, z] = center;
    let count = fields.iter().map(|(s, _)| s.chars().count()).sum::<usize>();
    let width = 18 * count + if numbered { 6 } else { 0 };
    // Only lit dots: one flat quad each, no lamps, transparency or overdraw
    // from glow layers. Large fill factor keeps strokes connected at distance.
    let up = f.up * (pitch * 0.44);
    let mut col = -(width as f32) * 0.5 + 1.5;
    for &(field, color) in fields {
        for ch in field.chars() {
            let rows =
                CELLS.with_borrow_mut(|cache| *cache.entry(ch).or_insert_with(|| raster(ch)));
            for (j, mut bits) in rows.into_iter().enumerate() {
                while bits != 0 {
                    let dx = (col + bits.trailing_zeros() as f32) * pitch;
                    let dy = (7.5 - j as f32) * pitch;
                    for side in [-1., 1.] {
                        let p = f.at(x + side * dx, y + dy, z - side * 0.11);
                        let r = f.r * (pitch * 0.44 * side);
                        m.quad(p - r - up, p + r - up, p + r + up, p - r + up, color);
                    }
                    bits &= bits - 1;
                }
            }
            col += 18.;
        }
        if color == RED && numbered {
            col += 6.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_platforms_clear_lamps_and_skip_other_roads() {
        let mut checked = 0;
        for route in Route::catalog() {
            for stop in &route.stops {
                let f = route.sample(stop.d);
                let s = stop.side;
                let edge = s * 1.61;
                let deck = if s == f.side && f.gap >= 6. {
                    f.gap * 0.5 - 1.61
                } else {
                    6.01
                };
                let mut m = Mesh::default();
                for (x, side, bay) in [(edge, s, 3), (edge + f.gap, -s, 7), (edge, s, 7)] {
                    assert!(m.vertices.is_empty());
                    platform_bay(&mut m, &route, stop, f, x, side, deck, 1.13, 6.42, bay);
                }
                if m.vertices.is_empty() {
                    continue;
                }
                checked += 1;
                assert!(stop.aprons.is_empty() && stop.serve);
                assert!(!(route.code == "K1G" && stop.code == "139"));
                assert_ne!(stop.code, "136");
                assert!(m.vertices.iter().any(|v| v.color == AMBER));
                for v in &m.vertices {
                    let p = glam::Vec3::from_array(v.position) - f.at(edge, 0., 2.5);
                    let t = s * p.dot(f.r);
                    let h = p.dot(f.up);
                    assert!(t > 0.5 && t < deck && p.dot(f.f).abs() < 0.13);
                    assert!(h > 3.5 && h <= 6.425);
                    assert!(h < 6.0 || (t - 1.76).abs() > 0.12);
                }
            }
        }
        // Four 덕계, four 안양, four common stops × six runs. Not K1G at 영등포,
        // not 노량진 (k12_yongsan's board).
        assert_eq!(checked, 32);
    }

    #[test]
    fn guro_four_lights_only_the_upper_red_row() {
        let route = Route::catalog()
            .into_iter()
            .find(|r| r.code == "K1")
            .unwrap();
        let stop = route.stops.iter().find(|s| s.code == "141").unwrap();
        let f = route.sample(stop.d);
        let mut m = Mesh::default();
        let service = running(&route, stop).unwrap();
        board_two_rows(&mut m, f, [0., 4., 0.], [(-1., 5.), (1., 6.)], service);
        let lit: Vec<_> = m.vertices.iter().filter(|v| v.color & LIT != 0).collect();
        assert!(!lit.is_empty() && lit.iter().all(|v| v.color == RED));
        for v in lit {
            let d = glam::Vec3::from_array(v.position) - f.at(0., 4., 0.);
            // Upper row only: the lower row's wording is unread.
            assert!(d.dot(f.up) > 0.01 && d.dot(f.up) < 0.27);
            assert!(d.dot(f.r).abs() < 1.23);
        }
    }

    #[test]
    fn guro_five_text_only_on_the_yeongdeungpo_shuttle() {
        let mut drawn = 0;
        for route in Route::catalog() {
            for stop in route
                .stops
                .iter()
                .filter(|s| s.code == "141" || s.code == "P142")
            {
                let f = route.sample(stop.d);
                let mut m = Mesh::default();
                let lit =
                    guro_five_shuttle(&mut m, &route, stop, f, [0., 4., 0.], [(-1., 5.), (1., 6.)]);
                let wanted = route.code == "K1G"
                    && stop.code == "141"
                    && route.stops.iter().rfind(|s| s.serve).unwrap().name == "영등포";
                assert_eq!(lit, wanted, "{} {}", route.code, stop.code);
                if !lit {
                    assert!(m.vertices.is_empty());
                    continue;
                }
                drawn += 1;
                let dots: Vec<_> = m.vertices.iter().filter(|v| v.color & LIT != 0).collect();
                assert!(!dots.is_empty() && dots.iter().all(|v| v.color == AMBER));
                for v in dots {
                    let d = glam::Vec3::from_array(v.position) - f.at(0., 4., 0.);
                    assert!(d.dot(f.r).abs() < 1.23 && d.dot(f.up).abs() < 0.275);
                }
            }
        }
        assert_eq!(raster(' '), [0; 16]);
        let colon = raster(':');
        assert_eq!(colon.iter().map(|r| r.count_ones()).sum::<u32>(), 8);
        // The 영등포-bound K1G run only; not its 광명-bound reverse or K1.
        assert_eq!(drawn, 1);
    }

    #[test]
    fn catalog_and_express_fit_both_faces() {
        for route in Route::catalog() {
            let Some(stop) = route
                .stops
                .iter()
                .find(|s| s.code == "141" && s.name == "구로")
            else {
                continue;
            };
            assert!(running(&route, route.stops.last().unwrap()).is_none());
            let f = route.sample(stop.d);
            for service in [running(&route, stop).unwrap(), Service::Express("동인천")] {
                let mut m = Mesh::default();
                board(
                    &mut m,
                    f,
                    [0., 4., 0.],
                    [(-1., 5.), (1., 6.)],
                    Some(8),
                    service,
                );
                assert!(m.glazing.is_empty());
                assert!(m.vertices.len() < 10_000);
                assert_eq!(m.vertices.iter().filter(|v| v.color == CASE).count(), 24);
                assert_eq!(
                    m.vertices.iter().any(|v| v.color == GREEN),
                    matches!(service, Service::Express(_))
                );
                for v in m.vertices.iter().filter(|v| v.color & LIT != 0) {
                    let d = glam::Vec3::from_array(v.position) - f.at(0., 4., 0.);
                    assert!(d.dot(f.r).abs() < 1.23 && d.dot(f.up).abs() < 0.25);
                    assert!((d.dot(f.f).abs() - 0.11).abs() < 0.005);
                }
            }
        }
    }
}
