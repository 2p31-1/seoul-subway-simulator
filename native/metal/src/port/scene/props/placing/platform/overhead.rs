//! What hangs over the platforms. The roofs have some twenty shapes, each with lamps,
//! trays, boards and beams of its own, so the cameras are hung once a station is drawn,
//! from what is found over them. The tests hold the cameras, the loudspeakers and the
//! screens for the driver against the finished model.
use super::{LENS, camera, home, placed};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

type Point = [f64; 3];
/// The pole reaches into the roof by this much, so that no gap shows.
const INTO: f64 = 0.02;
/// Where the pole starts to rise: so far from the lens, away from the track or behind it on an
/// arm, and below it.
const BACK: f64 = 0.32;
const UNDER: f64 = 0.08;
/// Other places for a camera when something is in its way, metres along the platform the
/// way it looks and away from the edge. The first one that is free is taken.
static ALONG: [f64; 7] = [0., 0.5, -0.5, 1., -1., 1.6, -1.6];
static INWARD: [f64; 3] = [0., 0.25, 0.5];
/// What has to be free around a camera, in front and to its sides, and how far below the
/// roof the pole may end at a tray or a beam. Where there is no such place, less will do.
static ROOM: [[f64; 3]; 3] = [[0.6, 0.25, 0.7], [0.35, 0.1, 1.2], [0.35, 0.1, f64::INFINITY]];
/// The shortest and the longest pole above the camera.
const POLE: [f64; 2] = [0.3, 4.5];
/// Where the cameras are on level arms from the columns: Sanbon (#33689), Jukjeon (#25298)
/// and Yangjeong (#37832). Elsewhere they hang from the roof, however high it is, as at
/// Eocheon (#6189), Jeongwang (#46515), Jungnang (#361) and Wangsimni (#20180).
static ARMS: [(&str, &str); 3] = [("K4", "444"), ("Kd", "K233"), ("Kc", "K125")];
/// The shortest and the longest arm beside its column, how far along the platform the column
/// may be from the place of the camera, and how far the arm is above the lens. Estimates.
const ARM: [f64; 2] = [0.4, 3.];
const NEAR: f64 = 8.;
static RISE: [f64; 3] = [0.3, 0.45, 0.6];

fn lit(key: Mat) -> bool {
    key == Mat::LAMP || key == Mat::STRIP || key == Mat::LIGHT
}
pub(super) fn minus(p: Point, q: Point) -> Point {
    std::array::from_fn(|k| p[k] - q[k])
}
fn dot(p: Point, q: Point) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}
fn cross(p: Point, q: Point) -> Point {
    [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]
}
/// How far along `way` a line from `from` goes through a triangle, seen from either side.
pub(super) fn through([a, b, c]: &[Point; 3], from: Point, way: Point) -> Option<f64> {
    let (e, g) = (minus(*b, *a), minus(*c, *a));
    let p = cross(way, g);
    let det = dot(e, p);
    if js::abs(det) < 1e-9_f64 {
        return None;
    }
    let t = minus(from, *a);
    let u = dot(t, p) / det;
    let q = cross(t, e);
    let v = dot(way, q) / det;
    (u >= 0_f64 && v >= 0_f64 && u + v <= 1_f64).then(|| dot(g, q) / det)
}
fn between([p, q]: [Point; 2], t: &[Point; 3]) -> bool {
    through(t, p, minus(q, p)).is_some_and(|t| (0_f64..=1_f64).contains(&t))
}

/// A camera as `cameras` noted it.
type Place = [f64; 6];

