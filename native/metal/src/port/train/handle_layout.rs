//! src/train/handle-layout.ts
use crate::js;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleLayout {
    Single,
    Twin,
}

/// Use the two-digit formation, independent of whether the 0 or 9 cab leads.
/// 311x01–82 https://zetawiki.com/wiki/한국철도공사_311000호대·312000호대_전동차
/// 321x01–14 https://seore.org/w/한국철도공사%20321000호대%20전동차
/// 351 1–4차 https://d.namu.moe/w/한국철도공사%20351000호대%20전동차/차호별%20상세설명
pub fn handle_layout(code: &str, vehicle: Option<&str>) -> HandleLayout {
    use HandleLayout::*;
    let line = code.get(..2).unwrap_or(code);
    // Kd defaults to the historical 351017. Other selectable defaults have a
    // combined controller (or a virtual one in the driverless front lounge).
    let number = match vehicle {
        Some(v) if !v.is_empty() => v,
        _ if line == "Kd" => "351017",
        _ => "",
    };
    if line == "K1" && (number == "5111" || number == "5011") {
        return Twin;
    }
    let digits = number.as_bytes();
    if digits.len() != 6 || !digits.iter().all(u8::is_ascii_digit) || !matches!(digits[3], b'0' | b'9') {
        return Single;
    }
    let set: u32 = number[4..].parse().unwrap();
    let last = match (line, &number[..3]) {
        ("K1", "311") => 82,
        ("Kc", "321") => 14,
        ("Kd", "351") => 28,
        _ => 0,
    };
    if set > 0 && set <= last { Twin } else { Single }
}

/// Metres in the local desk frame, relative to the driver's centreline.
#[derive(Clone, Copy, Debug)]
pub struct Pivot {
    pub x: f64,
    pub z: f64,
    pub height: f64,
}
pub const POWER_PIVOT: Pivot = Pivot { x: -0.315, z: 0.893, height: 0.839 };
pub const BRAKE_PIVOT: Pivot = Pivot { x: 0.244, z: 0.856, height: 0.793 };

/// Signed radians. Forward is -Z, so +X pitch draws a vertical grip towards
/// the driver. Both rotary arms start at +X and sweep about -Y instead.
/// Scale their travel to the simulator's five power / eight service steps.
pub fn handle_angle(layout: HandleLayout, notch: f64, brake: bool) -> f64 {
    let n = js::max(-9., js::min(5., notch));
    if layout == HandleLayout::Single {
        return n * 0.069;
    }
    if brake { 0.37 + js::min(0., n) * 0.194 } else { 0.28 - js::max(0., n) * 0.248 }
}
