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

// Earlier operator cues, from the public-domain Mutopia engravings of the
// scores (no recording). Onsets and lengths are in sixteenths, played
// lengths shortened for detached and staccato bowing. Vivaldi, L'estro
// armonico Op. 3 No. 6 RV 356, I. Allegro, upbeat and bars 1–4 (Seoul
// Metropolitan Rapid Transit Lines 5–8, Incheon Line 1). Mozart, Eine kleine
// Nachtmusik K. 525, III. Menuetto, upbeat and bars 1–6 (Seoul Metro and
// KORAIL Lines 1, 3 and 4 before 2009–2010).
#[rustfmt::skip]
const VIVALDI_VIOLIN: [Note; 34] = [
    (0., 76., 1.5, 0.8), (2., 81., 1.5, 1.), (4., 81., 1.5, 0.8), (6., 81., 1.5, 0.9), (8., 81., 1.5, 0.8), (10., 81., 1.5, 0.9),
    (12., 84., 0.95, 0.8), (13., 83., 0.95, 0.8), (14., 81., 1.5, 0.9), (16., 84., 0.95, 0.8), (17., 83., 0.95, 0.8), (18., 81., 1.5, 1.),
    (20., 84., 0.95, 0.8), (21., 83., 0.95, 0.8), (22., 81., 1.5, 0.9), (24., 79., 0.95, 0.8), (25., 77., 0.95, 0.8), (26., 76., 1.5, 0.9),
    (28., 74., 0.95, 0.8), (29., 72., 0.95, 0.8), (30., 71., 1.5, 0.9), (32., 76., 1.5, 0.8), (34., 72., 1.5, 1.), (36., 69., 1.5, 0.8),
    (38., 69., 1.5, 0.9), (40., 81., 1.5, 0.8), (42., 81., 1.5, 0.9), (44., 81., 1.5, 0.8), (46., 81., 1.5, 0.9), (48., 81., 1.5, 0.8),
    (50., 81., 0.95, 1.), (51., 79., 0.95, 0.8), (52., 77., 0.95, 0.8), (53., 76., 0.95, 0.8),
];
#[rustfmt::skip]
const VIVALDI_VIOLA: [Note; 18] = [
    (8., 76., 1.5, 0.8), (10., 72., 1.5, 0.9), (12., 69., 1.5, 0.8), (16., 76., 1.5, 0.8), (18., 72., 1.5, 1.), (20., 69., 1.5, 0.8),
    (24., 72., 1.5, 0.8), (26., 69., 1.5, 0.9), (28., 64., 1.5, 0.8), (32., 68., 1.5, 0.8), (34., 64., 1.5, 1.), (36., 60., 1.5, 0.8),
    (40., 69., 1.5, 0.8), (42., 73., 1.5, 0.9), (44., 76., 1.5, 0.8), (48., 64., 1.5, 0.8), (50., 65., 1.5, 1.), (52., 69., 1.5, 0.8),
];
#[rustfmt::skip]
const VIVALDI_CELLO: [Note; 20] = [
    (4., 57., 1.5, 0.8), (6., 60., 1.5, 0.9), (8., 57., 1.5, 0.8), (12., 57., 1.5, 0.8), (14., 60., 1.5, 0.9), (16., 57., 1.5, 0.8),
    (20., 57., 1.5, 0.8), (22., 60., 1.5, 0.9), (24., 57., 1.5, 0.8), (28., 57., 1.5, 0.8), (30., 56., 1.5, 0.9), (32., 52., 1.5, 0.8),
    (34., 45., 1.5, 1.), (36., 57., 1.5, 0.8), (38., 60., 1.5, 0.9), (40., 57., 1.5, 0.8), (44., 61., 1.5, 0.8), (46., 49., 1.5, 0.9),
    (48., 45., 1.5, 0.8), (52., 62., 1.5, 0.8),
];
#[rustfmt::skip]
const MOZART_VIOLIN: [Note; 23] = [
    (0., 74., 2.4, 0.9), (4., 79., 2.4, 1.), (8., 81., 2.4, 0.9), (12., 83., 2.4, 0.9), (16., 84., 7.6, 1.), (24., 81., 2.4, 0.9),
    (28., 83., 2.4, 1.), (32., 79., 2.4, 0.9), (36., 81., 2.4, 0.9), (40., 78., 2.4, 1.), (44., 76., 2.1, 0.9), (46., 74., 2.1, 0.8),
    (48., 76., 2.1, 0.9), (50., 78., 2.1, 0.8), (52., 79., 2.4, 1.), (56., 81., 2.4, 0.9), (60., 83., 2.4, 0.9), (64., 84., 2.4, 1.),
    (68., 81., 2.1, 0.9), (70., 79., 1., 0.8), (71., 81., 1., 0.8), (72., 83., 2.4, 0.9), (76., 78., 2.1, 1.),
];
#[rustfmt::skip]
const MOZART_SECOND: [Note; 23] = [
    (0., 62., 2.4, 0.9), (4., 67., 2.4, 1.), (8., 69., 2.4, 0.9), (12., 71., 2.4, 0.9), (16., 72., 7.6, 1.), (24., 69., 2.4, 0.9),
    (28., 71., 2.4, 1.), (32., 67., 2.4, 0.9), (36., 69., 2.4, 0.9), (40., 66., 2.4, 1.), (44., 64., 2.1, 0.9), (46., 62., 2.1, 0.8),
    (48., 64., 2.1, 0.9), (50., 66., 2.1, 0.8), (52., 67., 2.4, 1.), (56., 69., 2.4, 0.9), (60., 71., 2.4, 0.9), (64., 72., 2.4, 1.),
    (68., 78., 2.1, 0.9), (70., 76., 1., 0.8), (71., 78., 1., 0.8), (72., 79., 2.4, 0.9), (76., 71., 2.1, 1.),
];
#[rustfmt::skip]
const MOZART_VIOLA: [Note; 22] = [
    (4., 71., 2.4, 1.), (8., 66., 2.4, 0.9), (12., 67., 2.4, 0.9), (16., 69., 2.4, 1.), (20., 64., 2.4, 0.9), (24., 66., 2.4, 0.9),
    (28., 67., 2.4, 1.), (32., 64., 2.4, 0.9), (36., 61., 2.4, 0.9), (40., 62., 2.1, 1.), (42., 69., 2.1, 0.8), (44., 67., 2.1, 0.9),
    (46., 66., 2.1, 0.8), (48., 67., 2.1, 0.9), (50., 69., 2.1, 0.8), (52., 71., 2.4, 1.), (56., 72., 2.4, 0.9), (60., 71., 2.1, 0.9),
    (62., 67., 2.1, 0.8), (64., 66., 2.4, 1.), (68., 72., 2.4, 0.9), (72., 71., 2.4, 0.9),
];
#[rustfmt::skip]
const MOZART_CELLO: [Note; 19] = [
    (4., 59., 2.4, 1.), (8., 54., 2.4, 0.9), (12., 55., 2.4, 0.9), (16., 57., 2.4, 1.), (20., 52., 2.4, 0.9), (24., 54., 2.4, 0.9),
    (28., 55., 2.4, 1.), (32., 52., 2.4, 0.9), (36., 49., 2.4, 0.9), (40., 50., 2.4, 1.), (44., 62., 2.4, 0.9), (48., 60., 2.4, 0.9),
    (52., 59., 2.4, 1.), (56., 54., 2.4, 0.9), (60., 55., 2.4, 0.9), (64., 57., 2.4, 1.), (68., 50., 2.4, 0.9), (72., 55., 2.4, 0.9),
    (76., 52., 2.4, 1.),
];

