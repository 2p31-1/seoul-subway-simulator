//! Parts of the platform things that shine by themselves, by day as well. The web has
//! them as plain paint, so they go dark there at night.
use super::super::super::platform::print;
use super::super::super::{Frame, Lod, Mat};
use super::super::{add_detail, verge::ranged};
use crate::canvas::{Align, Baseline, Font, css};
use crate::geom::Vector3;
use crate::material::WEB_LOOK;
use crate::scene::geometry::{Batch, BoxCall};
use crate::scene::korean_signs::station_font;

/// Bottles and cans behind the glass of a drink machine. Its tubes light them, and at
/// night they are as bright as by day (#37141, #38634, #40801).
pub(crate) const GOODS: Mat = if WEB_LOOK { Mat::BASE } else { Mat::LIGHT };
/// `false` draws every bottle and can at any distance.
const MELT: bool = true;
/// Metres from which the goods of a shelf are one band: the gaps are narrower than a pixel there.
const BLURRED: f64 = 80.;
const DRINKS: [u32; 9] = [0x7a3b22, 0xd9d3c2, 0x3f8a4e, 0xc33a30, 0x2d5f9e, 0xd98b2b, 0xe9e4d6, 0x3a2a22, 0x8fb7c4];
/// Whether the goods have a form of their own for the distance.
pub(crate) fn melts() -> bool {
    MELT && !WEB_LOOK && !super::bare()
}
/// Draws `full` up to `BLURRED` from the centre and `plain` beyond it.
pub(crate) fn melting(b: &Batch, center: Vector3, full: impl FnOnce(&Batch), plain: impl FnOnce(&Batch)) {
    ranged(b, center, "Platform machine", [0., BLURRED], full);
    ranged(b, center, "Platform machine", [BLURRED, f64::INFINITY], plain);
}
/// Height of the middle and of the goods on a shelf, from the bottom.
fn shelf(f: f64, i: usize) -> (f64, f64) {
    let h = if i > 0 { 0.165 } else { 0.12 };
    (f + 0.8 + 0.235 * i as f64 + h / 2., h)
}
/// The goods of machine `k` of a row, whose window is around `d`. The list of boxes and the axis are
/// those of `b`, and `part` takes the model.
pub(crate) fn bottles(b: &Batch, part: &Batch, [d, x]: [f64; 2], f: f64, s: f64, k: usize) {
    let x = x + s * 0.418;
    for (i, j) in (0..4).flat_map(|i| (0..8).map(move |j| (i, j))) {
        let (y, h) = shelf(f, i);
        let d = d + s * (j as f64 - 3.5) * 0.086;
        let color = DRINKS[(i * 5 + j * 3 + k * 4 + (j >> 1)) % DRINKS.len()];
        let p = b.coord(d, x, y);
        part.block(GOODS, p.x, p.y, p.z, 0.034, h, 0.054, color, b.frame(d).yaw);
        if let Some(list) = &mut *b.boxes.borrow_mut() {
            list.push(BoxCall { key: GOODS, d, x, y, w: 0.034, h, l: 0.054, ry: 0., rx: 0., rz: 0. });
        }
    }
}
/// The goods of the machines of a row, each with the middle of its window and its number.
pub(crate) fn goods(b: &Batch, [d, x]: [f64; 2], f: f64, s: f64, row: &[(f64, usize)]) {
    /// The eight colours of a shelf with a third of the window between them, by the first one.
    /// Mixed as light.
    const BANDS: [u32; 9] = [0xc6b5ad, 0xafb7b7, 0xbeb0a4, 0xc1c0bc, 0xb1a7a0, 0xc0bfbb, 0xb5a9a2, 0xc6beba, 0xafb3ac];
    if row.is_empty() {
        return;
    }
    let full = |part: &Batch| row.iter().for_each(|&(glass, k)| bottles(b, part, [glass, x], f, s, k));
    melting(b, b.coord(d, x, f + 0.93), full, |part| {
        for (&(glass, k), i) in row.iter().flat_map(|one| (0..4).map(move |i| (one, i))) {
            let (y, h) = shelf(f, i);
            let p = b.coord(glass, x + s * 0.418, y);
            part.block(GOODS, p.x, p.y, p.z, 0.034, h, 0.656, BANDS[(i * 5 + k * 4) % BANDS.len()], b.frame(glass).yaw);
        }
    });
}
/// A bit above the colour of a machine that sells coffee from lit pictures of cups.
pub(crate) const CUPS: u32 = 1 << 25;
/// The advertising card under the window of a drink machine whose middle is at `d` and
/// whose front is at `x`. A tube behind it lights it (#40348, #40397, #42969, #40330).
/// It is half as wide as the machine and reaches from the slot to the window there.
pub(crate) fn card(b: &Batch, d: f64, x: f64, f: f64, s: f64, color: u32) {
    if WEB_LOOK {
        return b.box_(Mat::BASE, d - s * 0.27, x, f + 0.61, 0.016, 0.2, 0.34, color);
    }
    b.box_(Mat::LIGHT, d - s * 0.24, x, f + 0.585, 0.016, 0.29, 0.5, color);
}
/// The front of a coffee machine: twelve lit pictures of cups on a dark face, red
/// figures and the hatch (#40348, #40417, #36526, #37377). Measured on #40348 against a
/// machine 1.84 m high. Lit at night in #40348 (a hall), #40417 and #40392 (the
/// platforms of Unjeong and Wollong), the other two were taken by day. The tones of the
/// pictures are arbitrary. The dark parts are always there. The cups melt into their pictures
/// from 25 m on, and the pictures into one from 80 m on, where the gaps between them are as
/// wide as a pixel.
pub(crate) fn cup_front(b: &Batch, d: f64, x: f64, f: f64, s: f64) {
    const TONES: [u32; 5] = [0xe6d3c0, 0xcfa88c, 0xd8c6dc, 0xc9d2b4, 0xdcc09a];
    /// The same with a fifth of the brown of the cups, as much as these cover, and the mean of
    /// all with the dark face between them. Mixed as light.
    const MELTED: [u32; 5] = [0xd5c1af, 0xc19a80, 0xc9b5c8, 0xbbc0a4, 0xccb08c];
    const ALL: u32 = 0xa6968b;
    b.box_(Mat::RUBBER, d, x + s * 0.004, f + 1.385, 0.016, 0.81, 0.98, 0x16181a);
    let center = b.coord(d, x, f + 0.93);
    add_detail(b, center, "Platform machine", |b, lod| {
        let near = lod == Lod::Near;
        let tones = if near { TONES } else { MELTED };
        for row in 0..3 {
            for i in 0..4 {
                let (along, y) = (d + s * (f64::from(i) - 1.5) * 0.21, f + 1.31 + 0.165 * f64::from(row));
                b.box_(GOODS, along, x + s * 0.014, y, 0.008, 0.12, 0.16, tones[(row * 2 + i) as usize % tones.len()]);
                if near {
                    b.box_(GOODS, along, x + s * 0.02, y - 0.01, 0.008, 0.05, 0.075, 0x6b4026);
                }
            }
        }
        b.box_(GOODS, d + s * 0.13, x + s * 0.014, f + 1.13, 0.008, 0.03, 0.08, ALARM);
    });
    ranged(b, center, "Platform machine", [80., f64::INFINITY], |b| {
        b.box_(GOODS, d, x + s * 0.014, f + 1.475, 0.008, 0.45, 0.79, ALL);
    });
    b.box_(Mat::RUBBER, d, x + s * 0.004, f + 0.71, 0.016, 0.28, 0.36, 0x22262a);
}
/// The lamp beside the bell of a hydrant.
pub(super) const ALARM: u32 = 0xe8362a;
const GREEN: u32 = 0x35e25f;

