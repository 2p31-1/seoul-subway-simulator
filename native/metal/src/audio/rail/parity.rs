//! Replays scripts/audio-parity.mjs: the web mixer and this port receive the
//! same frames and events at the same block and must give the same samples.
//! AUDIO_WAV_DIR=dir also keeps both results as WAV files for listening.
use super::*;
use crate::audio::sound::wav;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const HZ: f64 = 48000.;

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

/// Run the web side. Without names it renders every scenario.
pub(in crate::audio) fn web_output(tag: &str, scenarios: &[&str]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("seoul-audio-{tag}-{}", std::process::id()));
    let status = Command::new("node")
        .arg("scripts/audio-parity.mjs")
        .arg(&dir)
        .args(scenarios)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("Node.js runs the web mixer");
    assert!(status.success());
    dir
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

fn rms(x: impl Iterator<Item = f64>) -> f64 {
    let (n, sum) = x.fold((0., 0.), |(n, sum), x| (n + 1., sum + x * x));
    f64::sqrt(sum / n)
}

// Level in dB of 24 logarithmic bands from 50 Hz to 12 kHz, left channel.
fn spectrum(stereo: &[f32]) -> Vec<f64> {
    (0..24)
        .map(|band| {
            let hz = 50. * 240_f64.powf(f64::from(band) / 23.);
            let mut mode = [0.; 4];
            let w = TAU * hz / HZ;
            let alpha = w.sin() / 8.;
            let filtered = stereo.iter().step_by(2).map(|&x| {
                let y = (alpha * (f64::from(x) - mode[1]) + 2. * w.cos() * mode[2]
                    - (1. - alpha) * mode[3])
                    / (1. + alpha);
                mode = [f64::from(x), mode[0], y, mode[2]];
                y
            });
            20. * rms(filtered).max(1e-9).log10()
        })
        .collect()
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

pub(in crate::audio) fn floats(bytes: &[u8]) -> Vec<f32> {
    let words = bytes.as_chunks::<4>().0.iter();
    words.map(|b| f32::from_le_bytes(*b)).collect()
}

/// Largest sample difference, largest band difference in dB and web RMS.
pub(in crate::audio) fn compare(web: &[f32], native: &[f32]) -> (f64, f64, f64) {
    assert_eq!(web.len(), native.len());
    let pairs = web.iter().zip(native);
    let peak = pairs.map(|(a, b)| f64::from(a - b).abs());
    let bands = spectrum(web)
        .into_iter()
        .zip(spectrum(native))
        .map(|(a, b)| (a - b).abs());
    (
        peak.fold(0., f64::max),
        bands.fold(0., f64::max),
        rms(web.iter().map(|&x| f64::from(x))),
    )
}

#[test]
fn native_mixer_matches_the_web_mixer_sample_by_sample() {
    let dir = web_output("mixer", &[]);
    let read = |name: &str| fs::read(dir.join(name)).unwrap();
    let json = |name: &str| serde_json::from_slice::<Value>(&read(name)).unwrap();
    let keep = std::env::var_os("AUDIO_WAV_DIR");
    let mut failed = Vec::new();
    let list = json("index.json");
    assert!(list.as_array().unwrap().len() > 45);
    for name in list.as_array().unwrap() {
        let name = name.as_str().unwrap();
        let web = floats(&read(&format!("{name}.f32")));
        let native = replay(&json(&format!("{name}.json")), web.len() / 2);
        let (peak, bands, level) = compare(&web, &native);
        println!(
            "{name:20} web {:6.2} dBFS  max |delta| {peak:.2e}  worst band {bands:.4} dB",
            20. * level.log10()
        );
        if let Some(keep) = &keep {
            let keep = Path::new(keep);
            fs::write(keep.join(format!("{name}-web.wav")), wav(&web)).unwrap();
            fs::write(keep.join(format!("{name}-metal.wav")), wav(&native)).unwrap();
        }
        assert!(level > 0.003, "{name} is silent");
        // One 16-bit step is 3e-5.
        if peak > 3e-5 || bands > 0.01 {
            failed.push(name.to_owned());
        }
    }
    fs::remove_dir_all(&dir).unwrap();
    assert!(failed.is_empty(), "{failed:?}");
}
