//! `src/scene/rigid-ocs.ts`.
use super::catenary_types::{k_line, number};
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use crate::course::Course;
use crate::js;
use crate::geom::{Geometry, LatheGeometry, v2};
use crate::material::Mat;
use std::sync::{Arc, LazyLock};

// MOLIT/KORAIL 01:26–01:44. The short open cutting at Sari keeps the rigid
// conductor from portal to portal. Outer steel masts give way to centre tees.
// https://www.youtube.com/watch?v=9Ea7jFvnkZQ&t=86s
// Songdo–Yeonsu tunnel (ordinary overhead on the open approaches) and the
// extension from Songdo towards Incheon, LS Cable report p.30.
// https://www.youtube.com/watch?v=pJRXAFrvnYg&t=80s
// https://www.lscns.co.kr/upload/download/LS_2015_reports_korean.pdf#page=30
// AREX R-bar reference, table 3. The two terminal halls use their roof beams.
// https://koreascience.kr/article/JAKO201505042695668.pdf#page=3
// Portal positions follow the simulated alignment. Pitch and sizes are estimates.
#[derive(Clone, Copy)]
struct Section {
    start: f64,
    end: f64,
    station: usize,
}
struct Sections(Vec<Section>);
fn sections(c: &Course) -> Sections {
    let mut result = vec![];
    let zones = &c.track.zones;
    let portals: Vec<(f64, bool)> =
        (1..zones.len()).filter(|&i| zones[i][1] != zones[i - 1][1]).map(|i| (zones[i][0], zones[i][1] == 1.)).collect();
    for (station, st) in c.stations.iter().enumerate() {
        let (d, half) = (st.d, st.half);
        let code = st.stop.code.as_str();
        let before: Vec<_> = portals.iter().copied().filter(|p| p.0 < d).collect();
        let after: Vec<_> = portals.iter().copied().filter(|p| p.0 > d).collect();
        if c.line.code == "Ke" {
            if code == "A10" || code == "A11" {
                result.push(Section { start: d - half, end: d + half, station });
            }
        } else if code == "K250" {
            // Include only the two adjoining tunnels and the daylight section
            // between them, regardless of the train's direction or stopping pattern.
            if let (Some(&(start, true)), Some(&(end, false))) = (before.iter().nth_back(1), after.get(1)) {
                result.push(Section { start, end, station });
            }
        } else if code == "K267" {
            // Incheon is the terminal. In reverse, the very first zone is
            // underground, so it has no preceding aboveground portal.
            if let Some(&(end, false)) = before.last() {
                let start = before.iter().nth_back(1).map_or(f64::NEG_INFINITY, |p| p.0);
                result.push(Section { start, end, station });
            }
            if let Some(&(start, true)) = after.first() {
                let end = after.get(1).map_or(f64::INFINITY, |p| p.0);
                result.push(Section { start, end, station });
            }
        }
    }
    Sections(result)
}
fn section_at(c: &Course, d: f64) -> Option<Section> {
    if c.line.code != "Kd" && c.line.code != "Ke" {
        return None;
    }
    c.memo.get(|| sections(c)).0.iter().find(|r| d >= r.start && d < r.end).copied()
}
pub fn rigid_section(c: &Course, d: f64) -> bool {
    // Use the exact zone boundary used by the track mesh at Gwanggyo.
    if c.line.code == "Kg" {
        let zones = &c.track.zones;
        return zones.iter().rfind(|z| z[0] <= d).unwrap_or(&zones[0])[1] == 1.;
    }
    section_at(c, d).is_some()
}

const ZINC: u32 = 0xb5bcbf;
const SHADOW: u32 = 0x656e73;
const ALUMINIUM: u32 = 0xc3c5c2;
// SR 도시철도 시스템 일반, figs. 7-12 and 7-24: 12 m bars and independent
// 10 m bracket spacing. The transverse insulator and steel drop are based
// on the cab view at 01:25. Cross-section and mounting dimensions estimated.
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=192
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=205
// https://www.youtube.com/watch?v=K0zVF_Sr4Hk&t=85s
static LONG_ROD: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let mut points = vec![];
    for i in 0..13 {
        let y = (i as f64 - 6.5) / 13.;
        points.extend([v2(0.043, y), v2(0.088, y + 0.025)]);
    }
    points.push(v2(0.043, 0.5));
    Arc::new(LatheGeometry(&points, &[7.]).bound())
});

