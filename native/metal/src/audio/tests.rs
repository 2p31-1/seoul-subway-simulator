//! Renders into memory. No test opens an output queue.
use super::{
    engine::{Command, Engine},
    page::decode,
    rail::{Mixer, Train},
    *,
};
use seoul_port::around::{Grip, Signal, Wiper};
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

/// Power of bands a quarter of an octave wide, from tones of 0.1 s.
fn bands(heard: &[f32]) -> Vec<(f32, f32)> {
    let part = HZ / 10;
    let band = |i: usize| {
        let hz = 31.5 * 2_f32.powf(i as f32 / 4.);
        let width = hz * (2_f32.powf(0.125) - 2_f32.powf(-0.125));
        let parts = heard.chunks_exact(part);
        let n = parts.len() as f32;
        let power = parts.map(|p| tone(p, hz).powi(2) / 2.).sum::<f32>() / n;
        // A rectangular window of 0.1 s passes 10 Hz of noise.
        (hz, power * width / 10.)
    };
    (0..34).map(band).collect()
}
/// What A-weighting makes of the power at a frequency.
fn weight(hz: f32) -> f32 {
    let f = hz * hz;
    let (a, b, c, d) = (20.6_f32.powi(2), 107.7_f32.powi(2), 737.9_f32.powi(2), 12194_f32.powi(2));
    (1.2589 * d * f * f / ((f + a) * ((f + b) * (f + c)).sqrt() * (f + d))).powi(2)
}
/// dB(A) against full scale.
fn loudness(heard: &[f32]) -> f32 {
    10. * bands(heard).iter().map(|b| b.1 * weight(b.0)).sum::<f32>().log10()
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

/// Rain, a walk and a bridge, against the train beside them. With
/// AUDIO_WAV_DIR=dir it also keeps what it heard.
#[test]
fn the_surroundings_are_heard_beside_the_train() {
    use rail::{Around, Camera, Frame};
    let play = |name: &str, frame: Frame, around: Around| {
        let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K4", number: "", length: 20. });
        let (mut left, mut right) = ([0.; 128], [0.; 128]);
        let mut out = Vec::new();
        for i in 0..12 * HZ / 128 {
            let at = (i * 128) as f64 / f64::from(RATE);
            if i % 16 == 0 {
                mixer.around(around);
                mixer.frame(Frame { at, position: 1000. + frame.speed * at, ..frame });
            }
            mixer.render(&mut left, &mut right);
            out.extend(left.iter().zip(&right).flat_map(|(l, r)| [*l, *r]));
        }
        if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
            std::fs::write(std::path::Path::new(&dir).join(format!("around-{name}.wav")), sound::wav(&out)).unwrap();
        }
        let heard: Vec<f32> = out[4 * HZ..].iter().step_by(2).copied().collect();
        let peak = heard.iter().fold(0_f32, |a, x| a.max(x.abs()));
        println!("{name:16} {:6.1} dB(A), peak {peak:.3}", loudness(&heard));
        heard
    };
    let dry = Around { volume: 0.74, ..Default::default() };
    let wet = Around { rain: 1., ..dry };
    let away = Around { away: true, sky: 1., ..dry };
    let frame = |camera, speed| Frame { camera, speed, volume: 0.74, ..Default::default() };
    // Someone far from the train hears next to nothing of it.
    let far = Frame { volume: 0.74 * 0.05, ..frame(Camera::Exterior, 0.) };

    let level = |name: &str, frame: Frame, around: Around| loudness(&play(name, frame, around));
    let saloon = level("saloon", frame(Camera::Passenger, 0.), dry);
    let rain = level("saloon-rain", frame(Camera::Passenger, 0.), wet);
    let cab = level("cab", frame(Camera::Cab, 20.), dry);
    let screen = level("cab-rain", frame(Camera::Cab, 20.), wet);
    let running = level("saloon-20", frame(Camera::Passenger, 20.), dry);
    let running_wet = level("saloon-20-rain", frame(Camera::Passenger, 20.), wet);
    // Clear while it stands, and under the noise of the running train.
    assert!((1. ..7.).contains(&(rain - saloon)), "{saloon} {rain}");
    assert!((0. ..4.).contains(&(screen - cab)), "{cab} {screen}");
    assert!((-0.2..2.5).contains(&(running_wet - running)), "{running} {running_wet}");

    let nothing = level("far", far, dry);
    let street = level("street", far, away);
    let storm = level("street-rain", far, Around { rain: 1., ..away });
    let stroll = Around { pace: 1.5, ..away };
    let hall = Around { sky: 0., hall: 1., walls: 1., ..stroll };
    level("street-walk", far, stroll);
    level("street-snow", far, Around { snow: 1., ..stroll });
    let quiet = [0., 0.4, 1., 1.8].map(|snow| level(&format!("street-snow-{snow}"), far, Around { snow, ..away }));
    assert!(quiet.windows(2).all(|q| q[1] < q[0] - 0.5), "{quiet:?}");
    let run = level("hall-run", far, Around { pace: 5., ..hall });
    let still = level("hall", far, Around { pace: 0., ..hall });
    level("glide", far, Around { wind: 25., ..away });
    let platform = level("exterior-20", frame(Camera::Exterior, 20.), away);
    assert!(street > nothing + 3. && street < running - 6., "{nothing} {street}");
    assert!(storm > street + 5. && storm < platform, "{street} {storm} {platform}");
    assert!(run > still + 1., "{still} {run}");

    // Steps follow one another at the pace of a walk: 1.5 m/s, 0.755 m each.
    let steps = play("hall-walk", far, hall);
    let every = |steps: &[f32], [from, to]: [usize; 2]| {
        let loud: Vec<f32> = steps.chunks(HZ / 100).map(|c| c.iter().map(|x| x * x).sum::<f32>()).collect();
        let alike = |lag: usize| loud.iter().zip(&loud[lag..]).map(|(a, b)| a * b).sum::<f32>();
        (from..to).max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap()
    };
    let peak = |heard: &[f32]| heard.iter().fold(0_f32, |a, x| a.max(x.abs()));
    let (own, others) = (peak(&steps), peak(&play("hall-still", far, Around { pace: 0., ..hall })));
    assert!(own > 1.15 * others, "{own} {others}");
    let every = [every(&steps, [30, 80]), every(&play("hall-hurry", far, Around { pace: 5.6, ..hall }), [22, 50])];
    // Three in a second when running.
    assert!((48..=53).contains(&every[0]) && (32..=36).contains(&every[1]), "{every:?}");

    // A large bridge: more below 160 Hz, by 1.6 to 3.1 dB on line 4.
    let boom = |heard: &[f32]| -> f32 {
        let low = bands(heard).iter().filter(|b| (45. ..160.).contains(&b.0)).map(|b| b.1).sum::<f32>();
        10. * low.log10()
    };
    let ground = play("ground", frame(Camera::Passenger, 18.), dry);
    let bridge = play("bridge", frame(Camera::Passenger, 18.), Around { bridge: 1., ..dry });
    let more = boom(&bridge) - boom(&ground);
    println!("bridge {more:+.1} dB below 160 Hz");
    assert!((1.2..3.3).contains(&more), "{more}");

    // Muted or paused, there is nothing at all.
    let paused = Frame { paused: true, ..far };
    for (frame, around) in [(paused, wet), (Frame { volume: 0., ..far }, Around { volume: 0., ..hall })] {
        assert!(play("silent", frame, around).iter().all(|x| x.abs() < 1e-6));
    }
}

