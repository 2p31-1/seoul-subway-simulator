//! src/seoul/gyeongin-profile.ts
use crate::course::TrackStop;
use crate::lines::Line;

/// Station number, then the estimated ground and rail heights in game metres.
/// Compare the lower quartile of the 320 × 160 m station neighbourhood in
/// Copernicus GLO-30 (N37 E126) and Mapzen with the open approaches on both
/// sides. Exclude station roofs and the covered cut at Baegun. See
/// docs/seoul-gradients.md. Last, heights between this station and the next
/// at fractions of each physical leg from east to west. Avoid sampling roof
/// crests as hills or forcing a vertical kink at a bridge.
type Level = (&'static str, f64, f64, &'static [(f64, f64)]);
const LEVELS: [Level; 19] = [
    ("143", 15.2, 17.8, &[]), // Gaebong
    ("144", 15.4, 16.9, &[(0.27, 17.5)]), // Oryu-dong yard before the climb to Onsu
    ("145", 28.1, 29.8, &[(0.43, 32.)]),
    ("146", 27.2, 28.5, &[(0.64, 31.2)]), // ridge between Yeokgok and Sosa
    ("147", 26.3, 28.8, &[]), // Sosa bridge, OSM 310361938 / 311595621
    ("148", 26.4, 28.1, &[(0.36, 27.)]),
    ("149", 20.6, 22., &[]),
    ("150", 15.2, 16.5, &[(0.32, 15.3)]), // low ground below the ring road
    ("151", 18.6, 19.8, &[(0.68, 23.3)]), // OSM 310361898/900/901
    ("152", 23.2, 24.6, &[]),
    ("153", 36.7, 34.2, &[]), // Baegun, OSM 966136426–428
    ("154", 19.4, 21., &[(0.8, 12.)]),
    ("155", 10.2, 11.8, &[]),
    ("156", 9.3, 10.9, &[]),
    ("157", 11.1, 13., &[]),
    ("158", 15.7, 17., &[(0.74, 21.3)]), // OSM 315514099/100/103
    ("159", 18.6, 20.3, &[(0.48, 15.2), (0.71, 14.8)]), // 528694313 and 315514059
    ("160", 11.1, 13.2, &[(0.44, 13.)]), // level approach before the descent to Incheon
    ("161", 7.8, 9.2, &[]),
];

pub fn fit_gyeongin_profile(line: &Line, stops: &mut [TrackStop], profile: &mut Vec<[f64; 3]>) {
    if line.code != "K1" {
        return;
    }
    let at = |stops: &[TrackStop], code: &str| stops.iter().rposition(|s| line.stops[s.i].code == code);
    for (n, (code, ground, rail, between)) in LEVELS.into_iter().enumerate() {
        let Some(i) = at(stops, code) else { continue };
        let station = &mut stops[i];
        if station.rail_z.is_some() {
            continue;
        }
        station.ground = Some(ground);
        station.elevation_source = Some("model".into());
        let d = station.d;
        profile.iter_mut().rfind(|p| p[0] == d).expect("no level at the station")[1] = rail;
        let Some(next) = LEVELS.get(n + 1).and_then(|l| at(stops, l.0)) else { continue };
        let next = stops[next].d;
        profile.extend(between.iter().map(|(fraction, y)| [d + (next - d) * fraction, *y, 0.]));
    }
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
}
