//! Optional user-supplied motor loops, never included in the application.
//! Point SEOUL_METAL_K4_WAV at the S455 motor 5 loop or SEOUL_METAL_K5_WAV
//! at the 502 motor 3 loop. These are related variants, not exact train matches.
use super::{RATE, ramp};
use std::{env, fs::File, io::Read};

#[derive(Default)]
pub(super) struct Bank {
    four: Option<Clip>,
    five: Option<Clip>,
}

impl Bank {
    // Called once before queue startup. Each missing or invalid file disables
    // only that voice, leaving the procedural mix untouched.
    pub(super) fn load() -> Self {
        fn read(name: &str) -> Option<Clip> {
            let path = env::var_os(name)?;
            let mut bytes = Vec::new();
            let file = File::open(path).ok()?;
            if !file.metadata().ok()?.is_file() {
                return None;
            }
            const LIMIT: u64 = 4 * 1024 * 1024;
            if file.take(LIMIT + 1).read_to_end(&mut bytes).ok()? > LIMIT as usize {
                return None;
            }
            Clip::decode(&bytes)
        }
        Self {
            four: read("SEOUL_METAL_K4_WAV"),
            five: read("SEOUL_METAL_K5_WAV"),
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.four.is_none() && self.five.is_none()
    }

    pub(super) fn supports(&self, fleet: u8) -> bool {
        self.clip(fleet).is_some()
    }

    fn clip(&self, fleet: u8) -> Option<&Clip> {
        match fleet {
            b'4' => self.four.as_ref(),
            b'5' => self.five.as_ref(),
            _ => None,
        }
    }
}

struct Clip {
    pcm: Vec<f32>,
    step: f64,
}

impl Clip {
    // Little-endian PCM16 only. Walk padded chunks rather than assuming
    // a 44-byte header: editors may insert LIST and other metadata.
    fn decode(wav: &[u8]) -> Option<Self> {
        let u32_at = |b: &[u8]| u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        let header = wav.get(..12)?;
        if &header[..4] != b"RIFF" || &header[8..] != b"WAVE" {
            return None;
        }
        let mut rest = wav.get(12..8 + u32_at(&header[4..]))?;
        let (mut format, mut data) = (None, None);
        while !rest.is_empty() {
            let chunk = rest.get(..8)?;
            let len = u32_at(&chunk[4..]);
            let body = rest.get(8..8 + len)?;
            match &chunk[..4] {
                b"fmt " => format = Some(body.get(..16)?),
                b"data" => data = Some(body),
                _ => {}
            }
            rest = rest.get(8 + len + len % 2..)?;
        }
        let fmt = format?;
        let data = data?;
        let channels = u16::from_le_bytes([fmt[2], fmt[3]]) as usize;
        let hz = u32_at(&fmt[4..]);
        let stride = channels * 2;
        if fmt[..2] != [1, 0]
            || fmt[14..16] != [16, 0]
            || !(1..=2).contains(&channels)
            || !(8000..=96000).contains(&hz)
            || fmt[12..14] != [stride as u8, 0]
            || data.len() % stride != 0
            || !(hz / 10..=hz * 10).contains(&(data.len() / stride))
        {
            return None;
        }
        let mut pcm: Vec<_> = data
            .chunks_exact(stride)
            .map(|frame| {
                frame
                    .chunks_exact(2)
                    .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32)
                    .sum::<f32>()
                    / (32768. * channels as f32)
            })
            .collect();
        let mean = pcm.iter().sum::<f32>() / pcm.len() as f32;
        let peak = pcm.iter().map(|x| (x - mean).abs()).fold(0., f32::max);
        if peak < 0.0001 {
            return None;
        }
        // Bound the extra layer, never amplify a quiet recording.
        let gain = (0.09 / peak).min(1.);
        for x in &mut pcm {
            *x = (*x - mean) * gain;
        }
        // Bake a 5 ms overlap into the beginning. The last sample before
        // wrapping now leads into the tail at index zero, then into the head.
        let overlap = hz / 200;
        let end = pcm.len() - overlap;
        for i in 0..overlap {
            let t = ramp(0., overlap as f32, i as f32);
            pcm[i] = pcm[end + i] * (1. - t) + pcm[i] * t;
        }
        pcm.truncate(end);
        Some(Self {
            pcm,
            step: hz as f64 / RATE as f64,
        })
    }
}

#[derive(Default)]
pub(super) struct Player {
    cursor: f64,
    gain: f32,
}

