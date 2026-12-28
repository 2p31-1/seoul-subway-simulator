//! Where people stand and walk in the ticket halls of Line 9.
//!
//! The ways follow the tactile paths of `build_hall`, which its columns and
//! furniture leave free. `every_hall_way_is_free` in tests/every_place.rs walks
//! them. Where people stand is an estimate from what is built there.
use super::concourse::{Hall, free_aisle, gate_span};
use crate::course::{Course, Platform};
use crate::geom::Vector3;
use crate::js;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    /// At a ticket machine.
    Ticket,
    /// At the card adjuster inside the gates.
    Adjust,
    /// Waiting for someone.
    Wait,
    /// Reading the map on the wall.
    Read,
}
/// A place on the floor of the hall, as distance along it and to the right.
pub type Spot = [f64; 2];
#[derive(Clone, Debug)]
pub struct Stand {
    pub at: Spot,
    /// What one looks at there.
    pub to: Spot,
    pub deed: Deed,
}
/// From the head of a flight through the wide gate to a way out.
#[derive(Clone, Debug)]
pub struct Way {
    pub line: Vec<Spot>,
    /// Room for the middle of a person to both sides of the line, but for the
    /// gate, where there is `GATE_ROOM`.
    pub room: f64,
}
pub const GATE_ROOM: f64 = 0.2;
#[derive(Clone, Debug, Default)]
pub struct Places {
    /// Distance along the hall of the fare gates.
    pub gate: f64,
    pub stands: Vec<Stand>,
    pub ways: Vec<Way>,
}
/// The place in the world, on the floor.
pub fn spot(hall: &Hall, c: &Course, [d, x]: Spot) -> Vector3 {
    hall.place(c, d, x, hall.y)
}
/// The way a person at `from` turns to look at `to`.
pub fn facing(from: Vector3, to: Vector3) -> f64 {
    js::atan2(from.x - to.x, from.z - to.z)
}

/// None for halls that are laid out otherwise.
pub fn hall_places(c: &Course, st: &Platform, hall: &Hall) -> Option<Places> {
    if !c.line.code.starts_with("K9") || hall.open.is_some() || hall.doors || hall.moving.is_some() {
        return None;
    }
    let &Hall { gate, z, left, right, well: [_, head], mouths, rear, .. } = hall;
    let [_, end] = gate_span(c, st, hall);
    // The wide gate, as in `build_hall`.
    let lane = end - 0.68;
    let mut ways = vec![];
    for f in &hall.flights {
        // Between the posts before the stairs or one of the escalators.
        let at = |out: f64| if crate::material::WEB_LOOK { f.x } else { super::nine_station::share(hall, f, &st.stop.code, out).walk() };
        let x = at(1.);
        let mut starts = vec![vec![[head + 0.45, x], [head + 2.55, x], [head + 2.55, lane]]];
        if let Some([back, _]) = rear {
            let aside = free_aisle(left, right, &hall.holes(), lane);
            let x = at(-1.);
            starts.push(vec![[back - 0.45, x], [back - 2.55, x], [back - 2.55, aside], [head + 2.55, aside], [head + 2.55, lane]]);
        }
        for start in starts {
            for x in mouths {
                let out = [[gate - 0.9, lane], [gate + 0.9, lane], [z - 3.15, lane], [z - 3.15, x], [z - 0.8, x]];
                let mut line: Vec<Spot> = start.iter().copied().chain(out).collect();
                line.dedup_by(|p, q| js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 0.05);
                ways.push(Way { line, room: 0.3 });
            }
        }
    }
    let mut stands = vec![];
    let mut stand = |at: Spot, to: Spot, deed: Deed| {
        if at[0] > hall.a + 0.6 && at[0] < z - 0.6 {
            stands.push(Stand { at, to, deed });
        }
    };
    let late = st.stop.code.parse::<f64>().is_ok_and(|n| n > 925.);
    let machines: &[f64] = if late { &[3., 3.92, 4.715] } else { &[3., 3.94, 4.88, 5.82] };
    for d in machines {
        stand([gate + d, left + 1.25], [gate + d, left], Deed::Ticket);
    }
    // Measure to the nearest edge of the furniture. Leave 5 cm beyond
    // the 45 cm that settling on the floor needs around a person.
    const ROOM: f64 = 0.5;
    if late {
        const RIM: f64 = 0.32 + 0.66 / 2.; // nine_late::adjuster
        stand([gate - 1.9, left + RIM + ROOM], [gate - 1.9, left], Deed::Adjust);
    }
    // The network maps on both walls.
    stand([gate + 9.6, left + 1.5], [gate + 9.6, left], Deed::Read);
    stand([gate - 4.4, right - 1.5], [gate - 4.4, right], Deed::Read);
    // Between both ways out, and past the gates out of the way of the others.
    let middle = (mouths[0] + mouths[1]) / 2.;
    const SHELF: f64 = 0.56 + 0.14; // k1n_survey::Spot::cabinet on the end wall
    stand([z - (SHELF + ROOM), middle], [gate, middle], Deed::Wait);
    stand([gate + 2.6, js::min(end + 1.1, right - 1.2)], [gate, end - 0.68], Deed::Wait);
    Some(Places { gate, stands, ways })
}
