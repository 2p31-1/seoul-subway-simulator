//! Replays scripts/audio-parity.mjs: the web mixer and this port receive the
//! same frames and events at the same block and must give the same samples.
//! What the web mixer gave is recorded in rail/web. `PORT_WEB=run` runs it in
//! place of the records and `PORT_WEB=record` writes them again; both need
//! Node.js. AUDIO_WAV_DIR=dir also keeps the results as WAV files for
//! listening, those of the web only when it runs.
use super::*;
use crate::audio::sound::wav;
use serde_json::Value;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

const HZ: f64 = 48000.;

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

/// A stereo rendering, whole or as much as a record keeps of it.
pub(in crate::audio) struct Heard {
    length: usize,
    /// Every how many samples are kept. Odd, so that both channels are.
    step: usize,
    samples: Vec<f32>,
    /// Energy in each half second: 24 bands of the left channel, then both
    /// channels unfiltered.
    energy: Vec<[f64; 25]>,
}

const PART: usize = 24000;
const STEP: usize = 97;
/// Samples of a record are kept in ten millionths.
const FINE: f64 = 1e7;

impl Heard {
    fn new(stereo: &[f32], step: usize) -> Self {
        Self {
            length: stereo.len(),
            step,
            samples: stereo.iter().step_by(step).copied().collect(),
            energy: energy(stereo),
        }
    }
    pub(in crate::audio) fn len(&self) -> usize {
        self.length
    }
    /// Largest sample difference, largest band difference in dB and web RMS.
    /// Without its end `native` is compared up to the last whole half second.
    pub(in crate::audio) fn compare(&self, native: &[f32]) -> (f64, f64, f64) {
        assert!(native.len() <= self.length);
        let pairs = self.samples.iter().zip(native.iter().step_by(self.step));
        let peak = pairs.map(|(a, b)| f64::from(a - b).abs()).fold(0., f64::max);
        let whole = native.len() == self.length;
        let parts = if whole { self.energy.len() } else { native.len() / 2 / PART };
        let frames = if whole { native.len() / 2 } else { parts * PART };
        let ours = energy(native);
        let rms = |of: &[[f64; 25]], band: usize, n: usize| {
            f64::sqrt(of[..parts].iter().map(|e| e[band]).sum::<f64>() / n as f64)
        };
        let decibels = |of, band| 20. * rms(of, band, frames).max(1e-9).log10();
        let bands = (0..24).map(|b| (decibels(&self.energy, b) - decibels(&ours, b)).abs());
        (peak, bands.fold(0., f64::max), rms(&self.energy, 24, frames * 2))
    }
    fn record(&self) -> Value {
        let samples = self.samples.iter().map(|&x| (f64::from(x) * FINE).round() as i64);
        let energy = self.energy.iter().map(|e| e.to_vec());
        serde_json::json!({
            "length": self.length,
            "samples": samples.collect::<Vec<_>>(),
            "energy": energy.collect::<Vec<_>>(),
        })
    }
    fn recorded(v: &Value) -> Self {
        let samples = v["samples"].as_array().unwrap().iter();
        let energy = v["energy"].as_array().unwrap().iter();
        Self {
            length: v["length"].as_u64().unwrap() as usize,
            step: STEP,
            samples: samples.map(|x| (number(x) / FINE) as f32).collect(),
            energy: energy.map(|e| std::array::from_fn(|i| number(&e[i]))).collect(),
        }
    }
}

/// What the web mixer gave for a scenario and the messages it was given.
pub(in crate::audio) struct Reference {
    pub name: String,
    run: Value,
    pub heard: Heard,
    /// Every sample, when the web mixer has just run.
    all: Option<Vec<f32>>,
}

