//! The sheds and fences of the depots beside the lines and the trains at rest
//! there.
pub mod car;
pub mod fence;
pub mod hall;

use super::derailment::Embankment;
use super::geometry::Batch;
use super::land::{Cell, Surface};
use super::seoul_land::SeoulLand;
use super::wayside::cross_section;
use crate::geom::{Geometry, Matrix4, Vector3, v3};
use crate::material::{Mat, Material, Surfaces, mat};
use crate::model::{Draw, Instance, Range};
use car::{DETAILS, Detail, Kind, Livery, car, glow};
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

pub const STABLED: Mat = mat("Stabled trains");
pub fn stabled_material(kit: &Surfaces) {
    let paint = Material { vertex_colors: true, roughness: 0.42, metalness: 0.18, ..Material::standard() };
    kit.set("Stabled trains", paint);
}

/// One train: the ends of its cars in world coordinates.
struct Set {
    code: &'static str,
    ends: Vec<[f64; 2]>,
    /// Share of the day's peak at which it stays in, 0 to 1.
    rank: f64,
}
// Tracks: OpenStreetMap (ODbL), the parts between points that lie clear of
// their neighbours. The number of cars keeps to the capacity of the depot
// and to the sets that belong there. Which set stands on which track is an
// estimate.
static SETS: LazyLock<Vec<Set>> = LazyLock::new(|| {
    let rows = include_str!("trains.txt").lines().enumerate();
    rows.map(|(i, row)| {
        let mut parts = row.split(' ');
        let code = parts.next().unwrap();
        let n: Vec<f64> = parts.map(|p| p.parse().unwrap()).collect();
        // Golden ratio: neighbours in the list leave at different times.
        // A star marks a train that only spends the night, a plus a spare
        // one that always waits there.
        let rank = match code.as_bytes()[code.len() - 1] {
            b'*' => 0.9,
            b'+' => 0.,
            _ => (i as f64 * 0.618_033_988_75).fract(),
        };
        let code = code.trim_end_matches(['*', '+']);
        Set { code, ends: n.chunks_exact(2).map(|p| [p[0], p[1]]).collect(), rank }
    })
    .collect()
});

/// Share of the sets that stand in the depot at a minute of the day. An
/// estimate after the course of the timetable: all but a few at night, few
/// in the two rush hours.
pub fn share(minute: f64) -> f64 {
    const DAY: [[f64; 2]; 10] = [
        [0., 0.85], [60., 1.], [290., 1.], [420., 0.4], [560., 0.4], [660., 0.62], [960., 0.62], [1080., 0.4], [1180., 0.45], [1440., 0.85],
    ];
    let minute = minute.rem_euclid(1440.);
    let i = DAY.iter().rposition(|p| p[0] <= minute).unwrap().min(DAY.len() - 2);
    let ([a, u], [b, v]) = (DAY[i], DAY[i + 1]);
    u + (v - u) * (minute - a) / (b - a)
}

/// The next sets to leave in the early morning have their lamps on.
fn lit(rank: f64, minute: f64) -> bool {
    (265. ..400.).contains(&minute) && rank > share(minute) - 0.15
}

