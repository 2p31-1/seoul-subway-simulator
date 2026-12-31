//! Intercity trains that share the road of the player, on the Jungang,
//! Gyeongchun and Gyeonggang lines. They keep to their timetable as long as
//! the way is free, stop behind other trains and pass them where they have a
//! road of their own or a local waits in the loop. docs/driving-signals.md
//!
//! 서울 급행이 달리는 경부 본선에서도 같은 틀을 쓴다. 거기서는 완행이 옆의 다른 선로에 있으므로 급행끼리만 견주고, 두 선로가
//! 모이는 자리(시흥연결선의 합류, 수원 북쪽의 건넘선, 영등포의 북쪽)에서는 먼저 진로를 잡은 쪽이 먼저 간다.
//!
//! 서로 기다리다 모두 서는 일은 없다. 열차는 셋만 기다린다. 같은 선로의 바로 앞 열차, 합류점의 진로를 가진 열차, 제 역의 출발
//! 시각이다. 진로는 합류점까지 같은 선로에 앞차가 없고 설 역도 남지 않은 열차만 잡으므로, 가진 열차는 합류점 너머의 열차만 기다린다.
//! 이제 설 수 없는 급행도 진로를 가진 것으로 치되, 같은 선로에서 뒤에 있으면 치지 않는다. 그래서 누구를 기다리든 그 열차는 더 앞에
//! 있거나 먼저 합류점을 지나며, 맨 앞의 열차는 아무도 기다리지 않는다.
use super::signals::Shown;
use crate::course::Course;
use crate::lines::clamp;
use crate::scene::intercity::{Roads, gwangmyeong, rides_the_mains};
use crate::scene::intercity_ends;
use crate::scene::turnout::turnout_end;
use crate::seoul::intercity_schedule::{IntercityClock, IntercityKind, IntercityMotion, Path, ROWS, clock_of, intercity_paths, position_on_day};
use crate::seoul::service::Service;
use std::sync::Arc;

const STEP: f64 = 10.;
/// Free track behind and before a train that comes in from the other lines.
const ROOM: [f64; 2] = [900., 200.];
/// How far beyond the beginning of the road one may still come in, and how
/// far beyond it the timetable may have it by then.
const GATE: f64 = 1500.;
const LATE: f64 = 8000.;
/// A local waits this long for one that is on its way.
const EXPECT: f64 = 240.;
/// One that stands at a platform of its own goes first when it leaves within this time.
const GOES: f64 = 20.;
/// The road allows 150 km/h where the subway trains reach 110.
const FASTER: f64 = 150. / 110.;

/// 합류점까지 이만큼 남으면 진로를 잡고, 못 잡으면 합류점 앞에 이만큼 남기고 선다. 추정.
const SIGHT: f64 = 1500.;
const BEFORE: f64 = 20.;
/// 이보다 짧게 끊긴 곳은 합류가 아니라 표의 이음매다.
const SEAM: f64 = 100.;
/// 운행 중간에 놓을 때 급행과 이보다 가까우면 급행의 뒤로 옮긴다. 추정.
const CLOSE: f64 = 50.;
/// 열차는 1초에 한 번 들어온다. 구간의 처음에서 그동안 가는 거리까지는 시각표의 자리에 보인다.
const ENTRY: f64 = 45.;

/// 앞 끝이 `front`에 있고 빠르기가 `v`인 열차가 `stop` 앞에 편하게 설 수 없는가.
pub(super) fn too_late(front: f64, v: f64, stop: f64) -> bool {
    front + v * v / 1.1 + 3. * v > stop
}

