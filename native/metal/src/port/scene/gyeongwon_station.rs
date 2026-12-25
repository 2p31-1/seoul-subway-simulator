//! src/scene/gyeongwon-station.ts
use crate::canvas::{Align, Font, Pen, Stack, canvas_map, css};
use crate::course::{Course, Platform};
use crate::geom::*;
use crate::operators;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::other_lines::apart;
use crate::scene::platform_finish::{CEILING, CEILING_PITCH, GLOSS_PAVING, ROOF_DECK};
use crate::scene::props::korail_sites;
use crate::scene::road_models::{RoadVehicle, road_body};
use crate::scene::signs::Signs;
use crate::scene::stations::canopies::{name_strip, vendors};
use crate::scene::turnout::platform_end;
use crate::scene::stations::escalators::{escalator_pair, escalators};
use crate::scene::stations::landing::{HEAD, STONE, keep_room};
use crate::scene::way::gap_at;
use std::sync::{Arc, LazyLock};

const SANS: Stack = &["sans-serif"];
const GREEN: u32 = 0x247064;
const STEEL: u32 = 0x8b9698;
const PALE: u32 = 0xd9dad6;

const ROAD_VEHICLES: Mat = mat("Seoul road vehicles");
/// Parked vehicles, shared by every lot so that they end up in one draw.
static SEDAN: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(road_body(RoadVehicle::Sedan, true, None).bound()));
static SUV: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(road_body(RoadVehicle::Suv, true, None).bound()));
static TRUCK: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(road_body(RoadVehicle::Truck, false, None).bound()));
static VAN: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(road_body(RoadVehicle::Van, false, None).bound()));

fn parked_body(kind: RoadVehicle) -> &'static Arc<Geometry> {
    match kind {
        RoadVehicle::Sedan => &SEDAN,
        RoadVehicle::Suv => &SUV,
        RoadVehicle::Truck => &TRUCK,
        _ => &VAN,
    }
}
/// A parked vehicle at a place of the world.
pub fn park_car(b: &Batch, p: Vector3, yaw: f64, kind: RoadVehicle, paint: u32) {
    if b.kit.has(ROAD_VEHICLES) {
        b.add(parked_body(kind), ROAD_VEHICLES, Matrix4::new().make_rotation_y(yaw).set_position(p.x, p.y, p.z), paint);
    }
}
pub fn gwe_parked(b: &Batch, d: f64, x: f64, y: f64, yaw: f64, kind: RoadVehicle, paint: u32) {
    if !b.kit.has(ROAD_VEHICLES) {
        return;
    }
    let body = parked_body(kind);
    b.place_r(body, ROAD_VEHICLES, d, x, y, 1., 1., 1., paint, yaw, 0., 0.);
}

pub fn gyeongwon_station(c: &Course, st: &Platform) -> bool {
    c.line.code == "Kc" && (st.stop.code == "K112" || st.stop.code == "K115" || st.stop.code == "K116")
}

pub fn gyeongwon_access(c: &Course, st: &Platform) -> Option<f64> {
    gyeongwon_station(c, st)
        .then(|| st.d + c.dir * (if st.stop.code == "K112" { 88. } else { if st.stop.code == "K115" { 78. } else { 0. } }))
}

fn draw_board(g: &Pen, w: f64, h: f64, text: &str, sub: &str) {
    g.set_fill_style(css("#144781"));
    g.fill_rect(0., 0., w, h);
    g.set_fill_style(css("#fff"));
    g.set_font(Font::new(SANS, 700, 68.));
    g.set_text_align(Align::Center);
    g.fill_text(text, w / 2., 72., w - 32.);
    g.set_font(Font::new(SANS, 400, 36.));
    g.fill_text(sub, w / 2., 115., w - 26.);
}

fn draw_elevation(g: &Pen, w: f64, h: f64) {
    let (words, _) = operators::sign("MART|MOVIE|FASHION");
    let word = |i: usize| *words.get(i).unwrap_or(&"");
    g.set_fill_style(css("#e0d6c2"));
    g.fill_rect(0., 0., w, h);
    g.set_fill_style(css("#373637"));
    g.set_font(Font::new(SANS, 700, 71.));
    g.fill_text(word(0), 47., 87., 330.);
    g.set_fill_style(css("#b32720"));
    g.set_font(Font::new(SANS, 700, 72.));
    g.fill_text(word(1), 391., 87., 280.);
    g.set_font(Font::new(SANS, 700, 61.));
    g.fill_text(word(2), 684., 87., 330.);
}

pub fn board(b: &Batch, text: &str, sub: &str) -> Mat {
    let k = format!("Gyeongwon station {text}");
    let key = mat(&k);
    if !b.kit.has(key) {
        b.kit.sign(&k, &Arc::new(canvas_map(640., 132., |g, w, h| draw_board(g, w, h, text, sub))), 0.92);
    }
    b.own_sign(key);
    key
}

// Use the photographed end of each platform, rather than putting the
// access bridge and both stair wells in the middle by default.
fn stair(b: &Batch, st: &Platform, x: f64, f: f64, dir: f64, labels: &Signs) {
    let top = 7.17;
    let cap = gyeongwon_access(&b.course, st).unwrap() + dir * 7.8;
    if let Some(pair) = escalator_pair(&b.course.line.code, &st.stop.code) {
        return escalators(b, x, f, labels.exit, f + 3.6, cap - dir * 14.4, top, dir, pair);
    }
    let tread = (top - f) / 38.;
    let step = 0.383;
    for j in js::range(0., 38.) {
        let d = cap - dir * (j + 0.5) * step;
        b.box_(Mat::GRANITE, d, x, top - (j + 0.67) * tread, 2.29, tread * 1.45, step + 0.012, 0xbfc1b9);
        b.box_(Mat::STEEL, d - dir * 0.17, x, top - (j + 0.041) * tread, 2.29, 0.021, 0.04, 0x777976);
    }
    let length = step * 38.;
    for s in [-1., 1.] {
        let side = x + s * 1.17;
        for h in [-0.2, 0.98] {
            let a = b.coord(cap, side, top + h);
            let z = b.coord(cap - dir * length, side, f + h);
            b.rod(
                if h > 0. { Mat::STEEL } else { Mat::BASE },
                a,
                z,
                if h > 0. { 0.046 } else { 0.16 },
                if h > 0. { STEEL } else { 0x808582 },
                if h > 0. { 0. } else { 0.19 },
            );
        }
        for j in js::range_to(0., 12.) {
            b.box_(Mat::STEEL, cap - dir * length * j / 12., side, top + 0.47 - (top - f) * j / 12., 0.054, 1.12, 0.056, STEEL);
        }
    }
    let d = cap - dir * (length + 1.12);
    b.box_(Mat::BUMPS, d, x, f + 0.021, 2.24, 0.038, 0.41, 0xffffff);
    b.box_(Mat::BASE, d, x, f + 2.55, 2.53, 0.65, 0.15, 0x162434);
    b.face(labels.exit, d - dir * 0.082, x, f + 2.55, 2.46, 0.61, if dir > 0. { 0. } else { PI }, 0xffffff, 0.);
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, d, x + 0.83 * s, f + 3.21, 0.054, 0.89, 0.055, STEEL);
    }
}

