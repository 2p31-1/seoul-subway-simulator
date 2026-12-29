//! Keeps the pictures coming at the speed of the screen: takes steps down
//! [`LADDER`] when the GPU comes close to its limit or the device is hot,
//! and goes back up when there is room to spare. Also words the reading
//! below the frame counter.
//!
//! 50 pictures a second is what must never be missed, not what is aimed at.
//! A screen of 60 Hz shows a picture that is late twice, so the steps are
//! taken by the time of the GPU, before any picture is late.
use seoul_render::grade::{Grade, LADDER, Step};

/// Milliseconds between two pictures from which one counts as late. A
/// screen of 60 Hz then shows the last one twice.
const LATE: f64 = 22.;
/// Of the time looked at, in milliseconds.
const WINDOW: f64 = 500.;
/// The GPU's milliseconds from which a picture is close to being late, and
/// from which each one is. Not lower: a GPU with little to do slows its
/// clock, and its pictures then take longer than they have to.
const CLOSE: f64 = 15.;
const FULL: f64 = 16.7;
/// This part of the pictures being close twice in a row, or over the limit
/// once, takes a step.
const MANY: f64 = 0.1;
/// More late pictures than this are too many where the GPU's time is not
/// known.
const LOST: f64 = 0.05;
/// What a picture may take one step up. With less room than `SPARE` it is
/// tried `PATIENCE` times later.
const SPARE: f64 = 12.5;
const TIGHT: f64 = 14.;
const PATIENCE: f64 = 6.;
/// The CPU's milliseconds from which a picture leaves too little for the
/// GPU, and those from which there is room again.
const BUSY: f64 = 9.;
const CALM: f64 = 6.;
/// Milliseconds without trouble before a step up, and the longest wait
/// after tries that failed.
const REST: f64 = 10_000.;
const LONGEST: f64 = 240_000.;
/// A step up has failed if it has to be taken back this soon.
const TRIAL: f64 = 20_000.;
/// A picture this late is a hitch: below 50 a second for a moment.
const HITCH: f64 = 20.;

/// `NSProcessInfoThermalState`
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Heat {
    #[default]
    Nominal,
    Fair,
    Serious,
    Critical,
}
impl Heat {
    pub fn read() -> Self {
        use crate::audio::apple::{Id, class, msg};
        // SAFETY: the process info is a singleton that may be read on any
        // thread, and `thermalState` is an NSInteger.
        let state = unsafe {
            let info = msg!(class("NSProcessInfo\0"), "processInfo"; Id);
            msg!(info, "thermalState"; isize)
        };
        match state {
            0 => Self::Nominal,
            1 => Self::Fair,
            2 => Self::Serious,
            _ => Self::Critical,
        }
    }
    fn name(self) -> &'static str {
        ["보통", "조금 높음", "높음", "매우 높음"][self as usize]
    }
    /// The highest step that a device as hot as this may use. It would only
    /// get hotter until the system slows it down.
    fn floor(self) -> usize {
        [0, 0, 3, 5][self as usize]
    }
}

/// What a picture has cost. The GPU's time comes some pictures late, or
/// never where it cannot be measured.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cost {
    pub cpu: f64,
    pub gpu: Option<f64>,
}

