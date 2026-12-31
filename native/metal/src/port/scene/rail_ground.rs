//! `src/scene/rail-ground.ts`.
use super::ballast::shoulder_stone;
use super::daebang::{TROUGH, in_the_box, trough};
use super::gyeongchun_spans::under_truss;
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep, random};
use super::incheon2_track::slab_line;
use super::stations::bridge_hall::under_hall_reach;
use super::stations::line2_exits::{climbs_near, in_guro_stair};
use super::stations::line2_finish::{LINE_TWO_HALL, elevated};
use super::platform_access::{below_concourse, stair_holes, stairs_way};
use super::stations::neighbour::{Neighbour, bush_beside, neighbour_roads};
use crate::seoul::seongsu::{WestBay, west_bay};
use super::stations::stair_plots::{needs_wall, slope_room, stairs_near};
use super::stations::line2_viaduct::{east_girders, hazard_band, shed_girders};
use super::konkuk::{HALL_BASE, HALL_HALF, konkuk};
use super::off_tracks::Abreast;
use super::oksu_bank::oksu_offset;
use super::other_lines::{blocks, line_beside};
use super::open_bank::{grass_edge, grass_edge_at};
use super::seoul_facades::tree;
pub use super::turnout::Axis;
use super::turnout::platform_access;
use super::street_wall;
use super::verge::{FOLIAGE, VergeLand, grass_clump, verge, verge_land};
use super::way::outer_axis;
use super::bridges::spans;
use crate::course::{Course, Platform};
use crate::js;
use super::underpass::Bore;
use super::way::gap_at;
use crate::seoul::map::l1::open_roads;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, Material, WEB_LOOK, mat};
use crate::texture::{Filter, Format, Texture};
use std::sync::{Arc, LazyLock};

// OpenStreetMap contributors, South Korea extract (Dec 2026). Both ends
// of each bridge run in metres on the same grid as scripts/seoul/extract.py.
// Selected where the old slab had no support or a high valley exceeded the
// standard bank. Way IDs identify a member of each contiguous bridge run.
// The 4 m samples, widths, pier spacing and abutments are visual estimates.
#[rustfmt::skip]
fn anchors(line: &str) -> &'static [[f64; 4]] {
    match line {
        // Bridge ways of the Gyeongwon Line, joined where they meet end to end.
        "K1" => &[
            [8353., -58589., 8321., -57647.], // 연천 남쪽, 차탄천교까지 이어진 두 다리
            [8586., -47768., 8131., -47250.], // 1062575587 청산
            [7193., -44553., 7289., -42195.], // 1062575584 소요산
            [6811., -41393., 6696., -41052.], // 동두천 북쪽
            [6851., -39746., 6386., -26194.], // 625355012 보산, 471514877 지행, 471514866 덕정, 517514325·470334324 덕계
            [6435., -24465., 5996., -19397.], // 625355005 양주, 455955690·707156714 녹양·가능
            [6085., -16352., 6159., -15598.], // 455630445 망월사
            [6085., -15165., 6034., -14849.], // 망월사 남쪽
            [6045., -13275., 5853., -11668.], // 455506460 도봉
            [5853., -11428., 5875., -11109.], // 701287773 방학
            [7905., -52135., 8038., -51510.], // 1092503027 전곡
            [8538., -49573., 8544., -48957.], // 833772413 청산
        ],
        "K1S" => &[
            [-5481., 17275., -5406., 17393.], // 476901952 안양
            [5160., 40538., 5734., 41923.], // 549101467 세마
            [7330., 52013., 7327., 52040.], // 964852824 진위
            [7158., 52659., 7143., 52709.], // 769818419 송탄
            [7031., 53043., 7008., 53111.], // 769818405 송탄
            [14984., 80133., 14986., 80145.], // 770547916 두정
            super::dujeong_flyover::BRIDGE,   // 482424286 두정 남쪽
            [14668., 84487., 14152., 84751.], // 488291736 봉명
            [12921., 85551., 12260., 85851.], // 쌍용
            [11522., 85830., 10720., 85992.], // 아산
            [10002., 86140., 7037., 87289.], // 112552721 탕정
            [6215., 87706., 4724., 88229.], // 배방 남쪽
            [2890., 87298., 765., 86850.], // 624231895 온양온천
            [523., 86878., -704., 87545.], // 602604448 온양온천
        ],
        "K2" => &[
            [5798., 1105., 11172., 5591.], // 625534094 구의
            [-4716., 8917., -7550., 7252.], // 640443230 구로디지털단지
            [-7037., 4060., -5819., 2123.], // 640443224 당산
        ],
        "K2S" => &[
            [6813., 2334., 6644., 1402.], // 619733912 성수
        ],
        "K3" => &[
            [-14949., -7320., -14582., -7258.], // 351653764 대곡
            [-13891., -7461., -13883., -7470.], // 1225419199 대곡
            [-12007., -9534., -11740., -9984.], // 351653765 원당
            [-6567., -9363., -5268., -8510.], // 635106272 지축
            [3430., 2509., 4143., 3911.], // 352670190 옥수
        ],
        "K4" => &[
            [17769., -14900., 16190., -13972.], // 850710257 오남
            [9079., -11759., 5671., -9535.], // 468599630 노원
            [464., 5449., 303., 7166.], // 65370644 동작
            [-2813., 21980., -4256., 23274.], // 156815572 산본
            [-4500., 23506., -4808., 24700.], // 226702957 수리산
            [-6971., 28678., -7535., 28909.], // 226702969 반월
            [-7902., 29035., -8159., 29123.], // 58603681 반월
            [-9797., 29218., -10691., 28832.], // 58548722 상록수
            [-11335., 28015., -11354., 27995.], // 58548716 한대앞
            [-11517., 27860., -11520., 27858.], // 58548718 한대앞
            [-11732., 27789., -15324., 27162.], // 654087839 고잔
            [-15688., 26970., -15699., 26966.], // 774616859 초지
            [-16960., 26392., -16991., 26374.], // 848345074 안산
            [-18792., 25250., -18796., 25248.], // 774616851 신길온천
            [-19332., 24784., -19355., 24738.], // 196292944 신길온천
            [-19574., 24329., -21210., 23559.], // 553277312 정왕
        ],
        "K6" => &[
            [10663., -5368., 10701., -5354.], // 769802929 신내
            [10812., -5310., 10816., -5308.], // 887778001 신내
            [10883., -5282., 10942., -5257.], // 887778003 신내
        ],
        "K7" => &[
            [6415., -14522., 6026., -14082.], // 455642423 도봉산
            [8131., 3048., 7447., 4844.], // 787102146 자양
        ],
        "Ka" => &[
            [-21128., -597., -21059., -559.], // 95322345 계양
        ],
        "Kb" => &[
            [-30913., -3208., -29251., -3451.], // 1054178840 왕길
            [-26793., -1105., -26586., 1292.], // 1054178845 검암
            [-20540., 13122., -19594., 13197.], // 1054178850 인천대공원
        ],
        // Bridge ways measured along the line in steps of ten metres. The cab view
        // xd6NO3G6Lh8 shows the Gyeongchun ones. Spans on low embankments, where the
        // rails lie less than 2.4 m above the modelled ground, are left out.
        "Kc" => &[
            // The Gyeongui viaducts between Wollong and Unjeong and the bridge at Neunggok.
            [-16817., -24045., -17907., -22261.], // 월롱
            [-18061., -22178., -18824., -21485.], // 금촌
            [-18647., -20269., -18513., -19987.], // 금릉
            [-18275., -18736., -18289., -18698.], // 금릉
            [-16818., -31322., -16819., -31272.], // 문산
            [-16197., -26150., -16254., -25979.], // 파주 광탄천로
            [-14780., -7169., -14768., -7142.], // 대곡
            [-10954., -5025., -10780., -4859.], // 강매
            [-10665., -4779., -10532., -4709.], // 강매
            [15486., -4386., 15505., -4392.], // 구리 미금로
            [18101., -5364., 18169., -5343.], // 백운천교 도농
            [19021., -4448., 19044., -4415.], // 도농
            [19599., -3116., 19610., -3089.], // 양정
            [19660., -2980., 19674., -2953.], // 양정
            [19990., -2608., 20080., -2545.], // 양정
            [20692., -2123., 20708., -2112.], // 덕소로
            [20948., -1945., 21005., -1904.], // 월문천
            [22288., -844., 22327., -698.], // 도심
            [22461., -226., 22477., -179.], // 도심
            [22989., 1148., 23001., 1176.], // 도심
            // The valley east of the long bore is a bank with one road under it.
            [28824., 957., 28844., 967.], // 운길산로
            [29060., 1085., 29271., 1205.], // 팔당
            [29406., 1280., 29686., 1437.], // 운길산
            [30605., 1964., 30642., 1986.], // 운길산
            [31299., 2376., 31358., 2413.], // 양수
            [33237., 3122., 33312., 3149.], // 양수
            [35061., 4703., 35190., 4906.], // 신원
            [35740., 5605., 35836., 5658.], // 신원
            [38293., 5264., 38403., 5248.], // 국수
            [45138., 7652., 45154., 7677.], // 오빈 마유산로
            [49739., 10690., 49769., 10695.], // 양평
            [57232., 9654., 57280., 9690.], // 용문 송현천
        ],
        "KcS" => &[
            // The Gyeongui viaducts between Wollong and Unjeong and the bridge at Neunggok.
            [-16817., -24045., -17907., -22261.], // 월롱
            [-18061., -22178., -18824., -21485.], // 금촌
            [-18647., -20269., -18513., -19987.], // 금릉
            [-18275., -18736., -18289., -18698.], // 금릉
            [-16818., -31322., -16819., -31272.], // 문산
            [-16197., -26150., -16254., -25979.], // 파주 광탄천로
            [-14780., -7169., -14768., -7142.], // 대곡
            [-10619., -4789., -10514., -4728.], // 강매
            [-5453., -244., -5374., -200.], // 가좌
            [-4401., 292., -4387., 307.], // 가좌 연희로
        ],
        "KcD" => &[
            [-20565., -35787., -20606., -35790.], // 임진강
            [-21202., -35921., -21925., -36128.], // 678444619 임진강
        ],
        // The Suin Line outside the shared Ansan section, split at the platforms.
        "Kd" => &[
            [-10422., 32588., -10518., 32440.], // 833822483 사리
            [-10819., 31959., -10824., 31948.], // 843904508 사리
            [5691., -776., 5656., -719.], // 405430943 청량리~왕십리
            [5643., -698., 5577., -591.], // 405430941 청량리~왕십리
            [5278., -13., 5278., 25.], // 778783891 청량리~왕십리
            [-2421., 36043., -2785., 35925.], // 833822473 어천
            [-4683., 35477., -4750., 35465.], // 843904533 어천
            [-5678., 35258., -6040., 35093.], // 833822476 어천
            [-6161., 35036., -6372., 34940.], // 833822476 어천
            [-8814., 33414., -10286., 32781.], // 833822481 사리
            [-20465., 19826., -20763., 19390.], // 626070231 월곶
            [-20843., 19283., -20992., 19088.], // 626070231 월곶
            [-20991., 19089., -21570., 18358.], // 603285534 소래포구
            [-21683., 18286., -22356., 18302.], // 603285534 소래포구
            [-22355., 18302., -22516., 18337.], // 625745851 인천논현
            [-22647., 18365., -22804., 18400.], // 625745851 인천논현
            [-22803., 18400., -23755., 18273.], // 625745854 호구포
            [-23870., 18204., -24297., 17967.], // 625745854 호구포
            [-24651., 17793., -24728., 17750.], // 625745838 호구포
            [-24929., 17617., -24941., 17608.], // 846859473 호구포
            [-25171., 17430., -25208., 17401.], // 625745842 남동인더스파크
            [-25482., 17188., -25693., 17023.], // 459515353 원인재
            [-25886., 16871., -25917., 16847.], // 626070256 연수
        ],
        "Ke" => &[
            [-38367., 4731., -38439., 4799.], // 227332898 영종
            [-38732., 5072., -38775., 5113.], // 316419048 영종
        ],
        "Kf" => &[
            [14341., -9020., 15554., -9488.], // 456603918 퇴계원
            [15758., -9571., 15798., -9588.], // 456603923 퇴계원
            [16560., -9930., 16580., -9933.], // 456603925 사릉
            [17150., -9770., 17221., -9718.], // 456603931 사릉
            [27541., -10045., 27708., -9949.], // 203125347 천마산
            [27801., -9903., 27964., -9836.], // 203125345 천마산
            [28520., -9710., 29122., -9664.], // 203125342 마석
            [35008., -11950., 35343., -12365.], // 182491024 대성리
            [37804., -17706., 38322., -18017.], // 273294917 청평
            [38920., -18372., 39417., -18671.], // 272839892 청평
            [40100., -19080., 40570., -19362.], // 272838023 청평
            [57573., -26592., 58488., -26628.], // 1390980216 강촌
            [64102., -27158., 64681., -27622.], // 583675701 김유정
            [11080., -5263., 11251., -5811.], // 신내2고가 신내
            [11804., -6878., 12051., -7447.], // 도촌고가 신내
            [12125., -7666., 13147., -8434.], // 갈매고가 갈매
            [13301., -8516., 13429., -8585.], // 갈매고가 별내
            [14085., -8921., 14189., -8961.], // 퇴계원2고가 별내
            [18460., -8319., 18605., -8034.], // 배양고가교 사릉
            [19136., -7724., 19661., -7785.], // 사릉
            [20142., -7889., 20204., -7902.], // 금곡제2교 사릉
            [20355., -7934., 20603., -7995.], // 금곡제2교 금곡
            [21611., -9038., 21642., -9078.], // 금곡
            [21679., -9125., 21912., -9360.], // 금곡
            [22427., -9600., 23471., -9679.], // 평내고가 금곡
            [23645., -9689., 23679., -9691.], // 평내고가 평내호평
            [31836., -10568., 31869., -10590.], // 마석
            [34559., -11768., 34625., -11791.], // 구암고가교 마석
            [35810., -14170., 35970., -14471.], // 원대철교 대성리
            [36411., -16400., 36441., -16463.], // 머내교 대성리
            [37307., -17405., 37358., -17436.], // 소석교 대성리
            [41588., -21954., 41701., -22120.], // 상천1교 청평
            [42308., -22785., 42345., -22801.], // 상천3교 상천
            [45370., -25568., 45475., -25689.], // 상천
            [51269., -29537., 51408., -29574.], // 굴봉산
            [52649., -29814., 53942., -29406.], // 굴봉산
            [54113., -29374., 55162., -29115.], // 백양리
            [55550., -28690., 55588., -28619.], // 백양리
            [61589., -26754., 61818., -26764.], // 강촌
            [63414., -26877., 63539., -26911.], // 강촌
            [66551., -30351., 66825., -31806.], // 정족고가 김유정
            [66806., -32015., 66796., -32074.], // 김유정
            [66726., -32415., 66003., -33031.], // 춘천고가 김유정
            [65876., -33117., 65182., -33953.], // 춘천고가 남춘천
            [65147., -34089., 65026., -34587.], // 남춘천
        ],
        "KfG" => &[
            [8132., -3804., 8155., -3788.], // 425322312 상봉
            [8178., -3772., 9066., -3326.], // 404546111 상봉
        ],
        "Kg" => &[
            [6193., 29541., 6177., 29523.], // 549032653 광교
            [5963., 29357., 5936., 29340.], // 669314229 광교
        ],
        // The whole Gyeonggang line. Ways that run through a platform stop at its
        // ends. The Chowol viaduct (200 m in OSM) starts once the climb out of the
        // station cutting is clear of the model's ground.
        "Kh" => &[
            [38060., 28710., 38063., 28718.], // 584256501 신둔도예촌
            [38134., 28942., 38157., 29015.], // 584256498 신둔도예촌
            [38187., 29110., 38228., 29232.], // 584256491 신둔도예촌
            [41317., 33489., 42800., 33694.], // 584256475 이천
            [43184., 33815., 43385., 33914.], // 584256470 부발
            [19840., 17519., 19862., 17504.], // 584256567 삼동
            [19983., 17419., 20052., 17369.], // 584256567 삼동
            [24138., 18435., 24271., 18509.], // 584256556 경기광주
            [24401., 18580., 24967., 18887.], // 584256556 경기광주
            [28753., 21537., 30361., 22408.], // 584256547 초월
            [31115., 22942., 32487., 23892.], // 589046336 곤지암
            [32626., 23940., 32743., 23981.], // 628199063 곤지암
            [33462., 24194., 33868., 24298.], // 584256519 곤지암
            [40232., 33495., 40269., 33496.], // 584256477 이천
            [44573., 34176., 44782., 34101.], // 584256465 부발
            [46159., 33597., 46433., 33499.], // 584256459 부발
            [46985., 33282., 47264., 33140.], // 584256461 부발
            [47759., 32882., 47822., 32847.], // 589046368 부발
            [48318., 32472., 48387., 32408.], // 589031156 부발
            [48691., 32116., 48704., 32103.], // 589046372 부발
            [50931., 30273., 51670., 30204.], // 589031149 세종대왕릉
            [52464., 30231., 52531., 30233.], // 589031140 세종대왕릉
            [56365., 31170., 56763., 31310.], // 584356914 여주
        ],
        _ => &[],
    }
}

