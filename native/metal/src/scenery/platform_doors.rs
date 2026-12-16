//! A boarding face is a chain of fixed panes and pairs of sliding leaves,
//! not a five-metre canopy grid. See station.ts and openStation.stationDoors.
use super::{
    Frame, LIT, Mesh, Route, Stop, block, bokjeong, k5_glass, k8_screens, seongsu, seonyudo, strip,
};
use crate::mesh::GLASS;
use std::ops::Range;

pub(super) const LEAF: f32 = 0.98;
const SEAL: u32 = 0x242b2e;
pub(super) const GATE: f32 = 0.68;

mod finishes;
mod special;
#[cfg(test)]
mod tests;
pub(super) use special::install as special;

pub(super) fn installed(route: &Route, stop: &Stop) -> bool {
    // Gwangmyeong's shuttle and low KTX platforms have no screen line.
    // At these five bypasses the K9X export only has the two through
    // tracks. The doors belong to the K9 local platforms, not the mains.
    // Other skipped stops still have doors (serve controls motion only).
    !matches!(
        (route.code.as_str(), stop.code.as_str()),
        ("K1G", "P144-1") | ("K9X", "912" | "916" | "924" | "928" | "931")
    )
}

pub(super) fn positions<'a>(route: &'a Route, stop: &'a Stop) -> impl Iterator<Item = f32> + 'a {
    let doors = crate::coach::door_centres(&route.code);
    (0..route.cars).flat_map(move |car| {
        let centre = car as f32 - (route.cars - 1) as f32 * 0.5;
        doors
            .iter()
            .map(move |z| stop.d + route.car_length * (centre + z / 20.))
    })
}

fn active_road(route: &Route, stop: &Stop) -> i32 {
    if seongsu::matches(route, stop) && route.code == "K2" {
        2
    } else {
        0
    }
}

pub(crate) fn leaves(m: &mut Mesh, route: &Route, stop: &Stop, opening: f32) {
    if route.code == "K2" && stop.code == "209" {
        super::hanyang::leaves(m, route, stop, opening);
        return;
    }
    if special::leaves(m, route, stop, opening) {
        return;
    }
    let centre = route.sample(stop.d);
    let side = if seongsu::matches(route, stop) {
        if active_road(route, stop) == 2 {
            -centre.side
        } else {
            centre.side
        }
    } else {
        super::platform_side(centre, stop)
    };
    let floor = if route.car_length < 17. { 1.03 } else { 1.13 };
    let band = k8_screens::materials(&route.code, &stop.code)
        .1
        .unwrap_or(0x93b2b2);
    let guui = route.code == "K2" && stop.code == "213";
    for d in positions(route, stop) {
        let mut f = route.sample(d);
        f.p = f.at(side * 1.77, 0., 0.);
        for sign in [-1., 1.] {
            if !finishes::leaf(m, route, stop, f, side, floor, sign, opening * LEAF) {
                leaf(m, f, side, floor, sign, opening * LEAF, band, guui);
            }
        }
    }
}

