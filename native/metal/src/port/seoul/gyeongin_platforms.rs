//! src/seoul/gyeongin-platforms.ts
use crate::course::TrackStop;
use crate::lines::Dir;

// K1 only. The comments list © OpenStreetMap contributors' platform ways
// in ref order, checked against World Imagery for the exposed portions.
// Estimate each face's width in map metres by area / long side of its
// oriented envelope. Add the adjoining faces, then average the two islands.
// Freight tracks at Oryu-dong and storage tracks at Bupyeong are excluded.
fn twin_width(code: &str) -> Option<f64> {
    Some(match code {
        "143" => 8.86,  // 개봉   311725687 624885279 311725673 624885278
        "144" => 6.50,  // 오류동 311725683 624885277 311725674 624885276
        "145" => 8.87,  // 온수   624885275 311725705 1012386162 624885274
        "146" => 7.77,  // 역곡   311595624 624885273 624885272 311595625
        "147" => 7.54,  // 소사   311595628 624885270 311595622 624885271
        "148" => 6.99,  // 부천   624885268 624885269 624885266 624885267
        "149" => 7.37,  // 중동   625354985 311595629 625354984 311595626
        "150" => 10.18, // 송내   311595623 625094700 311595630 625094699
        "151" => 6.87,  // 부개   310361934 625094698 625094697 310361924
        "152" => 8.50,  // 부평   625094696 310361920 625094695 310361922
        "153" => 7.94,  // 백운   310361927 625094693 625094692 625094694
        "154" => 6.86,  // 동암   315514087 625094691 315514083 625094690
        "155" => 9.62,  // 간석   315514079 625094689 315514081 625094688
        "156" => 8.36,  // 주안   315514077 625094687 315514075 625094686
        "157" => 6.22,  // 도화   315514089 625094683 625094685 315514095
        "158" => 6.22,  // 제물포 625094681 315514080 625094682 315514086
        "159" => 7.26,  // 도원   625094680 315514085 625094679 315514076
        "160" => 5.90,  // 동인천 625094677 315514094 315514090 625094678
        _ => return None,
    })
}

/// Physical face alongside the selected road, including at passing stations.
/// The booked timetable determines whether the train actually calls.
/// Overrides the side, layout, siding, parallel, platform and width.
pub fn gyeongin_platform(s: &mut TrackStop, code: &str, dir: Dir, fast: bool, guro_local: bool) {
    let mut set = |layout: &str, width, parallel, siding: Option<&str>, platform: &str, side| {
        s.layout = Some(layout.into());
        s.width = Some(width);
        s.parallel = parallel;
        s.siding = siding.map(Into::into);
        s.platform = Some(platform.into());
        s.side = side;
    };
    if code == "161" {
        // Incheon stub terminal (https://www.ii.re.kr/storage/report/BB0000013176.pdf).
        // 231020827 + 625094674 form one island. 625094675 is a separate third
        // face. Use the mapped paths (stop nodes 5902085994 and 5204562065)
        // as defaults since the timetable does not specify turnback tracks.
        return set("island", 6.86, false, None, if dir == 1. { "1" } else { "2" }, 1.);
    }
    let Some(width) = twin_width(code) else { return };
    // Guro locals using Guil 2/3 remain on the middle pair into Gaebong.
    // The crossovers (311725643, 311725653) are on the Oryu-dong side.
    let inner = fast || code == "143" && guro_local;
    let platform = match (dir == 1., inner) {
        (true, true) => "3",
        (true, false) => "4",
        (false, true) => "2",
        (false, false) => "1",
    };
    set("twin", width, true, Some(if inner { "inner" } else { "outer" }), platform, if inner { -1. } else { 1. });
}