/// Ten seconds in a train where `how` tells the grip and the signal at every
/// moment, without the first two. With AUDIO_WAV_DIR=dir it also keeps them.
fn wet(name: &str, frame: rail::Frame, rain: f64, how: &dyn Fn(f64) -> (Grip, Signal)) -> Vec<f32> {
    let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K4", number: "", length: 20. });
    let (mut left, mut right) = ([0.; 128], [0.; 128]);
    let mut out = Vec::new();
    for i in 0..10 * HZ / 128 {
        let at = (i * 128) as f64 / f64::from(RATE);
        if i % 19 == 0 {
            let (grip, signal) = how(at);
            mixer.around(rail::Around { volume: 0.74, rain, grip, signal, ..Default::default() });
            mixer.frame(rail::Frame { at, position: 1000. + frame.speed * at, volume: 0.74, ..frame });
        }
        mixer.render(&mut left, &mut right);
        out.extend(left.iter().zip(&right).flat_map(|(l, r)| [*l, *r]));
    }
    if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
        std::fs::write(std::path::Path::new(&dir).join(format!("wet-{name}.wav")), sound::wav(&out)).unwrap();
    }
    let heard: Vec<f32> = out[4 * HZ..].iter().step_by(2).copied().collect();
    let peak = heard.iter().fold(0_f32, |a, x| a.max(x.abs()));
    println!("{name:16} {:6.1} dB(A), peak {peak:.3}", loudness(&heard));
    heard
}

fn saloon(speed: f64) -> rail::Frame {
    rail::Frame { camera: rail::Camera::Passenger, speed, ..Default::default() }
}

fn rolls(_: f64) -> (Grip, Signal) {
    Default::default()
}

