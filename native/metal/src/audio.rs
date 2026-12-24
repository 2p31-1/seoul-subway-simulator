//! 48 kHz stereo sound for the app: the web game's mixer (rail.rs), its
//! transfer music and its announcements, following the ported simulation
//! (sound.rs). Only the output queue renders, see device.rs.
use std::sync::OnceLock;

pub(crate) mod apple;
mod device;
mod engine;
mod local;
mod music;
/// Messages of the web code, to compare with it.
#[cfg(any(test, feature = "web-oracle"))]
mod page;
mod radio;
mod rail;
mod sound;
mod speech;

#[cfg(feature = "web-oracle")]
pub(crate) use page::Tunes;
#[allow(unused_imports)] // Until the game has its orders.
pub(crate) use radio::Reception;
pub(crate) use sound::{Sound, record};

const RATE: f32 = 48000.;

/// No device output in this process, whatever the in-app mute says. The
/// iOS Simulator plays through the Mac's speakers, so automated runs there
/// are silent unless SEOUL_AUDIO=1. SEOUL_MUTE=1 silences any platform.
fn silenced() -> bool {
    static SILENCED: OnceLock<bool> = OnceLock::new();
    *SILENCED.get_or_init(|| {
        let on = |name| std::env::var(name).is_ok_and(|v| !v.is_empty() && v != "0");
        silence(
            cfg!(all(target_os = "ios", target_abi = "sim")),
            on("SEOUL_MUTE"),
            on("SEOUL_AUDIO"),
        )
    })
}

/// `SEOUL_AUDIO=quiet`: everything runs, the device and the session of the
/// Simulator included, but the device is given zeros. For tests which may not
/// be heard.
pub(crate) fn hushed() -> bool {
    static HUSHED: OnceLock<bool> = OnceLock::new();
    *HUSHED.get_or_init(|| std::env::var("SEOUL_AUDIO").is_ok_and(|v| v == "quiet"))
}

fn silence(simulator: bool, mute: bool, audio: bool) -> bool {
    mute || simulator && !audio
}

// Second letter of the service, which selects the optional local loop.
fn fleet(code: &str) -> u8 {
    code.as_bytes().get(1).copied().unwrap_or_default()
}

fn ramp(start: f32, end: f32, x: f32) -> f32 {
    let t = ((x - start) / (end - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests;
