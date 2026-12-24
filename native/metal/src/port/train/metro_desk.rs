//! src/train/metro-desk.ts
#![allow(non_snake_case)]
use crate::canvas::Pen;
use crate::js;
use crate::seoul::dispatch::{CabDisplay, DisplayCall};
use crate::geom::{Geometry, PlaneGeometry};
use crate::train::geometry::*;
use crate::train::line2_controls::metro_worktop;
use crate::train::line3_desk::{button_plate, gauge_plate, worktop};
use crate::train::metro_display::{card_row, run_card, traffic_display};
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::util::*;

const BLACK: f64 = rgb(0x15191e);
const STEEL: f64 = rgb(0xb1b5b7);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Cctv,
    Pressure,
    Speed,
    Lamps,
    Consist,
    Map,
    Sheet,
}
use Panel::*;
/// Centre, width and slope of every plate, in the order they are built.
const PANELS: [(Panel, V); 7] = [
    (Cctv, [-0.838, 0.412, -0.56]),
    (Pressure, [-0.423, 0.419, 0.]),
    (Speed, [-0.043, 0.334, 0.]),
    (Lamps, [0.253, 0.253, 0.]),
    (Consist, [0.566, 0.368, 0.21]),
    (Map, [0.956, 0.403, 0.53]),
    (Sheet, [1.266, 0.197, 0.71]),
];

// Left and right consoles wrap around the seat. Both the rendered video plane
// and its bezel use the same surface, including the slope of the fascia.
pub fn fascia(x: f64, b: f64, z: f64, key: Panel, depth: f64, code: &str) -> impl Fn(f64, f64) -> V + Copy {
    let (six, two) = (code == "K6", code == "K2");
    // On set 316 the CCTV screen is at the right end of the desk.
    // https://transphoto.org/photo/1871749/
    let key = match key {
        Cctv if code == "K3" => Map,
        Map if code == "K3" => Cctv,
        key => key,
    };
    let [center, width, slope] = PANELS[key as usize].1;
    let dz = match key {
        Sheet => 0.291,
        Map => 0.08,
        _ => 0.,
    };
    let tilt = if key == Sheet { 0.48 } else { 0.358 };
    move |u, v| {
        // Line 6's overhead location tablet has its own stand. The original
        // desk carries a paper card to the right of the air gauges.
        if six && key == Map {
            return [x + 0.931 + u * 0.76, b + 1.226 + v * 0.73, z + 0.786 + 0.264 * u - 0.082 * v + depth];
        }
        if six && key == Sheet {
            return [x + 0.86 + u, b + 0.875 + v, z + 0.834 + 0.467 * u - 0.45 * v + depth];
        }
        // The clip sits forward of the location monitor. Rotate the
        // paper toward the driver's eye independently of the deeper CRT housing.
        if two && key == Sheet {
            return [x + 1.278 + u, b + 0.849 + v, z + 1.055 + 0.899 * u - 0.286 * v + depth];
        }
        [
            x + center + u,
            b + (if key == Sheet { 0.863 } else { 0.918 }) + v,
            z + 0.658 + dz + js::abs(slope) * width / 2. + slope * u - tilt * v + depth,
        ]
    }
}

/// Bend a unit plane onto a desk surface. The web changes the plane in place.
pub fn mount_plane(mut g: Geometry, surface: Surface, w: f64, h: f64) -> Geometry {
    for (i, v) in g.vertices.iter_mut().enumerate() {
        let p = surface(if i % 2 == 1 { w / 2. } else { -w / 2. }, if i < 2 { h / 2. } else { -h / 2. });
        v.position = p.map(|n| n as f32);
    }
    g.compute_vertex_normals().bound()
}
// Four illuminated selector windows share the TGIS's live state. Keep the
// lenses below the retaining screws and above the upper row of push buttons.
pub fn selector_windows<R: Fn(f64, f64) -> V>(m: &CoachMesh, plate: &impl Fn(f64) -> R) {
    m.round(RUBBER, BLACK, &plate(0.009), 0., 0.126, 0.202, 0.036, 0.003, 5.);
    m.ring_with(RAIL, STEEL, &plate(0.01), 0., 0.126, 0.202, 0.036, 0.003, 0.002, &plate(0.012), js::max(0.001, 0.003 - 0.002), 5.);
    m.sticker(MONITOR, SCREEN.changeover, &plate(0.013), 0., 0.126, 0.196, 0.031);
}

