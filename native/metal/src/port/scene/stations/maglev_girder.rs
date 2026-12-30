//! `src/scene/stations/maglev-girder.ts`.
use super::maglev_hall::{SHELL_FLOOR, in_shell};
use super::maglev_switch::maglev_switch;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::rail_ground::{grid_start, rail_decks, rail_foot, rail_pier_site};
use crate::scene::turnout::Axis;
use crate::scene::way::gap_at;

/// Airport maglev between stations: a slim box girder under each track, open
/// between them and without parapets, on round piers with a common head. Read
/// from cab frames 55597, 55599, 55601 and 55587 and photo 52922. Depth, pier
/// size and the 25 m pitch are estimates.
pub fn maglev_viaduct(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let decks = rail_decks(c);
    let span = decks.first();
    let (pale, top, low) = (0xb9b8b1, 0xc3c2bb, -2.02);
    let far = |d: f64| gap_at(c, d);
    let axes: [Axis; 2] = [&|_| 0., &far];
    for axis in axes {
        let along = || Sweep { shift: Some(axis), ..Sweep::default() };
        let girder = [
            P(-1.06, -0.56), P(-1.06, -0.86), P(-0.8, -1.12), P(-0.72, low), P(0.72, low), P(0.8, -1.12), P(1.06, -0.86), P(1.06, -0.56),
        ];
        b.sweep_with(Mat::CEMENT, a, z, &girder, pale, 1.8, 4., along());
        b.sweep_with(Mat::CEMENT, a, z, &[P(-1.06, -0.56), P(-0.68, -0.56)], top, 1.8, 4., along());
        b.sweep_with(Mat::CEMENT, a, z, &[P(0.68, -0.56), P(1.06, -0.56)], top, 1.8, 4., along());
        for d in [a, z] {
            if span.is_some_and(|s| d == s.a || d == s.z) {
                b.box_(Mat::CEMENT, d, axis(d), -1.28, 1.9, 1.44, 0.12, pale);
            }
        }
    }
    maglev_switch(b, a, z);
    let centre = |d: f64| gap_at(c, d) / 2.;
    let middle: [Axis; 1] = [&centre];
    let pitch = 25.;
    let start = grid_start(c, pitch);
    let mut i = js::floor((a - 13. - start) / pitch);
    while i * pitch + start < z + 13. {
        let at = i * pitch + start;
        i += 1.;
        let wide = gap_at(c, at) > 7.;
        // Where the tracks part, near Terminal 1, each girder has its own pier.
        let piers: &[Axis] = if wide { &axes } else { &middle };
        for axis in piers {
            let Some(site) = rail_pier_site(c, at, axis, &[0.]).filter(|s| s.d >= a && s.d < z) else { continue };
            let (d, posts) = (site.d, site.posts);
            let x = axis(d);
            // Under a station the piers end below the ticket hall.
            if in_shell(c, d) {
                for at in posts {
                    let foot = js::min(SHELL_FLOOR - 0.6, rail_foot(c, d, x + at, -16., 1.4, 1.4));
                    b.pole(Mat::COLUMN, d, x + at, (foot + SHELL_FLOOR) / 2., 0.72, SHELL_FLOOR - foot, 0xaeada6);
                }
                continue;
            }
            let reach = if wide { 1. } else { centre(d) + 1. };
            let left = js::min(x - reach, x + posts[0] - 0.8);
            let right = js::max(x + reach, x + posts[posts.len() - 1] + 0.8);
            b.box_(Mat::CEMENT, d, (left + right) / 2., low - 0.35, right - left, 0.7, 1.7, pale);
            for at in posts {
                let top = low - 0.7;
                let foot = js::min(top - 0.6, rail_foot(c, d, x + at, -16., 1.4, 1.4));
                b.box_(Mat::CEMENT, d, x + at, top - 0.25, 2.3, 0.5, 1.6, pale);
                b.pole(Mat::COLUMN, d, x + at, (foot + top) / 2., 0.72, top - foot, 0xaeada6);
                crate::scene::props::placing::guideway_foot(b, d, x + at);
            }
        }
    }
}