// Project the abutments onto the chosen local or express road. Opposite
// platform stopping points can differ by more than an entire train length.
pub fn project(c: &Course, x: f64, z: f64) -> Option<f64> {
    within(c, x, z, 45.)
}
/// 넓은 구내에서 이 노선을 찾는 거리. 용산 북쪽의 새창로 위에서 달리는 선로는 경의중앙선에서 132 m까지 떨어져 있다. 여유는 어림이다.
pub const YARD: f64 = 140.;
/// `project`와 같은 것을 `reach`까지 찾는다.
pub fn within(c: &Course, x: f64, z: f64, reach: f64) -> Option<f64> {
    let path = &c.track.path;
    let mut best = reach * reach;
    let mut at = None;
    for i in 1..path.len() {
        let ([a, b, d], [u, v, s]) = (path[i - 1], path[i]);
        let (dx, dz) = (u - a, v - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)));
        let (p, q) = (a + dx * t - x, b + dz * t - z);
        let r = p * p + q * q;
        if r < best {
            best = r;
            at = Some(d + t * (s - d));
        }
    }
    at
}

/// 이 자리를 지나는 선로가 흙둑에 놓였는가. 다리와 고가, 굴, 승강장 옆이면 아니다. 구내의 먼 선로도 가장 가까운 자리의 본선을 따른다.
pub fn on_bank(c: &Course, x: f64, z: f64) -> bool {
    /// 승강장 끝에서 이만큼은 역의 구조물이 둑을 대신한다. 어림이다.
    const PLATFORM: f64 = 12.;
    // 경전철 넷은 둑을 놓지 않는다.
    if matches!(&*c.line.code, "Kj" | "KjD" | "Kk" | "Kp") {
        return false;
    }
    let Some(d) = within(c, x, z, YARD) else { return false };
    let on = |[a, z]: [f64; 2]| d > a && d < z;
    !c.tunnel(d) && c.nearest(d).away(d) >= PLATFORM && !rail_decks(c).iter().any(|q| on([q.a, q.z])) && !spans(c).iter().any(|s| on([s.a, s.b]))
}

// OpenStreetMap railway=rail, bridge=yes. Distances are projections
// onto the two game paths relative to the stop, positive towards Jipyeong.
// Spans are estimates from
// BR2al-OK2RI (00:55–01:30, 02:35–03:55, 07:25–07:55).
#[rustfmt::skip]
const APPROACHES: [(&str, f64, f64, f64); 19] = [
    ("K114", -165., 199., 27.),     // 405486066, 405486063 Oksu
    ("K118", 541., 1035., 29.),     // 405047362 Hoegi
    ("K119", -711., -328., 35.),    // 1540099750 Hancheon
    ("K119", -185., 400., 27.),     // 405047359, 404546104
    ("K123", -1034., -232., 26.),   // 404546067, 404546064 Guri
    ("K123", -198., -44., 26.),     // 1414146921/3 after the 33 m bank 404546063/624113704
    ("K123", 376., 641., 33.),      // 404228929 Wangsucheon
    ("K125", -1226., -1053., 29.),  // 404227939 Bongducheon
    ("K125", -122., 188., 27.),     // 404084112 Sampae
    ("K127", -171., 707., 28.),     // 403212908, 403212906 Dogok
    ("K128", -2044., -1786., 29.),  // 403212874
    ("K131", -981., -687., 33.),    // 398965987
    ("K133", 521., 944., 30.),      // 400290742
    ("K134", 120., 978., 32.),      // 400404647
    ("K135", 1211., 2077., 31.),    // 400419512
    ("K136", 1182., 1933., 32.),    // 400419537
    ("K137", -1131., -577., 31.),   // 400419554
    ("K137", 1008., 1353., 31.),    // 335212752
    ("K138", -711., -640., 35.),    // 403234816
];

// A specified span selects the custom Jungang section in jungang.ts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deck {
    pub a: f64,
    pub z: f64,
    pub span: Option<f64>,
}
pub struct Decks(Vec<Deck>);
impl std::ops::Deref for Decks {
    type Target = [Deck];
    fn deref(&self) -> &[Deck] {
        &self.0
    }
}
pub fn rail_decks(c: &Course) -> Arc<Decks> {
    c.memo.get(|| Decks(decks_of(c)))
}
fn decks_of(c: &Course) -> Vec<Deck> {
    let mut result = vec![];
    let plain = |a: f64, z: f64| Deck { a, z, span: None };
    let key = c.line.code.as_str();
    // 2호선과 7호선의 상행은 하행의 다리를 거꾸로 본다. 하행은 지도의 점열에, 상행은 다듬은 선형에 두 끝을 내리므로
    // 따로 재면 0.2 m쯤(추정) 달라 교각의 자리도 달라진다.
    if let Some(lane) = c.track.lane.as_ref().filter(|_| matches!(key, "K2" | "K7")) {
        let decks = rail_decks(&lane.course);
        return decks.iter().rev().map(|p| Deck { a: lane.reference(p.z), z: lane.reference(p.a), span: p.span }).collect();
    }
    if key == "Kc" || key == "Kf" {
        for (code, west, east, step) in APPROACHES {
            let Some(st) = c.stations.iter().find(|s| s.stop.code == code) else { continue };
            let (x, y) = (st.d + c.dir * west, st.d + c.dir * east);
            let (a, z) = (js::min(x, y), js::max(x, y));
            result.push(Deck { a, z, span: Some((z - a) / js::round((z - a) / step)) });
        }
    }
    // The Yongin and airport guideways (554528010, 227558575) are elevated
    // throughout their running sections. Uijeongbu has its own cross-section.
    if key == "Kk" || key == "Kp" {
        result.push(plain(0., c.length));
    }
    // At the depot throat (OSM crossover 681836510 and yard 681836511)
    // Uijeongbu joins a common formation up to the covered stop 1026054242.
    if key == "KjD" {
        if let Some(throat) = project(c, 10054., -18243.) {
            result.push(if c.dir == 1. { plain(0., throat) } else { plain(throat, c.length) });
        }
    }
    // Suin–Bundang uses the Ansan Line between Hanyang University and Oido.
    let single = [key];
    let keys: &[&str] = if key.starts_with("K1") {
        &["K1", "K1S"]
    } else if key == "KfG" {
        &["Kf", "KfG"]
    } else if key == "Kd" {
        &["Kd", "K4"]
    } else {
        &single
    };
    for line in keys {
        for [x, z, u, v] in anchors(line) {
            let (Some(p), Some(q)) = (project(c, *x, *z), project(c, *u, *v)) else { continue };
            let (a, b) = (js::min(p, q), js::max(p, q));
            // The two Seongsu branch stops are nearly 200 m apart. Way 417356769
            // carries the arriving track beyond the start of 619733912.
            if key == "K2S" {
                let st = c.stations.iter().find(|s| s.stop.name == "성수").unwrap();
                result.push(if c.dir == 1. { plain(st.d - st.half, b + 2.) } else { plain(a - 2., st.d + st.half) });
            }
            // The chosen departure can split a Line 2 bridge across the loop seam.
            else if key == "K2" && b - a > c.length / 2. {
                // 이음매는 열차를 탄 역이다. 거기서 자르면 교각의 간격과 자리가 탄 역마다 달라지고, 그 역의 뒤쪽
                // 절반에는 상판이 없다. 양쪽에 다리를 통째로 적는다.
                let [from, to] = if WEB_LOOK { [0., c.length] } else { [b - 2. - c.length, a + 2. + c.length] };
                result.extend([plain(from, a + 2.), plain(b - 2., to)]);
            } else {
                result.push(plain(a - 2., b + 2.));
            }
        }
    }
    // The viaduct runs on past the terminus at Geomdan Oryu, as photographed
    // from the south (Commons, Q20823454_GeomdanOryu_Station_Panorama.jpg).
    if key == "Kb" {
        for span in &mut result {
            if span.a < 5. {
                span.a = -600.;
            }
            if span.z > c.length - 5. {
                span.z = c.length + 600.;
            }
        }
    }
    end_at_ground(c, &mut result);
    super::rail_bridges::add_road_bridges(c, &mut result, |x, z| project(c, x, z));
    result
}
/// 지도의 다리는 굴 어귀에서 바로 시작하기도 한다. 실제로는 어귀에서 레일이 둘레의 땅 위로
/// 나올 때까지 옹벽 사이를 지난다(인천 2호선 D0nF5q4J4-s 249, 738, 1014초). 영상으로 확인한
/// 노선에서만 옮긴다. 오목천처럼 어귀 앞이 둑과 다리인 곳도 있다.
fn end_at_ground(c: &Course, decks: &mut [Deck]) {
    const NEAR: f64 = 60.;
    const REACH: f64 = 300.;
    if !slab_line(c) {
        return;
    }
    let mouths: Vec<f64> = c.track.zones.windows(2).filter(|z| z[0][1] != z[1][1]).map(|z| z[1][0]).collect();
    let out = |end: f64, inward: f64| {
        if !mouths.iter().any(|m| js::abs(m - end) < NEAR) {
            return end;
        }
        let steps = js::range(0., REACH / 2.).map(|i| end + inward * i * 2.);
        { steps }.find(|&d| !walled(c, d)).unwrap_or(end)
    };
    for deck in decks {
        (deck.a, deck.z) = (out(deck.a, 1.), out(deck.z, -1.));
    }
}

