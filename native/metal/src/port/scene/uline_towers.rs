//! `src/scene/uline-towers.ts`.
use super::geometry::Batch;
use super::verge::verge_land;
use crate::js;
use crate::material::Mat;

/// Office blocks of black glass between pale piers on the right just after
/// Uijeongbu City Hall, towards the U Line stop at Uijeongbu (front views
/// 54907-54910 and BxtZRlTuhHQ 1095 s). The map has nothing here. Distances
/// from City Hall, widths and heights are read from the pictures by eye.
struct Tower {
    from: f64,
    to: f64,
    offset: f64,
    deep: f64,
    top: f64,
    bays: f64,
    crown: Option<f64>,
}
const TOWERS: [Tower; 2] = [
    Tower { from: 204., to: 244., offset: 17., deep: 24., top: 14., bays: 5., crown: Some(25.) },
    Tower { from: 256., to: 286., offset: 18.5, deep: 20., top: 12.5, bays: 4., crown: None },
];
const STONE: u32 = 0xc9c7bf;
const GLASS: u32 = 0x1d262c;

pub fn uline_towers(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    if !c.line.code.starts_with("Kj") {
        return;
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.name == "의정부시청") else { return };
    let way = -c.dir;
    let land = verge_land(c);
    let land = land.as_deref();
    for t in &TOWERS {
        let mid = (t.from + t.to) / 2.;
        let d = st.d + way * mid;
        // Each block belongs to the section that holds its middle.
        if d < a || d >= z {
            continue;
        }
        let right = way * c.layout_sign(d);
        let x = |v: f64| right * (t.offset + v);
        let long = t.to - t.from;
        let p = b.coord(d, x(t.deep / 2.), 0.);
        if land.is_some_and(|l| {
            l.street.as_ref().is_some_and(|on| on(p.x, p.z)) || l.roof_at.as_ref().is_some_and(|at| at(p.x, p.z) > f64::NEG_INFINITY)
        }) {
            continue;
        }
        let base = land.and_then(|l| l.ground.as_ref()).map_or(p.y - 9., |at| at(p.x, p.z)) - p.y - 0.6;
        let box_ = |key: Mat, u: f64, v: f64, lo: f64, hi: f64, along: f64, deep: f64, color: u32| {
            b.box_(key, d + way * u, x(v), (lo + hi) / 2., deep, hi - lo, along, color);
        };
        box_(Mat::PAINT, 0., t.deep / 2., base + 4., t.top - 1.6, long - 0.8, t.deep - 0.8, GLASS);
        box_(Mat::BASE, 0., t.deep / 2., base, base + 4., long, t.deep, 0x8f8d86);
        box_(Mat::BASE, 0., t.deep / 2., t.top - 1.6, t.top, long + 0.4, t.deep + 0.4, STONE);
        for i in js::range_to(0., t.bays) {
            let u = (i / t.bays - 0.5) * (long - 1.);
            for v in [0.1, t.deep - 0.1] {
                box_(Mat::BASE, u, v, base, t.top - 1.6, 1., 0.9, STONE);
            }
        }
        for e in [-1., 1.] {
            for v in [0.33, 0.66] {
                box_(Mat::BASE, e * (long / 2. - 0.1), t.deep * v, base, t.top - 1.6, 0.9, 1., STONE);
            }
        }
        // Floor lines behind the glass read as thin dark bands.
        for y in js::upto(base + 7.6, t.top - 2.4, 3.6) {
            box_(Mat::STEEL, 0., t.deep / 2., y - 0.12, y + 0.12, long - 0.7, t.deep - 0.7, 0x39454c);
        }
        if let Some(crown) = t.crown {
            box_(Mat::BASE, long * 0.12, t.deep * 0.55, t.top, crown, long * 0.55, t.deep * 0.62, 0xb8b7b0);
            for y in js::upto(t.top + 1.6, crown - 1., 3.) {
                box_(Mat::PAINT, long * 0.12, t.deep * 0.55, y, y + 1.5, long * 0.55 + 0.1, t.deep * 0.62 + 0.1, 0x33434c);
            }
        }
    }
}
