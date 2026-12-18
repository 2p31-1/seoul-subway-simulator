//! Replays scripts/audio-parity.mjs: the web mixer and this port receive the
//! same frames and events at the same block and must give the same samples.
//! AUDIO_WAV_DIR=dir also keeps both results as WAV files for listening.
use super::*;
use serde_json::Value;
use std::{fs, path::Path, process::Command};

const HZ: f64 = 48000.;

fn number(v: &Value) -> f64 {
    v.as_f64()
        .or_else(|| v.as_bool().map(f64::from))
        .unwrap_or(f64::INFINITY)
}

fn frame(m: &Value) -> Frame {
    let n = |key: &str| number(&m[key]);
    let on = |key: &str| m[key].as_bool().unwrap();
    Frame {
        at: n("at"),
        speed: n("speed"),
        position: n("position"),
        camera: match m["camera"].as_str().unwrap() {
            "cab" => Camera::Cab,
            "passenger" => Camera::Passenger,
            "window" => Camera::Window,
            "front" => Camera::Front,
            _ => Camera::Exterior,
        },
        half: n("half"),
        ear_offset: n("earOffset"),
        passing: n("passing"),
        rate: n("rate"),
        paused: on("paused"),
        volume: n("volume"),
        station: n("station"),
        clearance: n("clearance"),
        tunnel: n("tunnel") != 0.,
        curve: n("curve"),
        power: n("power"),
        regen: n("regen"),
        air: n("air"),
        cut_out: on("cutOut"),
        car: n("carIndex") as usize,
        motor: on("motor"),
        cylinder: n("cylinder"),
        side: n("side"),
        doors: n("doors"),
        drive: on("drive"),
        notch: n("notch") as i32,
        derailment: m.get("derailment").map(|d| Derailment {
            cause: match d["cause"].as_str().unwrap() {
                "collision" => Cause::Collision,
                "buffer" => Cause::Buffer,
                _ => Cause::Overspeed,
            },
            speed: number(&d["speed"]),
            side: number(&d["side"]),
            elapsed: number(&d["elapsed"]),
            duration: number(&d["duration"]),
            car: number(&d["car"]) as usize,
        }),
    }
}

fn event(name: &str) -> Event {
    match name {
        "close" => Event::Close,
        "buzzer" => Event::Buzzer,
        "lock" => Event::Lock,
        "unlock" => Event::Unlock,
        "opened" => Event::Opened,
        "depart" => Event::Depart,
        "arrival" => Event::Arrival,
        "brake" => Event::Brake,
        "miss" => Event::Miss,
        "approach" => Event::Approach,
        _ => panic!("{name} has no sound"),
    }
}

fn replay(run: &Value, frames: usize) -> Vec<f32> {
    let mut mixer = Mixer::new(
        HZ,
        &Train {
            code: run["code"].as_str().unwrap(),
            number: run["number"].as_str().unwrap(),
            length: number(&run["length"]),
        },
    );
    let mut commands = run["commands"].as_array().unwrap().iter().peekable();
    let mut stereo = Vec::with_capacity(frames * 2);
    let (mut left, mut right) = ([0.; BLOCK], [0.; BLOCK]);
    for block in 0..frames / BLOCK {
        while let Some(c) = commands.next_if(|c| c[0].as_u64() == Some(block as u64)) {
            let msg = &c[1];
            if msg["type"] == "event" {
                let name = event(msg["name"].as_str().unwrap());
                mixer.event(name, number(&msg["at"]), number(&msg["side"]));
            } else {
                mixer.frame(frame(msg));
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

fn wav(path: &Path, stereo: &[f32]) {
    let bytes = stereo.len() as u32 * 2;
    let mut out = Vec::new();
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    out.extend((HZ as u32).to_le_bytes());
    out.extend((HZ as u32 * 4).to_le_bytes());
    out.extend(b"\x04\0\x10\0data");
    out.extend(bytes.to_le_bytes());
    for x in stereo {
        out.extend(((x * 32767.).round() as i16).to_le_bytes());
    }
    fs::write(path, out).unwrap();
}

#[test]
fn native_mixer_matches_the_web_mixer_sample_by_sample() {
    let dir = std::env::temp_dir().join(format!("seoul-audio-parity-{}", std::process::id()));
    let status = Command::new("node")
        .arg("scripts/audio-parity.mjs")
        .arg(&dir)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("Node.js runs the web mixer");
    assert!(status.success());
    let read = |name: &str| fs::read(dir.join(name)).unwrap();
    let json = |name: &str| serde_json::from_slice::<Value>(&read(name)).unwrap();
    let keep = std::env::var_os("AUDIO_WAV_DIR");
    let mut failed = Vec::new();
    let list = json("index.json");
    assert!(list.as_array().unwrap().len() > 45);
    for name in list.as_array().unwrap() {
        let name = name.as_str().unwrap();
        let web: Vec<f32> = read(&format!("{name}.f32"))
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        let native = replay(&json(&format!("{name}.json")), web.len() / 2);
        let delta = |(a, b): (&f32, &f32)| f64::from(a - b);
        let peak = web
            .iter()
            .zip(&native)
            .map(|x| delta(x).abs())
            .fold(0., f64::max);
        let level = rms(web.iter().map(|&x| f64::from(x)));
        let error = rms(web.iter().zip(&native).map(delta));
        let bands = spectrum(&web)
            .into_iter()
            .zip(spectrum(&native))
            .map(|(a, b)| (a - b).abs())
            .fold(0., f64::max);
        println!(
            "{name:20} web {:6.2} dBFS  max |delta| {peak:.2e}  rms delta {error:.2e}  worst band {bands:.4} dB",
            20. * level.log10()
        );
        if let Some(keep) = &keep {
            wav(&Path::new(keep).join(format!("{name}-web.wav")), &web);
            wav(&Path::new(keep).join(format!("{name}-metal.wav")), &native);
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
