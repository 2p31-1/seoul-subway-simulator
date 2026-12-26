//! The train radio: orders of the control room out of a small loudspeaker in
//! the cab, and the driver who answers into the handset. The voices are made
//! like those of the PA. `Desk` decides what is said next, on the app thread;
//! `Set` makes it sound like a radio, in the engine. The words come from
//! seoul_port's drive::radio. See docs/seoul-audio.md.
use super::{
    RATE,
    music::{Source, Stream, Tune},
    speech::Speech,
};
use seoul_port::seoul::announcement::{Language, Line, Progress};
use std::{collections::VecDeque, sync::Arc};

mod words;
use words::{Cast, Speaker, cast, spoken};

/// How the radio of a line sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Net {
    /// Analogue: it hisses, and the squelch closes with a burst.
    Vhf,
    /// Digital and narrow, with a tone when the channel is given.
    Trunked,
    /// Digital and wide.
    Lte,
}
impl Net {
    /// By line. LTE-R of lines 2, 4, 5, 9, the airport and Sillim line and the
    /// VHF of line 1 are documented, the others are estimates.
    pub fn of(code: &str) -> Self {
        match code.as_bytes().get(1) {
            Some(b'2' | b'4' | b'5' | b'9' | b'e' | b'n') => Self::Lte,
            Some(b'1' | b'3' | b'c' | b'd' | b'f' | b'h' | b'i') => Self::Vhf,
            _ => Self::Trunked,
        }
    }
}

pub(super) struct Message {
    pub id: u64,
    voice: Arc<Stream>,
    driver: bool,
    /// Played so much slower, and lower.
    pitch: f64,
    net: Net,
}

/// What the game tells with every mix.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reception {
    /// 0 to 1 at the listener's place. At 0 nothing is said.
    pub level: f64,
    pub paused: bool,
    /// Speed of the game.
    pub rate: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Call {
    driver: bool,
    text: String,
}

pub(super) enum Order {
    Say(Message),
    Stop(u64),
}

/// Nobody can follow orders faster than this.
const FASTEST: f64 = 2.;
/// So many seconds more than the PA it waits for a voice which can go through
/// the set, before the system plays the line as it is.
const LONGER: f64 = 2.5;
/// Without a voice for so many seconds the caption has to do.
const PATIENCE: f64 = 8.;
/// So many lines may wait: a call, its answer, the order, the driver who
/// repeats it, and the last word of control.
const BEHIND: usize = 5;

pub(super) struct Desk {
    speech: Speech,
    net: Net,
    waiting: VecDeque<Call>,
    now: Option<(Call, u64, f64)>,
    count: u64,
    /// Lines of the log which were read.
    seen: usize,
    paused: bool,
    rate: f64,
    level: f64,
    /// Of the message which is made.
    pitch: f64,
    /// Of this list of voices.
    voices: Option<(u32, Option<Cast>)>,
    /// The voice of control made nothing: the announcer speaks for both.
    alone: bool,
}

impl Desk {
    pub fn new(mut speech: Speech) -> Self {
        speech.wait_longer(LONGER);
        Self {
            speech,
            net: Net::Trunked,
            waiting: VecDeque::new(),
            now: None,
            count: 0,
            seen: 0,
            paused: false,
            rate: 1.,
            level: 0.,
            pitch: 1.,
            voices: None,
            alone: false,
        }
    }

    pub fn depart(&mut self, code: &str) -> Option<Order> {
        self.net = Net::of(code);
        self.seen = 0;
        self.clear()
    }

    /// Say nothing more.
    pub fn clear(&mut self) -> Option<Order> {
        self.waiting.clear();
        self.stop()
    }
    fn stop(&mut self) -> Option<Order> {
        let (_, id, _) = self.now.take()?;
        self.speech.give_up(id).map(Order::Stop)
    }