/// Rain that pours, wheels that spin, slide and have flats.
#[test]
fn wet_rail_is_heard() {
    use rail::Frame;
    // Six times the rain against the usual (`Fall::strength` is its root).
    let rain: Vec<f32> = [0.5, 1., 2.5].map(|r| loudness(&wet(&format!("rain-{r}"), saloon(0.), r, &rolls))).into();
    assert!(rain[1] > rain[0] + 0.3 && (3. ..12.).contains(&(rain[2] - rain[1])), "{rain:?}");

    // Spinning up for a second and caught again, over and over.
    let wave = |t: f64, top: f64| top * if t % 1.4 < 0.9 { t % 1.4 / 0.9 } else { ((1.4 - t % 1.4) / 0.4 - 0.2).max(0.) };
    let pull = Frame { power: 1., ..saloon(5.) };
    let holds = wet("power", pull, 0., &rolls);
    let spins = wet("spin", pull, 0., &|t| (Grip { motor: wave(t, 3.), wheels: wave(t, 3.), flat: 0. }, Signal::default()));
    let brake = Frame { regen: 0.5, air: 0.4, cylinder: 150., ..saloon(12.) };
    let stops = wet("brake", brake, 0., &rolls);
    let slides = wet("slide", brake, 0., &|t| (Grip { motor: -wave(t, 6.), wheels: -wave(t, 6.), flat: 0. }, Signal::default()));
    let (spun, slid) = (loudness(&spins) - loudness(&holds), loudness(&slides) - loudness(&stops));
    println!("spinning {spun:+.1} dB(A), sliding {slid:+.1} dB(A)");
    assert!((0.5..8.).contains(&spun) && (0.5..8.).contains(&slid));

    // A flat strikes once a turn: 0.86 m across.
    let flat = |metres| move |_: f64| (Grip { flat: metres, ..Default::default() }, Signal::default());
    let (round, worn) = (wet("round", saloon(12.), 0., &rolls), wet("flat", saloon(12.), 0., &flat(120.)));
    let louder = loudness(&worn) - loudness(&round);
    let turn = std::f64::consts::PI * 0.86 / 12.;
    // What the flats add, as all noise stays the same: how long until it is
    // like itself again.
    let blows: Vec<f32> = worn.iter().zip(&round).map(|(a, b)| a - b).collect();
    let mut loud: Vec<f32> = blows.chunks(HZ / 200).map(|c| c.iter().map(|x| x * x).sum::<f32>().sqrt()).collect();
    let mean = loud.iter().sum::<f32>() / loud.len() as f32;
    loud.iter_mut().for_each(|x| *x -= mean);
    let alike = |lag: usize| loud.iter().zip(&loud[lag..]).map(|(a, b)| a * b).sum::<f32>() / loud.iter().map(|x| x * x).sum::<f32>();
    let every = (20..80).max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap();
    println!("a flat {louder:+.1} dB(A), every {:.3} s of {turn:.3}, alike {:.2}", every as f64 / 200., alike(every));
    assert!((0.3..6.).contains(&louder) && (every as f64 / 200. - turn).abs() < 0.006 && alike(every) > 0.5);
}

#[test]
fn the_signal_is_heard_in_the_cab() {
    use rail::{Camera, Frame};
    // The buzzer stays in the cab, and the chime comes once.
    let fast = |_: f64| (Grip::default(), Signal { alarm: true, limit: 45., shown: true });
    let cab = |camera| Frame { camera, ..saloon(12.) };
    let [inside, behind] = [Camera::Cab, Camera::Passenger].map(|c| {
        tone(&wet(&format!("alarm-{c:?}"), cab(c), 0., &fast)[..HZ], 1960.)
    });
    // Neither is loud: both lie where a small loudspeaker is at its best.
    assert!((0.004..0.02).contains(&inside) && behind < 0.1 * inside, "{inside} {behind}");
    // The speed falls and goes on changing: one chime, and one for what it has
    // come to after five seconds.
    let stands = |name: &str, shown| {
        let falls = move |t: f64| {
            let limit = if t < 4.1 { 65. } else if t < 8. { 45. + (t * 10.).floor() % 7. } else { 25. };
            (Grip::default(), Signal { alarm: false, limit, shown })
        };
        wet(name, Frame { camera: Camera::Cab, ..saloon(0.) }, 0., &falls)
    };
    let (heard, still) = (stands("chime", true), stands("chime-off", false));
    let added: Vec<f32> = heard.iter().zip(&still).map(|(a, b)| a - b).collect();
    let peaks: Vec<f32> = added.chunks(HZ / 2).map(|c| c.iter().fold(0_f32, |a, x| a.max(x.abs()))).collect();
    println!("chime by half seconds {peaks:.4?}");
    let rings: Vec<usize> = (0..peaks.len()).filter(|i| peaks[*i] > 0.01).collect();
    // `wet` leaves out its first two seconds: these are 4.1 s and 9.1 s.
    assert_eq!(rings, [4, 14], "{peaks:?}");
    assert!(peaks.iter().all(|p| *p < 0.03));
}

#[test]
fn a_wiper_sweeps_and_knocks() {
    use rail::{Around, Camera, Frame};
    // A wiper goes there and back in two seconds and knocks where it turns.
    let sweep = |dry: f64| {
        let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K4", number: "", length: 20. });
        let (mut left, mut right, mut out) = ([0.; 128], [0.; 128], Vec::new());
        for i in 0..6 * HZ / 128 {
            let at = (i * 128) as f64 / f64::from(RATE);
            if i % 19 == 0 {
                let way = 1. - (1. - at % 2.).abs();
                let wiper = Wiper { at: if at < 1. { 0. } else { (at - 1.).min(1.).min(way) }, dry };
                mixer.around(Around { volume: 0.74, wiper, ..Default::default() });
                mixer.frame(Frame { at, position: 1000., camera: Camera::Cab, volume: 0.74, ..Default::default() });
            }
            mixer.render(&mut left, &mut right);
            out.extend(&left);
        }
        println!("wiper, dry {dry}: at rest {:.1}, moving {:.1} dB(A)", loudness(&out[HZ / 2..HZ]), loudness(&out[3 * HZ..5 * HZ]));
        loudness(&out[3 * HZ..5 * HZ]) - loudness(&out[HZ / 2..HZ])
    };
    let (wet, dry) = (sweep(0.), sweep(1.));
    assert!((0.5..12.).contains(&wet) && dry > wet, "{wet} {dry}");
}