/// Hangs the cameras that `cameras` noted, from the roof or from the columns. Those that find
/// neither are left out.
pub(super) fn hang(b: &Batch, stop: &str, platforms: &[[f64; 2]]) {
    let (list, columns) = (b.hung.take(), b.shafts.take());
    if ARMS.contains(&home(&b.course.line.code, stop)) {
        from_roof(b, from_columns(b, list, &columns, platforms));
    } else {
        from_columns(b, from_roof(b, list), &columns, platforms);
    }
}
fn from_roof(b: &Batch, list: Vec<Place>) -> Vec<Place> {
    /// Around the first place of a camera, and below and above its lens.
    const WIDE: f64 = 2.8;
    const LOW: f64 = 0.3;
    let lens = |&[d, x, _, _, floor, _]: &Place| {
        let p = b.coord(d, x, floor + LENS);
        [p.x, p.y, p.z]
    };
    let places: Vec<Point> = list.iter().map(lens).collect();
    if places.is_empty() {
        return list;
    }
    let reach = [WIDE, LOW, POLE[1]];
    let all = b.around(&places, reach);
    let mut left = vec![];
    for (one, place) in list.into_iter().zip(places) {
        let [d, x, inward, way, floor, roof] = one;
        let close: Vec<&(Mat, [Point; 3])> = all.iter().filter(|(_, t)| touches(t, place, reach)).collect();
        let free = |ahead: f64, inside: f64, room: [f64; 3]| {
            let (d, x) = (d + way * ahead, x + inward * inside);
            Some((d, x, top(b, [d, x, way, floor + LENS], inward, room, roof, &close)?))
        };
        let spots = || INWARD.iter().flat_map(|&i| ALONG.iter().map(move |&a| (a, i)));
        let found = ROOM.iter().find_map(|&room| spots().find_map(|(a, i)| free(a, i, room)));
        let Some((d, x, top)) = found else {
            left.push(one);
            continue;
        };
        placed("camera", d, x);
        camera(b, [d, x], floor + LENS, top + INTO, [way, inward], None);
    }
    left
}
/// From the nearest column of the platform that has room beside it. The camera stays as far
/// from the edge as it was, or further if the arm would be too long.
fn from_columns(b: &Batch, list: Vec<Place>, columns: &[[f64; 4]], platforms: &[[f64; 2]]) -> Vec<Place> {
    /// Around the middle of an arm: half of the longest, the column and the camera.
    const REACH: [f64; 3] = [2.8, 0.3, 1.];
    let spots = |&[d, x, inward, way, floor, _]: &Place| {
        let own = platforms.iter().find(|p| x > p[0] && x < p[1]).copied().unwrap_or([x, x]);
        let beside = |c: &&[f64; 4]| js::abs(c[0] - d) < NEAR && c[1] > own[0] && c[1] < own[1] && js::abs(c[3] - floor) < 0.1;
        let mut near: Vec<[f64; 4]> = columns
            .iter()
            .filter(beside)
            .map(|c| {
                let off = js::min((c[1] - x) * inward, c[2] + ARM[1]);
                [c[0], c[1] - inward * off, off, c[2]]
            })
            .filter(|[_, _, off, r]| off - r > ARM[0])
            .collect();
        // Of two as near the one further from the stairs, for trains of both directions.
        let key = |c: &[f64; 4]| (js::round(js::abs(c[0] - d) * 100.), -js::round((c[0] - d) * way * 100.), js::round(c[2] * 100.));
        near.sort_by(|p, q| key(p).partial_cmp(&key(q)).expect("finite"));
        near.truncate(3);
        near
    };
    let middle = |&[d, x, off, _]: &[f64; 4], &[_, _, inward, _, floor, _]: &Place| {
        let p = b.coord(d, x + inward * off / 2., floor + LENS);
        [p.x, p.y, p.z]
    };
    let ways: Vec<Vec<[f64; 4]>> = list.iter().map(spots).collect();
    let mut places: Vec<Point> = vec![];
    for (one, ways) in list.iter().zip(&ways) {
        places.extend(ways.iter().map(|w| middle(w, one)));
    }
    if places.is_empty() {
        return list;
    }
    let all = b.around(&places, REACH);
    let mut left = vec![];
    for (one, ways) in list.into_iter().zip(ways) {
        let [_, _, inward, way, floor, _] = one;
        let y = floor + LENS;
        let found = ways.iter().find_map(|spot| {
            let place = middle(spot, &one);
            let close: Vec<&(Mat, [Point; 3])> = all.iter().filter(|(_, t)| touches(t, place, REACH)).collect();
            let &[at, x, off, r] = spot;
            let d = at + way * BACK;
            RISE.iter().find_map(|&rise| Some((d, x, rise, arm(b, [d, x, way, y], [inward, rise, off, r], &close)?)))
        });
        let Some((d, x, rise, long)) = found else {
            left.push(one);
            continue;
        };
        placed("camera", d, x);
        camera(b, [d, x], y, y + rise, [way, inward], Some(inward * (long + INTO)));
    }
    left
}
/// How far the surface of the column is from the pole of a camera, if nothing is before it
/// or in the way of the camera. `off` is that of its axis.
fn arm(b: &Batch, at: [f64; 4], [inward, rise, off, r]: [f64; 4], close: &[&(Mat, [Point; 3])]) -> Option<f64> {
    /// A post may stand in a wall, whose face is then found, and a casing around a shaft.
    const BEHIND: f64 = 0.45;
    const BEFORE: f64 = 0.15;
    let [d, x, way, y] = at;
    if !clear(b, at, [0.35, 0.1], close) {
        return None;
    }
    let point = |x: f64, y: f64| {
        let p = b.coord(d - way * BACK, x, y);
        [p.x, p.y, p.z]
    };
    let pole = [point(x, y - UNDER), point(x, y + rise + 0.04)];
    if close.iter().any(|(_, t)| between(pole, t)) {
        return None;
    }
    // Along both edges of the pipe and its middle.
    let far = [-0.04, 0., 0.04].map(|up| {
        let from = point(x, y + rise + up);
        let to = minus(point(x + inward, y + rise + up), from);
        let hits = close.iter().filter_map(|(key, t)| Some((through(t, from, to).filter(|t| *t > 0_f64)?, lit(*key))));
        hits.fold((f64::INFINITY, false), |a, h| if h.0 < a.0 { h } else { a })
    });
    let free = far.iter().all(|(t, lamp)| !lamp && *t > off - r - BEFORE && *t < off + BEHIND);
    (free && far[1].0 > ARM[0]).then_some(far[1].0)
}
/// Whether a triangle comes near a place: to its sides, below and above it.
pub(crate) fn touches(t: &[Point; 3], place: Point, [wide, low, high]: [f64; 3]) -> bool {
    let end = |k: usize| (js::min(t[0][k], js::min(t[1][k], t[2][k])) - place[k], js::max(t[0][k], js::max(t[1][k], t[2][k])) - place[k]);
    let ((x0, x1), (y0, y1), (z0, z1)) = (end(0), end(1), end(2));
    x0 < wide && x1 > -wide && z0 < wide && z1 > -wide && y0 < high && y1 > -low
}
/// The underside over a camera at height `y`, if nothing is in the way of either.
fn top(b: &Batch, [d, x, way, y]: [f64; 4], inward: f64, [front, side, drop]: [f64; 3], roof: f64, close: &[&(Mat, [Point; 3])]) -> Option<f64> {
    /// As wide as the pole. One that would only graze a beam goes on to the roof.
    const EDGE: f64 = 0.02;
    let over = |lamps: bool, [u, v]: [f64; 2]| {
        let root = b.coord(d + u, x + inward * BACK + v, y - UNDER);
        let root = [root.x, root.y, root.z];
        let hits = close.iter().filter(|(key, _)| lit(*key) == lamps).filter_map(|(_, t)| through(t, root, [0_f64, 1_f64, 0_f64]));
        hits.filter(|t| *t > 0_f64).fold(f64::INFINITY, js::min)
    };
    let lamp = over(true, [0.; 2]);
    let around = [[0., 0.], [EDGE, 0.], [-EDGE, 0.], [0., EDGE], [0., -EDGE]].map(|at| over(false, at));
    let rise = around.into_iter().filter(|t| t.is_finite()).fold(f64::NEG_INFINITY, js::max);
    let top = y - UNDER + rise;
    if rise < POLE[0] + UNDER || rise > POLE[1] || lamp < rise || top < roof - drop {
        return None;
    }
    // The bend under the camera.
    let bend = [inward * BACK, 0_f64].map(|v| {
        let p = b.coord(d, x + v, y - 0.15);
        [p.x, p.y, p.z]
    });
    if close.iter().any(|(_, t)| between(bend, t)) {
        return None;
    }
    clear(b, [d, x, way, y], [front, side], close).then_some(top)
}
/// Whether nothing passes through a camera, nor `front` before it and `side` beside it.
fn clear(b: &Batch, [d, x, way, y]: [f64; 4], [front, side]: [f64; 2], close: &[&(Mat, [Point; 3])]) -> bool {
    let at = |s: f64, v: f64, y: f64| {
        let p = b.coord(d + way * s, x + v, y);
        [p.x, p.y, p.z]
    };
    let mut lines = vec![];
    for high in [y - 0.15, y, y + 0.12] {
        lines.extend([-side, 0_f64, side].map(|v| [at(-front, v, high), at(front, v, high)]));
        lines.extend([-BACK, 0_f64, 0.17].map(|s| [at(s, -side, high), at(s, side, high)]));
    }
    lines.extend([-0.17, 0.17].map(|s| [at(s, 0_f64, y - 0.17), at(s, 0_f64, y + 0.2)]));
    !close.iter().any(|(_, t)| lines.iter().any(|line| between(*line, t)))
}