    /// The whole log of the radio: whether the driver speaks, and the words.
    pub fn hear<'a>(&mut self, log: impl ExactSizeIterator<Item = (bool, &'a str)>, how: Reception) -> Option<Order> {
        let count = log.len();
        let mut order = None;
        // A new log, or the trip went back.
        if count < self.seen {
            // What is left was heard before.
            self.seen = count;
            order = self.clear();
        }
        (self.paused, self.rate, self.level) = (how.paused, how.rate, how.level);
        if how.level <= 0. || how.rate > FASTEST {
            self.seen = count;
            return self.clear().or(order);
        }
        for (driver, text) in log.skip(self.seen) {
            // Who asks again says the whole order, and need not say it twice.
            if !driver {
                self.waiting.retain(|c| c.driver || !text.ends_with(&*c.text));
            }
            self.waiting.push_back(Call { driver, text: text.into() });
            // Without a voice for long the oldest are forgotten.
            if self.waiting.len() > BEHIND {
                self.waiting.pop_front();
            }
        }
        self.seen = count;
        if how.paused
            && let Some((call, ..)) = &self.now
        {
            // From the beginning when the trip goes on.
            self.waiting.push_front(call.clone());
            return self.stop();
        }
        order
    }

    /// Once for every display frame. `whole` as in `Speech::rendered`.
    pub fn tend(&mut self, now: f64, whole: bool) -> Option<Order> {
        if self.now.is_none() && !self.paused && !self.waiting.is_empty() {
            let cast = self.cast(whole)?;
            let call = self.waiting.pop_front()?;
            let Speaker { id: voice, pitch, pace } = if call.driver { cast.driver } else { cast.control };
            self.pitch = pitch;
            self.count += 1;
            self.speech.speak(&Line {
                id: self.count,
                text: spoken(&call.text),
                voice,
                language: Language::Korean,
                rate: 1.08 * self.rate.max(1.) * pace / pitch,
                // Only of a line which the system plays: `Set` has its own.
                volume: self.level.clamp(0., 1.),
            });
            self.now = Some((call, self.count, now));
        }
        if whole && self.now.is_some() {
            self.speech.finish();
        }
        let tune = self.speech.rendered(whole);
        let failed = self.speech.failures();
        let over = self.speech.heard();
        let (call, id, since) = self.now.as_ref()?;
        if let Some(Tune { id, source: Source::Voice(voice), .. }) = tune {
            return Some(Order::Say(Message { id, voice, driver: call.driver, pitch: self.pitch, net: self.net }));
        }
        let late = now - since > PATIENCE && self.speech.working() == Some(*id);
        // Control has a voice of its own, which this system cannot make.
        let mute = !call.driver && !self.alone && self.speech.missed() && self.voices.as_ref().is_some_and(|v| v.1.as_ref().is_some_and(Cast::two));
        self.alone |= mute;
        if mute && failed.contains(id) {
            // Once more, with the voice of the announcer.
            self.waiting.push_front(call.clone());
            self.now = None;
        } else if failed.contains(id) || over.contains(&(*id, Progress::End)) {
            self.now = None;
        } else if late {
            return self.stop();
        }
        None
    }
    fn cast(&mut self, wait: bool) -> Option<Cast> {
        let lists = self.speech.lists();
        if self.voices.as_ref().is_none_or(|v| v.0 != lists) {
            self.voices = Some((lists, cast(&self.speech.voices(wait)?)));
        }
        let found = self.voices.as_ref()?.1.clone();
        if found.is_none() {
            self.waiting.clear();
        }
        found.map(|cast| if self.alone { cast.alone() } else { cast })
    }

    /// The engine began or ended a message.
    pub fn progress(&mut self, serial: u64, began: bool) {
        if let Some((_, Progress::End)) = self.speech.progress(serial, began) {
            self.now = None;
        }
    }

    /// The app leaves the screen.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn rest(&self) {
        self.speech.rest();
    }
    /// For the information on the screen.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn describe(&self) -> String {
        format!("{} · 크기 {:.0}%", self.speech.tally(), 100. * self.level)
    }

    #[cfg(test)]
    pub fn idle(&self) -> bool {
        self.now.is_none() && self.waiting.is_empty()
    }
}

