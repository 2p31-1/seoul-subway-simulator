//! 가게가 여닫는 때. 해의 높이가 아니라 업종의 영업시간을 따른다.
//!
//! 닫힌 가게는 셔터와 차양, 간판 틀이 달라 도시의 칸에 구워진다. 그래서 하루를 몇 구간으로 나누고 구간이 바뀔 때만
//! 칸을 다시 짓는다. 구간의 경계가 낮, 저녁, 밤이 바뀌는 때와 가까우면 그때로 옮겨 칸을 한 번만 짓는다.
//! 시각만으로 정해져, 같은 시각의 거리는 앞에 무엇을 보았든 같다.
use super::materials::{LightMode, lighting_mode};
use super::shop_map::ShopKind;
use crate::js;
use crate::material::WEB_LOOK;

/// 하루의 구간. `EDGES`를 몇 개 지났는지다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Trade(u8);

const DAY: f64 = 1440.;
/// 이때(분)부터 새 하루로 센다. 새벽 두 시는 앞날의 26시다.
const DAWN: f64 = 240.;
/// 구간의 경계(분). 서로 `NEAR`의 두 배 넘게 떨어져 있다.
const EDGES: [f64; 7] = [480., 600., 1170., 1260., 1350., 1440., 1560.];
/// 구간마다 가게를 가늠하는 때(분). 낮은 모든 업종이 여는 13시다.
const JUDGED: [f64; 7] = [1620., 540., 780., 1215., 1305., 1395., 1500.];
/// 경계의 앞뒤 이만큼(분) 안에서 빛이 바뀌면 그때를 경계로 삼는다.
const NEAR: f64 = 44.;

/// 지금의 구간. 빛을 직접 고르면 시각이 없으므로 없다. `time`은 `lighting_mode`에 주는 것과 같아야 함께 바뀐다.
pub fn trade(choice: Option<LightMode>, time: f64) -> Option<Trade> {
    if WEB_LOOK || choice.is_some() {
        return None;
    }
    let local = time / 60000. + 540.;
    let midnight = js::floor((local - DAWN) / DAY) * DAY;
    let minute = local - midnight;
    let light = |minute: f64| lighting_mode(None, (midnight + minute - 540.) * 60000.);
    let passed = |edge: f64| {
        if js::abs(minute - edge) < NEAR {
            let after = light(edge + NEAR);
            if light(edge - NEAR) != after {
                return lighting_mode(None, time) == after;
            }
        }
        minute >= edge
    };
    // 마지막 경계 뒤의 새벽은 첫 경계 앞의 아침과 같은 구간이다.
    Some(Trade((EDGES.iter().filter(|edge| passed(**edge)).count() % EDGES.len()) as u8))
}

/// 여는 때와 닫는 때, 가게마다 그 앞뒤로 벌어지는 폭(분). 한국의 흔한 영업시간의 추정이고 조사한 값이 아니다.
/// 24시간 편의점은 `storefronts`가 따로 그리고 늘 열려 있다.
fn hours(kind: ShopKind) -> [f64; 3] {
    let [open, close, spread] = match kind {
        ShopKind::Cafe => [8., 22.5, 1.],
        ShopKind::Bakery => [8., 21.5, 1.],
        ShopKind::Restaurant => [10., 23., 1.5],
        ShopKind::Fastfood => [9.5, 23., 1.],
        // 저녁에 여는 집이 많지만 낮의 거리는 모두 연 모습으로 둔다.
        ShopKind::Bar => [11., 26., 1.],
        ShopKind::Market => [8.5, 22.5, 1.],
        ShopKind::Pharmacy => [9., 20.5, 1.],
        ShopKind::Clinic => [9., 19., 0.5],
        // 창구는 16시에 닫지만 현금 기계가 있는 앞쪽은 밤까지 연다.
        ShopKind::Bank => [8., 22., 1.],
        ShopKind::Beauty => [10., 20.5, 1.],
        ShopKind::Fashion => [10.5, 21.5, 1.],
        ShopKind::Estate => [9.5, 19.5, 1.],
        ShopKind::Laundry => [8.5, 20.5, 1.],
        ShopKind::Retail => [10., 21., 1.],
        ShopKind::Service => [9.5, 21., 1.],
    };
    [open * 60., close * 60., spread * 60.]
}
/// 씨앗으로 뽑은 -1에서 1.
fn sway(seed: f64, salt: u32) -> f64 {
    let n = (seed as u32 ^ salt.wrapping_mul(0x9e37_79b1)).wrapping_mul(0x85eb_ca6b);
    f64::from((n ^ (n >> 13)).wrapping_mul(0xc2b2_ae35) >> 16) / 32768. - 1.
}
/// 영업시간이 아니어서 닫혔는지. 쉬는 날은 여기서 세지 않는다.
pub fn after_hours(kind: ShopKind, seed: f64, now: Trade) -> bool {
    let [open, close, spread] = hours(kind);
    let at = JUDGED[usize::from(now.0)];
    at < open + spread * sway(seed, 1) || at >= close + spread * sway(seed, 2)
}

