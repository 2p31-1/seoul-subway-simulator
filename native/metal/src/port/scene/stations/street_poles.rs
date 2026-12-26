//! 앞마당이 없는 역의 이름 기둥. 도심은 고가 옆 보도의 차도 쪽(38009), 양평은 1번 출구 앞 회전 교차로
//! 곁(37932)에 선다. 문에서 차도 쪽으로 나가다가 차도 바로 앞에 세운다. 문에서의 거리는 어림이다.
use super::pole_sign::pole_print;
use crate::course::Platform;
use crate::geom::v3;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, WHITE};
use crate::scene::verge::verge_land;

struct Pole {
    code: &'static str,
    /// The door and the way somebody walks in through it (house_doors_korail.rs).
    door: [f64; 3],
    /// Metres to the right of somebody who faces the door.
    right: f64,
    /// Whether the faces look along the street, and not across it.
    along: bool,
}
const POLES: [Pole; 2] = [
    Pole { code: "K127", door: [21631.69, -1501.18, 2.7986], right: 35., along: true },
    Pole { code: "K135", door: [45369.25, 8130.09, 2.117], right: 0., along: false },
];
/// From the middle of the pole to the kerb.
const KERB: f64 = 1.6;

pub fn street_poles(b: &Batch, st: &Platform) {
    let c = &b.course;
    if WEB_LOOK || !c.line.code.starts_with("Kc") {
        return;
    }
    let Some(pole) = POLES.iter().find(|p| p.code == st.stop.code) else { return };
    let Some(land) = verge_land(c) else { return };
    let (Some(ground), Some(street)) = (land.ground.as_ref(), land.street.as_ref()) else { return };
    let [x, z, yaw] = pole.door;
    let out = [-js::sin(yaw), -js::cos(yaw)];
    // Somebody who faces the door looks against `out`.
    let right = [out[1], -out[0]];
    let at = |k: f64| [x + right[0] * pole.right + out[0] * k, z + right[1] * pole.right + out[1] * k];
    let on = |k: f64| {
        let [x, z] = at(k);
        street(x, z)
    };
    // No kerb, no pole: it never stands on the road or in the house.
    let Some(kerb) = js::through(3., 34., 0.4).find(|&k| on(k)).filter(|&k| k - KERB > 2.) else { return };
    let [x, z] = at(kerb - KERB);
    let n = if pole.along { right } else { out };
    let yaw = js::atan2(n[0], n[1]);
    let y = ground(x, z);
    let block = |up: f64, w: f64, h: f64, l: f64, color: u32| b.block(Mat::PAINT, x, y + up, z, w, h, l, color, yaw);
    // The foot is a dark panel as wide as the blue one (38009).
    block(0.55, 1.3, 1.9, 0.36, 0x55585a);
    block(3.72, 1.3, 4.5, 0.36, 0x22509a);
    let key = pole_print(b, &st.stop);
    for s in [-1., 1.] {
        let [p, q] = [n[0] * s, n[1] * s];
        // The right hand of somebody who reads it.
        let spot = |u: f64, up: f64| v3(x + p * 0.19 + q * u, y + up, z + q * 0.19 - p * u);
        let (w, low, high) = (0.63, 1.5, 5.94);
        b.quad_uv(key, [(spot(-w, low), [0., 0.]), (spot(w, low), [1., 0.]), (spot(w, high), [1., 1.]), (spot(-w, high), [0., 1.])], WHITE);
    }
}