#[test]
fn a_dry_rail_changes_nothing() {
    // Wheels which roll on dry rail change no sample.
    let same = wet("dry", saloon(12.), 0., &|_| (Grip::default(), Signal { alarm: false, limit: 65., shown: true }));
    assert!(same == wet("round", saloon(12.), 0., &rolls));
}

/// Seven seconds beside doors of Line 1, whose buzzer sounds as they shut.
/// Another thing may happen after the third second.
fn beside(first: rail::Event, then: Option<rail::Event>) -> Vec<f32> {
    let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K1", number: "", length: 20. });
    let (mut left, mut right, mut out) = ([0.; 128], [0.; 128], Vec::new());
    for i in 0..7 * HZ / 128 {
        let at = (i * 128) as f64 / f64::from(RATE);
        if i % 19 == 0 {
            mixer.frame(rail::Frame { at, position: 1000., volume: 0.74, ..saloon(0.) });
        }
        if i == HZ / 128 {
            mixer.event(first, at, 1.);
        }
        if let Some(event) = then.filter(|_| i == 3 * HZ / 128) {
            mixer.event(event, at, 1.);
        }
        mixer.render(&mut left, &mut right);
        out.extend(&left);
    }
    out
}

#[test]
fn the_buzzer_ends_when_the_doors_open_again() {
    use rail::Event::{Change, Close, Unlock};
    // `Change` is silent and keeps the noise the same: what is left is the closing.
    let closing = |then| -> Vec<f32> {
        let (with, without) = (beside(Close, Some(then)), beside(Change, Some(then)));
        with.iter().zip(&without).map(|(a, b)| a - b).collect()
    };
    let level = |x: &[f32], from: f64, to: f64| {
        let part = &x[(from * f64::from(RATE)) as usize..(to * f64::from(RATE)) as usize];
        (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt()
    };
    let (kept, ended) = (closing(Change), closing(Unlock));
    let loud = level(&kept, 2., 3.);
    let (goes_on, stays) = (level(&kept, 3.7, 4.7), level(&ended, 3.7, 4.7));
    println!("closing {loud:.4}, a second later {goes_on:.4}, opened again {stays:.6}");
    assert!(loud > 0.003 && goes_on > 0.3 * loud && stays < 0.02 * goes_on, "{loud} {goes_on} {stays}");
    let step = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0_f32, f32::max);
    assert!(step(&ended[3 * HZ - 64..3 * HZ + HZ / 2]) <= 1.05 * step(&kept[2 * HZ..4 * HZ]));
}

#[test]
fn going_back_before_an_accident_does_not_click() {
    use seoul_port::simulation::{Cause, Derailment};
    let mut worst = (0_f32, 0_f32);
    // Whatever the sound stands at.
    for cut in 0..24 {
        let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K4", number: "", length: 20. });
        let (mut left, mut right, mut out) = ([0.; 128], [0.; 128], Vec::<f32>::new());
        let blocks = HZ / 128 + 7 * cut;
        for i in 0..blocks + HZ / 128 {
            let at = (i * 128) as f64 / f64::from(RATE);
            if i == blocks {
                mixer.rewind(0.);
            }
            if i < blocks && i % 19 == 0 {
                let derailment = Derailment {
                    cause: Cause::Overspeed,
                    speed: 90.,
                    limit: 60.,
                    position: 1000.,
                    side: 1.,
                    elapsed: at,
                    duration: 8.,
                    car: 0,
                    began: 0.,
                    impacts: Default::default(),
                };
                let frame = rail::Frame { at, position: 1000., volume: 0.74, derailment: Some(derailment), ..saloon(20.) };
                mixer.frame(frame);
            }
            mixer.render(&mut left, &mut right);
            out.extend(&left);
        }
        let end = blocks * 128;
        let before: f32 = out[end - 1];
        worst.0 = worst.0.max(before.abs());
        worst.1 = worst.1.max((out[end] - before).abs());
        assert!(out[end + 128..].iter().any(|x| *x != 0.) || before.abs() < 1e-3);
        assert!(out[end + HZ / 10..].iter().all(|x| x.abs() < 1e-4));
    }
    println!("cut at up to {:.4}, step {:.6}", worst.0, worst.1);
    assert!(worst.0 > 0.01 && worst.1 < 0.02 * worst.0, "{worst:?}");
}

