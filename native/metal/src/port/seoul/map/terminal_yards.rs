//! 종점 너머의 차량기지로 드는 두 본선. 광교와 양촌의 승강장 너머에서 선형을 곧게 늘이지 않고 지도의 입출고선(OSM)을 따라가다가,
//! 두 선로의 점이 나란한 `end`에서 배경의 구내 선로(seoul-yards.bin)에 잇는다. 정차점과 승강장의 자리는 그대로다.
//! 두 역의 레일은 땅과 거의 같은 높이다(height.json). 지상역의 공통값(땅 위 6.5 m)이면 어귀가 둑 위에 선다.
use super::l1::{Pair, along_table};
use crate::course::{Course, Platform, Track};
use crate::js;
use crate::lines::{Line, mix, smoothstep};
use crate::material::WEB_LOOK;
use crate::scene::sidetrack_support::RAIL_TOP;
use crate::scene::stations::neighbour::ends_at;

/// 노선 하나의 끝에 이어진 기지.
struct Yard {
    line: &'static str,
    code: &'static str,
    name: &'static str,
    /// 하행의 거리가 기지 쪽으로 늘면 1, 줄면 -1.
    out: f64,
    /// 정차점에서 본선이 배경의 구내 선로로 넘어가는 자리까지(m). 지도의 두 선로가 모두 여기서 토막이 나뉜다.
    end: f64,
    /// 하행의 곧은 연장선에서 지도의 하행 선로까지. 앞의 값은 역에서 하행의 방향으로 잰 거리다. 오른쪽이 +다.
    lead: &'static [Pair],
    /// 승강장을 벗어난 두 선로의 간격과, 승강장의 간격에서 거기로 옮기는 두 끝.
    apart: f64,
    parting: [f64; 2],
    /// 넘겨주는 자리의 레일 높이. 표고에 노반 0.6 m를 얹은 추정이다.
    level: f64,
    /// 거기까지 내려가는 가장 큰 높이. 역이 높으면 다 내려가지 못하고, 나머지는 배경 선로가 내려간다.
    fall: f64,
}
/// 본선의 여유와 땅은 이만큼 앞에서 멈춘다. 넘겨받는 토막이 본선에 걸려 숨지 않게 한다.
const SHORT: f64 = 6.;
#[rustfmt::skip]
const YARDS: [Yard; 2] = [
    // 지도의 간격은 5.99~6.12 m, 땅의 표고는 78.0 m다. 사진(46511, 53828)에서 역의 선로와 기지의 선로가 한 높이에 있어 역의
    // 레일도 78.6 m에 둔다(height.json, 추정). 그래서 지금은 내려가지 않고 평평하게 넘어간다. `fall`은 역이 더 높을 때의 한도다.
    Yard {
        line: "Kg", code: "D19", name: "광교", out: 1., end: 180.4,
        lead: &[
            [78., 0.], [90., 0.2], [102., 0.82], [114., 1.42], [126., 2.], [138., 2.52],
            [150., 3.05], [162., 3.57], [180., 4.45], [200., 5.2], [220., 6.1],
        ],
        apart: 6.08, parting: [78., 142.], level: 78.6, fall: 2.7,
    },
    // 지도의 간격은 5.9~6.2 m, 넘기는 자리의 표고는 9.0 m다. 역의 레일은 사진(45544, 45547, 45550)에서 땅과 거의 같아 11.2 m에
    // 둔다(height.json, 추정). 그래서 1.6 m만 내려간다. `fall`은 평균 비탈 30‰의 한도다.
    Yard {
        line: "Km", code: "G100", name: "양촌", out: -1., end: 169.,
        lead: &[
            [-230., -4.88], [-212., -4.41], [-187., -3.7], [-169., -3.2], [-150., -2.87], [-130., -2.6],
            [-110., -2.33], [-90., -1.98], [-75., -1.62], [-60., -1.1], [-45., -0.42], [-30., 0.],
        ],
        apart: 6.12, parting: [30., 75.], level: 9.6, fall: 3.75,
    },
];
fn yard(line: &str) -> Option<&'static Yard> {
    YARDS.iter().find(|y| y.line == line)
}

