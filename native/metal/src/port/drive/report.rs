//! What control knows of the trains around the player, read from the signals
//! themselves. drive/asking.rs puts it into words.
use super::{Body, Cause, ME, SPECIAL, Signals, State};

/// Another train as control sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neighbour {
    /// By `signal_trains`, or by `intercity_paths` for an intercity train.
    pub id: usize,
    pub intercity: bool,
    pub at: f64,
    /// Metres of empty track between the two, less than zero behind.
    pub gap: f64,
    pub v: f64,
    /// Seconds until it is to leave, while it stands at a station.
    pub leaves: Option<f64>,
}

impl Signals {
    fn row(&self, r: usize) -> Neighbour {
        let (t, me) = (&self.others[r], &self.others[ME]);
        let standing = matches!(t.state, State::Standing | State::Waiting);
        // One that has not begun leaves by the timetable.
        let row = &self.plan.rows[r];
        let leave = if t.state == State::Waiting { row.times[row.first].map_or(t.leave, |x| x.dep) } else { t.leave };
        Neighbour {
            id: row.id,
            intercity: false,
            at: t.at,
            gap: t.at - me.at - 2. * self.plan.half,
            v: t.v,
            leaves: standing.then_some((leave - self.clock).max(0.)),
        }
    }
    fn next_guest(&self) -> Option<Neighbour> {
        let me = Body { at: self.others[ME].at, half: self.plan.half };
        let (id, body, v, leave) = self.guests.as_ref()?.next(me)?;
        let gap = body.at - body.half - me.at - me.half;
        Some(Neighbour { id, intercity: true, at: body.at, gap, v, leaves: leave.map(|t| (t - self.clock).max(0.)) })
    }
    /// The next train on this road, of whatever kind.
    pub fn next_ahead(&self) -> Option<Neighbour> {
        let (at, rows) = (self.others[ME].at, 1..self.others.len());
        let own = self.ahead().and_then(|(id, _)| rows.into_iter().find(|&r| self.plan.rows[r].id == id && self.others[r].at > at));
        own.map(|r| self.row(r)).into_iter().chain(self.next_guest()).min_by(|a, b| a.at.total_cmp(&b.at))
    }
    /// The train that keeps the signal ahead at stop.
    pub fn blocker(&self) -> Option<Neighbour> {
        match self.cab.cause {
            Cause::Clear | Cause::Fault | Cause::Points => None,
            Cause::Guest => self.next_guest(),
            Cause::GuestPasses => self.passer().map(|p| p.1),
            _ => self.cab.who.map(|r| self.row(r)).or_else(|| self.next_ahead()),
        }
    }
    /// The next station where the player lets a train pass: its place on the
    /// course, that train and in how many seconds it comes. The train is
    /// missing where the timetable has a long stop and nobody is known.
    pub fn stop_to_let_pass(&self) -> Option<(usize, Option<(Neighbour, f64)>)> {
        let (plan, me) = (&*self.plan, &self.others[ME]);
        let first = plan.section(me.at);
        let first = if me.at > plan.d[first] + 40. { first + 1 } else { first };
        (first..plan.rows[ME].last).find_map(|s| {
            let long = plan.waits(ME, s);
            if !long && !plan.passed(ME, s) {
                return None;
            }
            let was = |r: usize| plan.lists.get(s.wrapping_sub(1)).and_then(|l| l.iter().position(|&o| o == r));
            let own = plan.before(ME, s).filter(|&o| plan.passed(ME, s) && was(o) > was(ME)).filter_map(|o| {
                let (t, row) = (&self.others[o], &plan.rows[o]);
                if t.state == State::Done || t.at > plan.d[s] + 2. * plan.half {
                    return None;
                }
                // As late as it is at its next stop.
                let next = row.times[t.station]?;
                let late = match t.state {
                    State::Running => self.clock + (plan.d[t.station] - t.at) / t.v.max(8.) - next.arr,
                    State::Standing => t.leave - next.dep,
                    _ => 0.,
                };
                Some((self.row(o), (row.times[s]?.arr + late.max(0.) - self.clock).max(0.)))
            });
            // How long the timetable has it stand, with some time to spare.
            let stay = plan.rows[ME].times[s].map_or(0., |t| (t.dep - self.clock).max(0.) + 240.);
            let guest = self.guests.as_ref().filter(|_| long).and_then(|g| {
                let (id, t) = g.due(plan.d[s], self.clock, stay)?;
                let since = plan.rows[ME].times[s].map_or(0., |t| t.arr - self.clock - 60.);
                (t >= since).then_some((Neighbour { id, intercity: true, at: f64::NAN, gap: f64::NAN, v: 0., leaves: None }, t))
            });
            Some((s, own.chain(guest).min_by(|a, b| a.1.total_cmp(&b.1))))
        })
    }
    fn passer(&self) -> Option<(usize, Neighbour)> {
        self.stop_to_let_pass().and_then(|(s, who)| Some((s, who?.0)))
    }
    /// The stop signal before which the train stands: where it is and where
    /// the next one is, if the track between them is empty.
    pub fn section_free(&self) -> Option<[f64; 2]> {
        let front = self.others[ME].at + self.plan.half;
        let i = self.plan.heads.partition_point(|h| h.d <= front);
        let (red, next) = (self.plan.heads.get(i)?.d, self.plan.heads.get(i + 1)?.d);
        let safe = matches!(self.cab.cause, Cause::Train | Cause::Guest | Cause::Fault);
        // 간선열차가 먼저 들어올 합류점이 그 사이에 있으면 비어 있어도 보내지 않는다.
        let safe = safe && self.guests_of(ME).and_then(|g| g.claimed(front)).is_none_or(|join| join > next + 20.);
        (safe && self.cab.gap > next - front + 20.).then_some([red, next])
    }
    /// Whether the train stands before a stop signal beside the track.
    pub fn at_red(&self) -> bool {
        self.wayside() && self.others[ME].v == 0. && !self.cab.special && self.cab.free < 60.
    }
    /// Let the train past the stop signal before it, at 15 km/h up to the next
    /// one, which holds again. Tells how far. None while a train is there.
    pub(crate) fn grant(&mut self) -> Option<f64> {
        if !self.at_red() {
            return None;
        }
        let [red, next] = self.section_free()?;
        if let Some((i, open)) = &mut self.fault
            && self.plan.heads[*i].d == red
        {
            *open = true;
        }
        (self.cab.special, self.cab.granted, self.cab.special_to) = (true, true, next);
        Some(next)
    }
    /// km/h past a stop signal.
    pub const SPECIAL: f64 = SPECIAL;
}
