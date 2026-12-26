//! src/scene/bus-shelter.ts
use crate::canvas::{css, Align, Baseline, Font, Pen, Stack};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::bus_routes::BusStop;
use crate::scene::geometry::Batch;
use crate::scene::road_network::{Road, RoadId};
use crate::scene::street_finish::{AFTER_DARK, LED, LIT_GROUND, lamp_pool};

const SIGN: Stack = &["Seoul", "Apple SD Gothic Neo", "Noto Sans KR", "sans-serif"];
// One shared StreetSigns atlas entry per stop. No simulated departure
// minutes: only routes recorded at this stop are printed on the sign.
pub fn draw_stop(c: &Pen, key: &str) {
    let parts: Vec<&str> = key.split('|').collect();
    let (name, id, blue, green) = (parts[1], parts[2], parts[3], parts[4]);
    let text = |s: &str, x: f64, y: f64, h: f64, w: f64| {
        c.set_font(Font::new(SIGN, 700, h));
        c.fill_text(s, x, y, w);
    };
    c.set_text_align(Align::Center);
    c.set_text_baseline(Baseline::Middle);
    c.set_fill_style(css("#f8f8f3"));
    c.fill_rect(0., 0., 256., 64.);
    let navy = css("#203c55");
    c.set_fill_style(navy);
    c.fill_rect(0., 0., 48., 64.);
    c.set_fill_style(css("#ffffff"));
    c.fill_rect(11., 9., 26., 25.);
    c.fill_rect(13., 33., 5., 5.);
    c.fill_rect(30., 33., 5., 5.);
    c.set_fill_style(navy);
    c.fill_rect(13., 15., 22., 11.);
    c.fill_rect(18., 11., 12., 2.);
    c.fill_rect(14., 29., 4., 3.);
    c.fill_rect(30., 29., 4., 3.);
    text(name, 152., 17., 24., 196.);
    c.set_fill_style(css("#ffffff"));
    text(id, 24., 51., 14., 42.);
    let mut routes: Vec<(&str, _)> = blue.split(',').filter(|n| !n.is_empty()).map(|n| (n, css("#1761b1"))).collect();
    routes.extend(green.split(',').filter(|n| !n.is_empty()).map(|n| (n, css("#258843"))));
    let count = routes.len() as f64;
    let w = js::min(76., 200. / js::max(1., count));
    for (i, (number, color)) in routes.into_iter().enumerate() {
        let x = 152. + w * (i as f64 - count / 2.);
        c.set_fill_style(color);
        c.fill_rect(x + 1., 33., w - 2., 27.);
        c.set_fill_style(css("#ffffff"));
        text(number, x + w / 2., 48., 22., w - 6.);
    }
}

#[derive(Clone, Debug)]
pub struct Berth {
    pub stop: &'static BusStop,
    pub road: RoadId,
    pub width: f64,
    pub sign: f64,
    pub t: f64,
    pub span: f64,
}