// The barrels project straight toward the driver. Aligning their lenses with
// the sloping sheet metal instead cuts off the top of each illuminated button.
pub fn indicator_bank<R: Fn(f64, f64) -> V>(m: &CoachMesh, plate: &impl Fn(f64) -> R, compact: bool) {
    for i in js::range(0., 6.) {
        let u = (i % 3. - 1.) * (if compact { 0.068 } else { 0.072 });
        let v = (if i < 3. { 0.081 } else { -0.034 }) * (if compact { 0.9 } else { 1. });
        let r = (if i == 0. || i == 2. { 0.025 } else { 0.018 }) * (if compact { 0.89 } else { 1. });
        m.rod(CONTROL, rgb(0x151719), plate(0.003)(u, v), plate(0.025)(u, v), r + 0.006, 24., r + 0.006, true);
        m.rod(RAIL, STEEL, plate(0.025)(u, v), plate(0.03)(u, v), r + 0.003, 24., r + 0.003, true);
        let [cx, cy, cz] = plate(0.035)(u, v);
        m.rod(RUBBER, BLACK, plate(0.03)(u, v), [cx, cy, cz], r, 24., r, true);
        m.sticker(MONITOR, SCREEN.indicator[(i) as usize], &flat_at(cz + 0.0015), cx, cy, r * 1.89, r * 1.89);
        if i > 3. {
            m.ring(RAIL, rgb(0xa1a2a1), &plate(0.031), u, v, 0.052, 0.052, 0.007, 0.004);
            for d in SIDES {
                m.rod(RAIL, STEEL, plate(0.032)(u + d * 0.023, v - 0.021), plate(0.032)(u + d * 0.023, v + 0.021), 0.003, 7., 0.003, true);
            }
        }
        m.sticker(
            BOARD,
            PLACARD.switch[(i) as usize],
            &plate(0.012),
            u,
            v - (if compact { 0.047 } else { 0.052 }),
            0.064,
            0.036,
        );
    }
}

/// The size of the canvas shared by the location screen and the timetable.
pub const ROUTE_CANVAS: [f64; 2] = [1200., 594.];
/// The planes of the web's `RouteMonitor`: a slow-changing location screen
/// (unlit) and a clipped paper timetable (lit, with its own texture as a dim
/// emission). They share one small texture, so no full dashboard upload is
/// needed for the clock tick.
pub fn route_planes(x: f64, b: f64, z: f64, code: &str) -> [Geometry; 2] {
    let two = code == "K2";
    [Map, Sheet].map(|name| {
        let paper = name == Sheet;
        let mut g = mount_plane(
            PlaneGeometry(&[]),
            &fascia(x, b, z, name, 0.025, code),
            if !paper { 0.366 } else if two { 0.192 } else { 0.178 },
            if paper { 0.368 } else { 0.251 },
        );
        for v in &mut g.vertices {
            let u = v.uv[0] as f64;
            v.uv[0] = ((if paper { 896. + 304. * u } else { 896. * u }) / ROUTE_CANVAS[0]) as f32;
        }
        g
    })
}