/// `railFoot(c, d, x, fallback, width, length)`; both sizes are 0 by default.
pub fn rail_foot(c: &Course, d: f64, x: f64, fallback: f64, width: f64, length: f64) -> f64 {
    let land = verge_land(c);
    let Some(ground) = land.as_ref().and_then(|l| l.ground.as_ref()) else { return fallback };
    let p = c.frame(d);
    let r = x * c.layout_sign(d);
    let (u, v) = (p.x - p.dz * p.onto(r), p.z + p.dx * p.onto(r));
    let mut floor = ground(u, v);
    // A column centre can land on the uphill side of a terrain triangle.
    // Match the unbanked box transform and bury all four corners as well.
    if js::truthy(width) {
        let n = (width / 3.).ceil();
        let mut i = 0.;
        while i <= n {
            for t in [-length / 2., length / 2.] {
                let q = width * (i / n - 0.5);
                floor = js::min(floor, ground(u - p.dz * q + p.dx * t, v + p.dx * q + p.dz * t));
            }
            i += 1.;
        }
    }
    floor - p.y - 0.8
}

/// Level of the ground itself, for paving and the foot of a flight. `rail_foot`
/// lies 0.8 m deeper to bury the base of a column.
pub fn rail_street(c: &Course, d: f64, x: f64, fallback: f64) -> f64 {
    rail_foot(c, d, x, fallback - 0.8, 0., 0.) + 0.8
}

// The last profile point used to stop 17 m below the rail even where the
// excavated terrain fell away further. Sample each toe on its own side.
/// The default depth is 13.
pub fn bank_foot<'a>(b: &'a Batch, axis: Axis<'a>, stretch: Option<Axis<'a>>, depth: f64) -> impl Fn(f64, f64, f64) -> f64 + 'a {
    move |d, x, y| {
        if y != -depth { y } else { js::min(y, rail_foot(&b.course, d, axis(d) + x * stretch.map_or(1., |s| s(d)), y, 0., 0.)) }
    }
}

/// Edge of the square `bank_texels` in pixels.
const BANK_SIZE: usize = 512;
// Short grass and bare earth on the slope should stay matte even at the
// low viewing angle under a viaduct. A repeating tile is shared by all runs.
/// RGBA (sRGB), row by row.
pub fn bank_texels() -> Vec<u8> {
    const SIZE: usize = BANK_SIZE;
    let mut texels = vec![0u8; SIZE * SIZE * 4];
    let rng = random(3477.);
    let octave = |cells: usize| {
        let values: Vec<f32> = (0..cells * cells).map(|_| (rng.next() - 0.5) as f32).collect();
        move |col: usize, row: usize| {
            let at = |x: usize, y: usize| values[(y % cells) * cells + x % cells] as f64;
            let (u, v) = ((col * cells) as f64 / SIZE as f64, (row * cells) as f64 / SIZE as f64);
            let (x, y) = (u.floor(), v.floor());
            let (f, g) = (smoothstep(0., 1., u - x), smoothstep(0., 1., v - y));
            let (x, y) = (x as usize, y as usize);
            (1. - g) * ((1. - f) * at(x, y) + f * at(x + 1, y)) + g * ((1. - f) * at(x, y + 1) + f * at(x + 1, y + 1))
        }
    };
    let (broad, clump, fine) = (octave(7), octave(23), octave(91));
    for row in 0..SIZE {
        for col in 0..SIZE {
            let patch = broad(col, row) + 0.74 * clump(col, row) + 0.5 * fine(col, row);
            let light = patch * 26. + 67. * (rng.next() - 0.5);
            let dry = 17. * smoothstep(0.05, 0.7, patch);
            let i = 4 * (row * SIZE + col);
            for (k, v) in [97. + light + dry, 112. + light, 76. + light * 0.75, 255.].into_iter().enumerate() {
                texels[i + k] = js::to_int32(v) as u8;
            }
        }
    }
    texels
}
pub const RAIL_BANK: Mat = mat("rail-bank");
static BANK: LazyLock<Material> = LazyLock::new(|| {
    let map = Texture {
        srgb: true,
        mipmaps: true,
        min: Filter::LinearMipLinear,
        mag: Filter::Linear,
        ..Texture::pixels(bank_texels(), BANK_SIZE as u32, BANK_SIZE as u32, Format::Rgba8).repeating()
    };
    Material { map: Some(Arc::new(map)), roughness: 1., ..Material::standard() }
});
pub fn bank_surface(b: &Batch) -> Mat {
    if !b.kit.has(RAIL_BANK) {
        b.kit.set("rail-bank", super::season::grass(BANK.clone()));
        if !WEB_LOOK {
            // The copy with vertex colours leaves the shader out.
            b.kit.edit(RAIL_BANK, true, |m| *m = super::season::grass(m.clone()));
        }
    }
    RAIL_BANK
}