/// 정차점 너머에도 지도의 선로가 이어지는 끝역. 광교, 양촌과 같은 방법으로 넘기지만, 높이는 역과 같게 두고 두 선로의 간격은 지도에서
/// 잰 표를 따른다. 넘겨받은 배경 선로가 거기서부터 땅으로 내려간다. 웹판의 모습에는 없다.
struct Tail {
    line: &'static str,
    code: &'static str,
    /// `Yard`의 것과 같다. 마디가 이 자리에서 0.5 m 넘게 떨어진 선로는 지도의 조각을 여기서 자른다(`cut`).
    out: f64,
    end: f64,
    /// 하행의 제 선형에서 지도의 하행 선로까지. 비어 있으면 옮기지 않는다.
    lead: &'static [Pair],
    /// 정차점에서 바깥으로 간 거리와 두 선로의 간격. 첫 값은 승강장의 간격이고, 비어 있으면 역의 간격 그대로다.
    gaps: &'static [Pair],
}
/// 연천의 상행(OSM). 191 m의 마디에서 두 선로가 3.6 m 떨어져 있고 223 m에서 하나가 된다. 105~140 m는 승강장의 간격에서 옮겨 가는
/// 자리라 지도보다 0.5 m까지 넓다(셈).
#[rustfmt::skip]
const YEONCHEON_GAPS: &[Pair] = &[
    [105., 12.38], [112., 12.32], [119., 11.94], [126., 11.1], [133., 9.94], [140., 8.9], [148., 8.07],
    [156., 7.3], [164., 6.5], [172., 5.68], [180., 4.84], [188., 3.98], [196., 3.09], [204., 2.16],
];
/// 춘천 너머 두 본선의 간격. 승강장 옆의 17.9 m에서 지도의 상행(OSM의 2번 선로)으로 옮긴다. 85~144 m는 완만하게 다듬은 추정이고
/// 그 너머는 지도다. 경춘선의 두 계통이 함께 쓴다.
#[rustfmt::skip]
const CHUNCHEON_GAPS: &[Pair] = &[
    [85., 17.9], [92., 17.82], [99., 17.6], [106., 17.28], [113., 16.9], [120., 16.5], [128., 16.07], [136., 15.72], [144.2, 15.51],
    [153., 15.38], [162.1, 15.25], [179.3, 14.44], [196.5, 13.71], [213.7, 12.88], [230.9, 12.19],
];
#[rustfmt::skip]
const TAILS: [Tail; 12] = [
    // 정차점 너머는 `jangam::extend`가 지도를 따라간다. 단선이라 넘기기만 한다. 앞의 마디(191 m)는 선형에서 0.5 m 벗어나 있다.
    Tail { line: "K7", code: "709", out: -1., end: 203.7, lead: &[], gaps: &[] },
    // 두 선로가 193 m의 분기기에서 기지 쪽으로 갈라지고, 그 사이에 X자 건넘선이 있다. 지도의 하행은 107~171 m에서 7.4 m를 옆으로
    // 간다. 승강장의 끝부터 반지름 240 m의 두 원호로 옮기느라 가운데에서는 지도와 1.7 m까지 다르다(셈).
    Tail {
        line: "K1D", code: "P157-1", out: 1., end: 193.,
        lead: &[
            [107., 0.], [115., 0.13], [123., 0.53], [131., 1.19], [139., 2.11], [147., 3.3], [155., 4.65],
            [163., 5.77], [171., 6.63], [179., 7.23], [187., 7.56], [193., 7.63], [205., 7.85], [220., 8.07],
        ],
        gaps: &[
            [107., 14.6], [115., 14.43], [123., 13.89], [131., 13.01], [139., 11.77], [147., 10.18], [155., 8.37],
            [163., 6.86], [171., 5.71], [179., 4.91], [187., 4.47], [193., 4.37], [205., 4.4], [220., 4.4],
        ],
    },
    // 하행은 제 중심선에 있다(`l1::hold_centre`).
    Tail { line: "K1", code: "100-3", out: -1., end: 191.4, lead: &[], gaps: YEONCHEON_GAPS },
    // 160 m 너머에서 K1의 줄기를 떠나 제 선형으로 옮겨 간다. 그 선형도 같은 중심선에 놓는다.
    Tail {
        line: "K1S", code: "100-3", out: -1., end: 191.4,
        lead: &[
            [-250., 16.73], [-240., 15.85], [-230., 14.96], [-220., 14.07], [-210., 13.17], [-200., 12.27], [-190., 11.35], [-180., 10.43],
            [-170., 9.49], [-160., 8.55], [-150., 7.6], [-140., 6.64], [-130., 5.67], [-120., 4.73], [-110., 3.84], [-100., 3.],
            [-90., 2.26], [-80., 1.62], [-70., 1.09], [-60., 0.68], [-45., 0.2], [-30., 0.],
        ],
        gaps: YEONCHEON_GAPS,
    },
    // 하행은 315 m까지 제 중심선에 있고(`l1::hold_centre`), 중심선이 끝나는 415 m까지 곧은 연장으로 돌아온다. 그만큼을 되돌려 지도의
    // 두 유치선을 따라가다가, 유치선이 막힌 끝(414 m) 너머에서 장항선의 두 본선이 되는 마디에 넘긴다. 양옆의 대피선은 그 앞에서 본선에
    // 다 붙는다(data/l1-loops.txt에서 440 m). 상행의 중심선은 300 m까지만 재므로 간격도 거기서부터 표가 잇는다. 첫 값은 역의 간격 그대로
    // 두고 지도의 4.08 m까지 100 m에 걸쳐 옮긴다. 처음부터 지도의 4.05 m를 적었을 때는 200 m에서 상행이 옆으로 0.25 m 튀었다.
    Tail {
        line: "K1S", code: "P177", out: 1., end: 462.1,
        lead: &[
            [300., 0.], [320., -0.01], [330., -0.12], [340., -0.33], [350., -0.64], [360., -1.03], [370., -1.49], [380., -1.88],
            [390., -2.29], [400., -2.6], [410., -2.79], [420., -2.8], [430., -2.72], [440., -2.6], [450., -2.5], [462.1, -2.43],
            [475., -2.5], [490., -2.65], [500., -2.75],
        ],
        gaps: &[
            [200., 4.3], [220., 4.28], [240., 4.24], [260., 4.18], [280., 4.13], [300., 4.08], [320., 4.06], [340., 4.05],
            [360., 4.04], [380., 3.88], [390., 3.93], [400., 4.1], [410., 4.42], [420., 4.82], [430., 5.14], [440., 5.28],
            [450., 5.29], [462.1, 5.22], [475., 5.22], [490., 5.2], [500., 5.2],
        ],
    },
    // 두 본선이 모두 지도와 0.2 m 안에 있어 넘기기만 한다. 하행의 마디에서 넘기고, 상행의 마디(159 m)는 2.6 m 앞이다. 사이의
    // 수인분당선은 제 선형을 따르므로 그대로다.
    Tail { line: "K4", code: "456", out: 1., end: 161.7, lead: &[], gaps: &[] },
    // 전철이 되돌아가는 4번 선로 하나다. 옆 선로의 표(stations/neighbour.rs)는 `moved`만큼 되돌려 제자리에 둔다.
    Tail {
        line: "Kc", code: "K138", out: 1., end: 180.8,
        lead: &[
            [107., 0.], [119., 0.04], [131., 0.18], [144., 0.42], [157., 0.66], [169., 0.8], [181., 0.84],
            [197., 0.8], [214., 0.65], [230., 0.55],
        ],
        gaps: &[],
    },
    // 하행은 지도와 0.2 m 안에 있다. 상행의 마디에서 넘기고, 하행의 칸(157~174 m)은 거기서 자른다. 전에는 상행이 85 m부터 4.3 m까지
    // 하행 쪽으로 좁아져, 지도의 2번 선로를 떠나 3번 선로 옆으로 갔다.
    Tail { line: "Kf", code: "P140", out: 1., end: 162.1, lead: &[], gaps: CHUNCHEON_GAPS },
    Tail { line: "KfG", code: "P140", out: 1., end: 162.1, lead: &[], gaps: CHUNCHEON_GAPS },
    // `sinnae::extend`가 171 m까지 지도를 따라간다. 지도의 본선은 거기서 5.5도 꺾여 유치선들로 갈라지는 마디(185 m)로 간다. 150 m부터
    // 반지름 450 m로 옮기느라 171 m에서는 지도와 0.4 m 다르다(셈). 두 방향이 한 선로를 쓰므로 간격은 없다.
    Tail {
        line: "K6", code: "648", out: 1., end: 185.3,
        lead: &[
            [150., 0.], [157., 0.05], [165., 0.25], [171., 0.49], [178., 0.87], [185.3, 1.38], [195., 2.15], [205., 2.93],
        ],
        gaps: &[],
    },
    // 두 방향이 2번 승강장의 한 선로를 쓴다. 지도의 본선은 승강장 끝의 분기기(91 m)에서 2.4도 꺾여 하행의 오른쪽으로 2 m를 갔다가 139 m에서
    // 돌아선다. 97 m부터 반지름 420 m로 옮기느라 그 사이에서는 지도와 0.5 m까지 다르다(다듬은 추정). 같은 분기기에서 갈라진 옆 유치선은
    // 본선의 여유에 걸려 156 m부터 보인다.
    Tail {
        line: "Kf", code: "K117", out: -1., end: 154.6,
        lead: &[
            [-200., 1.13], [-186., 1.22], [-170., 1.5], [-154.6, 1.66], [-145., 1.75], [-137., 1.65], [-129., 1.32], [-121., 0.87],
            [-113., 0.42], [-105., 0.1], [-97., 0.],
        ],
        gaps: &[],
    },
    // 망우선은 단선이고, 곧은 연장이 148 m의 마디까지 지도와 0.6 m 안에 있어 넘기기만 한다. 지도는 172 m부터 옆으로 휜다.
    Tail { line: "KfG", code: "119", out: -1., end: 147.8, lead: &[], gaps: &[] },
];
/// 이 선형이 끝나는 끝역마다 그 역. 도중에 떠나거나 끝나는 열차에는 없다. 신창 계통은 두 끝이 모두 있다.
fn tails(c: &Course) -> impl Iterator<Item = (&Platform, &'static Tail)> {
    let ends = [c.stations.first(), c.stations.last()];
    let rows = TAILS.iter().filter(move |t| !WEB_LOOK && c.line.shared && t.line == c.line.code);
    rows.filter_map(move |row| ends.into_iter().flatten().find(|s| s.stop.code == row.code).map(|s| (s, row)))
}
/// `Tail`의 하행 선형을 지도의 선로로 옮기는 거리.
pub fn lead(line: &Line, track: &Track, d: f64) -> f64 {
    let rows = TAILS.iter().filter(|t| !WEB_LOOK && t.line == line.code && !t.lead.is_empty());
    // 한 노선의 두 표는 저마다 제 역의 너머에만 값이 있다.
    let stop = |row: &Tail| track.stops.iter().find(|s| line.stops[s.i].code == row.code);
    rows.filter_map(|row| stop(row).map(|s| along_table(row.lead, d - s.d))).fold(0., |all, x| all + x)
}
/// 그렇게 옮긴 거리를 이 선형의 거리로 읽은 것. 하행의 오른쪽이 +다.
pub fn moved(c: &Course, d: f64) -> f64 {
    tails(c).filter(|(_, row)| !row.lead.is_empty()).map(|(s, row)| along_table(row.lead, (d - s.d) * c.dir)).fold(0., |all, x| all + x)
}
/// `Tail`에서 반대 선로까지의 거리. `own`은 역과 구간의 식이 낸 값이다.
pub fn fit_tail(c: &Course, d: f64, own: f64) -> f64 {
    let mut past = tails(c).filter(|(_, row)| !row.gaps.is_empty()).map(|(s, row)| ((d - s.d) * c.dir * row.out, row.gaps));
    past.find(|(out, gaps)| *out > gaps[0][0]).map_or(own, |(out, gaps)| along_table(gaps, out))
}

