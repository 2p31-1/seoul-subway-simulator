//! src/train/crew-window.ts
use super::doorway::side_light;
use super::dx_front::DESK_X;
use super::fleet::TrainSpec;
use super::light_fronts::desk;
use super::photo::{has_photo_model, kl, km};
use crate::js;
use crate::geom::Vector3;

pub fn korean_eye(f: &TrainSpec) -> Vector3 {
    let code = &*f.code;
    if matches!(code, "Kj" | "Kk" | "Kn") {
        return Vector3::new(0., f.floor + 1.394, -f.length / 2. + 1.31);
    }
    if code == "Ke" {
        return Vector3::new(-0.316, f.floor + 1.373, -f.length / 2. + 1.735);
    }
    let x = if let Some(x) = desk(code) {
        x
    } else if code == "K7" {
        0.08
    } else if code == "Kg" {
        DESK_X
    } else {
        f.width * 0.129 * if code == "K9" { 1. } else { -1. }
    };
    // In a short cab the seat stands closer to the desk, and so does whoever sits in it.
    // Otherwise the back of the seat would come into view.
    let z = js::min(1.819 - f.length / 2., crew_limits(f).cab_back - 0.13);
    Vector3::new(x, f.floor + 1.39, z)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrewLimits {
    pub front: f64,
    pub cab_back: f64,
}
/// In coach coordinates, +z runs towards the rear. Keep the station target
/// tied to the modelled cutout, including the first passenger door pocket.
pub fn crew_limits(f: &TrainSpec) -> CrewLimits {
    let nose = -f.length / 2.;
    CrewLimits {
        front: nose + 0.48,
        cab_back: js::min(f.doors[0] - f.door_width / 2. - 0.135, nose + if &*f.code == "K4" { 1.91 } else { 2.21 }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrewWindow {
    pub size: f64,
    pub dc: f64,
    pub left: f64,
    pub right: f64,
    pub fixed_width: f64,
    pub single: bool,
    pub z: f64,
    pub y: f64,
}
/// The web's default second argument is `crewLimits(f)`.
pub fn crew_window(f: &TrainSpec, limits: CrewLimits) -> CrewWindow {
    let CrewLimits { front, cab_back } = limits;
    let code = &*f.code;
    let korail = code == "K1";
    let express = code == "KeX";
    let size = if korail { 0.646 } else { js::min(0.704, (cab_back - front) * 0.55) };
    let dc = if korail { front + 0.84 } else { cab_back - size / 2. - 0.09 };
    let glazing = if express { 0.39 } else { size - 0.187 };
    let left = dc - glazing / 2.;
    let right = if has_photo_model(code) {
        js::min(dc + glazing / 2., f.doors[0] - f.door_width + 0.08)
    } else {
        dc + glazing / 2.
    };
    let fixed_width = if express || korail { 0. } else { js::max(0.07, dc - size / 2. - front - 0.08) };
    let single = matches!(code, "Kb" | "Kl" | "Km" | "Kp");
    // Prefer the wider fixed window on cars with a narrow crew door. The
    // Line 5 quarter light has a separate external surround (woojin.ts).
    let fixed = fixed_width > right - left;
    let z = if code == "Kl" {
        front + kl::POST + kl::LIGHT / 2.
    } else if code == "Km" {
        front + km::FRONT_LIGHT[0] + km::FRONT_LIGHT[1] / 2.
    } else if single {
        (front + cab_back) / 2.
    } else if code == "K5" {
        front + 0.29
    } else if fixed {
        (front + dc - size / 2.) / 2.
    } else {
        (left + right) / 2.
    };
    let y = f.floor + if let Some([level, _]) = side_light(code) { level } else if single { 1.277 } else if fixed { 1.302 } else { 1.238 };
    CrewWindow { size, dc, left, right, fixed_width, single, z, y }
}