// Seobinggo 416550381, Eungbong 405481030. The north abutments and
// elevators are on the city side. The small windows and framing follow
// the 2017 platform photos by 駅々たり。; dimensions above rail are estimates.
fn footbridge(b: &Batch, st: &Platform, river: bool) {
    let c = &b.course;
    let s = c.dir;
    let t = if river { 99. } else { 118. };
    let at = |u: f64| st.d + s * u;
    let x = |q: f64| gap_at(c, st.d) / 2. + s * q;
    let lo = if river { -14. } else { -27.4 };
    let hi = if river { 11. } else { 9. };
    let span = hi - lo;
    let l = if river { 14. } else { 18. };
    let mid = at(t);
    let centre = x((lo + hi) / 2.);
    let trim = if river { 0x748f7c } else { GREEN };
    b.box_(Mat::CEMENT, mid, centre, 6.82, span, 0.77, l, 0xa4a19a);
    b.box_(Mat::BASE, mid, centre, 9.13, span - 0.32, 3.96, l - 0.38, 0xd2d0c7);
    b.box_(Mat::PAINT, mid, centre, 11.23, span + 0.61, 0.31, l + 0.55, trim);
    for j in js::range_to(-3., 3.) {
        b.box_(Mat::STEEL, mid + j * l / 7., centre, 6.37, span, 0.19, 0.26, 0x686c6e);
    }
    let sign = board(b, if river { "응 봉 역" } else { "서 빙 고 역" }, if river { "Eungbong Station" } else { "Seobinggo Station" });
    for side in [-1., 1.] {
        let end = mid + side * l / 2.;
        b.box_(Mat::STEEL, end, centre, 9.28, span - 0.45, 2.05, 0.111, 0x3f6271);
        for i in js::range(1., span / 1.25) {
            b.box_(Mat::BASE, end, x(lo + i * 1.25), 9.28, 0.087, 2.2, 0.22, PALE);
        }
        for y in [8.21, 9.8, 10.38] {
            b.box_(Mat::PAINT, end, centre, y, span, 0.099, 0.16, PALE);
        }
        b.face(sign, end + side * 0.16, x(0.), 9.36, 6.69, 1.39, if side == 1. { PI } else { 0. }, 0xffffff, 0.);
        b.box_(
            Mat::BASE,
            at(t + side * (l / 2. - 0.58)),
            x(lo + 2.1),
            if river { 0.17 } else { 2.72 },
            0.8,
            if river { 14.05 } else { 8.95 },
            1.03,
            0xb8b6ad,
        );
        // The enclosed landing projects out over the ends of the platforms.
        let a = if river { 84. } else { 94. };
        let z = t - l * 0.5 + 0.13;
        let h = z - a;
        let q = x(side * (if river { 6.34 } else { 7.2 }));
        b.box_(Mat::CEMENT, at((a + z) / 2.), q, 6.86, 3.91, 0.61, h + 0.5, 0xaeada9);
        b.box_(Mat::BASE, at((a + z) / 2.), q, 10.48, 3.99, 0.19, h + 0.5, PALE);
        for k in [-1., 1.] {
            b.box_(Mat::GLASS, at((a + z) / 2.), q + k * 1.82, 8.78, 0.063, 3.42, h, 0x94aeb1);
            for u in js::upto(a, z, 1.67) {
                b.box_(Mat::PAINT, at(u), q + k * 1.84, 8.72, 0.094, 3.46, 0.071, 0xc6c7c3);
            }
        }
        for k in [-1., 1.] {
            b.box_(Mat::CEMENT, at(z - 0.39), q + k * 1.54, 2.84, 0.42, 8.25, 0.53, 0xacaeab);
        }
    }
    let lift = x(lo - 0.6);
    b.box_(Mat::STEEL, mid, lift, 4.92, 3.6, 12.23, 3.38, 0x335765);
    for q in [-1.73, 0., 1.73] {
        b.box_(Mat::STEEL, mid, lift + q, 4.91, 0.11, 12.36, 3.54, 0x7e9196);
    }
    for k in js::range(0., 7.) {
        b.box_(Mat::STEEL, mid, lift, k * 1.79, 3.74, 0.096, 3.51, 0xa5adad);
    }
    b.box_(Mat::BASE, mid, lift, 11.26, 3.93, 0.39, 3.88, PALE);
    b.face(sign, mid, lift - s * 1.96, 9.64, 3.33, 0.71, -s * HALF, 0xffffff, 0.);
    if river {
        // The lift and the north stair descend to the lower street below
        // Eungbong Bridge. OSM 405481030 narrows at the last flight.
        b.box_(Mat::STEEL, mid, lift, -3.55, 3.6, 5.41, 3.38, 0x335765);
        for y in [-3.58, -1.79] {
            b.box_(Mat::STEEL, mid, lift, y, 3.74, 0.096, 3.51, 0xa5adad);
        }
        b.box_(Mat::BASE, mid, lift - s * 1.84, -2.51, 0.13, 2.56, 1.91, 0xc0c6bf);
        b.box_(Mat::CEMENT, at(109.), x(-15.23), -5.03, 6.59, 3.04, 35.41, 0x99988e);
        for j in js::range(0., 63.) {
            let d = at(106. + 0.334 * j);
            let h = 7.15 - j * 0.172;
            b.box_(Mat::GRANITE, d, x(-11.), h, 4.21, 0.223, 0.361, 0xbcb8ab);
            if j % 3. != 0. {
                continue;
            }
            b.box_r(Mat::STEEL, d, x(-11.), h + 3.04, 4.53, 0.19, 1.18, 0x93a596, 0., -s * 0.476, 0.);
            for sign in [-1., 1.] {
                b.box_(Mat::GLASS, d, x(-11. + sign * 2.09), h + 1.48, 0.091, 3.42, 1.08, 0x8ba6ad);
                b.box_(Mat::STEEL, d, x(-11. + sign * 2.12), h + 1.47, 0.132, 3.44, 0.105, 0x737d7e);
            }
        }
        b.box_(Mat::CEMENT, at(127.8), x(-14.41), -4.93, 11.64, 2.71, 4.38, 0xa8a699);
    }
    if !river {
        // The station extends into a translucent covered footbridge over
        // the storage roads, followed by a flight outside the yard.
        let d = at(123.);
        let run = 41. - hi;
        b.box_(Mat::CEMENT, d, x(hi + run / 2.), 6.91, run, 0.61, 4.22, 0xb0aea5);
        for j in js::range(0., 8.) {
            let angle = PI * (j + 0.5) / 8.;
            b.box_r(
                Mat::GLASS,
                d + 1.97 * js::cos(angle),
                x(hi + run / 2.),
                8.62 + 1.95 * js::sin(angle),
                run,
                0.091,
                0.82,
                0x61a1cb,
                0.,
                angle - HALF,
                0.,
            );
        }
        for k in [-1., 1.] {
            b.box_(Mat::GLASS, d + k * 2.03, x(hi + run / 2.), 7.97, run, 1.67, 0.082, 0x98b7bf);
            b.box_(Mat::STEEL, d + k * 2.06, x(hi + run / 2.), 7.97, run, 0.081, 0.092, STEEL);
            for j in js::through(hi, 41., 2.) {
                b.box_(Mat::STEEL, d + k * 2.04, x(j), 8.03, 0.079, 1.89, 0.083, STEEL);
            }
            b.box_(Mat::BASE, d + k * 1.75, x(40.), 2.81, 0.73, 8.12, 0.67, 0xaaa69d);
        }
        for j in js::range(0., 47.) {
            b.box_(Mat::GRANITE, at(123. + 0.342 * j), x(40.), 7.14 - j * 0.165, 3.25, 0.23, 0.36, 0xacaaa3);
        }
        b.box_(Mat::CEMENT, at(158.), x(-31.1), 2.03, 12.73, 6.39, 45.1, 0xc7c3b9);
        b.box_(Mat::STEEL, at(158.), x(-31.1), 5.31, 13.49, 0.33, 45.62, 0x64756c);
        for i in js::range_to(-6., 6.) {
            b.box_(Mat::STEEL, at(158. + 3.21 * i), x(-24.7), 2.54, 0.124, 2.36, 2.53, 0x45606c);
        }
    }
}

