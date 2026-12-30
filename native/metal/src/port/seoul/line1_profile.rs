//! `src/seoul/line1-profile.ts`
use crate::course::TrackStop;
use crate::lines::Line;

/// Estimated ground and rail heights in game metres for the surface sections
/// north of Hoegi and south of Doksan. Ground is the lower quartile of the
/// elevation model within 80 m of the tracks, with streams, underpasses and
/// the Hantan gorge filled in. Rails lie 1.5 m above it, cut through ridges
/// at 12 per mille, and stand 6.5 m above it where the concourse is under
/// the platforms. Between Soyosan and Banghak most of the line is on mapped
/// viaducts (rail_ground.rs), where the rails stay 4.3 to 7.2 m above ground.
/// See docs/seoul-gradients.md. Rows run from north to south.
struct Row {
    code: &'static str,
    ground: f64,
    rail: f64,
    /// The way to the next row: fraction, rail and ground.
    leg: &'static [(f64, f64, f64)],
}
#[rustfmt::skip]
static SECTIONS: [&[Row]; 2] = [
    &[
        // The Chatancheon valley crosses a higher plain. Rail heights from the
        // bridge and embankment transitions in the Yeoncheon cab ride.
        Row { code: "100-3", ground: 61.7, rail: 63.2, leg: &[(0.118, 66., 61.7), (0.21, 65., 61.7), (0.3, 76., 74.5), (0.461, 79., 76.4), (0.68, 75., 74.5), (0.82, 73., 69.), (0.928, 68.5, 65.1)] }, // 연천
        Row { code: "100-2", ground: 64.4, rail: 65.9, leg: &[(0.179, 62.9, 57.6), (0.284, 60.6, 46.2), (0.433, 57.3, 39.4)] }, // 전곡
        Row { code: "100-1", ground: 39.2, rail: 45.7, leg: &[(0.069, 46., 40.6), (0.155, 48.1, 85.), (0.207, 51.7, 134.3), (0.293, 57.7, 184.9), (0.353, 61.9, 192.1), (0.422, 66.7, 191.2), (0.474, 64.2, 121.3), (0.543, 59.4, 103.2), (0.612, 54.6, 59.8), (0.681, 54.5, 48.7), (0.767, 54.6, 48.5), (0.871, 58.2, 52.2)] }, // 청산
        Row { code: "100", ground: 54.8, rail: 61.3, leg: &[(0.143, 60.8, 57.3), (0.51, 65.2, 59.4), (0.694, 66., 64.5)] }, // 소요산
        Row { code: "101", ground: 63.2, rail: 64.7, leg: &[(0.533, 67.5, 62.3)] }, // 동두천
        Row { code: "102", ground: 64.2, rail: 70.7, leg: &[(0.25, 72.4, 66.2), (0.464, 75.6, 69.8), (0.679, 75., 68.6)] }, // 보산
        Row { code: "103", ground: 67.8, rail: 74.3, leg: &[(0.429, 74.3, 67.9)] }, // 동두천중앙
        Row { code: "104", ground: 69.5, rail: 76., leg: &[(0.126, 75.2, 68.), (0.207, 76.6, 70.7), (0.297, 77., 71.), (0.36, 79.6, 73.9), (0.459, 78.4, 71.8), (0.667, 78.6, 72.4), (0.775, 78.4, 71.), (0.865, 82.6, 77.4)] }, // 지행
        Row { code: "105", ground: 76.9, rail: 83.4, leg: &[(0.193, 83.3, 77.1), (0.474, 82.6, 75.9), (0.737, 87.2, 79.3)] }, // 덕정
        Row { code: "106", ground: 87.1, rail: 93.6, leg: &[(0.189, 93.5, 89.2), (0.292, 82.3, 73.8), (0.443, 67.1, 65.6), (0.651, 64.6, 63.1), (0.764, 62.4, 56.8), (0.906, 58.6, 52.3)] }, // 덕계
        Row { code: "107", ground: 51.9, rail: 58.4, leg: &[(0.485, 56.2, 49.), (0.758, 54., 47.5)] }, // 양주
        Row { code: "108", ground: 46., rail: 52.5, leg: &[(0.32, 53., 46.7)] }, // 녹양
        Row { code: "109", ground: 51.2, rail: 57.7, leg: &[] }, // 가능
        Row { code: "110", ground: 45.5, rail: 47., leg: &[] }, // 의정부
        Row { code: "111", ground: 43.5, rail: 45.1, leg: &[(0.667, 43.9, 42.4)] }, // 회룡
        Row { code: "112", ground: 41.3, rail: 47.8, leg: &[(0.326, 43., 40.3), (0.5, 41.5, 35.9), (0.804, 35., 33.5)] }, // 망월사
        Row { code: "113", ground: 32.4, rail: 33.9, leg: &[(0.333, 40.1, 42.3), (0.583, 43., 37.2)] }, // 도봉산. 7호선 승강장과 견준 사진 추정
        Row { code: "114", ground: 36.6, rail: 43.1, leg: &[(0.731, 36.5, 30.1)] }, // 도봉
        Row { code: "115", ground: 29.2, rail: 35.7, leg: &[(0.281, 31.9, 29.9), (0.469, 31.9, 31.7)] }, // 방학
        Row { code: "116", ground: 22.7, rail: 24.7, leg: &[(0.571, 31.4, 30.)] }, // 창동
        Row { code: "117", ground: 27.8, rail: 29.4, leg: &[(0.333, 27.3, 25.8), (0.6, 28.8, 25.9)] }, // 녹천
        Row { code: "118", ground: 25.5, rail: 27.2, leg: &[(0.3, 29.6, 28.2), (0.7, 25.1, 23.6)] }, // 월계
        Row { code: "119", ground: 23.5, rail: 25.1, leg: &[] }, // 광운대
        Row { code: "120", ground: 23., rail: 24.5, leg: &[(0.31, 24.7, 23.2), (0.586, 21.9, 20.4)] }, // 석계
        Row { code: "121", ground: 21.2, rail: 22.6, leg: &[] }, // 신이문
        Row { code: "122", ground: 20.4, rail: 22.8, leg: &[] }, // 외대앞
        Row { code: "123", ground: 26.3, rail: 32.5, leg: &[] }, // 회기
    ],
    &[
        Row { code: "P143", ground: 18.8, rail: 20.3, leg: &[(0.36, 23.4, 22.9), (0.68, 18.8, 17.3)] }, // 독산
        Row { code: "P144", ground: 15.7, rail: 17.2, leg: &[(0.234, 17.1, 15.6), (0.468, 23.5, 24.1), (0.638, 19.5, 18.)] }, // 금천구청
        Row { code: "P145", ground: 18.2, rail: 19.7, leg: &[(0.25, 21.8, 20.3), (0.5, 26.8, 25.3), (0.778, 32.8, 35.9)] }, // 석수
        Row { code: "P146", ground: 35.6, rail: 36.7, leg: &[(0.143, 36., 34.5), (0.286, 31.9, 30.4), (0.551, 28.8, 27.3)] }, // 관악
        Row { code: "P147", ground: 30.5, rail: 32.1, leg: &[(0.6, 38.2, 36.7)] }, // 안양
        Row { code: "P148", ground: 37.5, rail: 38.9, leg: &[(0.4, 36.1, 34.6), (0.667, 40.1, 38.6)] }, // 명학
        Row { code: "P149", ground: 40.3, rail: 41.8, leg: &[(0.476, 43.5, 42.)] }, // 금정
        Row { code: "P150", ground: 47.7, rail: 49.2, leg: &[(0.625, 49.9, 48.4)] }, // 군포
        Row { code: "P151", ground: 54.7, rail: 54.5, leg: &[(0.373, 59., 57.6), (0.549, 53.7, 52.2), (0.725, 50.7, 49.2)] }, // 당정
        Row { code: "P152", ground: 48.5, rail: 50., leg: &[(0.258, 48.2, 46.7), (0.455, 52., 50.5), (0.606, 57.9, 56.8), (0.712, 59.4, 57.9), (0.864, 65.4, 63.9)] }, // 의왕
        Row { code: "P153", ground: 63.1, rail: 61.5, leg: &[(0.519, 46.4, 44.9), (0.654, 44.6, 43.1), (0.827, 45.4, 43.9)] }, // 성균관대
        Row { code: "P154", ground: 42.5, rail: 44., leg: &[(0.256, 44., 42.5), (0.465, 39.9, 38.4), (0.814, 39.5, 38.)] }, // 화서
        Row { code: "P155", ground: 35.7, rail: 37.3, leg: &[(0.291, 37.7, 36.2), (0.436, 33.8, 32.3), (0.782, 32., 30.5)] }, // 수원
        Row { code: "P156", ground: 29.4, rail: 35.9, leg: &[(0.2, 26.7, 25.2), (0.3, 24.8, 23.3), (0.811, 22., 20.5), (0.933, 26.9, 25.5)] }, // 세류
        Row { code: "P157", ground: 23.4, rail: 25., leg: &[(0.255, 24.6, 23.1), (0.787, 39.5, 26.2)] }, // 병점
        Row { code: "P158", ground: 37.5, rail: 44., leg: &[(0.185, 39.6, 56.), (0.352, 45., 47.3), (0.685, 34.3, 32.8)] }, // 세마
        Row { code: "P159", ground: 26.6, rail: 28.1, leg: &[(0.127, 28.5, 27.), (0.255, 24.9, 23.4), (0.509, 22.1, 20.6), (0.709, 23.7, 22.2)] }, // 오산대
        Row { code: "P160", ground: 20.3, rail: 21.8, leg: &[(0.167, 19.7, 18.2), (0.282, 21.1, 19.6), (0.372, 18.8, 17.3), (0.859, 19.3, 17.8)] }, // 오산
        Row { code: "P161", ground: 15.6, rail: 17.1, leg: &[(0.231, 16.6, 15.1), (0.423, 15.3, 13.8), (0.692, 17.5, 16.), (0.872, 24.6, 28.)] }, // 진위
        Row { code: "P162", ground: 32.7, rail: 30.6, leg: &[(0.186, 34.8, 37.1), (0.488, 27.4, 25.9), (0.628, 26.8, 25.3), (0.791, 23.6, 22.1)] }, // 송탄
        Row { code: "P163", ground: 22.1, rail: 23.6, leg: &[(0.253, 22.7, 21.2), (0.421, 31.1, 30.9), (0.6, 21.1, 19.6), (0.789, 13.3, 11.8), (0.926, 15.1, 13.6)] }, // 서정리
        Row { code: "P164", ground: 12.8, rail: 14.4, leg: &[(0.408, 16., 14.5), (0.507, 14.5, 13.), (0.634, 9.7, 8.2)] }, // 평택지제
        Row { code: "P165", ground: 12.5, rail: 14., leg: &[(0.074, 9.5, 8.), (0.138, 12.3, 10.8), (0.286, 13.1, 11.6), (0.328, 11.8, 10.3), (0.455, 11.9, 10.4), (0.529, 13.2, 11.7), (0.561, 15.8, 14.3), (0.598, 13.8, 12.3), (0.709, 13.3, 11.8), (0.921, 18.1, 16.6)] }, // 평택
        Row { code: "P166", ground: 22.1, rail: 23.4, leg: &[(0.219, 21.2, 19.7), (0.295, 24., 22.5), (0.705, 25.6, 24.1), (0.781, 28.8, 27.3), (0.905, 27.4, 25.9)] }, // 성환
        Row { code: "P167", ground: 28.8, rail: 30.2, leg: &[(0.143, 29.6, 28.1), (0.298, 35.7, 34.2), (0.393, 34.7, 33.2), (0.524, 38.6, 37.1), (0.714, 41.4, 39.9), (0.845, 47., 45.9)] }, // 직산
        Row { code: "P168", ground: 55.2, rail: 54.5, leg: &[(0.173, 51.3, 50.), (0.372, 52.8, 43.6), (0.521, 52.2, 39.7), (0.74, 41., 39.4), (0.827, 40.8, 39.3)] }, // 두정. 남쪽에서 고가로 본선을 넘고, 천안의 측선이 갈라지기 전에 본선의 높이로 내려온다(scene/dujeong_flyover.rs). 추정
        Row { code: "P169", ground: 35.6, rail: 37.2, leg: &[(0.355, 33.9, 32.4), (0.581, 37.4, 32.4), (0.806, 40.9, 35.9)] }, // 천안
        Row { code: "P170", ground: 44.4, rail: 40.5, leg: &[(0.188, 44.1, 49.2), (0.438, 39.5, 38.), (0.75, 37., 35.5)] }, // 봉명
        Row { code: "P171", ground: 32.3, rail: 38.8, leg: &[(0.367, 38., 39.7), (0.567, 38.9, 75.7)] }, // 쌍용
        Row { code: "P172", ground: 30.6, rail: 37.1, leg: &[(0.243, 33.3, 28.), (0.432, 29.1, 40.), (0.595, 25.5, 27.2), (0.784, 21.3, 18.9)] }, // 아산
        Row { code: "P173", ground: 17.2, rail: 23.7, leg: &[(0.267, 20.5, 14.2), (0.533, 22., 15.9), (0.767, 19.7, 13.4)] }, // 탕정
        Row { code: "P174", ground: 19.1, rail: 25.6, leg: &[(0.165, 22.9, 16.3), (0.361, 22.8, 16.8), (0.464, 16.8, 15.3), (0.619, 24.5, 23.), (0.68, 25.4, 23.9), (0.814, 33.1, 31.8)] }, // 배방
        Row { code: "P176", ground: 25.7, rail: 32.2, leg: &[(0.119, 31.2, 25.5), (0.287, 24.2, 18.3), (0.386, 25.5, 19.7), (0.475, 20., 14.1), (0.564, 22.5, 17.2), (0.673, 24.6, 92.2), (0.762, 30., 57.9), (0.871, 36.6, 37.3)] }, // 온양온천
        Row { code: "P177", ground: 39.3, rail: 40.4, leg: &[] }, // 신창
        Row { code: "P157-1", ground: 26., rail: 27.5, leg: &[] }, // 서동탄, 지형 표본 하나
    ],
];