/// The web side of these scenarios, or of all without names.
pub(in crate::audio) fn web_output(tag: &str, scenarios: &[&str]) -> Vec<Reference> {
    let records = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/audio/rail/web");
    let mode = std::env::var("PORT_WEB").unwrap_or_default();
    assert!(["", "run", "record"].contains(&mode.as_str()), "PORT_WEB={mode}");
    let index = |dir: &Path| -> Vec<String> {
        serde_json::from_slice(&fs::read(dir.join("index.json")).unwrap()).unwrap()
    };
    // Nothing may be recorded yet while the web mixer is still here.
    let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public/audio/rail.js");
    if mode.is_empty() && (records.join("index.json").exists() || !web.exists()) {
        let names = if scenarios.is_empty() {
            index(&records)
        } else {
            scenarios.iter().map(|&s| s.to_owned()).collect()
        };
        let read = |name: String| {
            let file = fs::File::open(records.join(format!("{name}.bin"))).unwrap();
            let mut text = String::new();
            flate2::read::DeflateDecoder::new(file).read_to_string(&mut text).unwrap();
            let mut kept: Value = serde_json::from_str(&text).unwrap();
            let heard = Heard::recorded(&kept["heard"]);
            Reference { name, run: kept["run"].take(), heard, all: None }
        };
        return names.into_iter().map(read).collect();
    }
    let dir = std::env::temp_dir().join(format!("seoul-audio-{tag}-{}", std::process::id()));
    let status = Command::new("node")
        .arg("scripts/audio-parity.mjs")
        .arg(&dir)
        .args(scenarios)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("Node.js runs the web mixer");
    assert!(status.success());
    let names = index(&dir);
    // Those of a few scenarios are among all of them.
    let record = mode == "record" && scenarios.is_empty();
    if record {
        fs::create_dir_all(&records).unwrap();
        fs::write(records.join("index.json"), serde_json::to_string(&names).unwrap()).unwrap();
    }
    let read = |name: String| {
        let all = floats(&fs::read(dir.join(format!("{name}.f32"))).unwrap());
        let run: Value = serde_json::from_slice(&fs::read(dir.join(format!("{name}.json"))).unwrap()).unwrap();
        if record {
            let kept = serde_json::json!({"run": run, "heard": Heard::new(&all, STEP).record()});
            let file = fs::File::create(records.join(format!("{name}.bin"))).unwrap();
            let mut pack = flate2::write::DeflateEncoder::new(file, flate2::Compression::best());
            pack.write_all(kept.to_string().as_bytes()).unwrap();
            pack.finish().unwrap();
        }
        Reference { name, run, heard: Heard::new(&all, 1), all: Some(all) }
    };
    let found = names.into_iter().map(read).collect();
    fs::remove_dir_all(dir).unwrap();
    found
}

fn replay(run: &Value, frames: usize) -> Vec<f32> {
    let mut mixer = as_web(|| Mixer::new(
        HZ,
        &Train {
            code: run["code"].as_str().unwrap(),
            number: run["number"].as_str().unwrap(),
            length: number(&run["length"]),
        },
    ));
    let mut commands = run["commands"].as_array().unwrap().iter().peekable();
    let mut stereo = Vec::with_capacity(frames * 2);
    let (mut left, mut right) = ([0.; BLOCK], [0.; BLOCK]);
    for block in 0..frames / BLOCK {
        while let Some(c) = commands.next_if(|c| c[0].as_u64() == Some(block as u64)) {
            let msg = &c[1];
            if msg["type"] == "event" {
                let name = message::event(msg["name"].as_str().unwrap()).unwrap();
                mixer.event(name, number(&msg["at"]), number(&msg["side"]));
            } else {
                mixer.frame(message::frame(msg).unwrap());
            }
        }
        mixer.render(&mut left, &mut right);
        stereo.extend(left.iter().zip(&right).flat_map(|(l, r)| [*l, *r]));
    }
    assert!(commands.next().is_none());
    stereo
}

