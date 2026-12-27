//! `src/seoul/noise-w4.ts`.
use super::noise::NoiseRow;

#[rustfmt::skip]
pub static ROWS: &[NoiseRow] = &[
    // yHWBW80aEOk 261–273 s
    ("K3", "대곡", "화정", 0.525, 0.635, 0., "topMesh"),
    // yHWBW80aEOk 453–459 s, between the two bores (449 s and 463 s)
    ("K3", "화정", "원당", 0.56, 0.615, -1., "plainWall"),
    // yHWBW80aEOk 489–492 s
    ("K3", "화정", "원당", 0.82, 0.85, 0., "topMesh"),
    // yHWBW80aEOk 588–597 s
    ("K3", "원당", "원흥", 0.044, 0.117, 0., "lowSand"),
    // yHWBW80aEOk 600–612 s
    ("K3", "원당", "원흥", 0.117, 0.21, -1., "lowPale"),
    // -9OR7YaHIpM 39–51 s
    ("K3", "삼송", "지축", 0.306, 0.443, 0., "stepped"),
    // -9OR7YaHIpM 63–78 s
    ("K3", "삼송", "지축", 0.5, 0.727, 0., "lowPale"),
    // -9OR7YaHIpM 81–93 s
    ("K3", "삼송", "지축", 0.727, 0.871, 0., "lowPale"),
    // Surisan, from the ends of the platforms (42336, 44218). The first picture looks
    // south along the straight. The second is taken to look north. Lengths are estimates.
    ("K4", "산본", "수리산", 0.72, 0.9, -1., "greyStrip"),
    ("K4", "산본", "수리산", 0.72, 0.9, 1., "greyFold"),
    ("K4", "수리산", "대야미", 0.043, 0.15, -1., "paleBoard"),
    ("K4", "수리산", "대야미", 0.043, 0.15, 1., "greyFold"),
    // w82nya1_t0c 120–135 s, seen from Sangnoksu
    ("K4", "반월", "상록수", 0.195, 0.33, -1., "greenNet"),
    // w82nya1_t0c 21–33 s. The far mouth of the bore is on the map
    ("K4", "반월", "상록수", 0.831, 0.9, 1., "stained"),
    ("K4", "반월", "상록수", 0.831, 0.9, -1., "greenFence"),
    // D0nF5q4J4-s 90–129 s, from the roof of the station to the milky panes
    ("Kb", "검단오류", "왕길", 0.0195, 0.57, -1., "clearPane"),
    // D0nF5q4J4-s 132–159 s
    ("Kb", "검단오류", "왕길", 0.57, 0.946, -1., "skyGlass"),
    // D0nF5q4J4-s 249–255 s, on the walls of the ramp as far as the mouth
    ("Kb", "왕길", "검단사거리", 0.278, 0.372, -1., "wireFence"),
    ("Kb", "왕길", "검단사거리", 0.278, 0.372, 1., "wireCoil"),
    // D0nF5q4J4-s 738 s, on the walls of the ramp. The far end is an estimate.
    ("Kb", "독정", "검암", 0.5535, 0.615, 0., "topMesh"),
    // D0nF5q4J4-s 855–864 s
    ("Kb", "검암", "검바위", 0.224, 0.384, 1., "greyBands"),
    // D0nF5q4J4-s 894–906 s
    ("Kb", "검암", "검바위", 0.73, 0.953, 1., "greyLow"),
    // D0nF5q4J4-s 954–966 s
    ("Kb", "검바위", "아시아드경기장", 0.05, 0.15, 1., "greyLow"),
    // D0nF5q4J4-s 975–993 s
    ("Kb", "검바위", "아시아드경기장", 0.232, 0.417, -1., "grey"),
    // D0nF5q4J4-s 1011–1017 s
    ("Kb", "검바위", "아시아드경기장", 0.631, 0.698, 0., "topMesh"),
    // 9Ea7jFvnkZQ 18–30 s and 36 s, a speeded-up ride without a clock
    ("Kd", "오목천", "어천", 0.25, 0.325, 0., "fold"),
    ("Kd", "오목천", "어천", 0.325, 0.6, 1., "fold"),
    ("Kd", "오목천", "어천", 0.8, 0.9, 1., "fold"),
    // y1SC3C0GhiI 540–552 s
    ("Kh", "삼동", "경기광주", 0.013, 0.0246, -1., "bankMesh"),
    ("Kh", "삼동", "경기광주", 0.013, 0.034, 1., "bankMesh"),
    // y1SC3C0GhiI 546–555 s
    ("Kh", "삼동", "경기광주", 0.0246, 0.042, -1., "bankGlass"),
    // y1SC3C0GhiI 864–867 s
    ("Kh", "경기광주", "초월", 0.128, 0.152, 0., "arch"),
    // y1SC3C0GhiI 1122–1134 s
    ("Kh", "초월", "곤지암", 0.069, 0.108, 0., "bridgeWall"),
    // y1SC3C0GhiI 1137–1149 s
    ("Kh", "초월", "곤지암", 0.108, 0.18, -1., "frost"),
    // y1SC3C0GhiI 1182–1188 s
    ("Kh", "초월", "곤지암", 0.327, 0.367, -1., "frost"),
    // y1SC3C0GhiI 1191–1194 s
    ("Kh", "초월", "곤지암", 0.367, 0.403, 0., "bridgeWall"),
    // y1SC3C0GhiI 1242–1260 s
    // 1207-1213 s: plain concrete wall on the right up to the bore.
    ("Kh", "초월", "곤지암", 0.467, 0.5, 1., "bridgeWall"),
    ("Kh", "초월", "곤지암", 0.65, 0.746, -1., "frost"),
    // y1SC3C0GhiI 1245–1248 s
    ("Kh", "초월", "곤지암", 0.664, 0.692, 1., "glass"),
    // y1SC3C0GhiI 1263–1281 s
    ("Kh", "초월", "곤지암", 0.746, 0.842, -1., "frostLow"),
    // y1SC3C0GhiI 1272–1287 s
    ("Kh", "초월", "곤지암", 0.787, 0.868, 1., "glass"),
    // y1SC3C0GhiI 1284–1296 s
    ("Kh", "초월", "곤지암", 0.842, 0.91, -1., "frost"),
    // y1SC3C0GhiI 1299–1302 s
    ("Kh", "초월", "곤지암", 0.91, 0.9466, -1., "frostLow"),
    ("Kh", "초월", "곤지암", 0.925, 0.9466, 1., "frostLow"),
    // y1SC3C0GhiI 1305–1314 s
    ("Kh", "초월", "곤지암", 0.9466, 0.986, 0., "loopWall"),
    // y1SC3C0GhiI 1389–1407 s and 1389–1422 s
    ("Kh", "곤지암", "신둔도예촌", 0.0102, 0.038, -1., "loopWall"),
    ("Kh", "곤지암", "신둔도예촌", 0.0102, 0.06, 1., "loopWall"),
    // y1SC3C0GhiI 1449–1455 s
    ("Kh", "곤지암", "신둔도예촌", 0.173, 0.195, -1., "frost"),
    // 1459-1466 s: green net on both sides from the end of the bridge to the bore.
    ("Kh", "곤지암", "신둔도예촌", 0.2025, 0.2285, 0., "sheerNet"),
    // y1SC3C0GhiI 2256–2262 s
    ("Kh", "이천", "부발", 0.765, 0.828, -1., "slate"),
    // y1SC3C0GhiI 2265–2271 s
    ("Kh", "이천", "부발", 0.828, 0.879, -1., "slateGlass"),
    // y1SC3C0GhiI 2268–2274 s
    ("Kh", "이천", "부발", 0.845, 0.888, 1., "slateGlass"),
    // y1SC3C0GhiI 2274–2301 s, 2376–2397 s
    // 사진(682)에서는 속이 비치지 않는 짙은 녹색 판이고, 승강장 끝에서 바로 보인다.
    ("Kh", "이천", "부발", 0.88, 0.956, -1., "greenBoard"),
    ("Kh", "이천", "부발", 0.888, 0.956, 1., "greenBoard"),
    ("Kh", "부발", "세종대왕릉", 0., 0.072, 0., "greenBoard"),
    // y1SC3C0GhiI 2793–2805 s
    ("Kh", "세종대왕릉", "여주", 0.092, 0.149, 1., "glass"),
    // te6Zs1Dt26g 2496–2523 s
    ("Kg", "광교중앙", "광교", 0.664, 0.917, -1., "stoneRib"),
    // te6Zs1Dt26g 2496–2505 s
    ("Kg", "광교중앙", "광교", 0.664, 0.758, 1., "concrete"),
    // te6Zs1Dt26g 2508–2517 s
    ("Kg", "광교중앙", "광교", 0.758, 0.875, 1., "cutTiers"),
    // RPyeaOIIqRE 78–91 s
    ("Kk", "기흥", "강남대", 0.775, 0.952, 1., "parapetMesh"),
    // RPyeaOIIqRE 141–165 s
    ("Kk", "강남대", "지석", 0.06, 0.46, 1., "parapetMesh"),
    // RPyeaOIIqRE 141–165 s, Jt-wJk5vgaQ 1666–1692 s
    ("Kk", "강남대", "지석", 0.05, 0.46, -1., "picketFence"),
    // RPyeaOIIqRE 186–195 s
    ("Kk", "강남대", "지석", 0.8, 0.96, 1., "parapetClear"),
    // RPyeaOIIqRE 246–249 s
    ("Kk", "지석", "어정", 0.01, 0.08, 1., "parapetClear"),
    // RPyeaOIIqRE 255 s, Jt-wJk5vgaQ 1575–1581 s
    ("Kk", "지석", "어정", 0.08, 0.17, 1., "parapetPale"),
    // RPyeaOIIqRE 261–267 s, Jt-wJk5vgaQ 1566–1572 s
    ("Kk", "지석", "어정", 0.17, 0.33, 1., "foldedPale"),
    // RPyeaOIIqRE 270–288 s
    ("Kk", "지석", "어정", 0.33, 0.7, 1., "parapetClear"),
    // RPyeaOIIqRE 393–417 s, Jt-wJk5vgaQ 1410–1434 s
    ("Kk", "어정", "동백", 0.58, 0.98, -1., "parapetClear"),
    // Jt-wJk5vgaQ 1260–1299 s
    ("Kk", "초당", "동백", 0.055, 0.41, 1., "foldedClear"),
    // Jt-wJk5vgaQ 1299–1314 s, RPyeaOIIqRE 513–522 s
    ("Kk", "초당", "동백", 0.41, 0.57, 1., "parapetClear"),
    // Jt-wJk5vgaQ 1317–1356 s
    ("Kk", "초당", "동백", 0.57, 0.939, 1., "foldedClear"),
    // RPyeaOIIqRE 618–648 s, Jt-wJk5vgaQ 1167–1185 s
    ("Kk", "초당", "삼가", 0.01, 0.32, -1., "parapetClear"),
    // Jt-wJk5vgaQ 1149–1164 s
    ("Kk", "초당", "삼가", 0.32, 0.43, -1., "slopeFence"),
    // RPyeaOIIqRE 657–678 s
    ("Kk", "초당", "삼가", 0.21, 0.4, 1., "parapetMesh"),
    // RPyeaOIIqRE 852–864 s
    ("Kk", "삼가", "시청·용인대", 0.85, 0.97, -1., "parapetClear"),
    // Jt-wJk5vgaQ 689–697 s, RPyeaOIIqRE 1133–1142 s
    ("Kk", "용인중앙시장", "김량장", 0.21, 0.42, 1., "parapetClear"),
    // RPyeaOIIqRE 1462–1470 s, Jt-wJk5vgaQ 342–346 s
    ("Kk", "보평", "둔전", 0.39, 0.54, 1., "foldedClear"),
    // RPyeaOIIqRE 1476–1494 s, Jt-wJk5vgaQ 312–339 s
    ("Kk", "보평", "둔전", 0.62, 0.95, 1., "parapetClear"),
    // Jt-wJk5vgaQ 144–159 s, RPyeaOIIqRE 1640–1660 s
    ("Kk", "전대·에버랜드", "둔전", 0.186, 0.298, -1., "parapetRib"),
    // Jt-wJk5vgaQ 195–204 s, RPyeaOIIqRE 1599–1608 s
    ("Kk", "전대·에버랜드", "둔전", 0.552, 0.614, 1., "fieldFence"),
    // 고가 뒤(0.4부터) 북서쪽에 벽이 있는 것은 항공 사진(992)과 운전실 기록
    // (gpNHWPGDwVA 3:45, 7:05~7:35, docs/photo-audit/k12-central-runs.md)으로 확인,
    // 꼴과 끝, 높이, 색은 추정. 덩굴 비탈은 사진에서 나무만 보인다. The Gwangmyeong
    // shuttle uses other tracks here.
    ("K1", "신도림", "영등포", 0.4, 0.455, -1., "bluePale"),
    // The same view (992), short of the bridge: a wall with a pale coping before the poplars of
    // the flats on the south-east, and one along the lane of Mullae-dong on the north-west, which
    // stands some 7 m farther out than here. Ends (within 60 m) and heights are estimates.
    ("K1", "신도림", "영등포", 0.12, 0.195, 1., "copedWall"),
    ("K1", "신도림", "영등포", 0.12, 0.28, -1., "copedWall"),
    ("K1", "신도림", "영등포", 0.455, 0.77, -1., "copedWall"),
    ("K1", "신도림", "영등포", 0.78, 0.905, -1., "ivyBank"),
    ("K1", "영등포", "신길", 0.145, 0.2, -1., "lowFence"),
    ("K1", "영등포", "신길", 0.32, 0.8, -1., "fenceRail"),
    // Brown boards by the houses, then pale ones with a green head (19547). The ends are estimates.
    ("K1", "신길", "대방", 0.34, 0.8, -1., "brownRibs"),
    ("K1", "신길", "대방", 0.81, 0.95, -1., "paleHead"),
    ("K1S", "신도림", "영등포", 0.4, 0.455, -1., "bluePale"),
    ("K1S", "신도림", "영등포", 0.12, 0.195, 1., "copedWall"),
    ("K1S", "신도림", "영등포", 0.12, 0.28, -1., "copedWall"),
    ("K1S", "신도림", "영등포", 0.455, 0.77, -1., "copedWall"),
    ("K1S", "신도림", "영등포", 0.78, 0.905, -1., "ivyBank"),
    ("K1S", "영등포", "신길", 0.145, 0.2, -1., "lowFence"),
    ("K1S", "영등포", "신길", 0.32, 0.8, -1., "fenceRail"),
    ("K1S", "신길", "대방", 0.34, 0.8, -1., "brownRibs"),
    ("K1S", "신길", "대방", 0.81, 0.95, -1., "paleHead"),
    ("K1D", "신도림", "영등포", 0.4, 0.455, -1., "bluePale"),
    ("K1D", "신도림", "영등포", 0.12, 0.195, 1., "copedWall"),
    ("K1D", "신도림", "영등포", 0.12, 0.28, -1., "copedWall"),
    ("K1D", "신도림", "영등포", 0.455, 0.77, -1., "copedWall"),
    ("K1D", "신도림", "영등포", 0.78, 0.905, -1., "ivyBank"),
    ("K1D", "영등포", "신길", 0.145, 0.2, -1., "lowFence"),
    ("K1D", "영등포", "신길", 0.32, 0.8, -1., "fenceRail"),
    ("K1D", "신길", "대방", 0.34, 0.8, -1., "brownRibs"),
    ("K1D", "신길", "대방", 0.81, 0.95, -1., "paleHead"),
];