const WINE: u32 = 0x5a2428;
/// One window of the Eungbong walls with half a panel on either side (#19673,
/// #33961, #26739). Wine-red strips run from the head of the wall over every
/// window down to the foot of the panels, so that each panel carries a diamond
/// with a bar across it and a small pink and green lozenge on the bar. The
/// panes stand back in a sky-blue reveal. The height is read off the 1.2 m
/// name plates.
fn eungbong_wall(b: &Batch, p: &dyn Fn(f64, f64, f64) -> Vector3, v: f64, g: f64) {
    let sky = 0x86bdda;
    let (face, back, foot, head, inset) = (9.86, 10.2, 1.2, 6.15, 0.42);
    let bar = (foot + head) / 2.;
    let m = v + g / 2.;
    let w = v + g;
    let half = g / 2. - inset;
    let peak = head - inset * (head - foot) / (g / 2.);
    let base = |q: [Vector3; 4], color: u32| b.quad(Mat::BASE, q[0], q[1], q[2], q[3], color, 1.);
    base([p(v, face, foot), p(m - half, face, foot), p(m, face, peak), p(v, face, peak)], sky);
    base([p(m + half, face, foot), p(w, face, foot), p(w, face, peak), p(m, face, peak)], sky);
    base([p(v, face, peak), p(w, face, peak), p(w, face, 6.22), p(v, face, 6.22)], sky);
    for o in [-1., 1.] {
        base([p(m + o * half, face, foot), p(m + o * half, back, foot), p(m, back, peak), p(m, face, peak)], 0x6f9db6);
    }
    b.quad(Mat::GLASS, p(m - half, back, foot), p(m + half, back, foot), p(m, back, peak), p(m, back, peak), 0x93aca6, 1.);
    // Flat strips, `t` wide along the wall or, for level ones, up it.
    let strip = |x: f64, [d, h]: [f64; 2], [e, k]: [f64; 2], t: f64| {
        let (a, c) = if h == k { (0., t / 2.) } else { (t / 2., 0.) };
        b.quad(Mat::PAINT, p(d - a, x, h - c), p(d + a, x, h + c), p(e + a, x, k + c), p(e - a, x, k - c), WINE, 1.);
    };
    let near = face - 0.03;
    strip(near, [m, head], [v, foot], 0.11);
    strip(near, [m, head], [w, foot], 0.11);
    strip(near, [v, head], [v + g / 4., bar], 0.11);
    strip(near, [w, head], [w - g / 4., bar], 0.11);
    strip(near, [v, bar], [v + g / 4., bar], 0.12);
    strip(near, [w - g / 4., bar], [w, bar], 0.12);
    let frame = back - 0.04;
    let at = |h: f64| half * (peak - h) / (peak - foot);
    for o in [-1., 1.] {
        strip(frame, [m + o * (half - 0.09), foot], [m, peak - 0.2], 0.2);
    }
    for h in [2.25, bar] {
        strip(frame, [m - at(h), h], [m + at(h), h], 0.13);
    }
    strip(frame, [m, foot], [m, bar], 0.12);
    let mark = near - 0.02;
    for (o, color) in [(1., 0xd9a596), (-1., 0x3f7a5c)] {
        let tip = p(v, mark, bar + o * 0.33);
        b.quad(Mat::PAINT, p(v - 0.21, mark, bar + o * 0.05), p(v + 0.21, mark, bar + o * 0.05), tip, tip, color, 1.);
    }
}
// The comb of white triangular roof panels and the blue lattice along
// the Jungnangcheon side are distinctive in the Eungbong aerial view.
fn eungbong_roof(b: &Batch, st: &Platform, labels: &Signs, f: f64) {
    let c = &b.course;
    let dir = c.dir;
    let centre = |d: f64| gap_at(c, d) / 2.;
    let first = st.d - dir * 141.;
    let last = st.d + dir * 92.;
    let a = js::min(first, last);
    let z = js::max(first, last);
    // Deep rafters and purlins of a clear blue (932, 19673); the shade under
    // the deck takes about a third of it.
    let blue = tint(0x1f62b0, 1.5);
    for s in [-1., 1.] {
        let q = |d: f64| centre(d) + s * 9.86;
        for x in [2., 4.7, 7.4] {
            let y = 8.7 - (x - 1.84) * 0.2764;
            b.sweep_with(
                Mat::PAINT,
                a,
                z,
                &[P(s * (x - 0.05), y), P(s * (x - 0.05), y - 0.2), P(s * (x + 0.05), y - 0.2), P(s * (x + 0.05), y)],
                blue,
                1.,
                2.,
                Sweep { shift: Some(&centre), ..Sweep::default() },
            );
        }
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(0., 6.22), P(s * 0.99, 6.22), P(s * 0.99, 6.53), P(0., 6.53)],
            0xd8dcdb,
            1.,
            2.,
            Sweep { shift: Some(&q), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::GLASS,
            a,
            z,
            &[P(s * 0.1, 9.11), P(s * 1.86, 8.67)],
            0xaed4dc,
            2.,
            2.,
            Sweep { shift: Some(&centre), ..Sweep::default() },
        );
        b.sweep_with(
            Mat::PAINT,
            a,
            z,
            &[P(-s * 0.06, 6.1), P(-s * 0.06, 6.2)],
            WINE,
            1.7,
            2.,
            Sweep { shift: Some(&q), ..Sweep::default() },
        );
        let n = 24.;
        let pitch = (z - a) / n;
        for i in js::range(0., n) {
            let d = a + i * pitch;
            let e = d + pitch;
            let p = |u: f64, x: f64, h: f64| b.coord(u, centre(u) + s * x, h);
            let high = p(d, 1.82, 8.82);
            let low = p(d, 10.53, 6.43);
            let end = p(e, 10.53, 6.43);
            let ridge = p(e, 1.82, 8.82);
            let point = p((d + e) / 2., 7.61, 8.56);
            for [v, w] in [[high, low], [low, end], [end, ridge], [ridge, high]] {
                b.quad(Mat::BASE, v, w, point, point, if i % 4. == 1. { 0xc2c6c5 } else { 0xe1e3df }, 2.4);
            }
            // From (x, h) to (x, h), `deep` in height.
            let rafter = |u: f64, [x, h]: [f64; 2], [q, k]: [f64; 2], deep: f64, wide: f64| {
                let (dx, dy) = (s * (q - x), k - h);
                let turn = js::atan2(dy, js::abs(dx)) * js::sign(dx);
                b.box_r(Mat::PAINT, u, centre(u) + s * (x + q) / 2., (h + k) / 2., js::hypot(&[dx, dy]), deep, wide, blue, 0., 0., turn);
            };
            rafter(d, [0., 8.92], [10.55, 6.19], 0.36, 0.16);
            eungbong_wall(b, &p, d, pitch / 2.);
            eungbong_wall(b, &p, d + pitch / 2., pitch / 2.);
            if i % 2. != 0. {
                let at = d + 0.03 * pitch;
                let x = centre(at) + s * 9.74;
                b.box_(Mat::PAINT, at, x, f + 1.72, 0.04, 1.16, 0.48, 0x8f9395);
                b.face(labels.pole, at, x - s * 0.025, f + 1.72, 0.42, 1.1, -s * HALF, 0xffffff, 0.);
            }
            // Dark ribbed deck and clear strips between the rafters.
            let under = |from: f64, to: f64, key: Mat, color: u32, light: f64| {
                b.sweep_with(
                    key,
                    d + from * pitch,
                    d + to * pitch,
                    &[P3(s * 1.84, 8.75, light), P3(s * 10.45, 6.37, light)],
                    color,
                    0.8,
                    3.2,
                    Sweep { shift: Some(&centre), ..Sweep::default() },
                )
            };
            under(0., 0.3, ROOF_DECK, 0x7b8083, 1.1);
            under(0.3, 0.46, Mat::BASE, 0xeef3f5, 3.6);
            under(0.46, 0.8, ROOF_DECK, 0x7b8083, 1.1);
            under(0.8, 1., Mat::BASE, 0xeef3f5, 3.6);
            for k in [0.3, 0.46, 0.8] {
                rafter(d + k * pitch, [1.84, 8.62], [9.86, 6.36], 0.16, 0.09);
            }
            b.rod(Mat::STEEL, p(d, 5.41, 7.43), p(d, 9.86, 5.43), 0.089, STEEL, 0.145);
        }
    }
}

