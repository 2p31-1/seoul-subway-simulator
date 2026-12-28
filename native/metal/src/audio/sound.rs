//! Everything a ride sounds like: the train, the transfer music and the PA.
//! It follows the ported simulation. Spoken lines are synthesised to memory
//! and mixed like the transfer music, so a trip sounds the same into a
//! device and into a file.
use super::{
    RATE, device,
    engine::Command,
    fleet, music,
    radio::{self, Desk, Reception},
    rail::{Around, BLOCK, Event, Mixer, Train},
    speech::Speech,
};
use seoul_port::{
    audio::{self as ride, Hearing, RailAudio},
    lines::Line,
    seoul::{
        announcement::{self, Language, Order, Progress},
        transfer_music::{Piece, SAMPLE_RATE, transfer_music},
    },
    simulation::Simulation,
};
use std::cell::RefCell;

pub(crate) struct Sound {
    output: device::Queue,
    /// What an offline ride was told, see engine::Command's Display.
    notes: Option<RefCell<String>>,
    pub(super) speech: Speech,
    radio: Desk,
    ride: Option<RailAudio>,
    /// Which list of voices the PA of the ride knows, 0 for none.
    voices: u32,
    /// When the lines of the next stop were looked for, in seconds of `now`.
    looked: f64,
    /// Game speed for which the transfer music is ready.
    prepared: f64,
    /// The earlier classical transfer cues are chosen.
    old_chime: bool,
    /// Whether announcements are also written.
    captions: Option<bool>,
    /// Announcements can be heard.
    voiced: Option<(u32, bool)>,
    caption: Vec<(Language, String)>,
    /// The listener is in the train, where it is announced.
    aboard: bool,
    /// How the lines went during the last `wait`.
    news: Vec<(u64, Progress)>,
    /// Interleaved stereo of an offline trip, and the seconds it should last.
    record: Option<(Vec<f32>, f64)>,
    /// A recording with the clock of the wall, which does not wait for voices.
    live: bool,
}

impl Sound {
    pub fn new() -> Self {
        let mut speech = Speech::new();
        speech.allow_aloud();
        let mut radio = Speech::new();
        radio.allow_aloud();
        Self { radio: Desk::new(radio), ..Self::with(device::Queue::open(), speech) }
    }

    /// Nothing is played. `advance` renders and `wav` returns the result.
    pub fn offline() -> Self {
        Self::recording(Speech::offline())
    }

    fn recording(speech: Speech) -> Self {
        Self {
            notes: Some(RefCell::default()),
            record: Some((Vec::new(), 0.)),
            ..Self::with(device::Queue::offline(), speech)
        }
    }

    fn with(output: device::Queue, speech: Speech) -> Self {
        Self {
            output,
            notes: None,
            speech,
            radio: Desk::new(Speech::default()),
            ride: None,
            voices: 0,
            looked: f64::NEG_INFINITY,
            prepared: 0.,
            old_chime: false,
            captions: None,
            voiced: None,
            caption: Vec::new(),
            aboard: true,
            news: Vec::new(),
            record: None,
            live: false,
        }
    }

    fn note(&self, line: impl std::fmt::Display) {
        if let Some(notes) = &self.notes {
            use std::fmt::Write;
            let _ = writeln!(notes.borrow_mut(), "{line}");
        }
    }

    pub(super) fn send(&self, command: Command) {
        self.note(&command);
        self.output.send([command]);
    }

    /// See `device::Queue::tend`.
    pub(super) fn tend(&mut self) {
        self.output.tend();
    }

    /// Whether every line is to be waited for.
    fn patient(&self) -> bool {
        self.record.is_some() && !self.live
    }

    /// Begin a ride. `now` is a clock in seconds which runs with the
    /// display.
    pub fn depart(&mut self, line: &Line, now: f64) {
        self.leave();
        let train = &line.train;
        let mixer = Mixer::new(
            f64::from(RATE),
            &Train {
                code: &train.code,
                number: &train.number,
                length: train.length,
            },
        );
        self.send(Command::Layer(fleet(&train.code)));
        self.send(Command::Ride(Some(Box::new(mixer))));
        let order = self.radio.depart(&train.code);
        self.transmit(order);
        let mut ride = RailAudio::default();
        ride.set_old_chime(self.old_chime);
        ride.set_captions(self.captions, now);
        ride.set_early(true);
        self.ride = Some(ride);
        self.aboard = true;
        self.voices = 0;
        self.looked = f64::NEG_INFINITY;
        self.introduce(now);
    }

    /// Tell the PA the voices once the system has listed them. Until then it
    /// waits for a moment at every line and shows a caption, like the web
    /// before `voiceschanged`.
    fn introduce(&mut self, now: f64) {
        // The first list may lack a voice which comes with a later one.
        let lists = self.speech.lists().max(1);
        if self.ride.is_some()
            && self.voices != lists
            && let Some(voices) = self.voices()
            && let Some(ride) = &mut self.ride
        {
            self.voices = lists;
            ride.set_voices(voices, now);
            self.obey();
        }
    }