type Axis<'a> = &'a dyn Fn(f64) -> f64;
type Ceiling<'a> = &'a dyn Fn(f64, f64) -> f64;

/// Both conductors follow the banked axis of their own running road.
fn conductor(b: &Batch, a: f64, z: f64, axis: Axis, color: u32, points: &[ProfilePoint]) {
    b.sweep_with(Mat::STEEL, a, z, points, color, 1., 2., Sweep { shift: Some(axis), banked: true, ..Default::default() });
}
fn r_bar(b: &Batch, a: f64, z: f64, axis: Axis, roof: f64, ceiling: Option<Ceiling>) {
    let c = b.course.clone();
    let h = c.line.train.wire;
    // Copper in the two jaws of the extruded lower flange. Sweep about the
    // same banked axis as the pantograph, separately for each running road.
    conductor(b, a, z, axis, 0xbe8256, &[P(-0.011, h + 0.021), P(0., h), P(0.011, h + 0.021)]);
    conductor(b, a, z, axis, ALUMINIUM, &[
        P(-0.009, h + 0.014), P3(-0.028, h + 0.034, 0.6), P(-0.048, h + 0.031), P(-0.048, h + 0.045),
        P3(-0.026, h + 0.045, 0.55), P3(-0.026, h + 0.127, 0.66), P(-0.051, h + 0.127), P(-0.051, h + 0.137),
        P(0.051, h + 0.137), P(0.051, h + 0.127), P3(0.026, h + 0.127, 0.66), P3(0.026, h + 0.045, 0.55),
        P(0.048, h + 0.045), P(0.048, h + 0.031), P3(0.028, h + 0.034, 0.6), P(0.009, h + 0.014)
    ]);
    // Offset the joint grid by one metre so a clamp never shares a joint.
    let mut d = 1. + 12. * js::ceil((a - 1.) / 12.);
    while d < z {
        let roll = b.frame(d).roll * c.layout_sign(d);
        let (x, y) = (axis(d) - (h + 0.083) * js::sin(roll), (h + 0.083) * js::cos(roll));
        b.box_r(Mat::BASE, d, x, y, 0.091, 0.076, 0.51, SHADOW, 0., 0., roll);
        for offset in [-0.16, 0.16] {
            b.box_r(Mat::BASE, d + offset, x, y, 0.116, 0.043, 0.037, ZINC, 0., 0., roll);
        }
        d += 12.;
    }
    let mut d = 10. * js::ceil(a / 10.);
    while d < z {
        let track = axis(d);
        let side = if track > 0. { 1. } else { -1. };
        let roll = b.frame(d).roll * c.layout_sign(d);
        let (x, y) = (track - (h + 0.142) * js::sin(roll), (h + 0.142) * js::cos(roll));
        let (post, arm) = (x + side * 1.34, y + 0.109);
        let station = c.nearest(d);
        let top = match ceiling {
            Some(ceiling) => ceiling(d, post),
            None => roof + if js::abs(station.d - d) <= station.half { 0.39 } else { -0.015 },
        };
        // Roof plate, flanges and web of the H-shaped drop support.
        b.box_(Mat::BASE, d, post, top - 0.041, 0.43, 0.119, 0.34, ZINC);
        for f in [-1., 1.] {
            b.box_(Mat::BASE, d, post + f * 0.077, (top + arm - 0.13) / 2., 0.025, top - arm + 0.13, 0.15, ZINC);
        }
        b.box_(Mat::BASE, d, post, (top + arm - 0.13) / 2., 0.149, top - arm + 0.13, 0.033, SHADOW);
        b.box_(Mat::BASE, d, x + side * 1.194, arm, 0.195, 0.192, 0.185, SHADOW);
        b.place_r(&LONG_ROD, Mat::BASE, d, x + side * 0.851, arm, 1., 0.57, 1., 0x443e36, 0., 0., js::PI / 2.);
        b.box_(Mat::BASE, d, x + side * 0.54, arm, 0.121, 0.185, 0.178, ZINC);
        b.box_(Mat::BASE, d, x + side * 0.142, arm, 0.723, 0.072, 0.12, ZINC);
        b.box_(Mat::BASE, d, x, y + 0.043, 0.104, 0.1, 0.131, SHADOW);
        b.box_r(Mat::BASE, d, x, y, 0.168, 0.049, 0.202, ALUMINIUM, 0., 0., roll);
        d += 10.;
    }
}

