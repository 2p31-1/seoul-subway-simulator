//! Trips of the web game, rendered to memory. Nothing is played.
use super::*;
use serde_json::json;

// RMS of the left channel between two times.
fn level(stereo: &[f32], from: f64, to: f64) -> f64 {
    let at = |t: f64| (t * f64::from(RATE)) as usize * 2;
    let part = &stereo[at(from)..at(to)];
    let sum: f64 = part.iter().map(|&x| f64::from(x).powi(2)).sum();
    (sum / part.len() as f64).sqrt()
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

