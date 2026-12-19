//! src/scene/yeongjong.ts
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::catenary::{support, supports, suspension};
use crate::scene::geometry::*;
use crate::scene::way::gap_at;
use std::sync::{Arc, LazyLock};

// OSM 868237100, 47758090 and 227332915. The rail deck starts immediately
// beyond the Cheongna tunnel. Distances increase towards the island.
// https://www.hiway21.com/YJBridge/02_info/page5_1.jsp
// https://www.codil.or.kr/filebank/original/RK/OTKHRK500026/OTKHRK500026.pdf#page=93
// 480 m box girder, 12 x 125 m truss, suspension (125 + 300 + 125),
// 6 x 125 m truss, 1,140 m box girder. Cross sections and colours estimated.
const TRUSS: f64 = 480.;
const CHANNEL: f64 = TRUSS + 1500.;
const ISLAND: f64 = CHANNEL + 550. + 750.;
const LENGTH: f64 = ISLAND + 1140.;

const BLUE: u32 = 0x7896af;
const FLANGE: u32 = 0x4d667f;
const ZINC: u32 = 0x9ba7ac;
const IVORY: u32 = 0xd6dcd8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    pub a: f64,
    pub b: f64,
    pub start: f64,
}
pub fn yeongjong_span(c: &Course) -> Option<Crossing> {
    if c.line.code != "Ke" {
        return None;
    }
    let station = c.stations.iter().find(|s| s.stop.name == "청라국제도시")?;
    let start = station.d + c.dir * 1670.;
    let end = start + c.dir * LENGTH;
    Some(Crossing { a: js::min(start, end), b: js::max(start, end), start })
}

fn ease(t: f64, a: f64, z: f64) -> f64 {
    let u = js::max(0., js::min(1., (t - a) / (z - a)));
    u * u * (3. - 2. * u)
}

// OSM 47758153/164, 47758240/248. On the island approach the north
// carriageway climbs over the railway to join the upper road to its south.
// Positions and grades are fitted to the game's rail axis.
struct Roads {
    upper: f64,
    north: f64,
    south: f64,
    rise: f64,
}
fn roads(t: f64) -> Roads {
    let upper = -55. * ease(t, 3350., 4370.);
    let north = 11.2 + 29. * ease(t, ISLAND, 3640.) - 74. * ease(t, 3640., 4320.);
    let south = -11.2 - 65. * ease(t, ISLAND, 4110.);
    Roads { upper, north, south, rise: 9.65 * ease(t, 3500., 3930.) }
}

