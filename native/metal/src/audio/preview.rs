//! `AUDIO_ROUTE=K4 AUDIO_WAV=target/off.wav cargo test --release audio::preview::offline_wav -- --ignored --nocapture`
//! Add `AUDIO_SAMPLED=on` and a supported local WAV to audition the same drive
//! with the optional layer. An explicit ON request never silently falls back.
use super::{Input, RATE, Synth, fleet, local::Bank};
use std::env;
use std::f32::consts::TAU;
use std::fs::File;
use std::io::{self, BufWriter, Write};

fn saloon(route: &str, speed: f32, notch: i32) -> Input {
    Input {
        fleet: fleet(route),
        speed,
        notch,
        inside: true,
        level: 0.65,
        ..Default::default()
    }
}

// Feed one continuous mixer at 100 Hz, including across notch changes.
fn run(synth: &mut Synth, input: Input, end: f32, ticks: usize) -> Vec<f32> {
    run_with_bank(synth, input, end, ticks, &Bank::default())
}

fn run_with_bank(
    synth: &mut Synth,
    mut input: Input,
    end: f32,
    ticks: usize,
    bank: &Bank,
) -> Vec<f32> {
    let block = 2 * (RATE as usize / 100);
    let mut stereo = vec![0.; ticks * block];
    let start = input.speed;
    for (i, samples) in stereo.chunks_exact_mut(block).enumerate() {
        input.speed = start + (end - start) * (i + 1) as f32 / ticks as f32;
        synth.render_with_bank(input, samples, bank);
    }
    assert!(stereo.iter().all(|x| x.is_finite() && x.abs() < 1.));
    stereo
}

// Strongest spectral line in a 100 ms window of the stereo downmix.
fn peak(samples: &[f32], band: std::ops::RangeInclusive<usize>) -> f32 {
    let frames = RATE as usize / 10;
    assert_eq!(samples.len(), frames * 2);
    let mut best = 0_f32;
    for hz in band.step_by(10) {
        let (mut re, mut im) = (0., 0.);
        for (i, pair) in samples.chunks_exact(2).enumerate() {
            let (s, c) = (TAU * hz as f32 * i as f32 / RATE).sin_cos();
            re += (pair[0] + pair[1]) * c;
            im += (pair[0] + pair[1]) * s;
        }
        best = best.max(re.hypot(im) / frames as f32);
    }
    best
}

#[test]
fn line_seven_trades_upper_whine_for_lower_tone_while_accelerating() {
    let mut synth = Synth::new();
    let audio = run(&mut synth, saloon("K7", 4.2, 5), 6.9, 300);
    let windows = audio.chunks_exact(2 * (RATE as usize / 10));
    // The recorded transition has overlapping bands, not a glide or a gap.
    let mut bands = windows
        .skip(4) // let the mixer settle
        .map(|w| (peak(w, 750..=880), peak(w, 1200..=1400)));
    assert!(bands.any(|(low, high)| high > 3. * low && high > 0.004));
    assert!(bands.any(|(low, high)| low > 0.002 && high > 0.002));
    assert!(bands.any(|(low, high)| low > 3. * high && low > 0.004));
}

#[test]
fn coasting_releases_whine_gradually_then_power_restores_it() {
    let mut synth = Synth::new();
    let power = saloon("K1", 5., 5);
    let before = run(&mut synth, power, 5., 50);
    let coast = run(&mut synth, saloon("K1", 5., 0), 5., 50);
    let after = run(&mut synth, power, 5., 50);
    let n = before.len() / 5;
    let whine = |w: &[f32]| peak(w, 1280..=1320);
    let full = whine(&before[4 * n..]);
    let tail = whine(&coast[..n]);
    let off = whine(&coast[4 * n..]);
    let restored = whine(&after[4 * n..]);
    assert!(full > 0.005 && restored > full * 0.7, "{full} {restored}");
    assert!(tail > full * 0.1 && tail < full * 0.9, "{full} {tail}");
    assert!(off < full * 0.1, "{full} {off}");
}