fn light(d: f64, x: f64, _y: f64) -> f64 {
    0.88 + 0.09 * js::sin(d * 0.073 + x * 0.24) + 0.06 * js::cos(d * 0.31 - x)
}
/// How far a slope may spread (0..1) beside a road that dives under its bank. `room` is the distance
/// from the top of the slope to that road and `up` the level of its rails. The slope stops at the
/// outside of its walls and starts again once the bore is under the bed.
fn over_bore(room: f64, up: f64, profile: &[ProfilePoint]) -> f64 {
    const WALL: f64 = 3.1;
    const AGAIN: f64 = 2.;
    const ROOF: f64 = 6.;
    if room < -WALL {
        return js::max(0.02, smoothstep(0., AGAIN, -WALL - room));
    }
    let [foot, low, _] = profile[profile.len() - 1];
    let reach = match profile.windows(2).position(|p| p[1][1] <= up) {
        Some(i) => {
            let ([x, y, _], [u, v, _]) = (profile[i], profile[i + 1]);
            if y > up && y - v > 1e-6 { x + (u - x) * (y - up) / (y - v) } else { x }
        }
        // A slope that ends above the rails still ends inside of the bore.
        None if low < up + ROOF => foot,
        None => 0.,
    };
    if reach > 0. { js::min(1., js::max(0.02, (room - WALL) / reach)) } else { 1. }
}
/// The same beside the mains in the trough and the box of Daebang, whose middle is `room` away: the slope
/// ends at the outside of the walls.
fn beside_trough(room: f64, up: f64, roofed: bool, profile: &[ProfilePoint]) -> f64 {
    const AGAIN: f64 = 2.;
    if room < -TROUGH {
        return if roofed { js::max(0.02, smoothstep(0., AGAIN, -TROUGH - room)) } else { 1. };
    }
    let reach = match profile.windows(2).position(|p| p[1][1] <= up) {
        Some(i) => {
            let ([x, y, _], [u, v, _]) = (profile[i], profile[i + 1]);
            if y > up && y - v > 1e-6 { x + (u - x) * (y - up) / (y - v) } else { x }
        }
        // Gravel that ends high above the rails of the mains still ends at the walls.
        None => profile[profile.len() - 1][0],
    };
    if reach > 0. { js::min(1., js::max(0.02, (room - TROUGH) / reach)) } else { 1. }
}
/// How far a slope that starts at `axis` may spread at each distance (0..1) without running
/// down over a neighbouring road below it. A retained foot stands there instead. Roads less
/// than `top` below are left to the shoulder.
fn before_low_roads<'a>(c: &'a Course, a: f64, z: f64, side: f64, axis: Axis<'a>, profile: &'a [ProfilePoint], top: f64) -> impl Fn(f64) -> f64 + 'a {
    const PAST: f64 = 5.;
    let roads = if c.line.shared { neighbour_roads(c, a - PAST, z + PAST) } else { vec![] };
    move |d| {
        let mut f = 1.;
        // One more step of the sweep past the mouth of a bore, or the slope spreads out before it.
        let here = |r: &&Neighbour| d >= r.a - PAST && d <= r.z + PAST;
        let others = roads.iter().filter(here).map(|r| js::max(r.a, js::min(r.z, d))).zip(roads.iter().filter(here));
        let others = others.map(|(at, r)| [r.axis(c, at), r.rise(c, at)]);
        // The mains under Daebang lie between walls, and further on under a roof.
        let walls = if c.line.shared { trough(c, d) } else { None };
        if let Some((middle, up, roof)) = walls.filter(|w| (-9.5..top).contains(&w.1)) {
            f = js::min(f, beside_trough((middle - axis(d)) * side, up, roof.is_some(), profile));
        }
        let mains = c.line.shared.then(|| open_roads(c, d)).flatten().into_iter().flatten().take(if walls.is_some() { 2 } else { 4 });
        for [road, up] in others.chain(mains) {
            // Roads in a bore lie under the slope.
            if !(-9.5..top).contains(&up) {
                continue;
            }
            let room = (road - axis(d)) * side;
            // From the Gyeongbu line that road is a neighbour.
            if super::byeongjeom_dive::sunk(c, d, road) {
                f = js::min(f, over_bore(room, up, profile));
                continue;
            }
            let Some(i) = profile.windows(2).position(|p| p[1][1] <= up) else { continue };
            let ([x, y, _], [u, v, _]) = (profile[i], profile[i + 1]);
            let reach = if y > up && y - v > 1e-6 { x + (u - x) * (y - up) / (y - v) } else { x };
            if room > 0. && reach > 0. {
                f = js::min(f, js::max(0.02, (room - 2.6) / reach));
            }
        }
        // The course's own road that dives under the bank (Byeongjeom) is not among those.
        let up = c.beside(d);
        if c.line.shared && (-9.5..top).contains(&up) && crate::seoul::map::dives(c, d) {
            f = js::min(f, over_bore((gap_at(c, d) - axis(d)) * side, up, profile));
        }
        f
    }
}
/// The lowest level of a slope from `axis` at each distance. Where the edge of the bank crosses the bore
/// of a road that dives under it, the slope is folded to a sheet (`over_bore`), which would hang down
/// across the rails: it ends on the roof there. Elsewhere there is no limit.
fn on_bore<'a>(c: &'a Course, a: f64, z: f64, axis: Axis<'a>) -> impl Fn(f64) -> f64 + 'a {
    const PAST: f64 = 5.;
    // To the outside of the walls and one step of the sweep further.
    const HALF: f64 = 3.5;
    const ROOF: f64 = 6.;
    let near = c.line.shared && matches!(&*c.line.code, "K1S" | "K1D");
    let roads = if near && c.line.code == "K1S" { neighbour_roads(c, a - PAST, z + PAST) } else { vec![] };
    move |d| {
        let over = |x: f64, up: f64| {
            let here = up < -2. && js::abs(x - axis(d)) < HALF && super::byeongjeom_dive::bored(c, d, x);
            here.then(|| js::min(up + ROOF, -0.5))
        };
        let own = if near { over(gap_at(c, d), c.beside(d)) } else { None };
        let others = roads.iter().filter(|r| d >= r.a - PAST && d <= r.z + PAST).filter_map(|r| {
            let at = js::max(r.a, js::min(r.z, d));
            over(r.axis(c, at), r.rise(c, at))
        });
        // The roof over the mains at Daebang. The edge of the bank runs across it at a shallow angle.
        let slab = if c.line.shared { trough(c, d) } else { None };
        let slab = slab.and_then(|(middle, _, roof)| roof.filter(|_| js::abs(middle - axis(d)) < TROUGH + 0.5)).map(|y| js::min(y, -0.5));
        own.into_iter().chain(others).chain(slab).fold(f64::NEG_INFINITY, f64::max)
    }
}
/// The streets that pass under the bank beside a section, each in a box of its own. The slope is folded
/// in front of them: grass used to hang over the mouth of the Jeungsan underpass and through its bore.
struct Streets<'a> {
    c: &'a Course,
    bores: Vec<Bore>,
    /// Covered stairs that stand in the slope (stair_plots.rs).
    stairs: bool,
}
impl<'a> Streets<'a> {
    fn new(c: &'a Course, a: f64, z: f64) -> Self {
        let p = c.frame((a + z) / 2.);
        let land = verge_land(c);
        let bores = land.as_ref().and_then(|l| l.bores.as_ref()).map_or(vec![], |near| near(p.x, p.z, (z - a) / 2. + 60.));
        Self { c, bores, stairs: stairs_near(p.x, p.z, (z - a) / 2. + 40.) }
    }
    /// Sweeps go in short steps there, or a slope would reach into the bore between two of them.
    fn step(&self) -> f64 {
        if self.bores.is_empty() && !self.stairs { 2.5 } else { 0.7 }
    }
    fn at(&self, d: f64, x: f64) -> (f64, f64) {
        let (p, r) = (self.c.frame(d), x * self.c.layout_sign(d));
        (p.x - p.dz * p.onto(r), p.z + p.dx * p.onto(r))
    }
    /// How far a slope that starts at `x` may spread (0..1) if it is `reach` wide.
    fn spread(&self, d: f64, x: f64, side: f64, reach: f64) -> f64 {
        const GAP: f64 = 0.5;
        let mut room = f64::INFINITY;
        for bore in &self.bores {
            for out in js::upto(0., 24., 4.) {
                let (u, v) = self.at(d, x + side * out);
                room = js::min(room, out + 2. * js::max(0., bore.near(u, v).0 - GAP));
            }
        }
        if self.stairs {
            let [at, ahead] = [0., 1.].map(|out| self.at(d, x + side * out)).map(|(u, v)| [u, v]);
            room = js::min(room, slope_room(at, ahead));
        }
        js::max(0.005, js::min(1., room / reach))
    }
    /// The lowest level of the folded slope: it ends on the roof of the bore.
    fn least(&self, d: f64, x: f64) -> f64 {
        let ((u, v), y) = (self.at(d, x), self.c.frame(d).y);
        let over = self.bores.iter().map(|b| b.near(u, v)).filter(|(gap, _)| *gap < 0.);
        over.map(|(_, roof)| js::min(-0.5, roof.map_or(-0.5, |top| top - y))).fold(f64::NEG_INFINITY, js::max)
    }
}
/// 굴 위에 서는 곧은 벽의 밑. 둑의 비탈은 굴 앞에서 접히지만 벽은 접을 수 없으므로, 굴이 지나는 만큼만 밑을 지붕의 윗면까지
/// 올린다. 굴은 선로와 비스듬히 만나므로 벽의 면마다 드나드는 자리가 다르다.
pub(super) struct WallFoot<'a> {
    b: &'a Batch,
    streets: Streets<'a>,
}
impl<'a> WallFoot<'a> {
    pub fn new(b: &'a Batch, a: f64, z: f64) -> Self {
        Self { b, streets: Streets::new(&b.course, a, z) }
    }
    /// 가장 깊이 든 굴의 바깥 벽까지의 거리(안쪽은 음수)와 그 지붕. 이웃한 토막의 둥근 끝도 이 자리에 걸치므로 하나만 고른다.
    fn bore(&self, d: f64, x: f64) -> Option<(f64, Option<f64>)> {
        let (u, v) = self.streets.at(d, x);
        self.streets.bores.iter().map(|b| b.near(u, v)).min_by(|p, q| p.0.total_cmp(&q.0))
    }
    /// 이 자리가 굴 위인가. 벽이 끊기는 모서리는 굴의 벽(두께 0.28 m) 속에 숨는다.
    pub fn over(&self, d: f64, x: f64) -> bool {
        const HIDDEN: f64 = 0.14;
        self.bore(d, x).is_some_and(|(gap, _)| gap < -HIDDEN)
    }
    /// 레일에서 잰 벽의 밑. 틈이 보이지 않게 지붕(두께 0.1 m 이상)의 속에서 끝난다. 지붕이 없으면 선로의 바닥판에서 끝난다.
    pub fn level(&self, d: f64, x: f64) -> f64 {
        const SUNK: f64 = 0.05;
        const BED: f64 = -0.5;
        let roof = self.bore(d, x).and_then(|(_, roof)| roof);
        roof.map_or(BED, |top| js::min(BED, top - SUNK - self.b.frame(d).y))
    }
    /// `from`~`to`를 `at`이 주는 자리(거리와 옆) 가운데 하나라도 굴에 드나드는 데서 나눈다. 굴이 없으면 통째다.
    pub fn parts<const N: usize>(&self, from: f64, to: f64, at: &dyn Fn(f64) -> [[f64; 2]; N]) -> Vec<(f64, f64)> {
        const STEP: f64 = 0.25;
        if self.streets.bores.is_empty() || to <= from {
            return vec![(from, to)];
        }
        let state = |t: f64| at(t).map(|[d, x]| self.over(d, x));
        let n = js::max(1., js::ceil((to - from) / STEP));
        let (mut out, mut start, mut now, mut last) = (vec![], from, state(from), from);
        for i in js::range(1., n + 1.) {
            let end = if i == n { to } else { from + (to - from) * i / n };
            // 한 걸음 안에서 두 면이 잇따라 드나들 수도 있다.
            while state(end) != now {
                let (mut lo, mut hi) = (last, end);
                for _ in 0..16 {
                    let mid = (lo + hi) / 2.;
                    if state(mid) == now { lo = mid } else { hi = mid }
                }
                if hi - start > 0.001 {
                    out.push((start, hi));
                    start = hi;
                }
                (now, last) = (state(hi), hi);
            }
            last = end;
        }
        if to - start > 0.001 {
            out.push((start, to));
        }
        out
    }
    /// `parts`가 나눈 한 토막의 높이. 굴에 걸친 면은 레일 밑 `depth`까지 내려가던 밑을 지붕까지만 내리고, 나머지는 `foot`을 따른다.
    /// `at`은 `parts`에 준 것이다. 자리가 둘이면 왼쪽과 오른쪽의 곧은 면이고, 셋이면 한 비탈의 위와 가운데와 밑이라 하나만 걸쳐도 올린다.
    /// 밑은 그 면의 윗변 `top`을 넘지 않는다.
    pub fn raised<'s, const N: usize>(
        &'s self,
        (from, to): (f64, f64),
        at: &'s dyn Fn(f64) -> [[f64; 2]; N],
        [top, depth]: [f64; 2],
        foot: &'s dyn Fn(f64, f64, f64) -> f64,
    ) -> impl Fn(f64, f64, f64) -> f64 + 's {
        let over = at((from + to) / 2.).map(|[d, x]| self.over(d, x));
        move |d, x, y| {
            let face = if N == 2 { usize::from(x > 0.) } else { N - 1 };
            let met = if N == 2 { over[face] } else { over.contains(&true) };
            if y != -depth || !met {
                return foot(d, x, y);
            }
            let [d, x] = at(d)[face];
            js::min(top, self.level(d, x))
        }
    }
}
/// 둑의 바깥쪽이 굴의 어귀를 지나는 자리들: 굴마다 선로를 따라 잰 두 끝과, 거기서 비탈이 끝날 옆 자리.
#[derive(Default)]
pub(super) struct Brows(Vec<[f64; 4]>);
impl Brows {
    /// 나란한 두 굴의 틈이 이보다 좁으면 비탈을 두지 않는다. 도감로의 틈은 2 m쯤이다. 어림이다.
    const NARROW: f64 = 4.;
    /// 굴의 옆에서 비탈이 제 폭으로 펴지는 거리. 어림이다.
    const BESIDE: f64 = 3.;
    /// 굴이나 두 굴의 틈까지의 거리와, 거기서 비탈이 끝날 자리. 굴에서 멀면 없다.
    fn at(&self, d: f64) -> Option<(f64, f64)> {
        let inside = self.0.iter().find(|[u, v, ..]| (*u..=*v).contains(&d)).map(|[u, v, p, q]| (0., mix(*p, *q, (d - u) / js::max(v - u, 1e-9))));
        let between = || {
            let gap = self.0.windows(2).find(|w| d > w[0][1] && d < w[1][0] && w[1][0] - w[0][1] < Self::NARROW)?;
            Some((0., mix(gap[0][3], gap[1][2], (d - gap[0][1]) / (gap[1][0] - gap[0][1]))))
        };
        let beside = || {
            let ends = self.0.iter().flat_map(|[u, v, p, q]| [(js::abs(d - u), *p), (js::abs(d - v), *q)]);
            ends.filter(|(off, _)| *off < Self::BESIDE).min_by(|a, b| a.0.total_cmp(&b.0))
        };
        inside.or_else(between).or_else(beside)
    }
    /// 굴의 지붕 위인가. 두 굴의 틈은 아니다.
    pub fn over(&self, d: f64) -> bool {
        self.0.iter().any(|[u, v, ..]| (*u..=*v).contains(&d))
    }
    /// 비탈이 끝날 옆 자리와, 비탈이 제 폭으로 펴진 몫(0~1). 굴에서 멀면 없다.
    pub fn edge(&self, d: f64) -> Option<(f64, f64)> {
        self.at(d).map(|(off, edge)| (edge, smoothstep(0., Self::BESIDE, off)))
    }
    /// `a`~`z`를 비탈의 꼴이 바뀌는 데서 나눈다. 굴이 없으면 통째다.
    pub fn parts(&self, a: f64, z: f64) -> Vec<(f64, f64)> {
        let mut cuts: Vec<f64> = self.0.iter().flat_map(|[u, v, ..]| [u - Self::BESIDE, *u, *v, v + Self::BESIDE]).filter(|d| *d > a + 0.001 && *d < z - 0.001).collect();
        cuts.extend([a, z]);
        cuts.sort_by(f64::total_cmp);
        cuts.windows(2).filter(|w| w[1] - w[0] > 0.001).map(|w| (w[0], w[1])).collect()
    }
}
impl WallFoot<'_> {
    /// `a`~`z`의 둑이 만나는 어귀들. `at`은 거리와, 둑의 축에서 바깥으로 잰 거리에서 옆 자리를 준다. `most`는 비탈의 끝까지다.
    /// 비탈은 어귀의 윗벽 바로 뒤에서 끝난다. 굴이 비탈의 끝보다 멀리까지 이어지면 `most`에서 끝난다.
    pub fn brows(&self, a: f64, z: f64, at: &dyn Fn(f64, f64) -> f64, most: f64) -> Brows {
        const STEP: f64 = 0.25;
        /// 토막의 밖에 있는 굴도 그 옆의 비탈을 접으므로 굴 하나의 폭보다 넉넉히 살핀다.
        const AROUND: f64 = 14.;
        /// 어귀의 윗벽은 두께가 0.45 m다.
        const BEHIND: f64 = 0.6;
        let bores = &self.streets.bores;
        if bores.is_empty() || z <= a {
            return Brows::default();
        }
        let roofed = |d: f64, out: f64| {
            let (u, v) = self.streets.at(d, at(d, out));
            bores.iter().any(|b| b.roofs(u, v))
        };
        // 바깥에서 들어오며 처음 만나는 지붕의 끝.
        let edge = |d: f64| {
            let n = js::ceil((most + BEHIND) / STEP);
            let first = js::range(0., n + 1.).map(|i| (n - i) * STEP).find(|out| roofed(d, *out))?;
            let (mut lo, mut hi) = (first, first + STEP);
            for _ in 0..8 {
                let mid = (lo + hi) / 2.;
                if roofed(d, mid) { lo = mid } else { hi = mid }
            }
            Some(js::min(most, lo - BEHIND))
        };
        let turn = |mut inside: f64, mut outside: f64| {
            for _ in 0..8 {
                let mid = (inside + outside) / 2.;
                if edge(mid).is_some() { inside = mid } else { outside = mid }
            }
            inside
        };
        let (from, to) = (a - AROUND, z + AROUND);
        let n = js::ceil((to - from) / STEP);
        let place = |i: f64| from + (to - from) * i / n;
        let (mut spans, mut run) = (vec![], None::<[f64; 2]>);
        for i in js::range(0., n + 1.) {
            let here = place(i);
            run = match (edge(here).is_some(), run) {
                (true, None) => Some([if i > 0. { turn(here, place(i - 1.)) } else { here }, here]),
                (true, Some([start, _])) => Some([start, here]),
                (false, Some([start, last])) => {
                    spans.push([start, turn(last, here)]);
                    None
                }
                (false, None) => None,
            };
        }
        spans.extend(run);
        Brows(spans.into_iter().filter_map(|[u, v]| Some([u, v, edge(u)?, edge(v)?])).collect())
    }
}
/// The profile of one side: mirrored and reversed for side -1.
pub fn sided(side: f64, profile: &[ProfilePoint]) -> Vec<ProfilePoint> {
    let mut points: Vec<ProfilePoint> = profile.iter().map(|[x, y, k]| [side * x, *y, *k]).collect();
    if side <= 0. {
        points.reverse();
    }
    points
}

