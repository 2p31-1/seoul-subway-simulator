//! Whether an output queue is alive. The system can stop one without a word,
//! still call it running, and accept another start which starts nothing.
//! Only a queue that asks for samples is alive.
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Act {
    Wait,
    /// Start the queue once more.
    Start,
    /// Give it up and open another.
    Open,
}

#[derive(Debug)]
pub(super) struct Watch {
    /// How often the queue had asked at the last look, and since when that
    /// has not changed.
    beats: u32,
    since: Instant,
    /// It was started again and has not asked since.
    nudged: bool,
    /// Queues in a row which never asked or did not open.
    failures: u32,
}

impl Watch {
    pub(super) fn new(now: Instant) -> Self {
        Self { beats: 0, since: now, nudged: false, failures: 0 }
    }

    /// Another queue takes over.
    pub(super) fn opened(&mut self, now: Instant) {
        (self.beats, self.since, self.nudged) = (0, now, false);
        self.failures += 1;
    }

    /// Look at once and try again without the pauses of earlier failures.
    pub(super) fn hurry(&mut self) {
        self.failures = 0;
    }

    /// Seconds since the queue last asked for samples, as far as one looked.
    pub(super) fn silence(&self, now: Instant) -> f64 {
        (now - self.since).as_secs_f64()
    }

    /// `beats` is None without a queue. It counts from 0 for every queue.
    /// `broken` if it can certainly not go on.
    pub(super) fn judge(&mut self, beats: Option<u32>, broken: bool, now: Instant) -> Act {
        // Headphones may take a second to start. Do not hammer a system that
        // has no output to give.
        let patience = Duration::from_secs(2 << self.failures.min(4));
        let quiet = now.saturating_duration_since(self.since);
        let Some(beats) = beats else {
            return if self.failures == 0 || quiet >= patience / 2 { Act::Open } else { Act::Wait };
        };
        if beats != self.beats {
            (self.beats, self.since, self.nudged, self.failures) = (beats, now, false, 0);
        }
        if broken {
            return Act::Open;
        }
        let quiet = now.saturating_duration_since(self.since);
        if self.nudged || beats == 0 {
            return if quiet >= patience { Act::Open } else { Act::Wait };
        }
        if quiet < Duration::from_secs(1) {
            return Act::Wait;
        }
        (self.nudged, self.since) = (true, now);
        Act::Start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Looks sixty times a second, as the display does. `alive` tells whether
    /// the queue asks at that time, given what was done so far.
    fn run(seconds: f64, mut alive: impl FnMut(f64, &[(f64, Act)]) -> Option<bool>) -> Vec<(f64, Act)> {
        let start = Instant::now();
        let mut watch = Watch::new(start);
        watch.opened(start);
        let (mut beats, mut acts) = (0, Vec::new());
        for i in 0..(seconds * 60.) as u32 {
            let t = f64::from(i) / 60.;
            let now = start + Duration::from_secs_f64(t);
            let device = alive(t, &acts);
            beats += u32::from(device == Some(true));
            let act = watch.judge(device.map(|_| beats), false, now);
            if act != Act::Wait {
                acts.push((t, act));
            }
            if act == Act::Open {
                beats = 0;
                watch.opened(now);
            }
        }
        acts
    }

    #[test]
    fn a_queue_that_asks_is_left_alone() {
        assert!(run(600., |_, _| Some(true)).is_empty());
        // Wireless headphones begin late.
        assert!(run(60., |t, _| Some(t > 1.5)).is_empty());
    }

    /// The system calls it running and accepts the start, but nothing plays.
    #[test]
    fn a_dead_queue_is_replaced() {
        let acts = run(60., |t, acts| Some(t < 10. || acts.iter().any(|a| a.1 == Act::Open)));
        assert_eq!(acts.iter().map(|a| a.1).collect::<Vec<_>>(), [Act::Start, Act::Open]);
        assert!(acts[1].0 < 13.1, "{acts:?}");
    }

    #[test]
    fn a_stopped_queue_goes_on_after_a_start() {
        let acts = run(60., |t, acts| Some(t < 10. || !acts.is_empty()));
        assert_eq!(acts.iter().map(|a| a.1).collect::<Vec<_>>(), [Act::Start]);
    }

    /// Without any output it tries less and less often.
    #[test]
    fn it_does_not_hammer_a_system_without_output() {
        for device in [None, Some(false)] {
            let acts = run(600., |_, _| device);
            assert!((15..45).contains(&acts.len()), "{acts:?}");
        }
    }

    /// The clock may not have been looked at for long, e.g. behind a menu.
    #[test]
    fn a_long_absence_is_no_silence() {
        let start = Instant::now();
        let mut watch = Watch::new(start);
        watch.opened(start);
        assert_eq!(watch.judge(Some(9), false, start), Act::Wait);
        assert_eq!(watch.judge(Some(9000), false, start + Duration::from_secs(90)), Act::Wait);
        assert_eq!(watch.judge(Some(9000), true, start + Duration::from_secs(90)), Act::Open);
    }
}
