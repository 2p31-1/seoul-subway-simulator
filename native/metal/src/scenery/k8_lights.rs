//! Jangja Lake Park: https://commons.wikimedia.org/wiki/File:Jangja_Lake_Park_station_platform.jpg
use super::{Frame, LIT, Mesh, Route, Stop};

pub(super) fn matches(route: &Route, stop: &Stop) -> bool {
    route.code == "K8" && stop.code == "808"
}

pub(super) fn bay(m: &mut Mesh, a: Frame, edge: f32, side: f32, deck: f32, roof: f32) {
    // Quarter points of the 5 m bay keep both rows clear of the transverse
    // beams and sign hangers at bay boundaries.
    for x in [edge + side * deck * 0.25, edge + side * deck * 0.75] {
        for z in [1.25, 3.75] {
            let square = |r: f32, drop: f32| {
                [(-r, -r), (-r, r), (r, r), (r, -r)]
                    .map(|(dx, dz)| a.at(x + dx, roof - drop, z + dz))
            };
            // Recess the diffuser inside a shallow bevel without cutting
            // holes in the shared ceiling.
            let top = square(0.44, 0.);
            let lip = square(0.44, 0.12);
            let lens = square(0.34, 0.05);
            for i in 0..4 {
                let j = (i + 1) % 4;
                m.quad(top[i], top[j], lip[j], lip[i], 0x797974);
                m.quad(lip[i], lip[j], lens[j], lens[i], 0xc5c6c0);
            }
            m.quad(lens[0], lens[1], lens[2], lens[3], LIT | 0xf3f9ed);
        }
    }
}
