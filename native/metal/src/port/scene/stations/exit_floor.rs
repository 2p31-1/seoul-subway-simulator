//! The one floor round an exit: how high its apron, the walk that runs on from
//! there, the guide blocks and the things beside it lie. The apron used to be
//! four flat pieces and the walk a grid that follows the ground. Rises of the
//! land came through between the two, one ended above the other, and strips and
//! wheels sank in either.
use super::exit_form::guide_blocks;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::land::{Land, SideTrack};
use crate::scene::subway_entrances::Entrance;

/// Over the ground: above the yards of the town, below its lanes.
pub const LIFT: f64 = 0.065;
/// How far it goes under the edge of the pavement, whose own blocks show there.
const UNDER: f64 = 0.03;
/// It rises to the pavement of a street over six times the height, within these
/// lengths. An estimate.
const RAMP: [f64; 2] = [1.6, 5.];
const SLOPE: f64 = 6.;
/// A street on a wall or in a cutting is not walked to.
const WALKED: [f64; 2] = [-0.4, 1.];
/// The pavements before exit 1 of Anguk and exit 4 of Jamwon lie 1.0 to 1.2 m over the ground of
/// the model, and level with it on 3746 and 20713. Before exit 1 of Geomdan Sageori the land stopped
/// at the same height and left a pit.
const HIGHER: f64 = 1.25;
/// The same for an exit that was lifted to its street.
const LIFTED: f64 = 5.;
/// Past those limits the rise fades out over this much more. It ended at once, and where the land
/// ran through the limit the walk had a fold too steep to pave (Isu 10). An estimate.
const FADE: f64 = 0.4;
fn walked(e: &Entrance) -> [f64; 2] {
    let higher = matches!((e.station, e.exit), ("안국", "1") | ("잠원", "4") | ("검단사거리", "1"));
    [WALKED[0], if higher { HIGHER } else { WALKED[1] }]
}
/// Over the terrain, the covers of the town that an apron lies on: lawns and
/// yards, but not the squares, which are paved themselves.
const COVER: [f64; 2] = [0.04, 0.115];
/// Length of the pieces of an apron, and of a strip of guide blocks.
const PIECE: f64 = 1.;
/// Behind the front of an entrance it is over the land all along from here on. An estimate.
const PAST: f64 = 1.5;
const BLOCK: f64 = 0.3;
/// The guide blocks lie this far over what they are on.
const PROUD: f64 = 0.02;

/// The floor stays this far under the treads of the steps beside it.
const BELOW: f64 = 0.03;
/// Away from them it climbs again to what lies around, by this much for each metre. An estimate.
const CLIMB: f64 = 0.35;
/// The floor is laid in pieces between points, so it is held down as far out as one of these reaches.
const HELD: f64 = 0.7;
/// The same for a forecourt, whose pieces are larger.
const HELD_COURT: f64 = 1.3;
/// How far the floor comes down from the threshold along the walls. An estimate.
const CORNER: f64 = 1.;
/// Length of the pieces of an apron with steps.
const FINE: f64 = 0.5;

/// 입구 앞의 단은 아래로 갈수록 양옆으로 이만큼씩 넓다.
pub const WIDER: f64 = 0.15;