/// The handle goes from N to P4 and back in single steps, then to the emergency
/// brake at once. With AUDIO_WAV_DIR=dir it also keeps what is heard.
#[test]
fn the_handle_is_heard_over_the_train() {
    use rail::{Around, Camera, Frame};
    use seoul_port::around::{Desk, Lever};
    let play = |name: &str, camera, speed: f64, desk: Option<Desk>| {
        let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K4", number: "", length: 20. });
        let (mut left, mut right, mut out) = ([0.; 128], [0.; 128], Vec::new());
        for i in 0..8 * HZ / 128 {
            let at = (i * 128) as f64 / f64::from(RATE);
            if i % 6 == 0 {
                let step = ((at - 3.) / 0.4).floor() as i32;
                let notch = if at < 3. { 0 } else if at < 6.4 { 4 - (step - 3).abs().min(4) } else { -9 };
                let lever = desk.map(|desk| Lever { desk, notch, reverser: 1 });
                mixer.around(Around { volume: 0.74, lever, ..Default::default() });
                mixer.frame(Frame { at, position: 1000. + speed * at, volume: 0.74, camera, speed, ..Default::default() });
            }
            mixer.render(&mut left, &mut right);
            out.extend(&left);
        }
        if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
            let both: Vec<f32> = out.iter().flat_map(|x| [*x, *x]).collect();
            std::fs::write(std::path::Path::new(&dir).join(format!("lever-{name}.wav")), sound::wav(&both)).unwrap();
        }
        out
    };
    let part = |x: &[f32], from: f64, long: f64| {
        let at = |t: f64| (t * f64::from(RATE)) as usize;
        x[at(from)..at(from + long)].to_vec()
    };
    for speed in [0., 14.] {
        let bare = play(&format!("none-{speed}"), Camera::Cab, speed, None);
        for desk in [Desk::Single, Desk::Hollow, Desk::Twin] {
            let heard = play(&format!("{desk:?}-{speed}"), Camera::Cab, speed, Some(desk));
            let added: Vec<f32> = heard.iter().zip(&bare).map(|(a, b)| a - b).collect();
            let [step, stop, train] = [part(&added, 3.8, 0.125), part(&added, 6.9, 0.125), part(&bare, 3.8, 0.125)].map(|x| loudness(&x));
            let peak = heard.iter().fold(0_f32, |a, x| a.max(x.abs()));
            println!("{desk:?} at {speed} m/s: step {step:.1}, emergency {stop:.1}, train {train:.1} dB(A), peak {peak:.2}");
            assert!(part(&added, 1., 1.9).iter().all(|x| *x == 0.));
            assert!(step > train - 8., "{step} {train}");
            assert!(peak < 1.);
        }
    }
    let [bare, heard] = [None, Some(Desk::Single)].map(|desk| play("saloon", Camera::Passenger, 0., desk));
    assert!(heard.iter().zip(&bare).all(|(a, b)| (a - b).abs() < 0.03));
}