/// 끝역 너머로도 줄기의 본선이 이어지는데, 지도의 같은 본선이 배경 선로로 한 벌 더 있는 곳. `end`까지는 본선만 그린다. 분기기와
/// 건넘선, 나란한 다른 선로는 배경에 그대로 있다. 본선을 끊고 넘기는 `Tail`과 달리 본선은 그 너머까지 이어진다.
struct Carried {
    line: &'static str,
    code: &'static str,
    /// 정차점에서 본선만 그리는 데까지(m). 선형을 아는 끝(500 m)보다 가깝다.
    end: f64,
}
const CARRIED: [Carried; 2] = [
    // 의정부. 지도의 두 본선은 가능 쪽 고가가 시작하는 455 m에서 끝나고, 그 너머는 전부터 본선뿐이다.
    Carried { line: "K1D", code: "110", end: 460. },
    // 일산. 이 장면의 땅은 역에서 멀면 선로에 맞추지 않아, 480 m쯤부터 700 m쯤까지 본선이 땅에 묻힌다(64 m 표고로 셈한 어림). 배경은 땅
    // 위에 있으므로, 두 벌의 높이가 0.1 m쯤으로 만나는 마디(455 m)에서 배경에 넘긴다.
    Carried { line: "Ki", code: "S07", end: 460. },
];
/// 그런 끝역의 거리, 거기서 바깥을 향한 부호, 본선만 그리는 길이.
pub fn carried(c: &Course) -> Option<[f64; 3]> {
    let row = CARRIED.iter().find(|r| !WEB_LOOK && c.line.shared && r.line == c.line.code)?;
    let ends = [(c.stations.first(), -1.), (c.stations.last(), 1.)];
    ends.into_iter().find_map(|(st, out)| st.filter(|s| s.stop.code == row.code).map(|s| [s.d, out, row.end]))
}