#[derive(Debug)]
pub struct Pace {
    /// How many times longer than usual a drawn picture may take. More than 1
    /// where every other picture of the screen is made and not drawn.
    pub part: f64,
    level: usize,
    heat: Heat,
    last: Option<f64>,
    /// Of the current window: its length, pictures and late ones, and the
    /// GPU's times.
    span: f64,
    count: u32,
    late: u32,
    gpu: Vec<f64>,
    cpu: Vec<f64>,
    /// The CPU has too much to do, and how long it has been calm since.
    busy: bool,
    calm: f64,
    /// The window before was close to the limit as well.
    again: bool,
    /// Milliseconds without trouble, and how many it takes.
    quiet: f64,
    rest: f64,
    /// The longest time of the GPU since then, without the odd picture.
    peak: f64,
    /// When the last step up was.
    tried: Option<f64>,
    reading: Reading,
}
impl Default for Pace {
    fn default() -> Self {
        Self {
            part: 1.,
            level: 0,
            heat: Heat::Nominal,
            last: None,
            span: 0.,
            count: 0,
            late: 0,
            gpu: Vec::new(),
            cpu: Vec::new(),
            busy: false,
            calm: 0.,
            again: false,
            quiet: 0.,
            rest: REST,
            peak: 0.,
            tried: None,
            reading: Reading::default(),
        }
    }
}
impl Pace {
    pub fn step(&self) -> Step {
        let step = LADDER[self.level];
        if !self.busy {
            return step;
        }
        // Fewer views and objects help the CPU. Fewer pixels do not.
        let Grade { reflections, far, .. } = step.grade;
        Step { grade: Grade { reflections: reflections.max(1), far: far.max(1), ..step.grade }, ..step }
    }
    fn clear(&mut self) {
        (self.span, self.count, self.late) = (0., 0, 0);
        self.gpu.clear();
        self.cpu.clear();
    }
    /// A picture of a running trip is about to be drawn at `now` ms. `last`
    /// is what the one before has cost. Without `adapt` it only measures.
    pub fn picture(&mut self, now: f64, last: Cost, adapt: bool) {
        let Some(dt) = self.last.replace(now).map(|before| now - before) else { return };
        // The app was away, or a scene has just been opened.
        if !(0. ..=250.).contains(&dt) {
            self.clear();
            self.again = false;
            return;
        }
        self.reading.add(now, dt, last);
        if !adapt {
            (self.level, self.busy) = (0, false);
            return;
        }
        self.span += dt;
        self.count += 1;
        let (dt, last) = (dt / self.part, Cost { cpu: last.cpu / self.part, gpu: last.gpu.map(|ms| ms / self.part) });
        self.gpu.extend(last.gpu);
        self.cpu.push(last.cpu);
        // Fewer pixels do not help a picture that waited for the CPU.
        if dt > LATE && last.cpu < 12. {
            self.late += 1;
        }
        if self.span < WINDOW {
            return;
        }
        self.heat = Heat::read();
        self.judge(now);
    }
    fn judge(&mut self, now: f64) {
        self.gpu.sort_by(f64::total_cmp);
        let known = !self.gpu.is_empty();
        let part = |limit: f64| self.gpu.iter().filter(|ms| **ms > limit).count() as f64 / self.gpu.len().max(1) as f64;
        let late = f64::from(self.late) / f64::from(self.count.max(1));
        // Pictures that are late although the GPU has time to spare: the
        // system shows fewer, or something else is in the way.
        let over = if known { part(FULL) > MANY } else { late > LOST };
        let close = over || part(CLOSE) > MANY;
        let high = self.gpu.get(self.gpu.len() * 9 / 10).copied().unwrap_or(0.);
        let span = self.span;
        let part = |limit: f64| self.cpu.iter().filter(|ms| **ms > limit).count() as f64 / self.cpu.len().max(1) as f64;
        if part(BUSY) > MANY {
            (self.busy, self.calm) = (true, 0.);
        } else if self.busy {
            self.calm = if part(CALM) > MANY { 0. } else { self.calm + span };
            self.busy = self.calm < REST;
        }
        self.clear();
        let floor = self.heat.floor();
        if over || close && self.again || self.level < floor {
            if close && self.tried.take().is_some_and(|at| now - at < TRIAL) {
                self.rest = (self.rest * 2.).min(LONGEST);
            }
            (self.again, self.quiet, self.peak) = (false, 0., 0.);
            self.level = (self.level + 1).min(LADDER.len() - 1);
            return;
        }
        self.again = close;
        if close {
            (self.quiet, self.peak) = (0., 0.);
        } else {
            self.quiet += span;
            self.peak = self.peak.max(high);
        }
        if self.tried.is_some_and(|at| now - at >= TRIAL) {
            (self.tried, self.rest) = (None, REST);
        }
        if self.level > floor && self.quiet >= self.rest {
            // What the step above would take: all of the time goes with the
            // pixels at worst, and an effect that comes back is among them.
            let (here, above) = (LADDER[self.level].scale, LADDER[self.level - 1].scale);
            let need = self.peak * (above / here).powi(2);
            if need < SPARE || need < TIGHT && self.quiet >= self.rest * PATIENCE {
                self.level -= 1;
                (self.quiet, self.peak) = (0., 0.);
                self.tried = Some(now);
            } else if self.quiet >= self.rest * PATIENCE {
                // One heavy place must not be held against the next ones.
                (self.quiet, self.peak) = (0., 0.);
            }
        }
    }
    /// Lines for the debug mode, new every second.
    pub fn lines(&mut self, adapts: bool, size: [u32; 2]) -> Option<Vec<String>> {
        let r = self.reading.due(self.part)?;
        let grade = if adapts { format!("자동 {}/{}{}", self.level, LADDER.len() - 1, if self.busy { "+CPU" } else { "" }) } else { "고정".into() };
        let gpu = r.gpu.map_or("—".into(), |ms| format!("{ms:.1}"));
        let left = left().map_or(String::new(), |b| format!(" (남음 {} MB)", b >> 20));
        Some(vec![
            format!("프레임 95% {:.1} · 99% {:.1} · 최대 {:.0} ms", r.frame, r.rare, r.most),
            format!("20 ms 넘음 {}/{} · GPU 95% {gpu} · CPU 99% {:.1} ms", r.hitches, r.count, r.cpu),
            format!("화질 {grade} · {}×{}", size[0], size[1]),
            format!("발열 {} · 메모리 {} MB{left}", Heat::read().name(), footprint() >> 20),
        ])
    }
}

