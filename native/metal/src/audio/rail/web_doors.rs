//! The doors of the web game, for the comparison with it.
use super::bank::Region;
use super::{ramp, sin};

// Closing warnings, calibrated from the frequency bands in docs/seoul-audio.md.
// Play the warning behind the last syllables of the spoken cue and during
// travel. Opening is mechanical only. Time is relative to the door event.
fn door_warning(profile: Profile, t: f64, rate: f64) -> f64 {
    if !(0. ..2.57).contains(&t) {
        return 0.;
    }
    let gate = ramp(0., 0.025, t) * ramp(0., 0.1, 2.57 - t);
    match profile {
        Profile::Buzzer => {
            let phase = 541. * t / rate + 0.077 * sin(3.8 * t / rate) + 0.014 * sin(13. * t / rate);
            gate * (0.116 + 0.009 * sin(6.3 * t))
                * (sin(phase) + 0.41 * sin(3. * phase) + 0.11 * sin(5. * phase))
        }
        Profile::Metro => {
            let high = (t % 0.91) < 0.495;
            let age = t % 0.91 - if high { 0. } else { 0.495 };
            let phase = if high { 823. } else { 671. } * age / rate;
            let edge =
                ramp(0., 0.016, age) * ramp(0., 0.021, if high { 0.495 } else { 0.415 } - age);
            gate * edge
                * (0.119 + 0.031 * (-9. * age).exp())
                * (sin(phase) + 0.16 * sin(2. * phase) + 0.084 * sin(3. * phase))
        }
        _ => {
            let bell = |x: f64, f: f64| {
                if x < 0. {
                    return 0.;
                }
                ramp(0., 0.007, x)
                    * (-4.1 * x).exp()
                    * (sin(x * f / rate) + 0.24 * sin(x * f * 2.008 / rate))
            };
            if profile == Profile::Urban {
                let age = t % 1.09;
                gate * (0.165 * bell(age, 836.) + 0.19 * bell(age - 0.294, 698.))
            } else {
                gate * (0.16 * bell(t, 532.)
                    + 0.17 * bell(t - 0.69, 532.)
                    + 0.15 * bell(t - 1.31, 799.)
                    + 0.14 * bell(t - 1.53, 1066.))
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Profile {
    Buzzer,
    Metro,
    Urban,
    Other,
}

// Rendered once per train. The panel and strike timelines follow the web
// Simulation.step, including the final mechanical lock at 3.60 s.
pub(super) fn korean_doors(first: usize, hz: f64, code: &str) -> (Vec<i16>, [[Region; 2]; 3]) {
    let profile = match code.as_bytes().get(1) {
        Some(b'1' | b'c' | b'd' | b'f' | b'h' | b'i') => Profile::Buzzer,
        Some(b'2'..=b'4') => Profile::Metro,
        Some(b'5'..=b'8') => Profile::Urban,
        _ => Profile::Other,
    };
    let mut pcm = Vec::new();
    let mut regions = [[[0; 2]; 2]; 3];
    let mut seed = 1911_i32;
    // Envelope and motion follow simulated seconds. Render oscillators in
    // real seconds so the warning keeps its pitch even at 4x.
    for (row, rate) in regions.iter_mut().zip([1., 2., 4.]) {
        for (region, opening) in row.iter_mut().zip([false, true]) {
            let length = (if opening { 2.36 } else { 3.82 } * hz / rate).ceil() as usize;
            let start = pcm.len() / 2;
            *region = [first + start, length];
            let (from, to) = if opening { (0.15, 1.97) } else { (1.48, 3.38) };
            let echo = (hz * 0.019).round() as usize;
            let (mut phase, mut roller, mut low, mut high) = (0., 0., 0., 0.);
            for i in 0..length {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let noise = f64::from(seed) / 2147483648.;
                low += 0.065 * (noise - low);
                high += 0.4 * (noise - high);
                let t = i as f64 * rate / hz;
                let slide = t - from;
                let hit = t - to;
                let speed = ramp(0., 0.32, slide) * ramp(0., 0.38, -hit);
                phase += (if opening { 292. } else { 247. } + 187. * speed + 5. * sin(5. * t)) / hz;
                roller += (13. + 19. * speed) / hz;
                let mut val = speed
                    * ((0.58 + 0.15 * sin(roller)) * low
                        + 0.073 * (high - low)
                        + 0.047 * sin(phase)
                        + 0.024 * sin(phase * 2.012)
                        + 0.009 * sin(phase * 4.018));
                if slide > -0.09 && slide < 0.72 {
                    val += (noise - high) * 0.33 * (-7. * (slide + 0.09)).exp();
                }
                // Paired door leaves reach the stops slightly apart. A separate,
                // much brighter snap marks the interlock after the rubber seal
                // compresses.
                let knock = |x: f64, f: f64| {
                    if !(0. ..=0.29).contains(&x) {
                        return 0.;
                    }
                    (0.43 * sin(f * x / rate) + 0.21 * sin(2.91 * f * x / rate)) * (-27. * x).exp()
                        + 0.47 * noise * (-56. * x).exp()
                };
                val += 0.46 * knock(slide + 0.071, 206.)
                    + knock(hit, if opening { 112. } else { 89. })
                    + 0.61 * knock(hit - 0.067, 127.);
                val += 0.49 * knock(hit + if opening { -0.13 } else { -0.22 }, 338.);
                if !opening {
                    val += door_warning(profile, t - 0.92, rate);
                }
                let reflection = if i < echo {
                    0.
                } else {
                    f64::from(pcm[2 * (start + i - echo)]) / 32768.
                };
                let value = (31000. * (val + 0.14 * reflection).tanh()) as i16;
                pcm.extend([value, value]);
            }
        }
    }
    (pcm, regions)
}
