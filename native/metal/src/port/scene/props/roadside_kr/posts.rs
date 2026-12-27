//! 신호 기둥을 도로가 정한 자리에 세운다. 가로로 긴 차량 신호는 팔 아래에 매달고(부천종합운동장, 군자의 사진), 보행
//! 신호는 세로 두 칸에 남은 시간을 더한다(남동인더스파크의 사진). 켜진 불은 road_crossing.rs가 맡는다.
use super::super::{Batch, Vector3, add_detail, js, v3};
use super::pavement::{self, Pavement};
use super::signal::{self, PEDESTRIAN_HEIGHT, Signal, VEHICLE_HEIGHT, WALK_OFFSET};
use crate::js::PI;
use crate::scene::street_signals::{SignalSite, countdown, signal_layout};

/// 보도의 윗면. 도로면에서 잰다.
const WALK: f64 = 0.135;
/// 버튼 함의 앞면과 기둥 사이, 그 높이.
const BUTTON: [f64; 2] = [0.241, 1.08];

/// 25 m와 80 m에서 세부가 바뀌고 그보다 멀면 `street_signals::fixtures`의 모양이 보인다.
pub(crate) fn signals(b: &Batch, c: &SignalSite) {
    let layout = signal_layout(c);
    if layout.is_empty() {
        return;
    }
    let yaw = js::atan2(c.dx, c.dz);
    add_detail(b, v3(c.x, c.y, c.z), "Street signals", |b, lod| {
        for a in &layout {
            let sign = a.sign;
            let point = |q: f64, h: f64| -> Vector3 { v3(c.x + c.dx * a.s - c.dz * q, c.y + c.grade * a.s + h, c.z + c.dz * a.s + c.dx * q) };
            // 차를 보는 쪽과 길을 건너는 사람을 보는 쪽.
            let (cars, people) = (if sign > 0. { yaw + PI } else { yaw }, yaw + sign * PI / 2.);
            let raised = if a.q.abs() > c.width * 0.5 { WALK } else { 0. };
            let tall = !a.heads.is_empty();
            signal::draw(b, point(a.q, raised), cars, lod, if tall { Signal::Mast } else { Signal::WalkMast });
            if let Some(last) = a.heads.last() {
                let kind = if a.arrow { Signal::HungFour } else { Signal::HungThree };
                let tip = last - sign * if a.arrow { 1.04 } else { 0.82 };
                signal::arm(b, point(a.q, 0.), cars, lod, kind, sign * (tip - a.q));
                for q in &a.heads {
                    signal::draw(b, point(*q, VEHICLE_HEIGHT), cars, lod, kind);
                }
            }
            if c.is_junction() {
                continue;
            }
            let kind = if countdown(c) { Signal::WalkTimer } else { Signal::Walk };
            signal::draw(b, point(a.q - sign * WALK_OFFSET, PEDESTRIAN_HEIGHT), people, lod, kind);
            pavement::draw(b, point(a.q - sign * BUTTON[0], BUTTON[1]), people, lod, Pavement::AudibleButton);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_features::Control;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_signals::fixtures;
    use std::collections::HashSet;

    /// 어느 거리에서도 한 벌만 보이고, 두 방향의 등이 저마다 오는 차를 본다.
    #[test]
    fn one_set_of_signals_shows_at_every_distance() {
        let mut site = SignalSite {
            x: 90000.,
            y: 3.,
            z: 90000.,
            dx: 0.6,
            dz: 0.8,
            width: 14.,
            second_axis: false.into(),
            forward: 2.,
            back: 2.,
            divided: false,
            grade: 0.,
            control: Some(Control::Signal),
            turns: 0.,
            posts: [None; 2],
        };
        site.stand(true, &[0.62], |_, _, _| true);
        let b = batch();
        fixtures(&b, &mut HashSet::new(), &site);
        let model = b.finish();
        let mut bands: Vec<[f64; 2]> = model.draws.iter().map(|d| d.range.map_or([0., 0.], |r| [r.near, r.far])).collect();
        bands.sort_by(|a, b| a[0].total_cmp(&b[0]));
        bands.dedup();
        assert_eq!(bands, [[0., 25.], [25., 80.], [80., f64::INFINITY]]);
        // 빨강은 오는 차에서 보아 왼쪽 끝이다. 켜지는 자리와 꺼진 등이 겹친다.
        for a in signal_layout(&site) {
            let yaw = js::atan2(site.dx, site.dz) + if a.sign > 0. { PI } else { 0. };
            let face = Signal::HungThree.faces()[0].center;
            let (s, k) = js::sin_cos(yaw);
            let made = [face[0] * k + face[2] * s, face[2] * k - face[0] * s];
            let (d, q) = (-a.sign * 0.176, -a.sign * crate::scene::street_signals::LENS_PITCH);
            let lit = [site.dx * d - site.dz * q, site.dz * d + site.dx * q];
            assert!((made[0] - lit[0]).hypot(made[1] - lit[1]) < 1e-6, "{made:?} {lit:?}");
        }
    }
}