/// Remembers a detail for the tests. `d` and `x` are on the course of the batch.
pub(crate) fn held(_b: &Batch, _name: &'static str, _d: f64, _x: f64, _middle: crate::geom::Vector3) {
    #[cfg(test)]
    tests::note(_b, _name, [_d, _x], _middle);
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::seated::{bodies, detail, hidden, triangles_of};
    use super::*;
    use crate::model::{Draw, Model};
    use crate::scene::way::gap_at;
    use std::cell::RefCell;

    /// The vehicles take this much to either side of the middle of their track.
    const VEHICLE: f64 = 2.35;
    /// How far the end of a pole may be from the roof.
    const TOUCH: f64 = 0.05;

    pub(in super::super) struct Held {
        name: &'static str,
        /// The middle of the detail, which tells it from the others.
        middle: Point,
        /// The middle of the first track beside it, one metre to its right, and the
        /// way to the second track.
        axis: [f64; 2],
        right: [f64; 2],
        gap: f64,
        ahead: Point,
        /// Metres along the line from the start, for the message.
        d: f64,
        /// On the U Line, from the middle of the track to the edge of its platforms and to the
        /// side of its cars. They are narrower than the vehicles of the other lines.
        narrow: Option<[f64; 2]>,
    }
    thread_local! {
        static HELD: RefCell<Vec<Held>> = const { RefCell::new(vec![]) };
    }
    pub(super) fn note(b: &Batch, name: &'static str, [d, _]: [f64; 2], middle: crate::geom::Vector3) {
        let [p, q, e] = [(d, 0_f64), (d, 1_f64), (d + 0.5_f64, 0_f64)].map(|(d, x)| b.coord(d, x, 0_f64));
        let far = js::hypot(&[e.x - p.x, e.z - p.z]);
        let one = Held {
            name,
            middle: [middle.x, middle.y, middle.z],
            axis: [p.x, p.z],
            right: [q.x - p.x, q.z - p.z],
            gap: gap_at(&b.course, d),
            ahead: [(e.x - p.x) / far, 0_f64, (e.z - p.z) / far],
            d,
            narrow: b.course.line.code.starts_with("Kj").then(|| [b.course.nearest(d).edge, b.course.line.train.width / 2_f64]),
        };
        HELD.with_borrow_mut(|list| list.push(one));
    }
    /// Those noted since the last call.
    pub(in super::super) fn taken() -> Vec<Held> {
        HELD.take()
    }

    fn middle_of(draw: &Draw) -> Option<Point> {
        draw.range.as_ref().map(|r| [r.center.x, r.center.y, r.center.z])
    }
    fn mean(points: &[Point]) -> Point {
        std::array::from_fn(|k| points.iter().map(|p| p[k]).sum::<f64>() / points.len() as f64)
    }
    fn far_end(points: impl Iterator<Item = Point>, up: f64) -> Option<Point> {
        let all: Vec<Point> = points.collect();
        let end = all.iter().map(|p| p[1] * up).fold(f64::NEG_INFINITY, js::max);
        let last: Vec<Point> = all.into_iter().filter(|p| p[1] * up > end - 0.01_f64).collect();
        (!last.is_empty()).then(|| mean(&last))
    }
    /// The end that is furthest from the middle, seen from above.
    fn far_side(points: impl Iterator<Item = Point>, middle: Point) -> Point {
        let all: Vec<(f64, Point)> = points.map(|p| (js::hypot(&[p[0] - middle[0], p[2] - middle[2]]), p)).collect();
        let end = all.iter().map(|p| p.0).fold(0_f64, js::max);
        let last: Vec<Point> = all.into_iter().filter(|p| p.0 > end - 0.01_f64).map(|p| p.1).collect();
        mean(&last)
    }
    /// How far a surface is above a point, or below it, whichever is nearer.
    fn gap(at: Point, tris: &[&[Point; 3]]) -> f64 {
        const LOOK: f64 = 3.;
        let from = [at[0], at[1] - LOOK, at[2]];
        tris.iter().filter_map(|t| through(t, from, [0_f64, 1_f64, 0_f64])).map(|t| js::abs(t - LOOK)).fold(f64::INFINITY, js::min)
    }

    /// How many cameras, loudspeakers and banks of screens there are, and what is wrong with them.
    pub(in super::super) fn faults(model: &Model, held: &[Held]) -> ([usize; 3], Vec<String>) {
        const REACH: [f64; 3] = [1.2, 2.6, 5.];
        // From the camera to the far side of the column.
        const ACROSS: [f64; 3] = [ARM[1] + 1_f64, 0.6, 1.];
        let (mut count, mut out) = ([0_usize; 3], vec![]);
        if held.is_empty() {
            return (count, out);
        }
        let mut own: Vec<Vec<Vec<Point>>> = held.iter().map(|_| vec![]).collect();
        let place = |draw: &Draw| middle_of(draw).and_then(|m| held.iter().position(|h| h.middle == m));
        bodies(model, detail, |draw, _, points| {
            if let Some(i) = place(draw).filter(|_| !points.is_empty()) {
                own[i].push(points);
            }
        });
        // What is around each of them, and whether it gives light.
        let mut others: Vec<Vec<(bool, [Point; 3])>> = held.iter().map(|_| vec![]).collect();
        let mut sort = |draw: &Draw, t: [Point; 3]| {
            for (h, list) in held.iter().zip(&mut others) {
                if touches(&t, h.middle, if h.name == "arm camera" { ACROSS } else { REACH }) && middle_of(draw) != Some(h.middle) {
                    list.push((lit(draw.material), t));
                }
            }
        };
        triangles_of(model, |_| true, &mut sort);
        for ((h, parts), others) in held.iter().zip(&own).zip(&others) {
            let mut bad = |what: String| out.push(format!("{} at {:.1}: {what}", h.name, h.d));
            if parts.is_empty() {
                bad("is not drawn".into());
                continue;
            }
            count[match h.name {
                "speaker" => 1,
                "monitors" => 2,
                _ => 0,
            }] += 1_usize;
            let solid: Vec<&[Point; 3]> = others.iter().filter(|t| !t.0).map(|t| &t.1).collect();
            let plain: Vec<[Point; 3]> = solid.iter().map(|t| **t).collect();
            let inside = parts.iter().filter(|p| hidden(mean(p), &plain)).count();
            if inside * 3 > parts.len() {
                bad(format!("{inside} of {} parts are inside something", parts.len()));
            }
            if h.name == "monitors" {
                // They stand on the floor. How far they are from the train is held
                // against its body in `monitor_sites.rs`.
                let foot = far_end(parts.iter().flatten().copied(), -1_f64).expect("a foot");
                let off = floor_at(foot, h.ahead, &solid);
                if off > TOUCH {
                    bad(format!("{off:.2} m between the floor and its foot"));
                }
                continue;
            }
            let aside = |p: &Point| (p[0] - h.axis[0]) * h.right[0] + (p[2] - h.axis[1]) * h.right[1];
            let near = parts.iter().flatten().map(|p| aside(p)).map(|x| js::min(js::abs(x), js::abs(x - h.gap))).fold(f64::INFINITY, js::min);
            match h.narrow {
                Some([edge, _]) if near < edge => bad(format!("{near:.2} m from the middle of a track, the platform begins at {edge:.2} m")),
                Some([_, car]) if near <= car => bad(format!("{near:.2} m from the middle of a track, in the cars")),
                None if near < VEHICLE => bad(format!("{near:.2} m from the middle of a track")),
                _ => (),
            }
            match h.name {
                // The middle of its detail is the axis of the column, where its arm starts.
                "speaker" => {
                    if !hidden(h.middle, &plain) {
                        bad("there is no column at its height".into());
                    }
                }
                "pier camera" => {
                    let foot = far_end(parts.iter().flatten().copied(), -1_f64).expect("a foot");
                    let off = gap(foot, &solid);
                    if off > TOUCH {
                        bad(format!("{off:.2} m between the pier and its foot"));
                    }
                }
                _ => {
                    if h.name == "arm camera" {
                        let [x, y, z] = far_side(parts.iter().flatten().copied(), h.middle);
                        // The way of the arm, level and square to the line.
                        let s = js::sign((x - h.middle[0]) * h.right[0] + (z - h.middle[2]) * h.right[1]);
                        let short = [x - h.right[0] * s * TOUCH, y, z - h.right[1] * s * TOUCH];
                        if !solid.iter().any(|t| between([short, [x, y, z]], t)) {
                            bad("the end of its arm is not at a column".into());
                        }
                    } else {
                        let head = far_end(parts.iter().flatten().copied(), 1_f64).expect("a head");
                        let off = gap(head, &solid);
                        if off > TOUCH {
                            bad(format!("{off:.2} m between the roof and the end of its pole"));
                        }
                    }
                    let at = |u: f64, v: f64, y: f64| {
                        let ([m, a], r) = ([h.middle, h.ahead], h.right);
                        [m[0] + a[0] * u + r[0] * v, m[1] + y, m[2] + a[2] * u + r[1] * v]
                    };
                    let mut lines = vec![[at(0_f64, 0_f64, -0.16_f64), at(0_f64, 0_f64, 0.16_f64)]];
                    for v in [-0.05_f64, 0.05_f64] {
                        lines.push([at(-0.2_f64, v, 0.05_f64), at(0.2_f64, v, 0.05_f64)]);
                    }
                    lines.push([at(0_f64, -0.06_f64, 0.05_f64), at(0_f64, 0.06_f64, 0.05_f64)]);
                    if others.iter().any(|(_, t)| lines.iter().any(|line| between(*line, t))) {
                        bad("something passes through it".into());
                    }
                }
            }
        }
        (count, out)
    }
    /// How far the floor is from a foot. A plinth, a door or the edge may be on one side.
    fn floor_at(foot: Point, ahead: Point, tris: &[&[Point; 3]]) -> f64 {
        const AROUND: f64 = 0.4;
        let spots = [[0_f64, 0_f64], [AROUND, 0_f64], [-AROUND, 0_f64], [0_f64, AROUND], [0_f64, -AROUND]];
        let mut all = spots.map(|[u, v]| gap([foot[0] + ahead[0] * u + ahead[2] * v, foot[1], foot[2] + ahead[2] * u - ahead[0] * v], tris));
        all.sort_by(f64::total_cmp);
        all[1]
    }

    /// The platforms of the U Line begin 1.1 m from the track. Its cameras stay behind that
    /// edge, those of the other lines out of the room of the vehicles.
    #[test]
    fn a_pier_camera_stays_behind_the_edge_of_its_platform() {
        use super::super::ends_light::{Look, corner};
        use crate::course::Course;
        use crate::material::Surfaces;
        use crate::seoul::network::{Database, departure};
        use std::sync::Arc;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let on = |line: &str, stop: &str, from: Option<f64>| {
            let (plan, tracks) = departure(&db, line, 0, 1_f64, None, None);
            let c = Arc::new(Course::new(&plan.line, 1_f64, &tracks));
            let st = c.stations.iter().find(|st| &*st.stop.code == stop).unwrap();
            let edge = from.unwrap_or(st.edge);
            let b = Batch::new(&c, &kit, "Pier");
            drop(taken());
            corner(&b, st, Look::Uline, [st.side * edge, st.side], 4_f64, 1_f64, st.d + st.half, c.line.train.floor - 0.026);
            let (count, wrong) = faults(&b.finish(), &taken());
            assert_eq!(count[0], 1_usize, "{line} {stop}");
            wrong.iter().filter(|w| w.contains("of a track")).count()
        };
        assert_eq!(on("Kj", "U113", None), 0_usize);
        assert_eq!(on("Kj", "U113", Some(-0.1)), 1_usize);
        assert_eq!(on("Kk", "Y113", Some(1.13)), 1_usize);
    }
    /// The screens of the Seohae Line hang on the post of the indicator and have none of their own.
    #[test]
    fn a_wide_screen_shares_the_post_of_the_indicator() {
        use crate::course::Course;
        use crate::material::{Surfaces, WEB_LOOK};
        use crate::scene::geometry::WHITE;
        use crate::scene::props::monitor_sites::Bank;
        use crate::scene::stop_guide::{fit_stop_guide, indicator_distance};
        use crate::seoul::network::{Database, departure};
        use std::sync::Arc;
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let (plan, tracks) = departure(&db, "Ki", 0, 1_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1_f64, &tracks));
        let mut seen = 0_usize;
        for st in c.stations.iter().filter(|st| !st.absent) {
            let b = Batch::new(&c, &kit, "Indicator");
            let floor = c.line.train.floor - 0.026;
            b.box_(Mat::GRANITE, indicator_distance(&c, st), st.side * (st.edge + 2_f64), floor - 0.05, 4_f64, 0.1, 4_f64, 0xffffff);
            fit_stop_guide(&b, st, Mat::PAINT, Some((Mat::LIGHT, WHITE)));
            drop(taken());
            let bank = Bank::fit(&b, st, Some(Mat::LIGHT));
            let model = b.finish();
            if bank.is_some() {
                let mut posts = 0_usize;
                let post = |_: &Draw, _: &[u32], points: Vec<Point>| {
                    let [x, y, z]: [f64; 3] = std::array::from_fn(|k| {
                        let low = points.iter().map(|p| p[k]).fold(f64::INFINITY, js::min);
                        points.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, js::max) - low
                    });
                    posts += usize::from(y > 1.4_f64 && x < 0.15_f64 && z < 0.15_f64);
                };
                bodies(&model, |_| true, post);
                assert_eq!(posts, 1_usize, "{}", st.stop.code);
                let (count, wrong) = faults(&model, &taken());
                assert_eq!(count[2], 1_usize, "{}", st.stop.code);
                assert!(wrong.is_empty(), "{} {wrong:#?}", st.stop.code);
                seen += 1_usize;
            }
            for key in model.signs {
                kit.drop_sign(key);
            }
        }
        assert_eq!(seen, 10_usize);
    }

    /// Where a camera ends up below what is drawn over it: along the line, across it and its height.
    fn hung(roof: impl Fn(&Batch, f64)) -> Vec<(f64, f64, f64)> {
        hung_at("", roof)
    }
    fn hung_at(stop: &str, roof: impl Fn(&Batch, f64)) -> Vec<(f64, f64, f64)> {
        use crate::course::Course;
        use crate::material::Surfaces;
        use crate::seoul::network::{Database, departure};
        use std::sync::Arc;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, if stop.is_empty() { "K1" } else { "K4" }, 0, 1_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1_f64, &tracks));
        let b = Batch::new(&c, &Surfaces::open(), "Roof");
        let d = c.stations[1].d;
        roof(&b, d);
        b.hung.borrow_mut().push([d, -3_f64, -1_f64, 1_f64, 1_f64, 5_f64]);
        super::super::PLACED.with_borrow_mut(Vec::clear);
        drop(taken());
        hang(&b, stop, &[[-9_f64, -2.1]]);
        let spots = super::super::PLACED.with_borrow(Vec::clone);
        let model = b.finish();
        let list = taken();
        assert_eq!(list.len(), spots.len());
        let (count, wrong) = faults(&model, &list);
        assert_eq!(count[0], spots.len());
        assert!(wrong.is_empty(), "{wrong:#?}");
        spots.iter().map(|s| (s.1 - d, s.2, list[0].middle[1])).collect()
    }
    /// The pole ends at the roof whatever its height. A camera gives way to a board in its
    /// place, and has none where nothing is over it.
    #[test]
    fn a_camera_hangs_from_what_is_drawn_over_it() {
        let slab = |b: &Batch, d: f64, y: f64| b.box_(Mat::BASE, d, -3_f64, y, 4_f64, 0.1, 8_f64, 0xffffff);
        for y in [5_f64, 5.3_f64, 6.4_f64] {
            let found = hung(|b, d| slab(b, d, y));
            assert!(found.len() == 1 && js::abs(found[0].0) < 0.001_f64 && js::abs(found[0].1 + 3_f64) < 0.001_f64, "{found:?}");
        }
        let beside = hung(|b, d| {
            slab(b, d, 5_f64);
            b.box_(Mat::PAINT, d, -3_f64, 3.9, 2_f64, 0.4, 0.2, 0xffffff);
        });
        assert!(beside.len() == 1 && js::abs(beside[0].0) > 0.6_f64, "{beside:?}");
        assert!(hung(|_, _| ()).is_empty());
    }
    /// The pole stands further onto the platform than its camera, level with it along the line.
    #[test]
    fn the_pole_of_a_camera_is_on_the_side_away_from_the_track() {
        use crate::course::Course;
        use crate::material::Surfaces;
        use crate::seoul::network::{Database, departure};
        use std::sync::Arc;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "K1", 0, 1_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1_f64, &tracks));
        for way in [1_f64, -1_f64] {
            let b = Batch::new(&c, &Surfaces::open(), "Pole");
            let d = c.stations[1].d;
            b.box_(Mat::BASE, d, -3_f64, 5_f64, 4_f64, 0.1, 8_f64, 0xffffff);
            b.hung.borrow_mut().push([d, -3_f64, -1_f64, way, 1_f64, 5_f64]);
            drop(taken());
            hang(&b, "", &[[-9_f64, -2.1]]);
            let want = b.coord(d, -3_f64 - BACK, 0_f64);
            let model = b.finish();
            let list = taken();
            assert_eq!(list.len(), 1_usize);
            let mut own: Vec<Point> = vec![];
            bodies(&model, detail, |draw, _, points| {
                if middle_of(draw) == Some(list[0].middle) {
                    own.extend(points);
                }
            });
            let head = far_end(own.into_iter(), 1_f64).expect("a head");
            let off = js::hypot(&[head[0] - want.x, head[2] - want.z]);
            assert!(off < 0.03_f64, "{off:.3} m from its place");
        }
    }
    /// Where the roof is too high, or where the photographs show it, an arm comes from the
    /// nearest column with nothing before it. It is not longer than 3 m.
    #[test]
    fn a_camera_is_on_an_arm_from_a_column() {
        let roof = |b: &Batch, d: f64, y: f64| b.box_(Mat::BASE, d, -5_f64, y, 8_f64, 0.1, 24_f64, 0xffffff);
        let column = |b: &Batch, d: f64, x: f64| {
            b.box_(Mat::PAINT, d, x, 3.5, 0.4, 5_f64, 0.4, 0xffffff);
            b.shafts.borrow_mut().push([d, x, 0.2, 1_f64]);
        };
        let near = |found: &[(f64, f64, f64)], d: f64, x: f64| {
            assert!(found.len() == 1 && js::abs(found[0].0 - d) < 0.001_f64 && js::abs(found[0].1 - x) < 0.001_f64, "{found:?}");
        };
        // One roof is out of reach and the other is not.
        for (stop, y, d) in [("", 12_f64, 3.32), ("", 5.3_f64, 0_f64), ("444", 5.3_f64, 3.32)] {
            let found = hung_at(stop, |b, at| {
                roof(b, at, y);
                column(b, at + 3_f64, -5_f64);
            });
            near(&found, d, -3_f64);
        }
        // A board before the first column, and one that is far from the edge.
        let found = hung_at("444", |b, at| {
            roof(b, at, 12_f64);
            column(b, at + 2_f64, -5_f64);
            b.box_(Mat::PAINT, at + 2_f64, -4.2, 4.4, 0.1, 1.2, 1_f64, 0xffffff);
            column(b, at - 5_f64, -8_f64);
        });
        near(&found, -4.68, -4.8);
    }
}