/// Someone sits down after two seconds and gets up after four, on a train
/// which stands. One of its neighbours opens its doors and shuts them.
#[test]
fn seats_and_the_doors_beside_are_heard() {
    use rail::{Around, Camera, Frame, Passer};
    let play = |name: &str, how: &dyn Fn(f64) -> Around| {
        let camera = if how(0.).away { Camera::Exterior } else { Camera::Passenger };
        let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K1", number: "", length: 20. });
        let (mut left, mut right, mut out) = ([0.; 128], [0.; 128], Vec::new());
        for i in 0..8 * HZ / 128 {
            let at = (i * 128) as f64 / f64::from(RATE);
            if i % 6 == 0 {
                mixer.around(Around { volume: 0.74, ..how(at) });
                mixer.frame(Frame { at, position: 1000., camera, volume: if camera == Camera::Exterior { 0.05 } else { 0.74 }, ..Default::default() });
            }
            mixer.render(&mut left, &mut right);
            out.extend(left.iter().zip(&right).flat_map(|(l, r)| [*l, *r]));
        }
        if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
            std::fs::write(std::path::Path::new(&dir).join(format!("stand-{name}.wav")), sound::wav(&out)).unwrap();
        }
        out.iter().step_by(2).copied().collect::<Vec<f32>>()
    };
    let part = |x: &[f32], from: f64, to: f64| loudness(&x[(from * HZ as f64) as usize..(to * HZ as f64) as usize]);

    let calm = play("feet", &|_| Around { seated: Some(false), ..Default::default() });
    let sits = play("seat", &|t| Around { seated: Some((2. ..4.).contains(&t)), ..Default::default() });
    let more = |from, to| part(&sits, from, to) - part(&calm, from, to);
    let (down, up) = (more(2., 2.6), more(4., 4.4));
    println!("down {down:+.1} dB(A), up {up:+.1} dB(A)");
    assert!((1. ..12.).contains(&down) && (0.3..down).contains(&up));
    assert!(sits[..2 * HZ - 1024] == calm[..2 * HZ - 1024] && more(5., 8.).abs() < 0.01);
    // To another view and back: nobody sat down.
    let cab = play("look", &|t| Around { seated: (t < 3.).then_some(true).or((t > 5.).then_some(false)), ..Default::default() });
    assert!(cab == calm);

    // The train touches the one ahead after two seconds.
    let bump = |name: &str, speed, cars| {
        play(name, &|t| Around {
            seated: Some(false),
            bump: (t >= 2.).then_some(rail::Bump { at: 7., speed, cars }),
            ..Default::default()
        })
    };
    let blows = [("bump-1", 1., 0), ("bump-7-far", 7., 5), ("bump-7", 7., 0)].map(|(name, speed, cars)| {
        let x = bump(name, speed, cars);
        let peak = x.iter().fold(0_f32, |a, x| a.max(x.abs()));
        let more = part(&x, 2., 2.4) - part(&calm, 2., 2.4);
        println!("{name}: {more:+.1} dB(A), peak {peak:.2}");
        assert!(x[..2 * HZ - 1024] == calm[..2 * HZ - 1024]);
        assert!((part(&x, 5., 8.) - part(&calm, 5., 8.)).abs() < 0.01 && peak < 0.8);
        more
    });
    assert!(blows[0] > 0.3 && blows[1] > 0.3 && blows[2] > blows[0].max(blows[1]) + 3., "{blows:?}");
    // One from before the sound began stays silent.
    let old = play("bump-old", &|_| Around { seated: Some(false), bump: Some(rail::Bump { at: 7., speed: 7., cars: 0 }), ..Default::default() });
    assert!(old == calm);

    // The door to the next car: open from 1 s to 2 s, shut from 4 s to 5 s.
    let next = play("next-car", &|t| Around {
        seated: Some(false),
        ends: [(t - 1.).min(5. - t).clamp(0., 1.), 0.],
        ..Default::default()
    });
    let more = |from, to| part(&next, from, to) - part(&calm, from, to);
    println!("next car: moving {:+.1}, shut {:+.1} dB(A)", more(1.2, 1.9), more(4.98, 5.2));
    assert!((0.3..8.).contains(&more(1.2, 1.9)) && more(4.98, 5.2) > 1. && more(6., 8.).abs() < 0.01);

    // Among the people of a platform.
    let beside = |doors| Around {
        away: true,
        hall: 1.,
        walls: 1.,
        passers: [None, None, Some(Passer { level: 0.8, length: 19., doors, ..Default::default() })],
        ..Default::default()
    };
    let shut = play("shut", &|_| beside(0.));
    // Open from 1 s to 3.8 s, shut from 4.5 s to 7.3 s.
    let doors = play("leaves", &|t| beside(((t - 1.) / 2.8).min((7.3 - t) / 2.8).clamp(0., 1.)));
    let more = |from, to| part(&doors, from, to) - part(&shut, from, to);
    println!("moving {:+.1}, open {:+.1}, shut {:+.1} dB(A)", more(1.5, 3.5), more(4.2, 4.5), more(7.28, 7.5));
    assert!((2. ..12.).contains(&more(1.5, 3.5)) && more(7.28, 7.5) > more(1.5, 3.5) && doors[..HZ - 1024] == shut[..HZ - 1024]);
    // Another train in its place makes no sound.
    let next = play("next", &|t| beside(f64::from(t > 4.)));
    assert!(next == shut);
}

/// Ten cars pass at `speed`, beside a listener at `beside` metres. With
/// AUDIO_WAV_DIR=dir it also keeps what it heard.
#[test]
fn a_passing_train_comes_and_goes() {
    use rail::{Around, Camera, Frame, Passer};
    let pass = |name: &str, camera: Camera, own: f64, run: Option<(f64, f64, bool)>, met: Option<f64>| {
        let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K9", number: "", length: 20. });
        let (mut left, mut right) = ([0.; 128], [0.; 128]);
        let mut out = Vec::new();
        for i in 0..24 * HZ / 128 {
            let at = (i * 128) as f64 / f64::from(RATE);
            if i % 16 == 0 {
                let passer = run.map(|(speed, beside, alike)| {
                    let head = (12. - at) * speed;
                    let far = |i: usize| (head + 10. * i as f64 - 95.).hypot(beside);
                    let power: f64 = (0..20).map(|i| 1. / (far(i).powi(2) + 9.)).sum();
                    let near = (0..20).map(far).fold(f64::INFINITY, f64::min);
                    let closing = speed * (head / 100.).clamp(-1., 1.);
                    let (level, beside) = ((power / 0.063).sqrt().min(1.2), ((26. - near) / 16.).clamp(0., 1.));
                    Passer { level, speed, closing, gain: 0., beside, pan: 0.4, length: 20., alike, wall: 0., doors: 0. }
                });
                let away = camera == Camera::Exterior;
                mixer.around(Around { volume: 0.74, away, passers: [None, passer, None], ..Default::default() });
                let volume = if away { 0.74 * own } else { 0.74 };
                // As the mixer itself lets a train of the other direction pass.
                let passing = met.map_or(f64::INFINITY, |speed| ((12. - at) * speed).abs());
                mixer.frame(Frame { at, camera, volume, position: 1000., passing, ..Default::default() });
            }
            mixer.render(&mut left, &mut right);
            out.extend(left.iter().zip(&right).flat_map(|(l, r)| [*l, *r]));
        }
        if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
            std::fs::write(std::path::Path::new(&dir).join(format!("pass-{name}.wav")), sound::wav(&out)).unwrap();
        }
        assert!(out.iter().all(|x| x.is_finite()));
        let at = |from: usize| loudness(&out.iter().step_by(2).copied().skip(from * HZ).take(2 * HZ).collect::<Vec<_>>());
        let levels = [at(1), at(11), at(22)];
        println!("{name:18} before {:6.1}, beside {:6.1}, after {:6.1} dB(A)", levels[0], levels[1], levels[2]);
        levels
    };
    let still = pass("saloon-none", Camera::Passenger, 1., None, None);
    let opposing = pass("saloon-opposing", Camera::Passenger, 1., None, Some(18.));
    let express = pass("saloon-express", Camera::Passenger, 1., Some((18., 4., true)), None);
    let platform = pass("platform-express", Camera::Exterior, 0.3, Some((18., 4., true)), None);
    let slow = pass("platform-slow", Camera::Exterior, 0.3, Some((8., 4., true)), None);
    let ktx = pass("platform-ktx", Camera::Exterior, 0.3, Some((38., 8., false)), None);
    // About as loud in a standing train as one of the other direction, and
    // louder on the platform.
    assert!((express[1] - opposing[1]).abs() < 3., "{express:?} {opposing:?}");
    assert!(express[1] > still[1] + 4. && express[1] < platform[1] - 3., "{express:?} {still:?} {platform:?}");
    assert!(platform[1] > platform[0] + 10. && platform[1] > slow[1] + 3. && ktx[1] > platform[1] - 3.);
    assert!((express[2] - still[2]).abs() < 3., "{express:?} {still:?}");
}