/// Which cue plays at a transfer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Metro,
    Rail,
    Vivaldi,
    Mozart,
}
impl Piece {
    pub const ALL: [Self; 4] = [Self::Metro, Self::Rail, Self::Vivaldi, Self::Mozart];
    pub fn key(self) -> &'static str {
        match self {
            Self::Metro => "metro",
            Self::Rail => "rail",
            Self::Vivaldi => "vivaldi",
            Self::Mozart => "mozart",
        }
    }
}
/// The set of cues chosen in the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tune {
    #[default]
    Original,
    Classic,
}
/// The classical option follows the operator of the line in the 2000s and
/// falls back to the Mozart cue elsewhere.
pub fn transfer_piece(tune: Tune, korail: bool, line: &str) -> Piece {
    if tune != Tune::Classic {
        return if korail { Piece::Rail } else { Piece::Metro };
    }
    let b = line.as_bytes();
    if b.len() >= 2 && b[0] == b'K' && matches!(b[1], b'5'..=b'8' | b'a') { Piece::Vivaldi } else { Piece::Mozart }
}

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
    timbres: [Table; 9],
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
        table(&[1., 0.72, 0.55, 0.42, 0.36, 0.27, 0.2, 0.16, 0.12, 0.09, 0.07]),
        table(&[1., 0.78, 0.5, 0.38, 0.28, 0.2, 0.14, 0.1, 0.07]),
        table(&[1., 0.85, 0.62, 0.4, 0.3, 0.22, 0.15, 0.1, 0.07]),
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
    Violin,
    Viola,
    Cello,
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
        let bowed = matches!(instrument, Violin | Viola | Cello);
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
            } else if bowed {
                0.0045 * vibrato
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
    /// A small string section: doubled first violins, viola and cello, with
    /// the bass an octave lower.
    fn bow(&mut self, instrument: Instrument, notes: &[Note], unit: f64, level: f64, octave: f64, offset: f64) {
        for &(at, pitch, len, accent) in notes {
            self.play(instrument, at * unit + offset, pitch + octave, len * unit, accent * level);
        }
    }
    /// Allegro: a sixteenth is .9 of a tick, crotchet about 100.
    fn vivaldi(&mut self) {
        let unit = 0.9;
        self.bow(Violin, &VIVALDI_VIOLIN, unit, 0.42, 0., 0.);
        self.bow(Violin, &VIVALDI_VIOLIN, unit, 0.3, 0.06, 0.04);
        self.bow(Viola, &VIVALDI_VIOLA, unit, 0.26, 0., 0.);
        self.bow(Cello, &VIVALDI_CELLO, unit, 0.34, 0., 0.);
        self.bow(Cello, &VIVALDI_CELLO, unit, 0.18, -12., 0.02);
    }
    /// Allegretto: a sixteenth is .625 of a tick, crotchet 144.
    fn mozart(&mut self) {
        let unit = 0.625;
        self.bow(Violin, &MOZART_VIOLIN, unit, 0.42, 0., 0.);
        self.bow(Violin, &MOZART_SECOND, unit, 0.3, 0., 0.);
        self.bow(Viola, &MOZART_VIOLA, unit, 0.24, 0., 0.);
        self.bow(Cello, &MOZART_CELLO, unit, 0.32, 0., 0.);
        self.bow(Cello, &MOZART_CELLO, unit, 0.15, -12., 0.02);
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
fn arrange(piece: Piece, Pace { tempo, lead }: Pace) -> [Vec<f32>; 2] {
    let tick = SAMPLE_RATE / (6. * tempo);
    let mut score = Arranger {
        bank: &BANK,
        tick,
        dry: vec![0.; js::round(48. * tick) as usize],
        seed: match piece {
            Piece::Rail => 149,
            Piece::Metro => 811,
            Piece::Vivaldi => 1741,
            Piece::Mozart => 1791,
        },
    };
    match piece {
        Piece::Vivaldi => score.vivaldi(),
        Piece::Mozart => score.mozart(),
        Piece::Rail => score.rail(),
        Piece::Metro => score.metro(),
    }
    [score.finish(lead, 276, 1101), score.finish(lead, 393, 937)]
}

/// Left and right channel at `SAMPLE_RATE`.
pub type Cue = Arc<[Vec<f32>; 2]>;

/// The cue for a game speed. Rendered once for each of the speeds 1, 2 and
/// 4. That takes longer than a frame, so ask for it ahead of time on another
/// thread.
pub fn transfer_music(piece: Piece, rate: f64) -> Cue {
    static CUES: [[OnceLock<Cue>; 3]; 4] = [const { [const { OnceLock::new() }; 3] }; 4];
    let pace = pace(rate);
    let speeds = [1., 2., 4.];
    match speeds.iter().position(|&r| self::pace(r) == pace) {
        Some(i) => CUES[piece as usize][i].get_or_init(|| Arc::new(arrange(piece, pace))).clone(),
        None => Arc::new(arrange(piece, pace)),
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
            "piece" => Value::List(
                input
                    .list()
                    .iter()
                    .map(|i| {
                        let tune = if i["tune"].text() == "classic" { Tune::Classic } else { Tune::Original };
                        transfer_piece(tune, i["korail"].bool(), i["line"].text()).key().into()
                    })
                    .collect(),
            ),
            _ => {
                let piece = match input["piece"].some() {
                    Some(p) => *Piece::ALL.iter().find(|x| x.key() == p.text()).unwrap(),
                    None if input["korail"].bool() => Piece::Rail,
                    None => Piece::Metro,
                };
                let [left, right] = &*transfer_music(piece, input["rate"].num());
                Value::object([("left", left.clone().into()), ("right", right.clone().into())])
            }
        });
    }

    /// cargo test -p seoul-port --release -- --ignored music_cost --nocapture
    #[test]
    #[ignore = "prints a measurement"]
    fn music_cost() {
        for piece in Piece::ALL {
            let start = std::time::Instant::now();
            arrange(piece, pace(1.));
            println!("{}: {:.1} ms", piece.key(), start.elapsed().as_secs_f64() * 1e3);
        }
    }
}