/// The gravel shoulder of `suburban_bank`, from the outermost track.
static SHOULDER: [ProfilePoint; 5] = [P3(1.72, -0.31, 0.55), P(2.53, -0.44), P(3.06, -0.48), P3(4.8, -1.64, 0.56), P3(5.9, -3.32, 0.52)];
/// The same from its upper edge, for `before_low_roads`.
static GRAVEL: [ProfilePoint; 5] = [P(0., -0.31), P(0.81, -0.44), P(1.34, -0.48), P(3.08, -1.64), P(4.18, -3.32)];
/// Lowest level of that shoulder between `a` and `z`, `x` metres outside of the
/// outermost track. It is narrower above a neighbouring road that lies lower.
/// Not for the wall past Hannam, which carries nothing on its shoulder.
pub(crate) fn shoulder_level(c: &Course, a: f64, z: f64, side: f64, outer: Axis, x: f64) -> f64 {
    let top = SHOULDER[0][0];
    let edge = |d: f64| outer(d) + side * top;
    let clear = before_low_roads(c, a, z, side, &edge, &GRAVEL, -0.6);
    let level = |d: f64| {
        let x = top + (x - top) / clear(d);
        SHOULDER.windows(2).find(|p| x <= p[1][0]).map_or(f64::NEG_INFINITY, |p| p[0][1] + (p[1][1] - p[0][1]) * (x - p[0][0]) / (p[1][0] - p[0][0]))
    };
    js::through(a, z, 1.).map(level).fold(f64::INFINITY, js::min)
}
/// 노반의 `x`에서 바깥으로, 역과 함께 그린 덮개 계단(stair_plots.rs)이나 길가의 담(street_wall.rs)까지 남은 폭. 앞에 그런 것이 없으면 무한대다.
pub(crate) fn before_stairs(c: &Course, d: f64, side: f64, x: f64) -> f64 {
    let at = |x: f64| {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        [p.x, p.z]
    };
    let room = slope_room(at(x), at(x + side));
    street_wall::edge(c, d, side).map_or(room, |e| js::min(room, e.room(side * (x - outer_axis(c, d, side)))))
}
/// `a`와 `z` 사이의 노반이 그런 계단의 가까이를 지나는가. `before_stairs`를 거리마다 묻기 전에 본다.
pub(crate) fn stairs_along(c: &Course, a: f64, z: f64) -> bool {
    let p = c.place((a + z) / 2., 0., 0.);
    !WEB_LOOK && stairs_near(p.x, p.z, (z - a) / 2. + 20.)
}
/// `a`와 `z` 사이에서 바깥 선로로부터 `x`까지 놓는 것이 그 계단에 닿지 않는가.
pub(crate) fn clear_of_stairs(c: &Course, a: f64, z: f64, side: f64, outer: Axis, x: f64) -> bool {
    let top = SHOULDER[0][0];
    WEB_LOOK || js::through(a, z, 0.5).all(|d| before_stairs(c, d, side, outer(d) + side * top) >= x - top)
}
/// More air than this under a thing on the shoulder shows.
pub(crate) const AIR: f64 = 0.08;
/// The parts of `a`..`z` where that shoulder reaches under something that runs
/// along the track with its outer edge at `x` and its foot at `foot`.
pub(crate) fn carried(c: &Course, a: f64, z: f64, side: f64, outer: Axis, x: f64, foot: f64) -> Vec<(f64, f64)> {
    // The shoulder is drawn in pieces of about this length.
    const PIECE: f64 = 2.5;
    let lies = |u: f64, v: f64| shoulder_level(c, u - 0.5, v + 0.5, side, outer, x) > foot - AIR && clear_of_stairs(c, u - 0.5, v + 0.5, side, outer, x);
    if lies(a, z) {
        return vec![(a, z)];
    }
    let n = js::ceil((z - a) / PIECE);
    let mut out: Vec<(f64, f64)> = vec![];
    for i in js::range(0., n) {
        let (u, v) = (a + (z - a) * i / n, a + (z - a) * (i + 1.) / n);
        if !lies(u, v) {
            continue;
        }
        match out.last_mut() {
            Some(last) if u - last.1 < 0.01 => last.1 = v,
            _ => out.push((u, v)),
        }
    }
    out
}
/// Ground under the outer edge of a post at `x`, `half` its width, below the
/// rail: the shoulder, or the bed of the lower road that leaves no room for it.
/// None between the tracks, on a bridge and in a tunnel.
pub(crate) fn ground_beside(c: &Course, d: f64, x: f64, half: f64) -> Option<f64> {
    /// From the rail down to the stones of a road.
    const BED: f64 = 0.5;
    /// How far off a road is looked for.
    const REACH: f64 = 7.;
    if c.tunnel(d) || rail_decks(c).iter().any(|s| d > s.a - 3. && d < s.z + 3.) {
        return None;
    }
    let side = [-1., 1.].into_iter().find(|s| (x - outer_axis(c, d, *s)) * s > 0.)?;
    let outer = |d: f64| outer_axis(c, d, side);
    let bank = shoulder_level(c, d - 0.1, d + 0.1, side, &outer, js::abs(x - outer(d)) + half);
    let others = neighbour_roads(c, d - 0.1, d + 0.1).into_iter().map(|r| [r.axis(c, d), r.rise(c, d)]);
    let beds = others
        .chain(open_roads(c, d).into_iter().flatten())
        .filter(|[axis, up]| (0. ..REACH).contains(&((axis - x) * side)) && (-9.5..-0.6).contains(up))
        .map(|[_, up]| up - BED);
    Some(beds.fold(bank, js::max)).filter(|y| y.is_finite())
}

