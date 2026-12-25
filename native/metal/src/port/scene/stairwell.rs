//! src/scene/stairwell.ts
//!
//! The terrain, the pavement and the road all pass under a street entrance, so
//! no hole is cut for the stairs. One flat panel fills the mouth instead. Its
//! shader follows the line of sight on into the stairwell below the street:
//! steps, side walls, the lintel at the end of the opening, the ceiling behind
//! it and the landing. The shader is the one of the web, in programs.json.
use crate::material::{Mat, Material, Program, Surfaces, mat};

pub const STAIRWELL: Mat = mat("Stairwell");
pub const ESCALATOR_WELL: Mat = mat("Escalator well");

/// Side walls read from photographs by eye. Others have the pale stone that
/// most entrances of the line have.
pub fn well_tint(station: &str, wall: &str) -> u32 {
    match station {
        "백석" => 0x74c0ca,
        "마두" => 0x98a268,
        "불광" => 0xb8a28c,
        "안국" => 0x8d7f70,
        "종로3가" => 0x95503c,
        "경복궁" => 0x85827a,
        "잠원" => 0xcfc3a0,
        "양재" => 0xc6b999,
        "수서" => 0xb0a594,
        "일원" => 0x9ea4aa,
        "경찰병원" => 0xc6beb7,
        "신사" => 0xb6b1a8,
        _ if wall == "granite" => 0xb3ada2,
        _ => 0xc2bdb1,
    }
}
pub fn stairwell_materials(kit: &Surfaces) {
    // The last one made: another thread may be between the two.
    if kit.has(ESCALATOR_WELL) {
        return;
    }
    for name in ["Stairwell", "Escalator well"] {
        kit.set(name, Material { roughness: 0.82, ..Material::standard() }.with_program(Program(name), vec![]));
    }
}
