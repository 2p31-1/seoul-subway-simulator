//! src/train/photo/index.ts. Exteriors drawn from photographs of one set each.
pub mod k2;
pub mod k3;
pub mod k4;
pub mod k6;
pub mod k7;
pub mod k8;
pub mod k9;
pub mod ka;
pub mod kb;
pub mod kc;
pub mod kd;
pub mod ke_x;
pub mod kf;
pub mod kg;
pub mod kh;
pub mod ki;
pub mod kl;
pub mod km;
pub mod ko;
pub mod kp;
mod pilot;
use super::{
    fleet::TrainSpec,
    geometry::{ALLOY, CoachMesh, Finish, PAINT},
    shell::CarSpace,
};

/// Everything the outside of a cab is painted or made of. `CoachMesh::line_inside`
/// puts a lining behind these, so a coat of its own has to be added here.
pub const COATS: [Finish; 9] =
    [PAINT, ALLOY, k3::FASCIA, k3::STAINLESS, k7::FINISH, k9::SATIN, k9::LACQUER, kc::SILVER, kd::BRUSHED];

macro_rules! models {
    ($($code:literal $name:ident),+ $(,)?) => {
        pub fn has_photo_model(code: &str) -> bool {
            matches!(code, $($code)|+)
        }
        /// False when the set has no model here.
        pub fn photo_face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) -> bool {
            match &*f.code {
                $($code => $name::face(m, f, g, rear),)+
                _ => return false,
            }
            true
        }
        /// `cab` is false by default.
        pub fn photo_stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, cab: bool) -> bool {
            match &*f.code {
                $($code => $name::stripe(m, f, x, z0, z1, cab),)+
                _ => return false,
            }
            true
        }
    };
}
models! {
    "K2" k2,
    "K3" k3,
    "K4" k4,
    "K6" k6,
    "K7" k7,
    "K8" k8,
    "K9" k9,
    "Ka" ka,
    "Kb" kb,
    "Kc" kc,
    "Kd" kd,
    "KeX" ke_x,
    "Kf" kf,
    "Kg" kg,
    "Kh" kh,
    "Ki" ki,
    "Kl" kl,
    "Km" km,
    "Ko" ko,
    "Kp" kp,
}
