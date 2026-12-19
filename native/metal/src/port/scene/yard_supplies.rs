//! src/scene/yard-supplies.ts
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::ballast::concrete_tie;
use crate::scene::catenary::{ORIGIN, SPAN};
use crate::scene::geometry::{Batch, Random, random, tint};
use crate::scene::han::{han_layout, han_siding, on_han};
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::verge::grass_clump;
use std::sync::{Arc, LazyLock};

// PC ties and rail profiles follow the running track and the KR gallery
// https://www.kr.or.kr/sub/info.do?m=05040301 . The patches of low growth
// between the approaches are visible in vVKWyFbRGKY around 3820 s.
// The temporary stockpile locations, sizes and tie counts are estimates.
const GRADE: f64 = -0.52; // shared fill in parallel_tracks
#[derive(Clone, Copy, PartialEq)]
enum Stock {
    Ties,
    Rails,
    Scrub,
}
const SITES: [(f64, f64, Stock); 21] = {
    use Stock::*;
    [
        (-593., 1., Scrub),
        (-569., -1., Scrub),
        (-536., -1., Ties),
        (-519., 1., Rails),
        (-494., -1., Scrub),
        (-472., 1., Scrub),
        (-453., 1., Scrub),
        (-447., -1., Rails),
        (-425., 1., Ties),
        (-414., 1., Scrub),
        (-405., -1., Scrub),
        (-381., 1., Scrub),
        (-355., -1., Scrub),
        (-329., 1., Scrub),
        (-271., -1., Scrub),
        (-266., 1., Scrub),
        (-243., -1., Ties),
        (-236., 1., Scrub),
        (-218., 1., Rails),
        (-192., -1., Scrub),
        (-169., 1., Scrub),
    ]
};

fn sleepers(b: &Batch, d: f64, x: f64, seed: &Random) {
    let layers = if seed.next() < 0.45 { 3 } else { 4 };
    let pitch = b.frame(d).pitch;
    for i in 0..layers {
        let y = GRADE + i as f64 * 0.244;
        // Spacers bear on the thicker shoulders, leaving the recessed
        // centre and the two darker rail seats visible between layers.
        for side in [-1., 1.] {
            b.box_r(Mat::BASE, d, x + side * 0.87, y + 0.032, 0.105, 0.064, 1.93, 0x65503b, 0., pitch, 0.);
        }
        for j in (-3..=3).map(f64::from) {
            let u = d + j * 0.269;
            let tx = x + (seed.next() - 0.5) * 0.065;
            let shade = tint(0xc5bfb3, 0.78 + seed.next() * 0.22);
            b.place_r(concrete_tie(), Mat::SLEEPER, u, tx, y + 0.154, 2.47, 0.18, 0.26, shade, 0., pitch, 0.);
            if i == layers - 1 {
                for side in [-1., 1.] {
                    b.box_r(Mat::RUBBER, u, tx + side * 0.751, y + 0.25, 0.28, 0.012, 0.173, 0x453e36, 0., pitch, 0.);
                }
            }
        }
    }
    // A pair of dark packing bands around the load.
    for side in [-1., 1.] {
        let tx = x + side * 0.95;
        let top = layers as f64 * 0.244;
        b.box_r(Mat::STEEL, d, tx, GRADE + top + 0.006, 0.034, 0.011, 1.933, 0x52473b, 0., pitch, 0.);
        for end in [-1., 1.] {
            b.box_(Mat::STEEL, d + end * 0.966, tx, GRADE + top / 2., 0.034, top, 0.012, 0x52473b);
        }
    }
}