/// The player's train runs past somebody on its platform. The numbers are those
/// of a platform of Line 2, less what the microphones differ by without doors.
#[test]
fn screen_doors_keep_the_train_out() {
    use rail::{Around, Camera, Frame};
    let play = |name: &str, speed: f64, wall: f64, hall: f64| {
        let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K2", number: "", length: 20. });
        let (mut left, mut right) = ([0.; 128], [0.; 128]);
        let mut out = Vec::new();
        for i in 0..10 * HZ / 128 {
            let at = (i * 128) as f64 / f64::from(RATE);
            if i % 16 == 0 {
                mixer.around(Around { volume: 0.74, away: true, walls: hall, hall, wall, ..Default::default() });
                let volume = if speed < 0. { 0. } else { 0.74 };
                mixer.frame(Frame { at, camera: Camera::Exterior, volume, speed: speed.max(0.), position: 1000. + speed.max(0.) * at, tunnel: true, station: hall, ..Default::default() });
            }
            mixer.render(&mut left, &mut right);
            out.extend(left.iter().zip(&right).flat_map(|(l, r)| [*l, *r]));
        }
        if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
            std::fs::write(std::path::Path::new(&dir).join(format!("screen-{name}.wav")), sound::wav(&out)).unwrap();
        }
        assert!(out.iter().all(|x| x.is_finite()));
        out.iter().step_by(2).copied().skip(3 * HZ).collect::<Vec<f32>>()
    };
    let bare = play("none", 12., 0., 0.);
    let level = |name: &str, wall: f64| {
        let less = loudness(&bare) - loudness(&play(name, 12., wall, 0.));
        println!("{name:8} {less:5.1} dB(A) less");
        less
    };
    let (shut, open, roofed, gates) = (level("shut", 1.), level("open", 0.61), level("roofed", 0.46), level("gates", 0.15));
    assert!((14. ..17.5).contains(&shut) && (5. ..8.).contains(&open), "{shut} {open}");
    assert!((3.5..5.5).contains(&roofed) && (0.8..1.6).contains(&gates), "{roofed} {gates}");
    let [a, b] = [bands(&bare), bands(&play("shut", 12., 1., 0.))];
    // As read off figure 6 of the paper, less 1.5 dB.
    for (from, to, less) in [(56., 113., 8.5), (280., 1120., 17.), (2240., 2820., 12.5)] {
        let sum = |b: &[(f32, f32)]| b.iter().filter(|b| (from..to).contains(&b.0)).map(|b| b.1).sum::<f32>();
        let got = 10. * (sum(&a) / sum(&b)).log10();
        println!("{from:5.0}~{to:.0} Hz {got:5.1} dB less, measured {less}");
        assert!((got - less).abs() < 2.5, "{from} {got}");
    }
    // The platform itself, and a train behind the doors: 57 to 60 dB(A) and 67 to 70 there.
    let quiet = loudness(&play("platform", -1., 1., 1.));
    let train = loudness(&play("train", 12., 1., 1.));
    println!("platform {quiet:.1}, with a train {train:.1} dB(A)");
    assert!(train > quiet + 1.);
}