// OSM 159603684 wraps the two 848399340/1 islands. The covered Kd
// platform follows the March 2024 Wikimedia platform view, including the
// square ceiling grid, silver columns, and blue 3/4 destination blades.
/// Move a board that hangs over the middle of Wangsimni out of the piers,
/// which stand 9 m apart. `reach` is half its length and half a pier, and
/// `keep` the room it leaves to the boarding signs beside every third pier.
pub fn between_piers(c: &Course, st: &Platform, d: f64, reach: f64, keep: f64) -> f64 {
    if c.line.code != "Kc" || st.stop.code != "K116" {
        return d;
    }
    st.d + c.dir * pier_gap(c.dir * (d - st.d), reach, keep)
}
fn pier_gap(t: f64, reach: f64, keep: f64) -> f64 {
    let k = js::floor((t + 80.) / 9.);
    let start = -80. + 9. * k;
    // No piers stand around the stairs in the middle.
    let [from, to] = if t > -17. && t < 19. { [-17., 19.] } else { [start, start + 9.] };
    let first = if keep > 0. && k % 3. == 0. && from == start { 2.25 + keep } else { reach };
    t.clamp(from + first, to - reach)
}

/// A rectangle, metres past the middle of the station by metres across it.
type Area = [[f64; 2]; 2];
/// The room over the escalators of Wangsimni, cut out of the building above the
/// Gyeongui–Jungang platform. Its floor is level with their upper landing. The
/// photographs of the hall (26263, 24924, 26840) do not give its size or its
/// place, so both are estimates that keep clear of the wires and of the Bundang
/// platform.
pub const WANGSIMNI_ROOM: Area = [[-12., 36.], [-2., 14.4]];
pub const WANGSIMNI_FLOOR: f64 = 7.17;
/// The well of the escalators, open from the platform ceiling to that floor.
pub const WANGSIMNI_WELL: Area = [[-3.2, 7.95], [4.89, 7.49]];

/// What is left of `area` around `hole`.
fn around([[a, z], [l, r]]: Area, [[from, to], [left, right]]: Area) -> Vec<Area> {
    let [u, v] = [from, to].map(|t| t.clamp(a, z));
    let [p, q] = [left, right].map(|x| x.clamp(l, r));
    if v - u < 1e-6 || q - p < 1e-6 {
        return vec![[[a, z], [l, r]]];
    }
    [[[a, u], [l, r]], [[v, z], [l, r]], [[u, v], [l, p]], [[u, v], [q, r]]]
        .into_iter()
        .filter(|[[a, z], [l, r]]| z - a > 1e-6 && r - l > 1e-6)
        .collect()
}

/// Floor, walls, ceiling and lamps of the room, and the rail around the well.
fn wangsimni_room(b: &Batch, st: &Platform) {
    let c = &b.course;
    let at = |t: f64| st.d + c.dir * t;
    let x = |q: f64, d: f64| if c.dir == 1. { q } else { gap_at(c, d) - q };
    let y = WANGSIMNI_FLOOR;
    let [[a, z], [l, r]] = WANGSIMNI_ROOM;
    let [[from, to], [left, right]] = WANGSIMNI_WELL;
    let ends = |a: f64, z: f64| [js::min(at(a), at(z)), js::max(at(a), at(z))];
    let flat = |key: Mat, [[a, z], [l, r]]: Area, h: f64, color: u32, pitch: f64| {
        let ([a, z], w) = (ends(a, z), (r - l) / 2.);
        let shift = |d: f64| x((l + r) / 2., d);
        b.sweep_with(key, a, z, &[P(-w, h), P(w, h)], color, pitch, 3.2, Sweep { shift: Some(&shift), ..Sweep::default() });
    };
    for part in around(WANGSIMNI_ROOM, WANGSIMNI_WELL) {
        flat(GLOSS_PAVING, part, y, STONE, 2.4);
    }
    flat(CEILING, WANGSIMNI_ROOM, y + HEAD - 0.01, 0xe9e9e6, CEILING_PITCH);
    let box_ = |mat: Mat, t: f64, q: f64, h: f64, w: f64, height: f64, len: f64, tint: u32| {
        b.box_(mat, at(t), x(q, at(t)), h, w, height, len, tint);
    };
    let (mid, middle) = ((a + z) / 2., (l + r) / 2.);
    for q in [l + 0.03, r - 0.03] {
        box_(Mat::BASE, mid, q, y + HEAD / 2., 0.06, HEAD, z - a, STONE);
        box_(Mat::BASE, mid, q, y + 0.06, 0.09, 0.12, z - a, 0x3c3d3e);
    }
    for t in [a + 0.03, z - 0.03] {
        box_(Mat::BASE, t, middle, y + HEAD / 2., r - l, HEAD, 0.06, STONE);
        box_(Mat::BASE, t, middle, y + 0.06, r - l, 0.12, 0.09, 0x3c3d3e);
    }
    // Small lamps set in the ceiling (26263, 26840).
    for t in js::through(a + 1.6, z - 1.6, 2.8) {
        for q in js::through(l + 1.7, r - 1.7, 2.6) {
            box_(Mat::LAMP, t, q, y + HEAD - 0.02, 0.18, 0.02, 0.18, 0xfff6e6);
        }
    }
    // Pale panels line the well from the platform ceiling up to the floor.
    let (long, wide, deep) = (to - from, right - left, y - 5.5);
    let (half, across) = ((from + to) / 2., (left + right) / 2.);
    for (q, o) in [(left, -1.), (right, 1.)] {
        box_(Mat::BASE, half, q + o * 0.03, y - deep / 2., 0.06, deep - 0.01, long, 0xd6d6d2);
        box_(Mat::GLASS, half - 0.25, q + o * 0.08, y + 0.52, 0.03, 0.96, long - 0.5, 0xa9bcbd);
        box_(Mat::STEEL, half - 0.25, q + o * 0.08, y + 1.05, 0.06, 0.05, long - 0.5, STEEL);
        for t in js::through(from, to - 0.5, 1.75) {
            box_(Mat::STEEL, t, q + o * 0.08, y + 0.52, 0.05, 1.04, 0.05, STEEL);
        }
    }
    for t in [from - 0.03, to + 0.03] {
        box_(Mat::BASE, t, across, y - deep / 2., wide + 0.12, deep - 0.01, 0.06, 0xd6d6d2);
    }
    box_(Mat::GLASS, from - 0.08, across, y + 0.52, wide + 0.16, 0.96, 0.03, 0xa9bcbd);
    box_(Mat::STEEL, from - 0.08, across, y + 1.05, wide + 0.22, 0.05, 0.06, STEEL);
    let sides = [x(l, at(mid)), x(r, at(mid))];
    keep_room(b, ends(a, z), [js::min(sides[0], sides[1]), js::max(sides[0], sides[1])], y);
}