#[test]
#[ignore = "requires a local K4 or K5 motor WAV"]
fn local_ab_tracks_the_same_timeline() {
    let bank = Bank::load();
    assert!(
        !bank.is_empty(),
        "set SEOUL_METAL_K4_WAV or SEOUL_METAL_K5_WAV"
    );
    for (route, kmh) in [("K4", 31.), ("K5", 25.)] {
        if !bank.supports(fleet(route)) {
            continue;
        }
        let mut switched = Synth::new();
        let mut always_on = Synth::new();
        let mut clean = Synth::new();
        let mut f = saloon(route, kmh / 3.6, 5);
        for on in [false, true, false, true] {
            f.sampled = on;
            let a = run_with_bank(&mut switched, f, f.speed, 60, &bank);
            let b = run_with_bank(
                &mut always_on,
                Input { sampled: true, ..f },
                f.speed,
                60,
                &bank,
            );
            let dry = run(&mut clean, f, f.speed, 60);
            // Allow the body resonators to decay after the 30 ms ramp.
            let start = a.len() / 2;
            let diff = |other: &[f32]| {
                a[start..]
                    .iter()
                    .zip(&other[start..])
                    .map(|(x, y)| (x - y).abs())
                    .fold(0_f32, f32::max)
            };
            let (wet_error, dry_error) = (diff(&b), diff(&dry));
            println!("{route} ON={on}: max delta vs ON {wet_error:.7}, vs synth {dry_error:.7}");
            assert!(if on {
                wet_error < 1e-5 && dry_error > 1e-4
            } else {
                dry_error < 1e-5 && wet_error > 1e-4
            });
        }
    }
}

#[test]
#[ignore = "offline WAV export: set AUDIO_ROUTE and AUDIO_WAV; run with --release --ignored --nocapture"]
fn offline_wav() -> io::Result<()> {
    let route = env::var("AUDIO_ROUTE").expect("set AUDIO_ROUTE to a route code, e.g. K7");
    let path = env::var_os("AUDIO_WAV").expect("set AUDIO_WAV to the output file");
    let sampled = match env::var("AUDIO_SAMPLED").as_deref() {
        Ok("on") => true,
        Ok("off") | Err(env::VarError::NotPresent) => false,
        _ => panic!("AUDIO_SAMPLED must be on or off"),
    };
    let bank = if sampled {
        Bank::load()
    } else {
        Bank::default()
    };
    assert!(
        !sampled || bank.supports(fleet(&route)),
        "no local WAV for {route}"
    );
    // 0.9 m/s² to 64.8 km/h, slight coast drag, then service braking.
    let segments = [
        ("power", 5, 0., 18., 2000),
        ("coast", 0, 18., 17.8, 400),
        ("brake", -7, 17.8, 0., 2000),
        ("release", 0, 0., 0., 100),
    ];
    let rate = RATE as u32;
    let bytes = segments.iter().map(|s| s.4).sum::<usize>() as u32 * (rate / 100) * 4;
    let mut out = BufWriter::new(File::create(path)?);
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?; // PCM
    out.write_all(&2u16.to_le_bytes())?; // stereo
    out.write_all(&rate.to_le_bytes())?;
    out.write_all(&(rate * 4).to_le_bytes())?;
    out.write_all(&4u16.to_le_bytes())?;
    out.write_all(&16u16.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())?;

    let mut synth = Synth::new();
    for (name, notch, start, end, ticks) in segments {
        let input = Input {
            sampled,
            ..saloon(&route, start, notch)
        };
        let samples = run_with_bank(&mut synth, input, end, ticks, &bank);
        let mut energy = 0_f64;
        let mut peak = 0_f32;
        for &x in &samples {
            energy += f64::from(x).powi(2);
            peak = peak.max(x.abs());
            out.write_all(&((x * 32767.).round() as i16).to_le_bytes())?;
        }
        let rms_db = 10. * (energy / samples.len() as f64).log10();
        let peak_db = 20. * peak.log10();
        println!(
            "{route} {name} {}s: RMS {rms_db:.2} dBFS, peak {peak_db:.2} dBFS",
            ticks / 100
        );
    }
    out.flush()
}