// Preserve the gravel shoulder and its shrubs. Below them continue with
// grassed benches instead of stretching the last few metres of gravel into
// a vertical face where the DEM falls away (Sindundoyechon, Jeongok).
pub fn suburban_bank(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) -> bool {
    let c = &*b.course;
    let mid = (a + z) / 2.;
    let st = (c.line.code == "Kc" && side == c.dir).then(|| c.nearest(mid));
    // OSM 405575390 / 405486067. Just east of Hannam the nearest rail
    // comes within 6 m of the cycle path. Retain the narrow shoulder and
    // let the grassy slope spread out again as the path turns away.
    let wall = st.filter(|st| st.stop.code == "K113" && (mid - st.d) * c.dir > 0. && (mid - st.d) * c.dir < 440.);
    if wall.is_none() && verge(b, a, z, side, outer, false) {
        return true;
    }
    if super::stations::jungang_rooms::bank_beside_hall(c, wall, [a, z], &|u, v| suburban_bank(b, u, v, side, outer)) {
        return true;
    }
    let squeeze = wall.map(|st| {
        move |d: f64| {
            let p = c.frame(d);
            let r = outer(d) * c.layout_sign(d);
            let space = -oksu_offset(p.x - p.dz * p.onto(r), p.z + p.dx * p.onto(r)) - 4.05;
            js::max(0.004, js::min(smoothstep(275., 410., (d - st.d) * c.dir), (space - 1.72) / 11.68))
        }
    });
    let edge = |d: f64| outer(d) + side * 1.72;
    let streets = Streets::new(c, a, z);
    let step = streets.step();
    let low = before_low_roads(c, a, z, side, &edge, &GRAVEL, -0.6);
    // 대피선의 비탈이 그 옆 측선의 노반 밑을 지나 옹벽 앞으로 나왔다. 벽에 둥근 풀밭이 붙은 것처럼 보였다(동두천 남쪽).
    let yard = Abreast::new(c, a, z, side, outer);
    let beds = |d: f64| js::max(0.02, js::min(1., (yard.room(d) - 1.72) / 4.18));
    // 길가의 담(street_wall.rs) 앞에서는 비탈을 접지 않고 담 속에서 자른다.
    let walled = street_wall::beside(c, [a, z], side);
    let held = |d: f64| if walled { street_wall::edge(c, d, side) } else { None };
    let clear = |d: f64| {
        let slope = if held(d).is_some_and(|e| e.whole()) { low(d) } else { js::min(low(d), streets.spread(d, edge(d), side, 4.18)) };
        js::min(slope, beds(d))
    };
    let narrow = squeeze.is_none() && ([a, mid, z].iter().any(|d| clear(*d) < 1.) || !streets.bores.is_empty() || streets.stairs || !yard.is_empty());
    let spread = if narrow { Some(&clear as Axis) } else { squeeze.as_ref().map(|f| f as Axis) };
    if wall.is_some() {
        let curb = |d: f64| outer(d) + side * 1.94;
        let face = [P(-0.1, -0.84), P(-0.1, 0.08), P(0.1, 0.08), P3(0.1, -13., 0.64)].map(|[x, y, k]| [x * side, y, k]);
        let foot = bank_foot(b, &curb, None, 13.);
        b.sweep_with(Mat::CEMENT, a, z, &face, 0xa19f96, 2.5, 2., Sweep { shift: Some(&curb), height: Some(&foot), ..Sweep::default() });
        // A surveyed screen stands in for the open railing.
        let screened = verge(b, a, z, side, outer, true);
        for h in if screened { &[][..] } else { &[0.55, 1.13] } {
            b.sweep_with(
                Mat::STEEL,
                a,
                z,
                &[P(-0.03, *h), P(0.03, *h), P(0.03, h + 0.055)],
                0x898983,
                2.,
                2.,
                Sweep { shift: Some(&curb), ..Sweep::default() },
            );
        }
        for d in super::guideway::marks(a, z, 2.5).into_iter().filter(|_| !screened) {
            b.box_(Mat::STEEL, d, curb(d), 0.62, 0.076, 1.18, 0.076, 0x727571);
        }
    }
    let shift = |d: f64| match spread {
        Some(spread) => outer(d) + side * 1.72 * (1. - spread(d)),
        None => outer(d),
    };
    // On the Gyeongui-Jungang and Gyeongchun lines grass and scrub begin at
    // the edge of the path beside the ballast (60723, 60636, 60701).
    let green = c.line.code.starts_with("Kc") || c.line.code.starts_with("Kf");
    let least = on_bore(c, a, z, &edge);
    let down_to = |d: f64, _: f64, y: f64| js::max(y, js::max(least(d), streets.least(d, shift(d) + side * 1.72)));
    let cut = |d: f64, x: f64| {
        let Some(e) = held(d) else { return x };
        let f = spread.map_or(1., |s| s(d));
        side * (e.held(1.72 * (1. - f) + x.abs() * f) - 1.72 * (1. - f)) / f
    };
    let cut: Option<&dyn Fn(f64, f64) -> f64> = if walled { Some(&cut) } else { None };
    let edge = Sweep { shift: Some(&shift), stretch: spread, height: Some(&down_to), cut, ..Sweep::default() };
    let gravel = if green { &SHOULDER[..3] } else { &SHOULDER[..] };
    let (stone, tone) = shoulder_stone(&b.kit, 0x988b75);
    b.sweep_with(stone, a, z, &sided(side, gravel), tone, 2.15, step, edge);
    if green {
        let grass = [P3(3.06, -0.48, 0.9), P3(4.8, -1.64, 0.96), P(5.9, -3.32)];
        let edge = Sweep { shift: Some(&shift), lum: Some(&light), stretch: spread, height: Some(&down_to), ..Sweep::default() };
        b.sweep_with(bank_surface(b), a, z, &sided(side, &grass), 0xffffff, 23., step, edge);
    }
    let axis = |d: f64| {
        let foot = shift(d) + side * 5.9 * spread.map_or(1., |s| s(d));
        held(d).map_or(foot, |e| outer(d) + side * e.held(side * (foot - outer(d))))
    };
    let ends: Vec<f64> = rail_decks(c).iter().flat_map(|p| [p.a, p.z]).filter(|d| *d > a - 23. && *d < z + 23.).collect();
    let profile =
        [P(0., -3.32), P(3.2, -8.2), P(6.5, -11.2), P(7.5, -11.27), P(15., -18.4), P(16., -18.47), P(23., -25.), P3(25., -36., 0.64)];
    let clear = before_low_roads(c, a, z, side, &axis, &profile, -2.);
    let stretch = |d: f64| {
        let mut f = js::min(clear(d), streets.spread(d, axis(d), side, 25.));
        for end in &ends {
            f = js::min(f, smoothstep(0., 23., (end - d).abs()));
        }
        let wide = spread.map_or(1., |s| s(d));
        // 풀밭은 바깥 선로에서 이만큼 떨어진 데서 시작한다.
        let from = 1.72 + 4.18 * wide;
        f = js::max(0., js::min(f, (yard.room(d) - from) / (25. * wide)));
        (0.005 + 0.995 * f) * wide * held(d).map_or(1., |e| e.share())
    };
    let foot = bank_foot(b, &axis, Some(&stretch), 36.);
    let least = on_bore(c, a, z, &axis);
    let foot = |d: f64, x: f64, y: f64| js::max(foot(d, x, y), js::max(least(d), streets.least(d, axis(d))));
    b.sweep_with(
        bank_surface(b),
        a,
        z,
        &sided(side, &profile),
        0xffffff,
        23.,
        step,
        Sweep { shift: Some(&axis), lum: Some(&light), stretch: Some(&stretch), height: Some(&foot), ..Sweep::default() },
    );
    beside_the_mouth(b, a, z, side, &|d| outer(d) + side * 1.72);
    if streets.stairs {
        behind_stairs(b, a, z, side, &|d| outer(d) + side * 1.72);
    }
    if walled {
        street_wall::gate(b, a, z, side, outer);
    }
    wall.is_some()
}
/// 월계 3번의 계단과 입구 옆에서 접힌 비탈을 받치는 낮은 콘크리트 담(사진 20242, 27044의 회색 담 밑). 높이는 노반에 맞춘 추정이고,
/// 그 위의 방음벽은 세우지 않는다. 문의 남쪽에서는 `street_wall.rs`의 담이 이어받는다. `edge`는 자갈 어깨의 윗모서리다.
fn behind_stairs(b: &Batch, a: f64, z: f64, side: f64, edge: Axis) {
    /// 비탈이 이보다 넓게 남으면 담이 끝난다.
    const NARROW: f64 = 0.8;
    const STEP: f64 = 0.5;
    const THICK: f64 = 0.09;
    /// 담에서 잘리는 자갈(`ballast::bed_surface`)보다 조금 높다.
    const TOP: f64 = -0.16;
    let c = &*b.course;
    let room = |d: f64| before_stairs(c, d, side, edge(d));
    let here = |d: f64| {
        let p = c.place(d, edge(d) * c.layout_sign(d), 0.);
        room(d) < NARROW && needs_wall(p.x, p.z) && !street_wall::takes_over(c, d, side)
    };
    let foot = |d: f64| edge(d) + side * js::min(NARROW, room(d));
    let face = sided(side, &[P(0., -3.4), P(0., TOP), P(THICK, TOP), P(THICK, -3.4)]);
    let n = js::max(1., js::ceil((z - a) / STEP));
    let at = |i: f64| a + (z - a) * i / n;
    let mut from = None;
    for i in js::range(0., n + 1.) {
        if i < n && here(at(i)) && here(at(i + 1.)) {
            from = from.or(Some(i));
        } else if let Some(first) = from.take() {
            b.sweep_with(Mat::CEMENT, at(first), at(i), &face, 0x8f8d86, 2., STEP, Sweep { shift: Some(&foot), ..Sweep::default() });
        }
    }
}
/// The last metres before a mouth at Daebang, where the edge of the bank already stands inside of the walls
/// of the trough: there is no room for a slope between the two roads, so concrete holds the upper one.
fn beside_the_mouth(b: &Batch, a: f64, z: f64, side: f64, edge: Axis) {
    // In front of the slope, which is folded to a sheet there.
    const FACE: f64 = 0.16;
    const STEP: f64 = 0.5;
    let c = &*b.course;
    if !c.line.shared {
        return;
    }
    let up = |d: f64| trough(c, d).map(|w| w.1);
    let here = |d: f64| {
        let Some((middle, ..)) = trough(c, d) else { return false };
        let p = c.place(d, middle * c.layout_sign(d), 0.);
        js::abs(middle - edge(d)) < TROUGH && !in_the_box(p.x, p.z, 0.)
    };
    let foot = |d: f64, _: f64, y: f64| if y < -1. { up(d).unwrap_or(-7.5) - 0.9 } else { y };
    let face = sided(side, &[P(-0.1, -0.26), P(FACE, -0.26), P(FACE, -8.)]);
    let n = js::max(1., js::ceil((z - a) / STEP));
    let at = |i: f64| a + (z - a) * i / n;
    let mut from = None;
    for i in js::range(0., n + 1.) {
        let on = i < n && here(at(i)) && here(at(i + 1.));
        match from {
            None if on => from = Some(at(i)),
            Some(u) if !on => {
                b.sweep_with(Mat::CEMENT, u, at(i), &face, 0x9b988f, 2.5, 1., Sweep { shift: Some(edge), height: Some(&foot), ..Sweep::default() });
                from = None;
            }
            _ => {}
        }
    }
}

// Join the two separate 1.33 m deep slabs. Keep the outer edge under the
// existing parapet and retain a narrow vertical face in a portal cutting.
pub fn rail_bank(b: &Batch, a: f64, z: f64, left: Axis, right: Axis) {
    // The stairs and the hall under the platforms lie inside a bank that is
    // level with the street: its sides stop above their ceiling there.
    let rooms = rooms_below(&b.course, a, z);
    let mut from = a;
    for (u, v) in rooms {
        if u > from {
            bank_piece(b, from, u, left, right, false);
        }
        bank_piece(b, u, v, left, right, true);
        from = v;
    }
    if from < z {
        bank_piece(b, from, z, left, right, false);
    }
}
/// Parts of a section with rooms under the platforms.
fn rooms_below(c: &Course, a: f64, z: f64) -> Vec<(f64, f64)> {
    let st = c.nearest((a + z) * 0.5);
    if !below_concourse(st) {
        return vec![];
    }
    let at = platform_access(c, st);
    let (from, to) = if stairs_way(c, st) > 0. { (at - 7.5, at + 34.3) } else { (at - 34.3, at + 7.5) };
    let (u, v) = (js::max(a, from), js::min(z, to));
    // Grass slopes leave them alone. Only a wall has to give way.
    if u < v && (walled(c, (a + z) * 0.5) || walled(c, (u + v) * 0.5)) { vec![(u, v)] } else { vec![] }
}
fn walled(c: &Course, d: f64) -> bool {
    c.line.code == "K9" || c.surface_level(d) >= c.frame(d).y - 0.8
}
fn bank_piece(b: &Batch, a: f64, z: f64, left: Axis, right: Axis, rooms: bool) {
    let c = &*b.course;
    let mid = (a + z) * 0.5;
    let centre = |d: f64| (left(d) + right(d)) * 0.5;
    let (stone, tone) = shoulder_stone(&b.kit, 0x847e71);
    b.sweep_with(
        stone,
        a,
        z,
        &[P(-0.5, -0.56), P(0.5, -0.56)],
        tone,
        2.,
        2.5,
        Sweep { shift: Some(&centre), stretch: Some(&|d| right(d) - left(d) + 4.9), ..Sweep::default() },
    );
    let retained = walled(c, mid);
    // Wrap the slope into a wing wall over the last 18 m before a bridge.
    // Also close the profile gradually where it enters a portal cutting.
    let ends: Vec<f64> = rail_decks(c).iter().flat_map(|p| [p.a, p.z]).filter(|d| *d > a - 18. && *d < z + 18.).collect();
    let taper = |d: f64| {
        let mut f = smoothstep(0.8, 2.2, c.frame(d).y - c.surface_level(d));
        for end in &ends {
            f = js::min(f, smoothstep(0., 18., (end - d).abs()));
        }
        0.01 + 0.99 * f
    };
    let streets = Streets::new(c, a, z);
    let hanyang = (c.line.code == "K4" || c.line.code == "Kd") && c.nearest(mid).stop.name == "한대앞";
    for side in [-1., 1.] {
        let level = !retained && grass_edge_at(c, mid);
        let shoulder = |d: f64| if level { grass_edge(c, d) } else { 0. };
        let axis = |d: f64| if side < 0. { left(d) } else { right(d) } + side * (2.5 + shoulder(d));
        if line_beside(c, mid, axis(mid)) {
            continue;
        }
        if level {
            let line = if side > 0. { [P(-1., -0.47), P(0., -0.5)] } else { [P(0., -0.5), P(1., -0.47)] };
            let wide = |d: f64| 0.01 + shoulder(d);
            let form = Sweep { shift: Some(&axis), lum: Some(&light), stretch: Some(&wide), ..Sweep::default() };
            b.sweep_with(bank_surface(b), a, z, &line, 0xffffff, 23., 2.5, form);
            let mut i = (a / 0.9).floor();
            while i * 0.9 < z {
                let rng = random(i * 7919. + side * 431.);
                let d = (i + rng.next()) * 0.9;
                i += 1.;
                let w = shoulder(d);
                if d >= a && d < z && w > 1. && rng.next() < 0.7 {
                    let x = axis(d) - side * w * (0.05 + 0.68 * rng.next());
                    if super::between_lines::suin_floor(c, d, x).is_some_and(|floor| -0.5 < floor) {
                        continue;
                    }
                    let height = 0.14 + rng.next() * 0.3;
                    grass_clump(b, d, x, -0.5, height, &rng);
                }
            }
        }
        let profile = [
            P(0., -0.49),
            P(0.41, -0.57),
            P(0.92, -0.64),
            P3(5.6, -4.58, 0.96),
            P3(6.53, -4.63, 0.94),
            P3(12., -10.4, 0.84),
            P3(13., -10.48, 0.86),
            P3(20., -17., 0.82),
            P3(23., -30., 0.62),
        ];
        let clear = before_low_roads(c, a, z, side, &axis, &profile, -2.);
        // Same survey axis as hanyang-platform.ts (OSM footbridge 700446438).
        // The near traffic lane starts about 39 m from that axis. A full slope
        // fits on three approaches but the southbound Line 4 throat is wider.
        let stretch = |d: f64| {
            let taper = |d: f64| js::min(js::min(taper(d), clear(d)), streets.spread(d, axis(d), side, 23.));
            if !(hanyang && side == c.dir) {
                return taper(d);
            }
            let p = c.frame(d);
            let r = axis(d) * c.layout_sign(d);
            let edge = (p.x - p.dz * p.onto(r) + 10994.8) * 0.787 - (p.z + p.dx * p.onto(r) - 28443.85) * 0.617;
            js::min(taper(d), js::max(0.05, (36.6 - edge) / 12.))
        };
        let foot = bank_foot(b, &axis, Some(&stretch), 30.);
        let least = on_bore(c, a, z, &axis);
        let foot = |d: f64, x: f64, y: f64| js::max(foot(d, x, y), js::max(least(d), streets.least(d, axis(d))));
        let profile = if rooms && retained { &profile[..2] } else { &profile[..] };
        b.sweep_with(
            if retained { Mat::CEMENT } else { bank_surface(b) },
            a,
            z,
            &sided(side, profile),
            if retained { 0xa6a39b } else { 0xffffff },
            if retained { 2.42 } else { 23. },
            streets.step(),
            Sweep {
                shift: Some(&axis),
                lum: if retained { None } else { Some(&light) },
                stretch: Some(&stretch),
                height: Some(&foot),
                ..Sweep::default()
            },
        );
        let Some(land) = verge_land(c).filter(|_| !retained && b.kit.has(FOLIAGE)) else { continue };
        let mut i = (a / 0.78).floor();
        while i * 0.78 < z {
            let rng = random(i * 17431. + side * 983.);
            let d = (i + rng.next()) * 0.78;
            i += 1.;
            if d < a || d >= z || stretch(d) < 0.7 {
                continue;
            }
            let t = rng.next();
            let low = rng.next() < 0.4;
            let x = axis(d) + side * if low { 6.53 + 5.47 * t } else { 0.92 + 4.68 * t } * stretch(d);
            let y = if low { -4.63 - 5.77 * t } else { -0.64 - 3.94 * t };
            if super::between_lines::suin_floor(c, d, x).is_some_and(|floor| y < floor) {
                continue;
            }
            let p = b.coord(d, x, y);
            if !(land.planting_clear)(p.x, p.z, 1.9) || land.ground.as_ref().is_some_and(|g| g(p.x, p.z) > p.y) {
                continue;
            }
            if rng.next() + js::sin(d * 0.23) * 0.22 > 0.77 {
                let height = 1.05 + rng.next() * 1.16;
                // Arguments are evaluated before the call, so the width is
                // drawn before the tree uses the generator.
                let width = 1.54 + rng.next();
                let Some(width) = bush_beside(c, d, x, width) else { continue };
                tree(b, p.x, p.y, p.z, height, &rng, width, true);
            } else {
                let height = 0.18 + rng.next() * 0.35;
                grass_clump(b, d, x, y, height, &rng);
            }
        }
    }
}