/// What does not change during a trip.
#[derive(Debug)]
struct Plan {
    /// By their place in `intercity_paths`. Only those of this direction.
    paths: Vec<(usize, Path)>,
    /// From where to where each of them is on this road.
    reach: Vec<(f64, f64)>,
    /// Which of the two ways below each takes. The second is that of the Jungang trains that leave the
    /// mains for a platform at Cheongnyangni, where the others stay on them. Elsewhere both are the same.
    way: Vec<usize>,
    /// Where the shared road ends.
    to: f64,
    /// Whether the road is that of the player, every `STEP` metres from 0 on.
    shared: [Vec<bool>; 2],
    /// From where to where they have a road of their own, with the stop of
    /// the player's trains between.
    loops: [Vec<[f64; 3]>; 2],
    /// The same where the platforms are on the mains and a train that waits
    /// goes into the loop.
    refuges: Vec<[f64; 3]>,
    /// The stops where every one of them has a platform road of its own.
    own: [Vec<f64>; 2],
    /// 서울 급행이 달리는 경부 본선인가. 완행은 옆 선로에 있다.
    mains: bool,
    /// 그 본선에서 다른 선로가 급행의 선로에 모이는 자리. 다른 노선에서는 비어 있다.
    merges: [Vec<f64>; 2],
    /// 그 본선에서 시흥연결선의 열차도 달리는 구간. 두 갈래의 간선열차는 여기서 한 선로에 있다. 상행의 처음은 연결선의 합류점이다.
    joined: Option<[f64; 2]>,
    /// 각 간선열차가 용산 정차선으로 비켜 있는 구간. 끝은 다시 본선을 쓰는 첫 자리다.
    /// 광명 경유와는 무관하므로 기존 두 갈래의 본선과 합류점은 그대로 둔다.
    berth: Vec<Option<[f64; 2]>>,
    /// The end of the course. A road of their own that reaches it does not join again.
    last: f64,
    /// The day, or without a timetable the clock at the start.
    day: Option<f64>,
    wall: Option<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Guest {
    path: usize,
    half: f64,
    at: f64,
    was: f64,
    v: f64,
    a: f64,
    /// The call it makes next, and when it leaves if it stands there.
    call: usize,
    leave: Option<f64>,
    /// Held there by a test or an incident until this time.
    held: f64,
    /// The refuge where it goes past the player's train at a stand.
    beside: Option<usize>,
    /// The middle of the next train on its road.
    next: f64,
    /// Up to where the signals let it go.
    to: f64,
    /// 진로를 잡은 합류점. 앞 끝이 지날 때까지 남는다.
    claim: Option<f64>,
}
/// Where a train is: its middle, half its length and whether it stands at or
/// before its stop.
#[derive(Clone, Copy, Debug)]
pub(super) struct Body {
    pub at: f64,
    pub half: f64,
}
#[derive(Clone, Debug)]
pub(super) struct Guests {
    plan: Arc<Plan>,
    on: Vec<Guest>,
    done: Vec<usize>,
    now: f64,
    /// The first trains have come in, wherever they are.
    begun: bool,
}

impl Guests {
    /// None where intercity trains have roads of their own.
    pub fn new(c: &Course, service: Option<&Service>, wall: f64) -> Option<Self> {
        let express = rides_the_mains(c);
        if express && service.is_none() {
            return None;
        }
        let roads = Roads::new(c);
        let mut paths: Vec<(usize, Path)> =
            intercity_paths(c, &ROWS, gwangmyeong(c)).into_iter().enumerate().filter(|(_, p)| p.forward > 0.).collect();
        if express {
            // 이어 달리는 두 번호는 한 열차다. 앞의 번호만 남긴다.
            let mut kept: Vec<(usize, Path)> = vec![];
            for (index, mut path) in paths {
                kept.iter().filter(|k| k.1.calls == path.calls).for_each(|k| path.days.0 &= !k.1.days.0);
                if path.days.0 != 0 {
                    kept.push((index, path));
                }
            }
            paths = kept;
        }
        let reach: Vec<(f64, f64)> = paths.iter().map(|(_, p)| roads.corridor(c, p)).collect::<Option<_>>()?;
        let from = reach.iter().map(|r| r.0).min_by(f64::total_cmp)?;
        let to = reach.iter().map(|r| r.1).max_by(f64::total_cmp)?;
        // Those to Chuncheon run on the whole of it, and so do those that call at Dongtan.
        let whole = |p: &&(usize, Path)| p.1.kind == IntercityKind::Cheongchun || roads.calls_at_dongtan(&p.1);
        let first = paths.iter().find(whole).or(paths.first())?;
        // 경부 본선에서는 시흥연결선으로 드나드는 열차가 둘째다.
        let way: Vec<usize> = paths.iter().map(|(_, p)| usize::from(if express { p.via_gm } else { roads.loops(c, p) })).collect();
        let of = |k: usize| paths.iter().zip(&way).filter(move |(_, w)| **w == k).map(|(p, _)| p);
        // Those to Chuncheon leave the Jungang Line at Jungnang. The trains that begin at Cheongnyangni
        // have the rest of it.
        let rest = of(0).find(|p| &*c.line.code == "Kc" && p.1.kind != IntercityKind::Cheongchun);
        let along = |samples: &[&(usize, Path)]| -> Vec<bool> {
            let reach: Vec<_> = samples.iter().filter_map(|p| Some((&p.1, roads.corridor(c, &p.1)?))).collect();
            let at = |d: f64| reach.iter().any(|(p, (a, z))| d >= *a && d <= *z && roads.on_own_road(c, p, d));
            (0..=(c.length / STEP) as usize).map(|i| at(i as f64 * STEP)).collect()
        };
        // 경부 본선에서는 용산에서 끝나는 열차처럼 일찍 떠나는 것 말고 가장 멀리 함께 달리는 것으로 잰다.
        let long = |p: &&(usize, Path)| roads.corridor(c, &p.1).map_or(0., |(a, z)| z - a);
        let farthest = |k: usize| of(k).max_by(|p, q| long(p).total_cmp(&long(q)));
        let shared = if express {
            [0, 1].map(|k| along(&farthest(k).into_iter().collect::<Vec<_>>()))
        } else {
            let mains = along(&[Some(first), rest].into_iter().flatten().collect::<Vec<_>>());
            let beside = of(1).next().map_or_else(|| mains.clone(), |p| along(&[p]));
            [mains, beside]
        };
        // 구간의 처음은 합류가 아니다.
        let start = |k: usize| farthest(k).and_then(|p| roads.corridor(c, &p.1)).map_or(0., |r| r.0);
        let merges = [0, 1].map(|k: usize| {
            let (mut merges, mut apart) = (vec![], 0.);
            for (i, s) in shared[k].iter().enumerate().filter(|_| express) {
                if *s && apart >= SEAM && i as f64 * STEP > start(k) + SEAM {
                    merges.push(i as f64 * STEP);
                }
                apart = if *s { 0. } else { apart + STEP };
            }
            merges
        });
        let place = |i: usize| i as f64 * STEP;
        let ends = shared[1].iter().position(|s| *s).zip(shared[1].iter().rposition(|s| *s));
        let joined = ends.filter(|_| express).map(|(a, z)| [place(a), place(z)]);
        // 서울 급행과 같은 방향으로 용산을 거쳐 가는 열차만 센다. 시발·종착 구내는 신호 담당 구간 밖이다.
        // 승강장마다 같은 10 m 간격으로 한 번만 재고, 용산을 품은 연속된 구간만 쓴다.
        let mut berth = vec![None; paths.len()];
        if express && let Some(st) = c.stations.iter().find(|s| s.stop.code == "135") {
            let center = (st.d / STEP).round() as usize;
            let mut measured = std::collections::HashMap::new();
            for (i, (_, path)) in paths.iter().enumerate() {
                let (a, z) = reach[i];
                let Some(number) = path.berth.filter(|_| a < st.d && st.d < z) else { continue };
                berth[i] = *measured.entry(number).or_insert_with(|| {
                    let clear = |j: &usize| roads.at_berth(c, path, place(*j));
                    let from = (0..=center).rev().take_while(clear).last()?;
                    let to = (center..shared[0].len()).take_while(clear).last()? + 1;
                    (place(to - from) >= SEAM).then_some([place(from), place(to)])
                });
            }
        }
        let loops = shared.each_ref().map(|shared| {
            let mut loops: Vec<[f64; 3]> = vec![];
            for (i, s) in shared.iter().enumerate().filter(|_| !express) {
                let d = i as f64 * STEP;
                if d < from || d > to || *s {
                    continue;
                }
                match loops.last_mut().filter(|l| d - l[1] < STEP * 1.5) {
                    Some(l) => l[1] = d,
                    None => loops.push([d, d, 0.]),
                }
            }
            for l in &mut loops {
                l[2] = c.nearest((l[0] + l[1]) / 2.).d;
            }
            loops
        });
        let own = |code: &str| intercity_ends::own_road(code) || c.line.code == "KoS" && code == "X111";
        let own: Vec<f64> = c.stations.iter().filter(|s| c.line.shared && own(&s.stop.code)).map(|s| s.d).collect();
        let cheongnyangni = c.stations.iter().filter(|s| &*c.line.code == "Kc" && s.stop.code == "K117").map(|s| s.d);
        let own = [own.clone(), own.into_iter().chain(cheongnyangni).collect()];
        let refuges = c.stations.iter().filter(|s| !express && s.siding.as_deref() == Some("inner") && s.d > from && s.d < to && !own[0].contains(&s.d));
        let refuges = refuges.map(|s| [turnout_end(c, s, -1.), turnout_end(c, s, 1.), s.d]).collect();
        let plan = Plan { paths, reach, way, to, shared, loops, refuges, own, mains: express, merges, joined, berth, last: c.length, day: service.and_then(|s| s.day), wall: service.is_none().then_some(wall) };
        Some(Self { plan: Arc::new(plan), on: vec![], done: vec![], now: 0., begun: false })
    }
    fn clock(&self, time: f64) -> IntercityClock {
        clock_of(self.plan.wall.is_none().then_some(self.plan.day), time + self.plan.wall.unwrap_or(0.))
    }
    fn shared(&self, path: usize, d: f64) -> bool {
        let way = self.plan.way[path];
        d >= 0. && self.plan.shared[way].get((d / STEP).round() as usize) == Some(&true)
            && !self.plan.berth[path].is_some_and(|[a, z]| a <= d && d < z)
    }
    /// The first place from `from` to `to` where both roads are one.
    fn first(&self, path: usize, from: f64, to: f64) -> Option<f64> {
        if from > to {
            return None;
        }
        // 앞 끝이 합류점을 넘을 때부터 바로 그 지점을 막는다. 꼬리가 아직 분기 전이면 본선에 남는다.
        let mut from = from;
        if let Some([a, z]) = self.plan.berth[path] && a <= from && from < z {
            if to < z {
                return None;
            }
            from = z;
        }
        let count = ((to - from) / STEP).ceil() as usize;
        (0..=count).map(|i| (from + i as f64 * STEP).min(to)).find(|d| self.shared(path, *d))
    }
    /// The same for a train that may be on the side road.
    fn meets(&self, g: &Guest, from: f64, to: f64) -> Option<f64> {
        let Some([a, z, _]) = g.beside.map(|i| self.plan.refuges[i]) else { return self.first(g.path, from, to) };
        self.first(g.path, from, to.min(a)).or_else(|| self.first(g.path, from.max(z), to))
    }
    /// 차체 전부가 용산 정차선에 들어가야 본선이 빈다.
    fn at_berth(&self, path: usize, at: f64, half: f64) -> bool {
        self.plan.berth[path].is_some_and(|[a, z]| at - half >= a && at + half < z)
    }
    /// 도중에 시작해 나란히 놓는 경우도 주행 중과 같은 진로로 견준다.
    fn separate_at_yongsan(&self, path: usize, at: f64, half: f64, o: &Guest) -> Option<bool> {
        (self.at_berth(path, at, half) || self.at_berth(o.path, o.at, o.half))
            .then(|| self.plan.berth[path].is_some() != self.plan.berth[o.path].is_some())
    }
    /// 완행이 옆의 다른 선로를 달리는 경부 본선인가.
    pub fn mains(&self) -> bool {
        self.plan.mains
    }
    /// 이 열차 앞의 합류점.
    fn merge(&self, g: &Guest) -> Option<f64> {
        let front = g.at + g.half;
        let next = self.plan.merges[self.plan.way[g.path]].iter().copied().find(|m| *m > front);
        match self.plan.berth[g.path] {
            Some([_, join]) if join > front && next.is_none_or(|m| join < m) => Some(join),
            _ => next,
        }
    }
    /// 앞의 간선열차 `o`의 꼬리를 `g`의 선로에서 본 자리. 다른 선로에 있으면 None이다.
    fn tail(&self, g: &Guest, o: &Guest) -> Option<f64> {
        let (mut rear, mut front) = (o.at - o.half, o.at + o.half);
        if self.plan.mains && self.plan.way[o.path] != self.plan.way[g.path] {
            let [a, z] = self.plan.joined?;
            rear = rear.max(g.at - g.half).max(a);
            front = front.min(z);
        }
        // 한쪽만 용산에 서면 정차선에 있는 동안은 나란히 간다. 둘 다 서면 같은 진로로 보아 앞차를 기다린다.
        if let Some([a, z]) = self.plan.berth[g.path].xor(self.plan.berth[o.path]) && a <= rear && rear < z {
            rear = z;
        }
        (rear <= front).then_some(rear)
    }
    /// 다른 갈래에서 오는 간선열차와 만나는 합류점.
    fn joint(&self, g: &Guest, o: &Guest, m: f64) -> bool {
        self.plan.way[o.path] != self.plan.way[g.path] && self.plan.joined.is_some_and(|j| j[0] == m)
            || self.plan.berth[g.path].xor(self.plan.berth[o.path]).is_some_and(|[_, z]| z == m)
    }
    /// 이 열차가 진로를 잡은 앞의 합류점. 먼저 닿는 쪽이 아니라 먼저 잡은 쪽이 간다. 합류점까지 설 역이 남았거나 같은 선로에 앞차가
    /// 있으면 아직 잡지 않는다. 다른 선로로 오는 열차가 그 앞의 신호기에 설 수 없을 만큼 다가왔거나 합류점을 지나는 중이면 잡지 못한다.
    /// `holds`는 `trains`의 몇째 급행이 그런가를 답한다.
    fn claims(&self, g: &Guest, trains: &[Body], holds: &impl Fn(usize, f64) -> bool, block: &impl Fn(f64) -> f64) -> Option<f64> {
        let m = self.merge(g)?;
        let (front, rear) = (g.at + g.half, g.at - g.half);
        // 정지를 넘어 온 급행의 머리가 이미 합류점에 있으면 잡았던 진로도 내준다.
        if trains.iter().any(|b| b.at + b.half > m - BEFORE && b.at - b.half < m) {
            return None;
        }
        if g.claim == Some(m) {
            return g.claim;
        }
        // 서는 자리가 합류점에 걸리는 긴 열차는 역에 들기 전에 잡아야 한다.
        let calls = &self.plan.paths[g.path].1.calls;
        let stands = || calls.iter().skip(g.call).any(|q| !q.pass && q.at + g.half + 5. < m - BEFORE);
        let near = |d: Option<f64>| d.is_some_and(|d| d < m - STEP);
        let follows = || {
            trains.iter().any(|b| b.at > g.at && near(self.meets(g, (b.at - b.half).max(rear), b.at + b.half)))
                || self.on.iter().any(|o| o.path != g.path && o.at > g.at && near(self.tail(g, o)))
        };
        let taken = || {
            // 같은 선로에서 뒤에 오는 급행은 먼저 지날 수 없다.
            let beside = self.plan.berth[g.path].is_some_and(|[a, z]| rear >= a && m == z);
            let behind = |b: &Body| !beside && b.at < g.at && self.shared(g.path, b.at + b.half);
            let main = |o: &Guest| self.joint(g, o, m) && o.at - o.half < m && self.meets(o, o.at - o.half, o.at + o.half).is_some();
            trains.iter().enumerate().any(|(i, b)| holds(i, m) && !behind(b))
                || self.on.iter().any(|o| o.path != g.path && main(o) && too_late(o.at + o.half, o.v, block(m)))
        };
        (m - front < SIGHT && !stands() && !follows() && !taken()).then_some(m)
    }
    /// 앞 끝이 `front`에 있는 급행의 앞에서 다른 열차가 진로를 잡은 첫 합류점.
    pub fn claimed(&self, front: f64) -> Option<f64> {
        self.on.iter().filter_map(|g| g.claim).filter(|m| *m > front).min_by(f64::total_cmp)
    }
    /// Where an intercity train first stands in the way of `train`.
    pub fn rear(&self, train: Body) -> Option<f64> {
        let ahead = self.on.iter().filter(|g| g.at + g.half > train.at + train.half);
        ahead.filter_map(|g| self.meets(g, (g.at - g.half).max(train.at - train.half), g.at + g.half)).min_by(f64::total_cmp)
    }
    /// Speed of the train whose rear is next.
    pub fn speed(&self, train: Body) -> f64 {
        let ahead = self.on.iter().filter(|g| g.at + g.half > train.at + train.half && !self.at_berth(g.path, g.at, g.half));
        ahead.min_by(|a, b| a.at.total_cmp(&b.at)).map_or(0., |g| g.v)
    }
    /// Whether a train at its stop `stop` has to let one pass that is beside
    /// it or could no longer stop before the points. One that `waits` there
    /// by its timetable also lets those go first that are on their way.
    pub fn passes(&self, stop: f64, waits: bool) -> bool {
        self.on.iter().any(|g| {
            let way = self.plan.way[g.path];
            if self.plan.own[way].contains(&stop) && self.stays(g, stop) {
                return false;
            }
            let refuges = self.plan.refuges.iter().filter(|_| waits);
            self.plan.loops[way].iter().chain(refuges).filter(|l| l[2] == stop).any(|l| {
                let sight = (g.v * g.v / 1.2 + 100.).max(if waits { EXPECT * g.v.max(5.) } else { 0. });
                // Behind another train it cannot come past.
                g.at + g.half + sight > l[0] && g.at - g.half < l[1] && (g.at > stop || g.next > stop - 50.)
            })
        })
    }
    /// Whether one has yet to come to its own platform at `stop` or to stand there for a while.
    fn stays(&self, g: &Guest, stop: f64) -> bool {
        let calls = &self.plan.paths[g.path].1.calls;
        let last = calls.iter().rposition(|q| !q.pass && (q.at - stop).abs() < 1.);
        last.is_some_and(|i| g.call < i || g.call == i && g.leave.is_none_or(|t| t - self.now > GOES))
    }
    /// Whether one stands where a train would begin its run or comes up behind it.
    pub fn takes(&self, train: Body) -> bool {
        const CLEAR: f64 = 600.;
        self.on.iter().any(|g| {
            let near = g.at + g.half > train.at - train.half - CLEAR && g.at - g.half < train.at + 3. * train.half;
            near && !self.at_berth(g.path, g.at, g.half) && self.meets(g, train.at - train.half, train.at + train.half).is_some()
        })
    }
    /// Whether one is on the shared road or comes to it between two places.
    pub fn between(&self, a: f64, z: f64) -> bool {
        self.on.iter().any(|g| g.at + g.half > a && g.at - g.half < z && !self.at_berth(g.path, g.at, g.half))
    }

