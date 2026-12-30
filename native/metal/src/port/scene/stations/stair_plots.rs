//! Ground taken up by the covered stairs of Line 1 that are drawn with their
//! station (hwaseo_stairs.rs, nokcheon_south.rs): no tree stands in it and the
//! slope beside the track ends before it.
use crate::js;
use crate::material::WEB_LOOK;
use crate::scene::subway_entrances::{Entry, entrances};
use std::sync::LazyLock;

/// The two ends of the outer wall and the depth behind it.
pub(super) struct Plot {
    pub left: [f64; 2],
    pub right: [f64; 2],
    pub deep: f64,
}
/// Room kept free before the mouths.
const MOUTH: f64 = 3.;
const PLOTS: [&Plot; 4] = [&super::hwaseo_stairs::PLOT, &super::nokcheon_south::WEST, &super::nokcheon_south::EAST, &super::wolgye_exit::PLOT];

// 외대앞 2번은 독립 계단과 달리 출구 자료에 있다. 길과 수목은 이미 그 자리를 비킨다.
static HUFS: LazyLock<Option<&Entry>> = LazyLock::new(|| entrances().find(|e| e.node == "3404991225"));

/// 선로 쪽에서 문으로 내려오는 자갈 비탈만 뒤 포장 끝에서 접는다.
fn hufs_room(e: &Entry, [x, z]: [f64; 2], ahead: [f64; 2]) -> f64 {
    // 가장 긴 아랫비탈도 25 m다. 다른 역에서는 출구 좌표로 바꾸지 않는다.
    if (x - e.x).abs().max((z - e.z).abs()) > 25. + e.width {
        return f64::INFINITY;
    }
    let (s, c) = js::sin_cos(e.yaw);
    let local = |x: f64, z: f64| (x * c - z * s, x * s + z * c);
    let (u, v) = local(x - e.x, z - e.z);
    let (du, dv) = local(ahead[0] - x, ahead[1] - z);
    let front = -e.length / 2.;
    if v <= front || dv >= 0. {
        return f64::INFINITY;
    }
    let back = e.length / 2. + e.apron[3];
    let mut start = js::max(0., (back - v) / dv);
    let mut end = (front - v) / dv;
    // 비스듬한 둑도 문 폭을 다 비우고, 표본 사이에 잇는 면까지 피하도록
    // 양옆에 계단 근처의 표본 간격 한 칸(rail_ground::Streets::step)을 더한다.
    let half = e.width / 2. + 0.7;
    if du.abs() < 1e-9 {
        if u.abs() > half {
            return f64::INFINITY;
        }
    } else {
        let (a, b) = ((-half - u) / du, (half - u) / du);
        start = start.max(a.min(b));
        end = end.min(a.max(b));
    }
    if start <= end { start } else { f64::INFINITY }
}

