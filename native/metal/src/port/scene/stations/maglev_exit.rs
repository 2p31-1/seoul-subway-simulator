//! src/scene/stations/maglev-exit.ts
//!
//! The way in from the pavement is alike at every maglev stop but the terminal:
//! broad stone steps next to the station wall and an escalator outside them,
//! under a sloping roof of white panels and blue glass, with a flat porch on
//! white posts and a long blue name board. Photos 44079, 44082, 44119, 43237,
//! 43805, 43810 and 44044. Paradise City has two escalators (43802). Widths, heights and the pitch are estimates.
//!
//! Which way each flight runs follows the steps and exits of OpenStreetMap and
//! the side of the photographs on which the station stands.
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::WHITE;
use crate::scene::nine_signs::SignKey;
use crate::scene::stations::arex_hall_parts::{bar, bar_in, ground, mass as block, panel};
use crate::scene::stations::arex_parts::{Shed, across, along, turn_of};
use crate::scene::stations::maglev_ground::exit_court;
use crate::scene::subway_entrances::Entrance;

const PALE: u32 = 0xe3e4e0;
const TRIM: u32 = 0xc4c8c8;
const SKY: u32 = 0x86b4d4;
const GREEN: u32 = 0x86b3a6;
/// What the landing at the head of the steps opens to.
#[derive(Clone, Copy, PartialEq)]
pub enum Head {
    /// A door in the wall beside it.
    Wall,
    /// A gallery behind it, or beside it on the inner side.
    Behind,
    Beside,
}
/// One way in. `place` puts a point on the plan of the station: metres up the
/// steps from their head, and metres away from the wall.
pub struct Way<'a> {
    pub place: &'a dyn Fn(f64, f64) -> [f64; 2],
    /// The steps climb across the line and not along it.
    pub cross: bool,
    /// The steps move out to clear a lift, or a road along the wall.
    pub out: f64,
    /// Centre of the glazed lift.
    pub lift: Option<[f64; 2]>,
    pub head: Head,
}
pub fn maglev_exit(s: &Shed, way: &Way, under: f64, sign: SignKey) {
    let &Way { place, cross, out, .. } = way;
    let top = 0.;
    let twin = s.st.stop.code == "104";
    let wide = if twin { 6.45 } else { 5.2 };
    let x = |o: f64| o + out;
    let b = s.b;
    let mass = |s: &Shed, key: Mat, a: f64, o: f64, y: f64, w: f64, h: f64, l: f64, color: u32| {
        let [t, q] = place(a, o);
        let (w, l) = if cross { (l, w) } else { (w, l) };
        block(s, key, t, q, y, w, h, l, color);
    };
    let low = {
        let [t, q] = place(-8., x(2.6));
        ground(s, t, q)
    };
    let drop = under - low;
    let run = js::max(3., drop * 1.75);
    let foot = top - run;
    let r = |a: f64, o: f64, y: f64| {
        let [t, q] = place(a, o);
        [t, q, y]
    };
    let p = |a: f64, o: f64, y: f64| r(a, x(o), y);
    let at = |e: f64| top - run * e;
    let h = |e: f64| under - drop * e;
    let head = 2.75;
    let porch = foot - 3.6;
    let back = top + 2.;
    let eave = low + head;
    exit_court(s, place, top, porch, if way.head == Head::Wall { -0.2 } else { out - 0.4 }, out);
    // Steps by the wall, escalator outside, a pale kerb between them.
    let n = js::max(2., js::round(drop / 0.17));
    for i in js::range(0., n) {
        mass(s, Mat::CEMENT, at((i + 0.5) / n), x(1.65), h((i + 1.) / n) - 0.1, 2.5, 0.2, run / n + 0.02, 0xa09f98);
    }
    let (flights, sides, lines, posts): (&[f64], &[f64], &[f64], &[f64]) = if twin {
        (&[4.15, 5.4], &[3.55, 4.775, 6.], &[1.4, 2.7, 4., 5.3], &[3.24, 6.28])
    } else {
        (&[4.15], &[3.55, 4.75], &[1.4, 2.7, 4.], &[3.24])
    };
    for &o in flights {
        for i in js::range(0., n) {
            mass(s, Mat::BASE, at((i + 0.5) / n), x(o), h((i + 1.) / n) - 0.1, 1., 0.2, run / n + 0.02, 0x34383b);
        }
    }
    for &o in sides {
        panel(s, Mat::GLASS, p(top, o, under + 0.1), p(foot, o, low + 0.1), p(foot, o, low + 1.), p(top, o, under + 1.), 0x3f8f7a);
        panel(s, Mat::BASE, p(top, o, under - 0.25), p(foot, o, low - 0.1), p(foot, o, low + 0.12), p(top, o, under + 0.12), TRIM);
        bar(s, p(top, o, under + 1.02), p(foot, o, low + 1.02), 0.045, 0x1c1f21);
        bar(s, p(foot, o, low + 1.02), p(foot - 0.7, o, low + 1.), 0.045, 0x1c1f21);
        mass(s, Mat::GLASS, foot - 0.35, x(o), low + 0.55, 0.03, 0.9, 0.7, 0x3f8f7a);
    }
    for o in [0.42, 2.92] {
        bar_in(s, Mat::STEEL, p(top, o, under + 0.95), p(foot, o, low + 0.95), 0.035, TRIM);
    }
    // Both sides: a deep white string below, panes above it and a white eave.
    for o in [0.15, wide] {
        let shut = way.head != Head::Beside || o == wide;
        let sill = under + if shut { 0.3 } else { 0. };
        panel(s, Mat::BASE, p(back, o, under - 0.75), p(top, o, under - 0.75), p(top, o, sill), p(back, o, sill), PALE);
        panel(s, Mat::BASE, p(top, o, under - 0.75), p(foot + 0.6, o, low - 0.1), p(foot, o, low + 0.3), p(top, o, under + 0.3), PALE);
        if shut {
            panel(
                s,
                Mat::GLASS,
                p(back, o, under + 0.3),
                p(top, o, under + 0.3),
                p(top, o, under + head - 0.39),
                p(back, o, under + head - 0.39),
                GREEN,
            );
        }
        panel(s, Mat::GLASS, p(top, o, under + 0.3), p(foot, o, low + 0.3), p(foot, o, eave - 0.39), p(top, o, under + head - 0.39), GREEN);
        let line = [[back, under + head], [top, under + head], [foot, eave], [porch, eave]];
        for (i, pair) in line.windows(2).enumerate() {
            let ([a, y], [c, v]) = (pair[0], pair[1]);
            let l = if i == 2 { 0.62 } else { 0.38 };
            panel(s, Mat::BASE, p(a, o, y - l), p(c, o, v - l), p(c, o, v + 0.12), p(a, o, y + 0.12), PALE);
        }
        let m = js::max(2., js::round(run / 1.5));
        for i in js::range_to(0., m) {
            bar(s, p(at(i / m), o, h(i / m) + 0.25), p(at(i / m), o, h(i / m) + head), 0.05, TRIM);
        }
        bar(s, p(top, o, under + 1.35), p(foot, o, low + 1.35), 0.03, TRIM);
        // Low rail with panes round the porch.
        panel(
            s,
            Mat::GLASS,
            p(foot, o, low + 0.2),
            p(porch + 1.1, o, low + 0.2),
            p(porch + 1.1, o, low + 0.95),
            p(foot, o, low + 0.95),
            GREEN,
        );
        bar_in(s, Mat::STEEL, p(foot, o, low + 1.02), p(porch + 1.1, o, low + 1.02), 0.03, TRIM);
    }
    // Roof: a strip of blue glass across every second panel of the slope.
    let strips = js::max(4., 2. * js::round(run / 1.7));
    for i in js::range(0., strips) {
        let e = i / strips;
        let g = (i + 1.) / strips;
        let glass = i % 2. == 1.;
        panel(
            s,
            Mat::BASE,
            p(at(e), 0.15, h(e) + head + 0.1),
            p(at(g), 0.15, h(g) + head + 0.1),
            p(at(g), wide, h(g) + head + 0.1),
            p(at(e), wide, h(e) + head + 0.1),
            if glass { SKY } else { PALE },
        );
        if glass {
            for &o in lines {
                bar(s, p(at(e), o, h(e) + head + 0.12), p(at(g), o, h(g) + head + 0.12), 0.03, PALE);
            }
        }
    }
    for [a, c, y] in [[back, top, under], [foot, porch, low]] {
        panel(
            s,
            Mat::BASE,
            p(a, 0.15, y + head + 0.1),
            p(c, 0.15, y + head + 0.1),
            p(c, wide, y + head + 0.1),
            p(a, wide, y + head + 0.1),
            PALE,
        );
        if y == low {
            panel(
                s,
                Mat::PAINT,
                p(a, 0.15, y + head - 0.5),
                p(c, 0.15, y + head - 0.5),
                p(c, wide, y + head - 0.5),
                p(a, wide, y + head - 0.5),
                0xb9c6cb,
            );
        }
    }
    // Landing outside the concourse, with its dark way in.
    mass(s, Mat::CEMENT, (back + top) / 2., x(wide / 2. + 0.1), under - 0.1, wide - 0.1, 0.2, back - top, 0xa7a9a5);
    if way.head == Head::Wall {
        mass(s, Mat::BASE, (back + top) / 2., 0.12, under + 1.1, 0.04, 2.2, 1.7, 0x272d31);
    }
    // Porch: two shallow steps, three posts in front and the name above them.
    mass(s, Mat::CEMENT, (foot + porch) / 2. - 0.1, x(wide / 2. + 0.1), low - 0.35, wide + 0.5, 0.75, foot - porch + 0.5, 0xb0aea6);
    mass(s, Mat::CEMENT, (foot + porch) / 2. - 0.25, x(wide / 2. + 0.1), low - 0.5, wide + 1.1, 0.75, foot - porch + 1.3, 0xb7b4ab);
    mass(s, Mat::CEMENT, porch + 0.3, x(wide / 2. + 0.1), low + 0.03, wide, 0.02, 0.3, 0xd9a92c);
    for o in [0.32, 3.24, wide - 0.17] {
        mass(s, Mat::BASE, porch + 0.45, x(o), low + (head - 0.5) / 2., 0.17, head - 0.5, 0.17, 0xeceeea);
    }
    for o in [0.32, wide - 0.17] {
        mass(s, Mat::BASE, foot - 0.3, x(o), low + (head - 0.5) / 2., 0.14, head - 0.5, 0.14, 0xeceeea);
    }
    mass(s, Mat::BASE, porch, x(wide / 2. + 0.08), eave - 0.25, wide + 0.3, 0.76, 0.12, PALE);
    mass(s, Mat::BASE, porch - 0.1, x(wide / 2. + 0.08), eave - 0.02, 4.1, 0.86, 0.14, 0x1f62c4);
    // The name faces down the steps.
    let [t, q] = place(porch - 0.18, x(wide / 2. + 0.08));
    let [u, v] = place(porch - 1.18, x(wide / 2. + 0.08));
    let facing = if cross {
        (v - q) * turn_of(s) * PI / 2.
    } else if (u - t) * b.course.dir < 0. {
        0.
    } else {
        PI
    };
    b.face(sign, along(s, t), across(s, q), eave - 0.02, 4., 0.8, facing, WHITE, 0.);
    // Yellow and black tape on the posts of the escalators, 43802 and 43237.
    for &o in posts {
        for i in js::range(0., 5.) {
            let tape = if i % 2. != 0. { 0x1d1f20 } else { 0xe0b325 };
            mass(s, Mat::PAINT, porch + 0.36, x(o), low + 1.3 + i * 0.2, 0.18, 0.1, 0.02, tape);
        }
    }
    // A small blue blade points to the platforms from the outer corner.
    mass(s, Mat::BASE, porch + 0.3, x(wide + 0.85), eave - 0.62, 1.3, 0.34, 0.1, 0x2f7fd0);
    if out != 0. && way.head == Head::Wall {
        // The landing reaches back to the wall.
        for (y, h, color) in [(under - 0.22, 1.06, PALE), (under + head, 0.24, PALE)] {
            mass(s, Mat::BASE, (back + top) / 2., out / 2. + 0.1, y, out + 0.2, h, back - top, color);
        }
        panel(
            s,
            Mat::GLASS,
            r(top, 0.05, under + 0.3),
            p(top, 0.15, under + 0.3),
            p(top, 0.15, under + 1.2),
            r(top, 0.05, under + 1.2),
            GREEN,
        );
        panel(
            s,
            Mat::GLASS,
            r(back, 0.05, under + 0.3),
            p(back, 0.15, under + 0.3),
            p(back, 0.15, under + head - 0.1),
            r(back, 0.05, under + head - 0.1),
            GREEN,
        );
    }
    // Glazed lift up to the landing: photos 43801, 43805, 44044 and 44077.
    let Some([t, q]) = way.lift else { return };
    let roof = s.f + 1.2;
    let base = low - 0.6;
    mass(s, Mat::GLASS, t, q, (base + roof) / 2., 2.5, roof - base, 2.5, 0x4b95bd);
    mass(s, Mat::GLASS, t, q, (base + roof) / 2., 2.3, roof - base, 2.3, 0x3a7fa8);
    for u in [-1.25, 1.25] {
        for v in [-1.25, 1.25] {
            mass(s, Mat::BASE, t + u, q + v, (base + roof) / 2., 0.16, roof - base, 0.16, 0xdfe3e4);
        }
    }
    for y in js::upto(low + 2.3, roof - 0.5, 1.5) {
        mass(s, Mat::BASE, t, q, y, 2.62, 0.1, 2.62, 0xdfe3e4);
    }
    mass(s, Mat::BASE, t, q, roof + 0.12, 2.8, 0.5, 2.8, 0xd3d8da);
    mass(s, Mat::STEEL, t - 1.27, q, low + 1.05, 1.2, 2.1, 0.06, 0xaeb6ba);
}