    /// Only an offline ride has time to wait for them.
    pub(super) fn voices(&self) -> Option<Vec<announcement::Voice>> {
        self.speech.voices(self.patient())
    }

    /// Earlier classical transfer cues instead of the original ones, from the
    /// next announcement. Every frame, like the web's `RailAudio.oldChime`.
    pub fn set_old_chime(&mut self, on: bool) {
        if on == self.old_chime {
            return;
        }
        self.old_chime = on;
        if let Some(ride) = &mut self.ride {
            ride.set_old_chime(on);
        }
        if self.prepared != 0. {
            self.prepare();
        }
    }

    /// Announcements in writing: always, never, or where a voice is missing.
    pub fn set_captions(&mut self, on: Option<bool>, now: f64) {
        self.captions = on;
        if let Some(ride) = &mut self.ride {
            ride.set_captions(on, now);
            self.obey();
        }
    }
    /// Whether announcements can be heard, once the system has told.
    pub fn voiced(&mut self) -> Option<bool> {
        // The first list may lack a voice which comes with a later one.
        let lists = self.speech.lists();
        if self.voiced.is_none_or(|(of, _)| of != lists) {
            self.voiced = self.speech.voices(false).map(|voices| (lists, announcement::has_voice(&voices)));
        }
        self.voiced.map(|(_, any)| any)
    }

    /// Render the cues of this game speed on another thread.
    fn prepare(&self) {
        let rate = self.prepared;
        let pieces = if self.old_chime { [Piece::Vivaldi, Piece::Mozart] } else { [Piece::Metro, Piece::Rail] };
        std::thread::spawn(move || pieces.map(|piece| transfer_music(piece, rate)));
    }

    /// The end of the ride.
    pub fn leave(&mut self) {
        if let Some(ride) = &mut self.ride {
            ride.stop();
            self.obey();
            self.ride = None;
            self.speech.ahead(Vec::new());
            let order = self.radio.clear();
            self.transmit(order);
            self.send(Command::Ride(None));
        }
    }

    /// An entry of `Simulation::events`, in their order.
    pub fn event(&mut self, event: (Event, f64), sim: &Simulation, now: f64) {
        if let Some(ride) = &mut self.ride {
            ride.event(event, sim, now);
            self.obey();
        }
    }

    /// For `Effect::Rewind`.
    pub fn rewind(&mut self, at: f64) {
        if let Some(ride) = &mut self.ride {
            ride.rewind(at);
        }
        self.obey();
    }
    /// For every `Effect::Mix` of the game. More often would sound different:
    /// the mixer glides from one to the next.
    pub fn mix(&mut self, sim: &Simulation, hearing: &Hearing, now: f64) {
        if hearing.rate != self.prepared {
            // Longer than a frame, too late at the announcement.
            self.prepared = hearing.rate;
            self.prepare();
        }
        let patient = self.patient();
        let Some(ride) = &mut self.ride else { return };
        ride.update(sim, hearing, now);
        if !patient && now - self.looked >= 0.5 {
            // A voice may take longer to make a line than there is time.
            self.looked = now;
            self.speech.ahead(ride.upcoming(sim));
        }
        self.obey();
        self.wait(now);
    }

    /// What is heard besides the train, before `mix`. Not in the notes: they
    /// are compared with the web game, which has none of it.
    pub fn around(&mut self, around: Around) {
        // What leaks through an open door cannot be followed.
        self.aboard = around.address >= 1.;
        if self.ride.is_some() {
            self.output.send([Command::Around(around)]);
        }
    }