    /// `trains` are the others on the road, `block` gives the place to stop
    /// at behind a tail. `waits` is the stop where the player's train stands
    /// to let others pass. It is not among `trains` then. `holds`는 `claims`의 것이다.
    pub fn step(&mut self, c: &Course, now: f64, dt: f64, trains: &[Body], waits: Option<f64>, block: impl Fn(f64) -> f64, holds: impl Fn(usize, f64) -> bool) {
        let plan = self.plan.clone();
        let clock = self.clock(now);
        self.now = now;
        for i in 0..self.on.len() {
            let mut g = self.on[i];
            let (index, path) = &plan.paths[g.path];
            debug_assert!(*index >= g.path);
            let (front, rear) = (g.at + g.half, g.at - g.half);
            if g.beside.is_some_and(|i| rear > plan.refuges[i][1]) {
                g.beside = None;
            }
            // The loop is drawn for one train. The player's stands on the main road.
            let refuge = plan.refuges.iter().position(|l| waits == Some(l[2]) && front < l[2] && front + g.v * g.v / 1.2 + 100. > l[0]);
            g.beside = g.beside.or(refuge);
            g.next = trains.iter().filter(|b| b.at > g.at).map(|b| b.at).fold(f64::INFINITY, f64::min);
            g.claim = self.claims(&g, trains, &holds, &block);
            let end = self.free(g, trains, &block);
            g.to = end;
            let planned = position_on_day(&path.calls, 1., path.days, clock);
            let pace = match planned.zip(path.calls.pace(path.days, clock)) {
                Some((at, v)) => v + 0.06 * (at - g.at),
                None => f64::INFINITY,
            };
            let limits = path.kind.limits();
            let fastest = (c.limit(g.at).max(60.) * FASTER / 3.6).min(limits.vmax);
            let mut wanted = clamp(pace, 2., fastest);
            let call = path.calls.get(g.call);
            let mut room = end - 3. - g.at - g.half;
            if let Some(q) = call.filter(|q| !q.pass) {
                room = room.min(q.at - g.at);
            }
            if g.leave.is_some_and(|t| now < t) || now < g.held {
                wanted = 0.;
            }
            g.was = g.at;
            let motion = IntercityMotion { v: g.v, a: g.a };
            let (dx, next) = motion.advance(wanted, room.max(0.), None, limits, dt);
            (g.at, g.v, g.a) = (g.at + dx, next.v.max(0.), next.a);
            if let Some(q) = call {
                let there = q.at - g.at < 1e-6;
                if there && !q.pass && g.leave.is_none() && g.v < 1e-6 {
                    let left = path.calls.until_departure(q.at, path.days, clock).unwrap_or(0.);
                    // Keep the fitted stand. A train arriving too late to
                    // use it still needs time for a door cycle.
                    g.leave = Some(now + left.max(10.));
                } else if there && (q.pass || g.leave.is_some_and(|t| now >= t)) {
                    g.call += 1;
                    // A second timestamp here describes the same stand.
                    while path.calls.get(g.call).is_some_and(|next| next.at == q.at) {
                        g.call += 1;
                    }
                    g.leave = None;
                }
            }
            self.on[i] = g;
        }
        let done = &mut self.done;
        self.on.retain(|g| {
            let stays = g.at < plan.reach[g.path].1;
            if !stays {
                done.push(g.path);
            }
            stays
        });
        if now.rem_euclid(1.) < dt {
            self.enter(c, clock, trains, waits, &block, &holds);
        }
    }
    /// 경부 본선에서 움직이기 전에 열차를 시각표의 자리에 놓는다. 앞의 열차는 급행에 가까워도 그 자리에 둔다. 운행을 이어 하거나 신호를
    /// 다시 켤 때 사라지지 않게 하려는 것이다. 급행과 겹치거나 `CLOSE`보다 가까우면 급행의 뒤로, 연결선의 열차는 합류점 앞으로 옮긴다.
    /// 그래도 놓을 수 없는 열차는 구간의 처음에서 다시 들이지 않는다.
    pub fn begin(&mut self, c: &Course, now: f64, trains: &[Body], block: impl Fn(f64) -> f64, holds: impl Fn(usize, f64) -> bool) {
        let plan = self.plan.clone();
        let clock = self.clock(now);
        (self.now, self.begun) = (now, true);
        let place = |(i, (_, path)): (usize, &(usize, Path))| {
            let (from, to) = plan.reach[i];
            position_on_day(&path.calls, 1., path.days, clock).filter(|at| *at >= from && *at < to).map(|at| (i, at))
        };
        let mut all: Vec<(usize, f64)> = plan.paths.iter().enumerate().filter_map(place).collect();
        // 앞의 열차부터 놓아야 뒤의 열차가 진로를 잡지 않는다.
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (i, due) in all {
            let (from, way) = (plan.reach[i].0, plan.way[i]);
            let half = plan.paths[i].1.kind.lengths().iter().sum::<f64>() / 2.;
            let close = |at: f64, b: &Body| (b.at - at).abs() - b.half - half <= CLOSE;
            let on = |at: f64| self.first(i, at - half, at + half).is_some();
            let mut at = due;
            if let Some(b) = trains.iter().find(|b| on(due) && close(due, b)) {
                at = b.at - b.half - ROOM[1] - half;
                if let Some([join, _]) = plan.joined.filter(|j| way == 1 && at - half < j[0]) {
                    at = at.min(join - BEFORE - 3. - half);
                }
            }
            let beside = |g: &Guest| self.separate_at_yongsan(i, at, half, g).unwrap_or_else(|| {
                plan.way[g.path] != way && !(on(at) && self.meets(g, g.at - g.half, g.at + g.half).is_some())
            });
            let taken = trains.iter().any(|b| on(at) && close(at, b)) || self.on.iter().any(|g| !beside(g) && close(at, &Body { at: g.at, half: g.half }));
            if at >= from && !taken {
                self.put(c, clock, i, [at, due], trains, None, &block, &holds);
            } else if due > from + GATE {
                self.done.push(i);
            }
        }
    }
    /// Trains that come in where the timetable has them, if there is room.
    fn enter(&mut self, c: &Course, clock: IntercityClock, trains: &[Body], waits: Option<f64>, block: &impl Fn(f64) -> f64, holds: &impl Fn(usize, f64) -> bool) {
        let plan = self.plan.clone();
        let begun = std::mem::replace(&mut self.begun, true);
        for (i, (_, path)) in plan.paths.iter().enumerate() {
            if self.done.contains(&i) || self.on.iter().any(|g| g.path == i) {
                continue;
            }
            let (from, to) = plan.reach[i];
            let Some(due) = position_on_day(&path.calls, 1., path.days, clock).filter(|at| *at >= from && *at < to) else { continue };
            // Once the trip has begun they come in where the road begins and nowhere else.
            if begun && due > from + LATE {
                self.done.push(i);
                continue;
            }
            let at = if begun && due > from + GATE { from } else { due };
            let half = path.kind.lengths().iter().sum::<f64>() / 2.;
            // On a road of its own the others are not in its way.
            let alone = self.first(i, at - half, at + half).is_none();
            let beside = |g: &Guest| self.separate_at_yongsan(i, at, half, g).unwrap_or(plan.mains && alone && plan.way[g.path] != plan.way[i]);
            let guests = self.on.iter().filter(|g| !beside(g)).map(|g| Body { at: g.at, half: g.half });
            let free = trains.iter().copied().filter(|_| !alone).chain(guests).all(|b| {
                let apart = (b.at - at).abs() - b.half - half;
                apart > if b.at < at { ROOM[0] } else { ROOM[1] }
            });
            if free {
                self.put(c, clock, i, [at, due], trains, waits, block, holds);
            }
        }
    }
    /// 열차 하나를 `at`에 놓는다. `due`는 시각표의 자리다.
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, c: &Course, clock: IntercityClock, i: usize, [at, due]: [f64; 2], trains: &[Body], waits: Option<f64>, block: &impl Fn(f64) -> f64, holds: &impl Fn(usize, f64) -> bool) {
        let plan = self.plan.clone();
        let path = &plan.paths[i].1;
        let half = path.kind.lengths().iter().sum::<f64>() / 2.;
        let pace = path.calls.pace(path.days, clock).unwrap_or(0.);
        let call = path.calls.iter().position(|q| q.at > at - 1.).unwrap_or(path.calls.len());
        let v = if at < due { 0. } else { pace.min(c.limit(at).max(60.) * FASTER / 3.6) };
        let beside = plan.refuges.iter().position(|l| waits == Some(l[2]) && at + half > l[0] && at - half < l[1]);
        let mut g = Guest { path: i, half, at, was: at, v, a: 0., call, leave: None, held: 0., beside, next: f64::INFINITY, to: at + half, claim: None };
        g.claim = self.claims(&g, trains, holds, block);
        let end = self.free(g, trains, block).min(path.calls.get(call).filter(|q| !q.pass).map_or(f64::INFINITY, |q| q.at + half));
        g.v = IntercityMotion::initial(v, (end - at - half - 3.).max(0.), path.kind.limits()).v;
        self.on.push(g);
    }
    /// Up to where the front may go.
    fn free(&self, g: Guest, trains: &[Body], block: impl Fn(f64) -> f64) -> f64 {
        let (front, rear) = (g.at + g.half, g.at - g.half);
        // 진로를 잡지 못한 합류점 앞에서 기다린다. 다른 선로로 와서 합류점 너머에 있는 열차에는 합류점 앞까지 간다. 합류점에 닿기 전에
        // 같은 선로에 있는 열차는 언제나 그 뒤의 신호기에서 선다.
        let merge = self.merge(&g);
        let gate = merge.map_or(f64::NEG_INFINITY, |m| m - BEFORE);
        let stop = |d: f64, join: Option<f64>| if join.is_some_and(|m| d >= m - STEP) { block(d).max(gate) } else { block(d) };
        let mut end = if merge.is_some() && g.claim != merge { gate } else { f64::INFINITY };
        for b in trains.iter().filter(|b| b.at + b.half > front || b.at > g.at) {
            if let Some(d) = self.meets(&g, (b.at - b.half).max(rear), b.at + b.half) {
                end = end.min(stop(d, merge));
            }
        }
        for o in self.on.iter().filter(|o| o.path != g.path) {
            if let Some(d) = Some(o).filter(|o| o.at > g.at).and_then(|o| self.tail(&g, o)) {
                end = end.min(stop(d, merge.filter(|m| self.joint(&g, o, *m))));
            } else if let Some(m) = o.claim.filter(|m| self.joint(&g, o, *m) && *m > front) {
                // 다른 갈래의 열차가 먼저 들어올 진로를 잡았다.
                end = end.min(block(m));
            }
        }
        // Whoever has left the platform first goes first where the roads join.
        self.yields(&g, trains).map_or(end, |l| end.min(l - 20.))
    }
    /// 승강장을 먼저 떠난 열차에 차례를 내주는 열차이면 그 앞에서 두 선로가 모이는 자리.
    fn yields(&self, g: &Guest, trains: &[Body]) -> Option<f64> {
        let loops = self.plan.loops[self.plan.way[g.path]].iter().chain(g.beside.map(|i| &self.plan.refuges[i]));
        let ahead = loops.filter(|l| g.at + g.half <= l[1] && l[1] < self.plan.last - 1.5 * STEP);
        ahead.filter(|l| trains.iter().any(|b| b.at > l[2] + 2. && b.at - b.half < l[1])).map(|l| l[1]).min_by(f64::total_cmp)
    }
    /// The trains by their place in `intercity_paths`, `f` of the way from
    /// the tick before to the last, and from where to where on the side road.
    pub fn trains(&self, f: f64) -> impl Iterator<Item = (usize, f64, Option<[f64; 2]>)> + '_ {
        let side = move |g: &Guest| g.beside.map(|i| self.plan.refuges[i]).map(|[a, z, _]| [a, z]);
        self.on.iter().map(move |g| (self.plan.paths[g.path].0, g.was + (g.at - g.was) * f, side(g)))
    }
    /// Front, rear, how far the signals let it go and whether it takes the
    /// road beside that of the player between `a` and `z`. 승강장을 먼저 떠난 열차 `first`에 차례를 내주고 선로가 모이는 자리 앞에
    /// 설 수 있는 열차는 빠진다.
    pub fn takers(&self, a: f64, z: f64, first: Option<Body>) -> impl Iterator<Item = (f64, f64, f64, bool)> + '_ {
        let over = move |l: &[f64; 3]| l[0] - 30. < z && l[1] + 30. > a;
        let yields = move |g: &Guest| first.and_then(|b| self.yields(g, &[b])).is_some_and(|l| g.at + g.half + g.v * g.v / 2.2 <= l);
        self.on.iter().filter(move |g| !yields(g)).map(move |g| {
            let side = self.plan.loops[self.plan.way[g.path]].iter().any(over) || g.beside.is_some_and(|i| over(&self.plan.refuges[i]));
            (g.at + g.half, g.at - g.half, g.to, side)
        })
    }
    /// Those on the road of the player, for the signals beside it.
    pub fn shown(&self, f: f64) -> impl Iterator<Item = Shown> + '_ {
        self.on.iter().filter(|g| self.meets(g, g.at - g.half, g.at + g.half).is_some()).map(move |g| Shown {
            id: usize::MAX,
            express: true,
            at: g.was + (g.at - g.was) * f,
            v: g.v,
            station: 0,
            standing: None,
            aside: false,
        })
    }
    /// 두 자리 사이의 플레이어의 선로에 열차가 있는가.
    pub fn within(&self, a: f64, z: f64) -> bool {
        let on = |g: &Guest| g.at + g.half >= a && g.at - g.half < z && self.meets(g, (g.at - g.half).max(a), (g.at + g.half).min(z)).is_some();
        self.on.iter().any(on)
    }
    /// Whether one, by its place in `intercity_paths`, comes under the signals at `at`.
    /// 경부 본선에서는 구간의 처음에서 아직 들어오지 않은 열차를 시각표의 자리에 둔다.
    pub fn governs(&self, path: usize, at: f64) -> bool {
        let Some(i) = self.plan.paths.iter().position(|p| p.0 == path) else { return false };
        let (from, to) = self.plan.reach[i];
        let came = || self.done.contains(&i) || self.on.iter().any(|g| g.path == i);
        at >= from && at <= to && (!self.plan.mains || at >= from + ENTRY || came())
    }
    /// The next one ahead: its place in `intercity_paths`, middle, half its
    /// length, speed and the time at which it leaves.
    pub fn next(&self, train: Body) -> Option<(usize, Body, f64, Option<f64>)> {
        let ahead = self.on.iter().filter(|g| g.at > train.at && (g.claim.is_some() || self.meets(g, g.at - g.half, g.at + g.half).is_some()));
        let g = ahead.min_by(|a, b| a.at.total_cmp(&b.at))?;
        Some((self.plan.paths[g.path].0, Body { at: g.at, half: g.half }, g.v, g.leave))
    }
    /// The one that passes a stop next and how many seconds from `now`, no
    /// more than `most`. Those not yet on this road are taken to be in time.
    pub fn due(&self, stop: f64, now: f64, most: f64) -> Option<(usize, f64)> {
        let clock = self.clock(now);
        let when = |(i, (index, path)): (usize, &(usize, Path))| {
            let on = self.on.iter().find(|g| g.path == i);
            if self.done.contains(&i) || on.is_some_and(|g| g.at > stop) {
                return None;
            }
            let at = |t: f64| position_on_day(&path.calls, 1., path.days, IntercityClock { time: clock.time + t, ..clock });
            let late = on.and_then(|g| Some((at(0.)? - g.at) / g.v.max(20.))).unwrap_or(0.).max(0.);
            // It is beyond the stop at the first of these and was not before.
            let steps = (0..=(most / 10.) as usize).map(|k| k as f64 * 10.);
            let t = steps.into_iter().find(|t| at(*t).is_some_and(|d| d > stop + 1.))?;
            (t > 0. || on.is_some()).then_some((*index, t + late))
        };
        self.plan.paths.iter().enumerate().filter_map(when).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Let one stand with its rear at `rear`. False outside the shared road.
    pub fn park(&mut self, rear: f64, until: f64) -> bool {
        let Some((i, (_, path))) = self.plan.paths.iter().enumerate().next() else { return false };
        let half = path.kind.lengths().iter().sum::<f64>() / 2.;
        let at = rear + half;
        if self.first(i, rear, rear + STEP).is_none() || at >= self.plan.to {
            return false;
        }
        self.on.retain(|g| (g.at - at).abs() > g.half + half + 200. && g.path != i);
        self.on.push(Guest { path: i, half, at, was: at, v: 0., a: 0., call: path.calls.len(), leave: None, held: until, beside: None, next: f64::INFINITY, to: at + half, claim: None });
        true
    }
    /// One in the place of another train or of another intercity train.
    pub fn overlap_of(&self, train: Body) -> Option<f64> {
        let hit = |g: &Guest| {
            let (a, z) = ((g.at - g.half).max(train.at - train.half), (g.at + g.half).min(train.at + train.half));
            (z - a > 1. && self.meets(g, a, z).is_some()).then_some(g.at)
        };
        self.on.iter().find_map(hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::Journey;
    use crate::seoul::city::read;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::service::{Booking, read_runs, runs_file};

    fn express(number: &str) -> (Journey, Course) {
        let data = Database::read(&read("data/seoul.json").unwrap()).unwrap();
        let runs = read_runs(&read(&format!("data/{}", runs_file("K1S", 0.))).unwrap(), "K1S").unwrap();
        let run = runs.iter().find(|r| r.number == number).unwrap().clone();
        let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
        let (journey, tracks) = departure(&data, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None);
        let c = Course::new(&journey.line, run.dir, &tracks);
        (journey, c)
    }

    /// 실제 표의 급행 통과와 간선 정차는 각각 12분, 12분 30초 떨어져 있다.
    /// 급행을 그만큼 늦춘 경우에만 정차 편성과 나란히 놓아 본다.
    #[test]
    fn a_train_at_yongsan_leaves_the_main_free() {
        for (number, stops, berth, delay) in [("K1904", &["404", "502"][..], 13, 720.), ("K1945", &["525"][..], 8, 750.)] {
            let (journey, c) = express(number);
            let service = journey.service.as_deref().unwrap();
            let st = c.stations.iter().find(|s| s.stop.code == "135").unwrap();
            let pass = service.pass_times.as_ref().unwrap()[&st.i];
            let mut guests = Guests::new(&c, Some(service), 0.).unwrap();
            let plan = guests.plan.clone();
            // 같은 호출열의 병결번호를 한 번만 센다.
            let mut selected = plan.paths.iter().enumerate().filter(|(_, (_, p))| stops.contains(&p.number));
            let (i, (_, path)) = selected.next().unwrap();
            assert!(selected.next().is_none());
            assert_eq!(path.berth, Some(berth));
            let call = path.calls.iter().position(|q| !q.pass && (q.at - st.d).abs() < 1.).unwrap();
            let stop = path.calls[call];
            assert_eq!(stop.time - pass, delay, "{number}");
            let at = |t| position_on_day(&path.calls, 1., path.days, guests.clock(t));
            assert_eq!(at(pass + delay), Some(stop.at));
            assert!(at(pass).is_none_or(|d| (d - stop.at).abs() > 600.));
            let [a, m] = plan.berth[i].unwrap();
            let half = path.kind.lengths().iter().sum::<f64>() / 2.;
            assert!(a < stop.at - half && stop.at + half < m, "{number} {a} {} {m}", stop.at);
            let roads = Roads::new(&c);
            assert!(roads.at_berth(&c, path, m - STEP) && !roads.at_berth(&c, path, m));
            let player = Body { at: stop.at, half: c.half_train };
            let block = |d: f64| d - 300.;
            let never = |_: usize, _: f64| false;
            guests.begin(&c, stop.time, &[player], block, never);
            let here = *guests.on.iter().find(|g| g.path == i).unwrap();
            assert_eq!(here.at, stop.at);
            assert_eq!(here.call, call);
            assert_eq!(here.claim, None);
            assert_eq!(guests.merge(&here), Some(m));
            // 나머지 운행은 제외해 해당 편성의 점유만 대조한다.
            guests.on.retain(|g| g.path == i);
            let behind = Body { at: stop.at - 900., ..player };
            assert_eq!(guests.rear(behind), None);
            assert_eq!(guests.overlap_of(player), None);
            assert!(!guests.within(a, m));
            assert_eq!(guests.shown(1.).count(), 0);
            assert_eq!(guests.claimed(behind.at + behind.half), None);
            assert_eq!(guests.meets(&here, a - 1., a + 1.), Some(a - 1.));
            assert_eq!(guests.meets(&here, m - 1., m + 1.), Some(m));

            // 여기부터는 합류 순서를 바꾸어 보는 합성 배치다. 서 있는 동안에는 진로를 잡지 않는다.
            let depart = Guest { call: call + 1, leave: None, ..here };
            assert_eq!(guests.claims(&here, &[], &never, &block), None);
            assert_eq!(guests.claims(&depart, &[player], &|_, _| true, &block), None);
            let taken = guests.claims(&depart, &[behind], &never, &block);
            assert_eq!(taken, Some(m));
            guests.on[0] = Guest { claim: taken, ..depart };
            assert_eq!(guests.claimed(behind.at + behind.half), Some(m));
            let crossing = Body { at: m, ..player };
            assert_eq!(guests.claims(&guests.on[0], &[crossing], &never, &block), None);
            // 머리가 붙으면 진로 대신 차체가 막고, 꼬리가 지나면 합류점은 다시 빈다.
            guests.on[0].at = m;
            guests.on[0].claim = guests.claims(&guests.on[0], &[], &never, &block);
            assert_ne!(guests.on[0].claim, Some(m));
            assert_eq!(guests.rear(behind), Some(m));
            assert!(guests.within(m, m + STEP));
            guests.on[0].at = m + half + 2. * STEP;
            assert!(!guests.within(m, m + STEP));
            assert!((guests.rear(behind).unwrap() - m - 2. * STEP).abs() < 0.001);
        }
    }

    /// 본선의 다른 간선열차와는 용산 합류와 광명 연결선의 진로를 따로 견준다.
    #[test]
    fn yongsan_and_gwangmyeong_have_independent_claims() {
        for (number, stops) in [("K1904", &["404", "502"][..]), ("K1945", &["525"][..])] {
            let (journey, c) = express(number);
            let mut guests = Guests::new(&c, journey.service.as_deref(), 0.).unwrap();
            let plan = guests.plan.clone();
            let at = c.stations.iter().find(|s| s.stop.code == "135").unwrap().d;
            let path = plan.paths.iter().position(|(_, p)| stops.contains(&p.number)).unwrap();
            let [_, m] = plan.berth[path].unwrap();
            let call = plan.paths[path].1.calls.iter().position(|q| !q.pass && (q.at - at).abs() < 1.).unwrap();
            let train = |path: usize, at: f64, call: usize| {
                let half = plan.paths[path].1.kind.lengths().iter().sum::<f64>() / 2.;
                Guest { path, half, at, was: at, v: 20., a: 0., call, leave: None, held: 0., beside: None, next: f64::INFINITY, to: at, claim: None }
            };
            let block = |d: f64| d - 300.;
            let never = |_: usize, _: f64| false;
            let on_platform = train(path, at, call + 1);
            for via in [false, true] {
                let main = plan.paths.iter().enumerate().position(|(i, (_, p))| {
                    p.berth.is_none() && p.via_gm == via && plan.reach[i].0 < at - 1000. && plan.reach[i].1 > at + 1000.
                }).unwrap();
                let through = train(main, at - 200., 0);
                assert!(guests.joint(&on_platform, &through, m));
                assert_eq!(guests.joint(&on_platform, &through, plan.joined.unwrap()[0]), !via);
                assert_eq!(guests.tail(&through, &on_platform), None);
                assert_eq!(guests.tail(&through, &Guest { at: m, ..on_platform }), Some(m));
                // 본선이 선점한 경우와 정차선이 먼저 잡은 경우.
                guests.on = vec![Guest { at: m - through.half - 10., ..through }];
                assert_eq!(guests.claims(&on_platform, &[], &never, &block), None);
                guests.on = vec![on_platform];
                assert!(guests.free(through, &[], block) > m);
                guests.on[0].claim = Some(m);
                assert_eq!(guests.free(through, &[], block), block(m));
            }
        }
    }

    /// 영등포의 북쪽에서 두 선로가 다시 모이는 자리의 차례. 역에 선 열차와 급행의 뒤에 있는 열차는 진로를 잡지 않고, 같은 선로의
    /// 급행은 그 합류점이 멀리 있어도 언제나 멈출 자리를 정한다.
    #[test]
    fn a_train_takes_a_join_only_when_nothing_is_before_it() {
        let (journey, c) = express("K1904");
        let mut guests = Guests::new(&c, journey.service.as_deref(), 0.).unwrap();
        let ydp = c.stations.iter().find(|s| s.stop.code == "139").unwrap().d;
        println!("합류점 {:.0?}, 두 갈래가 함께 달리는 구간 {:.0?}, 영등포 {ydp:.0}", guests.plan.merges, guests.plan.joined);
        let m = guests.plan.merges[0].iter().copied().find(|m| *m > ydp).unwrap();
        assert!(m < ydp + 400. && guests.plan.merges[1].contains(&m), "{m} {ydp}");
        // 영등포에 서는 짧은 열차.
        let calls = |p: &Path| p.calls.iter().position(|q| !q.pass && (q.at - ydp).abs() < 100.);
        let short = |p: &Path| p.kind.lengths().iter().sum::<f64>() < 220.;
        let (path, call) = guests.plan.paths.iter().enumerate().find_map(|(i, (_, p))| calls(p).filter(|_| short(p) && !p.via_gm).map(|k| (i, k))).unwrap();
        let half = guests.plan.paths[path].1.kind.lengths().iter().sum::<f64>() / 2.;
        let train = |at: f64, call: usize| Guest { path, half, at, was: at, v: 20., a: 0., call, leave: None, held: 0., beside: None, next: f64::INFINITY, to: at, claim: None };
        let block = |d: f64| d - 300.;
        let never = |_: usize, _: f64| false;
        // 섰다가 떠날 때 잡는다.
        assert_eq!(guests.claims(&train(ydp, call), &[], &never, &block), None);
        assert_eq!(guests.claims(&train(ydp, call + 1), &[], &never, &block), Some(m));
        // 두 선로가 갈라지기 전에 급행이 앞에 있으면 잡지 않는다.
        let (g, me) = (train(m - 1300. - half, call + 1), |at: f64| [Body { at, half: 100. }]);
        assert_eq!(guests.claims(&g, &[], &never, &block), Some(m));
        assert_eq!(guests.claims(&g, &me(m - 1050.), &never, &block), None);
        // 급행이 옆의 제 승강장에 있으면 먼저 가고, 급행이 이제 설 수 없으면 기다린다.
        assert_eq!(guests.claims(&g, &me(ydp), &never, &block), Some(m));
        assert_eq!(guests.claims(&g, &me(ydp), &|_, _| true, &block), None);
        // 같은 선로에서 뒤에 오는 급행은 기다리지 않는다. 둘이 서로를 기다리게 된다.
        assert_eq!(guests.claims(&g, &me(g.at - 600.), &|_, _| true, &block), Some(m));
        // 머리가 합류점에 걸린 급행에는 잡았던 진로도 내준다.
        assert_eq!(guests.claims(&Guest { claim: Some(m), ..g }, &me(m - 105.), &never, &block), None);
        // 합류점보다 가까운 급행은 그 꼬리에서, 너머의 급행은 합류점 앞에서 막는다.
        let far = train(m - 8000., call + 1);
        for (at, end) in [(m - 5000., m - 5400.), (m + 150., m - BEFORE)] {
            let free = guests.free(far, &me(at), block);
            assert!((free - end).abs() < STEP + 1., "{at:.0}: {free:.0}, {end:.0}");
        }
        // 같은 갈래의 앞차도 그렇다.
        let other = guests.plan.paths.iter().enumerate().position(|(i, (_, p))| i != path && !p.via_gm).unwrap();
        guests.on.push(Guest { path: other, half: 100., ..train(m - 5000., call + 1) });
        assert!((guests.free(far, &[], block) - (m - 5400.)).abs() < 1.);
        assert_eq!(guests.claims(&train(m - 5400., call + 1), &[], &never, &block), None);
        guests.on[0].at = m - 1000.;
        assert_eq!(guests.claims(&g, &[], &never, &block), None);
    }
}