/// Steps on the floor, or a level part before them. It lies under all of their treads.
pub struct Flight {
    /// The middle of the upper or inner end, in `u` and `v`, and the way that it runs from there.
    pub from: [f64; 2],
    pub way: [f64; 2],
    pub long: f64,
    pub half: f64,
    /// Half the width of the first tread. Each one after it reaches `WIDER` farther, as far as `half`.
    pub top: f64,
    /// A line under the treads: its height at both ends.
    pub under: [f64; 2],
    /// Where each tread begins and ends along the way, and its top.
    pub treads: Vec<[f64; 3]>,
}
impl Flight {
    /// The highest that the floor may lie at a point.
    fn most(&self, u: f64, v: f64, held: f64) -> f64 {
        let (du, dv) = (u - self.from[0], v - self.from[1]);
        let t = du * self.way[0] + dv * self.way[1];
        let across = js::abs(du * self.way[1] - dv * self.way[0]);
        let beyond = js::max(0., js::max(-t, t - self.long) - held);
        let out = js::hypot(&[beyond, js::max(0., across - self.half - held)]);
        let part = if self.long > 0. { js::max(0., js::min(1., t / self.long)) } else { 0. };
        self.under[0] + (self.under[1] - self.under[0]) * part - BELOW + out * CLIMB
    }
    /// Places on the treads, in `u`, height and `v`.
    pub fn places(&self) -> Vec<[f64; 3]> {
        let on = |(i, [a, b, top]): (usize, &[f64; 3])| {
            let (a, b, top) = (*a, *b, *top);
            let half = js::min(self.half, self.top + WIDER * i as f64);
            [-0.9, -0.5, 0., 0.5, 0.9].map(|k| {
                let (t, o) = ((a + b) / 2., half * k);
                [self.from[0] + self.way[0] * t - self.way[1] * o, top, self.from[1] + self.way[1] * t + self.way[0] * o]
            })
        };
        self.treads.iter().enumerate().flat_map(on).collect()
    }
}

/// The outer edge of a pavement, with the way in towards the street.
struct Kerb {
    line: SideTrack,
    inward: [f64; 2],
}
impl Kerb {
    fn new(land: &dyn Land, line: SideTrack) -> Option<Self> {
        let (dx, dz) = (line.u - line.x, line.v - line.z);
        let long = js::hypot(&[dx, dz]);
        if long < 0.1 {
            return None;
        }
        let side = [-dz / long, dx / long];
        // Another street may lie across it at some of these places.
        let inward = [0.5, 0.3, 0.7, 0.1, 0.9].into_iter().find_map(|t| {
            let on = |way: f64| land.paving(line.x + dx * t + side[0] * way, line.z + dz * t + side[1] * way).is_finite();
            match (on(0.3), on(-0.3)) {
                (true, false) => Some(side),
                (false, true) => Some(side.map(|v| -v)),
                _ => None,
            }
        })?;
        Some(Self { line, inward })
    }
    /// 보도가 끝나는 두 마구리. 보도의 줄은 바깥 가장자리만 있어, 줄의 끝을 넘으면 바닥이 보도까지 오르지 않고 턱으로 남는다.
    fn ends(&self, land: &dyn Land) -> Vec<Self> {
        /// 보도의 폭보다 넓게 찾는 한도.
        const MOST: usize = 30;
        let l = &self.line;
        let (dx, dz) = (l.u - l.x, l.v - l.z);
        let long = js::hypot(&[dx, dz]);
        let [p, q] = self.inward;
        [(l.x, l.z, l.y, -1.), (l.u, l.v, l.h, 1.)].into_iter().filter_map(|(x, z, top, way)| {
            let along = [dx / long * way, dz / long * way];
            // 안쪽으로 `k`, 줄의 끝을 지나 `past`인 자리.
            let on = |k: f64, past: f64| land.paving(x + p * k + along[0] * past, z + q * k + along[1] * past).is_finite();
            if on(0.3, 0.1) || !on(0.3, -0.1) {
                return None;
            }
            let wide = (1..=MOST).map(|i| 0.1 * i as f64).take_while(|k| on(*k, -0.1)).last()?;
            let line = SideTrack { x, z, u: x + p * wide, v: z + q * wide, y: top, h: top };
            Some(Self { line, inward: along.map(|v| -v) })
        }).collect()
    }
    /// How far a point outside lies from it, and the top of the pavement there.
    fn away(&self, x: f64, z: f64) -> Option<[f64; 2]> {
        let l = &self.line;
        let (dx, dz) = (l.u - l.x, l.v - l.z);
        let t = js::max(0., js::min(1., ((x - l.x) * dx + (z - l.z) * dz) / (dx * dx + dz * dz)));
        let (ex, ez) = (x - l.x - dx * t, z - l.z - dz * t);
        (ex * self.inward[0] + ez * self.inward[1] < 0.02).then(|| [js::hypot(&[ex, ez]), l.y + (l.h - l.y) * t])
    }
}