/// Shared tunnel model. The T-bar's web locks the copper into the top
/// flange, which in turn is fastened to the tunnel through an insulator.
/// SR figs. 7-11–12 and §7.2.3.2.2 give a 5 m support spacing for T-bars.
/// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=191
/// Retain the schematic 7.5 m pitch for unverified external corridors.
pub fn tunnel_ocs(b: &Batch, a: f64, z: f64, axis: Axis, roof: f64, ceiling: Ceiling) {
    let c = b.course.clone();
    let (h, code) = (c.line.train.wire, c.line.code.as_str());
    let id = number(&c.nearest((a + z) / 2.).stop.code);
    if code == "Kd" || code == "K4" && id >= 435. && id <= 442. {
        r_bar(b, a, z, axis, roof, Some(ceiling));
        return;
    }
    let metro =
        k_line(code, "2356789a") || code.starts_with("K1") && id >= 124. && id <= 133. || code == "K4" && id < 435.;
    let pitch = if metro { 5. } else { 7.5 };
    conductor(b, a, z, axis, 0x99684e, &[P(-0.014, h + 0.023), P(0., h), P(0.014, h + 0.023)]);
    conductor(b, a, z, axis, 0x939898, &[
        P(-0.025, h + 0.017), P(-0.025, h + 0.041), P(-0.011, h + 0.041), P(-0.011, h + 0.105),
        P(-0.061, h + 0.105), P(-0.061, h + 0.128), P(0.061, h + 0.128), P(0.061, h + 0.105), P(0.011, h + 0.105),
        P(0.011, h + 0.041), P(0.025, h + 0.041), P(0.025, h + 0.017), P(-0.025, h + 0.017)
    ]);
    let mut i = js::ceil((a - 0.23) / pitch);
    while i * pitch + 0.23 < z {
        let d = i * pitch + 0.23;
        let roll = b.frame(d).roll * c.layout_sign(d);
        let (x, y) = (axis(d) - (h + 0.141) * js::sin(roll), (h + 0.141) * js::cos(roll));
        let top = ceiling(d, x);
        b.box_r(Mat::STEEL, d, x, y, 0.23, 0.055, 0.126, ZINC, 0., 0., roll);
        b.pole(Mat::BASE, d, x, y + 0.116, 0.07, 0.201, 0x968c6e);
        b.pole(Mat::BASE, d, x, y + 0.075, 0.131, 0.041, 0xc5bdaa);
        b.box_(Mat::STEEL, d, x, (top + y + 0.1) / 2., 0.061, top - y - 0.21, 0.079, SHADOW);
        b.box_(Mat::STEEL, d, x, top - 0.05, 1.24, 0.132, 0.13, 0x89908f);
        i += 1.;
    }
}

fn mast(b: &Batch, d: f64, x: f64, top: f64) {
    b.pole(Mat::CEMENT, d, x, -0.21, 0.29, 0.82, 0xa9a69e);
    b.pole(Mat::BASE, d, x, 0.242, 0.234, 0.093, SHADOW);
    b.pole(Mat::BASE, d, x, (top + 0.52) / 2., 0.122, top - 0.04, ZINC);
    for y in [top - 0.08, top + 0.08] {
        b.pole(Mat::BASE, d, x, y, 0.147, 0.054, SHADOW);
    }
    b.pole(Mat::BASE, d, x, top + 0.25, 0.132, 0.04, SHADOW);
}
fn bracket(b: &Batch, d: f64, post: f64, x: f64, h: f64) {
    let sign = js::sign(post - x);
    let (arm, top) = (x + sign * 0.81, h + 0.68);
    b.box_(Mat::BASE, d, (arm + post) / 2., top, js::abs(arm - post) + 0.13, 0.112, 0.103, ZINC);
    b.box_(Mat::BASE, d, arm, h + 0.482, 0.083, 0.41, 0.094, ZINC);
    b.box_(Mat::BASE, d, arm + sign * 0.155, top - 0.079, 0.405, 0.079, 0.128, SHADOW);
    b.box_(Mat::BASE, d, x + sign * 0.38, h + 0.283, 0.927, 0.057, 0.073, ALUMINIUM);
    for i in 0..5 {
        b.box_(Mat::BASE, d, x + sign * (0.3 + 0.071 * i as f64), h + 0.283, 0.044, 0.141, 0.137, 0x373b40);
    }
    b.box_(Mat::BASE, d, x, h + 0.217, 0.079, 0.174, 0.1, SHADOW);
}

