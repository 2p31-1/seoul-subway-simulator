# 공항철도 지하역

서울역(A01), 공덕(A02), 홍대입구(A03), 디지털미디어시티(A04), 마곡나루(A042), 공항화물청사(A09), 인천공항1터미널(A10), 인천공항2터미널(A11)의 마감을 역마다 따로 적는다. 값은 [`arex-underground.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/arex-underground.ts), 그리는 코드는 [`fitout.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/fitout.ts)에 있다. 김포공항(A05)은 9호선과 섬을 함께 쓰므로 `gimpo-transfer.ts`에 남아 있다. 지상역은 [따로 적었다](seoul-arex-surface.md).

공항철도 승강장은 만나는 노선 가운데 가장 아래에 있다. 역 설명에서 확인한 층은 다음과 같다. 층의 차례만 확인했고 미터 값은 모두 추정이다. 엇갈리는 두 굴의 레일이 7 m 넘게 떨어지도록 정했다.

| 역 | 층 | 모형의 레일 깊이(땅에서) |
|---|---|---|
| [공덕](https://itwiki.kr/w/%EA%B3%B5%EB%8D%95%EC%97%AD) | 지하 5층, 다른 노선보다 아래 | 39 m |
| [홍대입구](https://itwiki.kr/w/%ED%99%8D%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD) | 지하 4층(2호선은 지하 2층) | 29 m |
| [디지털미디어시티](https://itwiki.kr/w/%EB%94%94%EC%A7%80%ED%84%B8%EB%AF%B8%EB%94%94%EC%96%B4%EC%8B%9C%ED%8B%B0%EC%97%AD) | 지하 3층(6호선은 지하 2층) | 22 m |
| [마곡나루](https://itwiki.kr/w/%EB%A7%88%EA%B3%A1%EB%82%98%EB%A3%A8%EC%97%AD) | 지하 3층(9호선은 지하 2층) | 24.5 m |

김포공항에서 위아래 두 층으로 갈라진 선로는 마곡나루 쪽 650 m에서 같은 높이가 되고, 나란한 5호선의 굴보다 아래로 지난다. 이 높이도 추정이다.

아래는 모두 **사진 추정**이다. 안전문 구조, 전광판의 글, 계단의 치수는 **공용 모델**이다. 도면으로 잰 값은 없다.

| 역 | 천장과 조명 | 벽, 기둥, 바닥 |
|---|---|---|
| 서울역 | 안전문 위 한 줄 등, 가운데 쪽 가로등 | 가는 세로 골이 난 굵은 회백색 원기둥, 짙은 점판암 바닥, 나무를 얹은 돌 의자 |
| 공덕 | 문을 따라 한 줄 등, 통로에 세로로 놓인 짧은 등 두 줄 | 짙고 옅은 세로 줄무늬 돌벽, 가는 세로 골이 난 굵은 원기둥(지름 2 m), 짙은 바닥 |
| 홍대입구 | 안전문 위 한 줄 등, 2.7 m마다 선로 방향 두 가닥 등 세 줄 | 회색 돌벽, 짙은 바닥, 기둥 없음 |
| 디지털미디어시티 | 한 줄 등과 가로등, 기둥 줄 옆의 이어진 간접등 | 골 진 굵은 원기둥(지름 1.8 m), 짙은 바닥, 기둥 옆 붉은 자판기(자리는 추정) |
| 마곡나루 | 한 줄 등, 둥근 등, 정사각 등 | 천장으로 둥글게 이어지는 베이지 벽과 짙은 띠, 밝은 바닥 |
| 공항화물청사 | 한 줄 등과 둥근 등, 벽 위 간접등 | 골 진 회색 띠에 끼운 역명판, 돌 의자, 짙은 띠를 두른 밝은 바닥 |
| 인천공항1터미널 | 6.4 m 높이의 격자 콘크리트 천장, 서울 쪽 33 m는 유리 격자 볼트 | 천장에 닿지 않는 금속 환기통, 밝은 바닥, 맞은편 직통열차 승강장과 굵은 기둥 줄 |
| 인천공항2터미널 | 짧은 가로등 | 흰 타일 원기둥, 밝은 바닥 |

## 대합실

서울역, 공덕, 홍대입구, 디지털미디어시티, 마곡나루, 공항화물청사, 인천공항2터미널에 [공용 대합실](seoul-concourse.md)을 만든다. 진행 방향 앞쪽 계단만 32단으로 늘려 대합실에 잇고, 뒤쪽 계단은 예전처럼 끝에서 거리로 나간다. 색은 [`concourse.json`](../native/metal/src/port/data/concourse.json), 역마다 다른 모양은 [`own-halls.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/own-halls.ts)에 있다. 사진 번호는 조사 장부의 번호다.

- 서울역: 짙은 회색 바닥, 가로 이음 없이 세로 골만 난 굵은 회백색 원기둥, 흩어진 네모 등(18627, 25303). 주황색 직통열차 개찰구와 발권 창구는 만들지 않았다.
- 공덕: 검정과 회색의 세로 줄무늬 벽(24302, 24303)
- 홍대입구: 짙은 회색 벽과 바닥, 길게 이어지는 줄등(25880, 24863)
- 디지털미디어시티: 짙은 바닥, 옅은 원기둥, 회색 벽(43077)
- 마곡나루: 위로 퍼지는 흰 기둥과 바닥의 짙은 고리, 베이지 벽 위의 간접등(43722, 43724), 오른쪽 벽의 파란 타일에 흰·초록 나무가 늘어선 그림(43711; 실제로는 3·4번 출구 통로에 있음)
- 공항화물청사: 목에 골이 진 원기둥, 천장에 흩어진 작은 둥근 등과 가운데 긴 등 두 줄(24889), 비치는 밝은 바닥, 반달 모양 파란 안내 창구(24881, 40826)
- 인천공항2터미널: 이음 줄이 없는 흰 원기둥, 작은 둥근 등, 나무 살 천장, 빛나는 타원 지붕 아래 둥근 안내 창구(27372, 42752)

개찰구는 은색 긴 몸통 옆에 가로 구멍이 두 줄로 나 있고 위에 작은 판이 선다. 판은 서울역·홍대입구·공항화물청사가 노란색(25111, 24863, 33103), 공덕·디지털미디어시티가 흰색(24154, 27389), 마곡나루·인천공항2터미널이 파란색(43714, 27342)이다. 디지털미디어시티, 마곡나루, 인천공항2터미널은 앞면 아래쪽에도 같은 색 띠가 있다. 서울역부터 디지털미디어시티까지는 대합실 원기둥에도 세로 골이 있고 가로 이음이 없다(18627, 24863, 43077). 판의 크기와 등 사이 거리는 추정이다.

크기와 자리는 추정이다. 환승 통로는 없다.

## 알고 있는 차이

- 승강장 폭은 자료가 없어 상대식 5.8 m, 섬식 9 m를 쓴다. 공덕, 홍대입구, 공항화물청사는 사진의 안전문과 벽 사이를 보고 7.5 m로 넓혔다(사진 추정).
- 벽을 따라 이어지는 노란 유도 띠는 승강장 사진에 없어 그리지 않는다.
- 계단과 에스컬레이터는 역 가운데에서 바깥으로 오르는 두 곳으로 줄였다. 실제 수와 위치는 확인하지 못했다.
- 인천공항1터미널은 [`arex-terminal.ts`](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/arex-terminal.ts)가 그린다. 직통열차 승강장(가까운 선로에서 6~12 m)과 그 앞 선로의 자리는 OSM 선형에서 읽었다. 볼트의 자리, 길이, 높이는 사진 추정이다. 볼트의 뼈대는 1.4 m 간격의 빗살 두 층이고, 매듭끼리 짧은 사재로 이었다. 살 굵기와 간격, 레일에 걸린 트러스 점검대도 사진을 보고 어림한 값이다. 직통열차 승강장의 반대쪽 선로와 엘리베이터 탑은 만들지 않았다.
- 운영사 누리집의 내부 사진에는 다른 회사의 거리 사진 표시가 있어 근거로 쓰지 않았다.

## 사진

- 서울역: [승강장](https://commons.wikimedia.org/wiki/File:AREX-Seoul_Stn-Platform.jpg), [승강장 기둥](https://blog.hamatokotan.com/station/kr/seoulstation/), [직통열차 승강장](https://commons.wikimedia.org/wiki/File:%EC%A7%81%ED%86%B5%EC%97%B4%EC%B0%A8%EC%A0%84%EC%9A%A9_%EC%8A%B9%EA%B0%95%EC%9E%A5%28%EC%84%9C%EC%9A%B8%EC%97%AD%29.JPG)
- 공덕: [승강장](https://commons.wikimedia.org/wiki/File:A02_gongdeok_stn.jpg), [승강장 2019-10](https://commons.wikimedia.org/wiki/File:AREX-A02-Gongdeok-station-platform-20191021-062840.jpg), [기둥 역명판](https://commons.wikimedia.org/wiki/File:Q54272_Gongdeok_Station_A02.jpg)
- 홍대입구: [승강장](https://commons.wikimedia.org/wiki/File:AREX-Hongik_Univ_Stn-Platform.jpg), [연결 통로](https://commons.wikimedia.org/wiki/File:AREX-Hongik_Univ_Stn-transfer_passage.jpg), [벽 역명판](https://commons.wikimedia.org/wiki/File:Q54267_Hongik_Univ_A01.jpg), [승강장 2024](https://m.blog.naver.com/qkrtmdwns0x/223330340635)
- 디지털미디어시티: [승강장](https://commons.wikimedia.org/wiki/File:AREX-DMC_Stn-Platform.jpg), [안전문 2022-07](https://commons.wikimedia.org/wiki/File:Digital_Media_City_Station_20220701_007.jpg), [기둥 안내판](https://commons.wikimedia.org/wiki/File:%EB%94%94%EC%A7%80%ED%84%B8%EB%AF%B8%EB%94%94%EC%96%B4%EC%8B%9C%ED%8B%B0%EC%97%AD_%EA%B3%B5%ED%95%AD%EC%B2%A0%EB%8F%84.jpg)
- 마곡나루: [역명판 2026-07](https://commons.wikimedia.org/wiki/File:20260730_%EC%9D%B8%EC%B2%9C%EA%B3%B5%ED%95%AD%EC%B2%A0%EB%8F%84_%EB%A7%88%EA%B3%A1%EB%82%98%EB%A3%A8%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [승강장](https://m.blog.naver.com/digmon2001/221384337027)
- 공항화물청사: [1번 승강장](https://commons.wikimedia.org/wiki/File:AREX-Incheon_International_Airport_Cargo_Terminal_Stn-Platform_No_1-1.jpg), [2번 승강장](https://commons.wikimedia.org/wiki/File:AREX-Incheon_International_Airport_Cargo_Terminal_Stn-Platform_No_2-2.jpg), [2번 승강장 엘리베이터](https://commons.wikimedia.org/wiki/File:AREX-Incheon_International_Airport_Cargo_Terminal_Stn-Platform_No_2-1.jpg), [벽 역명판](https://sta.nuttari.net/overseas/korea/arex/incheon-intl-airport-cargo-terminal)
- 인천공항1터미널: [승강장](https://commons.wikimedia.org/wiki/File:AREX-Incheon-intl-airport-platform.jpg), [승강장 2018-09](https://commons.wikimedia.org/wiki/File:AREX-A10-Incheon-international-airport-terminal-1-station-platform-20180913-155552.jpg), [승강장 2024-03](https://commons.wikimedia.org/wiki/File:202403_AREX_Local_Platform_1%2C2_of_Incheon_International_Airport_Terminal_1_Station.jpg), [천장](https://sta.nuttari.net/overseas/korea/arex/incheon-intl-airport), 유리 볼트 [1](https://commons.wikimedia.org/wiki/File:AREX-IncheonInternationalAirport.jpg)·[2](https://commons.wikimedia.org/wiki/File:Incheonairport-arexstation-jpgver.jpg)·[3](https://commons.wikimedia.org/wiki/File:%40ICN_-_panoramio_%281%29.jpg), [직통열차 승강장](https://commons.wikimedia.org/wiki/File:Q54255_Incheon_International_Airport_A03.JPG)
- 인천공항2터미널: [승강장](https://commons.wikimedia.org/wiki/File:Q31178924_ICN_Terminal_2_02.jpg), [기둥 역명판 2018-11](https://commons.wikimedia.org/wiki/File:AREX-A11-Incheon-international-airport-terminal-2-station-sign-20181120-175312.jpg), [안전문 2018-11](https://commons.wikimedia.org/wiki/File:AREX-A11-Incheon-international-airport-terminal-2-station-sign-20181120-175300.jpg)

## 문 둘레

| 부분 | 모습 | 근거 |
| --- | --- | --- |
| 김포공항의 등과 표지 | 지하 4층 문 쪽 천장에 네모 판 등과 짧은 가로 등이 번갈아 놓이고 기둥 줄을 따라 긴 등이 이어진다. 공항철도 쪽 문 위에는 하늘색 행선판, 기둥에는 짙은 회색 판에 역 이름과 다음 역이 있다. 문에서 보아 지하 3층은 오른쪽(서울역), 지하 4층은 왼쪽(인천국제공항)을 가리킨다 | 사진 확인(18824, 41324, 4923, 5475, 2089, 41321, 2281, 24343). 등 사이 거리는 추정 |
| 점자판과 세모 | 문마다 노란 점자판 한 줄. 검은 세모 셋은 점자판과 문턱 사이 바닥에 있고 가운데만 문을 등진다. 마곡나루는 세모가 점자판 안에 있다 | 사진 확인(서울역, 홍대입구, 김포공항, 계양, 청라국제도시, 영종, 운서, 공항화물청사, 마곡나루). 나머지 역은 추정 |
| 문 위 띠(지하역) | 회색 판에 역명을 바로 인쇄. 이 역은 흰 글자, 양옆 역은 검은 글자, 파란 원 안의 역 번호 | 사진 확인(디지털미디어시티, 마곡나루, 김포공항, 인천공항1·2터미널). 김포공항 환승 승강장은 기존 방향 안내판을 그대로 쓴다 |
| 문 아래 띠 | 짙은 회색 띠에 노란 "발빠짐 주의" | 사진 확인(홍대입구, 마곡나루, 김포공항, 계양, 영종). 나머지 역은 추정 |

김포공항의 9호선 쪽도 세모가 점자판 밖에 있다(사진 확인). 점자판과 세모의 크기는 바닥 돌의 줄눈에 견주어 어림했다. 세모 안의 문 번호와 파란 휠체어 표시는 그리지 않았다.

## 도심 네 역의 시설 (앱)

[`arex_city_sites.rs`](../native/metal/src/port/scene/stations/arex_city_sites.rs)가 맡는다. 종류와 색은 사진에서 보았고 크기와 자리는 추정이다.

| 역 | 넣은 것 | 사진 |
|---|---|---|
| 서울역 | 흰 살창 상자, 기둥 줄의 긴 등, 주황과 빨강 기둥, 안내 화면, 직통열차 발매기 | 26714, 25303, 27434, 47396 |
| 공덕 | 기둥 사이 돌 의자, 빛나는 판, 휴지통, 자판기, 대합실의 벽 손잡이와 노선 판 | 25801, 19371, 28474, 24302 |
| 홍대입구 | 초록 산과 탈춤 벽화, 유리 엘리베이터, 밝기가 섞인 바닥 돌, 가로로 놓인 줄등, 주황 틀 창구 | 3072, 24916, 25880, 36552 |
| 디지털미디어시티 | 지도 판, 큰 광고등, 광고를 두른 기둥 | 24642, 43074, 43075 |

탈춤 벽화가 어느 방향 승강장에 있는지는 확인하지 못했다. 서울역의 직통열차 개찰구는 만들지 않았다.
