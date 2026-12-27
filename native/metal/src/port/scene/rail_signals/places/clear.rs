//! Every head of every line keeps its room from the roads beside it, its own among them.
use super::tests::courses;
use super::*;
use crate::scene::rail_signals::gyeyang;
use crate::seoul::network::{Database, seoul_network};

/// The distance along, the offset, the height of the rails it is for and the room to either side.
type Head = (f64, f64, f64, f64, String);

/// The heads of the block plan as `wayside.rs` draws them.
fn planned_heads(c: &Course) -> Vec<Head> {
    let mut out = vec![];
    for site in &WaysidePlan::of(c).sites {
        let WaysideSite::Signal(h) = site else { continue };
        let d = h.d;
        let st = c.nearest(d);
        if (st.d - d).abs() < drawn_reach(c, st, d - st.d) + 1.2 {
            continue;
        }
        let four = siding_at(c, d).abs() >= 4.14;
        if plan_head::applies(c, h) {
            let first = plan_head::place(c, h, false);
            let paired = four && gyeongin_road(c, d, false).is_some() && gyeongin_road(c, d, true).is_some();
            let second = plan_head::place(c, h, true).filter(|o| paired && first.is_none_or(|p| plan_head::apart(p, *o)));
            for at in [first, second].into_iter().flatten() {
                let up = plan_head::site(c, h, at, 3, plan_head::MAIN).base + 0.27;
                out.push((d, at.x, up, plan_head::SLIM, format!("{:?}", h.role)));
            }
        } else {
            let tunnel = c.tunnel(d);
            let low = tunnel || h.control == Control::Mixed || h.role == SignalRole::Route;
            let top = if h.role == SignalRole::Circuit {
                1.88
            } else if low {
                2.74
            } else {
                3.8
            };
            let margin = if tunnel { 0.27 } else { 0.231 };
            let up = if h.reverse { c.beside(d) } else { 0. };
            let x = post_position(c, d, h.reverse, margin, top, false);
            out.extend(x.map(|x| (d, x, up, margin, format!("{:?}", h.role))));
            if four && gyeongin_road(c, d, false).is_some() {
                let other = post_position(c, d, h.reverse, 0.231, top, true).filter(|o| x.is_none_or(|x| (o - x).abs() > 0.6));
                if gyeongin_road(c, d, true).is_some() && x.is_some() {
                    out.extend(other.map(|x| (d, x, up, 0.231, format!("second {:?}", h.role))));
                }
            }
        }
    }
    out
}

#[test]
fn signals_of_every_line_keep_off_every_road() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let keys: Vec<String> = seoul_network(&db).iter().map(|l| l.code.to_string()).collect();
    let keys: Vec<&str> = keys.iter().map(|k| &**k).collect();
    let (mut wrong, mut count) = (vec![], 0);
    for c in courses(&keys).iter().flatten() {
        // `wayside.rs` draws nothing elsewhere.
        if !c.line.code.starts_with('K') || c.line.code == "Kp" {
            continue;
        }
        let mut heads = planned_heads(c);
        heads.extend(sites(c, 0., c.length).into_iter().map(|s| (s.d, s.x, s.base + 0.27, half(&s), format!("{:?}", s.kind))));
        heads.extend(gyeyang::heads(c).into_iter().map(|h| (h.signal.d, h.x, h.up, gyeyang::BOX / 2., "two lamps".to_string())));
        for (d, x, up, half, what) in heads {
            count += 1;
            let room = c.line.train.width / 2. + half - 1e-6;
            let near = plan_head::roads(c, d, up).into_iter().min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()));
            if let Some(road) = near.filter(|road| (road - x).abs() < room) {
                wrong.push(format!("{} {:+} {d:.1} {what}: {x:.2}, road at {road:.2}, {:.2} m of {room:.2}", c.line.code, c.dir, (road - x).abs()));
            }
        }
    }
    println!("{count} heads of {} lines", keys.len());
    assert!(count > 0 && wrong.is_empty(), "{} of {count}: {wrong:#?}", wrong.len());
}
