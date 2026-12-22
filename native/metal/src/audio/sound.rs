//! Everything a ride sounds like: the train, the transfer music and the PA.
//! It follows the ported simulation. Spoken lines are synthesised to memory
//! and mixed like the transfer music, so a trip sounds the same into a
//! device and into a file.
use super::{
    RATE, device,
    engine::Command,
    fleet, music,
    rail::{BLOCK, Event, Mixer, Train},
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
use std::{cell::RefCell, sync::Arc};

pub(crate) struct Sound {
    output: device::Queue,
    /// What an offline ride was told, see engine::Command's Display.
    notes: Option<RefCell<String>>,
    pub(super) speech: Speech,
    #[cfg(any(test, feature = "web-oracle"))]
    pub(super) introduced: bool,
    ride: Option<RailAudio>,
    /// The PA of the ride does not know the voices yet.
    voiceless: bool,
    /// Game speed for which the transfer music is ready.
    prepared: f64,
    /// The earlier classical transfer cues are chosen.
    old_chime: bool,
    /// Whether announcements are also written.
    captions: Option<bool>,
    /// Announcements can be heard.
    voiced: Option<bool>,
    caption: Vec<(Language, String)>,
    /// How the lines went during the last `wait`.
    news: Vec<(u64, Progress)>,
    /// Interleaved stereo of an offline trip, and the seconds it should last.
    record: Option<(Vec<f32>, f64)>,
    held: bool,
    #[cfg(target_os = "ios")]
    checked: Option<std::time::Instant>,
}

impl Sound {
    pub fn new() -> Self {
        Self::with(device::Queue::open(), Speech::new())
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
            #[cfg(any(test, feature = "web-oracle"))]
            introduced: false,
            ride: None,
            voiceless: false,
            prepared: 0.,
            old_chime: false,
            captions: None,
            voiced: None,
            caption: Vec::new(),
            news: Vec::new(),
            record: None,
            held: false,
            #[cfg(target_os = "ios")]
            checked: None,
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

    /// iOS stops the queue for interruptions (calls, Siri, alarms), may
    /// leave it stopped after the app returns to the foreground, and tears
    /// it down when its media services restart. The first queue may fail to
    /// open while the host's activation is still in flight. So at most once
    /// a second: restart the queue or open another. The session itself is
    /// never (re)activated here: AudioSession.swift does that off the main
    /// thread, and an ambient session also starts with its first queue.
    #[cfg(target_os = "ios")]
    pub(super) fn recover(&mut self) {
        use std::time::{Duration, Instant};
        // Not while a call has the device: every try would open another.
        if self.held || self.checked.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
            return;
        }
        self.checked = Some(Instant::now());
        self.output.recover();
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
        let mut ride = RailAudio::default();
        ride.set_old_chime(self.old_chime);
        ride.set_captions(self.captions, now);
        self.ride = Some(ride);
        self.voiceless = true;
        self.introduce(now);
    }

    /// Tell the PA the voices once the system has listed them. Until then it
    /// waits for a moment at every line and shows a caption, like the web
    /// before `voiceschanged`.
    fn introduce(&mut self, now: f64) {
        if self.voiceless
            && let Some(voices) = self.voices()
            && let Some(ride) = &mut self.ride
        {
            self.voiceless = false;
            ride.set_voices(voices, now);
            self.obey();
        }
    }

    /// Only an offline ride has time to wait for them.
    pub(super) fn voices(&self) -> Option<Vec<announcement::Voice>> {
        self.speech.voices(self.record.is_some())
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
        if self.voiced.is_none() {
            self.voiced = self.speech.voices(false).map(|voices| announcement::has_voice(&voices));
        }
        self.voiced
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
            self.voiceless = false;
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
        #[cfg(target_os = "ios")]
        self.recover();
        if hearing.rate != self.prepared {
            // Longer than a frame, too late at the announcement.
            self.prepared = hearing.rate;
            self.prepare();
        }
        let Some(ride) = &mut self.ride else { return };
        ride.update(sim, hearing, now);
        self.obey();
        self.wait(now);
    }

    /// Once for every display frame, also while the trip stands still.
    pub fn wait(&mut self, now: f64) {
        self.introduce(now);
        let Some(ride) = &mut self.ride else { return };
        ride.wait(now);
        self.obey();
        self.news = self.progress();
        for (id, progress) in &self.news {
            if let Some(ride) = &mut self.ride {
                ride.spoken(*id, *progress, now);
            }
        }
        self.obey();
    }

    /// What to show at the top of the screen when there is no voice, one
    /// paragraph for each language.
    pub fn caption(&self) -> &[(Language, String)] {
        &self.caption
    }

    /// The same with one line for each language.
    pub fn caption_text(&self) -> String {
        let lines: Vec<_> = self.caption.iter().map(|c| c.1.as_str()).collect();
        lines.join("\n")
    }

    fn obey(&mut self) {
        const MUSIC: u64 = 0;
        let Some(ride) = &mut self.ride else { return };
        for command in ride.commands() {
            match command {
                ride::Command::Frame(frame) => self.send(Command::Frame(frame)),
                ride::Command::Rewind(at) => self.send(Command::Rewind(at)),
                ride::Command::Event { name, at, side } => self.send(Command::Event(name, at, side)),
                ride::Command::Announce(order) => match order {
                    Order::Music { cue, volume } => self.send(Command::Music(music::Tune {
                        id: MUSIC,
                        volume: volume as f32,
                        hz: SAMPLE_RATE as f32,
                        channels: cue,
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
        self.held = held;
        self.send(Command::Hold(held));
    }

    /// Hand finished lines to the mixer. Returns how the lines go.
    pub(super) fn progress(&mut self) -> Vec<(u64, Progress)> {
        if self.record.is_some() {
            // The clock of the ride stands still for the synthesis.
            self.speech.finish();
        }
        if let Some((id, hz, samples)) = self.speech.rendered() {
            self.send(Command::Speech(music::Tune {
                id,
                volume: 1.,
                hz: RATE,
                channels: Arc::new(music::resample(&samples, hz)),
            }));
        }
        let mut news: Vec<_> = self
            .output
            .spoken()
            .into_iter()
            .filter_map(|(serial, began)| self.speech.progress(serial, began))
            .collect();
        let failures = self.speech.failures();
        news.extend(failures.into_iter().map(|id| (id, Progress::Error)));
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
