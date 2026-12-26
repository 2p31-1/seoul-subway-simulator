//! src/scene/seoul-bridges.ts
use super::bridges::spans;
use super::cheongdam::cheongdam_bridge;
use super::dongho_truss::{DONGHO_PIERS, dongho_truss};
use super::geometry::{Batch, P, coord};
use super::han::han_layout;
use super::gyeongchun_spans::gyeongchun_bridge;
use super::jungang::jungang_bridge;
use super::road_network::{Edit, Road, RoadKind, RoadNetwork};
use super::stations::line2_rails::{JAMSIL_OUTER, pickets};
use super::street_finish::{LED, after_dark};
use super::way::gap_at;
use crate::course::{Course, Frame, HanCrossing};
use crate::material::Mat;
use crate::js;
use crate::geom::{BoxGeometry, Geometry, Matrix4, Vector3, v3};
use crate::model::{Draw, Model, Range, Shape};
use std::sync::{Arc, LazyLock};


#[derive(Clone, Copy, Debug)]
struct Anchor {
    x: f64,
    z: f64,
    y: f64,
}
impl Anchor {
    fn kind(self) -> RoadKind {
        RoadKind::DeckEnd { x: self.x, z: self.z, y: self.y }
    }
}
const DECK_TOP: f64 = 0.645;
// OSM node coordinates in seoul-streets.bin, north and south. Locate the
// shared end of the retained approach, not the nearest point on a curve.
// At Dongjak the eastern road continues north from a different OSM way.
fn approaches(code: &str) -> Option<&'static [[f64; 5]]> {
    match code {
        "K2" => Some(&[[-1., 10465., 3700., 10971., 4692.]]),
        "K3" => Some(&[[1., 3537., 2842., 4093., 3834.], [-1., 3548., 2808., 4126., 3856.]]),
        "K4" => Some(&[[1., 455., 5307., 204., 6713.], [-1., 480., 5312., 226., 6710.]]),
        _ => None,
    }
}
fn deck_anchor(c: &Course, d: f64, side: f64, edge: f64) -> Anchor {
    let p = c.frame(d);
    let offset = c.layout_sign(d) * edge / 2. + c.dir * side * (edge / 2. + 2.93 + if c.line.code == "K2" { 2.4 } else { 5.9 });
    Anchor { x: p.x - p.dz * offset, z: p.z + p.dx * offset, y: p.y + DECK_TOP }
}
pub fn metro_deck_level(_c: &Course, row: &Road, x: f64, z: f64) -> Option<f64> {
    match row.kind {
        RoadKind::DeckEnd { x: ax, z: az, y } if ax == x && az == z => Some(y),
        _ => None,
    }
}
/// Only alter the current course's view of the road map. The shared roads
/// must never inherit the alignment or level of another game or direction.
pub fn metro_bridge_roads(c: &Course, roads: &mut RoadNetwork) {
    let k2 = c.line.code == "K2";
    let Some(lines) = approaches(&c.line.code) else { return };
    let Some(span) = spans(c).iter().copied().find(|s| !k2 || c.frame(s.mid).x > 0.) else { return };
    let (a, b, mid) = (span.a, span.b, span.mid);
    let p = c.frame(mid);
    let radius = (b - a) / 2. + 100.;
    let gap = gap_at(c, mid);
    let (north, south) = if c.dir > 0. { (a, b) } else { (b, a) };
    // The node of the map, where it goes, and the bank it is on.
    let mut anchors: Vec<((f64, f64), Anchor, f64)> = vec![];
    for &[side, x, z, u, v] in lines {
        anchors.push(((x, z), deck_anchor(c, north, side, gap), -1.));
        anchors.push(((u, v), deck_anchor(c, south, side, gap), 1.));
    }
    let find = |x: f64, z: f64| anchors.iter().find(|v| v.0 == (x, z)).map(|v| (v.1, v.2));
    let range = |m: f64| ((m - radius) / 250.).floor() as i32..=((m + radius) / 250.).floor() as i32;
    for i in range(p.x) {
        for j in range(p.z) {
            roads.edit((i, j), |row| {
                let &Road { x, z, u, v, width, bridge, .. } = row;
                if !bridge || width < 5. {
                    return Edit::Keep;
                }
                let (cx, cz) = ((x + u) / 2., (z + v) / 2.);
                let mut d = mid + (cx - p.x) * p.dx + (cz - p.z) * p.dz;
                let f = c.frame(d);
                d += (cx - f.x) * f.dx + (cz - f.z) * f.dz;
                let q = c.frame(d);
                if d >= a
                    && d <= b
                    && js::hypot(&[q.x - cx, q.z - cz]) < 24.
                    && ((u - x) * q.dx + (v - z) * q.dz).abs() > 0.94 * js::hypot(&[u - x, v - z])
                {
                    return Edit::Drop;
                }
                let first = find(x, z);
                let Some((anchor, bank)) = first.or_else(|| find(u, v)) else { return Edit::Keep };
                // A short segment can have its midpoint just outside the span
                // (south-east end at Dongho) but its other end on the bridge.
                if (if first.is_some() { v - z } else { z - v }) * bank < 0. {
                    return Edit::Drop;
                }
                let mut road = Road { kind: anchor.kind(), ..row.clone() };
                if first.is_some() {
                    (road.x, road.z) = (anchor.x, anchor.z);
                } else {
                    (road.u, road.v) = (anchor.x, anchor.z);
                }
                Edit::Replace(Box::new(road))
            });
        }
    }
    if !k2 {
        return;
    }
    // The car-only road extractor omitted the west-side path. Follow OSM
    // 711528038 and 1492216377 to the two banks. Width below six metres
    // keeps it out of the road traffic generator.
    let north_path = [(10435., 3668.), (10416., 3631.), (10410., 3621.), (10402., 3612.)];
    let south_path = [(10965., 4716.), (10973., 4732.), (10988., 4763.), (11003., 4794.), (11018., 4825.)];
    for (d, points) in [(north, &north_path[..]), (south, &south_path[..])] {
        let anchor = deck_anchor(c, d, 1., gap);
        let (mut x, mut z) = (anchor.x, anchor.z);
        for &(u, v) in points {
            let kind = if x == anchor.x { anchor.kind() } else { RoadKind::Mapped };
            let road = Road { x, z, u, v, width: 4.4, bridge: true, kind, ..Road::default() };
            roads.push(road.cell(), road);
            (x, z) = (u, v);
        }
    }
}