/// How the apron of an exit is laid. Heights are those of the map.
pub struct Apron {
    /// The front edge of the entrance, or of the landing before it.
    pub brink: f64,
    /// Left, right, ahead and behind.
    pub out: [f64; 4],
    /// The threshold that it slopes up to. None before steps.
    pub sill: Option<f64>,
    /// The one level of a landing with rails.
    pub flat: Option<f64>,
    /// Whether the exit was lifted to the pavement.
    pub raised: bool,
    /// Behind an exit it does not go down into the ceiling of the stairs.
    pub rear: f64,
    /// `exit_court` lays the ground itself and the walk goes under it.
    pub court: bool,
    pub to_street: Option<[f64; 2]>,
    pub beside: Option<[f64; 3]>,
}
/// A piece of the apron: its corners in `u`, height and `v`, and whether the
/// last two lie on its outer edge.
pub struct Piece {
    pub corners: [[f64; 3]; 4],
    pub outer: bool,
}
/// 석계 2번. 화랑로가 낮아져 보도의 끝이 앞바닥의 왼쪽 앞에서 0.3 m 높이로 멈추고, 뒤의 왼쪽에도 보도가 가깝다.
fn seokgye_two(e: &Entrance) -> bool {
    !crate::material::WEB_LOOK && e.node == "3401296538"
}
pub struct ExitFloor<'a> {
    land: &'a dyn Land,
    /// 벽에 닿는 안쪽 가장자리도 옆의 보도를 따라 오르는가.
    climbs: bool,
    middle: [f64; 2],
    turn: [f64; 2],
    half: f64,
    back: f64,
    kerbs: Vec<Kerb>,
    /// How far under and over the ground the pavements lie that it runs on to.
    pub walked: [f64; 2],
    pub apron: Apron,
    /// The floor does not cover them.
    pub flights: Vec<Flight>,
    /// How many steps lead up to the mouth.
    pub steps: f64,
}
impl<'a> ExitFloor<'a> {
    pub fn new(land: &'a dyn Land, e: &Entrance, apron: Apron) -> Self {
        // As far as the walk goes, and the ramp beyond it.
        const FAR: f64 = 22. + RAMP[1];
        let reach = js::hypot(&[e.width / 2. + FAR, e.length / 2. + FAR]);
        let edges = land.pavement_edges([e.x - reach, e.z - reach, e.x + reach, e.z + reach]);
        let mut kerbs: Vec<Kerb> = edges.into_iter().filter_map(|line| Kerb::new(land, line)).collect();
        let climbs = seokgye_two(e);
        if climbs {
            let ends: Vec<Kerb> = kerbs.iter().flat_map(|k| k.ends(land)).collect();
            kerbs.extend(ends);
        }
        let (s, c) = js::sin_cos(e.yaw);
        Self {
            land,
            climbs,
            middle: [e.x, e.z],
            turn: [s, c],
            half: e.width / 2.,
            back: e.length / 2.,
            kerbs,
            walked: walked(e),
            apron,
            flights: vec![],
            steps: 0.,
        }
    }
    pub fn at(&self, u: f64, v: f64) -> [f64; 2] {
        let ([x, z], [s, c]) = (self.middle, self.turn);
        [x + c * u + s * v, z - s * u + c * v]
    }
    fn point(&self, [u, y, v]: [f64; 3]) -> Vector3 {
        let [x, z] = self.at(u, v);
        v3(x, y, z)
    }
    /// From left to right and from front to back.
    pub fn bounds(&self) -> [f64; 4] {
        let [left, right, ahead, rear] = self.apron.out.map(|d| js::max(d, 0.));
        [-self.half - left, self.half + right, self.apron.brink - ahead, self.back + rear]
    }
    pub fn within(&self, u: f64, v: f64) -> bool {
        let [a, b, c, d] = self.bounds();
        u > a - 1e-6 && u < b + 1e-6 && v > c - 1e-6 && v < d + 1e-6
    }
    pub fn paving(&self, u: f64, v: f64) -> Option<f64> {
        let [x, z] = self.at(u, v);
        Some(self.land.paving(x, z)).filter(|y| y.is_finite())
    }
    fn base(&self, x: f64, z: f64) -> f64 {
        let ground = self.land.ground(x, z);
        if self.apron.court {
            return ground + 0.04;
        }
        // The yards of the town came through the walk, which lay lower than some of them.
        let cover = self.land.covering(x, z);
        if (COVER[0]..COVER[1]).contains(&(cover - ground)) { js::max(ground + LIFT, cover + 0.015) } else { ground + LIFT }
    }
    /// The highest that the floor may lie without covering a step. The ground at `base` stays covered.
    pub fn under_steps(&self, u: f64, v: f64, base: f64) -> f64 {
        let held = if self.apron.court { HELD_COURT } else { HELD };
        js::max(base, self.flights.iter().map(|f| f.most(u, v, held)).fold(f64::INFINITY, js::min))
    }
    /// What cannot be laid lower: the covers of the ground and the pavement of a street.
    pub fn least(&self, u: f64, v: f64) -> f64 {
        let [x, z] = self.at(u, v);
        js::max(self.base(x, z), self.paving(u, v).unwrap_or(f64::NEG_INFINITY))
    }
    /// From the ground at `base` up to the pavement of the nearest street.
    fn rise(&self, x: f64, z: f64, base: f64) -> f64 {
        let share = |top: f64| {
            let most = if self.apron.raised { LIFTED } else { self.walked[1] };
            let over = js::max(self.walked[0] - (top - base), top - base - most);
            js::max(0., js::min(1., 1. - over / FADE))
        };
        let top = self.land.paving(x, z);
        if top.is_finite() {
            return base + (top - UNDER - base) * share(top);
        }
        let near = self.kerbs.iter().filter_map(|k| k.away(x, z)).filter(|k| k[0] < RAMP[1]).min_by(|a, b| a[0].total_cmp(&b[0]));
        let Some([away, top]) = near else { return base };
        let up = top - UNDER - base;
        // The forecourts have a ramp of their own.
        let long = if self.apron.court { RAMP[0] } else { js::max(RAMP[0], js::min(RAMP[1], js::abs(up) * SLOPE)) };
        base + up * js::max(0., 1. - away / long) * share(top)
    }
    /// The walk away from the apron.
    pub fn level(&self, u: f64, v: f64) -> f64 {
        let [x, z] = self.at(u, v);
        let base = self.base(x, z);
        js::min(self.rise(x, z, base), self.under_steps(u, v, base))
    }
    /// The apron at a point of it. It slopes evenly from the mouth to its outer edge, where the walk
    /// goes on. Beside and behind an entrance without steps it lies as the walk does.
    pub fn sloped(&self, u: f64, v: f64) -> f64 {
        let a = &self.apron;
        let [left, right, ahead, rear] = a.out;
        let part = |way: f64, long: f64| if long > 0. { way / long } else { 0. };
        let ways = [part(-self.half - u, left), part(u - self.half, right), part(a.brink - v, ahead), part(v - self.back, rear)];
        let t = js::min(1., js::max(0., js::max_of(ways)));
        let [x, z] = self.at(u, v);
        let (inner, outer, most) = if let Some(y) = a.flat {
            (y + 0.05, y + 0.05, f64::INFINITY)
        } else {
            let base = self.base(x, z);
            let most = self.under_steps(u, v, base);
            let outer = js::min(self.rise(x, z, base), most);
            (if a.raised || self.climbs { outer } else { base }, outer, most)
        };
        // Up to the threshold before the mouth and round its corners only. Along the walls, which go
        // down into the ground, the floor would fold within the narrow strip beside them (Gwanaksan 1).
        let inner = a.sill.map_or(inner, |sill| {
            let along = js::max(0., js::min(1., (v + self.back) / CORNER));
            sill + (js::min(outer, sill) - sill) * along
        });
        let mut y = inner + (outer - inner) * t;
        if a.sill.is_some() && a.flat.is_none() {
            // The threshold is level with the ground before the mouth. Beside and behind an entrance
            // on a slope the land lies higher, and it covered the apron there (exit 8 of Hanti).
            let past = js::max(0., js::min(1., (v + self.back) / PAST));
            y += js::max(0., self.base(x, z) - y) * past;
        }
        let y = js::min(y, most);
        // 출구에 닿는 안쪽 가장자리도 함께다. 거기만 낮은 땅까지 내려가, 뒤의 앞바닥이 정면 보 밑으로 비스듬히 보였다(동대문 4).
        if v > self.back - 1e-6 { js::max(y, a.rear) } else { y }
    }
    /// What the things of an exit stand on, 5 cm below the top of its paving. The slopes beside
    /// the way out to a street end there as well.
    pub fn footing(&self, u: f64, v: f64) -> f64 {
        if let Some(high) = self.apron.flat {
            return high;
        }
        if self.apron.court || super::hall_stands::plain_halls() {
            let [x, z] = self.at(u, v);
            return self.land.ground(x, z);
        }
        self.paving(u, v).unwrap_or_else(|| self.level(u, v)) - 0.05
    }
    /// What people walk on: the pavement of the street, the apron or the walk.
    pub fn top(&self, u: f64, v: f64) -> f64 {
        let own = if self.within(u, v) { self.sloped(u, v) } else { self.level(u, v) };
        js::max(own, self.paving(u, v).unwrap_or(f64::NEG_INFINITY))
    }
    /// The entrance itself, at the level where the apron meets it.
    pub fn slab(&self) -> [Vector3; 4] {
        let (a, brink) = (self.half, self.apron.brink);
        [(-a, brink), (a, brink), (a, self.back), (-a, self.back)].map(|(u, v)| self.point([u, self.apron.sill.unwrap_or_else(|| self.sloped(u, v)), v]))
    }
    /// The longest piece of the apron.
    fn size(&self) -> f64 {
        if self.flights.is_empty() { PIECE } else { FINE }
    }
    /// Where the pieces meet along an outer edge of the apron from `a` to `b`. The walk beside it is cut at
    /// the same places, or the ground shows through the seam where the floor bends (Gusan 2).
    pub fn seam(&self, a: f64, b: f64) -> Vec<f64> {
        let count = js::max(1., js::ceil((b - a) / self.size()));
        js::range_to(0., count).map(|k| a + (b - a) * k / count).collect()
    }
    /// The apron in pieces that follow the ground.
    pub fn pieces(&self) -> Vec<Piece> {
        let [u0, u1, v0, v1] = self.bounds();
        let (half, brink, back) = (self.half, self.apron.brink, self.back);
        let inner = [[-half, brink], [half, brink], [half, back], [-half, back]];
        let outer = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        let [left, right, ahead, rear] = self.apron.out;
        // The four sides have as many rows, so that their corners fit.
        let size = self.size();
        let rows = js::max(1., js::ceil(js::max_of(self.apron.out) / size));
        let mut all = vec![];
        for (i, distance) in [ahead, right, rear, left].into_iter().enumerate() {
            if distance <= 0. {
                continue;
            }
            let j = (i + 1) % 4;
            let long = js::hypot(&[outer[j][0] - outer[i][0], outer[j][1] - outer[i][1]]);
            let count = js::max(1., js::ceil(long / size));
            let place = |k: f64, t: f64| {
                let on = |ring: &[[f64; 2]; 4], n: usize| ring[i][n] + (ring[j][n] - ring[i][n]) * k / count;
                let [u, v] = [0, 1].map(|n| on(&inner, n) + (on(&outer, n) - on(&inner, n)) * t / rows);
                [u, self.sloped(u, v), v]
            };
            for t in js::range(0., rows) {
                for k in js::range(0., count) {
                    let corners = [place(k, t), place(k + 1., t), place(k + 1., t + 1.), place(k, t + 1.)];
                    all.push(Piece { corners, outer: t + 1. >= rows });
                }
            }
        }
        all
    }
    pub fn world(&self, corners: [[f64; 3]; 4]) -> [Vector3; 4] {
        corners.map(|p| self.point(p))
    }
    /// Guide blocks from one point to another, `half` wide to both sides, on
    /// whatever lies there. `shut` is where none are laid.
    pub fn strip(&self, b: &Batch, key: Mat, from: [f64; 2], to: [f64; 2], half: f64, shut: &dyn Fn(f64, f64) -> bool) {
        let (du, dv) = (to[0] - from[0], to[1] - from[1]);
        let long = js::hypot(&[du, dv]);
        if long < 0.05 {
            return;
        }
        let (du, dv) = (du / long, dv / long);
        let on = |t: f64, o: f64| [from[0] + du * t - dv * o, from[1] + dv * t + du * o];
        let y = |t: f64, o: f64| {
            let [u, v] = on(t, o);
            self.top(u, v)
        };
        let n = js::max(1., js::round(long / BLOCK));
        for i in js::range(0., n) {
            let (t0, t1) = (long * i / n, long * (i + 1.) / n);
            let mid = (t0 + t1) / 2.;
            let [u, v] = on(mid, 0.);
            let [x, z] = self.at(u, v);
            if shut(x, z) {
                continue;
            }
            let places = [(t1, -half), (t1, half), (t0, half), (t0, -half)];
            let mut tops = places.map(|(t, o)| y(t, o));
            // The kerb of a pavement may lie between the ends of a block.
            let [a, c, d, f] = tops;
            let over = [(-half, (a + f) / 2.), (0., (a + c + d + f) / 4.), (half, (c + d) / 2.)].map(|(o, h)| y(mid, o) - h);
            let lift = PROUD + js::max(0., js::max_of(over));
            tops = tops.map(|y| y + lift);
            let corners = [0, 1, 2, 3].map(|k| {
                let [u, v] = on(places[k].0, places[k].1);
                [u, tops[k], v]
            });
            guide_blocks(b, key, self.world(corners));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::land::Surface;
    use crate::scene::subway_entrances::entrances;

    /// Waves of land beside a street along Z whose pavement begins at `x` and
    /// lies half a metre higher.
    struct Beside(f64);
    impl Surface for Beside {
        fn ground(&self, x: f64, z: f64) -> f64 {
            20. + 0.4 * js::sin(x * 0.5) + 0.4 * js::cos(z * 0.4)
        }
    }
    impl Land for Beside {
        fn paving(&self, x: f64, _: f64) -> f64 {
            if (self.0..self.0 + 2.66).contains(&x) { 20.9 } else { f64::NEG_INFINITY }
        }
        fn pavement_edges(&self, [_, z, _, v]: [f64; 4]) -> Vec<SideTrack> {
            vec![SideTrack { x: self.0, z, u: self.0, v, y: 20.9, h: 20.9 }]
        }
    }
    fn floor<'a>(land: &'a dyn Land, e: &Entrance, sill: Option<f64>) -> ExitFloor<'a> {
        let apron = Apron {
            brink: -e.length / 2., out: [1.6, 1.6, 4.5, 2.4], sill, flat: None, raised: false,
            rear: f64::NEG_INFINITY, court: false, to_street: None, beside: None,
        };
        ExitFloor::new(land, e, apron)
    }

