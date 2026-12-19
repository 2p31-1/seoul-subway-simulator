//! Original transfer cues (src/seoul/transfer-music.ts). Each row is an
//! onset in twelfths of a bar, MIDI pitch, length in subdivisions and
//! relative emphasis. The two arrangements leave space for the following PA
//! voice.
use crate::js;
use std::sync::{Arc, LazyLock, OnceLock};

type Note = (f64, f64, f64, f64);
#[rustfmt::skip]
const RAIL: [Note; 22] = [
    (0., 74., 1.8, 1.), (1.87, 76., 0.82, 0.8), (2.91, 79., 2.7, 1.), (5.73, 81., 0.45, 0.65), (6.09, 79., 1.65, 1.),
    (7.88, 76., 0.91, 0.78), (8.97, 74., 2.5, 1.), (11.08, 71., 0.76, 0.8),
    (12., 69., 2.7, 1.), (15.1, 71., 1.7, 1.), (17., 74., 0.86, 1.), (18., 76., 3.2, 1.), (21.3, 74., 2.34, 1.),
    (24., 79., 2.6, 1.), (26.8, 81., 1.02, 0.67), (28.1, 83., 1.72, 1.), (30.2, 79., 2.4, 1.), (33., 76., 2.85, 1.),
    (36., 74., 1.9, 1.), (38., 71., 0.8, 1.), (39., 69., 2.8, 1.), (42., 74., 4.5, 1.),
];
#[rustfmt::skip]
const METRO: [Note; 20] = [
    (0., 69., 1.28, 1.), (1.5, 72., 1.26, 0.87), (3., 77., 2.35, 1.), (5.55, 79., 0.44, 0.65), (6., 77., 2.73, 1.),
    (9., 74., 1.25, 1.), (10.5, 72., 1.16, 0.78),
    (12., 69., 3., 1.), (15., 65., 2.67, 0.81), (18., 67., 1.24, 1.), (19.5, 69., 1.27, 1.), (21., 72., 2.79, 1.),
    (24., 77., 3.65, 1.), (28.5, 79., 1.27, 1.), (30., 81., 2.26, 1.), (33., 77., 2.86, 1.),
    (36., 74., 2.4, 1.), (39., 72., 1.22, 1.), (40.5, 69., 1.22, 1.), (42., 65., 4.5, 1.),
];

/// Hz of the rendered cue.
pub const SAMPLE_RATE: f64 = 24000.;
const SIZE: usize = 4096;
const TURN: f64 = SIZE as f64;
type Table = [f32; SIZE];

/// What a game speed does to a cue.
#[derive(Clone, Copy, PartialEq)]
struct Pace {
    tempo: f64,
    /// Beats before the voice.
    lead: f64,
}
fn pace(rate: f64) -> Pace {
    Pace {
        tempo: js::min(1.55, js::max(1., js::or(rate, 1.))),
        lead: if rate >= 4. {
            8.4
        } else if rate >= 2. {
            13.2
        } else {
            20.4
        },
    }
}
/// Seconds of music before the voice.
pub fn transfer_lead(rate: f64) -> f64 {
    let Pace { tempo, lead } = pace(rate);
    lead / (6. * tempo)
}

/// A small bank of harmonic spectra. Read the same phase from a bright and a
/// pure table so that the upper partials die away after a pluck.
struct Bank {
    sine: Table,
    /// By `Instrument`.
    timbres: [Table; 6],
}
fn table(partials: &[f64]) -> Table {
    std::array::from_fn(|i| {
        let phase = 2. * js::PI * i as f64 / TURN;
        let mut sample = 0f32;
        for (h, level) in partials.iter().enumerate() {
            sample = (sample as f64 + level * js::sin((h as f64 + 1.) * phase)) as f32;
        }
        sample
    })
}
static BANK: LazyLock<Bank> = LazyLock::new(|| Bank {
    sine: table(&[1.]),
    timbres: [
        table(&[1., 0.58, 0.34, 0.11, 0.21, 0.16, 0.064, 0.04]),
        table(&[1., 0.27, 0.14, 0.32, 0.15, 0.06, 0.12]),
        table(&[1., 0.21, 0.28, 0.1, 0.06, 0.09]),
        table(&[1., 0.12, 0.18, 0.045]),
        table(&[0.78, 0.52, 0.63, 0.16, 0.23, 0.08, 0.11]),
        table(&[0.86, 0.36, 0.43, 0.3, 0.1, 0.18, 0.1, 0.07]),
    ],
});
#[derive(Clone, Copy, PartialEq)]
enum Instrument {
    Gayageum,
    Yanggeum,
    Daegeum,
    Sogeum,
    Piri,
    Haegeum,
}
use Instrument::*;

