//! Renders into memory. No test opens an output queue.
use super::{
    engine::{Command, Engine},
    page::decode,
    rail::{Mixer, Train},
    *,
};
use serde_json::json;
use std::sync::Arc;

const HZ: usize = RATE as usize;

fn tone(samples: &[f32], hz: f32) -> f32 {
    let (mut x, mut y) = (0., 0.);
    for (i, &v) in samples.iter().enumerate() {
        let (s, c) = (i as f32 / RATE * std::f32::consts::TAU * hz).sin_cos();
        x += v * s;
        y += v * c;
    }
    2. * x.hypot(y) / samples.len() as f32
}
#[test]
fn peaks_bend_without_a_step_and_never_pass_full_scale() {
    use engine::bend;
    let mut last = bend(-4.);
    for i in -3999..=4000 {
        let (x, y) = (i as f32 / 1000., bend(i as f32 / 1000.));
        assert!(y >= last && y - last < 0.00101 && y.abs() <= 1., "{x} {y}");
        assert!(x.abs() > 0.8 || x == y);
        last = y;
    }
}

/// Inside a car on lines 1, 4, 5 and 7 (docs/seoul-audio.md): below 160 Hz a
/// running train is louder than all of it is A-weighted, and a standing one
/// hums at 120 Hz. With AUDIO_WAV_DIR=dir it also keeps what it heard.
#[test]
fn a_car_booms_and_hums_like_the_recorded_ones() {
    let ride = |code: &str, speed: f64, camera: rail::Camera| {
        let mut mixer = Mixer::new(f64::from(RATE), &Train { code, number: "312025", length: 20. });
        let (mut left, mut right) = ([0.; 128], [0.; 128]);
        let mut out = Vec::new();
        for i in 0..10 * HZ / 128 {
            let at = (i * 128) as f64 / f64::from(RATE);
            if i % 16 == 0 {
                mixer.frame(rail::Frame {
                    at,
                    speed,
                    position: 1000. + speed * at,
                    camera,
                    volume: 0.74,
                    tunnel: true,
                    ..Default::default()
                });
            }
            mixer.render(&mut left, &mut right);
            out.extend(left.iter().zip(&right).flat_map(|(l, r)| [*l, *r]));
        }
        if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
            let name = format!("steady-{code}-{speed}-{camera:?}.wav");
            std::fs::write(std::path::Path::new(&dir).join(name), sound::wav(&out)).unwrap();
        }
        out[4 * HZ..].iter().step_by(2).copied().collect::<Vec<_>>()
    };
    // Power of bands a quarter of an octave wide, from tones of 0.1 s.
    let bands = |heard: &[f32]| -> Vec<(f32, f32)> {
        let part = HZ / 10;
        (0..34)
            .map(|i| {
                let hz = 31.5 * 2_f32.powf(i as f32 / 4.);
                let width = hz * (2_f32.powf(0.125) - 2_f32.powf(-0.125));
                let parts = heard.chunks_exact(part);
                let n = parts.len() as f32;
                let power = parts.map(|p| tone(p, hz).powi(2) / 2.).sum::<f32>() / n;
                // A rectangular window of 0.1 s passes 10 Hz of noise.
                (hz, power * width / 10.)
            })
            .collect()
    };
    let weight = |hz: f32| {
        let f = hz * hz;
        let (a, b, c, d) = (20.6_f32.powi(2), 107.7_f32.powi(2), 737.9_f32.powi(2), 12194_f32.powi(2));
        (1.2589 * d * f * f / ((f + a) * ((f + b) * (f + c)).sqrt() * (f + d))).powi(2)
    };
    for code in ["K1", "K3", "K4", "K5", "K9"] {
        let bands = bands(&ride(code, 20., rail::Camera::Passenger));
        let low: f32 = bands.iter().filter(|b| (45. ..180.).contains(&b.0)).map(|b| b.1).sum();
        let all: f32 = bands.iter().map(|b| b.1 * weight(b.0)).sum();
        let boom = 10. * (low / all).log10();
        println!("{code}: below 160 Hz {boom:+.1} dB against dB(A) {:.1}", 10. * all.log10());
        assert!((2. ..8.).contains(&boom), "{code} {boom}");
        let still = ride(code, 0., rail::Camera::Passenger);
        let [mains, wrong] = [120., 100.].map(|hz| tone(&still, hz));
        println!("  standing: 120 Hz {mains:.4}, 100 Hz {wrong:.4}");
        assert!(mains > 4. * wrong, "{code}");
    }
    ride("K4", 20., rail::Camera::Cab);
    ride("K4", 20., rail::Camera::Exterior);
}

#[test]
fn simulator_is_silent_unless_audio_is_requested() {
    // (simulator, SEOUL_MUTE, SEOUL_AUDIO)
    assert!(silence(true, false, false));
    assert!(!silence(true, false, true));
    assert!(silence(true, true, true));
    assert!(!silence(false, false, false));
    assert!(silence(false, true, false));
}