/// Width of the location screen. The timetable is to the right of it.
const MAP: f64 = 896.;
/// Draws both.
pub fn route_canvas(p: &Pen, code: &str, data: &CabDisplay, next: &str) {
    route_map(p, code, data);
    route_card(p, code, data, next);
}
fn route_map(p: &Pen, code: &str, data: &CabDisplay) {
    p.save();
    p.begin_path();
    p.rect(0., 0., MAP, ROUTE_CANVAS[1]);
    p.clip();
    traffic_display(p, code, data);
    p.restore();
}
fn route_card(p: &Pen, code: &str, data: &CabDisplay, next: &str) {
    p.save();
    p.translate(MAP, 0.);
    run_card(p, data, next, code);
    p.restore();
}
/// All that is written on the timetable.
#[derive(Debug, PartialEq)]
struct Card {
    number: String,
    calls: Vec<DisplayCall>,
    itinerary: Vec<String>,
    row: Option<usize>,
}
/// Tells when the canvas has to be drawn again.
#[derive(Debug, Default)]
pub struct RouteMonitor(Option<(f64, usize, String, String)>, Option<Card>);
impl RouteMonitor {
    pub fn due(&mut self, data: &CabDisplay, next: &str) -> bool {
        if let Some((now, count, number, station)) = &self.0
            && (*now, *count, &**number, &**station) == (data.now, data.others.len(), &*data.number, next)
        {
            return false;
        }
        self.0 = Some((data.now, data.others.len(), data.number.clone(), next.into()));
        true
    }
    /// Draws what has changed and returns the width of it from the left. The
    /// web draws the timetable each second too, to the same pixels.
    pub fn draw(&mut self, p: &Pen, code: &str, data: &CabDisplay, next: &str) -> f64 {
        route_map(p, code, data);
        let row = card_row(data, next);
        if self.1.as_ref().is_some_and(|c| c.row == row && c.number == data.number && c.calls == data.calls && c.itinerary == data.itinerary) {
            return MAP;
        }
        route_card(p, code, data, next);
        self.1 = Some(Card { number: data.number.clone(), calls: data.calls.clone(), itinerary: data.itinerary.clone(), row });
        ROUTE_CANVAS[0]
    }
}