/// Model dimensions are visual estimates. The bridge axes follow the active track.
pub fn seoul_bridge(b: Batch, start: f64, end: f64) -> Model {
    let c = &b.course.clone();
    let code = &*c.line.code;
    if code == "Ke" {
        return b.finish(); // Yeongjong is streamed with the guideway.
    }
    if let Some(h) = &c.track.han {
        return han_bridge(b, h);
    }
    if code == "Kc" && jungang_bridge(&b, start, end) {
        return b.finish();
    }
    if gyeongchun_bridge(&b, start, end) {
        return b.finish();
    }
    if code == "K7" {
        return cheongdam_bridge(b, start, end);
    }
    let dongho = code == "K3";
    let dongjak = code == "K4";
    let jamsil = code == "K2" && c.frame(start).x > 0.;
    let roadway = dongho || dongjak || jamsil;
    // The three long river-channel spans of Dongjak carry Langer
    // arches. The approaches are shorter plate girders.
    let modules = if jamsil { 27. } else { js::max(1., js::round((end - start) / if dongjak { 40. } else { 56. })) };
    let arch_start = js::round((modules - 6.) / 2.) * 8.;
    let panel = (end - start) / modules / 8.;
    let blue = if dongjak {
        0x3589b2
    } else if dongho {
        0x6ea4b5
    } else if code == "K2" {
        0x426c91
    } else {
        0x819a9a
    };
    let edge = gap_at(c, (start + end) / 2.);
    let middle = edge / 2.;
    let beam = |a: f64, x: f64, y: f64, z: f64, u: f64, v: f64, w: f64, h: f64, color: u32| {
        b.rod(Mat::PAINT, b.coord(a, x, y), b.coord(z, u, v), h / 2., color, w);
    };
    // A tangent box per panel opens a wedge at every outside corner of a
    // curve. Shared cross-sections keep the underside and parapets closed,
    // including the two end faces. Follow the grade along both carriageways.
    let member = |key: Mat, x: f64, y: f64, w: f64, h: f64, color: u32| {
        let (l, r, lo, hi) = (x - w / 2., x + w / 2., y - h / 2., y + h / 2.);
        // A narrow bevel prevents smooth vertex normals rounding the entire
        // slab into a tube, particularly at grazing angles from the riverbank.
        let bevel = js::min_of([0.018, h * 0.16, w * 0.16]);
        let ring = [
            P(l, lo + bevel), P(l, hi - bevel), P(l + bevel, hi), P(r - bevel, hi),
            P(r, hi - bevel), P(r, lo + bevel), P(r - bevel, lo), P(l + bevel, lo), P(l, lo + bevel),
        ];
        b.sweep(key, start, end, &ring, color, 2., panel / 2.);
        for d in [start, end] {
            b.box_(key, d, x, y, w, h, 0.042, color);
        }
    };
    // The lamps of Dongho are out by day (#1965). `LED` is brighter than what
    // burnt all day, and the second colours take that back.
    let [strip, dim, lamp] = [Mat::STRIP, Mat::DIM, Mat::LAMP].map(|key| after_dark(&b.kit, key));
    let tone = |key: Mat, always: u32, dark: u32| if key == LED { dark } else { always };
    let width = if jamsil { 4.4 } else { 10. };
    let lateral = if jamsil { 2.4 } else { 5.9 };
    let y = 0.66;
    for side in [-1., 1.] {
        let x = middle + side * (middle + 2.93);
        member(Mat::PAINT, x, -0.7, 0.33, 1.95, blue);
        member(Mat::STEEL, x, 0.32, 0.46, 0.1, 0x727e7d);
        if roadway {
            let centre = x + side * lateral;
            // The Sincheon-bound road on Jamsil Railway Bridge was converted
            // to a cycleway. Seoul Future Heritage, htNo=309.
            let cycle = jamsil && side * c.layout_sign(start) * c.dir > 0.;
            member(Mat::BASE, centre, y - 0.83, width, 1.63, 0x666664);
            if cycle {
                member(Mat::CEMENT, centre + side * width / 2., y, 0.42, 0.16, 0xc0bfb5);
                pickets(&b, start, end, &|_| centre + side * width / 2., &JAMSIL_OUTER);
            } else {
                member(Mat::CEMENT, centre + side * width / 2., y + 0.37, 0.42, 0.86, 0xc0bfb5);
            }
            if dongho {
                member(Mat::PAINT, centre + side * width / 2., y - 0.95, 0.26, 1.43, blue);
                member(strip, centre + side * (width / 2. + 0.15), y - 0.63, 0.086, 0.33, tone(strip, 0x497dff, 0x335abb));
            }
            if cycle {
                let path = [P(centre - 2.12, DECK_TOP + 0.009), P(centre + 2.12, DECK_TOP + 0.009)];
                b.sweep(Mat::PAINT, start, end, &path, 0x956358, 2., panel / 2.);
                member(Mat::PAINT, centre - side * 0.7, y + 0.005, 0.088, 0.014, 0xe5daba);
            }
        }
    }
    let pier = |d: f64, x: f64, w: f64, road: bool, extension: bool| {
        let height = js::max(2., c.frame(d).y - 2.2);
        if extension {
            b.box_(Mat::CEMENT, d, x, -2.09, w + 1.16, 1.21, 4.16, 0x969080);
        } else {
            b.box_(Mat::CEMENT, d, x, -2.09, w + 1.2, 1.22, 3.24, 0x969080);
            let north_distance = if c.dir > 0. { d - start } else { end - d };
            if dongho && north_distance > 190. && north_distance < 1030. {
                b.box_(Mat::COLUMN, d, x, -2.64 - height / 2., 3.6, height, 3.2, 0x948f86);
                for sign in [-1., 1.] {
                    let (p, q) = (b.coord(d, x, -5.87), b.coord(d, x + sign * 3.71, -2.7));
                    b.rod(Mat::CEMENT, p, q, 1.42, 0xa9a48f, 2.9);
                }
            } else {
                b.box_(Mat::COLUMN, d, x, -2.64 - height / 2., w - 0.72, height, 2.64, 0x948f86);
            }
            b.box_(Mat::CEMENT, d, x, -height + 0.8, w + 0.64, 2.06, 3.75, 0x6e7167);
        }
        // Estimated steel bearing plates and elastomeric pads take up the
        // difference between the pier cap (-1.48 m) and deck soffit (-.985 m).
        if road {
            for s in [-1., 1.] {
                let at = x + s * width * 0.29;
                b.box_(Mat::STEEL, d, at, -1.44, 1.19, 0.12, 1.42, 0x596269);
                b.box_(Mat::RUBBER, d, at, -1.23, 0.90, 0.32, 1.16, 0x272c2a);
                b.box_(Mat::STEEL, d, at, -1.024, 1.22, 0.14, 1.44, 0x545f67);
            }
        } else if code == "Kf" || code == "KfG" {
            for axis in [0., edge] {
                b.box_(Mat::STEEL, d, axis, -1.405, 1.12, 0.19, 1.55, 0x505e67);
            }
        }
    };
    if dongho {
        // The active crossing starts 20 m south of the end of Oksu's deck.
        let at = |d: f64| if c.dir > 0. { start + d - 20. } else { end - (d - 20.) };
        dongho_truss(
            &mut |a, x, y, z, u, v, w, h, color| {
                beam(at(a), middle + x, y, at(z), middle + u, v, w, h, color);
                if x == u && (y > 8. || v > 8.) {
                    let cap = y > 8. && v > 8.;
                    let outside = middle + x + js::sign(x) * (w / 2. + 0.025);
                    let (from, to) = (b.coord(at(a), outside, y), b.coord(at(z), outside, v));
                    let (key, dark) = if cap { (strip, 0xbb8233) } else { (dim, 0x714d1b) };
                    b.rod(key, from, to, if cap { 0.1 } else { 0.071 }, tone(key, 0xffb349, dark), 0.09);
                    if cap {
                        b.box_(lamp, at(a), outside, y, 0.17, 0.34, 0.43, 0xffb651);
                    }
                }
            },
            false,
        );
        // The northern cap cantilevers back to the abutment, without
        // putting a column in Ttukseom-ro beneath it.
        let extension = at(21.9);
        let mut places = vec![extension];
        places.extend(DONGHO_PIERS.map(at));
        places.push(if c.dir > 0. { end } else { start });
        for p in places {
            if p < start || p > end {
                continue;
            }
            pier(p, middle, edge + 5.8, false, p == extension);
            for side in [-1., 1.] {
                pier(p, middle + side * (middle + 2.93 + 5.9), width - 1., true, p == extension);
            }
        }
    }
    let n = modules * 8.;
    let mut step = 0.;
    while step < n {
        let i = step;
        step += 1.;
        let a = start + panel * i;
        let z = a + panel;
        let d = (a + z) / 2.;
        let arch = dongjak && i >= arch_start && i < arch_start + 48.;
        let footing = !dongho && (if arch { (i - arch_start) % 16. == 0. } else { i % 8. == 0. });
        if footing {
            pier(a, middle, edge + 5.8, false, false);
        }
        for side in [-1., 1.] {
            let x = middle + side * (middle + 2.93);
            for n in [-1., 0., 1.] {
                b.box_(Mat::PAINT, d + panel * n / 3., x, -0.68, 0.53, 1.9, 0.093, 0x5b7170);
            }
            if arch {
                let n = (i - arch_start) % 16.;
                let height = |t: f64| 0.41 + 10.65 * t * (16. - t) / 64.;
                beam(a, x, height(n), z, x, height(n + 1.), 0.74, 0.9, blue);
                beam(a, x, height(n) + 0.44, z, x, height(n + 1.) + 0.44, 0.84, 0.07, 0x6badca);
                if n != 0. {
                    b.box_(Mat::PAINT, a, x, height(n) / 2., 0.18, height(n), 0.21, blue);
                    b.box_(Mat::PAINT, a, x, 0.72, 0.45, 0.64, 0.39, 0x386c8a);
                }
                if n >= 4. && n <= 12. {
                    beam(a, x, height(n), a, middle, height(n), 0.38, 0.4, blue);
                    if n < 12. {
                        beam(a, x, height(n), z, 2. * middle - x, height(n + 1.), 0.19, 0.18, 0x4b92b4);
                    }
                }
            }
            if !roadway {
                continue;
            }
            let centre = x + side * lateral;
            if !jamsil {
                for s in [-1., 1.] {
                    b.box_(Mat::BASE, d, centre + s * width * 0.167, y + 0.02, 0.16, 0.035, panel * 0.48, 0xe3dfcc);
                }
            }
            if footing {
                pier(a, centre, width - 1., true, false);
            }
            let choice = (i * 37. + side * 13. + 51.) % 29.;
            let cycle = jamsil && side * c.layout_sign(a) * c.dir > 0.;
            if cycle {
                b.box_(Mat::PAINT, d, centre + side * 0.74, y + 0.005, 0.09, 0.014, panel * 0.51, 0xe5daba);
            } else if choice < 7. {
                let lane = centre + if jamsil { 0. } else { ((i % 3.) - 1.) * width * 0.304 };
                let paint = [0xe5e4de, 0xbcc0bf, 0x232626, 0x323b48, 0xe2dfda, 0x61757c, 0xe18632][choice as usize];
                let dir = c.layout_sign(a) * side;
                b.box_(Mat::RUBBER, d, lane, y + 0.26, 1.78, 0.28, 4.08, 0x2e2a27);
                b.box_(Mat::PAINT, d, lane, y + 0.64, 1.83, 0.74, 4.48, paint);
                b.box_(Mat::STEEL, d - 0.19 * dir, lane, y + 1.19, 1.69, 0.54, 2.69, 0x253440);
                b.box_(Mat::PAINT, d - 0.19 * dir, lane, y + 1.49, 1.57, 0.083, 2.23, paint);
                b.box_(Mat::RUBBER, d + dir * 2.253, lane, y + 0.53, 0.82, 0.19, 0.042, 0x26262a);
                b.box_(Mat::BASE, d - dir * 2.253, lane, y + 0.53, 0.44, 0.15, 0.044, 0xd7d3c8);
                for shift in [-1.46, -0.29, 1.08] {
                    b.box_(Mat::PAINT, d + dir * shift, lane, y + 1.21, 1.7, 0.5, 0.088, paint);
                }
                for k in [-1., 1.] {
                    b.box_(Mat::PAINT, d + dir * 2.25, lane + k * 0.63, y + 0.68, 0.4, 0.17, 0.084, 0xeeeece);
                    b.box_(Mat::PAINT, d - dir * 2.25, lane + k * 0.63, y + 0.74, 0.43, 0.18, 0.087, 0x9b2c27);
                    for end in [-1., 1.] {
                        let (p, q) = (b.coord(d + end * 1.46, lane + k * 0.75, y + 0.34), b.coord(d + end * 1.46, lane + k * 0.96, y + 0.34));
                        b.rod(Mat::RUBBER, p, q, 0.333, 0x272928, 0.);
                    }
                }
            }
            if i % 4. == 0. {
                let pole = centre + side * (width * 0.5 - 0.15);
                b.pole(Mat::STEEL, a, pole, y + 4., 0.094, 8., 0x959b9c);
                beam(a, pole, y + 8., a, pole - side * 2.46, y + 8.6, 0.12, 0.12, 0x777d80);
                b.box_(Mat::PAINT, a, pole - side * 2.48, y + 8.6, 1.05, 0.2, 0.4, 0x96999c);
            }
        }
    }
    // A loop over panel starts never visits the far abutment.
    if !dongho {
        pier(end, middle, edge + 5.8, false, false);
    }
    if roadway && !dongho {
        for side in [-1., 1.] {
            pier(end, middle + side * (middle + 2.93 + lateral), width - 1., true, false);
        }
    }
    b.finish()
}