/// The last pictures: the interval before each, and its cost.
#[derive(Debug, Default)]
struct Reading {
    frames: std::collections::VecDeque<(f64, f64, Cost)>,
    shown: f64,
}
struct Summary {
    frame: f64,
    /// 99 of 100 are faster.
    rare: f64,
    hitches: usize,
    count: usize,
    most: f64,
    cpu: f64,
    gpu: Option<f64>,
}
impl Reading {
    /// Ten seconds of them.
    const KEPT: f64 = 10_000.;
    fn add(&mut self, now: f64, dt: f64, cost: Cost) {
        self.frames.push_back((now, dt, cost));
        while self.frames.front().is_some_and(|f| now - f.0 > Self::KEPT) {
            self.frames.pop_front();
        }
    }
    /// A picture may take `part` times longer than usual.
    fn due(&mut self, part: f64) -> Option<Summary> {
        let now = self.frames.back()?.0;
        if now - self.shown < 1000. {
            return None;
        }
        self.shown = now;
        let high = |list: &mut Vec<f64>, q: f64| {
            list.sort_by(f64::total_cmp);
            list.get(((list.len().max(1) - 1) as f64 * q).round() as usize).copied()
        };
        let mut frame: Vec<f64> = self.frames.iter().map(|f| f.1).collect();
        let mut cpu = self.frames.iter().map(|f| f.2.cpu).collect();
        let mut gpu = self.frames.iter().filter_map(|f| f.2.gpu).collect();
        Some(Summary {
            frame: high(&mut frame, 0.95)?,
            rare: high(&mut frame, 0.99)?,
            hitches: frame.iter().filter(|ms| **ms > HITCH * part).count(),
            count: frame.len(),
            most: *frame.last()?,
            cpu: high(&mut cpu, 0.99)?,
            gpu: high(&mut gpu, 0.95),
        })
    }
}

