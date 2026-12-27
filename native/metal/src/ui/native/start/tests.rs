//! Start screen and sheets against the pictures and boxes which
//! scripts/start-reference.mjs saved from Chromium.
//!
//!     START_REFERENCE=<folder> cargo test -p seoul-ui -- --ignored --nocapture start
//!
//! START_STATES narrows the states, START_OUTPUT receives pictures.
use super::{map::Map, *};
use crate::canvas::{ffi::Rect, surface::Surface};
use serde_json::Value;

/// Two lines and a road, far larger than the window.
fn little_map() -> (Catalog, Map) {
    let route = |code: &str, name: &str, down: f64| {
        let stops: Vec<Value> = (0..40)
            .map(|i| serde_json::json!({ "name": format!("{name}{i}"), "en": "", "code": "", "x": f64::from(i) * 900., "y": down + f64::from(i % 5) * 700., "d": 0., "boardable": true }))
            .collect();
        let path: Vec<[f64; 2]> = (0..40).map(|i| [f64::from(i) * 900., down + f64::from(i % 5) * 700.]).collect();
        serde_json::json!({ "code": code, "name": name, "title": name, "color": "#1654ab", "operator": "", "model": "", "cars": 10, "length": 1., "home": 0, "stops": stops, "path": path })
    };
    let catalog = Catalog::new(serde_json::from_value(serde_json::json!([route("K1", "가", 0.), route("K2", "나", 4000.)])).unwrap());
    let road: Vec<[f64; 2]> = (0..200).map(|i| [f64::from(i) * 200., f64::from(i % 7) * 900.]).collect();
    let map = Map::new(&catalog, &[vec![road.clone()], vec![], vec![road], vec![]], Pick { route: 0, stop: 9, way: 1 });
    (catalog, map)
}
fn pixels(image: &Image) -> Vec<u8> {
    let mut s = Surface::new(image.width(), image.height());
    s.image_in(image, Rect { x: 0., y: 0., w: image.width() as f64, h: image.height() as f64 }, 0);
    s.pixels().to_vec()
}
/// Where nothing but the colour below everything is.
fn empty(pixels: &[u8]) -> usize {
    pixels.chunks_exact(4).filter(|p| p[..3] == [0x10, 0x1b, 0x28]).count()
}

/// A hurried map shows an older ground for a moment, and ends with the same
/// picture as one which waits.
#[test]
fn ground_from_the_other_thread() {
    let (catalog, mut hurried) = little_map();
    let (_, mut patient) = little_map();
    patient.patient = true;
    let mut last = 0;
    for step in 0..6 {
        for map in [&mut hurried, &mut patient] {
            match step {
                // The second window is on another display.
                0 => _ = map.resize(&catalog, 400., 300., 1., 1., &[]),
                1 => (0..30).for_each(|_| map.pan(-9., 4.)),
                2 => map.scale_at(1.7, 90., 40.),
                3 => _ = map.resize(&catalog, 460., 333., 1., 1., &[]),
                4 => _ = map.resize(&catalog, 460., 333., 2., 1., &[]),
                _ => map.select(&catalog, Pick { route: 1, stop: 12, way: 1 }, true, None),
            }
            map.image(&catalog);
            map.settle();
        }
        let wanted = pixels(&patient.image(&catalog).unwrap().0);
        let start = std::time::Instant::now();
        while pixels(&hurried.image(&catalog).unwrap().0) != wanted {
            assert!(start.elapsed().as_secs() < 60, "{step}: 그림이 다름");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        // Then it rests.
        let version = hurried.image(&catalog).unwrap().1;
        std::thread::sleep(std::time::Duration::from_millis(30));
        assert_eq!(hurried.image(&catalog).unwrap().1, version, "{step}: 계속 다시 그림");
        assert!(version > last);
        last = version;
        // A trip lies between.
        patient.rest();
        assert!(pixels(&patient.image(&catalog).unwrap().0) == wanted, "{step}: 놓았다 다시 그린 그림이 다름");
    }
}
/// The edge of the ground never comes into sight, however far a drag goes.
#[test]
fn dragging_shows_no_edge() {
    let (catalog, mut map) = little_map();
    map.patient = true;
    map.resize(&catalog, 300., 200., 1., 1., &[]);
    map.look([17000., 2000.], 0.05);
    for _ in 0..40 {
        map.pan(13., 0.);
        let dragged = pixels(&map.image(&catalog).unwrap().0);
        let (_, mut fresh) = little_map();
        fresh.resize(&catalog, 300., 200., 1., 1., &[]);
        fresh.look(map.center(), 0.05);
        assert_eq!(empty(&dragged), empty(&pixels(&fresh.image(&catalog).unwrap().0)));
    }
}

/// A name keeps clear of the markers of other lines, and only one of the
/// chosen line covers them when all places are taken.
#[test]
fn names_keep_clear_of_other_markers() {
    use super::map::place;
    let places = [[109., 91.], [51., 91.], [80., 109.], [80., 72.]];
    let find = |occupied: &[[f64; 4]], others: &[[f64; 2]], must| place(&places, 40., [300., 200.], occupied, others, must);
    assert_eq!(find(&[], &[], false), Some(places[0]));
    // As the marker of Yongsan on another line beside the one of line 1.
    assert_eq!(find(&[], &[[120., 104.]], true), Some(places[1]));
    assert_eq!(find(&[[60., 90., 70., 100.]], &[[120., 104.]], false), Some(places[2]));
    let all = [[120., 104.], [60., 100.], [90., 120.], [90., 80.]];
    assert_eq!(find(&[], &all, true), Some(places[0]));
    assert_eq!(find(&[], &all, false), None);
    assert_eq!(find(&[[100., 90., 130., 100.]], &all, true), Some(places[1]));
    assert_eq!(place(&places, 40., [140., 200.], &[], &[], false), Some(places[1]));
}

/// The first look keeps to the city as long as the chosen station can be seen,
/// and stays where a finger leaves it.
#[test]
fn the_first_map_shows_the_chosen_station() {
    let (catalog, mut map) = little_map();
    let stop = &catalog.routes[0].stops[9];
    let (stop, zoom) = ([stop.x, stop.y], map.zoom());
    let middle = map.center();
    // Just inside of a wide window.
    let wide = ((stop[0] - middle[0]).abs() * zoom + 30.) * 2.;
    map.resize(&catalog, wide, 600., 1., 1., &[]);
    assert_eq!(map.center(), middle);
    // Below a control, and in a window which is too small.
    let [x, y] = [0, 1].map(|i| (stop[i] - middle[i]) * zoom + [wide, 600.][i] / 2.);
    map.resize(&catalog, wide, 600., 1., 1., &[[x - 100., y - 60., x + 20., y - 20.]]);
    assert_eq!(map.center(), stop);
    map.resize(&catalog, 320., 148., 1., 1., &[]);
    assert_eq!(map.center(), stop);
    map.resize(&catalog, wide, 600., 1., 1., &[]);
    assert_eq!(map.center(), middle);
    map.pan(30., 0.);
    let left = map.center();
    map.resize(&catalog, 320., 148., 1., 1., &[]);
    assert_eq!(map.center(), left);
}
