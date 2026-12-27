# 공항권·인천·9호선 역별 실사 대조 — R5-B9

[역 목록](../../native/assets/data/seoul.json) 기준 **118행 모두 사진 출처가 있다.** 환승역은 노선별로, K9X는 [급행 정차 규칙](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/network.ts#L59)에 따라 K9 행에 병기한다. 날짜는 Wikimedia Commons 파일 설명의 촬영일이며 Kp 105만 방문기 기준이다. 사진 수는 승강장 검증률이 아니다.

**2026-12-16 추가 확인 94행**: K9 일반 903~938(36), Ka I107~109·I112~139(31), Kb I203~206·I209~225(21), Ke A01~A04·A042(5), Kp 105(1). 각 행의 실사와 두 설치본 정차 화면을 직접 보았다. I114·I115는 출구, I205는 대합실만 있어 승강장과 같은 구역을 비교할 수 없었다. 벽판·문 정면 등 근접 사진으로 단면이나 선로 수를 판정하지 않았다. 과거 사진에 안전문이 안 보여도 철거 근거로 쓰지 않는다.

- **추가분:** `~/Applications/SeoulMetal.app` 실행 파일(SHA-256 앞 12자 `fbc4626c6dd2`)의 `platform`과 `~/Applications/SeoulSubway.app/Contents/Resources/game`의 웹 번들 `game-CBkGt_KN.js`를 사용했다. 웹은 로컬 Chrome에서 게임 객체를 캡처 탭에만 노출하고 `drone` 카메라를 승강장 쪽에 고정했다. 역 중심 기준 전후 −8 m에서 −1 m를 향해 촬영(측면 거리 3.42 → 3.03 m, 높이 2.73 → 2.54 m). 정방향 요청, 웹 938·I139만 역방향 출발. 실사와 촬영 위치가 달라 화면 밖 구조는 누락으로 단정하지 않는다.
- **기존 24행:** Kp 104는 같은 날 실사와 두 설치본을 다시 확인해 외관 기록을 승강장으로 정정했다. 나머지 23행의 렌더 기록은 `2422d8c` 당시 Metal 캡처와 웹 생성 코드 기준이다. ‘공통 지붕’은 [openStation.ts](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/openStation.ts#L175)의 승강장별 낮은 절판 지붕과 난간 분기다. 이후 전용 구조가 생긴 역은 최신 화면으로 재확인해야 한다.

```sh
~/Applications/SeoulMetal.app/Contents/MacOS/seoul-metal --route Ke --station A10 --view platform --hide-hud --capture "$TMPDIR/Ke-A10.png"
```

표의 계통·역번호로 바꾸면 된다(K9X는 `--station 김포공항`). 기존 외관 비교는 `--view drone`도 사용했다.

[인천 25역 후속 대조](incheon-supplement.md)에서 I114·I115·I205와 벽판 위주였던 역 등의 승강장 사진을 두 설치본 화면과 비교했다. 아래 표의 출구·대합실·벽판 한정 설명은 보강 전 사진의 범위다.

## 다음 수정 순서

1. **승강장 단면:** 마곡나루·가양·동작의 두 문열 사이 통로와 중앙 대기 공간을 Metal에서 우선 확인한다. 웹은 [가양 전용](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/gayang.ts)과 [나머지 9호선](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/nine-station.ts)을 구분한다. 공항철도 마곡나루의 벽면 승강장과 9호선 사진을 섞지 않는다.
2. **지붕·천장:** 자기부상 101의 실내 공간, 102·103·106의 외피와 104·105의 채광창, 인천2호선 I201·I202의 덮개 범위를 맞춘다. Metal A11은 전용 구조 적용 여부부터 재촬영한다. 지하는 931~938 사각등과 검단 연장 3역의 천장 차이를 분리한다.
3. **벽·문·안내:** 인천2호선 I215·I216·I218·I221의 주황 문틀과 벽판을 분리한다. 이후 인천1호선 원기둥·벽 패널과 9호선 계단 앞 유도선·환승판을 역별로 확인한다. I114·I115·I205는 출구·대합실 대신 보강 자료의 승강장 사진을 기준으로 삼는다.

## 공항철도 Ke

| 번호 | 역 | 사진·시점과 확인 구조 | 웹 / Metal → 수정 대상 |
|---|---|---|---|
| A01 | 서울역 | [2026-05-29](https://commons.wikimedia.org/wiki/File:20260529_공항철도_서울역_종착역_승강장.jpg) 종착면 금속 천장·짧은 횡등과 1·4호선 환승판 | 웹·Metal 출발 시점의 기둥과 문열. 종착면 환승 방향과 등 배치 별도 확인 |
| A02 | 공덕 | [2013-07-19](https://commons.wikimedia.org/wiki/File:Q54272_Gongdeok_A05.JPG) 굵은 흰 원주, 어두운 바닥에 문별 노란 점자판 | 웹·Metal 모두 각진 단면과 밝은 바닥. 원주·바닥 명도와 점자판 분리 검토 |
| A03 | 홍대입구 | [2026-08-29](https://commons.wikimedia.org/wiki/File:20260829_인천국제공항철도_홍대입구역_승강장.jpg) 2호선 방향판, 문 위 연속등·은색 패널과 짐 놓을 여유 공간 | 웹 각진 벽체 / Metal 띠 각기둥. 문 위 조명과 환승 동선부터 확인 |
| A04 | 디지털미디어시티 | [2022-07-01](https://commons.wikimedia.org/wiki/File:Digital_Media_City_Station_20220701_011.jpg) 은색 문 상단 역명·주황 주의문과 문 앞 점자판 | 웹 검은 판 / Metal 청색 띠. 금속 패널과 주의문 구분, 전체 단면 미판정 |
| A042 | 마곡나루 | [2026-07-30](https://commons.wikimedia.org/wiki/File:20260730_인천공항철도_마곡나루역_승강장.jpg) 밝은 벽 앞 분리형 벤치, 바닥 격자와 사각등 | 웹 밝은 벽과 선등 / Metal 청색 벽띠·종등. 바닥 격자와 벤치·사각등 보강 |
| A05 | 김포공항 | [2026-06-18](https://commons.wikimedia.org/wiki/File:20260618_인천국제공항철도_김포공항역_승강장.jpg) · 902와 함께 비교 | 웹은 [층별 공유](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/network.ts#L237), Metal은 청색 띠 벽과 한쪽 문열만 보임. 902 참조 |
| A06 | 계양 | [2025-07-02](https://commons.wikimedia.org/wiki/File:20250702_공항철도_계양역_승강장_2.jpg) 창 아래 벤치, 굵은 흰 기둥과 유리 난간 | 웹 공통 지붕 / Metal 외측이 청색 차폐판. 창틀·벤치 열과 난간을 분리 |
| A07 | 검암 | [2025-07-03](https://commons.wikimedia.org/wiki/File:20250703_검암역_승강장.jpg) 2·4번 쪽 문열 사이 중앙 기둥, 양쪽 아치 트러스 | 웹 공통 지붕 / Metal 넓은 평천장 아래 반대편이 열림. 두 문열과 곡면 지붕을 함께 복원 |
| A071 | 청라국제도시 | [2014-06-27](https://commons.wikimedia.org/wiki/File:청라국제도시역_승강장.jpg) 양측 높은 유리벽, 중앙 계단, 노출 철골 | 웹 섬식 단면·공통 지붕 / Metal 기둥 너머 바깥이 바로 보임. 유리 상부 패널과 보강재 우선 |
| A072 | 영종 | [2016-03-28](https://commons.wikimedia.org/wiki/File:Yeongjong_Station_%282%29.JPG) 계단 옆 유리 문열과 그 위 가로보 | 웹 `SPRRPS` 단면 / Metal 열차 반대쪽 넓은 빈 바닥. 계단과 문열 연결 확인 필요, 사진 한 장으로 전 선로 수는 판정 보류 |
| A08 | 운서 | [2026-08-07](https://commons.wikimedia.org/wiki/File:Unseo_station_platform_2026.jpg) 아치 리브·길게 난 채광대, 창가 대기 공간 | 웹 공통 지붕 / Metal 직선 차양과 불투명 청색 벽. 곡률·투광부·유리 대기실 구분 |
| A09 | 공항화물청사 | [2021-11-03](https://commons.wikimedia.org/wiki/File:AREX-Incheon_International_Airport_Cargo_Terminal_Stn-Platform_No_2-2.jpg) 밝은 평천장에 검은 직사각 환기구, 벽 따라 긴 벤치열 | 웹 A10·11 전용 분기 밖 / Metal 어두운 보와 청색 띠 기둥·벽. 환기구와 벽면 좌석 배치부터 구분 |
| A10 | 인천공항1터미널 | [2024-03-17](https://commons.wikimedia.org/wiki/File:202403_AREX_Local_Platform_1%2C2_of_Incheon_International_Airport_Terminal_1_Station.jpg) 일반열차 1·2번, 원기둥·격자 천장·매달린 안내판, 유광 바닥 | 웹 [전용 천장](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/airport-stations.ts#L43) / Metal [전용 역](../../native/metal/src/scenery/airport_t1.rs) 모두 격자·원기둥 반영. Metal 바닥 반사와 기둥 부착 안내물 보강, 사진으로 채광정 개수 확정 불가 |
| A11 | 인천공항2터미널 | [2018-08-04](https://commons.wikimedia.org/wiki/File:Q31178924_ICN_Terminal_2_02.jpg) 밝은 격자 천장과 짧은 횡등, 흰 원기둥·검은 매달린 안내판 | 웹은 T2 횡등과 원기둥 구현 / 당시 Metal은 어두운 천장·종방향 긴 등과 청색 띠 각기둥. 이후 [T2 전용 단면](../../native/metal/src/scenery/airport_t2.rs) 추가 |

## 자기부상 Kp

웹 [전 구간 고가 처리](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/rail-ground.ts#L183)와 Metal [가이드웨이](../../native/metal/src/scenery/maglev.rs)는 역 외피와 별개다. `platform`에서 보인 회색 문틀·노란 기둥띠만으로 역사를 재현했다고 볼 수 없다.

| 번호 | 역 | 사진·시점과 확인 구조 | 웹 / Metal → 수정 대상 |
|---|---|---|---|
| 101 | 인천공항1터미널 | [2016-02-03](https://commons.wikimedia.org/wiki/File:Incheon_Airport_Maglev_Station_Platform.jpg) 개찰구에서 본 양측 유리벽과 흰 곡선 부재, 높은 공항 내부 천장 | 웹 공통 지붕 / Metal 바깥 하늘과 낮은 차폐판, 드론에서 분리된 두 차양. A10과 별개로 실내 공간부터 복원. 선로 배치는 사진만으로 확정 불가 |
| 102 | 장기주차장 | [2016-02-03](https://commons.wikimedia.org/wiki/File:Long_Term_Parking_Station.jpg) 진입 고가와 상층 아치·유리창, 아래층에서 이어지는 보행교 | 웹 공통 지붕 / Metal 드론에서 평행 차양만 돌출. 아치와 하부 연결 통로 추가, 내부 미판정 |
| 103 | 합동청사 | [2016-02-03](https://commons.wikimedia.org/wiki/File:Administration_Complex_Station.jpg) 측면, 둥근 모서리의 흰 외피·띠창과 길게 내려가는 계단 | 웹 공통 지붕 / Metal 드론에서 개방형 차양·교각. 상자형 역사와 계단실 필요 |
| 104 | 파라다이스시티 | [2019-04-25](https://commons.wikimedia.org/wiki/File:StationParadiseCity.jpg) **승강장 내부**. 파란 역명판, 노란 받침의 검은 지주와 원형등, 문 위 가로보·격자 천창 | 웹 계단 옆 평차양·노란 문 상부 / Metal 문 위 하늘·회색 각기둥. 보와 천창, 지주·표지 배색부터 조정. 외피·접근 통로는 이 사진에 없음 |
| 105 | 워터파크 | [2016-12-18 천장](https://t1.daumcdn.net/cfile/tistory/99E256395A40A8DC14) · [방문기](https://platfrom.tistory.com/entry/워터파크역인천) 큰 격자 천창, 원형등이 붙은 검은 지주와 출구판 | 웹 낮은 차양·하늘 / Metal 평차양·바깥 녹지. 천창·가로보·지주부터 확인, 외관 전체는 미판정 |
| 106 | 용유 | [2016-02-03](https://commons.wikimedia.org/wiki/File:Yongyu_Maglev_Station.jpg) 얕은 곡면 지붕, 흰 측판과 푸른 창, 바깥 계단 | 웹 공통 지붕 / Metal 드론에서 열린 선로와 차양. 종점 외피 및 도로 쪽 계단 복원 |

## 인천2호선 Kb

**벽판** 15행은 벽에 붙인 검은 역명판 근접 사진만 대조했다. 설치 웹은 문 위 가로판, Metal은 매달린 검은 판이 주로 보여 사진의 벽판을 대신하지 못한다. 양쪽 모두 카메라를 반대쪽 벽으로 돌려 아래 요소를 검사한 뒤 누락분만 추가한다. 옛 부역명과 인접역 이름은 사진 시점의 기록이지 현행 표기 지시가 아니다.

| 번호 | 역 | 사진·시점과 확인 구조 | 웹 / Metal → 수정 대상 |
|---|---|---|---|
| I201 | 검단오류 | [2016-08-08](https://commons.wikimedia.org/wiki/File:Q20823454_Geomdan_Oryu_A02.jpg) 휜 천장과 사각 채광창, 주황 문틀 | 웹 공통 지붕 / Metal 낮은 평차양·회색 문틀. 채광창 있는 덮개 필요 |
| I202 | 왕길 | [2016-08-08](https://commons.wikimedia.org/wiki/File:Q20823455_Wangil_A02.jpg) 아치형 채광 지붕과 유리 끝벽, 계단 난간 | 웹 공통 지붕 / Metal 외기 노출·청색 차폐판. 끝벽과 지붕 연결 |
| I203 | 검단사거리 | [2016-08-08](https://commons.wikimedia.org/wiki/File:Q20823457_Geomdan_Sageori_A01.jpg) 벽판·부역명 | 주황 외곽, 상단 번호와 하단 왕길 방향 화살표 확인 |
| I204 | 마전 | [2016-08-08](https://commons.wikimedia.org/wiki/File:Q20823458_Majeon_A01.jpg) 벽판 | 자간 넓은 한글과 좌우 인접역 칸의 폭 확인 |
| I205 | 완정 | [2016-07-31](https://commons.wikimedia.org/wiki/File:Q20823459_Wanjeong_Station.jpg) 대합실 개찰구와 흰 원주, 노란 유도선 | 두 화면은 승강장만 보임. 개찰층 동선 별도 조사, 승강장 기둥 변경 근거 아님 |
| I206 | 독정 | [2016-08-08](https://commons.wikimedia.org/wiki/File:Q20823460_Dokjeong_A01.jpg) 벽판 | 하단 완정 방향 겹화살표와 검암 쪽 회색 글자 대비 확인 |
| I207 | 검암 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q54257_Geomam_B02.jpg) 주황 세로틀, 문 위 은색 패널·노출 보 | 웹 공통 지붕 / Metal 회색 문틀 위 하늘이 드러남. 문 상부 마감과 보 연결 점검 |
| I208 | 검바위 | [2016-08-08](https://commons.wikimedia.org/wiki/File:Q20823461_Geombawi_A02.jpg) 높은 가로보, 유리 외벽과 주황 문틀 | 웹 공통 지붕 / Metal 드론에서 두 차양 사이 개방. 전폭 지붕과 측창 검토 |
| I209 | 아시아드경기장 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823463_Asiad_Stadium_A01.jpg) 벽판 | 공촌사거리 병기와 긴 영문 줄 간격 확인 |
| I210 | 서해구청 | [2026-07-02](https://commons.wikimedia.org/wiki/File:20260702_서해구청역_승강장.jpg) 서로 다른 두 화면, 좁은 통로에 바닥 안내 | 웹은 회색 문틀과 선등 / Metal 기둥 앞 유도선. 주황 문틀·바닥 안내·쌍화면 순으로 조정 |
| I211 | 가정 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823465_Gajeong_A01.jpg) 벽판 | 루원시티 병기와 옛 서구청 방향 표기 분리 |
| I212 | 가정중앙시장 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823466_Gajeong_Market_A01.jpg) 벽판 | 긴 영문과 오른쪽 소방설비 간격 점검 |
| I213 | 석남 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823467_Seoknam_A01.jpg) 벽판 | 거북시장 병기, 아래 가정중앙시장·서부여성회관 장문 폭 확인 |
| I214 | 서부여성회관 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823468_West_Women%27s_Community_Center_A01.jpg) 벽판 | 영문 한 줄과 번호가 주황 테두리에 겹치지 않도록 검사 |
| I215 | 인천가좌 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823470_Incheon_Gajwa_A02.jpg) 검단오류 방면 주황 세로틀·가로띠, 흰 상부 | 웹 어두운 세로틀 / Metal 흰 틀. 가로띠 외에 세로틀도 칠하고 문 위 연속등 확인 |
| I216 | 가재울 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823471_Gajaeul_A02.jpg) 검단오류 방면 평활 벽과 바닥의 평행 황색선 | 웹 좁은 통로 / Metal 기둥 사이 넓은 바닥. 두 선 간격과 주황 문틀 우선 |
| I217 | 주안국가산단 | [2016-08-08](https://commons.wikimedia.org/wiki/File:Q20823472_Juan_National_Industrial_Complex_A01.jpg) 벽판 | 인천J밸리 병기, 운연 방면 왼쪽 주안 강조 확인 |
| I218 | 주안 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q497944_Juan_A02.jpg) 검단오류 방면 벽 끊김, 직각 유도선과 1호선 방향판 | 웹 문 위 역명 / Metal 매달린 역명. 환승판과 개구로 꺾이는 선을 별도 구성 |
| I219 | 시민공원 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823473_Citizen%27s_park_A01.jpg) 벽판과 아래 붉은 설비함 | 문화창작지대 병기, 금속 패널과 설비함 자리 확인 |
| I220 | 석바위시장 | [2016-08-09](https://commons.wikimedia.org/wiki/File:Q20823474_Seokbawi_Market_A01.jpg) 벽판 | 밝은 벽 패널 줄눈과 주황 외곽 정렬 확인 |
| I221 | 인천시청 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q491008_Incheon_city_hall_A04.jpg) 운연 방면 주황 문틀·은색 상부와 1호선 방향판 | 웹 문 위 검은 역명 / Metal 밝은 문틀·띠벽. 환승 안내와 문 상부 구분, I124와 별개 |
| I222 | 석천사거리 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823475_Seokcheon_Sageori_A01.jpg) 벽판 | 우측 금속 양개함과 판 상단 간격 확인 |
| I223 | 모래내시장 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823477_Moraenae_Market_A01.jpg) 벽판 | 회색 석재 무늬와 아래 설비 패널 확인 |
| I224 | 만수 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823478_Mansu_A01.jpg) 벽판 | 오른쪽 전화 표시, 왼쪽 아래 붉은 함과 여백 확인 |
| I225 | 남동구청 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823479_Namdong-gu_Office_A01.jpg) 벽판 | 전화 표시와 인천대공원 방향 화살표, 아래 설비함 위치 확인 |
| I226 | 인천대공원 | [2016-08-09](https://commons.wikimedia.org/wiki/File:Q20823480_Incheon_grand_park_station_platform.jpg) 닫힌 평천장·문 위 채광띠, 유리 난간 하행 계단 | 웹 공통 지붕 / Metal 문 위가 하늘로 열림. 연속 천장과 채광띠 구분 |
| I227 | 운연 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q20823481_Unyeon_A03.jpg) 주황 문틀과 은색 상부, 좁은 통로·좌석 | 웹 세부 미판정 / Metal 벤치는 있으나 회색 문틀, 주황색이 벽과 기둥 위주. 문틀 배색 수정 |

## 인천1호선 Ka

| 번호 | 역 | 사진·시점과 확인 구조 | 웹 / Metal → 수정 대상 |
|---|---|---|---|
| I107 | 검단호수공원 | [2025-07-02](https://commons.wikimedia.org/wiki/File:20250702_검단호수공원역_승강장.jpg) 천장을 가로지르는 보·사각등, 벽 벤치와 직각 점자선 | 웹 기둥과 선등 / Metal 띠벽·종등. 개방 폭과 보, 바닥의 짙은 사각 패턴 복원 |
| I108 | 신검단중앙 | [2025-07-02](https://commons.wikimedia.org/wiki/File:20250702_신검단중앙역_승강장.jpg) 흰 문 상부의 방향 화살표, 사각등과 넓은 벽쪽 통로 | 웹 어두운 문 상단 / Metal 청색 띠 기둥. 흰 안내면과 기둥 없는 구간 확인 |
| I109 | 아라 | [2025-07-02](https://commons.wikimedia.org/wiki/File:20250702_아라역_승강장.jpg) 청색 천장 패널, 이중 화면과 벽 벤치 | 웹 회색 줄천장 / Metal 짙은 보·종등. 청백 패널과 화면 위치부터 구분 |
| I110 | 계양 | [2025-07-02](https://commons.wikimedia.org/wiki/File:20250702_인천1호선_계양역_승강장.jpg) 흰 곡면 리브와 높은 유리 측벽 | 웹 공통 지붕을 [Metal 계양 전용 구조](../../native/metal/src/scenery/gyeyang.rs)와 구분. Metal 리브와 측창은 유사, 사진의 벽면 안내판·기둥 마감 추가 검토 |
| I111 | 귤현 | [2021-01-23](https://commons.wikimedia.org/wiki/File:인천지하철1호선_귤현역_하선_승강장.jpg) 어두운 지붕 아래 긴 조명열과 밝은 문 상부 | 웹 공통 지붕 / Metal 문 위와 외측이 트임. 조명과 상부 패널부터 점검, 야간 사진으로 개방 범위 단정 불가 |
| I112 | 박촌 | [2016-08-18](https://commons.wikimedia.org/wiki/File:ITC-Bakchon_Stn-Platform.jpg) 타일벽의 녹색 역명판과 음료 자판기 | 웹·Metal 양면 문과 각기둥. 한쪽 통로를 좁히는 벽체와 자판기 위치 확인 |
| I113 | 임학 | [2008-04-12](https://commons.wikimedia.org/wiki/File:Incheon_Rapid_Transit_1_Imhak_Station_Platform.jpg) 벽 벤치와 횡등, 선로 사이 흰 기둥 | 웹 벽 앞 기둥 / Metal 띠벽과 종등. 조명 방향과 의자 재확인 |
| I114 | 계산 | [2008-07-28](https://commons.wikimedia.org/wiki/File:IRTC-Gyesan_Station-Exit_no.6.JPG) 6번 출구 곡면 차양·독립 표지 | 웹·Metal 모두 지하 승강장 시점. 지상 출구 검증 필요, 내부 미판정 |
| I115 | 경인교대입구 | [2008-07-28](https://commons.wikimedia.org/wiki/File:IRTC-Gyeongin_Natl_Univ_of_Educ_Station-Exit_no.1.JPG) 1번 출구 계단과 낮은 회색 측벽 | 웹·Metal 모두 지하 시점. 지상 출구 위치와 차양 현황 재확인 |
| I116 | 작전 | [2013-07-19](https://commons.wikimedia.org/wiki/File:Q490985_Jakjeon_A02.JPG) 타일 원주, 돌출된 천장 가장자리와 연속등 | 웹 각진 벽체 / Metal 각기둥. 원주 마감과 천장 단차 확인 |
| I117 | 갈산 | [2025-12-12](https://commons.wikimedia.org/wiki/File:인천지하철_갈산역_역명판_2025년_12월경_01.jpg) 회색 세로 벽판과 소화전만 | 웹 문 위 판 / Metal 매달린 판 위주. 벽의 역명판과 인접역 화살표 별도 확인 |
| I118 | 부평구청 | [2023-07-06](https://commons.wikimedia.org/wiki/File:20230706_인천_1호선_부평구청역_승강장.jpg) 계양 방향 검은 문틀·흰 상단과 매달린 방향판 | 웹 검은 상단 / Metal 회색 문틀. 문 위 흰 면과 방향판 구분 |
| I119 | 부평시장 | [2008-09-15](https://commons.wikimedia.org/wiki/File:I119bupyeongmarket.jpg) 노란 세로 타일벽·파란 역명판과 소화전만 | 웹 각진 벽체 / Metal 띠벽. 옛 벽 마감과 설비함 존치 확인 |
| I120 | 부평 | [2025-07-03](https://commons.wikimedia.org/wiki/File:20250703_인천1호선_부평역_승강장.jpg) 문 위·옆 흰 바탕의 빨강·파랑·초록 글씨 장식 | 웹·Metal 양면 문과 각기둥. [웹 부평 표지](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/station-plaques.ts#L336)의 적용면과 Metal 상단 장식 확인 |
| I121 | 동수 | [2008-09-15](https://commons.wikimedia.org/wiki/File:I121dongsu.jpg) 파랑·흰색 세로 패널과 낮은 석재 받침만 | 웹 회색 벽과 기둥 / Metal 띠벽. 벽 패널 색 순서와 현존 여부 확인 |
| I122 | 부평삼거리 | [2008-09-15](https://commons.wikimedia.org/wiki/File:I122bupyeongsamgeori.jpg) 황·백색 세로 패널과 매립 소화전만 | 웹 기둥 뒤 벽 / Metal 청색 띠. 패널과 하부 받침의 현행 마감 확인 |
| I123 | 간석오거리 | [2016-10-02](https://commons.wikimedia.org/wiki/File:간석오거리역_스크린도어.jpg) 계양 방향 문 위 연한 녹색 패턴과 흰 역명면 | 웹 검은 판 / Metal 청색 선. 문 상부 그래픽과 매달린 역명판 구별 |
| I124 | 인천시청 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q491008_Incheon_city_hall_A02.jpg) 국제업무지구 방향 짙은 문틀·문 앞 색 타일 | 웹 하부 청록 띠 / Metal 밝은 하부 패널. 문 하단 색과 승차 위치 표식 확인 |
| I125 | 예술회관 | [2016-07-29](https://commons.wikimedia.org/wiki/File:Q491210_Arts_Center_Station_A02.jpg) 굵은 분절 원주와 하얀 문 상부, 바닥 점자판 | 웹 벽 앞 각진 돌출부 / Metal 각기둥. 원주와 문 사이 폭 확인 |
| I126 | 인천터미널 | [2025-12-12](https://commons.wikimedia.org/wiki/File:인천터미널역_지하_플랫폼_탑승지역.jpg) 연녹색 둥근 기둥과 천장 횡등, 두 화면 | 웹 흰 각기둥 / Metal 청색 띠 각기둥. 모서리 곡률과 횡등·표시기 위치 조정 |
| I127 | 문학경기장 | [2009-02-24](https://commons.wikimedia.org/wiki/File:IRTC_Incheon_Subway_Line_1_Munhak_Sports_Complex_Station.jpg) 흰 원주와 선로 너머 아치형 개구 | 웹·Metal 문 너머 선로 가림. 선로 쪽에서 개구와 원주 위치 확인 |
| I128 | 선학 | [2008-08-03](https://commons.wikimedia.org/wiki/File:IRTC_Seonhak_Station.jpg) 벽 광고열과 매달린 문자판, 선로 사이 각기둥 | 웹 흰 벽체 / Metal 띠 각기둥. 선로측·승강장측 기둥 구분 후 반영 |
| I129 | 신연수 | [2013-07-19](https://commons.wikimedia.org/wiki/File:Q491194_Sinyeonsu_A01.JPG) 타일 원주의 녹백색 역명판과 가는 띠만 | 웹 벽 쪽 사각 단면 / Metal 독립 각기둥. 원주 곡률과 부착면 확인 |
| I130 | 원인재 | [2023-07-08](https://commons.wikimedia.org/wiki/File:20230708_인천_1호선_원인재역_승강장.jpg) 짙은 문 하부와 밝은 문 상부, 분절된 천장등 | 웹 청록 띠 / Metal 흰 문 하부. 명도와 출입문별 노란 표식 조정 |
| I131 | 동춘 | [2014-07-27](https://commons.wikimedia.org/wiki/File:Dongchun_Stn._Platform.jpg) 노란 천장 구간과 청록 부스, 벽 벤치 | 웹 회색 천장 / Metal 띠 각기둥. 천장 색 구획·부스 위치 확인 |
| I132 | 동막 | [2016-08-09](https://commons.wikimedia.org/wiki/File:Q491237_Dongmak_A02.jpg) 계양 방향 노란 타일 원주와 파란 사선 무늬 | 웹·Metal 각진 기둥 위주. 타일 패턴과 기둥 단면 점검 |
| I133 | 캠퍼스타운 | [2015-03-04](https://commons.wikimedia.org/wiki/File:Campus_Town_Station_20150304_135901.jpg) 검은 문과 은색 머리판, 횡등·광택 바닥 | 웹 선등과 검은 판 / Metal 종등과 밝은 문. 머리판·횡등 구분 |
| I134 | 테크노파크 | [2014-06-16](https://commons.wikimedia.org/wiki/File:Technopark_Station.jpg) 역명판만, 큰 영문 위주와 아래 인접역 칸 | 웹 문 위 검은 판 / Metal 매달린 표지. 벽판 글자 위계 별도 확인 |
| I135 | 지식정보단지 | [2017-12-17](https://commons.wikimedia.org/wiki/File:ITC-BIT_Zone_Stn-Platform.jpg) 문 위 은색 판과 짧은 횡등, 바닥의 검은 가로 구획 | 웹 검은 판 / Metal 종등. 바닥 띠와 짧은 횡등 배열 확인 |
| I136 | 인천대입구 | [2023-07-06](https://commons.wikimedia.org/wiki/File:20230706_인천대입구역_승강장.jpg) 문 위 밝은 패널과 투명 상부, 천장 출구판 | 웹 닫힌 상단 / Metal 청색 띠. 문 위 투명부와 안내판 위치 점검 |
| I137 | 센트럴파크 | [2014-07-27](https://commons.wikimedia.org/wiki/File:Central_Park_Stn._Platform.jpg) 계단 옆 주황 벽체·유리 난간과 짧은 횡등 | 웹 회색 벽과 종등 / Metal 띠벽·종등. 계단 주변 재질과 횡등 복원 |
| I138 | 국제업무지구 | [2014-06-01](https://commons.wikimedia.org/wiki/File:International_Business_District_Station.jpg) 당시 종착 벽판의 I138·영문·한글 순서만 | 웹 문 상부 / Metal 매달린 판 위주. 벽판 위계 확인, 옛 종착 문구 복제 금지 |
| I139 | 송도달빛축제공원 | [2021-01-23](https://commons.wikimedia.org/wiki/File:인천지하철1호선_송도달빛축제공원역_하선_승강장_전경.jpg) 종착면 벽 설비함과 짧은 횡등, 두 화면 | Metal 중앙 종등·띠벽 / 웹 반대 방향 종등과 각진 벽체. 종착면 설비·횡등 우선 |

## 9호선 K9 / K9X

| 번호 | 역 | 급행 | 사진·시점과 확인 구조 | 웹 / Metal → 수정 대상 |
|---|---|---|---|---|
| 901 | 개화 | 구간 밖 | [2026-06-18](https://commons.wikimedia.org/wiki/File:20260618_개화역_승강장.jpg) 중앙 원기둥열, 양측 문과 긴 등, 지붕 하부 보 | 웹 [전용 차양·대합실](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/gaehwa.ts#L563) / Metal 각기둥·넓은 평판과 한쪽 열차만 두드러짐. 반대편 문열과 원기둥 재현 점검 |
| 902 | 김포공항 | 정차 | [2024-03-17 동쪽행](https://commons.wikimedia.org/wiki/File:202403_AREX_and_L9_Eastbound_Platform_of_Gimpo_International_Airport_Station.jpg) 양측 문과 중앙 에스컬레이터·원기둥, [2025-07-02](https://commons.wikimedia.org/wiki/File:20250702_9호선_김포공항역_승강장.jpg) 문 위 연속 조명과 바닥 환승선 | 웹 [공유 승강장](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/gimpo-transfer.ts#L61) 구현 / Metal K9·K9X 모두 회색 각기둥과 띠벽, 환승선이 안 보임. A05와 양면 안내·원기둥을 층별 검증. Ke 정방향은 동쪽행 사진과 반대 층 |
| 903 | 공항시장 | 통과 | [2026-07-21](https://commons.wikimedia.org/wiki/File:20260721_공항시장역_승강장.jpg) 가로 줄눈 각기둥, 옆 통로와 벽 조명판 | 웹 흰 돌출벽 / Metal 금색 띠 독립주. 통로와 열차 안내 화면 높이 조정 |
| 904 | 신방화 | 통과 | [2026-07-21](https://commons.wikimedia.org/wiki/File:20260721_신방화역_승강장.jpg) 각기둥 앞 전광판과 영상판 병렬, 벽 쪽 넓은 조명 | 웹 벽 쪽 광대는 유사 / Metal 중앙 선등 위주. 두 화면 폭과 기둥 분할 보완 |
| 905 | 마곡나루 | 정차 | [2026-07-30](https://commons.wikimedia.org/wiki/File:20260730_9호선_마곡나루역_승강장.jpg) 양면 문 사이 원기둥·등받이 없는 좌석·소화기 | 웹 양면 문과 사각주 / Metal 반대쪽 바닥이 넓게 열림. 원주와 중앙 대기 공간부터 수정 |
| 906 | 양천향교 | 통과 | [2009-11-25](https://commons.wikimedia.org/wiki/File:906_Yangcheon_Hyanggyo_Platform.JPG) 벽 붙은 긴 의자, 뒤쪽 경사 통로 | 웹 벽 쪽 의자 / Metal 기둥열과 띠벽. 좌석과 통로 연결 재확인, 사진의 차단띠는 상설로 보지 않음 |
| 907 | 가양 | 정차 | [2025-07-02](https://commons.wikimedia.org/wiki/File:20250702_가양역_승강장.jpg) 양쪽 문 위 광고, 중앙 각기둥·가로등 | 웹 승강기 양옆 문열 / Metal 한쪽 열차 건너 넓은 바닥. 양면 구획 우선, 광고와 급행 표시는 구분 |
| 908 | 증미 | 통과 | [2015-08-28](https://commons.wikimedia.org/wiki/File:Q59989_Jeungmi_A02.JPG) 벽 조명판 앞 통로가 옆으로 넓어짐 | 웹 밝은 패널 벽 / Metal 기둥 뒤 띠벽. 통로 개구와 조명판 위치 확인 |
| 909 | 등촌 | 통과 | [2025-07-02](https://commons.wikimedia.org/wiki/File:20250702_등촌역_승강장.jpg) 벽면 설비함과 넓은 보행로, 문 위 검은 띠 | 웹 검은 상부와 벽 조명 유사 / Metal 각기둥과 금색 벽띠. 벽면 설비 구간 분리 |
| 910 | 염창 | 정차 | [2009-08-30](https://commons.wikimedia.org/wiki/File:Yeomchang_Station_Platform.jpg) 회색 벽면 벤치, 횡등과 문 위 소형등 | 웹 소형등·벤치 / Metal 종등과 각기둥. 벽체 이격과 횡등 방향 재검증 |
| 911 | 신목동 | 통과 | [2026-07-28](https://commons.wikimedia.org/wiki/File:20260728_신목동역_승강장.jpg) 벽 역명 아래 의자, 천장 횡등과 문 위 광고판 | 웹 벽 쪽 넓은 종등 / Metal 중앙 선등. 횡등 간격과 벽 역명 위치 조정 |
| 912 | 선유도 | 통과 | [2018-09-14](https://commons.wikimedia.org/wiki/File:Seoul-metro-line-9-912-Seonyudo-station-platform-20180914-155830.jpg) 가로 줄눈 원기둥 뒤로 열린 통로 | 웹 벽 붙은 사각 돌출부 / Metal 분절 원주 유사. 웹 원주, 양쪽 측면 통로 확인 |
| 913 | 당산 | 정차 | [2026-07-30](https://commons.wikimedia.org/wiki/File:20260730_9호선_당산역_승강장.jpg) 넓은 횡보 아래 굵은 원주, 기둥 둘레 좌석·환승 화살표 | 웹 양면 문과 사각주 / Metal 금색 띠 각기둥. 원주·횡보와 좌석 방향 수정 |
| 914 | 국회의사당 | 통과 | [2026-08-09](https://commons.wikimedia.org/wiki/File:20260809_국회의사당역_승강장.jpg) 원기둥 옆 지도함과 횡등, 문 위 광고 | 웹 흰 각기둥·중앙 종등 / Metal 금색 띠 각기둥. 원주 및 안내함 배치부터 검토 |
| 915 | 여의도 | 정차 | [2026-07-12](https://commons.wikimedia.org/wiki/File:20260712_9호선_여의도역_승강장.jpg) 문 상단 회색 루버·붉은 문자와 짧은 조명만 | 웹 짙은 루버와 매입등 / Metal 밝은 문 상단에 가는 금색 띠. 문자창·광고 분리 |
| 916 | 샛강 | 통과 | [2025-08-24](https://commons.wikimedia.org/wiki/File:20250824_9호선_샛강역_승강장.jpg) 벽 위 넓은 분할 조명과 광택 바닥 | 웹 조명 폭 유사 / Metal 중앙 종등과 띠벽. 벽 위 광원 위치 우선 |
| 917 | 노량진 | 정차 | [2026-09-05](https://commons.wikimedia.org/wiki/File:20260905_9호선_노량진역_승강장.jpg) 문 앞 원기둥의 노선도와 방향 띠 | 웹 벽 쪽 각진 돌출부 / Metal 독립 각기둥. 원기둥과 둘레 안내로 변경 |
| 918 | 노들 | 통과 | [2018-01-05](https://commons.wikimedia.org/wiki/File:Q60049_Nodeul_A02.jpg) 벽 돌출부와 횡등·문 위 쌍등 | 웹 돌출부·쌍등 유사 / Metal 독립주·연속 종등. 등 방향과 벽 접합 구분 |
| 919 | 흑석 | 통과 | [2017-08-14](https://commons.wikimedia.org/wiki/File:Q52307_Heukseok_A02.jpg) 출구 표시 아래 넓어지는 통로와 두 화면 | 웹 벽·매달린 표지 / Metal 각기둥 뒤 띠벽. 통로 폭 변화와 전광판 세트 배치 |
| 920 | 동작 | 정차 | [2025-07-21](https://commons.wikimedia.org/wiki/File:20250721_9호선_동작역_급행_일반_승강장.jpg) 두 문열 사이 원기둥·양방향 좌석과 자판기 | 웹 양면 문·각기둥 / Metal 반대편이 열린 넓은 바닥. 양면 문과 대기 공간 정리 |
| 921 | 구반포 | 통과 | [2024-06-11](https://commons.wikimedia.org/wiki/File:20240611_구반포역_승강장.jpg) 문 위 발광 광고와 바로 위 짧은 등 | 웹 벽 벤치·짧은 등 / Metal 중앙 선등. 광고와 문 조명 분리 |
| 922 | 신반포 | 통과 | [2024-06-11](https://commons.wikimedia.org/wiki/File:20240611_신반포역_승강장.jpg) 사각 환기구와 문 옆 짧은 등, 벽 쪽 설비함 | 웹 환기구·등 유사 / Metal 어두운 보와 선등. 설비함과 조명 위치 보완 |
| 923 | 고속터미널 | 정차 | [2025-09-06](https://commons.wikimedia.org/wiki/File:20250906_9호선_고속터미널역_승강장.jpg) 혼잡으로 상부 횡등·전광판만 | 웹 벽 쪽 종등 / Metal 중앙 선등. 횡등과 매달림 높이 재확인, 바닥 미판정 |
| 924 | 사평 | 통과 | [2026-05-13](https://commons.wikimedia.org/wiki/File:20260513_사평역_승강장.jpg) 문 옆 노란 대기 표식과 녹색 문자·영상 두 화면 | 웹 문별 노란 표식 / Metal 연속 유도선이 두드러짐. 화면 구성과 표식 간격 확인 |
| 925 | 신논현 | 정차 | [2026-08-14](https://commons.wikimedia.org/wiki/File:20260814_9호선_신논현역_승강장_및_스크린도어.jpg) 문 정면 휠체어 표지·붉은 바닥 안내선 | 웹·Metal 양쪽 문열 확인. 정면 사진에 보이는 바닥 유도와 접근성 표지 위치 재검사 |
| 926 | 언주 | 통과 | [2015-03-28](https://commons.wikimedia.org/wiki/File:Eonju_Station_20150328_141133947.JPG) 넓어진 통로 중앙 에스컬레이터와 계단, 문 위 작은 등 | 웹 가는 종등과 벽 / Metal 띠벽·독립주. 계단 앞 폭과 수직 동선부터 확인 |
| 927 | 선정릉 | 정차 | [2025-07-21](https://commons.wikimedia.org/wiki/File:20250721_9호선_선정릉역_승강장.jpg) 문 위 짙은 띠와 짧은 직선등, 반사 바닥 | 웹 짙은 상부·가는 종등 / Metal 밝은 문틀·연속등. 상부 명도와 등 분절 조정 |
| 928 | 삼성중앙 | 통과 | [2015-03-28](https://commons.wikimedia.org/wiki/File:Samseong_Jungang_Station_20150328_144538418.JPG) 1~7 출구판 너머 벽 조명판·에스컬레이터 | 웹 벽체·원형등 유사 / Metal 띠벽. 출구판과 에스컬레이터 축 정렬 |
| 929 | 봉은사 | 정차 | [2026-08-30](https://commons.wikimedia.org/wiki/File:20260830_봉은사역_승강장.jpg) 좁은 통로 벽 쪽 작은 독립 좌석과 선등 | 웹 가는 등·긴 벤치 / Metal 기둥열. 좌석 모듈·통로 유효 폭 수정 |
| 930 | 종합운동장 | 정차 | [2025-07-05](https://commons.wikimedia.org/wiki/File:20250705_9호선_종합운동장역_승강장.jpg) 원주 뒤 열린 통로와 횡보, 바닥 유도선 | 웹 벽쪽 사각 돌출부 / Metal 띠 각기둥. 원주와 개구 위치 확인 |
| 931 | 삼전 | 통과 | [2018-12-16](https://commons.wikimedia.org/wiki/File:931_Samjeon_Platform.jpg) 설비함이 매입된 연속 벽과 천장 사각등 | 웹 사각등 반영 / Metal 종등·독립주. 벽 설비와 천장 패널 분할 |
| 932 | 석촌고분 | 통과 | [2018-12-02](https://commons.wikimedia.org/wiki/File:Seokchon_Gobun_Station_2.JPG) 원주 둘레 원형 받침, 양쪽 문과 반사되는 사각등 | 웹 양면 문·사각등 / Metal 양면 문·종등. 양쪽 모두 원주 하부와 바닥 반사 확인 |
| 933 | 석촌 | 정차 | [2024-09-02](https://commons.wikimedia.org/wiki/File:20240902_석촌역_9호선_승강장.jpg) 사각등 아래 출구·8호선 연결 안내, 굵은 원주 | 웹 사각등과 벤치 / Metal 종등과 각기둥. 환승판·원주 우선, 혼잡으로 바닥 미판정 |
| 934 | 송파나루 | 통과 | [2018-12-15](https://commons.wikimedia.org/wiki/File:934_Songpanaru_platform.jpg) 계단과 에스컬레이터 병렬, 옆에 각기둥 | 웹 벤치와 흰 기둥 / Metal 띠 기둥. 두 문열 사이 계단부 폭·상부 표지 확인 |
| 935 | 한성백제 | 통과 | [2018-12-15](https://commons.wikimedia.org/wiki/File:935_Hansung_Baekje_platform.jpg) 각기둥을 돌아 에스컬레이터로 꺾이는 황색 유도선 | 웹 문별 점자판 / Metal 길게 뻗은 줄. 계단 앞 분기와 기둥 간격 점검 |
| 936 | 올림픽공원 | 정차 | [2018-12-15](https://commons.wikimedia.org/wiki/File:936_Olympic_Park_Platform_line9.jpg) 녹색 에스컬레이터와 차단 난간, 5호선 방향판 | 웹 사각등·양면 문 / Metal 종등·양면 문. 환승 동선과 상부 안내 연결, 차단 상태 고정 금지 |
| 937 | 둔촌오륜 | 통과 | [2018-12-14](https://commons.wikimedia.org/wiki/File:937_Dunchon_Oryun_Platform.jpg) 둥근 벽체 옆 쌍 에스컬레이터, 상부 반사 패널 | 웹 밝은 기둥·사각등 / Metal 띠 각기둥·종등. 곡면과 계단 입구 유도선 확인 |
| 938 | 중앙보훈병원 | 정차 | [2018-12-12](https://commons.wikimedia.org/wiki/File:938_VHS_Medical_Center_Down_train_Platform.jpg) 하행 종착면 녹색 에스컬레이터, 바로 위 1~3 출구판 | Metal 띠벽 / 웹 반대 방향 벽면·사각등. 종착면에서 출구 통로 재확인 후 변경 |