pub fn rigid_ocs(b: &Batch, a: f64, z: f64, axis: Axis, roof: f64) -> bool {
    let c = b.course.clone();
    let mid = (a + z) / 2.;
    if c.line.code == "Kg" {
        if !rigid_section(&c, mid) {
            return false;
        }
        r_bar(b, a, z, axis, roof, None);
        return true;
    }
    let Some(section) = section_at(&c, mid) else { return false };
    let station = &c.stations[section.station];
    let h = c.line.train.wire;
    let airport = c.line.code == "Ke";
    let outside = !airport && !c.tunnel(mid);
    // Contact shoe at the pantograph height, clamped in the split foot of the bar.
    conductor(b, a, z, axis, 0x966344, &[P(-0.013, h + 0.023), P(0., h), P(0.013, h + 0.023)]);
    conductor(b, a, z, axis, ALUMINIUM, &[
        P(-0.036, h + 0.018), P(-0.048, h + 0.109), P(-0.059, h + 0.109), P(-0.059, h + 0.139),
        P(0.059, h + 0.139), P(0.059, h + 0.109), P(0.048, h + 0.109), P(0.036, h + 0.018), P(-0.036, h + 0.018)
    ]);

    // A fixed grid around the station keeps clips unique across streamed cells.
    let pitch = 10.;
    let mut i = js::ceil((a - station.d) / pitch);
    while station.d + i * pitch < z {
        let d = station.d + i * pitch;
        i += 1.;
        let x = axis(d);
        let roll = b.frame(d).roll * c.layout_sign(d);
        let (q, y) = (x - h * js::sin(roll), h * js::cos(roll));
        b.box_r(Mat::BASE, d, q - 0.141 * js::sin(roll), y + 0.141 * js::cos(roll), 0.188, 0.069, 0.21, SHADOW, 0., 0., roll);
        if outside {
            if js::abs(d - station.d) <= station.half {
                // One centre post shared by both tracks, emitted on the outer pass.
                if x == 0. {
                    continue;
                }
                mast(b, d, x / 2., y + 0.68);
                bracket(b, d, x / 2., q, y);
                bracket(b, d, x / 2., q - x, y);
            } else {
                let post = x + if x == 0. { -2.69 } else { 2.69 };
                mast(b, d, post, y + 0.68);
                bracket(b, d, post, q, y);
            }
        } else {
            let top = if airport { 6.4 } else { roof };
            b.box_(Mat::BASE, d, q, top - 0.053, if airport { 0.64 } else { 1.48 }, 0.117, 0.205, ZINC);
            b.box_(Mat::BASE, d, q, (top + y + 0.1) / 2., 0.087, top - y - 0.27, 0.091, SHADOW);
            b.pole(Mat::BASE, d, q, y + 0.324, 0.066, 0.349, 0x6c6254);
            for j in 0..4 {
                b.pole(Mat::BASE, d, q, y + 0.218 + j as f64 * 0.075, 0.112, 0.032, 0xb8aea0);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::oracle::{Value, check, course, model};

    #[test]
    fn same_as_web() {
        let kit = Surfaces::open();
        check("scene/rigid-ocs", |_, input| {
            let c = &course(input);
            let gap = |d: f64| 4.3 + 0.002 * (d % 97.);
            let (tunnel, rigid) = (Batch::new(c, &kit, ""), Batch::new(c, &kit, ""));
            for row in input["tunnels"].list() {
                let [a, z] = [row[0].num(), row[1].num()];
                tunnel_ocs(&tunnel, a, z, &gap, 5.86, &|d, x| 6. + 0.01 * x + 0.0001 * (d % 50.));
            }
            let mut made = vec![];
            for row in input["sections"].list() {
                let [a, z] = [row[0].num(), row[1].num()];
                made.push(rigid_ocs(&rigid, a, z, &|_| 0., 5.86));
                rigid_ocs(&rigid, a, z, &gap, 5.86);
            }
            Value::object([
                ("tunnel", model(&tunnel.finish(), &kit)),
                ("rigid", model(&rigid.finish(), &kit)),
                ("made", made.into()),
            ])
        });
    }
}