fn wangsimni(b: &Batch, st: &Platform, f: f64, labels: &Signs, aprons: &[Apron]) {
    let c = &b.course;
    let s = c.dir;
    let at = |t: f64| st.d + s * t;
    let x = |q: f64, d: f64| if s == 1. { q } else { gap_at(c, d) - q };
    let a = at(-131.);
    let z = at(153.);
    let lo = js::min(a, z);
    let hi = js::max(a, z);
    // The slab under the building, thinner under the room and open at its well.
    let slab = |[[a, z], [l, r]]: Area, under: f64, top: f64| {
        let w = (r - l) / 2.;
        let shift = |d: f64| x((l + r) / 2., d);
        let outline = [P(-w, under), P(-w, top), P(w, top), P(w, under), P(-w, under)];
        let (a, z) = (js::min(at(a), at(z)), js::max(at(a), at(z)));
        b.sweep_with(Mat::CEMENT, a, z, &outline, 0x777779, 3., 2., Sweep { shift: Some(&shift), ..Sweep::default() });
    };
    for part in around([[-131., 153.], [-28.6, 42.6]], WANGSIMNI_ROOM) {
        slab(part, 6.875, 8.285);
    }
    for part in around(WANGSIMNI_ROOM, WANGSIMNI_WELL) {
        slab(part, 6.875, WANGSIMNI_FLOOR - 0.01);
    }
    wangsimni_room(b, st);
    for u in js::through(-126., 150., 6.) {
        let d = at(u);
        for [_, [l, r]] in around([[u - 0.28, u + 0.28], [-28.675, 42.675]], WANGSIMNI_WELL) {
            b.box_(Mat::STEEL, d, x((l + r) / 2., d), 6.74, r - l, 0.38, 0.56, 0x60625f);
        }
        for q in [-26., -16., 41.48] {
            if q == -26. && u >= 126. {
                continue; // north end of the taxi loop
            } // north end of the taxi loop
            b.box_(Mat::CEMENT, d, x(q, d), 2.61, 1.26, 9.26, 1.31, 0xb5b8b3);
            b.box_(Mat::BASE, d, x(q, d), 5.86, 1.65, 1.01, 2.18, 0x8c908c);
        }
    }
    let left = 19.97;
    let right = 28.69;
    let mid = (left + right) / 2.;
    // Beside the shared Bundang line that platform comes from its own model.
    let apart = apart(c, &c.line.code, "Kd", &st.stop.name);
    if !apart {
        let p = js::min(at(-88.), at(127.));
        let q = js::max(at(-88.), at(127.));
        let axis = |d: f64| x(mid, d);
        let w = (right - left) / 2.;
        b.sweep_with(
            Mat::CEMENT,
            p,
            q,
            &[P(-w, -2.53), P(-w, f - 0.081), P(w, f - 0.081), P(w, -2.53)],
            0xa3a3a1,
            2.,
            1.5,
            Sweep { shift: Some(&axis), ..Sweep::default() },
        );
        b.sweep_with(Mat::GRANITE, p, q, &[P(-w, f), P(w, f)], 0xe5e6e3, 2.41, 1.5, Sweep { shift: Some(&axis), ..Sweep::default() });
        for sign in [-1., 1.] {
            let rim = |d: f64| axis(d) + sign * s * (w - 0.19);
            let bar = |d: f64| axis(d) + sign * s * (w - 0.66);
            b.sweep_with(
                Mat::BUMPS,
                p,
                q,
                &[P(-0.15, f + 0.012), P(0.15, f + 0.012)],
                0xeec546,
                0.6,
                2.,
                Sweep { shift: Some(&bar), ..Sweep::default() },
            );
            b.sweep_with(
                Mat::BASE,
                p,
                q,
                &[P(-0.125, f + 2.29), P(-0.125, f + 2.93), P(0.125, f + 2.93), P(0.125, f + 2.29)],
                0xc9cbcb,
                1.,
                2.,
                Sweep { shift: Some(&rim), ..Sweep::default() },
            );
            b.sweep_with(
                Mat::PAINT,
                p,
                q,
                &[P(-0.135, f + 2.38), P(-0.135, f + 2.46), P(0.135, f + 2.46), P(0.135, f + 2.38)],
                0xe4b332,
                1.,
                2.,
                Sweep { shift: Some(&rim), ..Sweep::default() },
            );
            b.sweep_with(
                Mat::GLASS,
                p,
                q,
                &[P(0., f + 0.13), P(0., f + 2.32)],
                0x91a9ac,
                1.,
                2.,
                Sweep { shift: Some(&rim), ..Sweep::default() },
            );
            for i in js::range(0., 86.) {
                let d = at(-86.8 + 2.486 * i);
                b.box_(Mat::STEEL, d, rim(d), f + 1.19, 0.178, 2.41, 0.16, 0xc8c9c8);
                b.box_(Mat::RUBBER, d + 1.21, rim(d), f + 1.19, 0.061, 2.32, 0.037, 0x273231);
                b.box_(Mat::STEEL, d, rim(d), f + 0.11, 0.15, 0.21, 2.5, 0xacb1b4);
            }
            let key = board(
                b,
                if sign < 0. { "청량리     ③  →" } else { "←  ④    선릉  기흥  수원  인천" },
                if sign < 0. { "Cheongnyangni" } else { "Seolleung    Giheung    Suwon    Incheon" },
            );
            for u in js::through(-78., 107., 22.) {
                let d = at(u);
                let r = axis(d) + s * sign * 2.14;
                b.box_(Mat::BASE, d, r, 4.11, 3.46, 0.68, 0.128, 0x203a55);
                for k in [-1., 1.] {
                    b.face(key, d + k * 0.071, r, 4.11, 3.41, 0.659, if k > 0. { PI } else { 0. }, 0xffffff, 0.);
                    b.box_(Mat::STEEL, d, r + k * 1.23, 4.99, 0.036, 1.11, 0.046, 0xa09e95);
                }
            }
        }
    }
    for q in [6.19, mid].into_iter().filter(|q| *q != mid || !apart) {
        let width = if q == mid { 8.31 } else { 8.17 };
        let center = |d: f64| x(q, d);
        // Pale coffers with grey panels hang over the platforms only. Broad ribs
        // cross every 1.29 m, estimated from the piers in the photographs.
        // It is open over the escalators that lead to the room.
        let over = [[-131., 153.], [q - width / 2., q + width / 2.]];
        let sheet = |mat: Mat, [[a, z], [l, r]]: Area, h: f64, k: f64, color: u32, pitch: f64| {
            let w = (r - l) / 2.;
            let shift = |d: f64| x((l + r) / 2., d);
            let (a, z) = (js::min(at(a), at(z)), js::max(at(a), at(z)));
            b.sweep_with(mat, a, z, &[P3(-w, h, k), P3(w, h, k)], color, pitch, 2., Sweep { shift: Some(&shift), ..Sweep::default() });
        };
        for part in around(over, WANGSIMNI_WELL) {
            sheet(Mat::BASE, part, 5.59, 1.5, 0x6f7579, 1.6);
        }
        for k in [-1., 1.] {
            b.sweep_with(
                Mat::BASE,
                lo,
                hi,
                &[P3(k * width / 2., 5.5, 1.1), P3(k * width / 2., 6.2, 0.7)],
                0x9aa0a3,
                1.6,
                2.,
                Sweep { shift: Some(&center), ..Sweep::default() },
            );
        }
        for i in js::range_to(-3., 3.) {
            let rib = [over[0], [q + i * 1.29 - 0.2, q + i * 1.29 + 0.2]];
            for part in around(rib, WANGSIMNI_WELL) {
                sheet(Mat::PAINT, part, 5.53, 1.7, 0xcbd0d2, 1.);
            }
        }
        for u in js::upto(-86., 127., 1.29) {
            for part in around([[u - 0.2, u + 0.2], over[1]], WANGSIMNI_WELL) {
                sheet(Mat::PAINT, part, 5.525, 1.7, 0xcbd0d2, 1.);
            }
        }
        for u in js::through(-80., 114., 9.) {
            let d = at(u);
            if q == mid {
                for sign in [-1., 1.] {
                    b.box_(Mat::LAMP, d, center(d) + sign * 2.67, 5.43, 0.134, 0.077, 7.86, 0xe5e7df);
                }
            }
            if u.abs() < 12. {
                continue;
            }
            // Enamelled panels stand on a granite foot with a dark cap.
            b.box_(Mat::BASE, d, center(d), 3.95, 1.06, 6.26, 1.26, 0xccd2d5);
            b.box_(Mat::BASE, d, center(d), f + 0.6, 1.12, 1.2, 1.32, 0xaba8a2);
            b.box_(Mat::RUBBER, d, center(d), f + 0.07, 1.14, 0.14, 1.34, 0x2b2d2f);
            b.box_(Mat::BASE, d, center(d), f + 1.2, 1.14, 0.07, 1.34, 0x3f4346);
            for y in [2.05, 2.95, 3.85] {
                b.box_(Mat::BASE, d, center(d), f + y, 1.064, 0.012, 1.264, 0x73787b);
            }
            // Blue name strips look along the platform (33998).
            if let Some(name) = labels.upright {
                for o in [-1., 1.] {
                    name_strip(b, name, d, center(d), f + 2.45, 0.632, o, true, false);
                }
            }
            if q == mid {
                b.box_(Mat::BASE, d + 2.6, center(d), f + 0.48, 1.04, 0.11, 2.61, 0x977055);
                for v in [1.63, 3.63] {
                    b.box_(Mat::STEEL, d + v, center(d), f + 0.21, 0.93, 0.432, 0.17, STEEL);
                }
            }
        }
        // Drinks, coffee and snacks in a row between two piers (40098).
        if q != mid {
            // A grey stock cabinet closes the row at either end.
            let [row, last] = [59.5 - s * 0.62, 59.5 + s * 3.1].map(at);
            vendors(b, row, center(row), f, -s, &[0xa4a8ab, 0xc3c6c7, 0x9da2a5, 0xe0a81e], true);
            vendors(b, last, center(last), f, -s, &[0xa4a8ab], true);
            // Between the piers: broad benches with people on both sides, and
            // signs for either track side by side (20180). Their bays are
            // estimates.
            let inside = |d: f64| d > platform_end(c, st, -1.) + 3. && d < platform_end(c, st, 1.) - 3.;
            for (k, u) in js::through(-80., 114., 9.).enumerate() {
                if js::abs(u) < 18. {
                    continue;
                }
                let d = at(u + 4.5);
                if k % 2 == 0 && inside(d) {
                    korail_sites::bench(b, &st.stop.code, d, center(d), f);
                }
                let d = at(u + 2.25);
                if k % 3 == 0 && inside(d) {
                    for o in [-1., 1.] {
                        korail_sites::direction(b, &st.stop.code, o < 0., o * s, d, center(d) + o * s * 1.9, 5.53, f + 2.95);
                    }
                }
            }
        }
        stair(b, st, x(q, st.d), f, s, labels);
    }
    // Single stones in two shades stand out of step over the island (4238,
    // 27986). Size and pitch are estimates from the slabs beside them.
    for &Apron { left, right, .. } in aprons {
        for (i, u) in js::upto(-84., 126., 1.8).enumerate() {
            let d = js::round(at(u) / 0.6) * 0.6;
            let (mut k, mut q) = (0, left + 1.62 + (i % 2) as f64 * 1.2);
            while q + 0.6 < right - 1.6 {
                let color = if (i + k) % 2 > 0 { 0x80878a } else { 0x4b4e51 };
                b.sweep(Mat::BASE, d + 0.006, d + 0.594, &[P(q + 0.006, f + 0.009), P(q + 0.594, f + 0.009)], color, 2.4, 0.4);
                k += 1;
                q += 2.4;
            }
        }
    }
    wangsimni_mall(b, st);
}