/// Shared by every depot for as long as the program runs.
fn shape(code: &'static str, kind: Kind, detail: Detail) -> Arc<Geometry> {
    type Shapes = HashMap<(&'static str, Kind, Detail), Arc<Geometry>>;
    static SHAPES: LazyLock<Mutex<Shapes>> = LazyLock::new(Mutex::default);
    // The Korail sets on Lines 3 and 4 look like the others.
    let code = if code.ends_with('R') { &code[..2] } else { code };
    SHAPES.lock().unwrap().entry((code, kind, detail)).or_insert_with(|| Arc::new(car(&Livery::of(code), kind, detail))).clone()
}

/// Of the lamps behind the windows.
const LIGHT: [f32; 3] = [0.86, 0.84, 0.74];
const SIZE: f64 = 250.;
/// Cars this close to each other change their detail together.
const GROUP: f64 = 125.;
/// Metres from the middle of a group to the next detail.
const REACH: [f64; 2] = [170., 480.];

/// Where the line passes a point: metres along it, if it is close enough for
/// the slope of its embankment to reach there.
fn beside(land: &SeoulLand, p: Vector3) -> Option<f64> {
    if land.envelope.adjacent(p.x, p.z).distance > 33. {
        return None;
    }
    let c = &land.course;
    let away = |d: &f64| {
        let q = c.frame(*d);
        (q.x - p.x).hypot(q.z - p.z)
    };
    let near = (-9..=(c.length / 20.) as i32 + 9).map(|i| f64::from(i) * 20.).min_by(|a, b| away(a).total_cmp(&away(b)))?;
    Some(cross_section(c, p.x, p.z, near).0)
}

/// The rails under the ends of every car. None where the track is not drawn,
/// or where the land or the embankment of the line rises over it.
fn standing(land: &SeoulLand, set: &Set) -> Option<Vec<Vector3>> {
    let rails: Vec<_> = set.ends.iter().map(|&[x, z]| land.siding_level(x, z).map(|y| v3(x, y, z))).collect::<Option<_>>()?;
    let line = rails.iter().find_map(|p| beside(land, *p));
    let c = &land.course;
    let clear = rails.windows(2).all(|p| {
        (0..=4).all(|k| {
            let at = *p[0].clone().lerp(p[1], k as f64 / 4.);
            // Over the whole width, down to the sleepers: a slope may bury
            // one rail and leave the other.
            let [dx, dz] = [p[1].x - p[0].x, p[1].z - p[0].z];
            let [dx, dz] = [dx / dx.hypot(dz), dz / dx.hypot(dz)];
            let bank = line.map(|d| cross_section(c, at.x, at.z, d).0).filter(|d| !c.tunnel(*d)).map(|d| Embankment::new(c, d));
            [-1.3, 0., 1.3].iter().all(|q| {
                let (x, z) = (at.x - dz * q, at.z + dx * q);
                let slope = bank.as_ref().map_or(f64::NEG_INFINITY, |b| b.top(x, at.y, z));
                land.surface.ground(x, z).max(slope) <= at.y - 0.2
            })
        })
    });
    clear.then_some(rails)
}

/// The trains of a 250 m cell, `minute` of the day in Seoul.
pub fn stabled(b: &Batch, land: &SeoulLand, (i, j): Cell, minute: f64) {
    let cell = |[x, z]: [f64; 2]| ((x / SIZE).floor() as i32, (z / SIZE).floor() as i32);
    let share = share(minute);
    let mut groups: BTreeMap<((i32, i32), &'static str, u8), Vec<Instance>> = BTreeMap::new();
    let mut lamps: BTreeMap<((i32, i32), &'static str, u8, bool), Vec<Instance>> = BTreeMap::new();
    for set in SETS.iter().filter(|s| s.rank < share) {
        let middles = set.ends.windows(2).map(|p| [(p[0][0] + p[1][0]) / 2., (p[0][1] + p[1][1]) / 2.]);
        if !middles.clone().any(|p| cell(p) == (i, j)) {
            continue;
        }
        let Some(rails) = standing(land, set) else { continue };
        let last = set.ends.len() - 2;
        for (n, at) in middles.enumerate().filter(|(_, p)| cell(*p) == (i, j)) {
            let kind = match n {
                0 if last == 0 => Kind::Single,
                0 => Kind::Cab,
                n if n == last => Kind::Cab,
                n if n % 3 == 1 => Kind::Motor,
                _ => Kind::Coach,
            };
            // The first car leads backwards along the list.
            let (tail, head) = if n == 0 { (rails[1], rails[0]) } else { (rails[n], rails[n + 1]) };
            let part = ((at[0] / GROUP).floor() as i32, (at[1] / GROUP).floor() as i32);
            let place = placed(tail, head);
            if lit(set.rank, minute) {
                let lamp = Instance { color: LIGHT, ..place.clone() };
                lamps.entry((part, set.code, kind as u8, n == 0)).or_default().push(lamp);
            }
            groups.entry((part, set.code, kind as u8)).or_default().push(place);
        }
    }
    const KINDS: [Kind; 4] = [Kind::Cab, Kind::Single, Kind::Coach, Kind::Motor];
    let middle = |(u, v): (i32, i32), i: &Instance| v3((u as f64 + 0.5) * GROUP, i.columns[3][1] as f64, (v as f64 + 0.5) * GROUP);
    for ((part, code, kind, lead), instances) in lamps {
        let center = middle(part, &instances[0]);
        let windows = glow(&Livery::of(code), KINDS[kind as usize], lead);
        b.push_within(Draw::instanced(&windows.into(), Mat::LAMP, instances), Range { center, near: 0., far: 900., hysteresis: 0. });
    }
    for ((part, code, kind), instances) in groups {
        let kind = KINDS[kind as usize];
        let center = middle(part, &instances[0]);
        for (n, detail) in DETAILS.into_iter().enumerate() {
            let mut draw = Draw::instanced(&shape(code, kind, detail), STABLED, instances.clone());
            draw.receive_shadow = true;
            draw.cast_shadow = detail != Detail::Far;
            let near = if n == 0 { 0. } else { REACH[n - 1] };
            let far = REACH.get(n).copied().unwrap_or(1e6);
            b.push_within(draw, Range { center, near, far, hysteresis: 0. });
        }
    }
}
/// A car between two points of the rails.
fn placed(tail: Vector3, head: Vector3) -> Instance {
    let mut dir = *head.clone().sub(tail);
    dir.normalize();
    let mut right = v3(dir.z, 0., -dir.x);
    right.normalize();
    let up = *v3(0., 0., 0.).cross_vectors(dir, right);
    let mut m = *Matrix4::new().make_basis(right, up, dir);
    let mid = *tail.clone().lerp(head, 0.5);
    m.set_position(mid.x, mid.y, mid.z);
    Instance::new(&m, [1.; 3])
}

#[cfg(test)]
mod tests {
    use super::*;

    type Depot = (f64, f64, usize, &'static [(&'static str, usize)]);
    // Middle, capacity and fleet.
    const DEPOTS: [Depot; 27] = [
        (6616., 732., 404, &[("K2", 38), ("K1S", 6)]), // 군자
        (-6360., -9386., 370, &[("K3", 20), ("K3R", 16)]), // 지축
        (11735., 9455., 330, &[("K3", 29)]), // 수서
        (-14949., -2465., 280, &[("K5", 40)]), // 방화
        (17333., 657., 256, &[("K5", 40)]), // 고덕
        (11461., -5107., 256, &[("K6", 39)]), // 신내
        (6695., -15173., 216, &[("K7", 35), ("K6", 2)]), // 도봉
        (-11876., 9688., 344, &[("K7", 38)]), // 천왕
        (12638., 16253., 108, &[("K8", 29)]), // 모란
        (-9915., 6096., 460, &[("K2", 42)]), // 신정
        (-8782., 8175., 520, &[("K1", 74)]), // 구로
        (7992., -4744., 190, &[("K1", 27)]), // 이문
        (6391., 41099., 160, &[("K1", 23)]), // 병점
        (-16951., -30097., 270, &[("Kc", 49)]), // 문산
        (54453., 9328., 110, &[("Kc", 21)]), // 용문
        (11402., 27662., 200, &[("Kd", 48)]), // 분당
        (21234., -9165., 90, &[("Kf", 16)]), // 평내
        (-21019., 21563., 330, &[("K4R", 30), ("Kd", 13), ("Ki", 17)]), // 시흥
        (-20777., -310., 190, &[("Ka", 34)]), // 귤현
        (5483., 29073., 84, &[("Kg", 20)]), // 광교
        (-16462., -1354., 100, &[("K9", 24)]), // 개화
        (-48407., 15138., 130, &[("Ke", 31)]), // 용유
        (-19379., 14490., 62, &[("Kb", 43)]), // 운연
        (-31978., -8120., 40, &[("Km", 29)]), // 김포한강
        (16335., 35843., 30, &[("Kk", 30)]), // 용인 삼가
        (7520., -6180., 30, &[("K1", 3)]),                             // 광운대역의 유치선
        (6035., -1387., 8, &[("Kc", 1)]),                              // 청량리역의 유치선
    ];

    fn home(s: &Set) -> usize {
        let away = |d: &Depot| (s.ends[0][0] - d.0).hypot(s.ends[0][1] - d.1);
        let near = (0..DEPOTS.len()).min_by(|a, b| away(&DEPOTS[*a]).total_cmp(&away(&DEPOTS[*b])));
        near.filter(|n| away(&DEPOTS[*n]) < 1300.).unwrap()
    }

    /// Capacity in cars, and sets that belong there. For depots of Korail
    /// and private operators the capacity is an estimate from the fleet.
    #[test]
    fn depots_hold_no_more_than_they_can() {
        for (n, (.., cars, fleets)) in DEPOTS.iter().enumerate() {
            let here: Vec<_> = SETS.iter().filter(|s| home(s) == n).collect();
            let total: usize = here.iter().map(|s| s.ends.len() - 1).sum();
            assert!(total > 0 && total <= *cars, "{n}: {total} cars");
            assert!(here.iter().all(|s| fleets.iter().any(|f| f.0 == s.code)), "{n}: a stranger");
            for (code, own) in *fleets {
                assert!(here.iter().filter(|s| s.code == *code).count() <= *own, "{n}: {code}");
            }
        }
    }
    /// Sets of every depot that stay away on the real ground of its line:
    /// where the track is not drawn, and where the land lies over the rails.
    /// The most that were counted; fewer is better.
    const AWAY: [[usize; 2]; DEPOTS.len()] = [
        [0, 3], [0, 1], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0],
        [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [8, 0], [4, 4], [0, 3], [0, 0],
        [0, 0], [0, 2], [4, 0], [0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0],
    ];
    #[test]
    fn few_sets_stay_away_from_the_real_ground() {
        use crate::scene::clearance::Clearance;
        use crate::scene::seoul_land::LandData;
        use crate::seoul::network::{Database, departure};
        let data = LandData::load().unwrap();
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut away = [[0; 2]; DEPOTS.len()];
        for (n, (.., fleets)) in DEPOTS.iter().enumerate() {
            let (plan, tracks) = departure(&db, &fleets[0].0[..2], 0, 1., None, None);
            let c = Arc::new(crate::course::Course::new(&plan.line, plan.dir, &tracks));
            let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
            for set in SETS.iter().filter(|s| home(s) == n) {
                if set.ends.iter().any(|&[x, z]| land.siding_level(x, z).is_none()) {
                    away[n][0] += 1;
                } else if standing(&land, set).is_none() {
                    away[n][1] += 1;
                }
            }
        }
        let more: Vec<_> = (0..DEPOTS.len()).filter(|&n| (0..2).any(|k| away[n][k] > AWAY[n][k])).map(|n| (n, away[n])).collect();
        assert!(more.is_empty(), "more sets stay away than before: {more:?} of {away:?}");
    }
    /// 광교 너머의 본선이 넘어가는 자리에서 구내 선로와 높이가 같고, 이어받는 토막이 숨지 않는다.
    #[test]
    fn the_mains_of_gwanggyo_run_on_into_the_depot() {
        use crate::scene::clearance::Clearance;
        use crate::scene::seoul_land::LandData;
        use crate::seoul::map::terminal_yards::handover;
        use crate::seoul::network::{Database, departure};
        let data = LandData::load().unwrap();
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "Kg", 0, 1., None, None);
        let c = Arc::new(crate::course::Course::new(&plan.line, plan.dir, &tracks));
        let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
        // 넘겨받는 두 토막의 가운데.
        for ([x, z], [_, rail, _]) in [[5632.4, 29147.3], [5636.85, 29143.]].into_iter().zip(handover(&c).unwrap()) {
            let level = land.siding_level(x, z);
            println!("{x} {z}: 본선 {rail:.2} m, 구내 {level:.2?}");
            assert!(level.is_some_and(|y| (y - rail).abs() < 0.3), "{x} {z}: {rail} {level:?}");
        }
    }
    /// 양촌 너머의 본선도 그렇다. 기지의 편성은 모두 제 유치선에 선다. 하나는 승강장 앞의 본선 위에 적혀 있어 늘 빠졌다.
    #[test]
    fn the_mains_of_yangchon_run_on_into_the_depot() {
        use crate::scene::clearance::Clearance;
        use crate::scene::seoul_land::LandData;
        use crate::seoul::map::terminal_yards::handover;
        use crate::seoul::network::{Database, departure};
        let data = LandData::load().unwrap();
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&db, "Km", 0, 1., None, None);
        let c = Arc::new(crate::course::Course::new(&plan.line, plan.dir, &tracks));
        let land = SeoulLand::new(&c, &data, &Arc::new(Clearance::new(&c)));
        // 넘겨받는 두 토막의 가운데.
        for ([x, z], [_, rail, _]) in [[-32021.2, -8247.2], [-32024.6, -8240.7]].into_iter().zip(handover(&c).unwrap()) {
            let level = land.siding_level(x, z);
            println!("{x} {z}: 본선 {rail:.2} m, 구내 {level:.2?}");
            assert!(level.is_some_and(|y| (y - rail).abs() < 0.3), "{x} {z}: {rail} {level:?}");
        }
        let away: Vec<_> = SETS.iter().filter(|s| s.code == "Km" && standing(&land, s).is_none()).map(|s| s.ends[0]).collect();
        assert!(away.is_empty(), "{away:?}");
    }
    #[test]
    fn cars_keep_their_pitch_and_stay_clear_of_each_other() {
        let cars: Vec<_> = SETS
            .iter()
            .enumerate()
            .flat_map(|(n, s)| {
                let pitch = Livery::of(s.code).train.length;
                assert_eq!(s.ends.len() - 1, Livery::of(s.code).train.count as usize, "{}", s.code);
                s.ends.windows(2).map(move |p| {
                    let length = (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
                    assert!((length - pitch).abs() < 0.3, "{} {n}: {length}", s.code);
                    (n, p[0], p[1])
                })
            })
            .collect();
        for (k, (n, a, b)) in cars.iter().enumerate() {
            for (m, c, d) in &cars[k + 1..] {
                // Sampled every metre along both bodies.
                let at = |p: &[f64; 2], q: &[f64; 2], t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                if n == m || (a[0] - c[0]).hypot(a[1] - c[1]) > 45. {
                    continue;
                }
                for s in 0..=20 {
                    for t in 0..=20 {
                        let (p, q) = (at(a, b, s as f64 / 20.), at(c, d, t as f64 / 20.));
                        let gap = (p[0] - q[0]).hypot(p[1] - q[1]);
                        assert!(gap > 3.3, "sets {n} and {m} are {gap:.2} m apart at {p:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn more_trains_rest_at_night() {
        assert_eq!(share(120.), 1.);
        assert!(share(480.) < share(780.) && share(780.) < share(1439.));
        let out = |m: f64| SETS.iter().filter(|s| s.rank < share(m) && lit(s.rank, m)).count();
        assert!(out(120.) == 0 && out(720.) == 0 && out(310.) > 20 && out(310.) < SETS.len() / 4);
        assert!((share(1439.99) - share(0.)).abs() < 1e-3);
        for m in 0..1440 {
            assert!((0. ..=1.).contains(&share(m as f64)));
        }
    }
}