/// Second-order section, Butterworth.
#[derive(Clone, Copy, Default)]
struct Section {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}
impl Section {
    fn new(hz: f64, high: bool) -> Self {
        let w = std::f64::consts::TAU * hz / f64::from(RATE);
        let (s, c) = w.sin_cos();
        let alpha = s * std::f64::consts::FRAC_1_SQRT_2;
        let n = 1. + alpha;
        let (edge, middle) = if high { ((1. + c) / 2., -1. - c) } else { ((1. - c) / 2., 1. - c) };
        Self { b: [edge / n, middle / n, edge / n], a: [-2. * c / n, (1. - alpha) / n], z: [0.; 2] }
    }
    fn pass(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// The set in the cab with its loudspeaker.
pub(super) struct Set {
    message: Option<Message>,
    /// 0 to 1, and smoothed.
    goal: f64,
    level: f64,
    /// Seconds of the message, and since its voice ended.
    time: f64,
    ended: Option<f64>,
    stopping: bool,
    /// Falls to 0 when a message is broken off.
    gate: f64,
    cursor: f64,
    /// Loudness of the voice, for an even level.
    loud: f64,
    /// The band of the net, twice each, and the loudspeaker.
    band: [Section; 4],
    speaker: [Section; 2],
    seed: i32,
    /// How much the PA makes room.
    pub duck: f64,
}
impl Default for Set {
    fn default() -> Self {
        Self {
            message: None,
            goal: 0.,
            level: 0.,
            time: 0.,
            ended: None,
            stopping: false,
            gate: 1.,
            cursor: 0.,
            loud: 0.,
            band: [Section::default(); 4],
            speaker: [Section::new(280., true), Section::new(6200., false)],
            seed: 24_593,
            duck: 0.,
        }
    }
}

/// At full volume. With the usual settings it is heard over the running train.
const PEAK: f64 = 0.8;
const STEP: f64 = 1. / RATE as f64;

impl Set {
    pub fn set_level(&mut self, level: f64) {
        self.goal = level.clamp(0., 1.);
    }
    /// Returns what it replaces.
    pub fn say(&mut self, message: Message) -> Option<Message> {
        let [low, high] = match message.net {
            _ if message.driver => [110., 9000.],
            Net::Vhf => [320., 2900.],
            Net::Trunked => [260., 3300.],
            Net::Lte => [140., 6400.],
        };
        self.band = [Section::new(low, true), Section::new(low, true), Section::new(high, false), Section::new(high, false)];
        (self.time, self.ended, self.stopping, self.gate) = (0., None, false, 1.);
        (self.cursor, self.loud) = (0., 0.);
        self.message.replace(message)
    }
    pub fn stop(&mut self, id: u64) {
        self.stopping |= self.message.as_ref().is_some_and(|m| m.id == id);
    }

    /// Add to the mix. The message when it is over.
    pub fn mix(&mut self, left: &mut [f32], right: &mut [f32]) -> Option<Message> {
        let block = left.len() as f64 * STEP;
        self.level += (self.goal - self.level) * (1. - (-block * 25.).exp());
        let heard = self.message.is_some() && !self.stopping;
        // Down at once, up again without haste.
        let room = if heard { 0.65 * (self.level / 0.3).min(1.) } else { 0. };
        self.duck += (room - self.duck) * (1. - (-block * if room > self.duck { 14. } else { 4. }).exp());
        if self.duck < 1e-4 {
            self.duck = 0.;
        }
        let message = self.message.take()?;
        let (net, driver, pitch) = (message.net, message.driver, message.pitch);
        // The key is pressed, then the channel opens, then someone speaks.
        let lead = match net {
            Net::Vhf if driver => 0.24,
            Net::Vhf => 0.22,
            Net::Trunked => 0.42,
            Net::Lte => 0.34,
        };
        // Until the squelch closes, and until all is quiet.
        let [open, quiet] = if driver { [0.12, 0.3] } else { [0.16, 0.34] };
        let closed = message.voice.closed();
        let len = message.voice.len();
        for (left, right) in left.iter_mut().zip(right) {
            let t = self.time;
            self.time += STEP;
            if self.stopping {
                self.gate -= STEP / 0.03;
            }
            let after = self.ended.map_or(-1., |end| t - end);
            if self.gate <= 0. || after > quiet {
                return Some(message);
            }
            let mut voice = 0.;
            if t >= lead && self.ended.is_none() {
                let i = self.cursor as usize;
                // Two samples ahead for the curve between them.
                if i + 2 < len {
                    let at = |k: usize| f64::from(message.voice.get(k));
                    voice = cubic([at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2)], self.cursor.fract());
                    self.cursor += pitch;
                } else if closed {
                    self.ended = Some(t);
                }
            }
            let noise = random(&mut self.seed);
            let mut x = if driver {
                self.press(t, after) + voice
            } else {
                self.receive(net, voice, noise, t, after < open)
            };
            for section in &mut self.band {
                x = section.pass(x);
            }
            if !driver {
                x += self.tones(net, t, after);
                for section in &mut self.speaker {
                    x = section.pass(x);
                }
            } else {
                // The set answers the key with the tone of a free channel.
                let mut tone = if net == Net::Vhf { 0. } else { 0.6 * self.tones(net, t, -1.) };
                for section in &mut self.speaker {
                    tone = section.pass(tone);
                }
                x = 0.55 * x + tone;
            }
            // A small speaker, and a voice which starts before it is evened out.
            let x = PEAK * self.level * self.gate * f64::from(super::engine::bend(x as f32));
            // The set hangs beside the desk.
            *left += (if driver { 1. } else { 0.86 } * x) as f32;
            *right += x as f32;
        }
        self.message = Some(message);
        None
    }

    /// The voice as it leaves the receiver, before the band of the net.
    fn receive(&mut self, net: Net, voice: f64, noise: f64, t: f64, open: bool) -> f64 {
        // The transmitter evens out the voice.
        let fast = if voice.abs() > self.loud { 300. } else { 5. };
        self.loud += (voice.abs() - self.loud) * fast * STEP;
        let even = voice * 0.75 / self.loud.max(0.12);
        let drive = if net == Net::Lte { 1. } else { 1.7 };
        let mut x = (drive * even).tanh() / drive.tanh();
        if net == Net::Vhf && t > 0.03 && open {
            // It hisses more where nobody speaks.
            x += noise * (0.05 + 0.11 * (1. - (self.loud / 0.12).min(1.)));
        }
        x
    }
    /// The tones of the set itself.
    fn tones(&mut self, net: Net, t: f64, after: f64) -> f64 {
        let beep = |hz: f64, from: f64, long: f64, t: f64| {
            let s = t - from;
            let edge = (s / 0.004).min((long - s) / 0.004).clamp(0., 1.);
            0.32 * edge * (std::f64::consts::TAU * hz * s).sin()
        };
        match net {
            // The squelch opens with a click and closes with a burst.
            Net::Vhf => {
                let click = 0.5 * random(&mut self.seed) * (-t * 260.).exp();
                let burst = if (0.16..0.23).contains(&after) { 0.42 * random(&mut self.seed) } else { 0. };
                click + burst
            }
            Net::Trunked => {
                let begin: f64 = [0.03, 0.12, 0.21].map(|at| beep(1150., at, 0.055, t)).iter().sum();
                begin + beep(850., 0.05, 0.07, after)
            }
            Net::Lte => beep(1568., 0.03, 0.09, t) + beep(2093., 0.12, 0.09, t) + 0.7 * beep(1568., 0.05, 0.07, after),
        }
    }
    /// The key of the handset under the voice of the driver.
    fn press(&mut self, t: f64, after: f64) -> f64 {
        let click = |s: f64, seed: &mut i32| if s < 0. { 0. } else { random(seed) * (-s * 330.).exp() };
        0.7 * click(t - 0.03, &mut self.seed) + 0.5 * click(after - 0.1, &mut self.seed)
    }
}

/// Catmull-Rom between the middle two.
fn cubic([a, b, c, d]: [f64; 4], t: f64) -> f64 {
    b + 0.5 * t * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)))
}

