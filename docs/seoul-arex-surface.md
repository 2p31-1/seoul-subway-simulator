# 공항철도 지상역 다섯 곳

계양(A06), 검암(A07), 청라국제도시(A071), 영종(A072), 운서(A08)의 지붕, 승강장, 역사를 역마다 따로 그린다. 코드는 [`src/scene/stations`](https://github.com/2p31-1/seoul-subway-simulator/tree/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations)의 `arex*.ts`에 있다. 사진은 저장소에 두지 않고 출처만 적는다.

자료의 등급은 세 가지다.

- **실측**: OpenStreetMap의 외곽선과 선형. 좌표는 공항 방면 선로를 기준으로 진행 방향 `t`, 오른쪽 `q`로 바꿔 쓴다.
- **사진 추정**: 사진에서 읽은 모양, 색, 간격, 높이. 치수표나 도면으로 확인하지 못했다.
- **공용 모델**: 다른 역과 함께 쓰는 물건. 이 역의 실물과 다를 수 있다.

| 역 | 실측 | 사진 추정 | 공용 모델 |
|---|---|---|---|
| 계양 | 두 노선 역사의 외곽(OSM 94974929, 94974934), 광장(226270554) | 완만한 아치 지붕, 안쪽 승강장 끝을 따라가는 채광창, 흰 판을 두른 굵은 기둥, 원통 탑 두 개와 흰 간판 벽 | 승강장안전문 구조, 계단 |
| 검암 | 역사 외곽(95171824)과 정면 차양 범위(917759500) | 섬식 승강장 두 개를 한 번에 덮는 둥근 지붕, 나뭇가지 기둥, 솟은 금속 지붕 두 장과 그 사이 유리, 물결 차양 | 승강장안전문 구조, 계단 |
| 청라국제도시 | 승강장 지붕 범위(1219947009), 경명대로(503705327, 503705328), 역사 외곽(289176177)과 1번 출구(3408263980), 출구 앞 보도(932904658, 932904659)와 버스 길(300536452, 556739664) | 바깥으로 들린 지붕, 짝을 이룬 루버, 큰길을 건너는 통로, 쐐기 모양 유리 역사 | 승강장안전문 구조, 계단 |
| 영종 | 역사와 고속도로 횡단 통로의 외곽(448456918), 고가도로 선형(316533258, 316533283, 316533289) | 가운데로 기우는 지붕, 청록 외벽과 통로, 노란 유리 역사, 녹색 거더의 높이 | 승강장안전문 구조, 계단 |
| 운서 | 역사 외곽(95169558), 1번 출구 계단(795856005), 2번 출구(8236377497)와 지하 통로(1107949641) | 광장으로 내려앉는 금속 지붕, 휘어진 관 기둥, 부푼 흰 천장, 낮은 입구 | 승강장안전문 구조, 계단 |

운서역의 역사 지붕은 승강장 지붕의 천창 가까이에서 시작해 광장으로 완만하게 내려온다(사진 42749, 24754). 운서역 앞에는 황갈색과 분홍 돌판에 회색 띠를 두른 광장이 있고 양옆에 소나무가 선다. 역 이름은 아치 오른쪽 지붕 위에 서 있다(사진 20268, 24754, 40813, 46911). 고속도로 건너편에는 벽돌 광장과 지하 통로 입구가 있다. 초록 유리 지붕이 활처럼 내려가고 옆에 유리 승강기가 선다(19214, 25262). 건너편 입구는 지도의 2번 출구 자리에 있고, 광장에서 역을 바라볼 때 승강기가 오른쪽이다. 지도에는 두 광장의 외곽이 없어 크기는 추정이다. 지하 통로 안은 만들지 않았다. 코드는 [`arex-unseo-plaza.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/arex-unseo-plaza.ts)에 있다.

청라국제도시역의 역사는 경명대로 남쪽에 있다. 광장에서 역을 바라보면 높이 들린 끝이 왼쪽(영종 쪽)이고 지붕은 오른쪽(검암 쪽)으로 내려간다(사진 27322, 27508, 42748). 1번 출구 앞에서 광장까지는 선로와 직각으로 지붕 덮인 길이 나 있고 버스 길 두 줄에서 끊긴다(26625, 27300). 역사의 자리와 길이는 지도 외곽선을 따랐고, 꺾인 정면은 곧게 폈다. 통로가 건너는 자리는 승강장 계단에 맞춘 추정이다.

승강장 바닥은 공용 석재 무늬에 역마다 [승강장 조사](seoul-station-survey.md)의 색을 쓴다. 운서에는 안전문과 나란한 노란 유도 띠가 있다(사진 확인, 문에서 떨어진 거리는 추정). 운서 바닥은 회색 화강석이고 짙은 띠가 가로지른다(사진 확인, 색 값은 추정).

검암역 남쪽의 녹색 유리벽 사옥과 유리 원통은 [`arex-town.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/arex-town.ts)가 그린다. 자리와 크기는 공용 건물 자료의 값이고, 유리의 색과 층 나눔은 사진을 보고 정했다.

계양역에서 서울 쪽으로 약 250 m 떨어진 곳에서는 장제로 고가가 선로 위를 지난다(OSM 309944035와 사진 확인). 상판은 레일 위 약 11 m로 두었다(추정). 예외 규칙은 [`arex-road.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/arex-road.ts)에 있다.

계양역 공항 쪽 끝에는 건넘선이 하나 있다. 공항행 선로에서 서울행 선로로 넘어간다. 2024년 4월 사진 두 장([2000호대](https://commons.wikimedia.org/wiki/File:AREX_2000%2C_Gyeyang_%2820240407%29_%2854219624992%29.jpg), [1000호대](https://commons.wikimedia.org/wiki/File:AREX_1000%2C_Gyeyang_%2820240407%29_%2854219624927%29.jpg))에서 확인했다. 어느 쪽 끝인지는 서울행 열차가 오른쪽 선로로 들어오는 모습과 좌측통행으로 가렸다. 승강장 끝에서 16 m 떨어진 자리와 길이 50 m는 추정이다. 코드는 [`tunnel-links.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/tunnel-links.ts)에 있다.

나머지 건넘선은 OSM 선로에서 옮겼다. 거리는 역 가운데에서 인천공항2터미널 쪽을 +로 잰 값이다.

| 역 | 자리(m) | OSM way | 비고 |
| --- | --- | --- | --- |
| 서울역 | +210~+250, +252~+292 | [717933089](https://www.openstreetmap.org/way/717933089), [1212198787](https://www.openstreetmap.org/way/1212198787) | 지도의 길이가 20 m 안팎이라 40 m로 늘림(추정) |
| 계양 | -116~-195 | [226245406](https://www.openstreetmap.org/way/226245406) | 서울 쪽 끝 |
| 검암 | +1,010~+1,065 | [227332891](https://www.openstreetmap.org/way/227332891) | 역과 떨어진 홑 건넘선 |
| 영종 | -228~-277 | [627050955](https://www.openstreetmap.org/way/627050955) | 지도는 -202~-251. 대피선 분기기와 겹치지 않게 26 m 옮김 |
| 인천공항1터미널 | -178~-228, +246~+293 | [627050966](https://www.openstreetmap.org/way/627050966), [627050967](https://www.openstreetmap.org/way/627050967), [627050972](https://www.openstreetmap.org/way/627050972), [627050973](https://www.openstreetmap.org/way/627050973) | 앞뒤에서 두 줄씩 엇갈림 |
| 인천공항2터미널 | -399~-486 | [627050981](https://www.openstreetmap.org/way/627050981) | |

땅속 구간의 지도 자리는 측량값이 아니라 수십 m 어긋날 수 있다.

선로를 가로지르는 전차선 빔은 격자가 아니라 이음매가 있는 둥근 강관 하나다. 기둥도 둥근 강관이고 빔보다 조금 높이 솟는다. 영종과 검암의 사진에서 확인했고 굵기는 추정이다. 코드는 [`catenary.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/catenary.ts)의 `tubePortal`이다.

## 알고 있는 차이

- 게임은 이 구간의 선로를 지면보다 6.5 m 높게 둔다. 청라와 영종 역사의 높이는 이 선로에 맞춰 늘렸다.
- 검암, 영종, 디지털미디어시티의 일반열차는 안쪽 두 선로에 선다. OSM의 선로와 승강장 번호를 따랐고, 영종은 2번 승강장에 선 열차 사진, 검암은 바깥 4번이 KTX 타는 곳인 사진으로 확인했다. 디지털미디어시티는 지도만 근거다. 지도에서 온 바깥쪽 대피선은 역이 그리는 것과 겹치므로 뺀다(`arex_mapped_siding`).
- 영종의 섬식 승강장 폭은 7 m다. OSM에서 바깥 두 선로 사이가 25 m인 것에 맞췄다. 다른 섬식 역은 9 m를 쓴다.
- 영종 고가의 높이는 측량값이 아니다. 통로 지붕을 피하고 양쪽 끝에서 지면으로 내려오게 정했다.
- 계양의 인천1호선 승강장은 공항철도 화면에서 겉모양만 있다. 인천1호선 화면은 거꾸로 이 역사를 같은 자리에 세우고 승강장을 자세히 그린다.

## 사진

운영사 누리집의 내부 사진에는 다른 회사의 거리 사진 표시가 있어 근거로 쓰지 않았다. 외관 사진만 참고했다.

- 계양: [승강장 2025-07](https://commons.wikimedia.org/wiki/File:20250702_%EA%B3%B5%ED%95%AD%EC%B2%A0%EB%8F%84_%EA%B3%84%EC%96%91%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A53.jpg), [넓힌 승강장](https://commons.wikimedia.org/wiki/File:AREX-Gyeyang_Stn-Platform-Expended-2.jpg), [승강장](https://commons.wikimedia.org/wiki/File:AREX_gyeyang_station_platform.jpg), [정면](https://commons.wikimedia.org/wiki/File:IRTC-Gyeyang_Station-Under_Construction.JPG), [차양](https://commons.wikimedia.org/wiki/File:%EA%B3%84%EC%96%91%EC%97%AD.JPG), [역 안내의 외관 사진](https://www.airportrailroad.com/train/normal/info/060/0)
- 검암: [승강장 2025-07](https://commons.wikimedia.org/wiki/File:20250703_%EA%B2%80%EC%95%94%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [승강장과 정면](https://m.blog.naver.com/digmon2001/50186611934), [역 안내의 외관 사진](https://www.airportrailroad.com/train/normal/info/070/0)
- 청라국제도시: [승강장](https://commons.wikimedia.org/wiki/File:%EC%B2%AD%EB%9D%BC%EA%B5%AD%EC%A0%9C%EB%8F%84%EC%8B%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [통로](https://commons.wikimedia.org/wiki/File:%EC%B2%AD%EB%9D%BC%EA%B5%AD%EC%A0%9C%EB%8F%84%EC%8B%9C%EC%97%AD_%ED%86%B5%EB%A1%9C.jpg), [승강장 2022-07](https://commons.wikimedia.org/wiki/File:Cheongna_International_City_Station_20220701_011.jpg), [간판 벽](https://commons.wikimedia.org/wiki/File:Cheongna_International_City_Station_20220701_018.jpg), [옆모습](https://commons.wikimedia.org/wiki/File:Cheongna_International_City_Station_20220701_020.jpg), [역 안내의 외관 사진](https://www.airportrailroad.com/train/normal/info/075/0)
- 영종: [승강장, 통로, 고가, 역사](https://m.blog.naver.com/digmon2001/220671895132), [버스 정류장 쪽](https://m.blog.naver.com/digmon2001/221785169782)
- 운서: [승강장 2026](https://commons.wikimedia.org/wiki/File:Unseo_station_platform_2026.jpg), [승강장](https://commons.wikimedia.org/wiki/File:AREX-Unseo_Station-Platform.JPG), [입구 2022](https://commons.wikimedia.org/wiki/File:Unseo_Station_in_2022.jpg), [승강장과 계단](https://sta.nuttari.net/overseas/korea/arex/unseo), [항공 사진](https://www.airportrailroad.com/train/normal/info/080/0)