// OSM 159603684, 1258113340/41 and 1258207418 give the station plan
// and the 20/33/66 m terraces. Roof pitch, ribs, paint and openings
// follow Seoul Institute aerials 06P02201Dc32000, 06P02302Dc62000 and
// 06P02304Dc72000. Distances below run north, offsets run east.
fn wangsimni_mall(b: &Batch, st: &Platform) {
    let c = &b.course;
    let s = c.dir;
    let at = |t: f64| st.d + s * t;
    let x = |q: f64, d: f64| if s == 1. { q } else { gap_at(c, d) - q };
    let point = |t: f64, q: f64, h: f64| b.coord(at(t), x(q, at(t)), h);
    let box_ = |mat: Mat, t: f64, q: f64, h: f64, w: f64, height: f64, len: f64, tint: u32| {
        let d = at(t);
        b.box_(mat, d, x(q, d), h, w, height, len, tint);
    };
    let pink = 0xb89479;
    let cream = 0xd8c1a6;
    let dark = 0x363b3e;
    let ivory = 0xe8e6e0;
    let glass = 0x355859;
    let rgba = [0x9f9b96, 0x3a4653, 0x222228, 0xeeeae3, 0xc1c0bb];
    let rng = random(558.);
    // The railway runs through the open ground storey. Two parking levels
    // with continuous dark vent strips sit below the light blue top deck.
    for [l, r] in [[-131., -65.], [-65., 6.], [6., 79.], [79., 153.]] {
        let t = (l + r) / 2.;
        let len = r - l + 0.17;
        // The parking levels leave out the room over the escalators.
        let whole = [[l - 0.085, r + 0.085], [-28.28, 43.32]];
        for [[a, z], [p, q]] in around(whole, WANGSIMNI_ROOM) {
            box_(Mat::BASE, (a + z) / 2., (p + q) / 2., 13.66, q - p, 10.89, z - a, pink);
        }
        let [[a, z], [p, q]] = WANGSIMNI_ROOM;
        let (a, z) = (js::max(a, whole[0][0]), js::min(z, whole[0][1]));
        if a < z {
            let under = WANGSIMNI_FLOOR + HEAD;
            box_(Mat::BASE, (a + z) / 2., (p + q) / 2., (under + 19.105) / 2., q - p, 19.105 - under, z - a, pink);
        }
        box_(Mat::BASE, t, 7.52, 19.15, 71.8, 0.26, len, 0x697073);
        for side in [-1., 1.] {
            let q = 7.52 + side * 35.93;
            box_(Mat::BASE, t, q, 19.72, 0.36, 1.31, len, cream);
            for y in [10.34, 14.58] {
                box_(Mat::RUBBER, t, q, y, 0.23, 1.78, len - 0.55, dark);
                box_(Mat::CEMENT, t, q, y - 0.97, 0.45, 0.28, len, cream);
            }
            for u in js::upto(l + 0.14, r, 5.55) {
                box_(Mat::BASE, u, q, 13.5, 0.54, 11.36, 0.55, pink);
            }
        }
    }
    for t in [-131.18, 153.14] {
        box_(Mat::BASE, t, 7.52, 19.71, 71.81, 1.28, 0.41, cream);
        for y in [10.34, 14.58] {
            box_(Mat::RUBBER, t, 7.52, y, 69.84, 1.86, 0.31, dark);
            box_(Mat::CEMENT, t, 7.52, y - 0.97, 71.73, 0.31, 0.53, cream);
        }
        for q in js::through(-27.96, 43.22, 5.43) {
            box_(Mat::BASE, t, q, 13.49, 0.71, 11.37, 0.64, pink);
        }
    }
    for [q, l, r] in
        [[-12.8, -127., -72.], [-0.9, -127., -72.], [5.1, -127., -72.], [17.41, -127., 26.], [23.21, -127., 26.], [40.26, -127., 106.]]
    {
        for t in js::upto(l, r - 2.61, 2.61) {
            let d = at(t);
            box_(Mat::PAINT, t + 1.3, q, 19.307, 5.44, 0.04, 2.49, 0x8398a5);
            box_(Mat::PAINT, t, q, 19.337, 5.49, 0.038, 0.094, PALE);
            if rng.next() < 0.49 {
                continue;
            }
            let paint = rgba[(rng.next() * rgba.len() as f64).floor() as usize];
            gwe_parked(
                b,
                d + 1.31 * s,
                x(q, d),
                19.343,
                (if rng.next() < 0.5 { -1. } else { 1. }) * HALF,
                if rng.next() < 0.34 { RoadVehicle::Suv } else { RoadVehicle::Sedan },
                paint,
            );
        }
    }
    for q in [-8.82, -7.6, -6.38, -5.16, -3.94] {
        let paint = ([0xe8e4df, 0xb2c75e, 0x3d9bb7, 0xeab153, 0xb35944])[js::round((q + 8.82) / 1.22) as usize];
        box_(Mat::PAINT, -100.1, q, 19.31, 1.22, 0.05, 58.04, paint);
    }
    // Lower public entrance and tan cinema wing with a recessed glass
    // walkway, roof plant, glazed shaft and perforated equipment screens.
    box_(Mat::BASE, -45.31, -7.27, 25.91, 39.24, 13.43, 51.59, cream);
    box_(Mat::BASE, -45.31, -7.27, 32.63, 39.72, 0.43, 52.24, pink);
    box_(Mat::BASE, 5.14, 5.02, 23.11, 13.98, 7.82, 50.19, cream);
    box_(Mat::BASE, 4.92, -35.16, 15.16, 15.77, 13.63, 65.49, cream);
    box_(Mat::BASE, 80.46, -34.38, 17.44, 18.3, 18.36, 94.58, cream);
    box_(Mat::BASE, 84.84, -35.82, 26.8, 15.11, 0.37, 80.41, 0x75824a);
    // The west elevation steps out over the passenger drop-off. Keep the
    // road clear beneath the canopy and support it inside the kerb line.
    box_(Mat::CEMENT, 50., -35.77, 8.07, 15.26, 0.69, 154.91, pink);
    box_(Mat::BASE, 50., -30.98, 3.21, 9.97, 9.12, 154.86, cream);
    box_(Mat::BASE, 50., -36.04, 3.08, 0.23, 7.61, 151.63, glass);
    for t in js::upto(-25., 126., 5.61) {
        box_(Mat::CEMENT, t, -36.97, 3.12, 1.39, 9.34, 0.85, cream);
        box_(Mat::LAMP, t + 2.71, -39.92, 7.66, 0.21, 0.09, 4.68, 0xfff1ce);
        box_(Mat::STEEL, t, -43.14, 14.87, 0.29, 12.9, 0.088, 0xaa9381);
    }
    for h in [10.09, 14.04, 17.51] {
        box_(Mat::BASE, 56.76, -43.64, h, 0.31, 1.89, 137.31, 0x493e36);
        box_(Mat::BASE, 56.76, -43.83, h, 0.16, 1.71, 136.88, glass);
        box_(Mat::CEMENT, 56.76, -43.96, h - 1.12, 0.78, 0.32, 138.22, cream);
        for t in js::through(-11., 124., 2.16) {
            box_(Mat::STEEL, t, -43.94, h, 0.18, 1.79, 0.092, 0x896f59);
        }
    }
    for t in js::through(35., 126., 3.18) {
        box_(Mat::BASE, t, -43.58, 22.38, 0.34, 8.01, 3.09, 0xd7c7ae);
    }
    for t in [38.46, 122.72] {
        box_(Mat::BASE, t, -37.17, 27.75, 9.17, 2.74, 5.6, 0xe4d7c9);
    }
    const ELEVATION: Mat = mat("Gyeongwon Wangsimni west elevation");
    let key = ELEVATION;
    if !b.kit.has(key) {
        b.kit.sign("Gyeongwon Wangsimni west elevation", &Arc::new(canvas_map(1024., 128., draw_elevation)), 0.71);
    }
    b.own_sign(key);
    let d = at(70.67);
    b.face(key, d, x(-43.83, d), 24.17, 28.72, 3.59, -s * HALF, 0xffffff, 0.);
    for q in [-27.02, 12.43] {
        for y in [21.54, 25.54, 29.61] {
            box_(Mat::BASE, -45.26, q, y, 0.26, 2.26, 48.84, glass);
            box_(Mat::STEEL, -45.26, q, y - 1.18, 0.48, 0.21, 49.21, pink);
            for i in js::upto(-69., -21., 2.43) {
                box_(Mat::STEEL, i, q, y, 0.33, 2.27, 0.09, 0x727b71);
            }
        }
    }
    for q in [-22.1, -8.52, 5.1] {
        for t in [-62., -50., -38.] {
            box_(Mat::BASE, t, q, 33.75, 9.29, 2.15, 6.12, 0x999d96);
            for h in [33.1, 33.56, 34.02, 34.48] {
                box_(Mat::STEEL, t - 3.17, q, h, 8.93, 0.18, 0.22, 0x525856);
            }
        }
    }
    for h in [21.4, 24.9] {
        box_(Mat::BASE, -71.26, -7.27, h, 37.78, 2.42, 0.31, glass);
    }
    for q in js::upto(-25., 12., 2.84) {
        box_(Mat::BASE, -71.43, q, 23.12, 0.17, 6.51, 0.31, cream);
    }
    for t in [-72.7, -74.1, -75.5] {
        box_(Mat::STEEL, t, -6.66, 27.4, 39.25, 0.19, 1.32, 0x97a69d);
    }
    // A narrow green glass landmark sits just south of the dome on the
    // plaza side. Its approximate height follows the original 88 m proposal.
    box_(Mat::BASE, 16.6, -32.37, 47.47, 12.52, 78.24, 13.46, 0x235044);
    box_(Mat::BASE, 16.6, -32.37, 86.75, 12.74, 0.38, 13.71, 0x38534a);
    for h in [79.71, 81.06, 82.41] {
        box_(Mat::LAMP, 16.6, -38.95, h, 0.12, 0.25, 2.26, 0xeae9d7);
    }
    for t in [15.54, 17.66] {
        box_(Mat::LAMP, t, -38.95, 81.06, 0.12, 2.87, 0.24, 0xeae9d7);
    }
    for h in js::upto(22., 86., 2.04) {
        box_(Mat::STEEL, 16.6, -32.37, h, 12.73, 0.091, 13.67, 0x63796f);
    }
    for i in js::range_to(-3., 3.) {
        box_(Mat::STEEL, 16.6, -32.37 + i * 1.96, 54., 0.086, 65.64, 13.62, 0x547166);
        box_(Mat::STEEL, 16.6 + i * 2.1, -32.37, 54., 12.65, 65.64, 0.093, 0x476b62);
    }
    for side in [-1., 1.] {
        for i in js::range(0., 6.) {
            let q = -32.37 + side * 6.41;
            let h = 28.1 + i * 9.03;
            b.rod(Mat::STEEL, point(10.34, q, h), point(22.87, q, h + 9.03), 0.12, 0x6a8b7a, 0.);
            b.rod(Mat::STEEL, point(22.87, q, h), point(10.34, q, h + 9.03), 0.12, 0x6a8b7a, 0.);
        }
    }
    // The upper sports hall has a curved skylight carried on white trusses.
    // The eastern support line sits above open parking and recessed glazing.
    box_(Mat::BASE, 85., 4.53, 35.62, 56.62, 19.65, 118.49, ivory);
    box_(Mat::BASE, 85., 4.53, 22.49, 54.63, 6.62, 118.4, glass);
    for u in js::upto(30., 145., 8.1) {
        box_(Mat::CEMENT, u, 32.73, 22.62, 0.63, 6.93, 0.74, ivory);
    }
    let roof = |t: f64, q: f64| 63.51 - 0.00217 * js::pow(t - 114., 2.) - 0.00152 * js::pow(q - 4.53, 2.);
    for q in [-23.81, 32.87] {
        for i in js::range(0., 18.) {
            let a = 25.7 + i * 6.59;
            let r = a + 6.59;
            b.quad(Mat::BASE, point(a, q, 44.9), point(r, q, 44.9), point(r, q, roof(r, q)), point(a, q, roof(a, q)), ivory, 2.4);
        }
        for i in js::range(0., 11.) {
            let t = 35.74 + i * 9.91;
            let h = roof(t, q) - 3.56;
            let axis = q + js::sign(q) * 0.23;
            box_(Mat::BASE, t, axis, (h + 27.45) / 2., 0.38, h - 27.45, 2.17, 0xc0b5a6);
            for y in js::upto(28., h, 1.04) {
                box_(Mat::BASE, t, axis, y, 0.48, 0.23, 2.19, 0xdcd5c8);
            }
        }
    }
    for t in [25.69, 144.39] {
        let h = roof(t, 4.53);
        box_(Mat::BASE, t, 4.53, (h + 44.) / 2., 56.59, h - 44., 0.47, ivory);
        for q in js::upto(-22.45, 32., 2.81) {
            box_(Mat::BASE, t, q, (h + 27.) / 2., 0.37, h - 27., 0.69, 0xc3bcad);
        }
        for y in js::upto(29., h - 1., 1.58) {
            box_(Mat::BASE, t, 4.53, y, 56.48, 0.105, 0.62, 0xd3d0c4);
        }
    }
    for i in js::range(0., 14.) {
        let a = 25.69 + 8.48 * i;
        let z = a + 8.48;
        let rp = |t: f64, q: f64, h: f64| point(t, q, roof(t, q) + h);
        for j in js::range(0., 10.) {
            let l = -23.86 + j * 5.68;
            let r = l + 5.68;
            b.quad(
                Mat::STEEL,
                rp(a, l, 0.),
                rp(z, l, 0.),
                rp(z, r, 0.),
                rp(a, r, 0.),
                if i == 0. || j == 9. { 0xd7d8cc } else { 0x478c85 },
                2.,
            );
            b.rod(Mat::BASE, rp(a, l, 0.24), rp(z, l, 0.24), 0.132, ivory, 0.);
            b.rod(Mat::BASE, rp(a, l, 1.51), rp(a, r, 1.51), 0.121, ivory, 0.);
            b.rod(Mat::BASE, rp(a, l, 0.18), rp(a, r, 0.18), 0.153, ivory, 0.);
            b.rod(Mat::BASE, rp(a, l, 0.22), rp(a, l + 2.84, 1.51), 0.083, ivory, 0.);
            b.rod(Mat::BASE, rp(a, r, 0.22), rp(a, l + 2.84, 1.51), 0.083, ivory, 0.);
        }
    }
}

