//! 두정 남쪽에서 천안으로 가는 두 완행 선로가 고가로 오르고, 그 사이로 경부 본선이 지나간다. 하행의 고가(OSM 482424286)가
//! 본선을 비스듬히 넘고 상행의 고가(624255521)는 서쪽에서 나란하다. 다리의 자리는 지도의 것이고 높이는 추정이다.
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::seoul::map::l1::open_roads;

/// 완행의 다리의 북쪽 끝과 남쪽 끝. 하행의 것이다. 상행은 131 m 남쪽에서 시작하지만 한 구간으로 짓는다.
pub const BRIDGE: [f64; 4] = [15199., 82135., 15094., 82621.];
/// 그 밑을 지나는 본선과 옆 선로의 [z, 레일 높이]. 북쪽 끝은 두정 구내, 남쪽 끝은 천안 앞의 완행과 같은 높이이고, 사이는
/// 땅의 높이(line1_profile.rs)에 맞춘 추정이다. 완행의 다리는 7.5 m쯤 위다. 천안에서는 완행과 같은 높이이고(두 낮은 섬도 그
/// 높이에 놓인다), 완행이 서쪽으로 떠난 z 84280 남쪽은 표고에 맞춘 추정이다.
const RAILS: [[f64; 2]; 20] = [
    [81510., 52.9], [81690., 50.6], [81950., 47.9], [82150., 45.7], [82330., 44.5], [82500., 43.5], [82700., 42.4], [83100., 41.2],
    [83500., 40.1], [83620., 38.6], [83720., 37.4], [83770., 37.2], [83960., 37.2], [84020., 37.1], [84120., 36.2], [84220., 35.25],
    [84280., 34.8], [84330., 34.6], [84465., 35.6], [84680., 35.6],
];
/// 완행이 본선 옆으로 다 내려온 자리. 여기부터는 `EDGE`의 동쪽만 본선의 높이를 따른다.
const LEVEL: f64 = 83500.;
/// 완행과 본선 사이의 [z, x]. 완행의 하행에서 12~25 m 동쪽이다. 두 높이가 같아 어느 쪽을 따라도 이어진다.
const EDGE: [[f64; 2]; 4] = [[83500., 14980.], [84120., 14888.], [84330., 14856.], [84680., 14800.]];
/// 그 동쪽으로 이만큼부터 본선의 높이를 놓기 시작해 둘째 값에서 다 놓는다. 하행 본선은 46 m 안에 있다.
const YARD: [f64; 2] = [50., 90.];
/// 두정 남쪽에서 천안의 남쪽까지 경부 본선의 하행(OSM 624334358, 1205424181, 571156258, 571156257, 571156266, 985750771, 571156265)의
/// 마디. 배경 선로도 같은 마디로 놓인다.
#[rustfmt::skip]
const DOWN: [[f64; 2]; 35] = [
    [15122.55, 81430.03], [15136.07, 81626.13], [15140.95, 81701.02], [15142.95, 81731.69], [15146.77, 81771.58],
    [15162.33, 81997.81], [15171.71, 82138.93], [15174.13, 82302.95], [15166.27, 82421.11], [15165.2, 82442.92],
    [15163.33, 82484.47], [15158.86, 82554.97], [15146.77, 82729.03], [15081.56, 83108.87], [15059.97, 83238.39],
    [15049.77, 83302.37], [15031.77, 83409.65], [15009.69, 83552.14], [15000.21, 83608.87], [14995.7, 83650.58],
    [14992.85, 83688.95], [14987.91, 83758.17], [14975.75, 83843.24], [14959.91, 83941.15], [14957.44, 83956.48],
    [14924.38, 84160.23], [14912.71, 84204.02], [14901.8, 84247.64], [14891.93, 84299.47], [14884.73, 84337.25],
    [14871.1, 84430.98], [14859.92, 84497.19], [14843.71, 84602.79], [14842.29, 84661.91], [14847.08, 84728.88],
];
/// 그 상행(OSM 624334357, 1205424184, 571156259, 571156260, 571156263, 985750772, 571156264).
#[rustfmt::skip]
const UP: [[f64; 2]; 27] = [
    [15118.28, 81431.22], [15136.78, 81690.7], [15142.28, 81769.33], [15157.82, 81999.48], [15165.63, 82140.44],
    [15169.18, 82304.77], [15162.31, 82424.24], [15161.44, 82445.79], [15159.23, 82486.25], [15148.87, 82573.12],
    [15132.92, 82677.48], [15091.69, 82934.23], [15071.57, 83059.75], [15055.93, 83152.7], [15043.78, 83241.56],
    [15030.87, 83318.21], [15009.45, 83451.56], [15001.15, 83509.24], [14992.62, 83553.82], [14961.08, 83759.03],
    [14931.97, 83938.88], [14897.73, 84150.36], [14881.91, 84253.32], [14879.24, 84270.71], [14847.86, 84474.87],
    [14826.4, 84602.79], [14835.17, 84729.37],
];
/// 천안의 두 낮은 섬 안쪽에 닿는 부본선. 상행 쪽(OSM 985750773, 624255466)과 하행 쪽(985750774, 624334437)이다.
#[rustfmt::skip]
const UP_LOOP: [[f64; 2]; 10] = [
    [15001.15, 83509.24], [14992.62, 83594.09], [14984.79, 83677.98], [14976.24, 83728.4], [14942.92, 83940.46],
    [14909.59, 84152.52], [14892.32, 84262.41], [14884.5, 84314.13], [14864.57, 84447.37], [14859.92, 84497.19],
];
#[rustfmt::skip]
const DOWN_LOOP: [[f64; 2]; 5] = [
    [15000.21, 83608.87], [14969.82, 83794.73], [14947.81, 83939.38], [14913.42, 84154.19], [14891.93, 84299.47],
];