/// `seat` moves the driver's seat along the car.
pub fn metro_console(m: &CoachMesh, x: f64, b: f64, z: f64, seat: f64, code: &str) {
    let six = code == "K6";
    let two = code == "K2";
    let three = code == "K3";
    let face = |key: Panel, d: f64| fascia(x, b, z, key, d, code);
    let gauges = if six { Consist } else { Pressure };
    if six {
        m.rod(RAIL, BLACK, [x + 0.917, b + 0.713, z + 0.62], [x + 0.917, b + 1.23, z + 0.686], 0.035, 12., 0.035, true);
        m.box_(CONTROL, rgb(0x283239), [x + 0.917, b + 1.234, z + 0.696], [0.144, 0.145, 0.089]);
    }
    let bolt = |s: Surface, u: f64, v: f64, r: f64| {
        let [a, h, t] = s(u, v);
        m.rod(CHROME, STEEL, [a, h, t], [a, h, t + 0.004], r, 7., r, true);
        m.rod(RUBBER, BLACK, [a - r * 0.65, h, t + 0.004], [a + r * 0.65, h, t + 0.004], 0.0007, 4., 0.0007, true);
    };
    for (key, [_, plate, _]) in PANELS {
        // The two outer plates trade places on Line 3, with their widths.
        let w = match key {
            Sheet if two => 0.212,
            Cctv if three => 0.403,
            Map if three => 0.412,
            _ => plate,
        };
        let h = if key == Sheet { 0.405 } else { 0.323 };
        let f = face(key, 0.);
        let frame = |s: Surface| vec![s(-w / 2., h / 2.), s(w / 2., h / 2.), s(w / 2., -h / 2.), s(-w / 2., -h / 2.)];
        let back = frame(&f).into_iter().map(|[a, y, t]| [a, y, if six && key == Map { t - 0.046 } else { z + 0.472 }]).collect::<Vec<_>>();
        m.loft(DESK, rgb(0x30343a), &frame(&f), &back, true);
        m.round(CONTROL, if two { rgb(0x343739) } else { rgb(0x1c2025) }, &f, 0., 0., w, h, 0.009, 5.);
        if two && key != Sheet {
            // Rolled threshold below the windscreen and the thin silver
            // edging around the removable metal instrument plates.
            m.rod(CONTROL, rgb(0x333535), face(key, 0.014)(-w / 2., h / 2.), face(key, 0.014)(w / 2., h / 2.), 0.012, 14., 0.012, true);
            m.rod(RAIL, rgb(0x888681), face(key, 0.008)(-w / 2., -h / 2.), face(key, 0.008)(w / 2., -h / 2.), 0.004, 9., 0.004, true);
        }
        m.ring_with(
            TRIM,
            rgb(0x53585e),
            &face(key, 0.003),
            0.,
            0.,
            w - 0.004,
            h - 0.004,
            0.007,
            0.004,
            &face(key, 0.008),
            js::max(0.001, 0.007 - 0.004),
            5.,
        );
        for i in SIDES {
            for j in SIDES {
                bolt(&face(key, 0.009), i * (w / 2. - 0.015), j * (h / 2. - 0.014), 0.004);
            }
        }
        if key == Lamps || key == gauges {
            continue;
        }
        if key == Sheet {
            m.round(BOARD, rgb(0xb6b6ad), &face(key, 0.022), 0., 0., if two { 0.198 } else { 0.184 }, 0.376, 0.002, 5.);
            if two {
                m.round(TRIM, rgb(0x606365), &face(key, 0.027), 0., 0.186, 0.122, 0.021, 0.003, 5.);
                for d in SIDES {
                    m.rod(RAIL, STEEL, face(key, 0.033)(d * 0.044, 0.188), face(key, 0.034)(d * 0.044, 0.177), 0.004, 8., 0.004, true);
                    m.rod(RAIL, STEEL, face(key, 0.03)(d * 0.075, -0.187), face(key, 0.03)(d * 0.097, -0.167), 0.002, 8., 0.002, true);
                }
            }
            m.rod(CHROME, STEEL, face(key, 0.029)(-0.05, 0.186), face(key, 0.029)(0.05, 0.186), 0.009, 10., 0.009, true);
            continue;
        }
        if two && key == Map {
            // Recessed barrel lock in the tablet's right border.
            let a = face(key, 0.003)(0.192, -0.098);
            let q = face(key, 0.017)(0.192, -0.098);
            m.rod(RAIL, STEEL, a, q, 0.008, 12., 0.008, true);
            m.rod(TRIM, BLACK, q, face(key, 0.018)(0.192, -0.098), 0.004, 10., 0.004, true);
        }
        let width = if key == Cctv {
            0.368
        } else if key == Map {
            0.366
        } else {
            w - 0.043
        };
        let height = if key == Cctv { 0.23 } else { 0.251 };
        m.ring_with(
            RAIL,
            rgb(0x53585b),
            &face(key, 0.008),
            0.,
            0.,
            width + 0.023,
            height + 0.025,
            0.005,
            0.009,
            &face(key, 0.018),
            js::max(0.001, 0.005 - 0.009),
            5.,
        );
        m.ring_with(
            RUBBER,
            rgb(0x090e11),
            &face(key, 0.018),
            0.,
            0.,
            width + 0.008,
            height + 0.009,
            0.004,
            0.007,
            &face(key, 0.021),
            js::max(0.001, 0.004 - 0.007),
            5.,
        );
        if key == Speed || key == Consist || key == Pressure {
            m.sticker(MONITOR, if key == Speed { SCREEN.speed } else { SCREEN.consist }, &face(key, 0.025), 0., 0., width, height);
        }
        m.rod(
            LIGHT,
            if key == Speed { rgb(0xe5ac39) } else { rgb(0x51ae75) },
            f(w / 2. - 0.027, 0.142),
            face(key, 0.011)(w / 2. - 0.027, 0.142),
            0.004,
            9.,
            0.004,
            true,
        );
    }
    let meter = |u: f64, v: f64, r: f64, a: f64| face(gauges, v)(u + r * js::cos(a), 0.044 + r * js::sin(a));
    for i in [-1., 0., 1.] {
        let u = i * (if six { 0.122 } else { 0.131 });
        m.rod(TRIM, BLACK, meter(u, 0.008, 0., 0.), meter(u, 0.048, 0., 0.), 0.064, 32., 0.064, true);
        m.rod(CHROME, STEEL, meter(u, 0.047, 0., 0.), meter(u, 0.056, 0., 0.), 0.058, 32., 0.058, true);
        let [cx, cy, cz] = meter(u, 0.058, 0., 0.);
        m.sticker(MONITOR, SCREEN.dial[(i + 1.) as usize], &flat_at(cz), cx, cy, 0.109, 0.109);
        m.ring(CHROME, STEEL, &flat_at(cz + 0.001), cx, cy, 0.118, 0.118, 0.058, 0.006);
        if two {
            m.ring_with(
                RAIL,
                rgb(0xa9a89e),
                &flat_at(cz + 0.002),
                cx,
                cy,
                0.123,
                0.123,
                0.061,
                0.004,
                &flat_at(cz + 0.004),
                js::max(0.001, 0.061 - 0.004),
                5.,
            );
            for d in SIDES {
                bolt(&flat_at(cz + 0.003), cx + d * 0.056, cy, 0.002);
            }
        }
    }
    let lamp = |key: Panel, u: f64, v: f64, r: f64, c: f64, on: bool| {
        m.rod(TRIM, rgb(0x424747), face(key, 0.002)(u, v), face(key, 0.024)(u, v), r + 0.005, 18., r + 0.005, true);
        m.rod(CHROME, STEEL, face(key, 0.024)(u, v), face(key, 0.028)(u, v), r + 0.002, 18., r + 0.002, true);
        m.rod(if on { LIGHT } else { CONTROL }, c, face(key, 0.028)(u, v), face(key, 0.036)(u, v), r, 18., r, true);
    };
    if three {
        gauge_plate(m, &(|d: f64| face(gauges, d)));
    }
    for side in SIDES.into_iter().filter(|_| !three) {
        let u = side * (if two { 0.109 } else { 0.137 });
        lamp(gauges, u, -0.081, if two { 0.016 } else { 0.023 }, if two { rgb(0xe8ae2b) } else { rgb(0xf7ba33) }, true);
        if two {
            m.ring(RAIL, STEEL, &face(gauges, 0.021), u, -0.081, 0.057, 0.064, 0.006, 0.004);
            for j in js::range(0., 3.) {
                lamp(gauges, side * 0.168, -0.114 + 0.032 * j, 0.007, [rgb(0x7e3430), rgb(0x39835e), rgb(0x453633)][j as usize], false);
            }
        }
    }
    if !three {
        m.round(RUBBER, rgb(0x07090a), &face(gauges, 0.014), 0., -0.081, 0.133, 0.057, 0.008, 5.);
        m.sticker(MONITOR, SCREEN.speed_readout, &face(gauges, 0.016), 0., -0.081, 0.12, 0.045);
    }
    if code == "K4" {
        selector_windows(m, &(|d: f64| face(Lamps, d)));
    }
    if two {
        indicator_bank(m, &(|d: f64| face(Lamps, d)), false);
    } else if three {
        button_plate(m, &(|d: f64| face(Lamps, d)));
    } else {
        for i in js::range(0., 6.) {
            let u = (i % 3. - 1.) * 0.072;
            let v = if i < 3. { 0.081 } else { -0.034 };
            lamp(
                Lamps,
                u,
                v,
                if i == 1. || i >= 3. { 0.015 } else { 0.023 },
                [rgb(0x861d1b), rgb(0x20aa72), rgb(0x7f201b), rgb(0x29ad76), rgb(0xe9ae2a), rgb(0xecb836)][i as usize],
                i >= 3.,
            );
            m.sticker(BOARD, PLACARD.switch[(i) as usize], &face(Lamps, 0.012), u, v - 0.052, 0.064, 0.023);
        }
    }
    for i in js::range_to(-5., 5.) {
        m.round(LIGHT, rgb(0x74b785), &face(Cctv, 0.023), i * 0.029, 0.132, 0.022, 0.01, 0.002, 5.);
    }
    // Continuous worktop under the two return wings and the horizontal bank
    // of guarded toggles and pushbuttons below the instrument panel.
    for side in SIDES {
        let v = x + side * 0.828;
        m.housing(DESK, rgb(0x272c2d), [v, b + 0.365, z + 0.748], [0.435, 0.603, 0.415], 0.024, 'z', 4.);
        m.box_(TRIM, rgb(0x171b22), [v, b + 0.407, z + 0.96], [0.388, 0.337, 0.015]);
        for j in js::range(0., 9.) {
            m.box_(RAIL, rgb(0x5f6468), [v, b + 0.329 + j * 0.024, z + 0.971], [0.312, 0.009, 0.009]);
        }
        for j in js::range(0., 5.) {
            m.box_(CONTROL, rgb(0x0f1217), [v - 0.137 + j * 0.067, b + 0.241, z + 0.971], [0.04, 0.043, 0.03]);
        }
    }
    m.housing(DESK, rgb(0x24262c), [x + 0.041, b + 0.639, z + 0.858], [2.147, 0.148, 0.414], 0.02, 'y', 4.);
    m.housing(CONTROL, rgb(0x15181e), [x + 0.012, b + 0.715, z + 0.886], [1.914, 0.013, 0.318], 0.006, 'y', 4.);
    if two {
        // Chamfered edge and support under the right return. The tilted
        // timetable clamps to this wing rather than hovering over the floor.
        let outer = face(Sheet, 0.);
        let a = outer(-0.096, -0.201);
        let v = outer(0.096, -0.201);
        m.quad(DESK, rgb(0x35373b), [x + 0.971, b + 0.67, z + 0.818], a, v, [x + 0.971, b + 0.67, z + 1.034], None, None, None);
        m.rod(CONTROL, rgb(0x3f4240), [x + 0.971, b + 0.642, z + 1.034], v, 0.009, 9., 0.009, true);
        metro_worktop(m, x, b, z);
    } else if three {
        worktop(m, x, b, z);
    } else {
        m.box_(CHROME, STEEL, [x - 0.019, b + 0.726, z + 0.883], [0.102, 0.009, 0.254]);
        m.box_(RUBBER, BLACK, [x - 0.019, b + 0.733, z + 0.883], [0.074, 0.007, 0.235]);
        for i in js::range(0., 9.) {
            m.box_(BOARD, rgb(0xbcbba7), [x + 0.025, b + 0.732, z + 0.787 + i * 0.023], [0.009, 0.002, 0.003]);
        }
        for i in js::range(0., 7.) {
            for j in js::range(0., 2.) {
                let a = x - 0.617 + 0.065 * i;
                let t = z + 0.823 + 0.092 * j;
                m.rod(CHROME, STEEL, [a, b + 0.717, t], [a, b + 0.748, t], 0.022, 14., 0.022, true);
                m.rod(
                    CONTROL,
                    [rgb(0x272832), rgb(0x8e2224), rgb(0x246e47), rgb(0xe1ac32)][((i + 3. * j) % 4.) as usize],
                    [a, b + 0.748, t],
                    [a, b + 0.758, t],
                    0.018,
                    14.,
                    0.018,
                    true,
                );
                m.box_(BOARD, rgb(0xd2d1cb), [a, b + 0.725, t + 0.034], [0.041, 0.003, 0.013]);
            }
        }
        m.sticker(BOARD, PLACARD.cab_strip, &top_at(b + 0.724), x + 0.375, z + 0.887, 0.465, -0.133);
        for i in js::range(0., 8.) {
            let a = x + 0.171 + i * 0.058;
            m.rod(CHROME, STEEL, [a, b + 0.726, z + 0.887], [a, b + 0.744, z + 0.887], 0.017, 9., 0.017, true);
            m.rod(
                TRIM,
                if i == 5. { rgb(0xc5281c) } else { rgb(0x383e44) },
                [a, b + 0.743, z + 0.887],
                [a, b + 0.781, z + 0.904],
                0.01,
                10.,
                0.01,
                true,
            );
        }
        for i in js::range(0., 4.) {
            for j in js::range(0., 3.) {
                m.box_(CONTROL, rgb(0x48505a), [x - 0.883 + i * 0.049, b + 0.734, z + 0.83 + j * 0.066], [0.044, 0.024, 0.058]);
            }
        }
        m.rod(RAIL, STEEL, [x + 0.708, b + 0.724, z + 0.926], [x + 0.708, b + 0.756, z + 0.926], 0.048, 16., 0.048, true);
        m.rod(CONTROL, rgb(0x8a1e24), [x + 0.708, b + 0.75, z + 0.926], [x + 0.708, b + 0.788, z + 0.926], 0.036, 16., 0.036, true);
    }
    let z = z + seat;
    m.box_(DESK, BLACK, [x, b + 0.235, z + 1.55], [0.332, 0.445, 0.359]);
    m.housing(UPHOLSTERY, rgb(0x326684), [x, b + 0.478, z + 1.536], [0.503, 0.091, 0.47], 0.041, 'z', 4.);
    m.housing(UPHOLSTERY, rgb(0x326684), [x, b + 0.824, z + 1.876], [0.51, 0.694, 0.098], 0.045, 'z', 4.);
}