static PANEL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
pub fn yeongjong_bridge(b: &Batch, a: f64, z: f64, span: &Crossing) {
    let c = &b.course;
    let dir = c.dir;
    let mid = gap_at(c, (a + z) / 2.) / 2.;
    let at = |t: f64| span.start + dir * t;
    let x = |q: f64| mid + dir * q;
    let contains = |d: f64| d >= a && d < z;
    let beam = |u: f64, q: f64, y: f64, v: f64, r: f64, h: f64, w: f64, color: u32| {
        b.rod(Mat::PAINT, b.coord(at(u), x(q), y), b.coord(at(v), x(r), h), w / 2., color, w)
    };
    // Slab and cable troughs on the railway. Running rails, ballast and
    // contact wire are emitted once by way.ts for both tracks.
    b.sweep(Mat::BASE, a, z, &[P(mid - 5.3, -1.56), P(mid - 5.3, -0.375), P(mid + 5.3, -0.375), P(mid + 5.3, -1.56)], 0x65676a, 3., 3.2);
    for s in [-1., 1.] {
        let edge = mid + s * 4.78;
        b.sweep(
            Mat::CEMENT,
            a,
            z,
            &[P(edge - 0.42, -0.42), P(edge - 0.42, -0.16), P(edge + 0.42, -0.16), P(edge + 0.42, -0.42)],
            0xa19d94,
            1.,
            3.2,
        );
        for y in [0.25, 0.56, 0.87] {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(edge - 0.04, y), P(edge - 0.04, y + 0.063), P(edge + 0.04, y + 0.063), P(edge + 0.04, y)],
                ZINC,
                1.,
                3.2,
            );
        }
    }
    supports(a, z, |d, _| {
        let t = (d - span.start) * dir;
        if t > 3620. {
            return support(b, d, &[0., 2. * mid], mid - 4.91, mid + 4.91);
        }
        b.box_(Mat::PAINT, d, mid, 6.96, 10.65, 0.73, 0.34, FLANGE);
        for s in [-1., 1.] {
            suspension(b, d, mid + s * mid, s, 6.61, None);
        }
    });
    // Split every panel at fixed chainages. Streaming on a curve must
    // neither duplicate a leg nor change which way a diagonal slopes.
    let lo = js::min(a * dir, z * dir) - span.start * dir;
    let hi = js::max(a * dir, z * dir) - span.start * dir;
    for [start, end, pitch] in [[0., TRUSS, 12.], [TRUSS, ISLAND, 12.5], [ISLAND, LENGTH, 12.]] {
        let count = (end - start) / pitch;
        let mut i = js::max(0., ((lo - start) / pitch).floor());
        while i < count && start + pitch * i <= hi {
            'next: {
                let t = start + pitch * i;
                let d = at(t);
                if !contains(d) && !(dir < 0. && t == 0. && z == span.b) {
                    break 'next;
                }
                let frame = start == TRUSS;
                let next = t + pitch;
                let centre = at(t + pitch / 2.);
                let surface = roads(t);
                let far = roads(next);
                let panel = |material: Mat, q: f64, r: f64, h: f64, y: f64, w: f64, depth: f64, color: u32, size: f64| {
                    let mut u = b.coord(d, x(q), h);
                    let v = b.coord(at(next), x(r), y);
                    let mut axis = *v.clone().sub(u);
                    let l = axis.length();
                    axis.normalize();
                    let cross = *(Vector3::new(axis.z, 0., -axis.x)).normalize();
                    let p = *u.lerp(v, 0.5);
                    let mut m = *(Matrix4::default()).make_basis(cross, *(Vector3::default()).cross_vectors(axis, cross), axis);
                    m.scale(Vector3::new(w, depth, l * size + 0.036)).set_position(p.x, p.y, p.z);
                    b.add(&PANEL, material, &m, color);
                };
                // Six upper lanes on a closed box with a median and two shoulders.
                let q = surface.upper;
                let r = far.upper;
                panel(Mat::PAINT, q, r, 8.28, 8.28, 32.8, 2., BLUE, 1.);
                panel(Mat::BASE, q, r, 9.33, 9.33, 32.5, 0.12, 0x555659, 1.);
                panel(Mat::CEMENT, q, r, 9.77, 9.77, 0.57, 0.77, 0xafafab, 1.);
                for s in [-1., 1.] {
                    panel(Mat::CEMENT, q + s * 16., r + s * 16., 9.81, 9.81, 0.48, 0.98, 0xb5b6b5, 1.);
                    for lane in [5.1, 8.75] {
                        panel(Mat::PAINT, q + s * lane, r + s * lane, 9.405, 9.405, 0.15, 0.022, IVORY, 0.46);
                    }
                    // Lower two-lane carriageway, inner yellow line, white lane
                    // markings and open guard rails. Video: k4VWtfxGfUM, 01:03–02:48.
                    let l = if s < 0. { surface.south } else { surface.north };
                    let k = if s < 0. { far.south } else { far.north };
                    let y = if s < 0. { 0. } else { surface.rise };
                    let h = if s < 0. { 0. } else { far.rise };
                    panel(Mat::PAINT, l, k, y - 0.93, h - 0.93, 10.3, 1.39, FLANGE, 1.);
                    panel(Mat::BASE, l, k, y - 0.14, h - 0.14, 10.23, 0.2, 0x555658, 1.);
                    panel(Mat::PAINT, l, k, y - 0.026, h - 0.026, 0.15, 0.024, IVORY, 0.46);
                    for side in [-1., 1.] {
                        let curb = side * s;
                        let border = curb * 4.15;
                        panel(
                            Mat::PAINT,
                            l + border,
                            k + border,
                            y - 0.026,
                            h - 0.026,
                            0.14,
                            0.023,
                            if side < 0. { 0xe9ac37 } else { IVORY },
                            1.,
                        );
                        for level in [0.39, 0.83] {
                            panel(Mat::STEEL, l + curb * 4.82, k + curb * 4.82, y + level, h + level, 0.17, 0.13, ZINC, 1.);
                        }
                        for f in [0., 0.333, 0.667] {
                            b.box_(
                                Mat::STEEL,
                                at(t + pitch * f),
                                x(l + (k - l) * f + curb * 4.82),
                                y + (h - y) * f + 0.42,
                                0.12,
                                1.03,
                                0.12,
                                ZINC,
                            );
                            if side == 1. {
                                b.box_(Mat::STEEL, at(t + pitch * f), x(s * 4.78), 0.37, 0.068, 1.08, 0.078, ZINC);
                            }
                        }
                    }
                    if i % 3. == 0. {
                        let pole = x(q + s * 15.97);
                        b.pole(Mat::STEEL, d, pole, 13.6, 0.094, 8.25, ZINC);
                        beam(t, q + s * 15.97, 17.66, t, q + s * 13.44, 18.07, 0.11, ZINC);
                        b.box_(Mat::LAMP, d, x(q + s * 13.48), 18.02, 1.07, 0.13, 0.34, 0xe9c888);
                    }
                    if t < 3620. {
                        panel(Mat::PAINT, s * 5.42, s * 5.42, 6.96, 6.96, 0.55, 0.69, FLANGE, 1.);
                        b.box_(Mat::PAINT, d, x(s * 5.4), 3.03, 0.49, 8.66, 0.55, BLUE);
                        b.box_(Mat::PAINT, d, x(s * 5.4), 6.43, 0.81, 0.51, 0.93, FLANGE);
                        b.box_(Mat::BASE, centre, x(s * 4.16), 7.19, 0.33, 0.17, 1.84, 0x434a4f);
                        b.box_(Mat::LAMP, centre, x(s * 4.16), 7.09, 0.28, 0.055, 1.72, 0xf1c580);
                    }
                    if frame {
                        let edge = s * 16.9;
                        panel(Mat::PAINT, edge, edge, -1.22, -1.22, 1.03, 1.97, BLUE, 1.);
                        panel(Mat::PAINT, edge, edge, 8.27, 8.27, 1.13, 2.31, BLUE, 1.);
                        b.box_(Mat::PAINT, d, x(edge), 3.59, 0.59, 9.59, 0.56, BLUE);
                        beam(
                            t,
                            edge,
                            if i % 2. != 0. { 7.78 } else { -0.87 },
                            next,
                            edge,
                            if i % 2. != 0. { -0.87 } else { 7.78 },
                            0.75,
                            BLUE,
                        );
                        for v in [-0.7, 7.3] {
                            b.box_(Mat::PAINT, d, x(edge), v, 1.02, 1.58, 1.66, FLANGE);
                        }
                    }
                }
                if t < 3620. {
                    b.box_(Mat::PAINT, d, mid, 7.11, 32.84, 0.36, 0.57, FLANGE);
                }
                if frame {
                    b.box_(Mat::PAINT, d, mid, -1.99, 34.65, 1.32, 0.86, FLANGE);
                }
                if frame && t >= CHANNEL && t < CHANNEL + 550. {
                    // The two cables converge at the saddles on the diamond towers.
                    let cable = |u: f64| {
                        let off = (u - CHANNEL - 275.).abs();
                        let f = if off <= 150. { js::pow(off / 150., 2.) } else { 1. - (off - 150.) / 125. };
                        (17.26 - 14.1 * f, if off <= 150. { 23. + 40. * f } else { 9.42 + 53.58 * f })
                    };
                    let (p, n) = (cable(t), cable(next));
                    for s in [-1., 1.] {
                        beam(t, s * p.0, p.1, next, s * n.0, n.1, 0.48, IVORY);
                        if t != CHANNEL {
                            beam(t, s * 17.13, 8.97, t, s * p.0, p.1, 0.084, ZINC);
                        }
                    }
                }
            }
            i += 1.;
        }
    }
    // Piers are independent of panel ownership and the travel direction.
    let pier = |t: f64, box_girder: bool| {
        let d = at(t);
        if !contains(d) && !(d == span.b && z == span.b) {
            return;
        }
        let bottom = -b.frame(d).y;
        if t == CHANNEL + 125. || t == CHANNEL + 425. {
            b.box_(Mat::CEMENT, d, mid, bottom + 1.1, 48.1, 5.6, 15.5, 0x878c89);
            for s in [-1., 1.] {
                beam(t, 16. * s, bottom + 3., t, 24. * s, -1.3, 3.6, IVORY);
                beam(t, 24. * s, -1.3, t, 3. * s, 64., 3.6, IVORY);
                b.box_(Mat::RED, d, x(3. * s), 65.68, 0.45, 0.61, 0.45, 0xffffff);
            }
            b.box_(Mat::PAINT, d, mid, 61.5, 10.43, 5.92, 4.4, IVORY);
            b.box_(Mat::PAINT, d, mid, -2.21, 48.5, 2.33, 4.39, IVORY);
            return;
        }
        if box_girder {
            let Roads { north, south, upper, rise } = roads(t);
            for [q, w, h] in [[0., 11., -1.56], [north, 10.3, rise - 1.62], [south, 10.3, -1.62]] {
                // The last ramp crosses the tracks on a portal. A column under
                // its centreline would stand between the two running rails.
                if h > 0. && q.abs() < 8. {
                    b.box_(Mat::PAINT, d, mid, h - 0.43, 16.4, 0.88, 2.38, BLUE);
                    for s in [-1., 1.] {
                        b.box_(Mat::COLUMN, d, x(s * 7.17), (h - 0.85 + bottom) / 2., 1.61, h - 0.85 - bottom, 2.25, 0x919597);
                    }
                    continue;
                }
                b.box_(Mat::PAINT, d, x(q), h - 0.76, w, 1.53, 1.76, BLUE);
                b.box_(Mat::COLUMN, d, x(q), (h - 1.5 + bottom) / 2., 2.83, h - 1.5 - bottom, 2.61, 0x919597);
            }
            // On the island the upper expressway bends away from the railway.
            if t >= ISLAND + 300. {
                b.box_(Mat::PAINT, d, x(upper), 6.54, 32.8, 1.51, 2.3, BLUE);
                for s in [-1., 1.] {
                    let q = upper + s * 13.45;
                    let top = if q.abs() < 7. { -1.52 } else { 5.81 };
                    if top < 0. {
                        continue;
                    }
                    b.box_(Mat::COLUMN, d, x(q), (top + bottom) / 2., 1.82, top - bottom, 1.94, 0x868d8e);
                }
            }
        } else {
            b.box_(Mat::PAINT, d, mid, -3.26, 34.7, 1.33, 3.51, FLANGE);
            b.box_(Mat::CEMENT, d, mid, -4.89, 34.32, 1.96, 5.74, 0x9b9993);
            b.box_(Mat::COLUMN, d, mid, (bottom - 5.72) / 2., 15.32, -5.72 - bottom, 5.47, 0x969997);
            b.box_(Mat::CEMENT, d, mid, bottom + 0.1, 19., 3.63, 9.4, 0x717576);
        }
    };
    for i in js::range(0., 8.) {
        pier(i * 60., true);
    }
    for i in js::range_to(0., 12.) {
        pier(TRUSS + 125. * i, false);
    }
    pier(CHANNEL + 125., false);
    pier(CHANNEL + 425., false);
    for i in js::range_to(0., 6.) {
        pier(CHANNEL + 550. + i * 125., false);
    }
    for i in js::range_to(1., 19.) {
        pier(ISLAND + i * 60., true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};
    use crate::scene::gyeongwon_yard::fixture::{chunks, course};

    #[test]
    fn same_as_web() {
        check("scene/yeongjong", |_, input| {
            let c = course(input);
            let s = yeongjong_span(&c).unwrap();
            Value::object([
                ("span", vec![s.a, s.b, s.start].into()),
                ("bridge", chunks(&c, s.a, s.b, 240., |b, a, z| yeongjong_bridge(b, a, js::min(z, s.b), &s))),
            ])
        });
    }
}
