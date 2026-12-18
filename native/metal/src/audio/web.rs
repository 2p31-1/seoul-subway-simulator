//! Everything the web game sends to its audio context and to speech
//! synthesis, played by the native mixer. Spoken lines are synthesised to
//! memory and mixed like the transfer music, so a trip sounds the same into
//! a device and into a file.
use super::{Audio, Command, RATE, music, rail::BLOCK};
use crate::announcement::Speech;
use serde_json::Value;
use std::sync::Arc;

/// Samples of the melodies in one batch of messages: id, left and right.
pub(crate) type Tunes = Vec<(u64, [Vec<f32>; 2])>;

#[allow(dead_code)] // The web game runs on macOS only so far.
pub(crate) struct Sound {
    mixer: Audio,
    speech: Speech,
    introduced: bool,
    /// Interleaved stereo of an offline trip, and the seconds it should last.
    record: Option<(Vec<f32>, f64)>,
}

#[allow(dead_code)]
impl Sound {
    pub fn new() -> Self {
        Self {
            mixer: Audio::new(),
            speech: Speech::new(),
            introduced: false,
            record: None,
        }
    }

    /// Nothing is played. `advance` renders and `take` returns the result.
    pub fn offline() -> Self {
        Self {
            mixer: Audio::offline(),
            speech: Speech::new(),
            introduced: false,
            record: Some((Vec::new(), 0.)),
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
                self.speech.refuse(message);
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
            let voices = Value::from(self.speech.voices());
            calls.push(format!("game.setVoices({voices})"));
        }
        if self.record.is_some() {
            // Page time stands still for the synthesis.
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
        let progress = self.mixer.output.as_ref().map(|q| q.spoken());
        for (id, began) in progress.unwrap_or_default() {
            if let Some(event) = self.speech.progress(id, began) {
                calls.push(format!("game.spoken({id},'{event}')"));
            }
        }
        for id in self.speech.failures() {
            calls.push(format!("game.spoken({id},'error')"));
        }
        calls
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

#[cfg(all(test, target_os = "macos"))]
mod tests;