    #[test]
    fn the_apron_and_the_walk_meet_at_one_level() {
        let e = entrances().next().unwrap();
        for away in [2., 4., 9.] {
            let land = Beside(e.x + away);
            for sill in [None, Some(21.3)] {
                let f = floor(&land, e, sill);
                assert_eq!(f.kerbs.len(), 1);
                for p in f.pieces().iter().filter(|p| p.outer) {
                    for [u, y, v] in &p.corners[2..] {
                        assert!(js::abs(y - f.level(*u, *v)) < 1e-6, "{away} {u:.2} {v:.2}");
                    }
                }
            }
        }
    }
    /// Level land below the same street.
    struct Low(f64);
    impl Surface for Low {
        fn ground(&self, _: f64, _: f64) -> f64 {
            20.
        }
    }
    impl Land for Low {
        fn paving(&self, x: f64, z: f64) -> f64 {
            Beside(self.0).paving(x, z)
        }
        fn pavement_edges(&self, around: [f64; 4]) -> Vec<SideTrack> {
            Beside(self.0).pavement_edges(around)
        }
    }
    /// Steps up to the mouth and beside a landing, with a street above them on one hand.
    #[test]
    fn the_floor_stays_under_the_steps() {
        let e = entrances().next().unwrap();
        for away in [1., 2., 4.] {
            let land = Low(e.x + away);
            let mut f = floor(&land, e, None);
            let (half, front) = (e.width / 2., -e.length / 2.);
            let top = 20.5;
            f.flights = vec![
                Flight { from: [0., front], way: [0., -1.], long: 1.4, half, top: half, under: [top - 0.155; 2], treads: vec![[0., 1.1, top], [1.1, 1.4, top - 0.155]] },
                Flight { from: [-half, front - 0.9], way: [-1., 0.], long: 0.9, half: 0.9, top: 0.9, under: [top, top + 0.45], treads: (0..3).map(|i| [0.3 * f64::from(i), 0.3 * f64::from(i + 1), top + 0.15 * f64::from(i + 1)]).collect() },
            ];
            assert!(f.kerbs.len() == 1);
            for [u, y, v] in f.flights.iter().flat_map(Flight::places).collect::<Vec<_>>() {
                let own = if f.within(u, v) { f.sloped(u, v) } else { f.level(u, v) };
                assert!(own <= y - BELOW + 1e-9, "{away} {u:.2} {v:.2}: {:.3}", own - y);
            }
            // The walk is cut where these pieces end.
            let [u0, u1, v0, v1] = f.bounds();
            let (us, vs) = (f.seam(u0, u1), f.seam(v0, v1));
            let on = |list: &[f64], x: f64| list.iter().any(|y| js::abs(x - y) < 1e-6);
            for [u, _, v] in f.pieces().iter().filter(|p| p.outer).flat_map(|p| [p.corners[2], p.corners[3]]) {
                assert!(on(&us, u) && on(&vs, v), "{away} {u:.2} {v:.2}");
            }
            // The floor is still one at the edge of the apron.
            for [u, y, v] in f.pieces().iter().filter(|p| p.outer).flat_map(|p| [p.corners[2], p.corners[3]]) {
                assert!(js::abs(y - f.level(u, v)) < 1e-6, "{away} {u:.2} {v:.2}");
            }
        }
    }
    /// The threshold is reached before the mouth, and the floor beside the walls stays level.
    #[test]
    fn the_floor_does_not_fold_along_the_walls() {
        let e = entrances().next().unwrap();
        let land = Low(e.x + 60.);
        let f = floor(&land, e, Some(20.5));
        let (half, back) = (e.width / 2., e.length / 2.);
        for u in [-half, 0., half] {
            assert!(js::abs(f.sloped(u, -back) - 20.5) < 1e-9);
        }
        for u in [-half, half, half + 0.8] {
            for v in [-back + CORNER, 0., back] {
                assert!(js::abs(f.sloped(u, v) - f.level(u, v)) < 1e-9, "{u:.2} {v:.2}");
            }
        }
        assert!(f.slab().iter().all(|p| js::abs(p.y - 20.5) < 1e-9));
    }
    /// Nor does any corner behind an exit with stairs hang below the beam over them.
    #[test]
    fn the_apron_behind_stays_over_the_stairs() {
        let e = entrances().next().unwrap();
        let land = Low(e.x + 60.);
        let mut f = floor(&land, e, Some(21.));
        f.apron.rear = 20.8;
        let behind: Vec<f64> = f.pieces().iter().flat_map(|p| p.corners).filter(|p| p[2] > f.back - 1e-6 && js::abs(p[0]) < f.half + 1e-6).map(|p| p[1]).collect();
        assert!(behind.len() > 4 && behind.iter().all(|y| *y > 20.8 - 1e-9), "{behind:?}");
    }
    #[test]
    fn the_land_does_not_come_through() {
        let e = entrances().next().unwrap();
        let land = Beside(e.x + 6.);
        let f = floor(&land, e, None);
        for p in f.pieces() {
            for n in 0..2 {
                // The middle of each side and of the piece.
                for (i, j) in [(n, n + 1), (n, n + 2)] {
                    let [u, y, v] = [0, 1, 2].map(|k| (p.corners[i][k] + p.corners[j][k]) / 2.);
                    let [x, z] = f.at(u, v);
                    assert!(y > land.ground(x, z), "{u:.2} {v:.2}: {:.3}", y - land.ground(x, z));
                }
            }
        }
    }
    /// 석계 2번에서는 끝나는 보도의 마구리로도 바닥이 턱 없이 오르고, 다른 출구는 그대로다.
    #[test]
    fn the_floor_climbs_to_the_end_of_a_pavement_at_seokgye_two() {
        /// `Beside`의 보도가 `z`에서 끝난다.
        struct Ending {
            x: f64,
            z: f64,
        }
        impl Surface for Ending {
            fn ground(&self, _: f64, _: f64) -> f64 {
                20.4
            }
        }
        impl Land for Ending {
            fn paving(&self, x: f64, z: f64) -> f64 {
                if z <= self.z { Beside(self.x).paving(x, z) } else { f64::NEG_INFINITY }
            }
            fn pavement_edges(&self, _: [f64; 4]) -> Vec<SideTrack> {
                vec![SideTrack { x: self.x, z: self.z - 30., u: self.x, v: self.z, y: 20.9, h: 20.9 }]
            }
        }
        for e in entrances().filter(|e| e.station == "석계") {
            let land = Ending { x: e.x + 3., z: e.z - 5. };
            let f = floor(&land, e, None);
            let row: Vec<f64> = js::through(0.01, 6., 0.1).map(|d| f.rise(land.x + 1., land.z + d, 20.465)).collect();
            if seokgye_two(e) {
                assert_eq!((e.exit, f.kerbs.len()), ("2", 2));
                assert!(js::abs(row[0] - 20.87) < 0.01, "{row:?}");
                assert!(row.windows(2).all(|w| w[1] <= w[0] && w[0] - w[1] < 0.05), "{row:?}");
            } else {
                assert_eq!(f.kerbs.len(), 1);
                assert!(row.iter().all(|y| *y == 20.465), "{row:?}");
            }
        }
        assert_eq!(entrances().filter(|e| seokgye_two(e)).count(), 1);
    }
    /// 석계 2번의 앞바닥은 벽에 닿는 쪽에서도 옆의 보도를 따라 올라, 뒤의 왼쪽에 턱이 남지 않는다.
    #[test]
    fn the_inner_edge_follows_the_pavement_at_seokgye_two() {
        let e = entrances().find(|e| seokgye_two(e)).unwrap();
        let land = Low(e.x + 5.);
        let f = floor(&land, e, None);
        let pieces = f.pieces();
        assert!(pieces.iter().any(|p| p.corners[..2].iter().any(|[u, y, v]| {
            let [x, z] = f.at(*u, *v);
            *y > f.base(x, z) + 0.05
        })));
        for [u, y, v] in pieces.iter().flat_map(|p| p.corners) {
            assert!(js::abs(y - f.level(u, v)) < 1e-6, "{u:.2} {v:.2}");
        }
    }
    /// Nor beside or behind an entrance whose threshold lies under the land there.
    #[test]
    fn the_land_does_not_cover_the_apron_behind_a_low_threshold() {
        let e = entrances().next().unwrap();
        let land = Beside(e.x + 6.);
        let f = floor(&land, e, Some(19.));
        for [u, y, v] in f.pieces().iter().flat_map(|p| p.corners).filter(|p| p[2] > f.apron.brink + PAST) {
            let [x, z] = f.at(u, v);
            assert!(y > land.ground(x, z), "{u:.2} {v:.2}: {:.3}", y - land.ground(x, z));
        }
        assert!(js::abs(f.sloped(0., f.apron.brink) - 19.) < 1e-9);
    }
    #[test]
    fn the_walk_climbs_to_the_street_without_a_step() {
        let e = entrances().next().unwrap();
        let land = Beside(e.x + 7.);
        let f = floor(&land, e, None);
        let [x, z] = [e.x + 7., e.z];
        assert!(js::abs(f.rise(x - 0.01, z, 20.4) - 20.87) < 0.01);
        // Towards the street from outside, but not from the carriageway.
        assert_eq!(f.rise(x + 2.7, z, 20.4), 20.4);
        let row: Vec<f64> = js::through(-6., 0., 0.1).map(|d| f.rise(x + d - 0.001, z, 20.4)).collect();
        assert!(row.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.03), "{row:?}");
    }
}