#[cfg(test)]
mod tests {
    use super::super::{cab::cab_position, fleet::get_train_spec};
    use super::*;
    use crate::oracle::{Value, check};

    /// The timetable is left alone while only the clock runs.
    #[test]
    fn route_monitor_draws_what_has_changed() {
        let names = || (0..20).map(|i| format!("{i}역")).collect::<Vec<_>>();
        let calls = names().into_iter().zip(0..).map(|(name, i)| DisplayCall { name, arrival: 100. * f64::from(i), departure: 100. * f64::from(i) + 30. });
        let mut d = CabDisplay {
            stations: names(), position: 5.4, dir: 1., others: vec![], calls: calls.collect(), number: "3124".into(), now: 1000., ato: false,
            call_index: None, itinerary: names(), marker_dir: 1., stopped: false, delay_seconds: None,
        };
        let [w, h] = ROUTE_CANVAS;
        let (pen, mut monitor) = (Pen::new(w, h), RouteMonitor::default());
        let mut check = |d: &CabDisplay, next: &str, width: f64| {
            assert!(monitor.due(d, next));
            assert_eq!(monitor.draw(&pen, "K3", d, next), width);
            let all = Pen::new(w, h);
            route_canvas(&all, "K3", d, next);
            let [a, b] = [&pen, &all].map(|p| p.bitmap(0, 0, w as usize, h as usize).pixels);
            assert!(a == b, "other pixels at {}", d.now);
            assert!(!monitor.due(d, next));
        };
        check(&d, "10역", w);
        (d.now, d.position) = (1001., 5.5);
        check(&d, "10역", MAP);
        check(&d, "11역", w);
        // A call which is long over no longer counts.
        d.calls[3].name = "11역".into();
        d.now = 1002.;
        check(&d, "11역", w);
        d.calls.remove(19);
        d.now = 1003.;
        check(&d, "11역", w);
        d.number = "3126".into();
        check(&d, "11역", w);
        d.calls.clear();
        d.now = 1004.;
        check(&d, "11역", w);
        d.now = 1005.;
        check(&d, "11역", MAP);
    }

    #[test]
    fn route_planes_same_as_web() {
        check("train/route-planes", |_, input| {
            let f = &get_train_spec(input["code"].text(), None);
            let planes = route_planes(cab_position(f).x, f.floor, -f.length / 2., &f.code);
            planes.iter().map(Value::from).collect::<Vec<_>>().into()
        });
    }
}
