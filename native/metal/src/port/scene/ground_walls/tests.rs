use super::*;
use crate::material::Surfaces;
use crate::scene::open_bank::{RIB_TOP, ribbed_at};
use crate::scene::pieces::pieces as drawn;
use crate::scene::verge::barriers;
use crate::scene::way::{common, track_section};
use crate::scene::wayside::cross_section;
use crate::seoul::city;
use crate::seoul::network::{Database, departure};
use crate::seoul::trunk::Home;
use std::sync::Arc;

fn courses(data: &Arc<Database>, line: &str) -> [Arc<Course>; 2] {
    [1.0_f64, -1.0_f64].map(|dir| {
        let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(data, line, start, dir, None, None);
        Arc::new(Course::new(&plan.line, dir, &tracks))
    })
}

/// One or two pieces by themselves go, unless land lies behind them. From three on they stay.
#[test]
fn a_short_wall_goes_unless_it_holds_land() {
    let row = |land: &[f64]| -> Vec<bool> {
        let at = |i: f64| if i >= 0.0_f64 { land.get(i as usize).copied() } else { None };
        (0..land.len()).map(|i| kept(i as f64, at)).collect()
    };
    assert_eq!(row(&[-0.7_f64]), [false]);
    assert_eq!(row(&[-0.7_f64, 0.7_f64]), [false; 2]);
    assert_eq!(row(&[-0.7_f64, 0.9_f64]), [true; 2]);
    assert_eq!(row(&[-0.7_f64; 3]), [true; 3]);
    assert!(!kept(0.0_f64, |_| None), "a wall without land to hold");
}
/// On the lines themselves. What is left out there is printed.
#[test]
fn no_wall_stands_alone() {
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let mut walls = 0_usize;
    for line in ["Kf", "KfG", "Kd", "K1D"] {
        for c in courses(&data, line) {
            let mut left_out = 0_usize;
            for side in [-1.0_f64, 1.0_f64] {
                // The length of the row in pieces, and the highest land behind it.
                let (mut row, mut high) = (0_usize, f64::NEG_INFINITY);
                for i in js::range(0.0_f64, number(c.length)) {
                    let d: f64 = middle(i);
                    if stands(&c, d, 0, side) {
                        row += 1;
                        high = js::max(high, rise(&c, d));
                        continue;
                    }
                    left_out += usize::from(held(&c, i, 0, side));
                    // The first piece may be the end of a row before the line.
                    let whole: bool = i > ROW as f64;
                    assert!(row == 0 || row >= ROW || high > LAND || !whole, "{line} {:+} {side} {d:.0}: {row}", c.dir);
                    walls += usize::from(row > 0);
                    (row, high) = (0, f64::NEG_INFINITY);
                }
            }
            println!("{line} {:+}: {left_out} pieces left out", c.dir);
        }
    }
    assert!(walls > 0);
}

