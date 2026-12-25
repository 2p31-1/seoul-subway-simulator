//! What the signals cost and where they came to stand, for reading and not a check.
//! `cargo test -p seoul-port --release --lib -- --ignored --nocapture first_signals_of_every_line`
//! `LINES=K1,Kc` measures only those, `LANES=1` as in `seoul/map/mod.rs`.
//!
//! The land is not loaded here, so sidings that come from the map are missing. In the
//! app the signals are worked out a second time once it is there.
use super::*;
use crate::seoul::network::{Database, departure, seoul_network};
use std::collections::BTreeMap;

const LINES: [&str; 12] = ["K1", "K1S", "K1D", "K1G", "K4", "Kd", "Kc", "KcS", "Kf", "KfG", "Kh", "Ki"];

/// Milliseconds this thread has computed, whatever else the machine does.
fn spent() -> f64 {
    unsafe extern "C" {
        fn clock_gettime_nsec_np(clock: i32) -> u64;
    }
    const CLOCK_THREAD_CPUTIME_ID: i32 = 16;
    unsafe { clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID) as f64 / 1e6 }
}
fn timed<T>(work: impl FnOnce() -> T) -> (f64, T) {
    let start = spent();
    let out = work();
    (spent() - start, out)
}

/// One line for each station with signals: how many, and how far from its middle
/// along the course. `>` is for trains along the course and `<` for those against it.
fn list(c: &Arc<Course>, all: &[Site]) {
    let mut near: BTreeMap<usize, Vec<&Site>> = BTreeMap::new();
    for site in all {
        near.entry(c.nearest(site.d).index).or_default().push(site);
    }
    for (i, sites) in near {
        let st = &c.stations[i];
        let row = table::row(&c.line.code, &st.stop.name).is_some();
        println!("  {} {}{}: {} heads", st.stop.code, st.stop.name, if row { "" } else { " (not in the table)" }, sites.len());
        for site in sites {
            let way = if site.dir > 0. { '>' } else { '<' };
            println!(
                "    {way} {:+8.1} m, x {:+6.2}, low {:4.2}, {:?} {:?} {:?}",
                site.d - st.d,
                site.x,
                site.low,
                site.kind,
                site.mount,
                site.control
            );
        }
    }
}
/// The homes ahead of the player that stand beyond a facing point of their station. A
/// train has already taken its way there, so they cannot show it.
fn late_homes(c: &Arc<Course>) -> (usize, Vec<String>) {
    let (mut homes, mut late) = (0, vec![]);
    for (h, _) in mains(c) {
        if h.reverse || h.role != SignalRole::Home || c.tunnel(h.d) {
            continue;
        }
        homes += 1;
        let st = &c.stations[h.station];
        let points = turnouts_between(c, h.d - 400., h.d);
        let passed: Vec<String> = points.iter().filter(|t| t.frog > t.toe && t.toe < h.d).map(|t| format!("{:.0}", h.d - t.toe)).collect();
        if !passed.is_empty() {
            late.push(format!("{} {:.0} m before the stop, points {} m behind it", st.stop.name, st.d - h.d, passed.join(", ")));
        }
    }
    (homes, late)
}

#[test]
#[ignore = "measures"]
fn first_signals_of_every_line() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let network = seoul_network(&db);
    let only = std::env::var("LINES").ok();
    let wanted = |key: &str| only.as_ref().is_none_or(|list| list.split(',').any(|k| k == key));
    let mut total = 0.;
    for key in LINES.into_iter().filter(|key| wanted(key)) {
        let line = network.iter().find(|l| l.code == key).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let (made, c) = timed(|| {
                let (plan, tracks) = departure(&db, key, start, dir, None, None);
                Arc::new(Course::new(&plan.line, dir, &tracks))
            });
            let (planned, _) = timed(|| WaysidePlan::of(&c));
            // Lines beside this one are read for the first time in here. Those measured
            // earlier have left them ready.
            let (first, all) = timed(|| sites(&c, -200., c.length + 200.));
            let (again, _) = timed(|| sites(&c, -200., c.length + 200.));
            total += first;
            println!(
                "{key} {dir:+}: {} heads over {:.1} km, {}. {first:.1} ms at first, {again:.3} ms again (course {made:.1} ms, plan {planned:.1} ms)",
                all.len(),
                c.length / 1000.,
                if c.track.lane.is_some() { "on the course of the other direction" } else { "on a course of its own" },
            );
            list(&c, &all);
            println!("  {} signals show the way", fans(&c).len());
            let (homes, late) = late_homes(&c);
            println!("  {} of {homes} homes stand beyond a facing point", late.len());
            for home in late {
                println!("    {home}");
            }
        }
    }
    println!("{total:.0} ms in all");
}