/// Bytes the system counts for this process, with what the GPU uses. iOS
/// ends an app by this number.
pub fn footprint() -> u64 {
    unsafe extern "C" {
        static mach_task_self_: u32;
        fn task_info(task: u32, flavor: u32, out: *mut u32, count: *mut u32) -> i32;
    }
    const TASK_VM_INFO: u32 = 22;
    // `phys_footprint` is the 19th of the 8-byte fields, where the first
    // revision of the structure ends.
    let (mut info, mut count) = ([0u64; 19], 38);
    // SAFETY: `count` tells how many 4-byte words fit.
    let done = unsafe { task_info(mach_task_self_, TASK_VM_INFO, info.as_mut_ptr().cast(), &mut count) };
    if done == 0 { info[18] } else { 0 }
}
/// Bytes until iOS ends the app.
pub fn left() -> Option<u64> {
    #[cfg(target_os = "ios")]
    {
        unsafe extern "C" {
            fn os_proc_available_memory() -> usize;
        }
        // SAFETY: only reads a number of this process.
        Some(unsafe { os_proc_available_memory() } as u64).filter(|b| *b > 0)
    }
    #[cfg(not(target_os = "ios"))]
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs for `seconds` on a screen of 60 Hz with a GPU that takes
    /// `need(scale)` ms, and gives the part of late pictures.
    fn ride(pace: &mut Pace, now: &mut f64, seconds: f64, need: impl Fn(f64) -> f64) -> f64 {
        let (end, mut late, mut all, mut behind) = (*now + seconds * 1e3, 0., 0., 0.);
        while *now < end {
            let gpu = need(pace.step().scale);
            // What does not fit is carried over until a refresh is missed.
            behind += (gpu - 1e3 / 60.).max(0.);
            let missed = behind >= 1e3 / 60.;
            if missed {
                behind -= 1e3 / 60.;
            }
            *now += if missed { 2e3 } else { 1e3 } / 60.;
            late += f64::from(u8::from(missed));
            all += 1.;
            let judged = pace.level;
            pace.picture(*now, Cost { cpu: 3., gpu: Some(gpu) }, true);
            assert!(pace.level.abs_diff(judged) <= 1);
        }
        late / all
    }

    #[test]
    fn it_moves_before_a_picture_is_late() {
        let (mut pace, mut now) = (Pace::default(), 1.);
        // A heavier place comes near, a tenth of a millisecond at a time.
        for k in 0..100 {
            let full = 12. + f64::from(k) * 0.1;
            assert_eq!(ride(&mut pace, &mut now, 1., |s| 2. + (full - 2.) * s * s), 0., "{full}");
        }
        assert!(pace.level > 0);
        // It does not go up and down while the place stays as heavy.
        let (mut moves, mut level) = (0, pace.level);
        for _ in 0..600 {
            assert_eq!(ride(&mut pace, &mut now, 1., |s| 2. + 20. * s * s), 0.);
            moves += u32::from(level != pace.level);
            level = pace.level;
        }
        assert!(moves <= 2, "{moves}");
    }

    #[test]
    fn a_fast_device_keeps_the_full_picture() {
        let (mut pace, mut now) = (Pace::default(), 1.);
        assert_eq!(ride(&mut pace, &mut now, 60., |s| 14. * s * s), 0.);
        assert_eq!(pace.level, 0);
        // One hitch, and a pause.
        now += 60.;
        pace.picture(now, Cost::default(), true);
        now += 9000.;
        ride(&mut pace, &mut now, 5., |s| 14. * s * s);
        assert_eq!(pace.level, 0);
    }

    #[test]
    fn a_slow_gpu_gets_fewer_pixels_and_does_not_waver() {
        let (mut pace, mut now) = (Pace::default(), 1.);
        let need = |s: f64| 3. + 18. * s * s;
        ride(&mut pace, &mut now, 20., need);
        assert!(need(pace.step().scale) <= CLOSE, "{}", pace.level);
        // It tries now and then, but ever more rarely.
        let late = ride(&mut pace, &mut now, 600., need);
        assert!(late < 0.001, "{late}");
        // Cooled down.
        ride(&mut pace, &mut now, 900., |s| 9. * s * s);
        assert_eq!(pace.level, 0);
    }

    #[test]
    fn slow_pictures_that_are_not_the_fault_of_the_gpu_change_nothing() {
        let (mut pace, mut now) = (Pace::default(), 1.);
        for cost in [Cost { cpu: 3., gpu: Some(6.) }, Cost { cpu: 30., gpu: None }] {
            for _ in 0..600 {
                now += 33.3;
                pace.picture(now, cost, true);
            }
            assert_eq!(pace.level, 0);
        }
        // Without a measurement of the GPU it is taken to be the reason.
        for _ in 0..200 {
            now += 33.3;
            pace.picture(now, Cost { cpu: 3., gpu: None }, true);
        }
        assert!(pace.level > 0);
        // A quality the player has chosen stays.
        now += 33.3;
        pace.picture(now, Cost::default(), false);
        assert_eq!(pace.level, 0);
    }

    #[test]
    fn half_as_many_pictures_may_take_twice_as_long() {
        for (part, steady) in [(1., false), (2., true)] {
            let (mut pace, mut now) = (Pace { part, ..Pace::default() }, 1.);
            for _ in 0..300 {
                now += 1e3 / 30.;
                pace.picture(now, Cost { cpu: 11., gpu: Some(24.) }, true);
            }
            assert_eq!(pace.step() == LADDER[0], steady, "{part}");
        }
    }

    #[test]
    fn a_busy_cpu_gets_fewer_objects_and_all_pixels() {
        let (mut pace, mut now) = (Pace::default(), 1.);
        let mut run = |pace: &mut Pace, cpu, seconds: u32| {
            for _ in 0..seconds * 60 {
                now += 1e3 / 60.;
                pace.picture(now, Cost { cpu, gpu: Some(8.) }, true);
            }
        };
        run(&mut pace, 4., 5);
        assert_eq!(pace.step(), LADDER[0]);
        run(&mut pace, 11., 2);
        assert_eq!(pace.step(), Step { scale: 1., grade: Grade { reflections: 1, far: 1, ..Grade::default() } });
        // Not calm enough yet, then it is.
        run(&mut pace, 7., 30);
        assert!(pace.busy);
        run(&mut pace, 4., 12);
        assert_eq!(pace.step(), LADDER[0]);
    }

    #[test]
    fn a_hot_device_works_less_and_recovers() {
        let mut pace = Pace::default();
        let mut now = 1.;
        let mut judge = |pace: &mut Pace, heat, times| {
            pace.heat = heat;
            for _ in 0..times {
                now += WINDOW;
                (pace.span, pace.count) = (WINDOW, 30);
                pace.judge(now);
            }
        };
        judge(&mut pace, Heat::Serious, 2);
        assert_eq!(pace.level, 2);
        judge(&mut pace, Heat::Serious, 50);
        assert_eq!(pace.level, 3);
        judge(&mut pace, Heat::Critical, 50);
        assert_eq!(pace.level, 5);
        judge(&mut pace, Heat::Fair, 200);
        assert_eq!(pace.level, 0);
    }

    #[test]
    fn the_reading_shows_the_slow_end() {
        let (mut pace, mut now) = (Pace::default(), 0.);
        for k in 0..100 {
            now += if k % 10 == 0 { 33. } else { 16. };
            pace.picture(now, Cost { cpu: 4., gpu: Some(11.) }, true);
        }
        let text = pace.lines(true, [682, 1482]).unwrap().join("\n");
        assert!(text.contains("95% 33.0 · 99% 33.0") && text.contains("20 ms 넘음 9/99") && text.contains("GPU 95% 11.0") && text.contains("682×1482"), "{text}");
        assert!(pace.lines(true, [1, 1]).is_none());
        // What this test itself uses.
        assert!((1 << 20..1 << 34).contains(&footprint()));
    }
}