/// The button of the orange intercoms. All of it is green at Singil (#24458), Seokgye
/// (#41826) and Uijeongbu (#30998). At Soraepogu (#33752), Gajwa (#34064) and Goksan
/// (#33317) the letters are green on black. At Deokso (#18586) it is out of order. The
/// others are too small in the photographs and stay dark.
pub(super) fn help(f: &Frame<'_>, stop: &str) {
    const FRONT: f64 = 0.1065;
    if WEB_LOOK {
        return;
    }
    match stop {
        "138" | "120" | "110" => f.panel(Mat::LIGHT, 0., 1.24, FRONT, 0.15, 0.08, GREEN),
        "K261" | "K315" | "K323" => {
            let word = print(f.batch, "phone-help", 128., 72., 1., |p, w, h| {
                p.set_fill_style(css("#101412"));
                p.fill_rect(0., 0., w, h);
                p.set_text_align(Align::Center);
                p.set_text_baseline(Baseline::Middle);
                p.set_font(Font::new(station_font(false, "HELP"), 700, 42.));
                p.set_fill_style(css("#4fe85a"));
                p.fill_text("HELP", w / 2., h * 0.52, Some(w - 16.));
            });
            f.panel(word, 0., 1.24, FRONT, 0.15, 0.085, 0xffffff);
        }
        _ => {}
    }
}
/// The four buttons of the red telephones, red on the left and green on the right (#38415,
/// #511).
pub(super) fn buttons(f: &Frame<'_>) {
    if WEB_LOOK {
        return;
    }
    for y in [1.68, 0.93] {
        f.panel(Mat::LIGHT, 0.08, y, 0.2125, 0.05, 0.04, GREEN);
        f.panel(Mat::LIGHT, -0.07, y, 0.2095, 0.06, 0.035, ALARM);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::BARE;
    use super::super::super::shared_ground::courses;
    use super::super::{by_walls, machine_front, telephone, under, vending, vendors};
    use super::*;
    use crate::material::{Surfaces, mat};
    use crate::model::Model;
    use crate::seoul::network::Database;

    /// What gives light in the finished things, with its colour.
    #[test]
    fn what_is_lit_at_night_shines() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let c = courses(&db, "K1", 1.).pop().unwrap();
        let kit = Surfaces::open();
        let d = c.stations[3].d;
        let shown = |key: Mat, draw: &dyn Fn(&Batch)| -> Vec<[f32; 3]> {
            let b = Batch::new(&c, &kit, "Lamps");
            draw(&b);
            let model = b.finish();
            let lit = model.draws.iter().filter(|r| r.material == key);
            lit.flat_map(|r| r.instances.iter().map(|i| i.color)).collect()
        };
        let green = |c: &&[f32; 3]| c[1] > 2. * c[0];
        let phone = |key: Mat, stop: &str| shown(key, &|b| telephone(&Frame::new(b, b.coord(d, 0., 1.), 0.), 0.3, &[1.], stop));
        for (stop, all, greens) in [("138", 1, 1), ("120", 1, 1), ("110", 1, 1), ("K126", 0, 0), ("K323", 0, 0), ("P123", 4, 2)] {
            let lit = phone(Mat::LIGHT, stop);
            assert_eq!((lit.len(), lit.iter().filter(green).count()), (all, greens), "{stop}");
        }
        assert_eq!(phone(mat("phone-help"), "K323").len(), 1);
        assert_eq!(phone(mat("phone-help"), "K126").len(), 0);

        // The pink plates are lit, the red ones are not.
        let sign = |color: u32| shown(Mat::LIGHT, &|b| under::plate(b, d, 0., 1., 1., color)).len();
        assert_eq!((sign(under::PINK), sign(under::RED)), (1, 0));

        // One lamp in each of the two distances, and it is red.
        let alarm = shown(Mat::LIGHT, &|b| by_walls::dark_case(b, d, 0., 1., 1.));
        assert!(alarm.len() == 2 && alarm.iter().all(|c| c[0] > 2. * c[1]), "{alarm:?}");

        // The goods shine like the window behind them, in several colours.
        let row = shown(Mat::LIGHT, &|b| vendors(b, d, 0., 1., 1., &[0x2f7d4b], false));
        let one = shown(Mat::LIGHT, &|b| machine_front(&Frame::new(b, b.coord(d, 0., 1.), 0.), 0., 0xc6cacc));
        for mut lit in [row, one] {
            assert!(lit.len() > 20, "{} lit", lit.len());
            lit.sort_by(|a, b| a.partial_cmp(b).unwrap());
            lit.dedup();
            assert!(lit.len() > 4, "{lit:?}");
        }

        // The card under the window is lit too: it is the only one of its height.
        let tall = |key: Mat, paint: u32, high: f64| {
            let b = Batch::new(&c, &kit, "Cards");
            vendors(&b, d, 0., 1., 1., &[paint], false);
            let model = b.finish();
            let near = model.draws.iter().filter(|r| r.range.as_ref().is_none_or(|r| r.near == 0.));
            let of = near.filter(|r| r.material == key).flat_map(|r| r.instances.iter());
            of.filter(|i| (i.matrix().elements[5] - high).abs() < 1e-3).count()
        };
        assert_eq!(tall(Mat::LIGHT, 0xb4b8bb, 0.29), 1);
        // The coffee machine has twelve pictures and neither the card nor the big window.
        let coffee = CUPS | 0xb4b8bb;
        assert_eq!([0.12, 0.05, 0.03, 0.29, 0.98].map(|h| tall(Mat::LIGHT, coffee, h)), [12, 12, 1, 0, 0]);
        assert_eq!(tall(Mat::PAINT, coffee, 1.84), 1);
        // Fewer parts from step to step, and light in each of them.
        let b = Batch::new(&c, &kit, "Steps");
        cup_front(&b, d, 0., 1., 1.);
        let model = b.finish();
        let parts = |near: f64| -> usize {
            let of = model.draws.iter().filter(|r| r.range.as_ref().is_some_and(|r| r.near == near));
            of.map(|r| r.instances.len()).sum()
        };
        assert_eq!([0_f64, 25_f64, 80_f64].map(parts), [25_usize, 13_usize, 1_usize]);
        // The bottles nearby are those of the plain model, and each shelf is one part from afar.
        let row = |plain: bool| {
            let b = Batch::new(&c, &kit, "Bottles");
            BARE.set(plain);
            vendors(&b, d, 0., 1., 1., &[0x2f7d4b, 0xb4b8bb], false);
            BARE.set(false);
            b.finish()
        };
        let lit = |model: &Model, away: f64| -> Vec<String> {
            let of = model.draws.iter().filter(|r| r.material == GOODS && r.range.is_none_or(|r| (r.near..r.far).contains(&away)));
            let mut all: Vec<String> = of.flat_map(|r| r.instances.iter().map(|i| format!("{i:?}"))).collect();
            all.sort();
            all
        };
        let (plain, now) = (row(true), row(false));
        assert_eq!(lit(&now, 20_f64), lit(&plain, 20_f64));
        let less = if MELT { 2_usize * (32_usize - 4_usize) } else { 0_usize };
        assert_eq!(lit(&now, 100_f64).len() + less, lit(&plain, 100_f64).len());
        // Each station whose photograph shows one has one.
        for (line, stop) in [
            ("K1", "111"),
            ("K1", "134"),
            ("K1", "139 far"),
            ("K1", "143"),
            ("K1", "144"),
            ("K1", "P145"),
            ("K1", "P146"),
            ("K1", "P148"),
            ("K1", "P150"),
            ("K1", "P172"),
            ("K4", "449"),
            ("Kd", "K261"),
            ("Kd", "K265"),
            ("Kc", "K329"),
            ("Kc", "K333"),
            ("Kf", "P139"),
            ("Kf", "P140"),
        ] {
            assert_eq!(vending(line, stop).unwrap().iter().filter(|p| *p & CUPS != 0).count(), 1, "{line} {stop}");
        }
    }
}
