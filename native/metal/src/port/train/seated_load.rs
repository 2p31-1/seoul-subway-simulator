//! src/train/seated-load.ts
use super::saloon_profile::{SeatKind, seat_kind_of};
use crate::js;
use crate::scene::geometry::random;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// `{code, number}` of a train.
#[derive(Clone, Copy, Debug)]
pub struct Stock<'a> {
    pub code: &'a str,
    pub number: &'a str,
}

// Game estimates, not measured ridership. Interpolate the hourly profile
// in service time, including services that run after 24:00.
const HOURLY: [f64; 24] = [
    0.15, 0.09, 0.07, 0.07, 0.10, 0.20, 0.38, 0.66, 0.84, 0.65, 0.47, 0.43,
    0.51, 0.48, 0.46, 0.49, 0.56, 0.70, 0.84, 0.75, 0.61, 0.51, 0.39, 0.26,
];
const CENTRES: &str = "서울역 시청 종각 종로3가 종로5가 광화문 을지로입구 을지로3가 을지로4가 명동 충무로 동대문 동대문역사문화공원 \
용산 여의도 여의나루 영등포 영등포구청 당산 신도림 구로 구로디지털단지 가산디지털단지 신촌 홍대입구 합정 공덕 디지털미디어시티 \
왕십리 성수 건대입구 잠실 잠실새내 강남 역삼 선릉 삼성 삼성중앙 신논현 교대 고속터미널 사당 양재 수서 판교 수원 부평";
const OUTER: &str = "연천 전곡 청산 소요산 도봉산 장암 신창 봉명 배방 온양온천 용문 지평 원덕 양평 대성리 청평 가평 강촌 백양리 굴봉산 김유정";
/// The web's defaults are `name = ''`, `transfer_count = 0`.
pub fn seat_density(hour: f64, name: &str, transfer_count: f64) -> f64 {
    let h = ((hour % 24.) + 24.) % 24.;
    let i = h.floor();
    let base = HOURLY[i as usize] + (HOURLY[(i as usize + 1) % 24] - HOURLY[i as usize]) * (h - i);
    let listed = |list: &str| list.split(' ').any(|n| n == name);
    let area = if listed(CENTRES) { 0.16 } else if listed(OUTER) { -0.16 } else { 0. };
    let interchange = js::min(3., js::max(0., transfer_count)) * 0.057;
    // A late-night connection should increase demand less than a peak transfer.
    js::min(0.98, base + (area + interchange) * js::min(1., base * 1.7))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Person {
    pub style: f64,
    pub height: f64,
}
pub struct Layout {
    rank: Vec<f64>,
    people: Vec<Person>,
    capacity: f64,
}
type Key = (u64, u64, u64, Option<(String, String)>, bool);
static LAYOUTS: LazyLock<Mutex<HashMap<Key, Arc<Layout>>>> = LazyLock::new(Default::default);

// Rank seats once per car. Start a new bank at either usable end. With
// every bank started, pick the place furthest from its nearest neighbour.
// Stable random tie breaks keep a rider in place when the load increases.
fn layout(car: f64, count: f64, banks: f64, spec: Option<Stock>, priority: bool) -> Arc<Layout> {
    let key = (
        car.to_bits(), count.to_bits(), banks.to_bits(),
        spec.map(|s| (s.code.to_string(), s.number.to_string())), priority,
    );
    if let Some(old) = LAYOUTS.lock().unwrap().get(&key).cloned() {
        return old;
    }
    let rng = random(341. + car * 169. + if priority { 5719. } else { 0. });
    let places = count as usize;
    // `bank < banks` also runs for a last, broken bank.
    let rows = banks.ceil() as usize;
    let total = rows * places;
    let mut people = Vec::with_capacity(total);
    let mut rank = vec![f64::INFINITY; total];
    let mut distance = vec![-1.; total];
    let mut tie = Vec::with_capacity(total);
    let per_side = banks / 2.;
    let mut capacity = 0.;
    for bank in 0..rows {
        let side = if (bank as f64) < per_side { -1. } else { 1. };
        // seatKind uses only centre / fore / aft, as on the actual bench.
        let mid = (bank as f64 % per_side - (per_side - 1.) / 2.) * 5.;
        let start = bank * places;
        let mut usable: Option<(usize, usize)> = None;
        for k in 0..places {
            let index = start + k;
            let style = (8. * rng.next()).floor();
            people.push(Person { style, height: 0.977 + rng.next() * 0.055 });
            tie.push(rng.next());
            let wanted = if priority { SeatKind::Priority } else { SeatKind::Regular };
            if spec.is_some_and(|s| seat_kind_of(s.code, s.number, side, mid, k as f64, false) != wanted) {
                continue;
            }
            usable = Some((usable.map_or(index, |u| u.0), index));
            distance[index] = count;
            capacity += 1.;
        }
        if let Some((first, last)) = usable {
            distance[first] = count + 1.;
            distance[last] = count + 1.;
        }
    }
    for order in 0..capacity as usize {
        let mut chosen = None;
        let mut best = -1.;
        for i in 0..total {
            let score = distance[i] + tie[i];
            if distance[i] > 0. && score > best {
                best = score;
                chosen = Some(i)
            }
        }
        // There is always a free place while `order` is below the capacity.
        let chosen = chosen.unwrap();
        rank[chosen] = order as f64;
        let start = chosen - chosen % places;
        for i in start..start + places {
            distance[i] = js::min(distance[i], chosen.abs_diff(i) as f64)
        }
    }
    let result = Arc::new(Layout { rank, people, capacity });
    LAYOUTS.lock().unwrap().insert(key, result.clone());
    result
}

fn load(car: f64, density: f64, capacity: f64) -> f64 {
    let d = js::max(0., js::min(1., density));
    // A consistent bias per coach, tapering at both empty and full load.
    let bias = js::sin((car + 1.) * 2.39) * 0.115;
    js::round(capacity * (d + bias * 4. * d * (1. - d)))
}

/// The web returns a closure; `next(available)` is one call of it.
pub struct SeatPlan {
    plan: Arc<Layout>,
    riders: f64,
    i: usize,
}
impl SeatPlan {
    fn new(car: f64, density: f64, plan: Arc<Layout>) -> Self {
        Self { riders: load(car, density, plan.capacity), plan, i: 0 }
    }
    /// The web's default is `available = true`.
    pub fn next(&mut self, available: bool) -> Option<Person> {
        let seat = self.i;
        self.i += 1;
        // Past the last place the web compares `undefined` and returns nothing.
        (available && self.plan.rank.get(seat).is_some_and(|r| *r < self.riders)).then(|| self.plan.people[seat])
    }
}

/// Iterate in side, door interval, then increasing local z order. Clipping
/// or hiding one seat must not move the other riders, or alter the LCD.
/// The web's defaults are `count = 7`, `banks = 6`.
pub fn seat_plan(car: f64, density: f64, count: f64, banks: f64, spec: Option<Stock>) -> SeatPlan {
    SeatPlan::new(car, density, layout(car, count, banks, spec, false))
}

/// Without a stock profile the entire short bank is protected. On mixed
/// long banks only the designated places contribute to priority capacity.
/// The web's defaults are `count = 3`, `banks = 4`.
pub fn priority_plan(car: f64, density: f64, count: f64, banks: f64, spec: Option<Stock>) -> SeatPlan {
    SeatPlan::new(car, density * 0.53, layout(car, count, banks, spec, true))
}

/// `count` is `seats % 7 == 0 ? 7 : 6` by default.
pub fn occupied_seats(car: f64, density: f64, seats: f64, spec: Option<Stock>, count: Option<f64>) -> f64 {
    let count = count.unwrap_or(if seats % 7. == 0. { 7. } else { 6. });
    let capacity = if spec.is_some() { layout(car, count, seats / count, spec, false).capacity } else { seats };
    load(car, density, capacity)
}

/// Use the same denominator and cutoffs for the station and coach displays.
/// Reserved places and priority banks are outside the regular seating plan.
pub fn seat_tier(car: f64, density: f64, count: f64, banks: f64, spec: Stock) -> f64 {
    let capacity = layout(car, count, banks, Some(spec), false).capacity;
    let riders = load(car, density, capacity);
    if riders > capacity * 0.75 { 2. } else if riders > capacity * 0.5 { 1. } else { 0. }
}
