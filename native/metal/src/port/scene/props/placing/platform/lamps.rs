//! Parts of the platform things that shine by themselves, by day as well. The web has
//! them as plain paint, so they go dark there at night.
use super::super::super::platform::print;
use super::super::super::{Frame, Mat};
use crate::canvas::{Align, Baseline, Font, css};
use crate::material::WEB_LOOK;
use crate::scene::korean_signs::station_font;

/// Bottles and cans behind the glass of a drink machine. Its tubes light them, and at
/// night they are as bright as by day (#37141, #38634, #40801).
pub(crate) const GOODS: Mat = if WEB_LOOK { Mat::BASE } else { Mat::LIGHT };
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
    use super::super::super::shared_ground::courses;
    use super::super::{by_walls, machine_front, telephone, under, vendors};
    use super::*;
    use crate::material::{Surfaces, mat};
    use crate::scene::geometry::Batch;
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
    }
}