pub fn gyeongwon_hall(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64) {
    if st.stop.code == "K116" {
        wangsimni(b, st, f, labels, aprons);
        return;
    }
    let river = st.stop.code == "K115";
    if river {
        eungbong_roof(b, st, labels, f);
    }
    footbridge(b, st, river);
    for &Apron { left, right, .. } in aprons {
        stair(b, st, (left + right) / 2., f, b.course.dir, labels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::guro_yard::fixture::{KIT, drawn, labels, station};
    use crate::scene::gyeongwon_yard::fixture::{course, floor, pictures, sides};

    #[test]
    fn same_as_web() {
        check("scene/gyeongwon-station", |_, input| {
            let c = course(input);
            let hall = |code: &&str| {
                let st = station(&c, code);
                drawn(&c, |b| gyeongwon_hall(b, st, &sides(&c, st), &labels(&KIT), floor(&c)))
            };
            Value::object([
                ("access", c.stations.iter().map(|s| gyeongwon_access(&c, s).into()).collect::<Vec<Value>>().into()),
                ("flags", c.stations.iter().map(|s| gyeongwon_station(&c, s).into()).collect::<Vec<Value>>().into()),
                ("halls", ["K112", "K115", "K116"].iter().map(hall).collect::<Vec<_>>().into()),
            ])
        });
    }

    #[test]
    fn the_room_is_cut_out_whole() {
        let size = |[[a, z], [l, r]]: Area| (z - a) * (r - l);
        for (area, hole) in [
            ([[-131., 153.], [-28.6, 42.6]], WANGSIMNI_ROOM),
            (WANGSIMNI_ROOM, WANGSIMNI_WELL),
            ([[-65.085, 6.085], [-28.28, 43.32]], WANGSIMNI_ROOM),
            ([[5.8, 6.2], [2.105, 10.275]], WANGSIMNI_WELL),
            ([[40., 60.], [0., 5.]], WANGSIMNI_WELL),
        ] {
            let parts = around(area, hole);
            let cut = [0, 1].map(|i| js::max(0., js::min(area[i][1], hole[i][1]) - js::max(area[i][0], hole[i][0])));
            let left: f64 = parts.iter().map(|&part| size(part)).sum();
            assert!(js::abs(left - (size(area) - cut[0] * cut[1])) < 1e-6);
            for [[a, z], [l, r]] in parts {
                let apart = z <= hole[0][0] + 1e-6 || a >= hole[0][1] - 1e-6 || r <= hole[1][0] + 1e-6 || l >= hole[1][1] - 1e-6;
                assert!(apart && z > a && r > l);
            }
        }
    }

    /// The escalators climb 14.4 m from 6.6 m before the middle.
    #[test]
    fn nobody_meets_the_ceiling_on_the_escalators() {
        let [[from, to], _] = WANGSIMNI_WELL;
        let tread = |t: f64| 1.13 + (WANGSIMNI_FLOOR - 1.13) * (t + 6.6) / 14.4;
        assert!(5.5 - tread(from) > 2.3 && to >= 7.8);
        assert!(WANGSIMNI_ROOM[0][0] < from && to + 4. < WANGSIMNI_ROOM[0][1]);
    }

    #[test]
    fn hung_boards_stay_out_of_the_piers() {
        let piers: Vec<f64> = js::through(-80., 114., 9.).filter(|u| js::abs(*u) >= 12.).collect();
        for i in -1000..1000 {
            let t = i as f64 * 0.1;
            let name = pier_gap(t, 2.5, 0.);
            let lamps = pier_gap(t, 1.2, 1.);
            assert!(js::abs(name - t) <= 2.5 + 1e-9 && js::abs(lamps - t) <= 3.25 + 1e-9, "{t}");
            // Half a name board is 1.75 m long and half a pier 0.66 m.
            assert!(piers.iter().all(|u| js::abs(name - u) > 1.75 + 0.66), "{t}");
            assert!(piers.iter().all(|u| js::abs(lamps - u) > 0.15 + 0.66), "{t}");
            // The boarding signs beside every third pier.
            let signs = js::through(-80., 114., 27.).filter(|u| js::abs(*u) >= 18.);
            assert!(signs.map(|u| u + 2.25).all(|u| js::abs(lamps - u) > 0.5), "{t}");
        }
    }

    #[test]
    fn signs_equal_the_web() {
        pictures("hall", |key, p, w, h| {
            let sub = match key.strip_prefix("Gyeongwon station ") {
                None => return draw_elevation(p, w, h),
                Some("서 빙 고 역") => "Seobinggo Station",
                Some("응 봉 역") => "Eungbong Station",
                Some(text) if text.starts_with('청') => "Cheongnyangni",
                Some(_) => "Seolleung    Giheung    Suwon    Incheon",
            };
            draw_board(p, w, h, key.strip_prefix("Gyeongwon station ").unwrap(), sub);
        });
    }
}