impl Player {
    pub(super) fn tick(
        &mut self,
        bank: &Bank,
        fleet: u8,
        speed: f32,
        power: f32,
        regen: f32,
    ) -> f32 {
        let Some(clip) = bank.clip(fleet) else {
            return 0.;
        };
        // Reduced, softened windows around the active MotorNoise bands;
        // no inference of current or stock identity from the WAV itself.
        let v = speed * 3.6;
        let (pitch, target) = match fleet {
            b'4' => {
                let window = |x| ramp(0., 0.4, x) * (1. - ramp(2.2, 3.2, x));
                (
                    1.02,
                    0.8 * (power * window(v - 29.4) + regen * window(v - 22.6)),
                )
            }
            _ => {
                let pitch = 1.005 + 0.063 * ramp(23.8, 27.2, v) - 0.072 * ramp(27.2, 53.4, v);
                let window = ramp(22.8, 24., v) * (1. - ramp(24.6, 31.6, v));
                (pitch, 0.5 * (power + regen) * window)
            }
        };
        // Fractional phase keeps running through changes of mode. Speed
        // and notch envelopes already follow the smoothed sample clock.
        self.gain += 0.002 * (target.min(1.) - self.gain);
        let n = clip.pcm.len();
        if self.cursor >= n as f64 {
            self.cursor = 0.;
        }
        let i = self.cursor as usize;
        let t = self.cursor.fract() as f32;
        let a = clip.pcm[i];
        let b = clip.pcm[if i + 1 == n { 0 } else { i + 1 }];
        self.cursor += clip.step * pitch as f64;
        if self.cursor >= n as f64 {
            self.cursor -= n as f64;
        }
        if self.gain < 1e-6 {
            self.gain = 0.;
        }
        self.gain * (a + t * (b - a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav() -> Vec<u8> {
        // 100 ms PCM16, with a padded unknown chunk before the waveform.
        let mut bytes = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        bytes.extend(8000u32.to_le_bytes());
        bytes.extend(16000u32.to_le_bytes());
        bytes.extend(b"\x02\0\x10\0JUNK\x01\0\0\0a\0data");
        bytes.extend(1600u32.to_le_bytes());
        for i in 0..800 {
            let x = (i as f32 * std::f32::consts::TAU / 20.).sin();
            bytes.extend(((x * 30000.) as i16).to_le_bytes());
        }
        let size = bytes.len() as u32 - 8;
        bytes[4..8].copy_from_slice(&size.to_le_bytes());
        bytes
    }

    #[test]
    fn invalid_or_absent_files_leave_synth_unchanged() {
        let mut bytes = wav();
        for n in 0..bytes.len() {
            assert!(Clip::decode(&bytes[..n]).is_none());
        }
        bytes[20] = 3; // float rather than PCM
        assert!(Clip::decode(&bytes).is_none());
        let bank = Bank::default();
        assert!(bank.is_empty());
        assert_eq!(Player::default().tick(&bank, b'4', 8.5, 1., 0.), 0.);
    }

    #[test]
    fn loop_follows_fleet_mode_and_speed_then_releases() {
        let bank = Bank {
            four: Clip::decode(&wav()),
            five: None,
        };
        assert!(bank.supports(b'4') && !bank.supports(b'5'));
        let mut player = Player::default();
        let mut run = |kmh: f32, power, brake| {
            let mut peak = 0f32;
            for i in 0..16000 {
                let x = player.tick(&bank, b'4', kmh / 3.6, power, brake);
                assert!(x.is_finite() && x.abs() < 0.09);
                if i > 12000 {
                    peak = peak.max(x.abs());
                }
            }
            peak
        };
        assert!(run(30., 1., 0.) > 0.05);
        assert_eq!(run(30., 0., 1.), 0.);
        assert!(run(24., 0., 1.) > 0.05);
        assert_eq!(run(24., 0., 0.), 0.);
    }

    #[test]
    #[ignore = "requires user-supplied K4 and K5 motor WAVs"]
    fn compare_local_layers() {
        let bank = Bank::load();
        let off = Bank::default();
        for (fleet, power_speed) in [(b'4', 30.), (b'5', 24.)] {
            assert!(bank.supports(fleet));
            for (kmh, power, regen) in [(power_speed, 1., 0.), (24., 0., 1.)] {
                let mut player = Player::default();
                let mut silent = Player::default();
                let mut sum = 0.;
                let mut peak = 0f32;
                let frames = RATE as usize * 5;
                for _ in 0..frames {
                    let x = player.tick(&bank, fleet, kmh / 3.6, power, regen);
                    assert_eq!(silent.tick(&off, fleet, kmh / 3.6, power, regen), 0.);
                    sum += x * x;
                    peak = peak.max(x.abs());
                }
                let rms = (sum / frames as f32).sqrt();
                println!(
                    "K{} {kmh} km/h power={power} rms={rms} peak={peak}",
                    fleet as char
                );
                assert!(rms > 0.001 && peak < 0.1);
            }
        }
    }
}