// Stop locations are survey points. The street centreline and carriageway
// width are estimates, so project to the closest usable curb, not a lane.
pub fn bus_berth<'a>(stop: &'static BusStop, roads: impl IntoIterator<Item = (RoadId, &'a Road)>) -> Option<Berth> {
    if stop.kind == "중앙차로" {
        return None;
    }
    let mut best = None;
    let mut score = 5.5;
    for (id, road) in roads {
        let Road { x, z, u, v, width, .. } = *road;
        if width < 6. || road.bridge || road.freeway {
            continue;
        }
        let length = js::hypot(&[u - x, v - z]);
        if length < 3. {
            continue;
        }
        let dx = (u - x) / length;
        let dz = (v - z) / length;
        let q = (stop.z - z) * dx - (stop.x - x) * dz;
        let sign = if q < 0. { -1. } else { 1. };
        if if sign < 0. { road.back == 0. || road.divided } else { road.forward == 0. } {
            continue;
        }
        let from = road.start * 0.1;
        let to = length - road.stop * 0.1;
        let t = (stop.x - x) * dx + (stop.z - z) * dz;
        let room = js::min(t - from, to - t);
        if room < 0.92 {
            continue;
        }
        let crossing = if road.crossing != 0. && road.centre != 0. { js::abs(t - road.centre * 0.1) } else { f64::INFINITY };
        if crossing < 4. {
            continue;
        }
        let error = js::abs(js::abs(q) - width / 2. - 1.);
        if error >= score {
            continue;
        }
        // Seoul Standard Design Manual (2010), pp. 28–31 and 36–37.
        // A without the optional module, compact C, or a free-standing sign.
        // Individual roofs are not in the stop register.
        let span = if width < 10. || crossing < 10. || room < 1.65 {
            0.
        } else if room >= 4.15 {
            6.64
        } else {
            1.58
        };
        best = Some(Berth { stop, road: id, width, sign, t, span });
        score = error;
    }
    best
}
const GRAPHITE: u32 = 0x424744;
const STEEL: u32 = 0x777c7b;
/// `StreetSigns.post`: the key of a sign, its place, yaw, width and height.
pub type Post<'a> = &'a dyn Fn(&str, Vector3, f64, f64, f64);
pub fn shelter(b: &Batch, post: Post, berth: &Berth, at: &dyn Fn(f64, f64, f64) -> Vector3, yaw: f64) {
    let &Berth { stop, t, sign, span, width, .. } = berth;
    let edge = width / 2.;
    let ground = at(t, sign * edge, 0.135).y;
    let point = |d: f64, q: f64, y: f64| {
        let mut p = at(t + d * sign, (edge + q) * sign, 0.);
        p.y = ground + y;
        p
    };
    let block = |d: f64, q: f64, y: f64, l: f64, w: f64, h: f64, color: u32, key: Mat| {
        let p = point(d, q, y);
        b.block(key, p.x, p.y, p.z, w, h, l, color, yaw);
    };
    let column = |d: f64, q: f64, h: f64, w: f64| {
        let base = at(t + d * sign, sign * (edge + q), 0.135).y - ground - 0.045;
        block(d, q, (base + h) / 2., w, w, h - base, GRAPHITE, Mat::PAINT);
        block(d, q, base + 0.08, w + 0.07, w + 0.07, 0.16, STEEL, Mat::BASE);
    };
    let blue = &stop.blue[..stop.blue.len().min(if stop.green.is_empty() { 4 } else { 3 })];
    let green = &stop.green[..stop.green.len().min(4 - blue.len())];
    let key = &["stop", &stop.name, &stop.id, &blue.join(","), &green.join(",")].join("|");
    let front = yaw + sign * js::PI / 2.;
    let case_panel = |d: f64, q: f64, y: f64, w: f64, h: f64| {
        block(d, q, y, w + 0.08, 0.13, h + 0.18, GRAPHITE, Mat::BASE);
        block(d, q - 0.081, y, w, 0.036, h, 0xe1e6df, Mat::BASE);
        post(key, point(d, q - 0.142, y + h * 0.397), front, w * 0.92, js::min(h * 0.175, w * 0.23));
        for i in 0..blue.len() + green.len() {
            let line = y + (0.22 - i as f64 * 0.178) * h;
            block(
                d + w * 0.256,
                q - 0.109,
                line,
                0.41 * w,
                0.022,
                0.061 * h,
                if i < blue.len() { 0x225aae } else { 0x288844 },
                Mat::BASE,
            );
            for j in (0..2).map(f64::from) {
                block(d, q - 0.11, line - (0.066 + 0.031 * j) * h, 0.88 * w, 0.02, 0.012 * h, STEEL, Mat::BASE);
            }
        }
    };
    if !js::truthy(span) {
        // One upright board on a post. Estimated from a street video by Guui
        // station (youtu.be/kbu-lwLtStE, 28:57) with the eye at 1.6 m and the
        // bus beside it: 2.2-2.5 m high, 0.47-0.54 m wide, 1.4-1.6 m long.
        column(0., 0.77, 2.3, 0.105);
        case_panel(0., 0.68, 1.79, 0.43, 0.93);
        block(0., 0.68, 1.06, 0.51, 0.13, 0.42, GRAPHITE, Mat::BASE);
        return;
    }
    let full = span > 2.;
    let back = 2.25;
    block(0., 1.60, 2.63, span, 2.1, 0.1, STEEL, Mat::PAINT);
    block(0., 0.563, 2.57, span, 0.078, 0.16, GRAPHITE, Mat::BASE);
    block(0., back, 2.49, span, 0.15, 0.17, GRAPHITE, Mat::BASE);
    for i in (0..=if full { 5 } else { 1 }).map(f64::from) {
        let d = (i - (if full { 2.5 } else { 0.5 })) * 1.30;
        block(d, 1.6, 2.51, 0.065, 2.08, 0.14, GRAPHITE, Mat::BASE);
    }
    // Raised roof seams and a folded lip along the street edge.
    for i in (0..4).map(f64::from) {
        block(0., 0.92 + 0.45 * i, 2.691, span, 0.045, 0.027, 0xb9bab3, Mat::BASE);
    }
    block(0., 0.52, 2.636, span, 0.024, 0.035, 0xc3cbc9, Mat::BASE);
    for &d in if full { &[-2.6, -1.3, 1.3, 2.6][..] } else { &[-0.65, 0.65] } {
        column(d, back, 2.51, 0.106);
    }
    let seat = if full { 2.52 } else { 1.24 };
    // Continue the windscreen into the bay beside the poster. A waist rail
    // makes the clear pane visible from both sides of the stop.
    let pane = if full { 3.81 } else { seat };
    let center = if full { 0.65 } else { 0. };
    block(center, back, 1.06, pane, 0.033, 1.7, 0xa7d9e7, Mat::GLASS);
    block(center, back, 0.18, pane, 0.085, 0.096, STEEL, Mat::BASE);
    block(center, back, 1.02, pane, 0.065, 0.055, STEEL, Mat::BASE);
    block(0., back - 0.21, 0.392, seat, 0.36, 0.06, GRAPHITE, Mat::BASE);
    for i in (0..3).map(f64::from) {
        block(0., back - 0.07 - 0.14 * i, 0.447, seat, 0.126, 0.052, if i == 1. { 0x985e36 } else { 0xad7145 }, Mat::BASE);
    }
    for d in [-seat * 0.4, seat * 0.4] {
        block(d, back - 0.2, 0.216, 0.092, 0.32, 0.432, GRAPHITE, Mat::BASE);
    }
    // The tube burns with the street lamps and lights the floor (#24171, #32981).
    let lit = AFTER_DARK && !WEB_LOOK && b.kit.has(LED);
    block(0., 0.621, 2.478, seat, 0.09, 0.037, 0xfff6cd, if lit { LED } else { Mat::STRIP });
    if lit && LIT_GROUND {
        // It lies on the slope of the street, just over the guide tiles. Sizes est.
        let rise = at(t + 1., 0., 0.).y - at(t, 0., 0.).y;
        let turn = *Quaternion::default().set_from_euler(Euler::ordered(-js::atan2(rise, 1.), yaw, 0., Order::YXZ));
        lamp_pool(b, point(0., 1.6, 0.04), turn, 4.6, seat + if full { 5.5 } else { 3. });
    }
    post(key, point(0., back - 0.05, 2.13), front, seat, 0.424);
    // Props look toward the street, with +X against d.
    crate::scene::props::shelter_kr::dress(b, point(0., 0., 0.), front, full);
    if !full {
        return;
    }
    // Timetable case and a backlit river skyline on the end wall.
    case_panel(-1.95, back, 1.24, 1.09, 1.95);
    column(2.60, 1., 2.51, 0.106);
    block(2.60, 1.625, 1.28, 0.125, 1.21, 2.23, GRAPHITE, Mat::BASE);
    for s in [-1., 1.] {
        block(2.6 + s * 0.074, 1.625, 1.28, 0.032, 1.074, 2.065, 0x237989, Mat::LIGHT);
        block(2.6 + s * 0.097, 1.83, 1.88, 0.018, 0.34, 0.34, 0xffca62, Mat::LIGHT);
        for (q, w, h) in [(1.25, 0.22, 0.47), (1.46, 0.14, 1.05), (1.68, 0.23, 0.65), (1.95, 0.21, 0.4)] {
            block(2.6 + s * 0.097, q, 0.75 + h / 2., 0.018, w, h, 0xaddfd3, Mat::LIGHT);
        }
        block(2.6 + s * 0.097, 1.625, 0.57, 0.018, 0.96, 0.09, 0x74cbd8, Mat::LIGHT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{check, model, Value};
    use crate::scene::bus_routes::{self, nearby_bus_stops};
    use crate::scene::storefronts::testing::{batch, drawn};

    fn road(row: &Value) -> Road {
        let n = row.nums();
        let on = |i: usize| n[i] != 0.;
        Road {
            x: n[0],
            z: n[1],
            u: n[2],
            v: n[3],
            width: n[4],
            bridge: on(5),
            forward: n[6],
            back: n[7],
            freeway: on(8),
            crossing: n[11],
            start: n[16],
            stop: n[17],
            centre: n[18],
            divided: on(24),
            ..Road::default()
        }
    }
    fn berth(b: &Value) -> Option<(Berth, Road)> {
        let at = b["at"].nums();
        let stop = nearby_bus_stops(at[0], at[1], 0.5).into_iter().find(|s| s.id == b["id"].text()).unwrap();
        let roads: Vec<Road> = b["rows"].list().iter().map(road).collect();
        let berth = bus_berth(stop, (0..).zip(&roads))?;
        let road = roads[berth.road as usize].clone();
        Some((berth, road))
    }

    #[test]
    fn same_as_web() {
        crate::scene::props::BARE.set(true);
        check("scene/bus", |case, input| match case {
            "stops" => bus_routes::tests::stops(input),
            "terminals" => bus_routes::tests::terminals(),
            "berths" => {
                let one = |b: &Value| match berth(b) {
                    Some((b, _)) => {
                        Value::List(vec![b.stop.id.as_str().into(), b.road.into(), b.sign.into(), b.t.into(), b.span.into()])
                    }
                    None => Value::Null,
                };
                Value::List(input.list().iter().map(one).collect())
            }
            "shelters" => {
                let one = |b: &Value| {
                    let (berth, road) = berth(b).unwrap();
                    let (yaw, street, signs) = (b["yaw"].num(), batch(), std::cell::RefCell::new(vec![]));
                    let (sin, cos) = (js::sin(yaw), js::cos(yaw));
                    let at = |t: f64, q: f64, y: f64| {
                        v3(road.x + t * sin + q * cos, 30. + 0.02 * t + y, road.z + t * cos - q * sin)
                    };
                    let post = |key: &str, p: Vector3, yaw: f64, w: f64, h: f64| {
                        signs.borrow_mut().push(Value::List(vec![key.into(), p.into(), yaw.into(), w.into(), h.into()]));
                    };
                    shelter(&street, &post, &berth, &at, yaw);
                    let kit = street.kit.clone();
                    Value::object([("signs", Value::List(signs.take())), ("draws", model(&street.finish(), &kit))])
                };
                Value::List(input.list().iter().map(one).collect())
            }
            "signs" => {
                let one = |v: &Value| drawn(256., 64., |c| draw_stop(c, v[0].text()), &v[1]);
                Value::List(input.list().iter().map(one).collect())
            }
            _ => panic!("{case}"),
        });
    }
}