    /// The log of the train radio, whether the driver speaks and the words, at
    /// every `mix`. Not in the notes either.
    pub fn radio<'a>(&mut self, log: impl ExactSizeIterator<Item = (bool, &'a str)>, how: Reception) {
        if self.ride.is_none() {
            return;
        }
        let audible = how.level > 0. && self.output.audible();
        let level = if audible { how.level } else { 0. };
        self.output.send([Command::RadioLevel(level)]);
        let order = self.radio.hear(log, Reception { level, ..how });
        self.transmit(order);
    }
    fn transmit(&mut self, order: Option<radio::Order>) {
        self.output.send(order.map(|order| match order {
            radio::Order::Say(message) => Command::Radio(message),
            radio::Order::Stop(id) => Command::RadioStop(id),
        }));
    }

    /// Once for every display frame, also while the trip stands still.
    pub fn wait(&mut self, now: f64) {
        self.tend();
        self.introduce(now);
        let Some(ride) = &mut self.ride else { return };
        ride.wait(now);
        self.obey();
        let order = self.radio.tend(now, self.patient());
        self.transmit(order);
        self.news = self.progress();
        for (id, progress) in &self.news {
            if let Some(ride) = &mut self.ride {
                ride.spoken(*id, *progress, now);
            }
        }
        self.obey();
    }

    /// What to show at the top of the screen when there is no voice, one
    /// paragraph for each language. Nothing away from the train.
    pub fn caption(&self) -> &[(Language, String)] {
        if self.aboard { &self.caption } else { &[] }
    }

    /// The same with one line for each language.
    pub fn caption_text(&self) -> String {
        let lines: Vec<_> = self.caption().iter().map(|c| c.1.as_str()).collect();
        lines.join("\n")
    }

    fn obey(&mut self) {
        const MUSIC: u64 = 0;
        let Some(ride) = &mut self.ride else { return };
        for command in ride.commands() {
            match command {
                ride::Command::Frame(frame) => self.send(Command::Frame(frame)),
                ride::Command::Chime(at) => self.send(Command::Chime(at)),
                ride::Command::Rewind(at) => self.send(Command::Rewind(at)),
                ride::Command::Event { name, at, side } => self.send(Command::Event(name, at, side)),
                ride::Command::Announce(order) => match order {
                    Order::Music { cue, volume } => self.send(Command::Music(music::Tune {
                        id: MUSIC,
                        volume: volume as f32,
                        hz: SAMPLE_RATE as f32,
                        source: music::Source::Cue(cue),
                    })),
                    Order::MusicVolume { volume, seconds } => {
                        self.send(Command::MusicVolume(MUSIC, volume as f32, seconds as f32));
                    }
                    Order::MusicStop { seconds } => self.send(Command::MusicStop(MUSIC, seconds as f32)),
                    Order::Speak(line) => self.speak(&line),
                    Order::Silence(id) => self.silence(id),
                    Order::Caption(caption) => self.caption = caption,
                },
            }
        }
    }

    pub(super) fn speak(&mut self, line: &announcement::Line) {
        if !self.output.audible() {
            return self.speech.refuse(line.id);
        }
        self.note(format_args!("speak {} {} {} {}", line.voice, line.rate, line.volume, line.text));
        if let Some(previous) = self.speech.speak(line) {
            self.send(Command::Silence(previous));
        }
    }

    pub(super) fn silence(&mut self, id: u64) {
        if let Some(serial) = self.speech.give_up(id) {
            self.send(Command::Silence(serial));
        }
    }

    /// While no frames come, e.g. in a hidden window, or a call has the
    /// device, the sound stands still.
    pub fn hold(&mut self, held: bool) {
        self.send(Command::Hold(held));
        #[cfg(target_os = "ios")]
        {
            if held {
                self.speech.rest();
                self.radio.rest();
            }
            self.output.rest(held);
        }
    }

    /// The device, the voices and the last line in a few words.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn describe(&self) -> String {
        format!("소리 {}\n{} · 무전 {}", self.output.describe(), self.speech.describe(), self.radio.describe())
    }

    /// Hand finished lines to the mixer. Returns how the lines go.
    pub(super) fn progress(&mut self) -> Vec<(u64, Progress)> {
        if self.patient() {
            // The clock of the ride stands still for the synthesis.
            self.speech.finish();
        }
        if let Some(line) = self.speech.rendered(self.patient()) {
            self.send(Command::Speech(line));
        }
        let mut news: Vec<_> = self
            .output
            .spoken()
            .into_iter()
            .filter_map(|(serial, began)| {
                self.radio.progress(serial, began);
                self.speech.progress(serial, began)
            })
            .collect();
        news.extend(self.speech.heard());
        let failures = self.speech.failures();
        news.extend(failures.into_iter().map(|id| (id, Progress::Error)));
        news.extend(self.speech.working().map(|id| (id, Progress::Working)));
        news
    }

    /// Render an offline trip up to `seconds` later. Like the web's worklet
    /// in whole blocks, which take commands only between them.
    pub fn advance(&mut self, seconds: f64) {
        self.note("tick");
        if let Some((samples, length)) = &mut self.record {
            *length += seconds;
            while ((samples.len() / 2) as f64) < *length * f64::from(RATE) - 1e-3 {
                let start = samples.len();
                samples.resize(start + 2 * BLOCK, 0.);
                self.output.record(&mut samples[start..]);
            }
        }
    }

    /// Write the recording so far: what was heard as WAV, or what led to it
    /// as text if the file is called .txt.
    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        let text = path.extension().is_some_and(|e| e == "txt");
        let notes = self.notes.as_ref().filter(|_| text);
        let data = notes.map_or_else(|| self.wav(), |n| n.borrow().clone().into_bytes());
        std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The recording so far as 16-bit WAV.
    pub fn wav(&self) -> Vec<u8> {
        let stereo = self.record.as_ref().map_or(&[][..], |(samples, _)| samples);
        wav(stereo)
    }

    #[cfg(test)]
    pub fn samples(&self) -> &[f32] {
        self.record.as_ref().map_or(&[], |(samples, _)| samples)
    }
}

/// 16-bit stereo at 48 kHz.
pub(super) fn wav(stereo: &[f32]) -> Vec<u8> {
    let hz = RATE as u32;
    let bytes = stereo.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    out.extend(hz.to_le_bytes());
    out.extend((hz * 4).to_le_bytes());
    out.extend(b"\x04\0\x10\0data");
    out.extend(bytes.to_le_bytes());
    for x in stereo {
        out.extend(((x * 32767.).round() as i16).to_le_bytes());
    }
    out
}

pub(crate) mod record;
#[cfg(test)]
mod ride_tests;
#[cfg(all(test, target_os = "macos"))]
mod tests;
