use super::*;
use crate::drive::fall::{Fall, USUAL};
use crate::seoul::environment::Weather;
use crate::seoul::network::ROUTES;
use crate::train::fleet::get_train_spec;
use crate::train::index::{Role, build_coach};

/// `name` is the code of a line, with the number of the car after it where the
/// line has several faces.
fn lead(name: &'static str) -> (&'static str, Pane, Arms) {
    let (code, number) = name.split_once(' ').map_or((name, None), |(code, number)| (code, Some(number)));
    let parts = build_coach(&get_train_spec(code, number), Role::Lead, true, false).parts();
    let pane = Pane::new(&parts[1]).unwrap_or_else(|| panic!("{name} has no front window"));
    let arms = Arms::new(&pane, &parts[0]);
    (name, pane, arms)
}
/// The leading car of every train of the network.
fn leads() -> Vec<(&'static str, Pane, Arms)> {
    let more = ["K1 312014", "K1 311047", "K1 5111", "K5 5001", "KeX"];
    // Branches run the trains of their line.
    let mut list: Vec<&'static str> = ROUTES.iter().map(|r| r.0).collect();
    list.dedup_by_key(|code| get_train_spec(code, None).code);
    list.extend(more);
    std::thread::scope(|s| {
        let work: Vec<_> = list.chunks(8).map(|part| s.spawn(move || part.iter().map(|&name| lead(name)).collect::<Vec<_>>())).collect();
        work.into_iter().flat_map(|t| t.join().unwrap()).collect()
    })
}
/// These have none. https://2427junction.com/61a-8sl01.jpg
const BARE: [&str; 2] = ["Kl", "Kn"];
/// The long blade of GTX-A leans over the whole glass and would leave it at the
/// top if it stood up.
/// https://nimage.newsway.co.kr/photo/2023/09/21/20230921000053_0700.jpg
const LEAST: f64 = 10.;

