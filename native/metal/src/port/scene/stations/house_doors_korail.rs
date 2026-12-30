//! The doors of the stations on the lines of Korail and the airport railway.
//!
//! The map has no exits at these stations, so one was made up for each. Trains
//! stop in the open there, and people walk in through a door of the station
//! building or under the viaduct, not through a glass canopy on the pavement.
//! No canopy is built, and the way in lies before that door.
use crate::material::WEB_LOOK;
use crate::scene::subway_entrances::Entrance;

/// Entrance, then x, z and the way in. The front edge lies about 2.6 m before the
/// door or its lowest step, worked out from the plan of each building. Behind
/// each stand the photographs that show the way in. Where a station has one on
/// both sides, one of them was picked.
const DOORS: [(&str, [f64; 3]); 49] = [
    ("+송내", [-19860.86, 8676.99, -0.0822]), // 28823, 28856
    ("+곡산", [-15610.68, -8844.93, 2.0054]), // 19107, 52884
    ("+국수", [37270.16, 5569.81, -2.8719]), // 19121, 31776
    ("+금릉", [-18766.93, -20588.84, -1.1327]), // 32943, 20264
    ("+능곡", [-13852.01, -5920.94, -0.7967]), // 41493, 31374
    ("+수색", [-7300.85, -1709.00, -0.7052]), // 32057, 19028
    ("+도농", [16230.22, -4716.02, -2.6379]), // 19511
    ("+야당", [-19154.46, -16343.35, 1.3405]), // 25601, 25602
    ("+양수", [31016.54, 2255.89, 2.6068]), // 26613, 31783
    ("+용산", [-1119.97, 4103.40, -2.4012]), // 20062, 20063
    ("+운길산", [29330.12, 1257.90, 2.6310]), // 19113, 31786
    ("+운천", [-18389.91, -34852.58, -0.7651]), // 34831, 36947
    ("+탄현", [-19148.89, -14213.98, -1.5739]), // 32951, 20631
    ("+파주", [-16362.31, -27662.93, -1.3524]), // 25041, 46371
    ("+풍산", [-16973.22, -11777.88, 2.0087]), // 27758, 46861
    ("+행신", [-12701.13, -5161.25, 0.0160]), // 19026, 32053
    ("+강매", [-11722.32, -5215.19, 0.0753]), // 19027
    ("+금촌", [-17984.95, -22187.48, -2.6428]), // 19022, 32938
    ("+도라산", [-23686.55, -36923.67, -0.6961]), // 24494, 25740
    ("+도심", [21631.69, -1501.18, 2.7986]), // 19032, 31793
    ("+망우", [10254.94, -3719.18, -2.6818]), // 19824, 31443
    ("+문산", [-16857.62, -32045.33, 1.5372]), // 34827
    ("+백마", [-16258.34, -10229.20, 2.0078]), // 52883
    ("+신원", [34845.70, 4433.40, 2.1410]), // 28684, 31779
    ("+아신", [41122.45, 5806.27, 2.8339]), // 19395, 31774
    ("+양정", [19115.62, -4212.42, 2.0378]), // 20265, 31722
    ("+양평 Kc", [45369.25, 8130.09, 2.1170]), // 31763
    ("+오빈", [43828.67, 6678.02, 2.8423]), // 20257, 31769
    ("+원덕", [50254.63, 10818.06, 2.9491]), // 31760
    ("+월롱", [-16439.88, -25567.28, 1.2623]), // 25243, 32934
    ("+임진강", [-20193.51, -35794.58, -0.0650]), // 19092, 31411
    ("+지평", [57615.51, 9900.70, -2.2331]), // 19036, 37911
    ("+팔당", [23544.04, 2181.56, 2.5153]), // 31789
    ("+한국항공대", [-9676.72, -4146.35, -0.8260]), // 30986, 34664
    ("+굴봉산", [51199.65, -29500.46, -2.8734]), // 31631, 53962
    ("+금곡", [20284.35, -7901.98, -2.9316]), // 31520
    ("+상천", [42092.29, -22688.62, 0.6922]), // 31513
    ("+천마산", [27194.33, -10340.19, -0.6845]), // 32187
    ("+청평", [39640.62, -18849.95, 0.5409]), // 31515
    ("+춘천", [65359.05, -35362.19, -2.0127]), // 23746, 27075
    ("+가평", [47130.23, -27543.80, -2.4753]), // 23948
    ("+갈매", [12095.38, -7537.75, -1.8868]), // 19047
    ("+강촌", [57998.58, -26651.19, 0.0416]), // 52880
    ("+김유정", [65111.75, -27974.91, -2.3777]), // 18955
    ("+대성리", [35454.36, -13101.69, 1.3760]), // 25265, 31517
    ("+마석", [29515.94, -9567.55, 3.0721]), // 19397, 32668
    ("+퇴계원", [14643.44, -9101.03, -2.7753]), // 19048
    ("+평내호평", [23559.84, -9720.25, 0.0573]), // 27067, 32904
    ("+청라국제도시", [-31224.36, 1237.78, -2.8986]), // 27300, 40836
];
/// 지붕 모형은 그대로 두고 자리만 옮기는 출구. 평택지제 2번은 지도의 자리가 측선에 붙어 선로 위로 치이고, 앱의
/// 서쪽 벽보다도 안쪽이다. 벽의 바깥 면에서 동쪽으로 들어가게 둔다(서쪽의 땅 높이 출입구 52903). 앞뒤 자리는 추정이다.
const MOVED: [(&str, [f64; 3]); 1] = [("3406450399", [8089.00, 60727.29, 1.6597])];
/// No deeper than the doorway, so that it stays off the tracks behind.
const DEPTH: f64 = 4.;

fn door(e: &Entrance) -> Option<[f64; 3]> {
    DOORS.iter().find(|(node, _)| !WEB_LOOK && *node == e.node).map(|(_, at)| *at)
}
/// Whether an entrance is a door of the station building.
pub fn own(e: &Entrance) -> bool {
    door(e).is_some()
}
pub fn settle(all: &mut [Entrance<'static>]) {
    for e in all.iter_mut() {
        if let Some([x, z, yaw]) = door(e) {
            (e.x, e.z, e.yaw, e.length) = (x, z, yaw, DEPTH);
        }
        if let Some((_, [x, z, yaw])) = MOVED.iter().find(|(node, _)| !WEB_LOOK && *node == e.node) {
            (e.x, e.z, e.yaw) = (*x, *z, *yaw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn every_door_is_one_entrance() {
        for (node, [x, z, _]) in DOORS.iter().filter(|_| !WEB_LOOK) {
            let mine: Vec<_> = entrances().filter(|e| e.node == *node).collect();
            assert!(mine.len() == 1 && (mine[0].x, mine[0].z) == (*x, *z), "{node}");
            assert!(own(mine[0]) && mine[0].above, "{node}");
        }
    }
    /// 옮긴 출구는 하나씩이고 제 모형을 그대로 쓴다.
    #[test]
    fn every_moved_exit_keeps_its_model() {
        for (node, [x, z, yaw]) in MOVED.iter().filter(|_| !WEB_LOOK) {
            let mine: Vec<_> = entrances().filter(|e| e.node == *node).collect();
            assert!(mine.len() == 1 && (mine[0].x, mine[0].z, mine[0].yaw) == (*x, *z, *yaw), "{node}");
            assert!(!own(mine[0]) && mine[0].above, "{node}");
        }
    }
}
