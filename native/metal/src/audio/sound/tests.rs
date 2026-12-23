//! Trips of the web game, rendered to memory. Nothing is played.
use super::*;
#[cfg(feature = "web-oracle")]
use crate::{
    audio::rail::{self, parity::{compare, web_replay}},
    sim::page::{
        Page, Setup,
        tests::{large_stack, public},
    },
};
#[cfg(feature = "web-oracle")]
use serde_json::Value;
use serde_json::json;

#[cfg(feature = "web-oracle")]
const WALL: f64 = 1_797_390_000_000.;

#[cfg(feature = "web-oracle")]
struct Trip {
    page: Page,
    sound: Sound,
    /// Every message with the number of the 1/60 s step that sent it.
    log: Vec<(u64, Value)>,
    tick: u64,
}

#[cfg(feature = "web-oracle")]
impl Trip {
    fn new(code: &str, dir: i32, station: &str) -> Self {
        let mut page = Page::new(Setup::new(&public(), None)).unwrap();
        page.depart(code, dir, station).unwrap();
        Self {
            page,
            sound: Sound::offline(),
            log: Vec::new(),
            tick: 0,
        }
    }
    fn step(&mut self) {
        self.page.tick(1. / 60., WALL).unwrap();
        let (messages, tunes) = self.page.sounds().unwrap();
        self.sound.play(&messages, &tunes);
        for call in self.sound.replies() {
            self.page.run(&call).unwrap();
        }
        self.sound.advance(1. / 60.);
        self.log
            .extend(messages.into_iter().map(|m| (self.tick, m)));
        self.tick += 1;
    }
    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.).round() as usize {
            self.step();
        }
    }
    fn times(&self, kind: &str) -> Vec<f64> {
        self.log
            .iter()
            .filter(|(_, m)| m["type"] == kind)
            .map(|(tick, _)| *tick as f64 / 60.)
            .collect()
    }
    fn keep(&self, name: &str) {
        if let Some(dir) = std::env::var_os("AUDIO_WAV_DIR") {
            let path = std::path::Path::new(&dir).join(name);
            std::fs::write(path, self.sound.wav()).unwrap();
        }
    }
}

// RMS of the left channel between two times.
fn level(stereo: &[f32], from: f64, to: f64) -> f64 {
    let at = |t: f64| (t * f64::from(RATE)) as usize * 2;
    let part = &stereo[at(from)..at(to)];
    let sum: f64 = part.iter().map(|&x| f64::from(x).powi(2)).sum();
    (sum / part.len() as f64).sqrt()
}

/// The train of a whole app trip, against the web mixer given the same
/// messages.
#[cfg(feature = "web-oracle")]
#[test]
fn the_app_trip_sounds_like_the_web_trip() {
    let trip = || {
        let mut trip = Trip::new("K3", 1, "335");
        // Without a speaker and music only the train remains.
        trip.sound.speech = Speech::default();
        trip.run(1.);
        trip.page.tap("Space");
        trip.run(4.6);
        trip.page.script("game.current.sim.setNotch(5)");
        trip.run(8.);
        trip.page.tap("Digit3");
        trip.run(3.);
        // Double speed, then the pause screen and back.
        trip.page.tap("KeyT");
        trip.run(3.);
        trip.page.tap("Escape");
        trip.run(1.);
        trip.page.tap("Escape");
        trip.page.script("game.current.sim.setNotch(-5)");
        trip.run(4.);
        let rates: Vec<_> = trip
            .log
            .iter()
            .filter(|(_, m)| m["type"] == "frame")
            .map(|(_, m)| (m["rate"].as_f64().unwrap(), m["paused"] == true))
            .collect();
        assert!(rates.contains(&(2., false)) && rates.iter().any(|r| r.1));
        let train: Vec<_> = trip
            .log
            .iter()
            .filter(|(_, m)| {
                matches!(
                    m["type"].as_str(),
                    Some("open" | "frame" | "event" | "dispose")
                )
            })
            // Steps start at multiples of 800 samples, blocks of 128.
            .map(|(tick, m)| json!([(tick * 800).div_ceil(128), m]))
            .collect();
        assert!(trip.times("music").is_empty());
        let native = trip.sound.samples();
        let web = web_replay(&train, native.len() / 2);
        let (peak, bands, level) = compare(&web, native);
        println!("app trip: max |delta| {peak:.2e}, worst band {bands:.4} dB, RMS {level:.3}");
        trip.keep("app-k3-metal.wav");
        assert!(level > 0.01 && peak < 3e-5 && bands < 0.01);
    };
    large_stack(move || rail::as_web(trip));
}