/// See `Heard::energy`. The bands are logarithmic, from 50 Hz to 12 kHz.
fn energy(stereo: &[f32]) -> Vec<[f64; 25]> {
    let mut found = vec![[0.; 25]; (stereo.len() / 2).div_ceil(PART)];
    for band in 0..24 {
        let hz = 50. * 240_f64.powf(band as f64 / 23.);
        let mut mode = [0.; 4];
        let w = TAU * hz / HZ;
        let alpha = w.sin() / 8.;
        for (i, &x) in stereo.iter().step_by(2).enumerate() {
            let y = (alpha * (f64::from(x) - mode[1]) + 2. * w.cos() * mode[2]
                - (1. - alpha) * mode[3])
                / (1. + alpha);
            mode = [f64::from(x), mode[0], y, mode[2]];
            found[i / PART][band] += y * y;
        }
    }
    for (i, &x) in stereo.iter().enumerate() {
        found[i / 2 / PART][24] += f64::from(x) * f64::from(x);
    }
    found
}

/// The web mixer's output for messages recorded elsewhere, each with the
/// block it precedes. The first one opens the ride.
#[cfg(feature = "web-oracle")]
pub(in crate::audio) fn web_replay(commands: &[Value], frames: usize) -> Vec<f32> {
    let dir = std::env::temp_dir().join(format!("seoul-audio-replay-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("messages.json");
    let run = serde_json::json!({"frames": frames, "commands": commands});
    fs::write(&file, run.to_string()).unwrap();
    let status = Command::new("node")
        .args(["scripts/audio-parity.mjs", "--replay"])
        .arg(&file)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("Node.js runs the web mixer");
    assert!(status.success());
    let out = floats(&fs::read(dir.join("messages.json.f32")).unwrap());
    fs::remove_dir_all(dir).unwrap();
    out
}

fn floats(bytes: &[u8]) -> Vec<f32> {
    let words = bytes.as_chunks::<4>().0.iter();
    words.map(|b| f32::from_le_bytes(*b)).collect()
}

#[cfg(feature = "web-oracle")]
pub(in crate::audio) fn compare(web: &[f32], native: &[f32]) -> (f64, f64, f64) {
    assert_eq!(web.len(), native.len());
    Heard::new(web, 1).compare(native)
}

/// The kept samples and bands must be enough to notice a small change.
#[test]
fn a_record_notices_a_changed_sound() {
    let tone = |gain: f64, hz: f64| -> Vec<f32> {
        let at = |i: usize| (gain * f64::sin(TAU * hz * i as f64 / HZ)) as f32;
        (0..PART * 3).flat_map(|i| [at(i), at(i)]).collect()
    };
    let web = tone(0.1, 440.);
    let kept = Heard::recorded(&Heard::new(&web, STEP).record());
    let (peak, bands, level) = kept.compare(&web);
    assert!(peak < 1e-7 && bands < 1e-9 && (level - 0.1 / f64::sqrt(2.)).abs() < 1e-4);
    let (peak, bands, _) = kept.compare(&web[..PART * 5]);
    assert!(peak < 1e-7 && bands < 1e-9);
    // A hundredth louder, and a hundredth of a hertz higher.
    assert!(kept.compare(&tone(0.101, 440.)).1 > 0.01);
    assert!(kept.compare(&tone(0.1, 440.01)).0 > 3e-5);
}

#[test]
fn native_mixer_matches_the_web_mixer_sample_by_sample() {
    let keep = std::env::var_os("AUDIO_WAV_DIR");
    let mut failed = Vec::new();
    let list = web_output("mixer", &[]);
    assert!(list.len() > 45);
    for Reference { name, run, heard, all } in &list {
        let native = replay(run, heard.len() / 2);
        let (peak, bands, level) = heard.compare(&native);
        println!(
            "{name:20} web {:6.2} dBFS  max |delta| {peak:.2e}  worst band {bands:.4} dB",
            20. * level.log10()
        );
        if let Some(keep) = &keep {
            let keep = Path::new(keep);
            if let Some(web) = all {
                fs::write(keep.join(format!("{name}-web.wav")), wav(web)).unwrap();
            }
            fs::write(keep.join(format!("{name}-metal.wav")), wav(&native)).unwrap();
        }
        assert!(level > 0.003, "{name} is silent");
        // One 16-bit step is 3e-5.
        if peak > 3e-5 || bands > 0.01 {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}
