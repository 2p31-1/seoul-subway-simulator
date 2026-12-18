//! src/seoul/network.ts (only the part the displays need so far)

const EXPRESS: [&str; 16] = [
    "김포공항", "마곡나루", "가양", "염창", "당산", "여의도", "노량진", "동작", "고속터미널", "신논현", "선정릉", "봉은사",
    "종합운동장", "석촌", "올림픽공원", "중앙보훈병원",
];
/// Line 9 express trains pass the other stations.
pub fn boardable(key: &str, name: &str) -> bool {
    key != "K9X" || EXPRESS.contains(&name)
}