fn random(seed: &mut i32) -> f64 {
    let mut n = *seed;
    n ^= n << 13;
    n ^= (n as u32 >> 17) as i32;
    n ^= n << 5;
    *seed = n;
    f64::from(n) / 2147483648.
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{device::Queue, engine::Command, sound::wav};

    const HOW: Reception = Reception { level: 0.74, paused: false, rate: 1. };

    /// A desk with a tone for every voice, and what is heard of it.
    struct Cab {
        desk: Desk,
        queue: Queue,
        time: f64,
        heard: Vec<f32>,
        /// When each message began and ended.
        began: Vec<(f64, bool)>,
    }
    impl Cab {
        fn new(code: &str) -> Self {
            let mut desk = Desk::new(Speech::canned(1.));
            desk.depart(code);
            Self { desk, queue: Queue::offline(), time: 0., heard: vec![], began: vec![] }
        }
        fn send(&self, order: Option<Order>) {
            self.queue.send(order.map(|order| match order {
                Order::Say(m) => Command::Radio(m),
                Order::Stop(id) => Command::RadioStop(id),
            }));
        }
        fn run(&mut self, seconds: f64, log: &[(bool, &str)], how: Reception) {
            for _ in 0..(seconds * 60.).round() as usize {
                self.queue.send([Command::RadioLevel(how.level)]);
                let order = self.desk.hear(log.iter().copied(), how);
                self.send(order);
                let order = self.desk.tend(self.time, true);
                self.send(order);
                for (serial, began) in self.queue.spoken() {
                    self.desk.progress(serial, began);
                    self.began.push((self.time, began));
                }
                let from = self.heard.len();
                self.heard.resize(from + 1600, 0.);
                self.queue.record(&mut self.heard[from..]);
                self.time += 1. / 60.;
            }
        }
        fn loud(&self, from: f64, to: f64) -> f32 {
            let part = &self.heard[(from * 96000.) as usize / 2 * 2..(to * 96000.) as usize / 2 * 2];
            (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt()
        }
    }

    #[test]
    fn the_driver_answers_after_the_order_and_nothing_stays() {
        for code in ["K1", "K7", "K2"] {
            let mut cab = Cab::new(code);
            let log = [(false, "관제입니다"), (true, "알겠습니다")];
            cab.run(0.5, &log[..1], HOW);
            // The answer comes while control still speaks.
            cab.run(5., &log, HOW);
            println!("{code} {:?}", cab.began);
            let on: Vec<bool> = cab.began.iter().map(|b| b.1).collect();
            assert_eq!(on, [true, false, true, false]);
            assert!(cab.began[2].0 >= cab.began[1].0 && cab.desk.idle());
            assert!(cab.loud(0.7, 1.2) > 0.03);
            assert_eq!(cab.loud(5., 5.4), 0.);
            assert!(cab.heard.iter().all(|x| x.abs() < 0.6));
            if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
                std::fs::write(std::path::Path::new(&dir).join(format!("radio-tone-{code}.wav")), wav(&cab.heard)).unwrap();
            }
        }
    }

    /// A device whose synthesizer brings no samples: the system says the
    /// lines, one after the other, as those of the PA.
    #[test]
    fn a_line_which_cannot_be_made_is_still_said() {
        let mut cab = Cab::new("Kc");
        cab.desk = Desk::new(Speech::stuck());
        cab.desk.depart("Kc");
        let log = [(false, "관제입니다"), (true, "알겠습니다")];
        cab.run(0.2, &log, HOW);
        assert_eq!(cab.desk.speech.system(false), Some(true));
        cab.run(0.2, &log, HOW);
        assert!(!cab.desk.idle() && cab.desk.waiting.len() == 1);
        assert_eq!(cab.desk.speech.system(true), Some(true));
        // The driver, and then nobody.
        cab.run(0.2, &log, HOW);
        assert!(cab.desk.waiting.is_empty() && !cab.desk.idle());
        assert_eq!(cab.desk.speech.system(true), Some(true));
        cab.run(0.2, &log, HOW);
        assert!(cab.desk.idle() && cab.desk.describe().starts_with("2줄 끝 2 실패 0"), "{}", cab.desk.describe());
        // Switched off in the middle of a line.
        let more = [log[0], log[1], (false, "다시 부릅니다")];
        cab.run(0.2, &more, HOW);
        assert_eq!(cab.desk.speech.system(false), Some(true));
        cab.run(0.2, &more, Reception { level: 0., ..HOW });
        assert!(cab.desk.idle() && cab.desk.speech.system(false).is_none());
    }

    /// Nothing of a call is lost when all its lines come at once, as at the end
    /// of a trip.
    #[test]
    fn a_whole_call_is_said_in_its_order() {
        let log = [
            (false, "2031열차, 관제 이상."),
            (true, "예, 2031열차입니다."),
            (false, "입고 준비하십시오. 이상."),
            (true, "입고 준비, 2031열차 이상."),
            (false, "수신 양호, 관제 이상."),
        ];
        let mut cab = Cab::new("K2");
        cab.desk.hear(log.iter().copied(), HOW);
        let said: Vec<_> = cab.desk.waiting.iter().map(|c| (c.driver, &*c.text)).collect();
        assert_eq!(said, log);
        cab.run(14., &log, HOW);
        assert_eq!(cab.began.iter().filter(|b| b.1).count(), 5);
        assert!(cab.desk.idle());
        // Far behind, the last ones are said.
        let mut cab = Cab::new("K2");
        let long: Vec<_> = log.iter().chain(&log).copied().collect();
        cab.desk.hear(long.iter().copied(), HOW);
        assert_eq!(cab.desk.waiting.len(), BEHIND);
        assert_eq!(cab.desk.waiting[0].text, log[0].1);
    }

    #[test]
    fn a_pause_repeats_the_order_and_silence_drops_it() {
        let mut cab = Cab::new("K1");
        let log = [(false, "관제입니다")];
        cab.run(0.6, &log, HOW);
        cab.run(1., &log, Reception { paused: true, ..HOW });
        assert_eq!(cab.loud(0.9, 1.6), 0.);
        cab.run(3., &log, HOW);
        assert_eq!(cab.began.iter().filter(|b| b.1).count(), 2);
        assert!(cab.desk.idle());

        // Switched off, or on fast forward: read, but never said later.
        let more = [log[0], (false, "나오십시오. 관제입니다"), (true, "네")];
        cab.run(0.5, &more, Reception { level: 0., ..HOW });
        cab.run(0.5, &more, Reception { rate: 4., ..HOW });
        cab.run(1., &more, HOW);
        assert_eq!(cab.began.iter().filter(|b| b.1).count(), 2);
        // The trip went back. The order is not said before its repetition.
        cab.run(4., &[], HOW);
        cab.run(4., &more[..2], HOW);
        assert_eq!(cab.began.iter().filter(|b| b.1).count(), 3);
    }

    #[test]
    fn a_trip_that_went_back_does_not_repeat_what_was_heard() {
        let mut cab = Cab::new("K1");
        let log = [(false, "관제입니다"), (true, "알겠습니다"), (false, "출발하십시오")];
        cab.run(12., &log, HOW);
        assert_eq!(cab.began.iter().filter(|b| b.1).count(), 3);
        cab.run(4., &log[..2], HOW);
        assert_eq!(cab.began.iter().filter(|b| b.1).count(), 3);
    }

    #[test]
    fn only_the_band_of_the_net_comes_through() {
        // A tone as a voice, against its level at 1 kHz.
        let through = |net, hz: f64| {
            let mut set = Set::default();
            set.set_level(1.);
            let stream = Arc::new(Stream::new(RATE as usize * 2));
            let tone = |i: usize| (i as f64 * STEP * hz * std::f64::consts::TAU).sin() as f32 * 0.02;
            stream.add(&(0..RATE as usize * 2).map(tone).collect::<Vec<_>>());
            stream.close();
            set.say(Message { id: 1, voice: stream, driver: false, pitch: 1., net });
            let mut out = vec![];
            for _ in 0..RATE as usize * 3 / 2 / 128 {
                let (mut l, mut r) = ([0.; 128], [0.; 128]);
                set.mix(&mut l, &mut r);
                out.extend(r);
            }
            let part = &out[RATE as usize..];
            let (mut a, mut b) = (0., 0.);
            for (i, x) in part.iter().enumerate() {
                let (s, c) = (i as f64 * STEP * hz * std::f64::consts::TAU).sin_cos();
                (a, b) = (a + s * f64::from(*x), b + c * f64::from(*x));
            }
            20. * (a.hypot(b) / part.len() as f64).log10()
        };
        for (net, low, high) in [(Net::Vhf, 150., 5000.), (Net::Trunked, 120., 6000.), (Net::Lte, 60., 11000.)] {
            let middle = through(net, 1000.);
            let [below, above] = [low, high].map(|hz| through(net, hz) - middle);
            println!("{net:?}: {low} Hz {below:.1} dB, {high} Hz {above:.1} dB");
            assert!(below < -10. && above < -10., "{net:?}");
        }
        assert!(through(Net::Lte, 5000.) > through(Net::Vhf, 5000.) + 10.);
    }
}
