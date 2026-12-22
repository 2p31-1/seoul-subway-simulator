//! Sound of the web game while its own code runs: the messages RailAudio
//! (src/audio.ts) posts to its worklet, and those of its music and voices.
//! The app uses none of this. It is the reference for comparisons.
use super::{
    RATE,
    engine::Command,
    fleet, music,
    rail::{Mixer, Train, message},
    sound::Sound,
};
use seoul_port::seoul::announcement::{Language, Line, Progress};
use serde_json::{Value, json};
use std::sync::Arc;

/// Samples of the melodies in one batch of messages: id, left and right.
pub(crate) type Tunes = Vec<(u64, [Vec<f32>; 2])>;

/// A message for the mixer: open, frame, event, dispose, music-volume or
/// music-stop.
pub(super) fn decode(m: &Value) -> Option<Command> {
    let number = |key: &str| m[key].as_f64();
    Some(match m["type"].as_str()? {
        "open" => Command::Ride(Some(Box::new(Mixer::new(
            f64::from(RATE),
            &Train {
                code: m["code"].as_str().filter(|code| !code.is_empty())?,
                // A string for most fleets, a number in some tables.
                number: &m["number"]
                    .as_str()
                    .map_or_else(|| m["number"].to_string(), str::to_owned),
                length: number("length")?,
            },
        )))),
        "frame" => Command::Frame(message::frame(m)?),
        "event" => Command::Event(
            message::event(m["name"].as_str()?)?,
            number("at")?,
            number("side")?,
        ),
        "dispose" => Command::Ride(None),
        "music-volume" => Command::MusicVolume(
            m["id"].as_u64()?,
            number("volume")? as f32,
            number("seconds")? as f32,
        ),
        "music-stop" => Command::MusicStop(m["id"].as_u64()?, number("seconds")? as f32),
        _ => return None,
    })
}

impl Sound {
    /// Messages of `game.sounds()`.
    pub fn play(&mut self, messages: &[Value], tunes: &Tunes) {
        self.tend();
        for m in messages {
            if let Some(command) = decode(m) {
                if let Command::Ride(Some(_)) = command {
                    self.send(Command::Layer(fleet(m["code"].as_str().unwrap_or_default())));
                }
                self.send(command);
                continue;
            }
            let id = m["id"].as_u64().unwrap_or_default();
            let text = |key: &str| m[key].as_str().unwrap_or_default().to_owned();
            let number = |key: &str| m[key].as_f64().unwrap_or(1.);
            match m["type"].as_str() {
                Some("music") => {
                    if let Some((_, channels)) = tunes.iter().find(|t| t.0 == id) {
                        self.send(Command::Music(music::Tune {
                            id,
                            volume: number("volume") as f32,
                            hz: number("sampleRate") as f32,
                            source: music::Source::Cue(Arc::new(channels.clone())),
                        }));
                    }
                }
                Some("speak") => self.speak(&Line {
                    id,
                    text: text("text"),
                    voice: text("voice"),
                    language: Language::Korean, // The voice decides.
                    rate: number("rate"),
                    volume: number("volume"),
                }),
                Some("silence") => self.silence(id),
                _ => (),
            }
        }
    }

    /// Calls which the page needs: its voices once they are known, and the
    /// progress of spoken lines.
    pub fn replies(&mut self) -> Vec<String> {
        let mut calls = Vec::new();
        if !self.introduced
            && let Some(voices) = self.voices()
        {
            self.introduced = true;
            let voices = voices.into_iter().map(|v| {
                json!({
                    "voiceURI": v.id, "name": v.name, "lang": v.lang,
                    "localService": v.local, "default": v.default,
                })
            });
            calls.push(format!("game.setVoices({})", Value::from_iter(voices)));
        }
        for (id, progress) in self.progress() {
            let event = match progress {
                Progress::Working => continue,
                Progress::Start => "start",
                Progress::End => "end",
                Progress::Error => "error",
            };
            calls.push(format!("game.spoken({id},'{event}')"));
        }
        calls
    }
}
