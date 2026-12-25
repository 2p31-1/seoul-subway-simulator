//! Name boards of Uncheon. They stand by the rear railing, a navy sheet let
//! into a dark grey slab, instead of hanging from the canopy (#19318).
//!
//! The slab measures about 2.3 × 1.05 m against an eye 1.6 m above the floor,
//! an estimate. The photograph shows the one beyond an end of the brick
//! building. That there is one beyond the other end too is a guess.
use crate::canvas::{Outline, Pen, hex};
use crate::js;
use crate::lines::Stop;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::sign_readings::reading;
use crate::scene::signs::Signs;
use crate::scene::station_plaques::{Panel, WHITE, spread, text};
use crate::scene::wayside::cross_section;

const HIGH: f64 = 2.3;
const WIDE: f64 = 1.05;
const THICK: f64 = 0.16;
/// From the middle of the building to the slab, clear of its 18 m of brick.
const BEYOND: f64 = 19.4;

pub fn panel(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let first = |stop: &Stop| reading(&stop.name).split(' ').next().unwrap_or_default().to_string();
        p.set_fill_style(hex(0x1d2a6b));
        p.fill_rect(0., 0., 704., 1024.);
        text(p, &spread(&stop.name, "  "), 332., 268., 178., 400., WHITE, 700, true);
        text(p, &stop.en, 332., 434., 88., 340., WHITE, 500, true);
        text(p, &first(&stop), 332., 536., 64., 200., WHITE, 500, true);
        for (stop, o) in [(prev, -side), (next, side)] {
            let Some(stop) = stop else { continue };
            let x = 346. + o * 200.;
            text(p, &stop.name, x, 692., 78., 210., WHITE, 700, true);
            text(p, &stop.en, x, 762., 42., 190., WHITE, 500, true);
            text(p, &first(stop), x, 810., 30., 120., WHITE, 500, true);
        }
        // Trains leave both ways from the one road, so both ends have a barb.
        p.save();
        p.translate(346., 896.);
        p.set_fill_style(hex(0xf2a900));
        p.fill_path(&Outline::svg("M-284 14L-222 -44H-188L-226 -14H284L222 44H188L226 14Z"));
        p.restore();
    };
    Panel::new(0.97, 1.41, 704., 1024., paint)
}

/// `rear` is the outer edge of the platform and `s` points away from the track.
pub fn stand(b: &Batch, labels: &Signs, st_side: f64, [a, z]: [f64; 2], rear: f64, s: f64, f: f64) {
    let Some(sheet) = &labels.plaque else { return };
    let at = cross_section(&b.course, -18392.8, -34849.2, (a + z) / 2.).0;
    let x = rear - s * 0.44;
    for o in [-1., 1.] {
        let d = at + o * BEYOND;
        if d < a + 1. || d > z - 1. {
            continue;
        }
        b.box_(Mat::STEEL, d, x, f + 0.012, THICK + 0.12, 0.024, WIDE + 0.1, 0x3a3230);
        b.box_(Mat::PAINT, d, x, f + HIGH / 2., THICK, HIGH, WIDE - THICK, 0x333d48);
        for k in [-1., 1.] {
            b.pole(Mat::PAINT, d + k * (WIDE - THICK) / 2., x, f + HIGH / 2., THICK / 2., HIGH, 0x333d48);
        }
        let y = f + HIGH - 0.03 - sheet.height / 2.;
        b.face(labels.name_for(s != st_side), d, x - s * (THICK / 2. + 0.006), y, sheet.width, sheet.height, -s * js::PI / 2., 0xffffff, 0.);
    }
}