/// 하행의 선형을 연장선에서 지도의 선로로 옮기는 거리.
pub fn aside(line: &Line, track: &Track, d: f64) -> f64 {
    let Some(y) = yard(&line.code) else { return 0. };
    let stop = track.stops.iter().find(|s| line.stops[s.i].code == y.code);
    stop.map_or(0., |s| along_table(y.lead, d - s.d))
}
/// 종점에서 기지 쪽으로 간 거리. 기지는 어느 방향에서나 노선의 끝 너머다.
fn past(c: &Course, d: f64) -> Option<(f64, &'static Yard)> {
    let y = yard(&c.line.code).filter(|_| c.line.shared)?;
    let st = c.stations.iter().find(|s| s.stop.code == y.code)?;
    Some(((d - st.d) * c.dir * y.out, y))
}
/// 반대 선로까지의 거리. `own`은 승강장의 간격이다.
pub fn fit_gap(c: &Course, d: f64, own: f64) -> f64 {
    past(c, d).map_or(own, |(out, y)| mix(own, y.apart, smoothstep(y.parting[0], y.parting[1], out)))
}
/// 승강장의 기지 쪽인가. 여기서는 두 선로가 한 높이로 내려간다.
pub fn beyond(c: &Course, d: f64) -> bool {
    past(c, d).is_some_and(|(out, _)| out > 0.)
}
/// 하행의 높이표에 넘겨주는 자리를 더한다.
pub fn fit_profile(key: &str, dir: f64, stops: &[(&str, f64)], profile: &mut Vec<[f64; 3]>) {
    let Some(y) = yard(key).filter(|_| dir > 0.) else { return };
    let Some(&(_, d)) = stops.iter().find(|s| s.0 == y.name) else { return };
    let Some(level) = profile.iter().find(|p| p[0] == d).map(|p| p[1]) else { return };
    let row = [d + y.out * y.end, y.level.max(level - y.fall).min(level), 0.];
    // 기지는 노선의 끝 너머이므로 표에서도 맨 끝이다.
    if y.out > 0. { profile.push(row) } else { profile.insert(0, row) }
}
/// 이 역이 기지가 이어진 종점이면 그 기지.
fn at(c: &Course, st: &Platform) -> Option<&'static Yard> {
    past(c, st.d).filter(|(out, _)| *out == 0.).map(|(_, y)| y)
}
/// 본선의 레일이 끝나는 거리마다, 거기서 기지를 향한 부호.
pub fn ends(c: &Course) -> impl Iterator<Item = [f64; 2]> {
    let own = c.stations.iter().find_map(|s| at(c, s).map(|y| (s, y.out, y.end)));
    tails(c).map(|(s, row)| (s, row.out, row.end)).chain(own).map(move |(st, out, end)| {
        let out = c.dir * out;
        [st.d + out * end, out]
    })
}
/// 그 가운데 표에서 앞선 것. 한쪽 끝만 넘기는 노선에서는 이것뿐이다.
pub fn end(c: &Course) -> Option<[f64; 2]> {
    ends(c).next()
}
/// 이 역의 너머에서 끝나는 것.
pub fn end_past(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    /// 넘기는 자리는 정차점에서 이보다 가깝다.
    const FAR: f64 = 500.;
    ends(c).find(|[d, _]| js::abs(d - st.d) < FAR)
}
/// 이 역의 너머로 본선의 여유와 땅을 맞추는 거리.
pub fn reach(c: &Course, st: &Platform) -> Option<f64> {
    let far = tails(c).find(|(s, _)| s.index == st.index).map(|(_, row)| row.end);
    far.or_else(|| at(c, st).map(|y| y.end)).map(|end| end - SHORT)
}
/// 이 역의 너머에서는 땅도 넘기는 자리까지 맞추는가. 신내는 둘레의 표고(37 m)가 레일(32.5 m)보다 높다. 땅을 128 m에서 멈추면 넘기는
/// 자리에서 본선이 0.9 m 묻히고, 땅 위에 놓이는 배경 선로와 그만큼 턱이 진다(셈). 장암(표고 41 m, 레일 36.5 m)은 0.11 m, 서동탄(30~31 m,
/// 27.5 m)은 0.25 m 묻혔다(땅의 시험). 훨씬 먼 신창은 `past_ends`가 늘 거기까지 맞추고, 나머지 끝역은 128 m에서 멈추어도 넘기는 자리까지
/// 땅이 노반의 밑에 있다(셈).
pub fn sunk(c: &Course, st: &Platform) -> bool {
    matches!((&*c.line.code, &*st.stop.code), ("K6", "648") | ("K7", "709") | ("K1D", "P157-1"))
}
/// 두 본선이 넘어가는 자리와 레일의 높이.
pub fn handover(c: &Course) -> Option<[[f64; 3]; 2]> {
    end(c).map(|[d, _]| handover_at(c, d))
}
/// `ends`의 한 자리에서 `handover`.
pub fn handover_at(c: &Course, d: f64) -> [[f64; 3]; 2] {
    let gap = crate::scene::way::gap_at(c, d);
    [0., gap].map(|x| {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        [p.x, p.y, p.z]
    })
}
/// 넘기는 자리에 걸친 지도의 조각을 거기서 자르고, 자른 끝을 본선의 끝에 붙인 것. 두 선로의 마디는 서로 엇갈려 있어 한 단면에 모두
/// 있지는 않다. 자르지 않으면 조각이 본선과 겹치거나, 여유에 걸려 통째로 숨어 레일이 끊긴다. 마디에서 넘기는 조각은 그대로다. 같은
/// 자리에서 끝나는 옆 선로(춘천의 3번)도 본선처럼 잇는다.
pub fn cut(c: &Course, [x, z, u, v]: [f64; 4]) -> Option<[f64; 4]> {
    /// 마디가 이만큼 앞이면 자르지 않아도 이어진다.
    const NODE: f64 = 0.5;
    /// 한 선로로 볼 옆 거리.
    const SAME: f64 = 0.5;
    /// 두 본선과 옆 선로의 끝, 거기서 바깥으로 나가는 방향.
    struct Faces(Vec<[f64; 4]>);
    if WEB_LOOK {
        return None;
    }
    let find = || {
        let faces = ends(c).flat_map(|[d, out]| {
            let f = c.frame(d);
            let mains = handover_at(c, d).map(|[x, _, z]| [x, z]);
            mains.into_iter().chain(ends_at(c, d)).map(move |[x, z]| [x, z, f.dx * out, f.dz * out])
        });
        Faces(faces.collect())
    };
    c.memo.peek(find).0.iter().find_map(|&[a, b, dx, dz]| {
        let to = |p: f64, q: f64| [(p - a) * dx + (q - b) * dz, (q - b) * dx - (p - a) * dz];
        let ([t, p], [s, q]) = (to(x, z), to(u, v));
        if js::min(t, s) > -NODE || js::max(t, s) < NODE || js::abs(mix(p, q, t / (t - s))) > SAME {
            return None;
        }
        Some(if t < s { [a, b, u, v] } else { [x, z, a, b] })
    })
}
/// 넘기는 자리의 너머로도 네 선로가 한 둑에 나란해, 사이의 바닥을 이어 내리는 끝. 오이도뿐이다. 다른 끝역은 넘기는 자리에서 두 본선의
/// 사이가 좁거나 둑이 낮다.
pub fn floor_end(c: &Course) -> Option<[f64; 2]> {
    if WEB_LOOK || c.line.code != "K4" { None } else { end(c) }
}
/// 본선을 이어받는 구내 선로의 노반 높이(`SideTrack::y`). 넘어가는 자리에서는 본선과 같고, 거기서 본선의 한도인 30‰로
/// 내려간다. 부르는 쪽이 땅보다 낮은 값을 버리므로 땅에 닿으면 끝난다. 나란하지만 이어지지 않은 옆 유치선은 땅에 둔다.
pub fn bed(c: &Course, x: f64, z: f64) -> Option<f64> {
    ends(c).find_map(|face| bed_past(c, face, x, z))
}
fn bed_past(c: &Course, [face, out]: [f64; 2], x: f64, z: f64) -> Option<f64> {
    /// 두 토막이 이어지는 데서는 평평하다.
    const LEVEL: f64 = 8.;
    const GRADE: f64 = 0.03;
    /// 넘어가는 자리에서 살피는 거리와, 선로를 따라 뒤로, 옆으로 살피는 거리. 옆은 갈라지는 세 선로가 들고 19 m 옆의 유치선은
    /// 들지 않는다. 오이도에서는 10.4 m 안쪽의 두 선로도 본선과 한 둑에서 함께 내려간다.
    const REACH: f64 = 70.;
    const BACK: f64 = 20.;
    let aside = if floor_end(c).is_some() { 11. } else { 9. };
    let f = c.frame(face);
    let [p, q] = handover_at(c, face).map(|[a, y, b]| {
        let (u, v) = (x - a, z - b);
        let (along, across) = ((u * f.dx + v * f.dz) * out, v * f.dx - u * f.dz);
        (js::hypot(&[u, v]), along > -BACK && js::abs(across) < aside, y)
    });
    let (far, inside, rail) = if p.0 < q.0 { p } else { q };
    (inside && far < REACH).then(|| rail - RAIL_TOP - GRADE * js::max(0., far - LEVEL))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::way::gap_at;
    use crate::seoul::network::Database;

    /// 광교와 양촌 너머의 두 본선은 지도의 선로를 따라가다 넘겨준다. 승강장 옆은 전처럼 평평하고 곧다.
    #[test]
    fn the_mains_beyond_the_terminals_follow_the_map() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let yards = crate::seoul::pack::yards();
        let near = |x: f64, z: f64| {
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
            let rows = cells.filter_map(|k| yards.get(&k)).flatten();
            let away = rows.map(|&[a, b, u, v]| {
                let (dx, dz) = (u - a, v - b);
                let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                js::hypot(&[a + t * dx - x, b + t * dz - z])
            });
            away.fold(f64::INFINITY, js::min)
        };
        for (y, c) in YARDS.iter().flat_map(|y| db.trunk(y.line).map(|c| (y, c))) {
            let st = c.stations.iter().find(|s| s.stop.code == y.code).unwrap();
            let [face, out] = end(&c).unwrap();
            assert!(((face - st.d) * out - y.end).abs() < 1e-6);
            let mut worst = [0f64; 2];
            for run in js::through(y.parting[1] - 5., y.end, 3.) {
                let d = st.d + out * run;
                for (k, x) in [0., gap_at(&c, d)].into_iter().enumerate() {
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    worst[k] = js::max(worst[k], near(p.x, p.z));
                }
            }
            println!("{} {} 지도에서 가장 먼 곳: 달리는 선로 {:.2} m, 반대 선로 {:.2} m", y.name, c.dir, worst[0], worst[1]);
            assert!(worst.iter().all(|x| *x < 0.4), "{} {} {worst:?}", y.name, c.dir);
            let level = c.frame(st.d).y;
            for run in [-st.half, 0., st.half] {
                assert!((c.frame(st.d + run).y - level).abs() < 0.001, "{} {} {run}", y.name, c.dir);
            }
            for run in js::through(-20., y.end, 2.) {
                let d = st.d + out * run;
                assert!(c.grade(d).abs() < 0.0385, "{} {} {run}: {}", y.name, c.dir, c.grade(d));
                assert!(c.beside(d).abs() < 0.01, "{} {} {run}: {}", y.name, c.dir, c.beside(d));
                assert!(c.curvature(d).abs() < 1. / 150., "{} {} {run}: {}", y.name, c.dir, c.curvature(d));
            }
        }
    }
    /// 선형을 옮기는 표는 승강장에 닿지 않는다. 역의 레일은 지상역의 공통값(땅 위 6.5 m)이 아니라, 사진에서 땅과 거의 같은
    /// 높이로 보여 땅 위 1.6 m(광교)와 1.2 m(양촌)다. 광교는 넘겨주는 자리까지 평평하고, 양촌은 1.6 m 내려간다.
    #[test]
    fn the_platforms_of_the_terminals_stay_where_they_were() {
        /// 역의 레일이 땅에서 선 높이와, 넘겨주는 자리까지 내려가는 높이.
        const LEVELS: [(&str, f64, f64); YARDS.len()] = [("광교", 1.6, 0.), ("양촌", 1.2, 1.6)];
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (y, (name, above, down)) in YARDS.iter().zip(LEVELS) {
            assert_eq!(y.name, name);
            let [c, _] = db.trunk(y.line);
            let st = if y.out > 0. { c.stations.last() } else { c.stations.first() }.unwrap();
            assert_eq!(st.stop.code, y.code);
            assert!(st.half <= y.parting[0], "{} {}", y.name, st.half);
            let level = c.frame(st.d).y;
            assert!((level - st.track.ground.unwrap() - above).abs() < 0.01, "{} {level}", y.name);
            assert!((level - c.frame(end(&c).unwrap()[0]).y - down).abs() < 0.01, "{}", y.name);
            for run in js::through(-st.half, c.length, 1.) {
                assert_eq!(aside(&c.line, &c.track, st.d - y.out * run), 0., "{} {run}", y.name);
            }
        }
    }
    /// 장암, 서동탄, 연천, 신창, 오이도, 지평, 춘천, 신내, 청량리, 광운대의 두 본선은 넘겨주는 자리에서 지도의 두 선로 위에 있고 방향도 같다.
    /// 승강장 옆의 간격은 그대로다.
    #[test]
    fn the_tails_end_on_the_nodes_of_the_map() {
        /// 하행과 상행의 마디(OSM). 단선은 둘이 같다. 신창과 춘천의 하행, 오이도의 상행은 마디 사이의 점이다.
        const NODES: [(&str, [[f64; 2]; 2]); TAILS.len()] = [
            ("K7", [[6770.1, -15057.9], [6770.1, -15057.9]]),
            ("K1D", [[6693.8, 41200.], [6691.2, 41203.5]]),
            ("K1", [[8492.4, -59510.8], [8488.8, -59511.1]]),
            ("K1S", [[8492.4, -59510.8], [8488.8, -59511.1]]),
            ("K1S", [[-2733.6, 88553.1], [-2735.6, 88548.3]]),
            ("K4", [[-21131.3, 22490.7], [-21106.9, 22499.]]),
            ("Kc", [[57678.1, 10010.9], [57678.1, 10010.9]]),
            ("Kf", [[65363.2, -35500.], [65377.1, -35493.4]]),
            ("KfG", [[65363.2, -35500.], [65377.1, -35493.4]]),
            ("K6", [[11366.5, -5079.], [11366.5, -5079.]]),
            ("Kf", [[6110.5, -1503.2], [6110.5, -1503.2]]),
            ("KfG", [[7391.6, -6522.7], [7391.6, -6522.7]]),
        ];
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let yards = crate::seoul::pack::yards();
        let mut bad = vec![];
        for (row, (line, nodes)) in TAILS.iter().zip(NODES) {
            assert_eq!(row.line, line);
            for c in db.trunk(line) {
                let tag = format!("{line} {} {:+}", row.code, c.dir);
                let st = c.stations.iter().find(|s| s.stop.code == row.code).unwrap();
                let [face, out] = end_past(&c, st).unwrap();
                assert!(((face - st.d) * out - row.end).abs() < 1e-6, "{tag}");
                let ahead = |d: f64, k: usize| {
                    let p = c.place(d, [0., gap_at(&c, d)][k] * c.layout_sign(d), 0.);
                    [p.x, p.z]
                };
                // 반대 방향의 열차에서는 달리는 선로가 상행이다.
                for (k, own) in [0, 1].map(|k| (k, if c.dir > 0. { k } else { 1 - k })) {
                    let ([x, z], [a, b]) = (ahead(face, k), nodes[own]);
                    let [u, v] = ahead(face - out * 4., k);
                    let run = js::hypot(&[x - u, z - v]);
                    let way = [(x - u) / run, (z - v) / run];
                    // 그 점에서 바깥으로 나가는 지도의 조각 가운데 가장 곧게 이어지는 것. 점이 조각의 가운데에 있으면 거기서 자른다.
                    let cell = |p: f64| (p / 250.).floor() as i32;
                    let cells = (cell(a) - 1..=cell(a) + 1).flat_map(|i| (cell(b) - 1..=cell(b) + 1).map(move |j| (i, j)));
                    let rows = cells.filter_map(|k| yards.get(&k)).flatten().flat_map(|&[x, z, u, v]| [[x, z, u, v], [u, v, x, z]]);
                    let on = rows.filter(|&[x, z, u, v]| {
                        let long = js::hypot(&[u - x, v - z]);
                        let (t, q) = (((a - x) * (u - x) + (b - z) * (v - z)) / long, ((b - z) * (u - x) - (a - x) * (v - z)) / long);
                        js::hypot(&[x - a, z - b]) < 0.15 || t > 0. && t < long - 0.5 && js::abs(q) < 0.15
                    });
                    let turn = on.map(|[x, z, u, v]| ((u - x) * way[0] + (v - z) * way[1]) / js::hypot(&[u - x, v - z])).fold(-1., js::max);
                    let off = js::hypot(&[x - a, z - b]);
                    println!("{tag} 선로 {k}: 마디에서 {off:.2} m, 꺾임 {:.1}°", js::min(1., turn).acos().to_degrees());
                    if off > 0.3 || turn < 4f64.to_radians().cos() {
                        bad.push(format!("{tag} 선로 {k}: 마디에서 {off:.2} m, 방향 {turn:.4}"));
                    }
                }
                for run in js::through(0., row.end, 2.) {
                    let d = st.d + out * run;
                    if c.curvature(d).abs() > 1. / 150. {
                        bad.push(format!("{tag} {run}: 반지름 {:.0} m", 1. / c.curvature(d).abs()));
                    }
                    if run <= st.half && (gap_at(&c, d) - gap_at(&c, st.d)).abs() > 0.05 {
                        bad.push(format!("{tag} {run}: 승강장 옆의 간격 {:.2} m", gap_at(&c, d)));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// 간격의 표는 역의 간격에서 이어 받아 시작한다. 첫 값이 역의 것과 다르면 상행의 레일이 그 자리에서 옆으로 튄다. 신창은 0.25 m였다.
    #[test]
    fn the_gaps_of_the_tails_start_where_the_station_leaves_them() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut bad = vec![];
        for row in TAILS.iter().filter(|row| !row.gaps.is_empty()) {
            for c in db.trunk(row.line) {
                let st = c.stations.iter().find(|s| s.stop.code == row.code).unwrap();
                let [_, out] = end_past(&c, st).unwrap();
                let from = row.gaps[0][0];
                let [before, after] = [from - 0.5, from + 0.5].map(|run| gap_at(&c, st.d + out * run));
                let told = format!("{} {} {:+} {from:.0} m: {before:.2} m에서 {after:.2} m로", row.line, row.code, c.dir);
                println!("{told}");
                if js::abs(after - before) > 0.05 {
                    bad.push(told);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// 이어받는 선로의 노반은 본선과 만나고, 멀어지며 낮아지고, 옆의 유치선은 올리지 않는다.
    #[test]
    fn the_bed_of_the_depot_meets_the_mains_and_goes_down() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        // 지도의 마디: 넘어간 뒤 약 17, 34, 50 m(광교)와 18, 30, 43 m(양촌)의 하행 쪽 선로, 그리고 옆 유치선의 점.
        let rows = [
            ("Kg", [[5625.4, 29142.8], [5611.5, 29133.8], [5597.5, 29124.7]], [5634.2, 29176.8]),
            ("Km", [[-32013.9, -8233.7], [-32007.9, -8222.9], [-32002.1, -8212.3]], [-32005.6, -8262.3]),
        ];
        for (line, along, [u, v]) in rows {
            for c in db.trunk(line) {
                for [x, y, z] in handover(&c).unwrap() {
                    assert!((bed(&c, x, z).unwrap() + RAIL_TOP - y).abs() < 1e-6, "{line}");
                }
                let levels = along.map(|[x, z]| bed(&c, x, z).unwrap());
                println!("{line} {} {levels:.2?}", c.dir);
                assert!(levels.windows(2).all(|p| p[1] < p[0] - 0.3), "{line} {levels:?}");
                assert_eq!(bed(&c, u, v), None, "{line}");
            }
        }
    }
}