#[test]
fn a_new_ride_hands_the_old_mixer_back_to_the_app_thread() {
    let mut engine = Engine::new();
    let mut ride = || {
        let train = Train { code: "K3", number: "312025", length: 20. };
        let mixer = Mixer::new(f64::from(RATE), &train);
        engine.receive(Command::Ride(Some(Box::new(mixer))));
        engine.retired.len()
    };
    assert_eq!((ride(), ride()), (0, 1));
}

#[test]
fn transfer_music_starts_follows_volume_and_stops() {
    let mut engine = Engine::new();
    let mut play = |commands: Vec<Command>, frames: usize| {
        commands.into_iter().for_each(|c| engine.receive(c));
        let mut out = vec![0.; frames * 2];
        engine.render(&mut out, &local::Bank::default());
        out
    };
    let flat = || Arc::new([vec![0.5; 24000], vec![0.25; 24000]]);
    let tune = |id| {
        Command::Music(music::Tune {
            id,
            volume: 0.8,
            hz: 24000.,
            source: music::Source::Cue(flat()),
        })
    };
    let out = play(vec![tune(1)], 4800);
    assert!((out[0] - 0.4).abs() < 1e-6 && (out[1] - 0.2).abs() < 1e-6);
    let volume = |id, v, s| decode(&json!({"type":"music-volume","id":id,"volume":v,"seconds":s}));
    let out = play(
        vec![volume(2, 0., 0.).unwrap(), volume(1, 0.4, 0.01).unwrap()],
        4800,
    );
    assert!((out[9598] - 0.2).abs() < 1e-4);
    let stop = decode(&json!({"type":"music-stop","id":1,"seconds":0.02})).unwrap();
    let out = play(vec![stop], 4800);
    assert!(out[200] > 0.05 && out[2000..].iter().all(|x| *x == 0.));
    // A cue of one second lasts one second.
    let out = play(vec![tune(3)], 2 * HZ);
    assert!(out[2 * HZ - 8] > 0.39 && out[2 * HZ + 8..].iter().all(|x| *x == 0.));
}

#[test]
fn messages_of_the_web_page_drive_the_same_engine() {
    let mut engine = Engine::new();
    let frame = |at: f64, notch: i32| {
        json!({"type":"frame","at":at,"speed":5.0,"position":1000.0 + 5. * at,"camera":"cab",
            "half":100,"earOffset":98,"passing":null,"rate":1,"paused":false,"volume":0.74,
            "station":0,"tunnel":1,"curve":0,"power":f64::from(notch) / 5.,
            "brake":0,"regen":0,"air":0,"cutOut":false,"carIndex":0,"motor":false,"cylinder":0,
            "side":-1,"doors":0,"drive":true,"notch":notch})
    };
    for m in [
        json!({"type":"open","code":"K1","length":20,"number":"312025"}),
        frame(0., 5),
        json!({"type":"event","name":"depart","at":0,"side":1}),
    ] {
        engine.receive(decode(&m).unwrap_or_else(|| panic!("{m}")));
    }
    let mut out = Vec::new();
    for i in 1..=60 {
        engine.receive(decode(&frame(f64::from(i) / 60., 5)).unwrap());
        let mut block = vec![0.; 2 * HZ / 60];
        engine.render(&mut block, &local::Bank::default());
        out.extend(block.into_iter().step_by(2));
    }
    assert!(tone(&out[HZ / 2..], 1300.) > 0.003);
    engine.receive(decode(&json!({"type":"dispose"})).unwrap());
    let mut block = vec![1.; 1024];
    engine.render(&mut block, &local::Bank::default());
    assert!(block.iter().all(|x| *x == 0.));
    for bad in [
        json!({}),
        json!({"type":"frame"}),
        json!({"type":"speak","id":1}),
        json!({"type":"open","code":"","length":20}),
        json!({"type":"event","name":"derail","at":0,"side":1}),
    ] {
        assert!(decode(&bad).is_none(), "{bad}");
    }
}

/// Time before the first picture and at a departure, on the thread which
/// draws. cargo test --release -- --ignored --nocapture start_cost
#[test]
#[ignore = "prints a measurement"]
fn start_cost() {
    let time = |name: &str, work: &dyn Fn()| {
        for run in ["first", "second"] {
            let start = std::time::Instant::now();
            work();
            println!("{name}, {run}: {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
        }
    };
    time("speech", &|| drop(speech::Speech::new()));
    // What a departure takes when the system has not listed them.
    time("voices so far", &|| println!("{:?}", speech::Speech::new().voices(false).map(|v| v.len())));
    time("voices", &|| drop(speech::Speech::new().voices(true)));
    time("queue", &|| drop(device::Queue::offline()));
    let train = Train { code: "K3", number: "312025", length: 20. };
    time("mixer", &|| drop(Mixer::new(f64::from(RATE), &train)));
}