/// In the sections where a wall begins or ends: its coping lies on the ground all along, the end is
/// closed, no wire fence runs behind it, and a fence that begins there is turned in to it.
#[test]
fn walls_end_closed_and_the_fence_ends_at_them() {
    const SECTION: f64 = 60.0;
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    let mut wrong: Vec<String> = vec![];
    // Fences beside the walls looked at, and fences closed against one.
    let (mut fences, mut closed) = (0_usize, 0_usize);
    for line in ["K1S", "K1D", "Kc", "Kd", "K3"] {
        for c in courses(&data, line) {
            let mut ends_seen = 0_usize;
            for a in js::through(0.0_f64, c.length - SECTION, SECTION) {
                if ends_seen >= 4 {
                    break;
                }
                let home = Home::of(&c, a, a + SECTION, common);
                let ([u, v], host) = (home.span(a, a + SECTION), &home.course);
                for side in [-1.0_f64, 1.0_f64] {
                    let outer = |d: f64| outer_axis(host, d, side);
                    let shown = js::through(u, v, 2.0_f64).all(|d| {
                        let st = host.nearest(d);
                        !host.tunnel(d) && !own_decks(host, d) && js::abs(d - st.d) > platform_reach(host, st, d - st.d) + 5.0_f64
                    });
                    let own = |d: f64| before_fence(host, d, side, &outer);
                    let ends: Vec<(f64, f64)> = js::through(js::ceil(u / PIECE) * PIECE, v, PIECE)
                        .filter(|d| *d > u + 1.0_f64 && *d < v - 1.0_f64 && own(d - 0.1_f64) != own(d + 0.1_f64))
                        .map(|d| (d, if own(d + 0.1_f64) { 1.0_f64 } else { -1.0_f64 }))
                        .collect();
                    // What the tables put on the wall has concrete of its own.
                    if !shown || ends.is_empty() || barriers(host, u, v).iter().any(|r| r.side == 0.0_f64 || r.side == side) {
                        continue;
                    }
                    ends_seen += ends.len();
                    let model = track_section(&c, &kit, a, a + SECTION).model;
                    let name = |d: f64| format!("{line} {:+} {side:+} {d:.1}", c.dir);
                    let all: Vec<(Mat, bool, Vec<[f64; 3]>)> = drawn(&model)
                        .iter()
                        .filter(|p| [Mat::CEMENT, Mat::COLUMN, Mat::STEEL].contains(&p.draw.material))
                        .map(|p| {
                            let local = p.points.iter().map(|q| {
                                let (d, x) = cross_section(host, q.x, q.z, (u + v) / 2.0_f64);
                                [d, side * (x - outer(d)), q.y - host.frame(d).y]
                            });
                            (p.draw.material, p.origin.is_some(), local.collect())
                        })
                        .collect();
                    let concrete = |p: &&(Mat, bool, Vec<[f64; 3]>)| p.0 != Mat::STEEL;
                    let on_line = |q: &&[f64; 3]| js::abs(q[1] - OFF) < 0.25_f64;
                    let swept: Vec<&[f64; 3]> = all.iter().filter(concrete).filter(|p| !p.1).flat_map(|p| p.2.iter().filter(on_line)).collect();
                    // The top of the coping, or of the ribbed parapet of Line 3, over the ground.
                    let crest = |d: f64| {
                        let up = rise(host, d);
                        js::max(-0.79_f64, up) + if up < RIB_TOP && ribbed_at(host, d) { 1.32_f64 } else { 0.84_f64 }
                    };
                    for (from, to) in pieces(host, u, v, 0, side) {
                        let d: f64 = (from + to) / 2.0_f64;
                        let near = |q: &&&[f64; 3]| js::abs(q[0] - d) < PIECE / 2.0_f64 + 0.1_f64;
                        if !swept.iter().filter(near).any(|q| js::abs(q[2] - crest(q[0])) < 0.03_f64) {
                            wrong.push(format!("{}: the coping does not lie on the ground", name(d)));
                        }
                    }
                    // Boxes as long as a piece would climb in steps.
                    for p in all.iter().filter(concrete).filter(|p| p.1 && p.2.iter().any(|q| on_line(&q))) {
                        let first = p.2.iter().map(|q| q[0]).fold(f64::INFINITY, js::min);
                        let last = p.2.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, js::max);
                        if last - first > 2.0_f64 && own((first + last) / 2.0_f64) {
                            wrong.push(format!("{}: a wall of boxes", name(first)));
                        }
                    }
                    for &(end, way) in &ends {
                        let face = all.iter().filter(|p| p.0 == Mat::CEMENT && p.1).any(|p| {
                            let near = p.2.iter().all(|q| js::abs(q[0] - end) < 0.1_f64 && js::abs(q[1] - OFF) < 0.25_f64);
                            let low = p.2.iter().map(|q| q[2]).fold(f64::INFINITY, js::min);
                            let high = p.2.iter().map(|q| q[2]).fold(f64::NEG_INFINITY, js::max);
                            near && low < -1.5_f64 && high > rise(host, end) - 0.05_f64
                        });
                        if !face {
                            wrong.push(format!("{}: an open end", name(end)));
                        }
                        // The upper wire of the fence, and what leads from it to the wall.
                        let level = |q: &&[f64; 3]| js::abs(q[2] - 0.48_f64) < 0.03_f64;
                        let steel = || all.iter().filter(|p| p.0 == Mat::STEEL);
                        let wire: Vec<f64> = steel()
                            .filter(|p| !p.1)
                            .flat_map(|p| p.2.iter().filter(level))
                            .filter(|q| js::abs(q[1] - FENCE) < 0.06_f64)
                            .map(|q| q[0])
                            .collect();
                        if let Some(d) = wire.iter().find(|d| own(**d) && own(**d - 0.2_f64) && own(**d + 0.2_f64)) {
                            wrong.push(format!("{}: a fence behind the wall", name(*d)));
                        }
                        if wire.iter().any(|d| js::abs(d - end) < 0.1_f64) {
                            fences += 1;
                            let turned = steel().filter(|p| p.1).any(|p| {
                                let here = |q: &[f64; 3]| js::abs(q[0] - end) < 0.2_f64 && js::abs(q[2] - 0.48_f64) < 0.03_f64;
                                let reach = |q: &[f64; 3], x: f64| js::abs(q[1] - x) < 0.2_f64;
                                p.2.iter().all(here) && p.2.iter().any(|q| reach(q, OFF)) && p.2.iter().any(|q| reach(q, FENCE))
                            });
                            closed += usize::from(turned);
                            if !turned {
                                wrong.push(format!("{}: a gap from the fence to the wall, way {way}", name(end)));
                            }
                        }
                    }
                }
            }
            println!("{line} {:+}: {ends_seen} ends", c.dir);
        }
    }
    println!("{fences} fences begin at a wall, {closed} are closed");
    assert!(fences > 0 && closed > 0, "{fences} {closed}");
    assert!(wrong.is_empty(), "{} {:#?}", wrong.len(), &wrong[..wrong.len().min(40)]);
}
