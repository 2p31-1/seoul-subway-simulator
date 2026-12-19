//! Everything a ride sounds like: the train, the transfer music and the PA.
//! It follows the ported simulation (`depart`, `event`, `mix`), or the messages of
//! the web game where that still runs (`play`, `replies`). Spoken lines are
//! synthesised to memory and mixed like the transfer music, so a trip sounds
//! the same into a device and into a file.
use super::{
    Audio, Command, RATE, fleet, music,
    rail::{BLOCK, Event, Mixer, Train},
};
use crate::announcement::Speech;
use seoul_port::{
    audio::{self as ride, Hearing, RailAudio},
    lines::Line,
    seoul::{
        announcement::{Language, Order, Progress},
        transfer_music::{SAMPLE_RATE, transfer_music},
    },
    simulation::Simulation,
};
use serde_json::Value;
use std::sync::Arc;

/// Samples of the melodies in one batch of messages: id, left and right.
pub(crate) type Tunes = Vec<(u64, [Vec<f32>; 2])>;

#[allow(dead_code)] // The web game runs on macOS only so far.
pub(crate) struct Sound {
    mixer: Audio,
    speech: Speech,
    introduced: bool,
    /// The ride of the ported simulation.
    ride: Option<RailAudio>,
    /// Game speed for which the transfer music is ready.
    prepared: f64,
    caption: Vec<(Language, String)>,
    /// How the lines went during the last `mix`.
    news: Vec<(u64, Progress)>,
    /// Interleaved stereo of an offline trip, and the seconds it should last.
    record: Option<(Vec<f32>, f64)>,
}

#[allow(dead_code)]
impl Sound {
    pub fn new() -> Self {
        Self::with(Audio::new(), None)
    }

    /// Nothing is played. `advance` renders and `wav` returns the result.
    pub fn offline() -> Self {
        Self::with(Audio::offline(), Some((Vec::new(), 0.)))
    }

    fn with(mixer: Audio, record: Option<(Vec<f32>, f64)>) -> Self {
        Self {
            mixer,
            speech: Speech::new(),
            introduced: false,
            ride: None,
            prepared: 0.,
            caption: Vec::new(),
            news: Vec::new(),
            record,
        }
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
        let layer = Command::Layer(fleet(&train.code), self.mixer.sampled);
        self.mixer.send(layer);
        self.mixer.send(Command::Ride(Some(Box::new(mixer))));
        let mut ride = RailAudio::default();
        ride.set_voices(self.speech.voices(), now);
        self.ride = Some(ride);
    }

    /// The end of the ride.
    pub fn leave(&mut self) {
        if let Some(ride) = &mut self.ride {
            ride.stop();
            self.obey();
            self.ride = None;
            self.mixer.send(Command::Ride(None));
        }
    }

    /// An entry of `Simulation::events`, in their order.
    pub fn event(&mut self, event: (Event, f64), sim: &Simulation, now: f64) {
        if let Some(ride) = &mut self.ride {
            ride.event(event, sim, now);
            self.obey();
        }
    }