/// Returns the ground along the track.
pub fn fit_surface_profile(line: &Line, stops: &mut [TrackStop], profile: &mut Vec<[f64; 3]>) -> Option<Vec<[f64; 2]>> {
    // Line 4 shares the platforms of Geumjeong and the Mangu line the yard
    // of Kwangwoon University.
    let shared = match &*line.code {
        "K1" | "K1S" | "K1D" | "K1G" => None,
        "K4" => Some(("금정", "P149")),
        "KfG" => Some(("광운대", "119")),
        _ => return None,
    };
    // The section and the row of every stop which has one.
    let find = |s: &TrackStop| {
        let stop = &line.stops[s.i];
        let code = match shared {
            Some((name, code)) if stop.name == name => code,
            Some(_) => return None,
            None => &*stop.code,
        };
        SECTIONS.iter().enumerate().find_map(|(k, rows)| Some((k, rows.iter().position(|r| r.code == code)?)))
    };
    let at: Vec<_> = stops.iter().map(find).collect();
    let mut land = vec![];
    for i in 0..stops.len() {
        let s = &mut stops[i];
        let d = s.d;
        let Some((k, n)) = at[i] else {
            land.push([d, s.ground.unwrap_or(0.)]);
            continue;
        };
        let row = &SECTIONS[k][n];
        let hoegi = row.code == "123" && line.shared;
        land.push([d, row.ground]);
        s.ground = Some(row.ground);
        s.elevation_source = Some("model".into());
        profile.iter_mut().rfind(|p| p[0] == d).expect("no level at the station")[1] = if hoegi { super::map::l1::HOEGI } else { row.rail };
        let Some(&Some((other, m))) = at.get(i + 1) else { continue };
        if other != k || m.abs_diff(n) != 1 {
            continue;
        }
        let end = stops[i + 1].d;
        // These replace the generic dips and rises of the tunnels.
        profile.retain(|p| p[0] <= d || p[0] >= end);
        let mut add = |t: f64, rail: f64, ground: f64| {
            let d = d + (end - d) * t;
            profile.push([d, rail, 0.]);
            land.push([d, ground]);
        };
        if m > n {
            row.leg.iter().for_each(|&(t, rail, ground)| add(t, rail, ground));
        } else {
            SECTIONS[k][m].leg.iter().rev().for_each(|&(t, rail, ground)| add(1. - t, rail, ground));
        }
    }
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
    land.sort_by(|a, b| a[0].total_cmp(&b[0]));
    Some(land)
}