/// Music first, then Korean and English one after the other, as StationPA
/// orders them. Real voices: scripts/check-announcement.mjs.
#[cfg(feature = "web-oracle")]
#[test]
fn the_app_announces_an_interchange_in_both_languages() {
    large_stack(|| {
        let mut trip = Trip::new("K3", 1, "338");
        trip.sound.speech = Speech::canned(5.);
        trip.run(1.);
        trip.page.tap("Space");
        trip.run(4.6);
        // Shortly before 고속터미널, an interchange.
        trip.page.script(
            "{const s=game.current.sim;s.setNotch(5);s.position=s.target.d-900;s.speed=18;s.setNotch(0)}",
        );
        trip.run(45.);
        trip.keep("app-k3-approach.wav");
        let said: Vec<_> = trip
            .log
            .iter()
            .filter(|(_, m)| m["type"] == "speak")
            .map(|(tick, m)| (*tick as f64 / 60., m["lang"].as_str().unwrap().to_owned()))
            .collect();
        let music = trip.times("music");
        println!("music {music:?}, lines {said:?}");
        assert_eq!(music.len(), 1);
        let voice = said.iter().position(|(t, _)| *t > music[0]).unwrap();
        assert!((said[voice].0 - music[0] - 3.4).abs() < 0.05);
        assert!(said[voice].1.starts_with("ko") && said[voice + 1].1.starts_with("en"));
        // Five seconds of voice, then the pause between the languages.
        assert!((said[voice + 1].0 - said[voice].0 - 5.18).abs() < 0.08);
        assert_eq!(trip.page.script("game.errors.length"), "0");
        assert!(level(trip.sound.samples(), said[voice].0 + 1., said[voice].0 + 4.) > 0.3);
    });
}

#[test]
fn a_silenced_line_stops_and_the_next_one_is_complete() {
    let mut sound = Sound::offline();
    sound.speech = Speech::canned(3.);
    assert!(sound.replies()[0].starts_with("game.setVoices"));
    let speak = |id: u64| json!({"type":"speak","id":id,"voice":"ko-KR","text":"옥수"});
    let run = |sound: &mut Sound, seconds: f64| {
        let mut events = Vec::new();
        for tick in 0..(seconds * 60.) as usize {
            let replies = sound.replies();
            events.extend(replies.into_iter().map(|r| (tick as f64 / 60., r)));
            sound.advance(1. / 60.);
        }
        events
    };
    sound.play(&[speak(1)], &Vec::new());
    let events = run(&mut sound, 0.5);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].1, "game.spoken(1,'start')");
    sound.play(&[json!({"type":"silence","id":1})], &Vec::new());
    assert!(run(&mut sound, 0.5).is_empty());
    assert!(level(sound.samples(), 0.1, 0.5) > 0.3);
    assert_eq!(level(sound.samples(), 0.6, 1.), 0.);
    sound.play(&[speak(2)], &Vec::new());
    let events = run(&mut sound, 4.);
    let names: Vec<_> = events.iter().map(|e| e.1.as_str()).collect();
    assert_eq!(names, ["game.spoken(2,'start')", "game.spoken(2,'end')"]);
    assert!((events[1].0 - 3.).abs() < 0.06, "{events:?}");
    // Held sound neither plays nor advances.
    sound.play(&[speak(3)], &Vec::new());
    run(&mut sound, 1.);
    sound.hold(true);
    assert!(run(&mut sound, 20.).is_empty());
    sound.hold(false);
    let events = run(&mut sound, 3.);
    assert!(
        events.len() == 1 && (1.9..2.1).contains(&events[0].0),
        "{events:?}"
    );
}

#[test]
fn voices_are_converted_without_images() {
    let tone = |hz: f64, rate: f64| {
        (0..22050).map(move |i| (i as f64 * hz / rate * std::f64::consts::TAU).sin())
    };
    let x: Vec<f32> = tone(5000., 22050.).map(|v| v as f32).collect();
    let left = music::Converter::new(22050.).convert(&x, true);
    assert_eq!(left.len(), 48000);
    // The same in pieces.
    let (mut converter, mut pieces) = (music::Converter::new(22050.), Vec::new());
    for part in x.chunks(701) {
        pieces.extend(converter.convert(part, false));
    }
    pieces.extend(converter.convert(&[], true));
    assert!(pieces == left);
    let worst = left[200..20000]
        .iter()
        .zip(tone(5000., 48000.).skip(200))
        .map(|(a, b)| (f64::from(*a) - b).abs())
        .fold(0., f64::max);
    assert!(worst < 2e-3, "{worst}");
}

/// Cost of the audio thread. cargo test --release -- --ignored mixer_cost
#[cfg(feature = "web-oracle")]
#[test]
#[ignore = "prints a measurement"]
fn mixer_cost() {
    large_stack(|| {
        let mut trip = Trip::new("K3", 1, "335");
        trip.run(2.);
        trip.page.script(
            "{const s=game.current.sim;s.phase='driving';s.doors=0;s.speed=15;s.setNotch(3)}",
        );
        // With frames arriving, or the mixer would fall silent and cheap.
        let (mut worst, mut total) = (0_f64, 0.);
        let start = trip.sound.samples().len();
        for _ in 0..60 * 60 {
            trip.page.tick(1. / 60., WALL).unwrap();
            let (messages, tunes) = trip.page.sounds().unwrap();
            trip.sound.play(&messages, &tunes);
            let begin = std::time::Instant::now();
            trip.sound.advance(1. / 60.);
            let spent = begin.elapsed().as_secs_f64();
            (total, worst) = (total + spent, worst.max(spent));
        }
        let heard = level(&trip.sound.samples()[start..], 1., 59.);
        println!(
            "{:.2}% of one core, slowest 800 samples {:.2} ms of 16.67 ms, level {heard:.3}",
            total / 60. * 100.,
            worst * 1e3
        );
        assert!(heard > 0.01);
    });
}