fn read(table: &Table, phase: f64) -> f64 {
    table[phase as usize & (SIZE - 1)] as f64
}

struct Arranger {
    bank: &'static Bank,
    tick: f64,
    dry: Vec<f32>,
    seed: i32,
}
impl Arranger {
    fn noise(&mut self) -> f64 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed as f64 / 2147483648.
    }
    fn play(&mut self, instrument: Instrument, at: f64, pitch: f64, length: f64, level: f64) {
        let Bank { sine, timbres } = self.bank;
        let tone = &timbres[instrument as usize];
        let silk = instrument == Gayageum;
        let metal = instrument == Yanggeum;
        let pluck = silk || metal;
        let breath = matches!(instrument, Daegeum | Sogeum);
        let start = js::round(at * self.tick) as usize;
        let n = (self.dry.len() - start).min(js::round(length * self.tick) as usize);
        let len = n as f64;
        let frequency = 440. * js::pow(2., (pitch - 69.) / 12.);
        let increment = frequency * TURN / SAMPLE_RATE;
        let attack = js::min(len * 0.23, SAMPLE_RATE * if pluck { 0.002 } else if breath { 0.039 } else { 0.022 });
        let release = js::min(len * 0.32, SAMPLE_RATE * if pluck { 0.11 } else { 0.059 });
        let wobble = (4.8 + self.noise() * 0.4) * TURN / SAMPLE_RATE;
        let decay = js::exp(-(if silk { 4.9 } else if metal { 3.1 } else { 0.46 }) / SAMPLE_RATE);
        let damp = js::exp(-(if pluck { 8.3 } else { 1.2 }) / SAMPLE_RATE);
        let slide = js::exp(-39. / SAMPLE_RATE);
        let hiss = if breath { 0.039 } else { 0.008 };
        let onset = if pluck { 0.18 } else { 0.06 };
        let (mut phase, mut paired, mut previous) = (0., 0., 0.);
        let (mut body, mut edge, mut transient) = (1., 1., 1.);
        for j in 0..n {
            let t = j as f64;
            // Downward finger pressure and release on the silk string, upward
            // scoops on the reeds, and delayed vibrato on the longer notes.
            let vibrato = read(sine, t * wobble) * (t / (SAMPLE_RATE * 0.22)).min(1.);
            let bend = if metal {
                0.
            } else if silk {
                0.023 * transient + 0.012 * vibrato
            } else {
                -0.029 * transient + 0.008 * vibrato
            };
            phase += increment * (1. + bend);
            let pure = read(sine, phase);
            let bright = if pluck { edge } else { 0.78 + 0.22 * edge };
            let mut note = pure + (read(tone, phase) - pure) * bright;
            if metal {
                paired += increment * 1.0038;
                note = 0.69 * note + 0.31 * read(sine, paired);
            }
            let air = self.noise();
            note += (air - previous) * (hiss + onset * transient);
            previous = air;
            let envelope = (t / attack).min((len - t) / release).min(1.) * body;
            let out = &mut self.dry[start + j];
            *out = (*out as f64 + note * level * envelope) as f32;
            transient *= slide;
            edge *= damp;
            body *= decay;
        }
    }
    /// Jajinmori: four groups of three, punctuated by the higher drum head.
    fn rail(&mut self) {
        for (at, pitch, len, accent) in RAIL {
            self.play(Daegeum, at, pitch, len, accent * 0.56);
            if len > 1. {
                self.play(Piri, at + 0.045, pitch - 0.045, len * 0.9, accent * 0.24);
            }
            self.play(Gayageum, at, pitch - 12., js::min(4., len + 1.7), accent * 0.52);
        }
        for (i, pitch) in [55., 57., 62., 59., 55., 59., 57., 50.].into_iter().enumerate() {
            self.play(Haegeum, i as f64 * 6. + 0.12, pitch, 5.6, 0.21);
        }
        let sine = &self.bank.sine;
        for bar in [0, 12, 24, 36] {
            for pulse in [0, 3, 6, 8, 9, 11] {
                let low = pulse == 0 || pulse == 6;
                let start = js::round((bar + pulse) as f64 * self.tick) as usize;
                let n = (self.dry.len() - start).min(if low { 5300 } else { 2100 });
                let mut phase = 0.;
                for i in 0..n {
                    let t = i as f64 / SAMPLE_RATE;
                    phase += (if low { 121. } else { 303. }) * (1. + 0.54 * js::exp(-t * 45.)) * TURN / SAMPLE_RATE;
                    let skin = read(sine, phase) * js::exp(-t * if low { 22. } else { 54. });
                    let hit = (skin + self.noise() * 0.77 * js::exp(-t * 100.))
                        * if low { 0.25 } else { 0.11 }
                        * (t * 450.).min(1.);
                    let out = &mut self.dry[start + i];
                    *out = (*out as f64 + hit) as f32;
                }
            }
        }
    }
    /// Daegeum carries the sustained melody above the initial string attack.
    /// A quiet high flute answers the longest notes.
    fn metro(&mut self) {
        for (at, pitch, len, accent) in METRO {
            self.play(Gayageum, at, pitch, len + 1.8, accent * 0.62);
            self.play(Daegeum, at + 0.07, pitch - 0.04, len, accent * 0.57);
            if len > 2. {
                self.play(Sogeum, at + 0.21, pitch + 12., len - 0.23, accent * 0.13);
            }
        }
        for (i, pitch) in [53., 60., 57., 55., 53., 57., 60., 53.].into_iter().enumerate() {
            let at = i as f64 * 6.;
            self.play(Haegeum, at + 0.11, pitch, 5.66, 0.18);
            self.play(Yanggeum, at, pitch + 12., 3.81, 0.34);
            self.play(Yanggeum, at + 2.94, pitch + 19., 2.8, 0.24);
        }
    }
    /// A short pair of diffuse reflections and a gentle PA bandwidth limit.
    /// Duck just before the scheduled voice. Fade out the final chord.
    fn finish(&self, lead: f64, early: usize, late: usize) -> Vec<f32> {
        let dry = &self.dry;
        let ago = |i: usize, d: usize| if i < d { 0. } else { dry[i - d] as f64 };
        let (mut room, mut low, mut speaker) = (0., 0., 0.);
        (0..dry.len())
            .map(|i| {
                room = 0.36 * room + 0.64 * (ago(i, early) * 0.15 + ago(i, late) * 0.105 + ago(i, 2 * late) * 0.059);
                let signal = dry[i] as f64 + room;
                low += 0.033 * (signal - low);
                speaker += 0.77 * (signal - low - speaker);
                let beat = i as f64 / self.tick;
                let duck = 1. - 0.78 * ((beat - lead + 2.4) / 2.4).clamp(0., 1.);
                let tail = ((48. - beat) / 8.).min(1.);
                (0.34 * js::tanh(speaker * 0.79) * duck * tail * tail) as f32
            })
            .collect()
    }
}
/// Render at a fixed pitch, changing note spacing rather than the playback
/// rate.
fn arrange(korail: bool, Pace { tempo, lead }: Pace) -> [Vec<f32>; 2] {
    let tick = SAMPLE_RATE / (6. * tempo);
    let mut score = Arranger {
        bank: &BANK,
        tick,
        dry: vec![0.; js::round(48. * tick) as usize],
        seed: if korail { 149 } else { 811 },
    };
    if korail {
        score.rail();
    } else {
        score.metro();
    }
    [score.finish(lead, 276, 1101), score.finish(lead, 393, 937)]
}