/// Where people go in and out: before the stone steps of one porch at each
/// stop, x, z and the way up. The front edge of the entrance is that of the
/// porch, its middle lies `LANE` from the inner side of the steps. Worked out
/// from the plans in maglev_body.rs. The porches are those of 44116
/// (Long Term Parking), 44082 (Government Complex), 43801 (Paradise City, exit
/// 1), 43237 (Water Park) and 44044 (Yongyu).
const DOORS: [(&str, [f64; 3]); 5] = [
    ("장기주차장", [-46207.88, 13544.15, -2.5318]),
    ("합동청사", [-45935.92, 13927.99, -2.4966]),
    ("파라다이스시티", [-45828.44, 14256.51, 0.6175]),
    ("워터파크", [-48086.77, 15202.85, -0.8836]),
    ("용유", [-48983.4, 15690.05, -0.9495]),
];
const LANE: f64 = 1.78;
/// Whether an entrance is a porch of this file and not a canopy of its own.
pub fn porch(e: &Entrance) -> bool {
    !WEB_LOOK && DOORS.iter().any(|(station, _)| *station == e.station)
}
/// The map has no exits here. The made-up ones stood on the grass beside the
/// stations.
pub fn settle(all: &mut [Entrance<'static>]) {
    if WEB_LOOK {
        return;
    }
    for e in all.iter_mut() {
        if let Some((_, [x, z, yaw])) = DOORS.iter().find(|(station, _)| *station == e.station) {
            (e.x, e.z, e.yaw) = (*x, *z, *yaw);
        }
    }
}
/// How far an entrance reaches to the side the escalators are on, from its middle.
pub fn outer(e: &Entrance) -> f64 {
    match e.station {
        _ if !porch(e) => e.width / 2.,
        "파라다이스시티" => 6.45 - LANE,
        _ => 5.2 - LANE,
    }
}
/// Whether something of this radius stands on the paving round a porch.
/// `u` and `v` are measured from the middle of the entrance.
pub fn on_court(e: &Entrance, u: f64, v: f64, radius: f64) -> bool {
    porch(e) && u > -2.2 - radius && u < outer(e) + 2.7 + radius && v > -e.length / 2. - 5. - radius && v < e.length / 2. + 6. + radius
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn every_porch_is_one_entrance() {
        for (station, [x, z, _]) in DOORS.iter().filter(|_| !WEB_LOOK) {
            let mine: Vec<_> = entrances().filter(|e| e.station == *station).collect();
            assert!(mine.len() == 1 && (mine[0].x, mine[0].z) == (*x, *z), "{station}");
            assert!(porch(mine[0]) && mine[0].above, "{station}");
        }
    }
}
