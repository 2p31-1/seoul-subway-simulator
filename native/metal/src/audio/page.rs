//! Messages for the mixer and the voices as JSON. Only the tests use them.
use super::{
    RATE,
    engine::Command,
    fleet,
    rail::{Mixer, Train, message},
    sound::Sound,
};
use seoul_port::seoul::announcement::{Language, Line};
use serde_json::Value;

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
    pub fn play(&mut self, messages: &[Value]) {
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
}