// The spare rails lie in short, straight lengths. Model the web, head
// and foot so the exposed ends do not read as flat brown planks.
static SPARE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let section = Shape::from_points(
        &[
            (-0.075, 0.),
            (0.075, 0.),
            (0.075, 0.013),
            (0.01, 0.031),
            (0.01, 0.13),
            (0.035, 0.138),
            (0.035, 0.172),
            (-0.035, 0.172),
            (-0.035, 0.138),
            (-0.01, 0.13),
            (-0.01, 0.031),
            (-0.075, 0.013),
        ]
        .map(|(x, y)| v2(x, y)),
    );
    let bar = ExtrudeGeometry(&section, Extrude { depth: 1., bevel_enabled: false, ..Extrude::default() });
    Arc::new(bar.translate(0., 0., -0.5).bound())
});
fn rails(b: &Batch, d: f64, x: f64, seed: &Random) {
    let pitch = b.frame(d).pitch;
    for i in 0..2 {
        let y = GRADE + i as f64 * 0.26;
        for delta in [-4., 0., 4.] {
            b.box_r(Mat::BASE, d + delta, x, y + 0.044, 1.54, 0.088, 0.16, 0x594130, 0., pitch, 0.);
        }
        for j in (-3 + i..=3 - i).map(f64::from) {
            let offset = x + j * 0.188;
            let u = d + (seed.next() - 0.5) * 0.45;
            let rust = tint(0x895538, 0.69 + seed.next() * 0.48);
            b.place_r(&SPARE, Mat::STEEL, u, offset, y + 0.088, 1., 1., 10., rust, 0., pitch, 0.);
            b.box_r(Mat::STEEL, u, offset, y + 0.262, 0.064, 0.005, 10.01, 0x998575, 0., pitch, 0.);
        }
    }
    for q in [-3.2, 3.2] {
        b.box_(Mat::STEEL, d + q, x, GRADE + 0.525, 1.31, 0.012, 0.056, 0x433e36);
        for s in [-1., 1.] {
            b.box_(Mat::STEEL, d + q, x + s * 0.65, GRADE + 0.304, 0.014, 0.44, 0.056, 0x433e36);
        }
    }
}

fn shrubs(b: &Batch, d: f64, x: f64, seed: &Random) {
    for i in (-3..=3).map(f64::from) {
        let u = d + i * 0.81;
        let v = x + seed.next() * 0.85 - 0.425;
        let h = 0.55 + seed.next() * 0.85;
        if b.kit.has(FOLIAGE) && seed.next() < 0.72 {
            let p = b.coord(u, v, GRADE);
            tree(b, p.x, p.y, p.z, h, seed, h * 1.6, true);
        }
        for _ in 0..4 {
            let (along, across) = (u + seed.next() - 0.5, v + seed.next() - 0.5);
            grass_clump(b, along, across, GRADE, 0.13 + seed.next() * 0.31, seed);
        }
    }
}

// Beside the ballpark, long steel sections are stacked across the lot,
// with cable reels on the track side of the access lane.
// https://sjhitec.co.kr/galleryboard/?bmode=view&idx=6644056
// Use the same fixed station coordinates and pad level as the boundary
// wall, independent of which of the six Han tracks the train occupies.
fn stores(b: &Batch, a: f64, z: f64, noryangjin: f64) {
    let owner = noryangjin - 190. * b.course.dir;
    if owner < a || owner >= z {
        return;
    }
    let y = b.frame(noryangjin).y + GRADE;
    let yaw = js::atan2(-0.13045, -0.99145);
    let point = |u: f64, v: f64, h: f64| v3(-3233. - 0.99145 * u - 0.13045 * v, y + h, 5751. + 0.13045 * u - 0.99145 * v);
    let block = |u: f64, v: f64, h: f64, w: f64, t: f64, l: f64, color: Color| {
        let p = point(u, v, h);
        b.block(Mat::BASE, p.x, p.y, p.z, w, t, l, color, yaw);
    };
    let (seed, weather) = (random(753.), random(754.));
    for (u, count, rows, steel) in [
        (-218., 12, 3, 0x9d4e38),
        (-211., 20, 2, 0x92918b),
        (-203., 18, 3, 0xa2a29a),
        (-194., 17, 2, 0x746456),
        (-170., 14, 4, 0x464341),
        (-163., 13, 3, 0x4d4338),
    ] {
        let width = count as f64 * 0.344;
        for k in 0..rows {
            let h = k as f64 * 0.4;
            for v in [43., 51.] {
                block(u, v, h + 0.04, width + 0.07, 0.08, 0.17, color(0x806449));
            }
            block(u, 47., h + 0.21, width - 0.11, 0.26, 11.15, color(0x4b4741));
            for j in 0..count {
                let x = u + (j as f64 - (count as f64 - 1.) * 0.5) * 0.344;
                let v = 47. + (seed.next() - 0.5) * 0.29;
                // Exposed flanges catch the light; the recessed web stays in shadow.
                let finish = tint(steel, 0.76 + weather.next() * 0.36);
                block(x, v, h + 0.24, 0.06, 0.3, 11.9, tint(finish, 0.63));
                for top in [0.095, 0.385] {
                    block(x, v, h + top, 0.31, 0.03, 11.9, finish);
                }
            }
        }
    }
    for (u, v) in [(-187., 41.), (-184.6, 42.), (-183., 41.), (-181.1, 41.6)] {
        let axle = |distance: f64| point(u + distance, v, 0.79);
        b.rod(Mat::RUBBER, axle(-0.51), axle(0.51), 0.57, 0x21262b, 0.);
        // Leave narrow dark grooves between the outer turns of cable.
        for i in (-5..=5).map(f64::from) {
            b.rod(Mat::RUBBER, axle(i * 0.09 - 0.038), axle(i * 0.09 + 0.038), 0.59, 0x343b43, 0.);
        }
        for side in [-1., 1.] {
            b.rod(Mat::BASE, axle(0.51 * side), axle(0.61 * side), 0.79, 0xbd9259, 0.);
            for offset in [-0.5, -0.25, 0.25, 0.5f64] {
                let chord = 2. * js::sqrt(0.74 * 0.74 - offset * offset);
                block(u + 0.612 * side, v + offset, 0.79, 0.008, chord, 0.017, color(0x785533));
            }
            b.rod(Mat::STEEL, axle(0.61 * side), axle(0.63 * side), 0.17, 0x51493d, 0.);
            b.rod(Mat::STEEL, axle(0.63 * side), axle(0.635 * side), 0.085, 0x211e1b, 0.);
        }
    }
}