impl Plot {
    /// Distance from the plot with its mouths, 0 inside.
    fn gap(&self, x: f64, z: f64) -> f64 {
        let ([px, pz], [qx, qz]) = (self.left, self.right);
        let n = js::hypot(&[qx - px, qz - pz]);
        let (dx, dz) = ((qx - px) / n, (qz - pz) / n);
        let (u, w) = (x - (px + qx) / 2., z - (pz + qz) / 2.);
        let (along, out) = (u * dx + w * dz, w * dx - u * dz);
        // The wall faces the side with `out` above 0.
        let beside = js::max(0., js::abs(out + self.deep / 2.) - self.deep / 2.);
        js::hypot(&[js::max(0., js::abs(along) - n / 2. - MOUTH), beside])
    }
}
/// Whether something of this radius stands in the stairs or before their mouths.
pub fn at_stairs(x: f64, z: f64, radius: f64) -> bool {
    !WEB_LOOK && PLOTS.iter().any(|p| p.gap(x, z) < radius)
}
/// Whether any of the stairs are within `reach`.
pub fn stairs_near(x: f64, z: f64, reach: f64) -> bool {
    at_stairs(x, z, reach) || !WEB_LOOK && HUFS.is_some_and(|e| js::hypot(&[x - e.x, z - e.z]) < reach + e.width)
}
/// 접힌 비탈을 따로 받칠 담이 있어야 하는 계단의 옆인가. 다른 역의 계단에는 제 벽이 있다.
pub fn needs_wall(x: f64, z: f64) -> bool {
    !WEB_LOOK && super::wolgye_exit::PLOT.gap(x, z) < 5.
}
/// How far a slope may go from its upper edge towards `ahead`, a point 1 m
/// further down. The stairs behind it do not matter.
pub fn slope_room([x, z]: [f64; 2], ahead: [f64; 2]) -> f64 {
    /// Between the slope and the wall.
    const GAP: f64 = 0.1;
    if WEB_LOOK {
        return f64::INFINITY;
    }
    let room = HUFS.map_or(f64::INFINITY, |e| js::max(0., hufs_room(e, [x, z], ahead) - GAP));
    PLOTS.iter().filter(|p| p.gap(ahead[0], ahead[1]) < p.gap(x, z)).map(|p| js::max(0., p.gap(x, z) - GAP)).fold(room, js::min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bank_stops_behind_hufs_exit_two() {
        if WEB_LOOK {
            return;
        }
        let e = HUFS.expect("외대앞 2번");
        assert_eq!((e.station, e.exit, e.width, e.length), ("외대앞", "2", 3.6, 1.9));
        let (s, c) = js::sin_cos(e.yaw);
        let at = |u: f64, v: f64| [e.x + c * u + s * v, e.z - s * u + c * v];
        let back = e.length / 2. + e.apron[3];
        let edge = back + 2.;
        assert!(stairs_near(e.x, e.z, 1.));
        assert!(!at_stairs(e.x, e.z, 1.));
        // 출구 중앙·양 끝과 그 옆 표본. 비탈의 발끝까지 문 뒤에 남아
        // 발에서 머리까지의 높이 전부가 비어야 한다. 반대편은 접지 않는다.
        for u in [-2.4, -1.8, 0., 1.8, 2.4] {
            let top = at(u, edge);
            let room = slope_room(top, at(u, edge - 1.));
            assert!((room - 1.9).abs() < 1e-6 && edge - room > back);
            assert!(slope_room(top, at(u, edge + 1.)) > 25.);
        }
        // 3:4로 비스듬히 문 뒤 모서리에 닿는 쪽과, 옆을 지나가는 쪽.
        let top = at(3.3, edge);
        assert!((slope_room(top, at(2.7, edge - 0.8)) - 2.4).abs() < 1e-6);
        for u in [-2.6, 2.6] {
            assert!(slope_room(at(u, edge), at(u, edge - 1.)) > 25.);
        }
    }

    #[test]
    fn slopes_end_before_the_stairs_and_only_on_their_side() {
        if WEB_LOOK {
            return;
        }
        for plot in PLOTS {
            let ([px, pz], [qx, qz]) = (plot.left, plot.right);
            let n = js::hypot(&[qx - px, qz - pz]);
            let (dx, dz) = ((qx - px) / n, (qz - pz) / n);
            // `out` metres before the middle of the outer wall.
            let at = |out: f64| [(px + qx) / 2. - dz * out, (pz + qz) / 2. + dx * out];
            let inside = at(-plot.deep / 2.);
            assert!(at_stairs(inside[0], inside[1], 0.1));
            // Two metres behind the inner wall, where the track is.
            let edge = -plot.deep - 2.;
            assert!((slope_room(at(edge), at(edge + 1.)) - 1.9).abs() < 1e-6);
            assert!(slope_room(at(edge), at(edge - 1.)) > 10.);
        }
        assert!(!at_stairs(0., 0., 5.));
    }
}