// The six tracks themselves, including aerial contact wires, run across
// both abutments in way.ts. Only the bridge superstructure is batched here.
static STEEL_SECTION: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
// Batch groups instances by geometry and material. Separate the small
// fittings into eight ~140 m sections so the camera needs only nearby ones.
static FITTINGS: LazyLock<[Arc<Geometry>; 8]> = LazyLock::new(|| std::array::from_fn(|_| Arc::new(BoxGeometry(&[]).bound())));
struct Node {
    d: f64,
    frame: Frame,
    /// `layout_sign` here.
    side: f64,
    p: [f64; 6],
    pair: usize,
    trim: &'static Arc<Geometry>,
}
impl Node {
    fn coord(&self, x: f64, y: f64) -> Vector3 {
        coord(&self.frame, x * self.side, y)
    }
}
fn han_bridge(b: Batch, h: &HanCrossing) -> Model {
    let c = &b.course;
    let steel_section = &STEEL_SECTION;
    let layout = |d: f64| han_layout(c, d).expect("the bridge lies on the Han layout");
    // Close the cut end of the shared earthwork behind the individual
    // abutments, including the wide gaps between decks at Noryangjin.
    for a in [h.north, h.south] {
        let p = layout(a).positions;
        let land = a + (if a == h.north { -1. } else { 1. }) * c.dir;
        b.box_(Mat::CEMENT, land, (p[0] + p[5]) / 2., -7.25, (p[5] - p[0]).abs() + 7.8, 13.5, 2.06, 0x958f82);
    }
    // AKS E0060958: ten southern truss spans, seven Warren panels on A.
    // B uses the same single-track model. C and D use double diagonals.
    // The northern girder spacing and member dimensions are estimates.
    for (i, j) in [(0, 0), (1, 1), (2, 3), (4, 5)] {
        let (local, single) = (i == 2, i == j);
        let panels = if single { 7 } else { 8 };
        let count = 80 + 10 * panels;
        let nodes: Vec<Node> = (0..=count)
            .map(|k| {
                let t = if k <= 80 { k as f64 * 0.45 / 80. } else { 0.45 + (k - 80) as f64 * 0.55 / (10 * panels) as f64 };
                let d = if k == count { h.south } else { h.north + (h.south - h.north) * t };
                let at = layout(d);
                Node { d, frame: c.frame(d), side: c.layout_sign(d), p: at.positions, pair: at.pair, trim: &FITTINGS[((t * 8.).floor() as usize).min(7)] }
            })
            .collect();
        let (paint, dark) = if local { (0xb2b9ba, 0x616a6e) } else { (0x4fab80, 0x275e49) };
        let (half, height) = if single { (2.83, 7.22) } else { (5.16, 8.04) };
        let centre = |p: &[f64; 6]| (p[i] + p[j]) / 2.;
        for k in 0..=count {
            let here = &nodes[k];
            let Node { d: a, ref p, pair, trim, .. } = *here;
            let x = centre(p);
            let detail = |d: f64, at: f64, y: f64, w: f64, h: f64, l: f64, color: u32| b.place(trim, Mat::PAINT, d, at, y, w, h, l, color);
            let truss = k >= 80;
            let terminal = k == 0 || k == count;
            let joined = single && (p[0] - p[1]).abs() < 6.4;
            let mid = if joined { (p[0] + p[1]) / 2. } else { x };
            let width = 2. * half + if joined { (p[0] - p[1]).abs() } else { 0. };
            let pier = if truss { (k - 80) % panels == 0 } else { k % 4 == 0 };
            // A/B share a cap before the two tracks spread far enough apart.
            // The wider, stained plinth emerges about a metre above the river.
            if pier && !(joined && i == 1) {
                let water = 5.7 - here.frame.y;
                let base = water + 0.94;
                b.box_(Mat::CEMENT, a, mid, -2.39, width + 0.71, 1.08, 3.1, 0xb3ada3);
                b.box_(Mat::COLUMN, a, mid, (base - 2.86) / 2., width - 0.26, -2.86 - base, 2.52, 0x978e81);
                b.box_(Mat::CEMENT, a, mid, water - 0.34, width + 0.7, 2.74, 3.58, 0x65605a);
                b.box_(Mat::CEMENT, a, mid, water - 0.08, width + 0.78, 0.78, 3.66, 0x454640);
                if terminal {
                    b.box_(Mat::CEMENT, a, mid, -1.14, width + 0.85, 1.62, 3., 0x9b968e);
                }
            }
            // Both faces of the final span need a floor beam and end portal.
            if !joined || i == 0 {
                b.box_(Mat::PAINT, a, mid, -1.13, width, 0.98, 0.44, paint);
            }
            if truss {
                b.box_(Mat::PAINT, a, x, height, half * 2., 0.39, 0.38, paint);
            }
            if truss && pier && !single {
                // Deep transverse portal at the ends of the double-track spans.
                b.box_(Mat::PAINT, a, x, height - 0.24, half * 2., 1.33, 0.54, paint);
                b.box_(Mat::PAINT, a, x, height - 0.89, half * 2., 0.1, 0.78, dark);
                for r in -4..=4 {
                    detail(a, x + r as f64 * 1.04, height - 0.24, 0.082, 1.27, 0.64, dark);
                }
            }
            if pier {
                for side in [-1., 1.] {
                    let edge = x + side * half;
                    b.box_(Mat::STEEL, a, edge - side * if joined { 1.72 } else { 0.35 }, -1.73, 0.83, 0.34, 1.08, dark);
                    if truss && (single || terminal) {
                        b.box_(Mat::PAINT, a, edge, height / 2., 0.4, height, 0.42, paint);
                    }
                }
            }
            if k == count {
                break;
            }
            let next = &nodes[k + 1];
            let Node { d: z, p: ref q, .. } = *next;
            let u = centre(q);
            let beam_of = |xx: f64, y: f64, uu: f64, v: f64, w: f64, height: f64, col: u32, section: &Arc<Geometry>| {
                // Keep the wide flange horizontal even when the bridge runs
                // obliquely to the world axes.
                let (mut start, end) = (here.coord(xx, y), next.coord(uu, v));
                let mut axis = *end.clone().sub(start);
                let length = axis.length();
                axis.normalize();
                let across = *v3(axis.z, 0., -axis.x).normalize();
                let mut m = *Matrix4::new().make_basis(across, *Vector3::default().cross_vectors(axis, across), axis);
                let at = *start.lerp(end, 0.5);
                m.scale(v3(w, height, length + 0.032)).set_position(at.x, at.y, at.z);
                b.add(section, Mat::PAINT, &m, col);
            };
            let beam = |x: f64, y: f64, u: f64, v: f64, w: f64, h: f64, col: u32| beam_of(x, y, u, v, w, h, col, steel_section);
            // Longitudinal plate girders and floor beams support all six tracks.
            for &track in &[i, j][..if single { 1 } else { 2 }] {
                for side in [-1., 1.] {
                    let offset = side * 0.78;
                    beam(p[track] + offset, -0.87, q[track] + offset, -0.87, 0.49, 1.23, dark);
                }
            }
            // The two express decks share an edge where A and B converge.
            let shared = |s: f64| joined && s * c.dir == if i == 0 { 1. } else { -1. };
            if local {
                beam(x, -0.46, u, -0.46, 9.23, 0.34, 0x50443b);
                beam(x, -0.15, u, -0.15, 0.76, 0.23, 0x847c70);
            }
            for s in [-1., 1.] {
                if shared(s) {
                    continue;
                }
                let (left, right) = (x + s * half, u + s * half);
                beam(left, -0.64, right, -0.64, 0.31, 1.96, dark);
                beam_of(left, 0.35, right, 0.35, 0.54, 0.092, paint, trim);
                beam(left - s * 0.63, -0.13, right - s * 0.63, -0.13, 1.03, 0.16, if local { 0xb4b5b1 } else { paint });
                for level in [0.52, 0.92] {
                    beam_of(left, level, right, level, 0.064, 0.06, paint, trim);
                }
                for l in 0..3 {
                    let l = l as f64;
                    let (d, at) = (a + (z - a) * l / 3., left + (right - left) * l / 3.);
                    detail(d, at, 0.47, 0.058, 0.91, 0.058, paint);
                    detail(d, at, -0.63, 0.47, 1.87, 0.067, paint);
                }
                if !truss {
                    continue;
                }
                beam(left, height, right, height, 0.5, 0.48, paint);
                beam_of(left, height + 0.25, right, height + 0.25, 0.68, 0.06, dark, trim);
                if single {
                    let apex = b.coord((a + z) / 2., (left + right) / 2., height);
                    b.rod(Mat::PAINT, here.coord(left, 0.24), apex, 0.2, paint, 0.38);
                    b.rod(Mat::PAINT, apex, next.coord(right, 0.24), 0.2, paint, 0.38);
                } else {
                    beam(left, 0.24, right, height, 0.38, 0.41, paint);
                    beam(left, height, right, 0.24, 0.24, 0.26, paint);
                    b.box_(Mat::PAINT, a, left, height * 0.5, 0.37, height, 0.35, paint);
                    b.rod(Mat::PAINT, here.coord(left, height - 1.6), here.coord(left - s * 1.64, height), 0.115, paint, 0.26);
                }
                beam(left, height, u - s * half, height, 0.13, 0.16, dark);
                for level in [0.35, height] {
                    detail(a, left, level, 0.59, 0.95, 0.93, dark);
                    detail(a, left - s * 0.31, level, 0.075, 0.87, 1.1, paint);
                    if i == pair + if single && c.dir == -1. { 1 } else { 0 } {
                        for r in -2..=2 {
                            detail(a + r as f64 * 0.207, left - s * 0.36, level - 0.3, 0.055, 0.071, 0.071, 0x717370);
                        }
                    }
                }
            }
        }
    }
    // Hide the fittings beyond 220 m. The web moves them behind the other
    // meshes when it wraps them in a LOD.
    let mut model = b.finish();
    let fitting = |d: &Draw| matches!(&d.shape, Shape::Standard(g) if FITTINGS.iter().any(|f| Arc::ptr_eq(f, g)));
    let (near, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut model.draws).into_iter().partition(fitting);
    model.draws = rest;
    model.draws.extend(near.into_iter().map(|mut d| {
        let center = d.sphere.expect("an instanced draw has its sphere").center;
        d.range = Some(Range { center, near: 0., far: 220., hysteresis: 0.08 });
        d
    }));
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::oracle::{Value, check, course, model};
    use crate::scene::road_network::RoadMap;

    #[test]
    fn same_as_web() {
        let kit = Surfaces::open();
        check("scene/seoul-bridges", |_, input| {
            let c = &course(input);
            let bridges = spans(c).iter().map(|s| model(&seoul_bridge(Batch::new(c, &kit, ""), s.a, s.b), &kit)).collect::<Vec<_>>();
            let road = |v: &Value| {
                let r = v.nums();
                Road { x: r[0], z: r[1], u: r[2], v: r[3], width: r[4], bridge: r[5] != 0., ..Road::default() }
            };
            let cell = |v: &Value| (v[0][0].num() as i32, v[0][1].num() as i32);
            let cells = input["cells"].list();
            // A cell the map lacks has an empty list in the input.
            let known = cells.iter().filter(|v| !v[1].list().is_empty());
            let map = RoadMap::new(known.map(|v| (cell(v), v[1].list().iter().map(road).collect())));
            let mut net = RoadNetwork::new(Arc::new(map));
            metro_bridge_roads(c, &mut net);
            let row = |r: &Road| {
                let level = |x, z| metro_deck_level(c, r, x, z).into();
                Value::List(vec![[r.x, r.z, r.u, r.v, r.width, r.bridge as u8 as f64].into(), level(r.x, r.z), level(r.u, r.v)])
            };
            let roads = cells.iter().map(|v| net.cell(cell(v)).map(|id| row(&net[id])).collect::<Vec<_>>()).collect::<Vec<_>>();
            Value::object([("bridges", bridges.into()), ("roads", roads.into())])
        });
    }
}