#[test]
fn every_wiper_stays_on_the_glass() {
    let mut bad = vec![];
    for (code, pane, arms) in leads() {
        let swept = swept_cells(&pane, &arms).iter().zip(&pane.clear).filter(|(a, b)| **a && **b).count() as f64 * CELL * CELL;
        let turns: Vec<_> = arms.turns().map(|t| t.to_degrees().round()).collect();
        let (mut worst, mut edge) = (1.0_f64, 0.0_f64);
        // Some are parked on the body below the glass. Once up they stay on it.
        let mut up = vec![false; turns.len()];
        for k in 0..=60 {
            for ([a, b], up) in arms.blades(f64::from(k) / 60.).zip(&mut up) {
                let on = (0..=40).filter(|i| pane.clear(mix(a, b, f64::from(*i) / 40.))).count();
                *up |= on >= 37;
                if *up {
                    worst = worst.min(on as f64 / 41.);
                }
                let z = |p: P| (pane.z(p) - pane.z(mix(a, b, 0.5))).abs();
                edge = edge.max(z(a)).max(z(b));
            }
        }
        eprintln!("{code:4} glass {:.2} m2 swept {swept:.2} m2 turns {turns:?} least on glass {worst:.2} bend {edge:.2}", pane.area());
        if BARE.contains(&code) {
            assert!(arms.is_empty(), "{code} has wipers now: take it off the list");
        } else if arms.is_empty() || worst < 0.9 || swept < 0.12 || up.contains(&false) || turns.iter().any(|t| t.abs() < LEAST) {
            bad.push(code);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn parked_wipers_are_the_model_itself() {
    let spec = get_train_spec("K3", None);
    let parts = build_coach(&spec, Role::Lead, true, false).parts();
    let pane = Pane::new(&parts[1]).unwrap();
    let arms = Arms::new(&pane, &parts[0]);
    let mut count = 0;
    arms.pose(&pane, 0., |first, list| {
        assert_eq!(bytemuck::cast_slice::<_, u8>(list), bytemuck::cast_slice::<_, u8>(&parts[0].vertices[first..first + list.len()]));
        count += list.len();
    });
    assert!(count > 0);
    // And elsewhere nothing goes through the glass.
    arms.pose(&pane, 0.5, |_, list| {
        for v in list {
            let p = v.position.map(f64::from);
            assert!(!pane.clear([p[0], p[1]]) || p[2] < pane.z([p[0], p[1]]) + 0.01);
        }
    });
}

fn screen(code: &'static str) -> Windscreen {
    let (_, pane, arms) = lead(code);
    Windscreen::new(Arc::new(pane), arms)
}
#[test]
fn rain_wets_the_glass_and_wipers_clear_their_fan() {
    let rain = Shower { strength: 1., snow: false, speed: 15., auto: false };
    let mut s = screen("K3");
    assert!(s.drops(Matrix4::new()).is_none(), "dry glass draws nothing");
    s.settle(rain);
    let before = [s.wet_where(true), s.wet_where(false)];
    assert!(before[0] > 0.5 && (before[0] - before[1]).abs() < 0.05, "{before:?}");
    s.settle(Shower { auto: true, ..rain });
    let after = [s.wet_where(true), s.wet_where(false)];
    assert!(after[0] < 0.5 * after[1], "{after:?}");
    assert!(s.wiping()[1] < 0.05);
    // Under the ground it dries, and the wipers go home.
    for _ in 0..90 {
        s.settle(Shower { strength: 0., auto: true, ..rain });
    }
    assert!(s.drops(Matrix4::new()).is_none());
    assert_eq!(s.wiping(), [0., 1.]);
}
#[test]
fn a_drizzle_wets_the_glass_less_than_a_downpour() {
    let after = |amount: f64| {
        let strength = Fall { weather: Weather::Rain, amount }.strength();
        let mut s = screen("K3");
        s.settle(Shower { strength, snow: false, speed: 15., auto: false });
        s.wet_where(false)
    };
    assert_eq!(after(0.), 0.);
    let [light, usual, heavy] = [10., USUAL, 100.].map(after);
    assert!(light > 0.2 && light < usual - 0.1 && usual < heavy - 0.05, "{light} {usual} {heavy}");
}
#[test]
fn snow_gathers_where_the_wipers_turn() {
    let snow = Shower { strength: 1.2, snow: true, speed: 8., auto: false };
    let mut s = screen("K3");
    s.settle(snow);
    s.settle(snow);
    let share = |s: &Windscreen| s.spots.iter().filter(|p| p.snow > 0.3).count();
    let before = share(&s);
    assert!(before > 0);
    s.settle(Shower { auto: true, ..snow });
    assert!(share(&s) < before);
    assert!(s.spots.iter().any(|p| p.snow > 0.75), "a ridge");
}
#[test]
fn the_wind_leaves_less_snow_on_the_glass() {
    let most = |speed: f64, strength: f64| {
        let mut s = screen("K4");
        (0..4).for_each(|_| s.settle(Shower { strength, snow: true, speed, auto: false }));
        s.spots.iter().map(|p| p.snow).fold(0., f32::max)
    };
    let [still, slow, fast] = [0., 8., 20.].map(|v| most(v, 1.));
    assert!(still > slow && slow > fast && fast > 0.05 && still < 0.45, "{still} {slow} {fast}");
    assert!(most(0., 2.) > still);
}
#[test]
#[ignore = "a measurement"]
fn a_step_of_the_glass() {
    let mut s = screen("K3");
    let rain = Shower { strength: 1., snow: false, speed: 15., auto: true };
    s.settle(rain);
    let from = std::time::Instant::now();
    for _ in 0..600 {
        s.step(1. / 60., rain);
        std::hint::black_box(s.drops(Matrix4::new()));
    }
    eprintln!("{:?} a frame, {:?} cells", from.elapsed() / 600, s.pane.size);
}
/// Where a parked blade lies, as the photographs are read: heights as shares
/// of the glass above its lower edge there, and how far it leans from level.
/// x is that of the picture from outside, from the left edge (0) to the right.
fn rests(pane: &Pane, arms: &Arms) -> Vec<[f64; 5]> {
    let across = |x: f64| {
        let on: Vec<f64> = (0..400).map(|i| pane.origin[1] + f64::from(i) * CELL).filter(|y| pane.clear([x, *y])).collect();
        (!on.is_empty()).then(|| [on[0], on[on.len() - 1]])
    };
    let xs: Vec<f64> = (0..400).map(|i| pane.origin[0] + f64::from(i) * CELL).filter(|x| across(*x).is_some()).collect();
    let [left, right] = [xs[xs.len() - 1], xs[0]];
    let [low, high] = across((left + right) / 2.).or_else(|| across(left * 0.5)).expect("glass");
    let share = |p: P| [(p[0] - left) / (right - left), (p[1] - low) / (high - low)];
    arms.blades(0.)
        .map(|[a, b]| {
            let ([ax, ay], [bx, by]) = (share(a), share(b));
            [ax, ay, bx, by, (b[1] - a[1]).atan2((b[0] - a[0]).abs()).to_degrees()]
        })
        .collect()
}

/// How many blades the photographs show, on which side of its spindle the tip
/// of the only one is (-1 the left from outside, 0 for two or level ones), and
/// how high up the glass the highest tip may end. Trains whose photographs are
/// too small or dark to read are left out.
const PARKED: [(&str, usize, f64, [f64; 2]); 24] = [
    ("K1", 2, 0., [0.4, 0.58]),
    ("K1 312014", 2, 0., [0.4, 0.6]),
    ("K1 311047", 1, 1., [0.3, 0.5]),
    ("K1 5111", 1, -1., [0.38, 0.6]),
    ("K2", 1, 1., [0.2, 0.5]),
    ("K3", 1, 1., [0.3, 0.55]),
    ("K4", 2, 0., [0., 0.2]),
    ("K5", 1, 0., [0., 0.25]),
    ("K6", 1, 0., [0., 0.25]),
    ("K7", 1, 0., [0., 0.2]),
    ("K8", 1, 0., [0., 0.2]),
    ("K9", 1, 0., [-0.1, 0.2]),
    ("Ka", 1, 0., [-0.1, 0.2]),
    ("Kb", 2, 0., [0.2, 0.9]),
    ("Kc", 1, -1., [0.4, 0.75]),
    ("Kd", 2, 0., [0.65, 0.95]),
    ("KeX", 1, -1., [0.4, 0.7]),
    ("Kf", 1, 1., [0.4, 0.8]),
    ("Kg", 2, 0., [0.5, 0.85]),
    ("Kh", 2, 0., [0.3, 0.75]),
    ("Ki", 2, 0., [0.4, 0.7]),
    ("Kk", 1, 1., [0.55, 0.8]),
    ("Km", 1, -1., [0.5, 0.85]),
    ("Ko", 1, 1., [0.7, 0.95]),
];

#[test]
fn blades_rest_where_photographs_show_them() {
    let (mut bad, mut seen) = (vec![], vec![]);
    for (code, pane, arms) in leads() {
        let list = rests(&pane, &arms);
        for [ax, ay, bx, by, lean] in &list {
            eprintln!("rest {code:10} ({ax:.2}, {ay:.2}) to ({bx:.2}, {by:.2}) lean {lean:.0}");
        }
        let Some((_, count, side, [low, high])) = PARKED.iter().find(|p| p.0 == code) else { continue };
        seen.push(code);
        let tip = list.iter().map(|b| b[1].max(b[3])).fold(f64::NEG_INFINITY, f64::max);
        let [ax, ay, bx, by, _] = list[0];
        // The way it points going up.
        let way = if by >= ay { bx - ax } else { ax - bx };
        if list.len() != *count || !(*low..=*high).contains(&tip) || way * side < 0. {
            bad.push(format!("{code}: {} blades, tip {tip:.2}, way {way:.2}", list.len()));
        }
    }
    let missing: Vec<_> = PARKED.iter().filter(|p| !seen.contains(&p.0)).map(|p| p.0).collect();
    assert!(bad.is_empty() && missing.is_empty(), "{bad:?}, not built: {missing:?}");
}