    /// Once for every display frame, after the events, and whenever the
    /// pause, the volume or the view has changed.
    pub fn mix(&mut self, sim: &Simulation, hearing: &Hearing, now: f64) {
        #[cfg(target_os = "ios")]
        self.mixer.recover();
        if hearing.rate != self.prepared {
            // Up to 0.1 s, too long for the moment of the announcement.
            self.prepared = hearing.rate;
            let rate = hearing.rate;
            std::thread::spawn(move || [false, true].map(|korail| transfer_music(korail, rate)));
        }
        let Some(ride) = &mut self.ride else { return };
        ride.update(sim, hearing, now);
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

    fn obey(&mut self) {
        let Some(ride) = &mut self.ride else { return };
        for command in ride.commands() {
            let order = match command {
                ride::Command::Frame(frame) => {
                    self.mixer.send(Command::Frame(frame));
                    continue;
                }
                ride::Command::Event { name, at, side } => {
                    self.mixer.send(Command::Event(name, at, side));
                    continue;
                }
                ride::Command::Announce(order) => order,
            };
            const MUSIC: u64 = 0;
            match order {
                Order::Music { cue, volume } => self.mixer.send(Command::Music(music::Tune {
                    id: MUSIC,
                    volume: volume as f32,
                    hz: SAMPLE_RATE as f32,
                    channels: cue,
                })),
                Order::MusicVolume { volume, seconds } => {
                    self.mixer
                        .send(Command::MusicVolume(MUSIC, volume as f32, seconds as f32));
                }
                Order::MusicStop { seconds } => {
                    self.mixer.send(Command::MusicStop(MUSIC, seconds as f32));
                }
                Order::Speak(line) if self.mixer.audible() => {
                    if let Some(id) = self.speech.speak(&line) {
                        self.mixer.send(Command::Silence(id));
                    }
                }
                Order::Speak(line) => self.speech.refuse(line.id),
                Order::Silence(id) => {
                    if let Some(id) = self.speech.give_up(id) {
                        self.mixer.send(Command::Silence(id));
                    }
                }
                Order::Caption(caption) => self.caption = caption,
            }
        }
    }

    /// Messages of `game.sounds()`.
    pub fn play(&mut self, messages: &[Value], tunes: &Tunes) {
        for message in messages {
            if message["type"] == "music" {
                let id = message["id"].as_u64();
                if let Some((id, channels)) = tunes.iter().find(|t| Some(t.0) == id) {
                    let number = |name: &str| message[name].as_f64().unwrap_or(0.) as f32;
                    let (volume, rate) = (number("volume"), number("sampleRate"));
                    self.mixer.music(*id, volume, rate, channels.clone());
                }
            } else if self.mixer.message(message) {
                // Train mixer and music.
            } else if message["type"] == "speak" && !self.mixer.audible() {
                self.speech
                    .refuse(message["id"].as_u64().unwrap_or_default());
            } else if let Some(id) = self.speech.message(message) {
                self.mixer.send(Command::Silence(id));
            }
        }
    }

    /// While no page runs behind it, e.g. under a native menu or a hidden
    /// window, the sound stands still.
    pub fn hold(&self, held: bool) {
        self.mixer.send(Command::Hold(held));
    }

    /// Calls which the page needs: its voices once, then the progress of
    /// spoken lines.
    pub fn replies(&mut self) -> Vec<String> {
        let mut calls = Vec::new();
        if !self.introduced {
            self.introduced = true;
            let voices = self.speech.voices().into_iter().map(|v| {
                serde_json::json!({
                    "voiceURI": v.id, "name": v.name, "lang": v.lang,
                    "localService": v.local, "default": v.default,
                })
            });
            calls.push(format!("game.setVoices({})", Value::from_iter(voices)));
        }
        for (id, progress) in self.progress() {
            let event = match progress {
                Progress::Start => "start",
                Progress::End => "end",
                Progress::Error => "error",
            };
            calls.push(format!("game.spoken({id},'{event}')"));
        }
        calls
    }

    /// Hand finished lines to the mixer. Returns how the lines go.
    fn progress(&mut self) -> Vec<(u64, Progress)> {
        if self.record.is_some() {
            // The clock of the ride stands still for the synthesis.
            self.speech.finish();
        }
        if let Some((id, hz, samples)) = self.speech.rendered() {
            self.mixer.send(Command::Speech(music::Tune {
                id,
                volume: 1.,
                hz: RATE,
                channels: Arc::new(music::resample(&samples, hz)),
            }));
        }
        let spoken = self.mixer.output.as_ref().map(|q| q.spoken());
        let mut news: Vec<_> = spoken
            .into_iter()
            .flatten()
            .filter_map(|(id, began)| Some((id, self.speech.progress(id, began)?)))
            .collect();
        let failures = self.speech.failures();
        news.extend(failures.into_iter().map(|id| (id, Progress::Error)));
        news
    }

    /// Render an offline trip up to `seconds` later. Like the web's worklet
    /// in whole blocks, which take commands only between them.
    pub fn advance(&mut self, seconds: f64) {
        if let Some((samples, length)) = &mut self.record {
            *length += seconds;
            while ((samples.len() / 2) as f64) < *length * f64::from(RATE) - 1e-3 {
                let start = samples.len();
                samples.resize(start + 2 * BLOCK, 0.);
                self.mixer.record(&mut samples[start..]);
            }
        }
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