#[cfg(test)]
pub(super) mod testing {
    use super::*;

    pub const KINDS: [ShopKind; 15] = [
        ShopKind::Cafe, ShopKind::Bakery, ShopKind::Restaurant, ShopKind::Fastfood, ShopKind::Bar, ShopKind::Market, ShopKind::Pharmacy,
        ShopKind::Clinic, ShopKind::Bank, ShopKind::Beauty, ShopKind::Fashion, ShopKind::Estate, ShopKind::Laundry, ShopKind::Retail,
        ShopKind::Service,
    ];
    /// 2026년 6월 15일과 12월 15일 0시(한국 표준시)의 밀리초.
    pub const JUNE: f64 = 1781449200000.;
    pub const DECEMBER: f64 = 1797260400000.;
    pub fn at(day: f64, hour: f64) -> Trade {
        trade(None, day + hour * 3600e3).unwrap()
    }
}
#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    fn share(kind: ShopKind, now: Trade) -> f64 {
        (0..2000).filter(|i| after_hours(kind, f64::from(i * 7919), now)).count() as f64 / 2000.
    }

    #[test]
    fn everything_is_open_at_noon_and_shut_before_dawn() {
        if WEB_LOOK {
            return;
        }
        for day in [JUNE, DECEMBER] {
            for kind in KINDS {
                for hour in [12., 14., 16.] {
                    assert_eq!(share(kind, at(day, hour)), 0., "{kind:?} {hour}");
                }
                assert_eq!(share(kind, at(day, 4.8)), 1., "{kind:?}");
            }
        }
        assert_eq!(trade(Some(LightMode::Night), JUNE), None);
    }

    /// 겨울의 이른 어둠이 가게를 닫지 않고, 부동산과 약국이 먼저, 술집이 끝에 닫는다.
    #[test]
    fn shops_close_by_the_clock() {
        if WEB_LOOK {
            return;
        }
        for kind in KINDS {
            assert_eq!(share(kind, at(DECEMBER, 17.7)), 0., "{kind:?}");
        }
        let ten = |kind| share(kind, at(DECEMBER, 22.));
        assert!(ten(ShopKind::Estate) == 1. && ten(ShopKind::Pharmacy) == 1.);
        assert!((0.02..0.2).contains(&ten(ShopKind::Restaurant)) && (0.05..0.25).contains(&ten(ShopKind::Cafe)));
        assert_eq!(share(ShopKind::Bar, at(DECEMBER, 23.5)), 0.);
        // 밤이 깊을수록 늘기만 한다.
        for kind in KINDS {
            let list = [18., 20., 22., 23., 24.5, 27.].map(|hour| share(kind, at(JUNE, hour)));
            assert!(list.windows(2).all(|w| w[0] <= w[1]), "{kind:?} {list:?}");
        }
    }

    /// 한 해 내내 하루에 일곱 번 바뀌고, 빛이 바뀌는 때와 겹치거나 40분 넘게 떨어져 있다.
    #[test]
    fn tiles_are_not_built_twice_in_one_evening() {
        if WEB_LOOK {
            return;
        }
        for day in (0..365).step_by(5) {
            let time = |minute: i32| JUNE + (f64::from(day) * DAY + f64::from(minute)) * 60000.;
            let (mut trades, mut lights) = (vec![], vec![]);
            for minute in 241..=1680 {
                let [a, b] = [minute - 1, minute].map(time);
                if trade(None, a) != trade(None, b) {
                    trades.push(minute);
                }
                if lighting_mode(None, a) != lighting_mode(None, b) {
                    lights.push(minute);
                }
            }
            assert_eq!((trades.len(), lights.len()), (EDGES.len(), 4), "{day}: {trades:?} {lights:?}");
            assert!(trades.windows(2).all(|w| w[1] - w[0] > 40), "{day}: {trades:?}");
            for t in &trades {
                assert!(lights.iter().all(|l| l == t || (l - t).abs() > 40), "{day}: {trades:?} {lights:?}");
            }
            let builds = trades.len() + lights.iter().filter(|l| !trades.contains(l)).count();
            assert!(builds <= 11, "{day}: {builds}");
        }
    }
}