pub fn yard_supplies(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(h) = &c.track.han else { return };
    let (first, last) = ((a - h.noryangjin) * c.dir, (z - h.noryangjin) * c.dir);
    // Past the station the six independent centre lines converge at
    // different rates. Only stock the open ground on the river side.
    if js::min(first, last) > -155. || js::max(first, last) < -610. {
        return;
    }
    stores(b, a, z, h.noryangjin);
    for (metres, side, kind) in SITES {
        // Tie the site to the station and use a single streaming owner. Shift
        // only enough to clear a portal footing, including on the reverse run.
        let target = h.noryangjin + c.dir * metres;
        let phase = target - ORIGIN - js::floor((target - ORIGIN) / SPAN) * SPAN;
        let d = target + js::max(7., js::min(SPAN - 7., phase)) - phase;
        if d < a || d >= z {
            continue;
        }
        let Some(local) = han_layout(c, d) else { continue };
        let seed = random(metres * 797. + side * 317.);
        let x = local.positions[if side < 0. { 2 } else { 3 }] + side * c.dir * (5.66 + seed.next() * 0.59);
        let reach = match kind {
            Stock::Rails => 5.3,
            Stock::Ties => 1.03,
            Stock::Scrub => 3.9,
        };
        let clear = [d - reach, d, d + reach].into_iter().all(|q| {
            let Some(layout) = han_layout(c, q) else { return false };
            !(on_han(c, q) || c.tunnel(q) || js::abs(q - h.noryangjin) < 155.)
                && layout.positions.into_iter().chain(han_siding(c, q)).all(|p| js::abs(x - p) >= 4.36)
        });
        if !clear {
            continue;
        }
        match kind {
            Stock::Ties => sleepers(b, d, x, &seed),
            Stock::Rails => rails(b, d, x, &seed),
            Stock::Scrub => shrubs(b, d, x, &seed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::oracle::{check, course, model};

    #[test]
    fn same_as_web() {
        check("scene/yard-supplies", |_, input| {
            let kit = Surfaces::open();
            if input["foliage"].bool() {
                kit.set("Seoul foliage", kit.material(Mat::BASE).plain_copy());
            }
            let b = Batch::new(&course(input), &kit, "");
            for section in input["sections"].list() {
                yard_supplies(&b, section[0].num(), section[1].num());
            }
            model(&b.finish(), &kit)
        });
    }
}
