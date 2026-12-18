//! Graphics options that the renderer can really switch at run time, their
//! valid ranges, and per-device defaults. The host (macOS app or iOS shell)
//! owns resolution and frame rate; this only covers GPU work inside a frame.
// Public API for the iOS host; the desktop binary uses only part of it.
#![allow(dead_code)]

/// MSAA sample counts the pipelines are built for.
pub const MSAA_CHOICES: &[u32] = &[1, 4];
/// Sun/city shadow-map edge in texels; 0 turns sun shadows off.
pub const SHADOW_CHOICES: &[u32] = &[0, 1024, 2048];
/// Frames the CPU may queue ahead of the display (drawables = latency + 1).
pub const LATENCY_CHOICES: &[u32] = &[1, 2];
const TOGGLE: &[u32] = &[0, 1];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GraphicsSettings {
    pub msaa: u32,
    pub shadow_map: u32,
    pub reflections: bool,
    pub crowd: bool,
    pub traffic: bool,
    pub frame_latency: u32,
}

/// The desktop look the macOS build always had.
impl Default for GraphicsSettings {
    fn default() -> Self {
        Self {
            msaa: 4,
            shadow_map: 2048,
            reflections: true,
            crowd: true,
            traffic: true,
            frame_latency: 2,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum OptionKind {
    Toggle,
    Choice,
}

#[derive(Copy, Clone, Debug)]
pub struct RenderOption {
    pub id: &'static str,
    /// Korean label for the settings screen.
    pub title: &'static str,
    pub kind: OptionKind,
    pub values: &'static [u32],
}

pub const RENDER_OPTIONS: &[RenderOption] = &[
    RenderOption {
        id: "msaa",
        title: "안티에일리어싱(MSAA)",
        kind: OptionKind::Choice,
        values: MSAA_CHOICES,
    },
    RenderOption {
        id: "shadow",
        title: "그림자 해상도",
        kind: OptionKind::Choice,
        values: SHADOW_CHOICES,
    },
    RenderOption {
        id: "reflections",
        title: "바닥·수면 반사",
        kind: OptionKind::Toggle,
        values: TOGGLE,
    },
    RenderOption {
        id: "crowd",
        title: "승객 표시",
        kind: OptionKind::Toggle,
        values: TOGGLE,
    },
    RenderOption {
        id: "traffic",
        title: "도로 교통",
        kind: OptionKind::Toggle,
        values: TOGGLE,
    },
    RenderOption {
        id: "frame_latency",
        title: "프레임 대기열",
        kind: OptionKind::Choice,
        values: LATENCY_CHOICES,
    },
];

/// Largest choice not above `v`, or the smallest choice.
fn floor_choice(choices: &[u32], v: u32) -> u32 {
    choices
        .iter()
        .copied()
        .filter(|&c| c <= v)
        .max()
        .unwrap_or(choices[0])
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DeviceTier {
    Desktop,
    MobileHigh,
    MobileMid,
    MobileLow,
}

impl GraphicsSettings {
    /// Snap every field to a value the renderer supports. `msaa4` is false
    /// when the adapter cannot multisample the HDR or depth formats.
    pub fn clamped(mut self, msaa4: bool) -> Self {
        self.msaa = if msaa4 {
            floor_choice(MSAA_CHOICES, self.msaa)
        } else {
            1
        };
        self.shadow_map = floor_choice(SHADOW_CHOICES, self.shadow_map);
        self.frame_latency = self.frame_latency.clamp(1, 2);
        self
    }

    pub fn get(&self, id: &str) -> Option<u32> {
        Some(match id {
            "msaa" => self.msaa,
            "shadow" => self.shadow_map,
            "reflections" => self.reflections as u32,
            "crowd" => self.crowd as u32,
            "traffic" => self.traffic as u32,
            "frame_latency" => self.frame_latency,
            _ => return None,
        })
    }

    /// Set one option by its id; toggles take 0 or non-zero. Unknown ids
    /// return `None` and leave the settings unchanged. Call `clamped` after.
    pub fn with(mut self, id: &str, value: u32) -> Option<Self> {
        match id {
            "msaa" => self.msaa = value,
            "shadow" => self.shadow_map = value,
            "reflections" => self.reflections = value != 0,
            "crowd" => self.crowd = value != 0,
            "traffic" => self.traffic = value != 0,
            "frame_latency" => self.frame_latency = value,
            _ => return None,
        }
        Some(self)
    }

    pub fn for_tier(tier: DeviceTier) -> Self {
        let base = Self::default();
        match tier {
            DeviceTier::Desktop | DeviceTier::MobileHigh => base,
            DeviceTier::MobileMid => Self {
                shadow_map: 1024,
                ..base
            },
            DeviceTier::MobileLow => Self {
                msaa: 1,
                shadow_map: 1024,
                reflections: false,
                ..base
            },
        }
    }
}

/// Apple GPU names reported by Metal: "Apple M2 Max", "Apple A15 GPU",
/// "Apple A17 Pro GPU". Anything else (Intel/AMD Macs) is a desktop part.
/// `physical_memory` is NSProcessInfo.physicalMemory in bytes, 0 if unknown.
pub fn tier(adapter_name: &str, mobile: bool, physical_memory: u64) -> DeviceTier {
    const GIB: u64 = 1 << 30;
    let chip = adapter_name.split_whitespace().find_map(|w| {
        let (family, n) = w.split_at(w.find(|c: char| c.is_ascii_digit())?);
        Some((
            family.to_owned(),
            n.trim_end_matches(|c: char| !c.is_ascii_digit())
                .parse::<u32>()
                .ok()?,
        ))
    });
    if !mobile {
        return DeviceTier::Desktop;
    }
    // Phones report slightly under the marketing size (5.6 GiB for 6 GB).
    let mem = |gb: u64| physical_memory == 0 || physical_memory >= gb * GIB - GIB / 2;
    match chip.as_ref().map(|(f, n)| (f.as_str(), *n)) {
        Some(("M", _)) if mem(6) => DeviceTier::MobileHigh,
        Some(("A", n)) if n >= 17 && mem(6) => DeviceTier::MobileHigh,
        Some(("A", n)) if n >= 14 && mem(4) => DeviceTier::MobileMid,
        Some(("M", _)) => DeviceTier::MobileMid,
        // Unknown names: trust memory alone when the host reported it.
        None if physical_memory >= 6 * GIB - GIB / 2 => DeviceTier::MobileMid,
        _ => DeviceTier::MobileLow,
    }
}

/// Defaults for this device plus the suggested render scale. iOS builds are
/// mobile; `native_pixels` is the full-resolution drawable area.
pub fn recommended(
    adapter_name: &str,
    physical_memory: u64,
    native_pixels: u64,
) -> (GraphicsSettings, f32) {
    let t = tier(adapter_name, cfg!(target_os = "ios"), physical_memory);
    (
        GraphicsSettings::for_tier(t),
        render_scale_hint(t, native_pixels),
    )
}

/// `hw.memsize` in bytes, 0 if the call fails.
#[cfg(target_vendor = "apple")]
pub fn physical_memory() -> u64 {
    use std::ffi::{c_char, c_int, c_void};
    unsafe extern "C" {
        fn sysctlbyname(
            name: *const c_char,
            oldp: *mut c_void,
            oldlenp: *mut usize,
            newp: *mut c_void,
            newlen: usize,
        ) -> c_int;
    }
    let mut bytes = 0u64;
    let mut len = size_of::<u64>();
    let ok = unsafe {
        sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&raw mut bytes).cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    } == 0;
    if ok { bytes } else { 0 }
}
#[cfg(not(target_vendor = "apple"))]
pub fn physical_memory() -> u64 {
    0
}

/// Suggested fraction of the native drawable for the host to render at.
pub fn render_scale_hint(tier: DeviceTier, native_pixels: u64) -> f32 {
    match tier {
        DeviceTier::Desktop => 1.0,
        DeviceTier::MobileHigh if native_pixels >= 3_000_000 => 0.75,
        DeviceTier::MobileHigh => 0.85,
        DeviceTier::MobileMid => 0.7,
        DeviceTier::MobileLow => 0.6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_snaps_to_supported_values() {
        let s = GraphicsSettings {
            msaa: 8,
            shadow_map: 1500,
            frame_latency: 9,
            ..Default::default()
        };
        let c = s.clamped(true);
        assert_eq!((c.msaa, c.shadow_map, c.frame_latency), (4, 1024, 2));
        let s = GraphicsSettings {
            msaa: 2,
            shadow_map: 100,
            frame_latency: 0,
            ..Default::default()
        };
        let c = s.clamped(true);
        assert_eq!((c.msaa, c.shadow_map, c.frame_latency), (1, 0, 1));
        assert_eq!(GraphicsSettings::default().clamped(false).msaa, 1);
    }

    #[test]
    fn every_option_round_trips_by_id() {
        for o in RENDER_OPTIONS {
            for &v in o.values {
                let s = GraphicsSettings::default()
                    .with(o.id, v)
                    .unwrap()
                    .clamped(true);
                assert_eq!(s.get(o.id), Some(v), "{}", o.id);
            }
        }
        assert!(GraphicsSettings::default().with("bloom", 1).is_none());
    }

    #[test]
    fn device_tiers() {
        const G: u64 = 1 << 30;
        assert_eq!(tier("Apple M2 Max", false, 0), DeviceTier::Desktop);
        assert_eq!(tier("AMD Radeon Pro 5500M", false, 0), DeviceTier::Desktop);
        assert_eq!(
            tier("Apple A17 Pro GPU", true, 8 * G - G / 4),
            DeviceTier::MobileHigh
        );
        assert_eq!(tier("Apple A18 GPU", true, 8 * G), DeviceTier::MobileHigh);
        assert_eq!(tier("Apple M4 GPU", true, 8 * G), DeviceTier::MobileHigh);
        assert_eq!(tier("Apple A16 GPU", true, 6 * G), DeviceTier::MobileMid);
        assert_eq!(
            tier("Apple A14 GPU", true, 4 * G - G / 3),
            DeviceTier::MobileMid
        );
        assert_eq!(tier("Apple A14 GPU", true, 3 * G), DeviceTier::MobileLow);
        assert_eq!(tier("Apple A13 GPU", true, 4 * G), DeviceTier::MobileLow);
        assert_eq!(tier("Apple GPU", true, 0), DeviceTier::MobileLow);
        assert_eq!(
            GraphicsSettings::for_tier(DeviceTier::Desktop),
            GraphicsSettings::default()
        );
        let low = GraphicsSettings::for_tier(DeviceTier::MobileLow);
        assert_eq!((low.msaa, low.reflections), (1, false));
        assert_eq!(render_scale_hint(DeviceTier::MobileHigh, 2796 * 1290), 0.75);
        assert!(physical_memory() > 1 << 30);
        if !cfg!(target_os = "ios") {
            assert_eq!(
                recommended("Apple M1", physical_memory(), 1).0,
                GraphicsSettings::default()
            );
        }
    }
}