/// 6.4 dB(A) more below ground in a car of the Gyeongchun Line at 90 and
/// 98 km/h, most of it above 400 Hz, and more in a narrow bore than in a wide
/// tunnel (docs/seoul-audio.md).
#[test]
fn a_tunnel_sounds_unlike_the_open() {
    use rail::{Around, Camera, Frame, Tunnel};
    let play = |name: &str, camera: Camera, speed: f64, at: &dyn Fn(f64) -> Tunnel| {
        let mut mixer = Mixer::new(f64::from(RATE), &Train { code: "K4", number: "", length: 20. });
        let (mut left, mut right) = ([0.; 128], [0.; 128]);
        let mut out = Vec::new();
        for i in 0..12 * HZ / 128 {
            let t = (i * 128) as f64 / f64::from(RATE);
            if i % 16 == 0 {
                let tunnel = at(t);
                mixer.around(Around { volume: 0.74, away: camera == Camera::Exterior, tunnel, ..Default::default() });
                mixer.frame(Frame { at: t, camera, speed, position: 1000. + speed * t, volume: 0.74, tunnel: tunnel.share > 0.5, ..Default::default() });
            }
            mixer.render(&mut left, &mut right);
            out.extend(left.iter().zip(&right).flat_map(|(l, r)| [*l, *r]));
        }
        if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
            std::fs::write(std::path::Path::new(&dir).join(format!("tunnel-{name}.wav")), sound::wav(&out)).unwrap();
        }
        let peak = out.iter().fold(0_f32, |a, x| a.max(x.abs()));
        assert!(peak < 0.93, "{name} {peak}");
        out.into_iter().step_by(2).collect::<Vec<f32>>()
    };
    let double = Tunnel { share: 1., narrow: 0.23, nose: true, ..Default::default() };
    let bore = Tunnel { narrow: 0.72, round: 1., walled: 1., ..double };
    let share = |b: &[(f32, f32)], from: f32, to: f32| b.iter().filter(|b| (from..to).contains(&b.0)).map(|b| b.1).sum::<f32>();
    for (place, camera) in [("cab", Camera::Cab), ("saloon", Camera::Passenger), ("beside", Camera::Exterior)] {
        let [open, wide, tight] = [("open", Tunnel::default()), ("double", double), ("bore", bore)]
            .map(|(name, t)| play(&format!("{place}-{name}"), camera, 20., &|_| t)[4 * HZ..].to_vec());
        let [a, b, c] = [&open, &wide, &tight].map(|x| loudness(x));
        let (x, y) = (bands(&open), bands(&wide));
        let more = |from, to| 10. * (share(&y, from, to) / share(&x, from, to)).log10();
        let (low, high) = (more(50., 300.), more(800., 3000.));
        println!("{place:7} {a:.1} dB(A), double {:+.1}, bore {:+.1}; below 300 Hz {low:+.1}, 0.8 to 3 kHz {high:+.1}", b - a, c - a);
        assert!((5. ..9.5).contains(&(b - a)) && (0.8..3.7).contains(&(c - b)), "{place}: {a} {b} {c}");
        assert!(high > low + 2., "{place}: {low} {high}");
    }
    // What stands still has no wheels to hear from the walls.
    let [open, below] = [Tunnel::default(), bore].map(|t| loudness(&play("still", Camera::Passenger, 0., &|_| t)[4 * HZ..]));
    assert!((below - open).abs() < 1., "{open} {below}");
    // Into it after six seconds: no step, and it has changed within two.
    let into = play("into", Camera::Cab, 20., &|t| Tunnel { share: ((t - 5.6) / 0.8).clamp(0., 1.), nose: t > 6., ..bore });
    let level = |from: f64, to: f64| loudness(&into[(from * f64::from(RATE)) as usize..(to * f64::from(RATE)) as usize]);
    let (before, during, after) = (level(3., 5.), level(5.8, 6.2), level(7.5, 9.5));
    println!("into a bore {before:.1}, {during:.1}, {after:.1} dB(A)");
    assert!(after > before + 6. && during > before && during < after + 1.5, "{before} {during} {after}");
}

/// Announcements run on while the viewer is outside, but are not heard there.
#[test]
fn the_announcements_stay_in_the_train() {
    use rail::Around;
    let mut engine = Engine::new();
    let mut play = |commands: Vec<Command>| {
        commands.into_iter().for_each(|c| engine.receive(c));
        let mut out = vec![0.; HZ];
        engine.render(&mut out, &local::Bank::default());
        out.into_iter().step_by(2).collect::<Vec<f32>>()
    };
    let place = |address: f64| Command::Around(Around { address, ..Default::default() });
    let cue = music::Source::Cue(Arc::new([vec![0.5; 5 * 24000], vec![0.5; 5 * 24000]]));
    let aboard = play(vec![place(1.), Command::Music(music::Tune { id: 1, volume: 0.8, hz: 24000., source: cue })]);
    let out = play(vec![place(0.)]);
    let door = play(vec![place(0.1)]);
    let back = play(vec![place(1.)]);
    let last = |x: &[f32]| x[x.len() - 1];
    assert!((last(&aboard) - 0.4).abs() < 1e-4 && last(&out) == 0., "{} {}", last(&aboard), last(&out));
    assert!((last(&door) - 0.04).abs() < 1e-3 && (last(&back) - 0.4).abs() < 1e-3, "{} {}", last(&door), last(&back));
    // It fades, so that nothing clicks.
    assert!(out[10] > 0.38 && out.windows(2).chain(back.windows(2)).all(|w| (w[1] - w[0]).abs() < 0.001));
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
