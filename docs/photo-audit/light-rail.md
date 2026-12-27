# 경전철·공항 자기부상 실사 대조

[전 역 검토](../seoul-station-audit.md)의 의정부부터 공항 자기부상까지 71역. GTX-A는 제외했다. [역 목록](../../native/assets/data/seoul.json)의 정방향 순서이며 의정부 공통 구간은 `Kj`와 `KjD`를 각각 찍고 한 행에 묶었다. 역번호는 앱 검색용이다.

기존 부분 대조 26역 중 의정부 15역과 자기부상 4역은 문과 주변 구조를 함께 확인했다. **승강장 공간 64역, 부분 7역**이다. 나머지 7역(S113·115·116·117·120·122·402)도 실내 사진을 확인했지만 벽·문 정면이나 다른 층 사진만으로 승강장 배치를 확정하지 않았다. 파라다이스시티는 기존 45역에 포함되므로 다시 더하지 않는다.

```sh
~/Applications/SeoulMetal.app/Contents/MacOS/seoul-metal --route Kj --station 범골 \
  --view platform --time 12:00 --hide-hud --capture "$TMPDIR/Kj-U112.png"
```

- **Metal**은 `6b6dd1e` 기준 설치본으로 위 26역과 파라다이스시티를 다시 캡처했다(의정부 두 계통 30장 + 우이 6장 + 신림 1장 + 자기부상 5장 = 42장). 실행 파일 SHA-256 앞 12자리 `fbc4626c6dd2`. 재빌드 없이 정방향 12시 `platform`만 확인했다. 역방향·야간·화면 밖 설비는 미대조다. 나머지 44역은 종전 `2422d8c` 대조 기록이다.
- **웹**은 이번 27역에 대해 `6b6dd1e` 소스를 대조했다. 브라우저 렌더는 미확인이다. 아래 **외부**·**지하**는 [지상 판정](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/seoul/network.ts#L80)과 [역사 분기](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/station.ts#L107)를 따른다. 외부는 [일반 경사 지붕](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/openStation.ts#L214)·[철골 지주와 소형 표지](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/openStation.ts#L280), 지하는 [벽 띠](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/station.ts#L305)·[선형 조명](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/station.ts#L739)이다. 양쪽 모두 [한국형 전고 승강장문](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/station.ts#L386)을 기본으로 쓴다.
- 링크는 직접 본 사진의 출처다. Commons는 파일 설명의 촬영일 기준이며, 기사 게재일은 따로 표시했다. **부분**은 표지·외관 등 특정 부분만 확인한 경우다. 사진의 연도와 현재가 다를 수 있어 과거 시설을 그대로 복원하라는 뜻은 아니다.

## 의정부경전철 `Kj`·`KjD` — 16역

U110~U125는 [2014-01-30 전 역 방문기](https://h1311.tistory.com/35)의 역번호별 사진을 기존 창가·외경과 짝지었다. 글은 왕복 순서다. 예컨대 U113 의정부 다음이 U112 범골이다. 아래 **승강장**은 그 글의 개별 사진이다. 문 앞 붉은 매트는 당시의 표면이지 영구 포장이나 노선색이 아니다. 두 계통의 Metal은 검은 가로형 매달림 역명판, 주황 띠 각기둥, 청회색 측판 위가 열린 모습이다. 웹의 처마 버팀대와 실사 창벽의 청색 가새도 구분한다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| U110 발곡 | [승강장](https://t1.daumcdn.net/cfile/tistory/242A474B52ED2B4A04) · [2021 외경](https://commons.wikimedia.org/wiki/File:Balgok_stn.png) | 열린 승차문과 유리 난간 사이 붉은 매트, 위쪽 사각 채광부 | 웹 전고문은 부합. Metal 기둥 열보다 난간과 문 사이 통로가 먼저 보임. 외부 계단 위치는 별개 |
| U111 회룡 | [승강장](https://t1.daumcdn.net/cfile/tistory/2723AC4B52ED2B3133) · [2012 벽면](https://commons.wikimedia.org/wiki/File:111_U111_Hoeryong_06.jpg) | 문 너머 맞은편 문, 흰 상부에 발곡·회룡·범골과 방향 화살표 | 웹 전고문과 유사. Metal 매달림판과 별도로 문 위 이웃 역 표기 필요. 1호선 아님 |
| U112 범골 | [승강장](https://t1.daumcdn.net/cfile/tistory/2344804952ED2B6706) · [2012 창가](https://commons.wikimedia.org/wiki/File:U112_Bumgol_01.jpg) | 열린 문 위 작은 점등부, 문 끝 직사각 매달림판과 청색 지붕틀 | 웹 불투명 경사면과 Metal 차양에 채광틀 검토. 창 밖 운동장 배치는 미판정 |
| U113 경전철의정부 | [승강장](https://t1.daumcdn.net/cfile/tistory/22132A4B52ED2B5E0B) · [2012 창가](https://commons.wikimedia.org/wiki/File:U112_LRT_Uijeongbu_12.jpg) | 승강장문과 직각인 끝 유리문, 천창 아래 두 줄로 매단 판. 창가 사진은 파일명과 달리 U113 표기 | 웹 지붕과 Metal 열린 끝단에 채광부·유리문 검토. 판 내용은 판독 불가 |
| U114 의정부시청 | [승강장](https://t1.daumcdn.net/cfile/tistory/2171D44952ED2B7620) · [2012 창가](https://commons.wikimedia.org/wiki/File:U114_Uijeongbu_City_Hall_01.jpg) | 승강장문과 평행한 유리 난간 끝에 붉은 함, 시청 표기 위로 매달림판 | 웹·Metal 모두 창벽과 통로 안쪽 난간을 분리. 함 용도 불명 |
| U115 흥선 | [승강장](https://t1.daumcdn.net/cfile/tistory/2754BE4952ED2B6C01) · [2012 계단 옆](https://commons.wikimedia.org/wiki/File:U115_HeungSeon_01.jpg) | 시청·흥선·중앙 표기, 흰 문 상자 위 노출된 보와 작은 등 | 웹 전고문과 유사하나 상부 구조가 다름. Metal 가로판 외에 문 위 방향 안내 검토 |
| U117 의정부중앙 | [승강장](https://t1.daumcdn.net/cfile/tistory/264FFE4952ED2B9603) · [2012 창가](https://commons.wikimedia.org/wiki/File:U117_ijeongbu_Jungang_01.jpg) | 흥선·중앙·동오 아래 점등부, 문 열 위 여러 칸의 푸른 격자 천창 | 웹 단일 지붕면·Metal 열린 하늘과 다름. 창가 개폐창과 천창은 별도 |
| U118 동오 | [승강장](https://t1.daumcdn.net/cfile/tistory/27557E4952ED2B8601) · [2012 난간](https://commons.wikimedia.org/wiki/File:U118_Dongo_01.jpg) | 유리 난간과 문 사이 광택 통로, 매트가 끊기는 끝벽 앞 작은 문과 천창 | 웹 외부형에도 끝벽 구획 필요. Metal 측판 뒤가 열린 모습과 다름 |
| U119 새말 | [승강장](https://t1.daumcdn.net/cfile/tistory/243C6C4C52ED2D4A14) · [2012 측면](https://commons.wikimedia.org/wiki/File:U119_Saemal_01.jpg) | 문 위 좁은 채광 구간, 매트 끝 유리문 옆에도 큰 창 | 웹 경사 지붕·Metal 개방부에 끝창과 측창을 구분해 반영. 폭은 불명 |
| U120 경기도청북부청사 | [승강장](https://t1.daumcdn.net/cfile/tistory/2630774952ED2BA434) · [2012 창가](https://commons.wikimedia.org/wiki/File:U120_Geonggido_north_goverment_office_01.jpg) | 열린 승차문 위 붉은 점등부, 긴 매트와 그 옆 반사되는 통로 | 웹 문 상자에 점등 위치, Metal 가로판 외에 창가 긴 세로판 검토. 당시 명칭과 앱 표기 구별 |
| U121 효자 | [승강장](https://t1.daumcdn.net/cfile/tistory/261F164C52ED2D5C1D) · [2012 창가](https://commons.wikimedia.org/wiki/File:U121_Hyoja_01.jpg) | 난간 끝과 문 사이 통로 위 녹색 표지, 끝창과 지붕의 좁은 채광대 | 웹 지붕과 Metal 낮은 측판에 끝창·상부 틀 검토. 표지 문구는 불명 |
| U122 곤제 | [승강장](https://t1.daumcdn.net/cfile/tistory/225B0D4C52ED2D5333) · [2012 창가](https://commons.wikimedia.org/wiki/File:U122_Gonjae.jpg) | 문 위 넓은 격자 천창과 매달림판, 유리 난간 끝을 돌아 이어지는 바닥 | 웹 처마와 Metal 차양 모두 채광면·난간 끝 동선 검토 |
| U123 어룡 | [승강장](https://t1.daumcdn.net/cfile/tistory/2670CF4552ED2D7033) · [2012 창가](https://commons.wikimedia.org/wiki/File:U123_Eoyong_01.jpg) | 승차문 사이 광고와 붉은 함, 매트가 끊긴 곳 위로 격자 천창. 창가에는 계단 난간과 사선재 한 쌍 | 웹 지붕에 채광틀, Metal 단색 바닥과 유리 고정면에 승차 구역·광고 구획 검토 |
| U124 송산 | [승강장](https://t1.daumcdn.net/cfile/tistory/220E304552ED2D6805) · [2012 창가](https://commons.wikimedia.org/wiki/File:U124_Songan_01.jpg) | 열린 문 위 어룡·송산·탑석 표기, 천창을 가로지르는 굵은 보 | 웹 전고문은 유사. Metal 기둥 띠보다 문 위 안내와 보 간격이 두드러짐 |
| U125 탑석 | [승강장](https://t1.daumcdn.net/cfile/tistory/235EE54552ED2D7B11) · [2012 창가](https://commons.wikimedia.org/wiki/File:U125_Tapseok_01.jpg) | 탑석 표기 아래 문 열과 흰 고정판, 격자 천창 아래 매달림판 | 웹·Metal 모두 천창과 창가 환기창 검토. 임시승강장 개통 전이므로 연장 계통 안내·분기 미판정 |
| 임시 차량기지임시승강장 (`KjD`만) | [2021-11-03 이데일리 게재·의정부시 제공](https://image.edaily.co.kr/images/Photo/files/NP/S/2021/11/PS21110300975.jpg) | 출입문에서 열차 쪽. 아치형 철골 지붕 아래 개집표기, 금속 난간, T자 유도블록과 열차 옆 낮은 울타리 | **별도 모델 우선**. 웹 일반 지붕·전고문, Metal 개방형 고가역·높은 문과 다름. 사진에서 보이는 입구와 난간부터 분리 |

## 용인경전철 `Kk` — 15역

모두 2013-04-27 승강장 사진이다. 당시의 낮은 유리 난간과 웹·Metal의 높은 문이 다르지만 **현재 문 형식은 미대조**이므로 철거 근거로 쓰지 않는다. 웹은 외부형 경사 지붕, Metal은 선로 위로 하늘이 보이는 평평한 차양과 녹색 띠 각기둥이다. 지붕을 하나로 통일하지 말고 아래처럼 곡률·채광 위치를 나눌 필요가 있다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| Y110 기흥 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Giheung-y-s.JPG) | 삼각 트러스와 아치형 중앙 천창, 광택 바닥과 대기 의자 | 양쪽 렌더러 모두 중앙부까지 트러스로 연결. Metal 사각 기둥 열과 넓은 실사 통로 비교 필요 |
| Y111 강남대 | [2013 선로 쪽](https://commons.wikimedia.org/wiki/File:Gangnam_university-s.jpg) | 둥근 타일 기둥과 낮은 금속 천장, 맞은편 상행 에스컬레이터 | 두 모델의 각진 지주를 원주로 바꾸고 천장 아래 선형 조명 검토 |
| Y112 지석 | [2013 승강장 끝](https://commons.wikimedia.org/wiki/File:Jiseok-s.JPG) | 비교적 평평한 보, 직사각 채광창, 끝 전면 유리 | Metal 차양과 달리 빛이 지붕 안으로 듦. 웹 경사면에 채광 구간 필요 |
| Y113 어정 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Eojeong-s.JPG) | 직선 횡보, 가운데 밝은 격자 띠와 외측 창 | 두 모델의 분리 차양 대신 중앙 채광대와 유리벽 검토 |
| Y114 동백 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Dongbaek-s.JPG) | 사각 천창과 유리 난간, 맞은편 긴 창 | 두 모델의 일반 지붕과 다름. 유리 난간 옆 통로와 천창 분리 |
| Y115 초당 | [2013 계단 쪽](https://commons.wikimedia.org/wiki/File:Chodang-s.JPG) | 평보 사이 두 열의 사각 천창, 계단 유리 난간, 바닥에 격자 그림자 | 일반 차양 대신 양쪽 모두 격자 천창·채광 그림자 검토 |
| Y116 삼가 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Samga-s.JPG) | 평평한 지붕 아래 길게 이어지는 천창, 한쪽 창면 | 웹·Metal 지붕의 불투명 구간 일부를 채광창으로 분리 |
| Y117 시청·용인대 | [2013 선로 쪽](https://commons.wikimedia.org/wiki/File:Sicheongyongindae-s.JPG) | 굵은 곡선 횡보, 아치 정상의 분할 천창 | 두 모델의 각진 차양 대신 아치와 짧은 채광 패널 검토 |
| Y118 명지대 | [2013 선로 쪽](https://commons.wikimedia.org/wiki/File:Myeongjidae-s.JPG) | 맞은편까지 이어지는 굽은 리브, 외측 유리벽 | Metal은 벽 상부가 열림. 웹도 측벽과 지붕을 함께 연결 |
| Y119 김량장 | [2013 승강장 끝](https://commons.wikimedia.org/wiki/File:Gimnyangjang-s.JPG) | 아치 옆 긴 창과 채광 띠, 광택 있는 바닥 | 양쪽 모두 창벽과 곡면 지붕 필요 |
| Y120 용인중앙시장 | [2013 옛 운동장·송담대](https://commons.wikimedia.org/wiki/File:Undongjangsongdamdae-s.JPG) | 아치 중앙 채광부, 끝 유리문과 창가 좌석 | 웹·Metal 지붕과 끝단 수정. 개명 전 표기는 복원 대상 아님 |
| Y121 고진 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Gojin-s.JPG) | 내려가는 계단과 선로 사이 통로, 격자 천창의 그림자 | Metal 기둥 열과 다름. 웹도 계단 상부와 평천장 채광 검토 |
| Y122 보평 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Bopyeong-s.JPG) | 큰 외창 옆 에스컬레이터, 위쪽은 직선형 보와 밝은 직사각 채광대 | 두 모델 모두 선로 위까지 이어지는 보·채광대 검토 |
| Y123 둔전 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Dunjeon-s.JPG) | 선로 옆 난간과 창가 계단 입구, 활 모양 횡보 | 웹·Metal 천장에 활 모양 보 추가 검토 |
| Y124 전대·에버랜드 | [2013 승강장](https://commons.wikimedia.org/wiki/File:Jeondae_Everland-s.jpg) | 낮은 판 천장 아래 사각 조명, 창가에서 올라가는 계단과 에스컬레이터 | Metal 일반 기둥 열과 다름. 웹도 계단실·낮은 천장 연결 검토 |

## 우이신설선 `Kl` — 13역

웹 지하형의 [문 상자·유리 띠](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/openStation.ts#L62)는 기본 회색과 청회색이다. Metal은 연두 띠 벽·각기둥, 검은 매달림 역명판, 어두운 바닥이 반복된다. 실사의 짙은 문 상부·가느다란 연두선과 벽 매입 역명판을 구분해야 한다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| S110 북한산우이 | [2018 승강장](https://commons.wikimedia.org/wiki/File:Bukhansan_Ui_Station_Platform_1.jpg) | 문 위 두 줄 조명, 벽면 대형 지도와 출구 안내 | 웹 선형등은 유사. Metal은 중앙 한 줄이 두드러짐. 지도·문 상부 조명 검토 |
| S111 솔밭공원 | [2018 승강장](https://commons.wikimedia.org/wiki/File:Solbat_Park_Station_Platform_1.jpg) | 밝은 광택 바닥, 적색 유리 띠, 벽 가까이 열린 통로 | 웹 유리 띠 색, Metal 바닥·통로 기둥 검토 |
| S112 4.19민주묘지 | [2018 승강장](https://commons.wikimedia.org/wiki/File:April_19th_National_Cemetery_Station_Platform_1.jpg) | 광고판 아래 벽 벤치와 승차 위치별 노란 바닥 표식 | Metal 벤치는 있으나 기둥이 통로에 돌출. 웹·Metal 문 앞 표식 검토 |
| S113 가오리 | [2017 벽](https://commons.wikimedia.org/wiki/File:Gaori.jpg) | 밝은 상하 테두리 사이 검은 다국어판, 왼쪽 화계와 오른쪽 4.19민주묘지의 명도 차 | 부분. 웹 벽 띠·Metal 매달림판과 달리 벽 한 칸에 방향 강조. 벽 길이·통로 폭 불명 |
| S114 화계 | [2017 승강장](https://commons.wikimedia.org/wiki/File:Hwagye_Platform.jpg) | 흰 패널 벽과 목재 벤치, 벽 내 소방함, 출구 안내 | 웹 벽 분할·소방함, Metal 기둥 없이 이어지는 벤치 통로 검토 |
| S115 삼양 | [2017 벽](https://commons.wikimedia.org/wiki/File:Samyang.jpg) | 회색 벽 세로 줄눈 사이 검은 판, 연두 로고 아래 삼양사거리 방향의 흰 화살표 | 부분. 웹 수평 띠·Metal 벤치 뒤 연두 띠 대신 판 폭과 줄눈을 함께 검토. 좌석 위치 불명 |
| S116 삼양사거리 | [2018 문](https://commons.wikimedia.org/wiki/File:Samyang_Sageori_Station_Screendoor_1.jpg) | 삼양·솔샘 사이 전광판, 아래 연두선, 유리 왼쪽 작은 장치와 오른쪽 노선도 | 부분. 웹 회색 문 상자와 Metal 문 위에 여러 줄 문자 표시 영역 검토. 모든 문에 반복되는지는 불명 |
| S117 솔샘 | [2018 벽](https://commons.wikimedia.org/wiki/File:Solsaem_Station_1.jpg) · [출입구](https://commons.wikimedia.org/wiki/File:솔샘1.jpg) | 금속 패널 한 칸에 검은 판, 오른쪽에 녹색 테두리 안내문. 유리 가림막 속 에스컬레이터는 바깥 도로가 보이는 출입구 | 부분. 웹 벽 띠·Metal 각기둥 뒤 벽에 안내판 구획 검토. 출입구 난간을 승강장 설비로 옮기지 않음 |
| S118 북한산보국문 | [2018 계단](https://commons.wikimedia.org/wiki/File:Bukhansan_Bogungmun_Station_Platform_1.jpg) | 문 옆 좁은 통로, 바로 올라가는 계단과 녹색 손잡이 | 웹 계단 배치와 Metal 벤치 구간의 위치를 같은 방향에서 추가 확인. 난간 마감 검토 |
| S119 정릉 | [2018 승차문](https://commons.wikimedia.org/wiki/File:Jeongneung_Station_Platform_1.jpg) | 문 위 소형 화면, 계단 옆 검정·노랑 세로 출구 표지 | 두 모델 모두 매달림 안내와 별도로 계단 입구 표지 필요 |
| S120 성신여대입구 | [2017 벽](https://commons.wikimedia.org/wiki/File:Sungshin_Women's_University.jpg) · [2018 개찰구](https://commons.wikimedia.org/wiki/File:Sungshin_Women's_Univ._Station_Ticket_Barrier_1.jpg) | 돈암 병기 아래 보문 방향 화살표. 개찰구 앞 노란 유도선, 독립형 우이신설 안내판과 낮은 사각등 천장 | 부분. 웹 벽 띠·Metal 한 줄 매달림판과 다른 병기 방식. 대합실 천장 높이로 승강장 높이를 판단하지 않음 |
| S121 보문 | [2017 승강장](https://commons.wikimedia.org/wiki/File:Ui_Bomun_Platform.jpg) | 문 앞 노란 대기 구역과 화살표, 문 위 긴 등과 안쪽 점등 | 웹 선형등과 부분 유사. Metal 두 줄 유도블록과 별도로 승차 표식 필요 |
| S122 신설동 | [2018 문](https://commons.wikimedia.org/wiki/File:Sinseol-dong_Station_Ui_LRT_Screendoor_1.jpg) · [벽과 좌석](https://commons.wikimedia.org/wiki/File:Ui_LRT_Sinseol-dong_Station_3.JPG) | 신설동·보문 사이 여러 줄 표시기와 장방형 조명. 벽 쪽은 회색 패널, 보문 방향 벽판, 흰 함 옆 벤치와 벽 상단 조명 | 부분. 웹 선형등은 유사하나 문과 벽 양쪽 등 위치 구별. Metal 벽 띠·벤치 구간에 함과 벽판 검토. 사진 사이 거리는 불명 |

## 김포골드라인 `Km` — 10역

양촌만 웹 외부형이고 Metal도 이 역만 하늘이 보인다. 나머지는 웹 지하형, Metal 황색 띠 각기둥과 어두운 바닥이다. 양촌은 지상이라는 점과 승강장이 야외에 노출된다는 점을 구별해야 한다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| G100 양촌 | [2026 승강장](https://commons.wikimedia.org/wiki/File:양촌역_승강장.png) | 천장 배관 노출, 유리문·창 너머 녹지, 벽 지도와 청색 유리 난간 | **지상 실내형으로 분리**. 웹 외부 지붕과 Metal 노출된 하늘·건물은 사진과 다름 |
| G101 구래 | [2026 승강장](https://commons.wikimedia.org/wiki/File:구래역_승강장.png) | 양쪽 승강장문 사이 중앙 기둥, 커다란 원반 조명 | **배치 우선 검토**. Metal 한쪽 벽·의자와 다름. 웹 섬식 판정·조명 확인 필요 |
| G102 마산 | [2026 승강장](https://commons.wikimedia.org/wiki/File:김포마산역_승강장.png) | 얇은 천장 줄눈, 통로 위 두 화면, 파란 대기 표식 | 웹·Metal 문별 바닥 표식과 통로 위 화면 검토 |
| G103 장기 | [2026 승강장](https://commons.wikimedia.org/wiki/File:장기역_승강장.png) | 두 화면, 단차 있는 천장, 밝은 파란 대기선 | Metal 어두운 바닥과 다름. 웹도 천장 단차·표시기 배치 검토 |
| G104 운양 | [2026 승강장](https://commons.wikimedia.org/wiki/File:운양역_승강장.png) | 통로 위 짧은 곡면 천장이 반복되고 벽 쪽 금속 패널이 이어짐 | 웹 평천장과 Metal 중앙등 대신 곡면 구획 검토 |
| G105 걸포북변 | [2026 승강장](https://commons.wikimedia.org/wiki/File:걸포북변역_승강장.png) | 문 위 검은 루버, 에스컬레이터 앞 직각으로 꺾이는 유도선 | 두 모델의 공통 천장과 다름. 루버와 계단 앞 바닥 경계 검토 |
| G106 사우 | [2019 승강장](https://commons.wikimedia.org/wiki/File:GimpoGoldline-Sau_Station-Platform.jpg) | 문 위 줄지은 작은 등, 짙은 녹색 패널, 벽 쪽 흰 좌석 | 웹 선형등·Metal 목재색 벤치와 다름. 등 간격과 좌석 마감 검토 |
| G107 풍무 | [2026 승강장](https://commons.wikimedia.org/wiki/File:풍무역_승강장.png) | 천장 아래 두 화면, 벽 안내물과 검은 벤치, 청색 대기선 | 웹·Metal 승차 위치 표시와 벽 부착물, 벤치 색 검토 |
| G108 고촌 | [2026 승강장](https://commons.wikimedia.org/wiki/File:김포고촌역_승강장.png) | 통로 위 화면, 벽 쪽 긴 좌석과 끝 에스컬레이터 | Metal 전경 각기둥 위치 재검토. 웹·Metal 통로 위 표시기 검토 |
| G109 김포공항 | [2026 김포선 승강장](https://commons.wikimedia.org/wiki/File:20260618_김포_도시철도_김포공항역_승강장.jpg) | 문 옆 짙은 녹색 패널, 큰 양면 모니터와 사각 매입등 | 웹 지하 선형등·Metal 역명판 위주 구성과 달라 모니터·등 검토. 건너편은 미대조 |

## 신림선 `Kn` — 11역

웹 지하형과 Metal의 청색 수평 띠·기둥만으로는 실사의 밝은 문 상부와 출구 안내 구성을 재현하기 어렵다. Metal 화면 오른쪽을 크게 차지하는 기둥은 먼저 시점을 옮겨 **화면 가림과 실제 지주 배치**를 따로 검사할 대상이다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| S401 샛강 | [2022 신림선](https://commons.wikimedia.org/wiki/File:20220529_신림선_샛강역_승강장.jpg) | 흰 패널 끝벽, 비상구와 벽 위 녹색 표시, 광택 바닥 | 웹 벽 띠·Metal 어두운 바닥과 다름. 끝벽과 출입구 구획 검토 |
| S402 대방 | [2026 신림선](https://commons.wikimedia.org/wiki/File:20260628_신림선_대방역_승강장.jpg) · [2023 환승통로](https://commons.wikimedia.org/wiki/File:20230301_대방역_환승통로2.jpg) | 문 위 사각등과 표시기, 휠체어·유모차 표시 아래 청색 승차 표식. 환승통로는 흰 벽 앞에서 유도선이 꺾임 | 부분. 웹 선형등·Metal 우측 기둥과 별도로 문별 바닥 표식 검토. 환승통로 굴곡은 승강장 곡률 근거가 아님 |
| S403 서울지방병무청 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220531_서울지방병무청역_승강장.jpg) | 흰 문 상부, 검은 왼쪽 화살표 안내판과 끝 유리문 | Metal 우측 기둥이 전경을 가림. 웹도 역명과 별도인 출구 안내판 검토 |
| S404 보라매 | [2022 신림선](https://commons.wikimedia.org/wiki/File:20220528_신림선_보라매역_승강장.jpg) | 긴 사각등 옆 원형 환기구, 흰 벽과 좁은 색 띠 | Metal 기둥 가림과 천장 구획, 웹 기본 선형등 옆 환기구 검토 |
| S405 보라매공원 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220528_보라매공원역_승강장.jpg) | 사각 매입등과 유리 난간 옆 넓은 바닥 | 웹 선형등·Metal 기둥 열과 다름. 유리 난간 쪽 여유 폭 검토. 다른 승강장은 미대조 |
| S406 보라매병원 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220531_보라매병원역_승강장.jpg) | 끝벽 비상문, 검은 방향판과 밝은 매입등 | 두 모델 공통 직선등 외에 끝벽 비상문과 안내 검토 |
| S407 당곡 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220531_당곡역_승강장.jpg) | 흰 문 상부, 왼쪽 방향 안내와 끝벽 문 두 곳 | 웹 끝벽 구획 확인. Metal 우측 기둥 가림 수정 후 출입구 대조 |
| S408 신림 | [2025 신림선](https://commons.wikimedia.org/wiki/File:20250706_신림선_신림역_승강장.jpg) | 양쪽 문 사이 큰 타일 기둥과 등진 벤치, 녹색 바닥선 | Metal 양면 구성 유사. 웹·Metal 기둥 하부 마감과 양면 좌석 검토 |
| S409 서원 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220529_서원역_승강장.jpg) | 밝은 천장과 어두운 방향판, 광택 바닥 | 웹 선형등과 부분 유사. Metal 굽은 승강장 전체 곡률은 미대조. 바닥 마감 검토 |
| S410 서울대벤처타운 | [2022 승강장](https://commons.wikimedia.org/wiki/File:20220528_서울대벤처타운역_승강장.jpg) | 직사각등 옆 원형 환기구, 흰 문 상부와 가로 안내판 | 웹 천장 환기구와 Metal 문 위 안내·바닥 밝기 검토 |
| S411 관악산 | [2022 승강장](https://commons.wikimedia.org/wiki/File:Gwanaksan_station_platform.jpg) | 정면의 계단과 에스컬레이터, 문 앞 노란 유도선과 검은 화살표 | 웹·Metal 단일 기본형과 다름. 종점 바닥 동선 및 계단 폭 검토 |

## 인천공항 자기부상 `Kp` — 6역

웹은 [공항철도 전용 역사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/openStation.ts#L169)를 `Ke`에만 적용한다. Metal 102~106은 하늘이 보이는 차양·황색 띠 각기둥·청색 측판이다. 아래 102·103·105·106의 추가 사진은 각 방문기의 원본 EXIF `DateTimeOriginal` 기준 2016-12-18이다. [용유 방문기](https://platfrom.tistory.com/entry/용유역인천)의 표제 날짜(2017-12-18)와 달라 해당 사진의 기록 시각을 명시한다.

**104 판독 정정:** [공항권 표](airport.md#자기부상-kp)와 [색인](index.md#중복과-판독-차이)이 가리키는 [StationParadiseCity.jpg 원본](https://upload.wikimedia.org/wikipedia/commons/d/db/StationParadiseCity.jpg)(2250×1500)은 **승강장 안에서 문을 비스듬히 본 사진**이다. 전경 유도블록이 지주 사이에서 꺾이고 오른쪽 유리문 너머로 궤도와 맞은편 문이 보인다. 위쪽 밝은 부분도 보로 나뉜 천창이다. 이 사진에서 측면 외관·유리 수직동·경사 통로는 확인할 수 없으므로 해당 외관 판독을 채택하지 않는다.

| 역 | 사진·시점 | 직접 확인한 구조 | 웹·Metal 차이와 수정 대상 |
|---|---|---|---|
| 101 인천공항1터미널 | [2016 개집표기에서 안쪽](https://commons.wikimedia.org/wiki/File:Incheon_Airport_Maglev_Station_Platform.jpg) | 곡면 대공간 안 양측 흰 아치 통로, 중앙 개집표기와 운행 화면 | **별도 실내형 우선**. 웹 외부형과 Metal 노천 승강장 모두 다름. 공항철도 지하 승강장으로 대체하지 않음 |
| 102 장기주차장 | [14:46 창가](https://t1.daumcdn.net/cfile/tistory/99E307335A0D1BA93D) · [승강장문](https://t1.daumcdn.net/cfile/tistory/990735335A0D1BA918) · [방문기](https://platfrom.tistory.com/entry/장기주차장역인천) · [2016 외경](https://commons.wikimedia.org/wiki/File:Long_Term_Parking_Station.jpg) | 유리 난간 앞 둥근 모서리 역명판, 전고문 위 파란 방향판과 길게 나뉜 천창, 문 앞 적색·황색 바닥 | 웹 전고문은 유사하나 불투명 지붕과 다름. Metal 청색 측판 위로 창벽 필요. 두 사진 사이 폭은 불명 |
| 103 합동청사 | [14:59 승강장](https://t1.daumcdn.net/cfile/tistory/99EF8F335A16546A12) · [방문기](https://platfrom.tistory.com/entry/합동청사역인천) · [2016 외경](https://commons.wikimedia.org/wiki/File:Administration_Complex_Station.jpg) | 오른쪽 전고문과 왼쪽 유리 난간 사이 벤치, 두 화면과 원형등을 단 가는 지주, 끝창 | 웹 철골 지주와 Metal 굵은 각기둥 대신 조명 지주와 바깥 흰 구조 기둥 구분. 하층 계단 미대조 |
| 104 파라다이스시티 | [2019-04-25 승강장](https://commons.wikimedia.org/wiki/File:StationParadiseCity.jpg) | 검은 원주 아래 노란 받침, 원형등과 두 화면, 천창 아래 은색 문 상자의 파란 방향판 | 웹 철골 지주·Metal 황색 상단 띠 각기둥과 다름. 직선 유도선 외에 문 쪽 분기와 천창 검토 |
| 105 워터파크 | [15:26 통로](https://t1.daumcdn.net/cfile/tistory/997C54425A40A8DA38) · [끝창](https://t1.daumcdn.net/cfile/tistory/992D54425A40A8DC1C) · [천장](https://t1.daumcdn.net/cfile/tistory/99E256395A40A8DC14) · [방문기](https://platfrom.tistory.com/entry/워터파크역인천) | 워터파크 난간판과 벤치, 지주 사이로 꺾이는 유도선. 용유 방향판 아래 문이 끝난 뒤에도 창과 난간이 이어짐 | 웹 일반 지붕과 Metal 열린 하늘 대신 천창·끝창 검토. ‘용유’는 행선지이지 촬영역이 아님 |
| 106 용유 | [15:57 승강장](https://t1.daumcdn.net/cfile/tistory/99A0C14F5B53E6631C) · [2016 외경](https://commons.wikimedia.org/wiki/File:Yongyu_Maglev_Station.jpg) | 문 위 용유→워터파크, 두 화면 뒤 노란 출구판, 왼쪽 난간 앞에서 갈라지는 유도선과 가로보 | 웹 경사 지붕·Metal 열린 측면과 달리 통로 위까지 보와 표시기가 이어짐. 종단 선로는 화면 밖 |