/// Left and right channel at `SAMPLE_RATE`.
pub type Cue = Arc<[Vec<f32>; 2]>;

/// The cue for a game speed. Rendered once for each of the speeds 1, 2 and
/// 4. That takes longer than a frame, so ask for it ahead of time on another
/// thread.
pub fn transfer_music(korail: bool, rate: f64) -> Cue {
    static CUES: [[OnceLock<Cue>; 3]; 2] = [const { [const { OnceLock::new() }; 3] }; 2];
    let pace = pace(rate);
    let speeds = [1., 2., 4.];
    match speeds.iter().position(|&r| self::pace(r) == pace) {
        Some(i) => CUES[korail as usize][i].get_or_init(|| Arc::new(arrange(korail, pace))).clone(),
        None => Arc::new(arrange(korail, pace)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, check};

    #[test]
    fn same_as_web() {
        check("seoul/transfer_music", |case, input| match case {
            "lead" => Value::F64(input.nums().into_iter().map(transfer_lead).collect()),
            _ => {
                let [left, right] = &*transfer_music(input["korail"].bool(), input["rate"].num());
                Value::object([("left", left.clone().into()), ("right", right.clone().into())])
            }
        });
    }

    /// cargo test -p seoul-port --release -- --ignored music_cost --nocapture
    #[test]
    #[ignore = "prints a measurement"]
    fn music_cost() {
        for korail in [false, true] {
            let start = std::time::Instant::now();
            arrange(korail, pace(1.));
            println!("korail {korail}: {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
        }
    }
}