/// 두 본선의 가운데(OSM 1205424181, 571156258, 571156257).
const MAINS: [[f64; 2]; 9] = [
    [15144.6, 81771.], [15160.2, 81998.], [15169.6, 82139.], [15172., 82303.], [15164.2, 82421.], [15161.2, 82484.], [15156.8, 82555.],
    [15144.7, 82729.], [15079.5, 83109.],
];
/// 본선의 서쪽에서 갈라지는 측선(OSM 624255491)의 북쪽 끝.
const SIDING: [[f64; 2]; 2] = [[15152.2, 82496.9], [15110.9, 82773.3]];

fn here(c: &Course, x: f64, z: f64) -> bool {
    !crate::material::WEB_LOOK
        && c.line.shared
        && c.line.code.starts_with("K1")
        && (if z < LEVEL { 14950. } else { 14800. }..15260.).contains(&x)
        && (RAILS[0][0]..RAILS[RAILS.len() - 1][0]).contains(&z)
        && (z < LEVEL || x > edge(z))
}
fn read(table: &[[f64; 2]], z: f64) -> f64 {
    let i = table[1..table.len() - 1].iter().filter(|p| p[0] <= z).count();
    let ([a, p], [b, q]) = (table[i], table[i + 1]);
    mix(p, q, js::max(0., js::min(1., (z - a) / (b - a))))
}
fn edge(z: f64) -> f64 {
    read(&EDGE, z)
}
/// 본선의 레일 높이와 그 높이를 따르는 몫. 두 끝에서 0이다.
pub fn rail(c: &Course, x: f64, z: f64) -> Option<(f64, f64)> {
    if !here(c, x, z) {
        return None;
    }
    let last = if x > edge(z) { RAILS[RAILS.len() - 1][0] } else { LEVEL };
    let end = js::min(z - RAILS[0][0], last - z);
    // 천안 구내의 동쪽 끝에서는 땅의 높이로 돌아간다.
    let east = smoothstep(YARD[0], YARD[1], x - edge(z)) * smoothstep(LEVEL - 60., LEVEL, z);
    Some((read(&RAILS, z), smoothstep(0., 60., end) * (1. - east)))
}
/// 천안의 네 선로 [상행 본선, 상행 쪽 부본선, 하행 쪽 부본선, 하행 본선]. 동쪽으로 가며 센다.
const ROADS: [&[[f64; 2]]; 4] = [&UP, &UP_LOOP, &DOWN_LOOP, &DOWN];
/// 지도의 점이 이 네 선로의 마디인가. 간선 열차(`Main`)가 `RAILS`의 높이로 달리므로, 배경 선로의 갈래를 맞출 때(sidetrack_support.rs)
/// 이 점의 높이는 그대로 둔다.
pub fn on_road(c: &Course, x: f64, z: f64) -> bool {
    /// 지도의 좌표는 0.1 m로 반올림되어 있다. 옆 선로는 갈라진 데서도 다음 마디에서 이보다 멀다.
    const SAME: f64 = 0.3;
    if crate::material::WEB_LOOK || !c.line.shared || !c.line.code.starts_with("K1") {
        return false;
    }
    if !(14700. ..15300.).contains(&x) || !(81400. ..84750.).contains(&z) {
        return false;
    }
    ROADS.iter().flat_map(|road| road.windows(2)).any(|w| {
        let ([a, b], [u, v]) = (w[0], w[1]);
        let (dx, dz) = (u - a, v - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
        js::hypot(&[a + t * dx - x, b + t * dz - z]) < SAME
    })
}
/// `d`의 수직선이 그 선로와 만나는 자리.
fn meet(c: &Course, road: usize, d: f64) -> Option<Meet> {
    let p = c.frame(d);
    let (mut s, mut out) = (0., None::<(f64, Meet)>);
    for w in ROADS[road].windows(2) {
        let ([a, b], [u, v]) = (w[0], w[1]);
        let long = js::hypot(&[u - a, v - b]);
        let [t, r] = [(a, b), (u, v)].map(|(x, z)| (x - p.x) * p.dx + (z - p.z) * p.dz);
        if t != r && js::min(t, r) <= 0. && js::max(t, r) >= 0. {
            let k = t / (t - r);
            let (x, z) = (mix(a, u, k), mix(b, v, k));
            let off = (z - p.z) * p.dx - (x - p.x) * p.dz;
            if out.as_ref().is_none_or(|o| js::abs(off) < o.0) {
                out = Some((js::abs(off), Meet { off: p.flat(off) * c.layout_sign(d), x, z, s: s + long * k }));
            }
        }
        s += long;
    }
    out.map(|o| o.1)
}
struct Meet {
    /// 배치 좌표의 좌우 거리.
    off: f64,
    x: f64,
    z: f64,
    /// 선로를 따라 남쪽으로 잰 거리.
    s: f64,
}
/// 천안의 네 선로 가운데 하나의 좌우 거리. 번호는 `ROADS`의 차례다.
pub fn road_at_cheonan(c: &Course, road: usize, d: f64) -> Option<f64> {
    meet(c, road, d).map(|m| m.off)
}

/// 줄기가 그리던 본선이 두정 남쪽에서 끝난 뒤, 천안을 지나 1호선의 장면을 벗어날 때까지의 경부 본선 하나.
pub struct Main {
    from: f64,
    /// 열차를 그리는 두 끝. 표는 그 남쪽으로 조금 더 가, 반쯤 사라진 열차도 차 사이가 그대로다.
    shown: [f64; 2],
    /// `STEP`마다 좌우 거리, 선로를 따라 `d`가 느는 쪽으로 잰 거리, 레일의 높이.
    rows: Vec<[f64; 3]>,
}
impl Main {
    pub const STEP: f64 = 2.;
    /// `from`부터 `STEP`마다 적은 표에서. 그 가운데 `shown`에서만 열차를 그린다.
    pub fn new(from: f64, shown: [f64; 2], rows: Vec<[f64; 3]>) -> Self {
        Self { from, shown, rows }
    }
    fn read(&self, d: f64) -> Option<[f64; 3]> {
        let u = (d - self.from) / Self::STEP;
        let last = self.rows.len().checked_sub(1).filter(|last| u >= 0. && u <= *last as f64)?;
        let i = (u as usize).min(last - 1);
        Some(std::array::from_fn(|k| mix(self.rows[i][k], self.rows[i + 1][k], u - i as f64)))
    }
    /// 이 열차의 배치 좌표에서 잰 좌우 거리.
    pub fn axis(&self, d: f64) -> Option<f64> {
        self.read(d).filter(|_| (self.shown[0]..=self.shown[1]).contains(&d)).map(|r| r[0])
    }
    pub fn level(&self, d: f64) -> Option<f64> {
        self.read(d).map(|r| r[2])
    }
    /// `d`에서 이 선로를 따라 `run`만큼 간 자리. 두 노선이 25도까지 비껴가므로 완행의 거리로 재면 차 사이가 2 m 벌어진다.
    pub fn along(&self, d: f64, run: f64) -> Option<f64> {
        /// 가장 긴 편성의 반보다 멀리서는 이 선로의 차가 보이지 않는다.
        const NEAR: f64 = 500.;
        let last = self.rows.len() - 1;
        let u = (d - self.from) / Self::STEP;
        if u < -NEAR / Self::STEP || u > last as f64 + NEAR / Self::STEP {
            return None;
        }
        // 두 끝 너머로는 마지막 칸의 비율로 잇는다.
        let i = (js::max(u, 0.) as usize).min(last - 1);
        let to = mix(self.rows[i][1], self.rows[i + 1][1], u - i as f64) + run;
        let i = self.rows.partition_point(|r| r[1] <= to).clamp(1, last);
        let (p, q) = (self.rows[i - 1][1], self.rows[i][1]);
        Some(self.from + (i as f64 - 1. + (to - p) / (q - p)) * Self::STEP)
    }
}
/// 그 하행과 상행. 1호선의 두정과 천안을 지나는 열차에만 있다.
pub fn mains(c: &Course) -> Option<&[Main; 2]> {
    /// 줄기의 본선이 끝나는 자리를 찾는 범위. 두정에서 잰다.
    const NORTH: [f64; 2] = [200., 400.];
    /// 천안에서 이만큼 남쪽에서 1호선은 서쪽으로 꺾여, 하행 본선이 벌써 70 m 떨어져 있다.
    const SOUTH: f64 = 500.;
    /// 그 너머의 표.
    const MORE: f64 = 90.;
    /// 줄기의 자리와 지도의 자리는 10 cm쯤 다르다. 배경 선로는 첫 칸에서 줄기의 끝에 이어진다.
    const JOIN: f64 = 15.;
    struct Found(Option<[Main; 2]>);
    if crate::material::WEB_LOOK || c.line.code != "K1S" || !c.line.shared {
        return None;
    }
    let find = || {
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
        let (dujeong, cheonan) = (at("P168")?, at("P169")?);
        let end = js::through(NORTH[0], NORTH[1], 0.5).map(|t| dujeong + t * c.dir).take_while(|d| open_roads(c, *d).is_some()).last()?;
        let last = open_roads(c, end)?;
        let rail = |m: &Meet| read(&RAILS, m.z);
        let road = |k: usize| {
            let id = [3, 0][k];
            let first = meet(c, id, end)?;
            let [x, y] = [last[2 + k][0] - first.off, c.frame(end).y + last[2 + k][1] - rail(&first)];
            let mut rows = vec![];
            for t in js::through(0., js::abs(cheonan + (SOUTH + MORE) * c.dir - end), Main::STEP) {
                let m = meet(c, id, end + t * c.dir)?;
                let (near, level) = (1. - smoothstep(0., JOIN, t), 1. - smoothstep(0., 60., t));
                rows.push([m.off + x * near, m.s * c.dir, rail(&m) + y * level]);
            }
            let from = if c.dir > 0. { end } else { end - (rows.len() - 1) as f64 * Main::STEP };
            if c.dir < 0. {
                rows.reverse();
            }
            let south = cheonan + SOUTH * c.dir;
            Some(Main { from, shown: [js::min(end, south), js::max(end, south)], rows })
        };
        Some([road(0)?, road(1)?])
    };
    c.memo.peek(|| Found(find())).0.as_ref()
}
/// 땅을 본선보다 낮게 고를 자리. 40 m마다 있다.
pub fn spots(c: &Course) -> Vec<[f64; 3]> {
    let mut out = vec![];
    for w in MAINS.windows(2) {
        let n = js::ceil(js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]]) / 40.);
        for i in js::range(0., n) {
            let [x, z] = [0, 1].map(|k| mix(w[0][k], w[1][k], i / n));
            out.extend(rail(c, x, z).map(|(y, _)| [x, y, z]));
        }
    }
    out
}
/// 고가의 기둥이 이 자리에 서면 본선이나 측선의 열차에 닿는가.
pub fn blocked(c: &Course, x: f64, z: f64) -> bool {
    // 기둥의 반(1.2 m)과 열차의 여유(1.6 m)에, 본선은 두 선로 사이의 반(2.1 m)을 더한다.
    const ROOM: f64 = 3.;
    let near = |line: &[[f64; 2]], room: f64| {
        line.windows(2).any(|w| {
            let ([a, b], [u, v]) = (w[0], w[1]);
            let (dx, dz) = (u - a, v - b);
            let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)));
            js::hypot(&[a + t * dx - x, b + t * dz - z]) < room
        })
    };
    here(c, x, z) && (near(&MAINS, ROOM + 2.1) || near(&SIDING, ROOM))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::rail_ground::rail_decks;
    use crate::seoul::map::l1::decks_part;
    use crate::seoul::network::Database;

    /// 하행이 본선 위에 있는 동안 두 레일의 높이 차에 전차선과 거더가 들어가고, 거기가 다리 위다. 두 끝에서는 높이가 이어진다.
    #[test]
    fn the_down_road_clears_the_mains_it_crosses() {
        if crate::material::WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let [from, to] = decks_part(&c).unwrap();
        let (mut over, mut wrong) = (0, vec![]);
        for d in js::through(from, to + 1200., 5.) {
            for (x, up) in [(0., 0.), (crate::scene::way::gap_at(&c, d), c.beside(d))] {
                let p = c.place(d, x * c.layout_sign(d), 0.);
                let Some((y, part)) = rail(&c, p.x, p.z) else { continue };
                let own = p.y + up;
                if blocked(&c, p.x, p.z) {
                    over += 1;
                    if own - y < 7. || !rail_decks(&c).iter().any(|s| d > s.a && d < s.z) {
                        wrong.push(format!("{:.0}: {own:.1} {y:.1}", p.z));
                    }
                }
                if part < 0.5 && (own - y).abs() > 1. {
                    wrong.push(format!("끝 {:.0}: {own:.1} {y:.1}", p.z));
                }
            }
        }
        // 하행이 두 본선의 폭을 비스듬히 지나는 30 m쯤이다.
        assert!(over > 4 && wrong.is_empty(), "{over} {wrong:#?}");
    }
    /// 지도에서 반올림한 마디는 제 선로 위에 있고, 3 m 옆은 아니다. 다른 노선에서는 답하지 않는다.
    #[test]
    fn the_nodes_of_the_mains_are_found_on_them() {
        if crate::material::WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let ([c, _], [other, _]) = (db.trunk("K1S"), db.trunk("K6"));
        for [x, z] in ROADS.into_iter().flatten().map(|p| p.map(|v| (v * 10.).round() / 10.)) {
            assert!(on_road(&c, x, z), "{x} {z}");
            assert!(!on_road(&other, x, z), "6호선: {x} {z}");
        }
        // 하행 본선의 [15114.2, 82918.9] 둘레는 곧고, 옆 선로는 멀다.
        let [[a, b], [u, v]] = [DOWN[12], DOWN[13]];
        let long = js::hypot(&[u - a, v - b]);
        let (x, z) = ((a + u) / 2., (b + v) / 2.);
        assert!(on_road(&c, x, z) && !on_road(&c, x - (v - b) / long * 3., z + (u - a) / long * 3.));
    }
    /// 고가에서 내려오는 완행은 천안 북쪽의 측선이 갈라지기 전에 본선과 측선의 높이에 닿는다. 전에는 거기서 2.8 m 높아, 측선이
    /// 28~48 m 안에 54~86‰로 올랐다. 내려오는 비탈은 다른 고가와 같은 22‰쯤이다.
    #[test]
    fn the_locals_are_down_before_the_yard_of_cheonan() {
        if crate::material::WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let [from, to] = ["P168", "P169"].map(|code| c.stations.iter().find(|s| s.stop.code == code).unwrap().d);
        let (mut seen, mut high, mut steep) = (0, 0., 0.);
        for d in js::through(from + 1000., to, 5.) {
            let p = c.frame(d);
            steep = js::max(steep, js::abs(c.grade(d)));
            if (83190. ..LEVEL).contains(&p.z) {
                seen += 1;
                high = js::max(high, js::abs(p.y - read(&RAILS, p.z)));
            }
        }
        println!("높이 차 {high:.2} m, 비탈 {:.1}‰", steep * 1000.);
        assert!(seen > 50 && high < 0.6 && steep < 0.0225, "{seen} {high} {steep}");
    }
}