/// Where a bent stands, and its columns relative to the centre line.
#[derive(Clone, Debug, PartialEq)]
pub struct PierSite {
    pub d: f64,
    pub posts: Vec<f64>,
}
/// 상행은 하행의 선형을 거꾸로 달린다. 하행의 거리에서 `pitch`마다 놓은 자리와 만나는 첫 거리.
pub fn grid_start(c: &Course, pitch: f64) -> f64 {
    c.track.lane.as_ref().map_or(0., |lane| lane.reference(0.).rem_euclid(pitch))
}
/// 하행에서 본 앞뒤와 좌우를 이 방향의 것으로 바꾸는 부호.
pub fn grid_turn(c: &Course) -> f64 {
    if c.track.lane.is_some() { -1. } else { 1. }
}
// Resolve each station on a route-wide grid, including neighbours whose
// suggested adjustment could put them in the adjacent streaming section.
/// The nominal post is `[0]` by default.
pub fn rail_pier_site(c: &Course, d: f64, centre: Axis, nominal: &[f64]) -> Option<PierSite> {
    let land = verge_land(c);
    // 순환선의 상행은 하행의 선형에서 찾아 뒤집는다. 차도의 가장자리에 몇 cm로 걸린 자리도 갈리지 않는다.
    if let Some(lane) = c.track.lane.as_ref().filter(|_| c.line.code == "K2") {
        let down = &*lane.course;
        let turned = |posts: &[f64]| -> Vec<f64> { posts.iter().rev().map(|x| -x).collect() };
        let middle = |at: f64| gap_at(down, at) - centre(lane.reference(at));
        let site = pier_site(down, land, lane.reference(d), &middle, &turned(nominal))?;
        return Some(PierSite { d: lane.reference(site.d), posts: turned(&site.posts) });
    }
    pier_site(c, land, d, centre, nominal)
}
fn pier_site(c: &Course, land: Option<Arc<VergeLand>>, d: f64, centre: Axis, nominal: &[f64]) -> Option<PierSite> {
    let Some(pier_clear) = land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()) else {
        return Some(PierSite { d, posts: nominal.to_vec() });
    };
    let clear = |x: f64, z: f64| {
        // 옆 노선의 고가는 그 노선의 선형으로 짓지만 이 장면의 열차가 그 밑을 달린다.
        let level = c.frame(d).y;
        !land.as_ref().and_then(|l| l.under.as_ref()).is_some_and(|under| under(x, z, level)) && pier_clear(x, z, 1.56) && (c.line.code != "Kc" || x < 3350. || x > 3900. || z < 2500. || z > 3110. || oksu_offset(x, z) < -6.)
    };
    // The U-Line uses a tighter 23 m pitch. Two neighbours must never
    // exchange places or touch when they approach a crossing from both ends.
    let mut shifts = vec![0., -3., 3., -6., 6., -9., 9.];
    if c.line.train.code != "Kj" {
        shifts.extend([-12., 12.]);
    }
    // 상행은 앞뒤와 좌우가 뒤집혀 있다. 하행과 같은 차례로 찾아야 두 방향이 같은 교각을 본다.
    let turn = grid_turn(c);
    for delta in &mut shifts {
        *delta *= turn;
    }
    // 고가 옆의 계단은 교각이 뚫지 않는다. 문형 교각의 다리는 계단 바깥에 선다.
    let climbs = climbs_near(c, d);
    let climb = |s: f64, x: f64| climbs.iter().any(|k| k.meets(s, x));
    for delta in &shifts {
        let s = d + delta;
        let (p, x, sign) = (c.frame(s), centre(s), c.layout_sign(s));
        let stair = in_guro_stair(c, s);
        let available = |offset: f64| {
            let at = (x + offset) * sign;
            !stair && clear(p.x - p.dz * p.onto(at), p.z + p.dx * p.onto(at)) && !blocks(c, s, x + offset, 0.) && !climb(s, x + offset)
        };
        if nominal.iter().all(|o| available(*o)) {
            return Some(PierSite { d: s, posts: nominal.to_vec() });
        }
        // A slightly eccentric head at the nominal station avoids bunching
        // several bents against the same edge of a diagonal crossing.
        for offset in [-1., 1., -2., 2., -3., 3., -4., 4., -5., 5., -6., 6.].map(|x| x * turn) {
            if available(offset) {
                return Some(PierSite { d: s, posts: vec![offset] });
            }
        }
    }
    // On long medians (Nowon, Samga), moving along the line never leaves
    // the carriageway. Straddle it with a crosshead and roadside columns.
    // 계단 바깥으로 멀리 물러난 다리는 뚝섬 3번 쪽에서 건물에 닿으므로 앞뒤의 가까운 자리를 먼저 찾는다.
    let reaches: &[i32] = if climbs.is_empty() { &[34] } else { &[22, 34] };
    for (reach, delta) in reaches.iter().flat_map(|r| shifts.iter().map(move |s| (*r, s))) {
        let s = d + delta;
        if in_guro_stair(c, s) {
            continue;
        }
        let (p, x, sign) = (c.frame(s), centre(s), c.layout_sign(s));
        let mut posts = vec![];
        for side in [-1., 1.] {
            for r in 7..=reach {
                let r = r as f64;
                let at = (x + side * r) * sign;
                if !clear(p.x - p.dz * p.onto(at), p.z + p.dx * p.onto(at)) || blocks(c, s, x + side * r, 0.) || climb(s, x + side * r) {
                    continue;
                }
                posts.push(side * r);
                break;
            }
        }
        if posts.len() == 2 && posts[1] - posts[0] <= 50. {
            return Some(PierSite { d: s, posts });
        }
    }
    None
}

pub fn rail_abutment(b: &Batch, d: f64, x: f64, w: f64, gravel: bool) {
    let foot = js::min(-1.6, rail_foot(&b.course, d, x, -12., w, 1.1));
    b.box_(Mat::CEMENT, d, x, (foot - 0.52) * 0.5, w, -0.52 - foot, 1.1, 0xa6a399);
    if gravel {
        for side in [-1., 1.] {
            let wing = x + side * (w / 2. + 1.55);
            let bottom = js::min(-3.5, rail_foot(&b.course, d, wing, -12., 3.24, 1.));
            b.box_(Mat::CEMENT, d, wing, (bottom - 0.7) * 0.5, 3.24, -0.7 - bottom, 1., 0x998f80);
        }
    }
}

// A road-spanning portal can be five times as wide as a single pier.
// Deepen its crosshead only where the modelled grade leaves room below.
#[allow(clippy::too_many_arguments)]
pub fn rail_crosshead(b: &Batch, d: f64, x: f64, top: f64, w: f64, mut h: f64, mut l: f64, paint: u32) -> f64 {
    if w > 20. {
        let room = top - (rail_foot(&b.course, d, x, -12., 0., 0.) + 0.8) - 4.8;
        let depth = js::max(h, js::min_of([2.4, w * 0.052, room]));
        l += (depth - h) * 0.6;
        h = depth;
        b.box_(Mat::CEMENT, d, x, top - 0.1, w + 0.16, 0.17, l + 0.22, 0xafaea9);
    }
    b.box_(Mat::CEMENT, d, x, top - h / 2., w, h, l, paint);
    top - h
}

/// `a`에서 `z`까지와 그 앞뒤에서 고가를 받치는 자리들. 간격은 다리의 시작에서 센다.
pub fn pier_sites(c: &Course, deck: Option<Deck>, [a, z]: [f64; 2], centre: Axis) -> Vec<PierSite> {
    let length = deck.map_or(0., |p| p.z - p.a);
    let pitch = if js::truthy(length) { length / js::max(1., js::round(length / 27.)) } else { 27. };
    let origin = deck.map_or_else(|| grid_start(c, pitch), |p| p.a + pitch / 2.);
    let mut sites = vec![];
    let mut i = ((a - 12. - origin) / pitch).ceil();
    while origin + i * pitch < z + 12. {
        let at = origin + i * pitch;
        i += 1.;
        if deck.is_some_and(|p| at < p.a || at >= p.z) {
            continue;
        }
        sites.extend(rail_pier_site(c, at, centre, &[0.]));
    }
    sites
}