pub(super) fn run(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    road: i32,
    side: f32,
    floor: f32,
    bays: Range<i32>,
    edge: impl Fn(Frame) -> f32,
) {
    let key = (route.code.as_str(), stop.code.as_str());
    let (glass, band) = k8_screens::materials(key.0, key.1);
    // Commons: Seoul-metro-213-Guui-station-platform-20181122-094816.jpg
    // Dark frames under a white casing, red/yellow bands on the moving pair.
    let guui = key == ("K2", "213");
    let casing = if guui || key == ("K7", "728") {
        0xeeeeec
    } else {
        0xc4c8c8
    };
    let metal = if guui { 0x454850 } else { casing };
    let moving = stop.serve && road == active_road(route, stop);
    // Sample both ends independently: on the opposite road the offset
    // changes through flares, even when the player's track is straight.
    let frame = |d| {
        let f = seongsu::outer(route, d);
        Frame {
            p: f.at(edge(f) + side * 0.16, 0., 0.),
            ..f
        }
    };
    if finishes::run(m, route, stop, side, floor, bays.clone(), &frame, moving) {
        return;
    }
    let fixed = |m: &mut Mesh, lo: f32, hi: f32| {
        let a = frame(lo);
        let b = frame(hi);
        match key {
            ("K8", "820") => bokjeong::screen_wall(m, a, b, 0.),
            ("K9", "912") => seonyudo::screens(m, a, b, 0., side, floor),
            _ => {
                strip(m, a, b, 0., 0., floor, floor, 0., 0.19, 0x959e9e);
                strip(m, a, b, 0., 0., floor + 0.19, floor + 0.19, 0., 0.04, SEAL);
                if matches!(key, ("K5" | "K5M", "547" | "558")) {
                    strip(
                        m,
                        a,
                        b,
                        0.,
                        0.,
                        floor + 0.23,
                        floor + 0.23,
                        0.,
                        0.15,
                        casing,
                    );
                    k5_glass::glazing(m, key.1, a, b, 0.);
                } else {
                    let sill = floor + 0.23;
                    strip(
                        m,
                        a,
                        b,
                        0.,
                        0.,
                        sill,
                        sill,
                        0.,
                        3.45 - sill,
                        glass.unwrap_or(GLASS | 0xabc9c6),
                    );
                    let n = ((hi - lo) / 1.68).ceil() as i32;
                    for i in 1..n {
                        let f = frame(lo + (hi - lo) * i as f32 / n as f32);
                        block(
                            m,
                            f,
                            [0., (3.45 + floor) / 2., 0.],
                            [0.096, 3.45 - floor, 0.075],
                            metal,
                        );
                    }
                }
                for x in [-0.014, 0.014] {
                    strip(
                        m,
                        a,
                        b,
                        x,
                        x,
                        2.29,
                        2.29,
                        0.,
                        if guui { 0.11 } else { 0.045 },
                        band.unwrap_or(if guui { 0x777e90 } else { 0x64817d }),
                    );
                }
            }
        }
    };
    // Keep a solid header above the openings, including its underside and
    // the rail-facing maintenance cover. The service gates occupy the ends.
    for i in bays.clone() {
        let a = frame(i as f32 * 5.);
        let b = frame((i + 1) as f32 * 5.);
        for x in [-0.10, 0.10] {
            let header = |m: &mut Mesh, y, h, color| strip(m, a, b, x, x, y, y, 0., h, color);
            match key {
                // Jonggak's passenger-side finish replaces the shared casing;
                // a second skin inside the header would be hidden by it.
                ("K1" | "K1S" | "K1D", "131") if x * side > 0. => {
                    header(m, 3.45, 0.035, 0x414449);
                    header(m, 3.485, 0.065, 0xf7f8fa);
                    header(m, 3.55, 0.028, 0x243d77);
                    header(m, 3.578, 0.322, 0xf7f8fa);
                }
                ("K8", "820") => {
                    header(m, 3.45, 0.08, 0xa7adae);
                    header(m, 3.53, 0.32, 0x434b51);
                    header(m, 3.85, 0.05, 0xa7adae);
                }
                ("K9", "912") => {
                    header(m, 3.45, 0.12, 0x53585c);
                    header(m, 3.57, 0.33, 0x858589);
                    for y in [3.47, 3.51, 3.55] {
                        strip(m, a, b, x * 1.06, x * 1.06, y, y, 0., 0.014, 0xc4c8cb);
                    }
                }
                _ => {
                    header(m, 3.45, 0.45, casing);
                    strip(
                        m,
                        a,
                        b,
                        x * 1.06,
                        x * 1.06,
                        3.79,
                        3.79,
                        0.,
                        0.062,
                        route.color,
                    );
                }
            }
        }
        for y in [3.45, 3.9] {
            strip(m, a, b, -0.10, -0.10, y, y, 0.20, 0., 0x697275);
        }
    }
    for (d, inward) in [(bays.start, 1.), (bays.end, -1.)] {
        let f = frame(d as f32 * 5.);
        // Cap the header and close the space below the service-gate window.
        block(m, f, [0., 3.675, 0.], [0.21, 0.45, 0.04], casing);
        block(
            m,
            f,
            [0., (floor + 1.49) * 0.5, inward * GATE * 0.5],
            [0.12, 1.49 - floor, GATE],
            metal,
        );
        block(
            m,
            f,
            [0., 3.46, inward * GATE * 0.5],
            [0.12, 0.08, GATE],
            SEAL,
        );
    }
    let mut cursor = bays.start as f32 * 5. + GATE;
    for d in positions(route, stop) {
        fixed(m, cursor, d - LEAF);
        cursor = d + LEAF;
        let f = frame(d);
        for sign in [-1., 1.] {
            block(
                m,
                f,
                [0., (3.45 + floor) * 0.5, sign * (LEAF + 0.04)],
                [0.106, 3.45 - floor, 0.08],
                metal,
            );
            block(
                m,
                f,
                [sign * 0.11, 3.62, 0.],
                [0.024, 0.082, 0.26],
                LIT | 0xf5ae32,
            );
            if !moving {
                leaf(m, f, side, floor, sign, 0., band.unwrap_or(0x93b2b2), guui);
            }
        }
    }
    fixed(m, cursor, bays.end as f32 * 5. - GATE);
}

pub(super) fn leaf(
    m: &mut Mesh,
    f: Frame,
    side: f32,
    floor: f32,
    sign: f32,
    slide: f32,
    band: u32,
    guui: bool,
) {
    let x = side * 0.082;
    let z = |offset: f32| sign * (slide + offset);
    let mid = z(LEAF * 0.5);
    let h = 3.45 - floor;
    for edge in [0.031, LEAF - 0.031] {
        block(m, f, [x, floor + h * 0.5, z(edge)], [0.05, h, 0.062], SEAL);
    }
    for (bottom, height, color) in [
        (0., 0.15, 0xa9afb0),
        (0.15, 0.05, SEAL),
        (h - 0.07, 0.07, SEAL),
        (
            if guui { 0.98 } else { 1.16 },
            0.045,
            if guui { 0xd93232 } else { band },
        ),
    ] {
        block(
            m,
            f,
            [x, floor + bottom + height * 0.5, mid],
            [0.044, height, LEAF - 0.124],
            color,
        );
    }
    if guui {
        block(m, f, [x, floor + 1., mid], [0.054, 0.043, 0.39], 0xffcf43);
    }
    let p = |offset, y| f.at(x, floor + y, z(offset));
    m.quad(
        p(0.062, 0.2),
        p(LEAF - 0.062, 0.2),
        p(LEAF - 0.062, h - 0.07),
        p(0.062, h - 0.07),
        GLASS | 0x99b9c3,
    );
}