/// 상판의 폭이 바뀌거나 가장자리가 비스듬한 곳에서, 그림자를 내는 상자가 상판의 밖으로 나오지 않게 짧고 좁게 놓는다.
/// 곧은 상자 하나로 되는 곳이면 놓지 않고 거짓을 낸다.
fn shade_askew(b: &Batch, d: f64, l: f64, centre: Axis, width: Axis) -> bool {
    /// 상자는 상판의 가장자리에서 0.1 m 안에 있다. 이만큼까지는 그 안에서 어긋난다.
    const SLACK: f64 = 0.05;
    // `d`의 방위에서 본 `u`의 두 가장자리: 옆 거리와 앞 거리.
    let edges = |d: f64, u: f64| {
        let p = b.frame(d);
        let at = |side: f64| {
            let q = b.coord(u, centre(u) + side * width(u) / 2., 0.);
            let (x, z) = (q.x - p.x, q.z - p.z);
            [z * p.dx - x * p.dz, x * p.dx + z * p.dz]
        };
        let (p, q) = (at(-1.), at(1.));
        if p[0] < q[0] { [p, q] } else { [q, p] }
    };
    // 길이 `l`의 상자가 들어가는 옆 자리.
    let room = |d: f64, l: f64| {
        let along = [-0.5, -0.25, 0., 0.25, 0.5].map(|k| edges(d, d + k * l));
        [js::max_of(along.iter().map(|e| e[0][0])), js::min_of(along.iter().map(|e| e[1][0]))]
    };
    let [[left, _], [right, _]] = edges(d, d);
    let [lo, hi] = room(d, l);
    let lost = js::max(lo - left, right - hi);
    // 배치를 옮기는 곳에서 상자는 가운데의 비탈만큼 통째로 돈다. 너른 상자는 그때 모서리가 앞뒤로 나간다.
    let [back, ahead] = [-0.5, 0.5].map(|k| edges(d, d + k * l)).map(|[p, q]| (p[0] + q[0]) / 2.);
    let turned = js::abs(ahead - back) / l * (right - left) / 2.;
    if lost < SLACK && turned < SLACK {
        return false;
    }
    let n = js::max(1., js::min(4., js::ceil(lost / 0.3)));
    for i in js::range(0., n) {
        let at = d + ((i + 0.5) / n - 0.5) * l;
        let [lo, hi] = room(at, l / n);
        let w = hi - lo - 0.2;
        if w < 0.5 {
            continue;
        }
        let (p, x) = (b.frame(at), (lo + hi) / 2.);
        b.block(Mat::CEMENT, p.x - p.dz * x, p.y - 1.37, p.z + p.dx * x, w, 0.3, l / n, 0xb7b6af, p.yaw);
    }
    true
}

/// 교각에 얹힌 가로보의 두 끝을 `d`의 가운데에서 잰 거리. 상판이 벌어지거나 좁아지는 곳에서는 앞뒤 모서리까지 상판의 안에 들게
/// 물린다. 아산의 북쪽에서는 한쪽 모서리가 상판의 밖으로 0.26 m까지 나와 있었다.
fn head_ends(d: f64, centre: Axis, width: Axis) -> [f64; 2] {
    /// 상판의 가장자리에서 물린 거리와, 가로보의 앞뒤 길이(2.2 m)의 반.
    const INSIDE: f64 = 0.18;
    const ALONG: f64 = 1.1;
    /// 이보다 적게 어긋나는 곳은 그대로 둔다.
    const SLACK: f64 = 0.01;
    let (x, half) = (centre(d), width(d) * 0.5 - INSIDE);
    let end = |side: f64| {
        let least = js::min_of([-ALONG, ALONG].map(|s| side * (centre(d + s) - x) + width(d + s) * 0.5 - INSIDE));
        if WEB_LOOK || half - least < SLACK { half } else { least }
    };
    [-end(-1.), end(1.)]
}

pub fn rail_viaduct(b: &Batch, a: f64, z: f64, left: Axis, right: Axis, gravel: bool, platform: Option<&Platform>) {
    let c = &*b.course;
    let centre = |d: f64| (left(d) + right(d)) * 0.5;
    let dangsan = c.line.code == "K2" && platform.is_some_and(|p| p.stop.code == "237");
    let shed = platform.is_some_and(|p| elevated(c, p).is_some());
    let suspended = dangsan || shed || platform.is_some_and(|p| konkuk(c, p));
    let width = |d: f64| right(d) - left(d) + if platform.is_some() { 10.48 } else { 5.48 };
    // At Konkuk, Dangsan and the 1980s sheds the station supplies the side slabs with stair openings.
    let slab = |d: f64| match platform {
        Some(p) if suspended => right(d) - left(d) + 2. * p.edge,
        _ => width(d),
    };
    // The crossheads meet its floor in the middle and the platform slab
    // at either end. Keep the same pier grid across the platform limits.
    let hall = match platform {
        _ if dangsan => 84.,
        _ if shed => LINE_TWO_HALL,
        _ if suspended => HALL_HALF,
        Some(p) if p.stop.name == "성수" => 69.,
        _ => 0.,
    };
    let full = |from: f64, to: f64| {
        b.sweep_with(
            Mat::CEMENT,
            from,
            to,
            &[P(-0.5, -1.56), P(-0.5, -1.18), P(0.5, -1.18), P(0.5, -1.56), P(-0.5, -1.56)],
            0xb7b6af,
            2.,
            2.5,
            Sweep { shift: Some(&centre), stretch: Some(&slab), ..Sweep::default() },
        );
    };
    // Steps down to a ticket hall pass through the slab as well.
    let steps = platform.filter(|_| !suspended).map(|p| (platform_access(c, p), stair_holes(c, p, right(p.d) - left(p.d)))).filter(|(_, holes)| !holes.is_empty());
    if let Some((at, holes)) = &steps {
        let lo = js::min(z, js::max(a, at - 7.));
        let hi = js::max(a, js::min(z, at + 7.));
        let half = slab(*at) / 2.;
        full(a, lo);
        full(hi, z);
        let mut from = -half;
        for &[l, r] in holes.iter().chain([&[half, half]]) {
            if l > from + 0.01 {
                let piece = [P(from, -1.56), P(from, -1.18), P(l, -1.18), P(l, -1.56), P(from, -1.56)];
                b.sweep_with(Mat::CEMENT, lo, hi, &piece, 0xb7b6af, 2., 2.5, Sweep { shift: Some(&centre), ..Sweep::default() });
            }
            from = r;
        }
    } else {
        full(a, z);
    }
    // Swept slabs cast no shadow. Blocks hidden inside it darken the ground below,
    // which otherwise shows the sleepers alone as stripes.
    if platform.is_none() {
        let n = js::ceil((z - a) / 6.);
        let l = (z - a) / n;
        for i in js::range(0., n) {
            let d = a + (i + 0.5) * l;
            if !WEB_LOOK && shade_askew(b, d, l, &centre, &width) {
                continue;
            }
            b.box_(Mat::CEMENT, d, centre(d), -1.37, width(d) - 0.2, 0.3, l + 0.02, 0xb7b6af);
        }
    }
    match platform {
        Some(p) if shed => shed_girders(b, a, z, p, left, right),
        None => east_girders(b, a, z, left, right),
        _ => {}
    }
    // The walls of a ticket hall below carry the deck over it.
    let room = platform.and_then(|p| under_hall_reach(c, p));
    let mid = (a + z) * 0.5;
    let deck = rail_decks(c).iter().find(|p| mid >= p.a && mid < p.z).copied();
    for d in [a, z] {
        if if d == a { deck.map(|p| p.a) != Some(d) } else { deck.map(|p| p.z) != Some(d) } {
            continue;
        }
        // 순환선의 두 끝은 선로의 끝이 아니다.
        if (d <= 0. || d >= c.length) && (WEB_LOOK || !c.closed_circuit()) {
            continue;
        }
        // South of Gangmae the ramp stands between upright walls. Wings for a bank would shut the roads beneath.
        rail_abutment(b, d, centre(d), width(d) + 0.26, gravel && !crate::seoul::map::climbs(c, d));
    }
    let length = deck.map_or(0., |p| p.z - p.a);
    // A short road underpass rests on its two abutments. Keep the entire
    // opening clear, including on adjacent sections of a longer bridge.
    if js::truthy(length) && length < 18. {
        return;
    }
    // Between the platforms of Seongsu and its junction the search for a free place led out from
    // under the deck to the foot of the houses, and elsewhere for the trains back.
    let bay = if crate::material::WEB_LOOK || platform.is_some() { None } else { west_bay(c) };
    let mut sites = pier_sites(c, deck, [a, z], &centre);
    sites.retain(|site| !bay.as_ref().is_some_and(|bay| bay.span[0] <= site.d && site.d <= bay.span[1]));
    sites.extend(bay.map(|WestBay { row, roads, .. }| PierSite { d: row, posts: roads.map(|x| x - centre(row)).to_vec() }));
    for PierSite { d, posts } in sites {
        if d < a || d >= z || deck.is_some_and(|p| d < p.a + 2. || d >= p.z - 2.) || under_truss(c, d) || crate::seoul::map::lead_below(c, d) {
            continue;
        }
        if room.is_some_and(|[u, v]| d > u - 1.2 && d < v + 1.2) {
            continue;
        }
        let x = centre(d);
        let half = width(d) * 0.5 - 0.18;
        // The concrete frame along both sides of Seongsu carries the deck. No pier stands outside
        // of it (19851, 21707).
        let framed = !crate::material::WEB_LOOK && platform.is_some_and(|p| p.stop.name == "성수" && js::abs(d - p.d) < p.half);
        let posts: Vec<f64> = posts.into_iter().filter(|at| !framed || js::abs(*at) + 1.7 < half).collect();
        // A crosshead beside the steps stops short of their openings.
        let reach = if js::truthy(hall) { 8.2 } else { 11. };
        let room = steps.as_ref().filter(|(at, _)| (d - at).abs() < reach).map_or(f64::INFINITY, |(_, holes)| holes[1][0] - 0.1);
        let [left_end, right_end] = if platform.is_none() { head_ends(d, &centre, &width) } else { [-half, half] };
        let lo = js::max(-room, posts.first().map_or(left_end, |at| js::min(left_end, at - 1.7)));
        let hi = js::min(room, posts.last().map_or(right_end, |at| js::max(right_end, at + 1.7)));
        let under_hall = platform.is_some_and(|p| js::truthy(hall) && (d - p.d).abs() < hall);
        let ceiling = if under_hall { if suspended && !shed { HALL_BASE } else { -4.90 } } else { -1.53 };
        // South of Gangmae a wide crosshead spans the two roads of the Seoul Station trains. It lies within
        // the depth of the deck there, above their roofs and wires. An estimate.
        let soffit = if platform.is_none() && hi - lo > width(d) + 1. && crate::seoul::map::climbs(c, d) {
            let (high, deep) = (-0.65, 0.92);
            b.box_(Mat::CEMENT, d, x + (lo + hi) * 0.5, high - deep / 2., hi - lo, deep, 2.2, 0xbdb9b2);
            high - deep
        } else {
            rail_crosshead(b, d, x + (lo + hi) * 0.5, ceiling, hi - lo, 0.92, 2.2, 0xbdb9b2)
        };
        let top = soffit + 0.05;
        if !shed && !posts.is_empty() {
            super::props::placing::pier(b, d, x, &posts, [lo, hi], soffit, platform);
        }
        for at in posts {
            let bottom = js::min(top - 0.52, rail_foot(c, d, x + at, -16., 2.32, 1.92));
            b.box_(Mat::CEMENT, d, x + at, soffit - 0.09, if at == 0. { 5.4 } else { 3.4 }, 0.38, 2.05, 0xb5b3a8);
            if shed {
                b.pole(Mat::COLUMN, d, x + at, (bottom + top) * 0.5, 1.06, top - bottom, 0xb7b3a9);
                hazard_band(b, d, x + at);
            } else if platform.is_none() && c.line.code == "Kb" && matches!(&*c.nearest(d).stop.code, "I201" | "I202") {
                // One round pale column under each head by Wanggil (Commons,
                // Q20823455_Wanggil_Station_Panorama.jpg). Its girth is an estimate.
                b.pole(Mat::COLUMN, d, x + at, (bottom + top) * 0.5, 0.9, top - bottom, 0xc4c5c1);
            } else if platform.is_none() && super::props::placing::round_pier(c, d) {
                b.pole(Mat::COLUMN, d, x + at, (bottom + top) * 0.5, super::props::placing::ROUND, top - bottom, super::props::placing::round_color(c));
            } else {
                b.box_(Mat::COLUMN, d, x + at, (bottom + top) * 0.5, 2.32, top - bottom, 1.92, 0xa6a399);
            }
            if platform.is_some_and(|p| p.stop.name == "성수") {
                super::seongsu::seongsu_bands(b, d, x + at);
            }
        }
    }
}
