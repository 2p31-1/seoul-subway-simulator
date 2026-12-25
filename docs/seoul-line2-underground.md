# 2호선 지하 승강장

2호선 지하역은 구간마다 벽 재료가 다르다. 을지로 구간은 벽돌형 타일, 잠실에서 방배 사이는 큰 판과 테라초 바닥, 신정지선은 정사각 연두 타일이 많다. 역마다 사진을 보고 벽, 바닥, 기둥을 나누었다. 지상역은 [고가역 문서](seoul-elevated-platforms.md), 노선 공용 치수는 [지하 승강장 문서](seoul-underground-platforms.md)에 있다.

## 값의 근거

| 구분 | 내용 |
|---|---|
| 사진에서 확인 | 벽 재료와 색, 띠의 순서, 기둥의 모양과 재료, 바닥 무늬, 역명판의 형식 |
| 사진에서 추정 | 띠의 높이, 붙임기둥의 폭과 간격, 기둥 지름, 바닥 타일 크기. 높이 0.52 m인 역명판과 0.2 m 타일을 자로 삼았다 |
| 공용 모델 | 승강장 폭과 길이, 안전문, 조명, 계단, 의자, 선로 쪽 구조 |
| 확인하지 못함 | 한쪽 방면 사진만 있는 역의 반대편 벽. 이런 역은 양쪽을 같게 두었다 |

벽 무늬는 `native/metal/src/port/data/wall-patterns.json`, 바닥과 기둥은 `native/metal/src/port/data/platform-finish.json`에 한 줄씩 있다. 바닥 무늬는 `src/scene/stations/line2-finish.ts`가 그린다. 사진은 읽는 데만 썼고 게임 자료에 넣지 않았다.

## 바닥 종류

| 이름 | 크기 | 쓰는 역 |
|---|---|---|
| `terrazzo` | 0.4 m, 잔돌이 보임 | 신당, 한양대, 잠실나루, 잠실, 삼성, 선릉, 역삼, 교대, 서울대입구, 신림, 신도림, 합정, 홍대입구, 용두, 신설동, 도림천, 양천구청, 신정네거리 |
| `quarry` | 0.24 m 정사각, 넓은 어두운 줄눈 | 시청(청회색), 을지로입구, 아현(황갈색) |
| `pavers` | 0.3 × 0.1 m 벽돌을 어긋나게 깖, 회색 | 강남 |
| `small` | 0.15 m, 어두운 줄눈 | 5호선 영등포구청 |
| `square` | 0.3 m, 어두운 줄눈 | 5호선 을지로4가, 왕십리, 광나루, 거여 |
| `octagon` | 0.2 m 팔각과 작은 네모 | 을지로4가, 충정로 |
| `steps` | 0.1 m, 갈색과 베이지색을 엮음 | 영등포구청 |

을지로4가, 삼성, 선릉, 서울대입구, 홍대입구는 안전문 위의 등만 끊이지 않는 한 줄이고 나머지 등은 짧게 떨어져 있다(`edgeStrip`). 시청(2721, 2969), 신림(774, 2808), 충정로(16, 23993)의 등은 선로를 따라 달리고, 방배(4603, 18749)와 영등포구청(2651, 2855)은 선로를 가로지르며, 서초(744, 3149)는 네모 판이다. 앞의 값과 달라 사진 원장을 다시 보고 앱에서 고쳤다. 등의 줄 수와 간격은 공용 값이다. 신림은 사진이 두 장뿐이다.

나머지 역은 공용 화강석 바닥을 쓴다. 바닥 색은 역마다 승차위치 발판을 찍은 답사 사진 40장을 나란히 놓고 맞추었다. 을지로3가, 상왕십리, 왕십리, 봉천, 구로디지털단지는 회색 돌이다. 잠실새내는 답사 사진에서 검은 회색으로 보았으나, 백색을 맞춘 승강장 사진 네 장(765, 2970, 4188, 28761)이 모두 옅은 베이지라 앱에서 고쳤다. 신정네거리는 옅은 녹색 바닥을 분홍색 돌 띠가 가로지른다. 조명 색이 사진마다 달라 색은 근삿값이다.

## 천장

지하역 천장은 승강장 바닥에서 3.3 m에 걸린 밝은 판이다. 사진에서 안전문 문짝(약 2.1 m)과 기둥의 폭과 높이를 견주어 어림했다. 값은 [방 모양 자료](seoul-platform-form.md)에 있고, 선로 위는 전선 자리만큼 높게 둔다. 안전문을 따라서는 등이 한 줄로 이어진다.

- 낙성대는 벽 위쪽이 짧게 휘어 천장으로 이어지고, 이대는 두 승강장 사이의 벽이 크게 휜다. 까치산 신정지선 승강장도 벽에서 천장으로 휜다.
- 아현은 짙은 갈색, 충정로는 회색 널판이 승강장을 가로지른다. 널 폭은 공용 무늬이다.
- 동대문역사문화공원, 잠실, 종합운동장, 역삼, 홍대입구, 신설동은 안전문 머리와 천장 사이에 자주색 판이 있다.
- 종합운동장은 기둥 안쪽 천장 판이 파랗고, 등이 달린 자리만 밝은 띠이다.
- 양천구청은 천창이 있는 높은 지붕이라 낮추지 않았다. 삼성은 2026년 사진에서 천장을 뜯고 고치는 중이라 고치기 전 모습으로 두었다.

## 역별 근거

| 역 | 반영한 모양 | 사진 |
|---|---|---|
| 201 시청 | 섬식, 붉은 벽돌을 감은 굵은 네모 기둥 두 줄, 1호선 환승 계단 앞의 둥근 벽돌 기둥과 파란 띠, 청회색 정사각 타일 바닥. 선로 건너편 벽은 붉은 벽돌에 녹색 띠 | [1](https://commons.wikimedia.org/wiki/File:20250515_2%ED%98%B8%EC%84%A0_%EC%8B%9C%EC%B2%AD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 202 을지로입구 | 흰 정사각 타일에 녹색 세 단 띠와 흩어진 연두 타일, 황갈색 정사각 타일 바닥 | [1](https://commons.wikimedia.org/wiki/File:20260801_%EC%9D%84%EC%A7%80%EB%A1%9C%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 203 을지로3가 | 크림색 벽돌형 타일에 파란 물결 줄, 초록 무리, 주황 줄이 섞임. 녹색 테두리의 네모 역명판 | [1](https://blog.hamatokotan.com/station/kr/euljiro3ga/) [2](https://m.blog.naver.com/qkrtmdwns0x/222866324926) |
| 204 을지로4가 | 옅은 녹색 벽돌형 타일, 크림색 붙임기둥, 녹색 띠 위의 보라색 띠, 팔각 무늬 바닥 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-204-Euljiro-4ga-station-platform-20181122-082334.jpg) [2](https://commons.wikimedia.org/wiki/File:204euljiro4ga.jpg) |
| 205 동대문역사문화공원 | 베이지색 큰 판과 파란 사선 그림 | [1](https://commons.wikimedia.org/wiki/File:20250802_2%ED%98%B8%EC%84%A0_%EB%8F%99%EB%8C%80%EB%AC%B8%EC%97%AD%EC%82%AC%EB%AC%B8%ED%99%94%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [2](https://commons.wikimedia.org/wiki/File:20250515_2%ED%98%B8%EC%84%A0_%EB%8F%99%EB%8C%80%EB%AC%B8%EC%97%AD%EC%82%AC%EB%AC%B8%ED%99%94%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 206 신당 | 크림색 벽돌형 타일, 녹색 띠 위의 갈색 띠, 베이지색 테라초 바닥 | [1](https://commons.wikimedia.org/wiki/File:Seoul-metro-206-Sindang-station-platform-20181122-085852.jpg) |
| 207 상왕십리 | 흰 큰 판, 기둥 없음 | [1](https://commons.wikimedia.org/wiki/File:20260716_%EC%83%81%EC%99%95%EC%8B%AD%EB%A6%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [2](https://commons.wikimedia.org/wiki/File:%EC%83%81%EC%99%95%EC%8B%AD%EB%A6%AC%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 208 왕십리 | 베이지색 큰 판 | [1](https://m.blog.naver.com/qkrtmdwns0x/222624363301) |
| 216 잠실 | 청록색 판 벽과 줄지은 청록 네모 기둥, 테라초 바닥 | [1](https://commons.wikimedia.org/wiki/File:20260801_2%ED%98%B8%EC%84%A0_%EC%9E%A0%EC%8B%A4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5_%28%EC%99%B8%EC%84%A0%EC%88%9C%ED%99%98%29.jpg) |
| 217 잠실새내 | 외선은 위 베이지·아래 회색 돌판, 녹색 테두리의 네모 역명판 | [1](https://commons.wikimedia.org/wiki/File:20210626_%EC%9E%A0%EC%8B%A4%EC%83%88%EB%82%B4%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) [2](https://commons.wikimedia.org/wiki/File:20250721_%EC%9E%A0%EC%8B%A4%EC%83%88%EB%82%B4%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) [3](https://commons.wikimedia.org/wiki/File:20250721_%EC%9E%A0%EC%8B%A4%EC%83%88%EB%82%B4%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 218 종합운동장 | 옅은 회색 판, 흰 판을 두른 둥근 기둥 줄 | [1](https://commons.wikimedia.org/wiki/File:20250705_2%ED%98%B8%EC%84%A0_%EC%A2%85%ED%95%A9%EC%9A%B4%EB%8F%99%EC%9E%A5%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 219 삼성 | 가운데 한 줄로 선 흰 둥근 기둥. 선로 건너편 벽은 회녹색 가로 골판. 게임은 큰 판으로 단순하게 그린다 | 운전실에서 찍은 영상의 화면 |
| 220 선릉 | 흰 벽돌형 타일, 녹색 띠 위의 노란색 띠, 캡슐 역명판. 세로로 긴 역명판은 기둥에 있음(1207, 2084, 2723) | [1](https://commons.wikimedia.org/wiki/File:20250513_2%ED%98%B8%EC%84%A0_%EC%84%A0%EB%A6%89%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 221 역삼 | 옅은 녹회색 벽돌형 타일 | [1](https://commons.wikimedia.org/wiki/File:20250705_역삼역_역명판.jpg) |
| 222 강남 | 흰 작은 육각 타일(`hex`) 벽에 역명판 높이에서 한 번 꺾이는 남색 띠, 녹색 띠 위의 캡슐 역명판. 승강장 끝으로 갈수록 남색이 넓어져 끝에서는 벽 전체가 남색이다. 한쪽 끝만 사진으로 보았고 반대쪽 끝도 같다고 두었다 | [1](https://commons.wikimedia.org/wiki/File:Ggnmsta01.jpg) [2](https://commons.wikimedia.org/wiki/File:Ggnmsta04.jpg) |
| 223 교대 | 흰 벽돌형 타일, 녹색 띠 위의 주황색 띠 | [1](https://m.blog.naver.com/qkrtmdwns0x/222786859692) |
| 224 서초 | 회색 큰 판에 노랑·분홍·크림색 세로 띠 | [1](https://commons.wikimedia.org/wiki/File:224_seocho_01.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-224-Seocho-station-platform-20181121-140806.jpg) |
| 225 방배 | 어긋나게 붙인 베이지색 큰 판과 붉은 벽돌 기둥 | [1](https://commons.wikimedia.org/wiki/File:Q488239_Bangbae_A01.JPG) [2](https://commons.wikimedia.org/wiki/File:20260516_%EB%B0%A9%EB%B0%B0%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 226 사당 | 옅은 회갈색 벽돌형 타일, 승강장 전체에 늘어선 굵은 흰 원기둥 | [1](https://commons.wikimedia.org/wiki/File:20230413_2%ED%98%B8%EC%84%A0_%EC%82%AC%EB%8B%B9%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) [2](https://commons.wikimedia.org/wiki/File:20240916_2%ED%98%B8%EC%84%A0_%EC%82%AC%EB%8B%B9%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 227 낙성대 | 흰 큰 판 | [1](https://commons.wikimedia.org/wiki/File:20250723_%EB%82%99%EC%84%B1%EB%8C%80%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 228 서울대입구 | 가운데 한 줄로 선 흰 둥근 기둥, 벽돌형 타일 위에 비스듬한 주황색 띠 | 운전실에서 찍은 영상의 화면 |
| 229 봉천 | 가운데 한 줄로 선 둥근 기둥. 흰 기둥 사이에 하늘색 바탕에 분홍색이나 노란색 세로 띠를 칠한 기둥이 섞임. 칠한 기둥이 셋에 하나라는 간격은 추정이다. 옅은 갈색 벽돌형 타일 | 운전실에서 찍은 영상의 화면 |
| 230 신림 | 베이지색 벽돌형 타일. 흰 판을 두른 둥근 기둥(`panel`)이 가운데 한 줄로 섬. 2018년까지는 갈색과 베이지색 세로 줄무늬였음 | 2251, 2253, 774. 옛 줄무늬는 1242와 운전실에서 찍은 영상의 화면 |
| 234 신도림 | 어긋나게 붙인 흰 세로 타일을 두른 둥근 기둥이 승강장 가운데 한 줄로 섬. 기둥 둘레와 기둥 사이, 승강장을 가로지르는 검은 돌 띠. 흰 틀 안전문 | [1](https://commons.wikimedia.org/wiki/File:20250713_2%ED%98%B8%EC%84%A0_%EC%8B%A0%EB%8F%84%EB%A6%BC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [2](https://commons.wikimedia.org/wiki/File:20250713_%EB%8C%80%EB%A6%BC%EC%97%AD%EB%B0%A9%EB%A9%B4_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 235 문래 | 흰 큰 판, 기둥 없음 | [1](https://commons.wikimedia.org/wiki/File:20260627_%EB%AC%B8%EB%9E%98%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) [2](https://commons.wikimedia.org/wiki/File:20260627_%EB%AC%B8%EB%9E%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 236 영등포구청 | 남색 작은 육각 타일(`hex`)과 흰 세로 띠, 보라색 띠, 갈색·베이지색 타일을 엮은 바닥 | [1](https://commons.wikimedia.org/wiki/File:20250510_2%ED%98%B8%EC%84%A0_%EC%98%81%EB%93%B1%ED%8F%AC%EA%B5%AC%EC%B2%AD%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) [2](https://commons.wikimedia.org/wiki/File:20260627_2%ED%98%B8%EC%84%A0_%EC%98%81%EB%93%B1%ED%8F%AC%EA%B5%AC%EC%B2%AD%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 238 합정 | 크림색 세로 타일 벽 앞에 흰 둥근 기둥 줄, 녹색 띠 위의 주황색 띠, 테라초 바닥 | [1](https://commons.wikimedia.org/wiki/File:20250802_2%ED%98%B8%EC%84%A0_%ED%95%A9%EC%A0%95%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) [2](https://commons.wikimedia.org/wiki/File:238_Hapjeong_Station_Line_2_Platform_20240630_102415.jpg) |
| 239 홍대입구 | 가운데 한 줄로 선 흰 둥근 기둥, 베이지색 테라초 바닥 | [1](https://commons.wikimedia.org/wiki/File:20250801_2%ED%98%B8%EC%84%A0_%ED%99%8D%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 240 신촌 | 크림색 정사각 타일과 갈색 붙임기둥 | [1](https://commons.wikimedia.org/wiki/File:20230624_2%ED%98%B8%EC%84%A0_%EC%8B%A0%EC%B4%8C%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 241 이대 | 선로 건너편 벽과 두 승강장 사이의 벽이 위에서 휘어 천장으로 이어짐. 흰 판 사이에 분홍색과 노란색 판, 녹색 띠 | 운전실에서 찍은 영상의 화면 |
| 242 아현 | 크림색 벽돌형 타일, 황갈색 정사각 타일 바닥 | [1](https://commons.wikimedia.org/wiki/File:20260718_%EC%95%84%ED%98%84%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 243 충정로 | 밝은 회갈색 세로 타일을 두른 둥근 기둥, 팔각 무늬 바닥 | [1](https://commons.wikimedia.org/wiki/File:20250801_2%ED%98%B8%EC%84%A0_%EC%B6%A9%EC%A0%95%EB%A1%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 211-3 용두 | 흰 큰 판 | [1](https://commons.wikimedia.org/wiki/File:Yongdu_Station_20241102_002.jpg) |
| 234 신도림 (신정지선) | 흰 큰 판, 짙은 회색 바닥 띠, 나무 긴 의자, 검은 틀 안전문. 벽 앞에 놓인 승강장이라 순환선의 섬식 승강장과 나누어 만든다 | [1](https://commons.wikimedia.org/wiki/File:Q43298_Sindorim_A04.JPG) [2](https://commons.wikimedia.org/wiki/File:234_Sindorim_Branch_Station_Sign.JPG) |
| 234-1 도림천 | 흰 정사각 타일에 연두색 띠 두 줄 (안전문 설치 전) | [1](https://commons.wikimedia.org/wiki/File:234-1dorimcheon.jpg) |
| 234-2 양천구청 | 옅은 연두색 정사각 타일 (안전문 설치 전) | [1](https://commons.wikimedia.org/wiki/File:234-2yangcheonguoffice.jpg) |
| 234-3 신정네거리 | 연두색 정사각 타일과 붉은 돌 붙임기둥 | [1](https://commons.wikimedia.org/wiki/File:234-3sinjeongnegeori.jpg) [2](https://commons.wikimedia.org/wiki/File:Seoul-metro-234-3-Sinjeongnegeori-station-sign-20181121-102128.jpg) |
| 234-4 까치산 | 연두빛 크림색 타일, 보라색 띠, 위쪽의 흰 판 | [1](https://commons.wikimedia.org/wiki/File:20250405_2%ED%98%B8%EC%84%A0_%EA%B9%8C%EC%B9%98%EC%82%B0%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |

## 선로 사이 기둥

운전실에서 찍은 영상에서 상대식 역 스물한 곳(202~208, 216~218, 220~227, 235, 238, 240)의 두 선로 사이에 넓은 콘크리트 기둥이 이어진다. 5·6호선에 쓰던 기둥을 그대로 쓴다. 영등포구청역에서도 같은 기둥을 확인해 넣었다. 합정역 기둥은 올리브 녹색이다. 실제 기둥은 더 넓다.

을지로입구, 상왕십리, 잠실새내, 종합운동장, 선릉, 역삼, 사당, 낙성대, 문래역 기둥에는 둥근 역명판이 붙어 있다(`roundel`). 녹색 테두리 안에 역 번호와 역명, 영문을 쓴 판이며, 기둥 두 개마다 하나씩 단다. 신정지선 양천구청역의 회색 기둥과 신정네거리역의 연두색 기둥에도 같은 역명판이 있다. 신도림역 신정지선은 승강장 건너 기둥 줄까지 사진으로 확인했다. 그 너머 반대편 승강장의 모습은 확인하지 못해 같은 형태로 두었다. 역명판의 크기와 간격은 화면에서 추정했다.

아현역은 기둥 대신 황갈색 벽이 두 선로를 가른다(`pierShape: "wall"`). 녹색 띠와 가로 줄눈은 영상에서 보이는 순서대로 놓았다.

## 신림선

2022년에 개통한 신림선 열한 역은 규격이 같다. 벽은 옅은 회백색 법랑 판이고, 역명판을 따로 달지 않고 판 한 장에 남색 번호와 역명, 앞뒤 역을 인쇄했다. 안전문은 흰 틀이며 노란 점자블록은 문 앞에만 있다.

- 벽과 역명: [대방](https://commons.wikimedia.org/wiki/File:20220528_%EC%8B%A0%EB%A6%BC%EC%84%A0_%EB%8C%80%EB%B0%A9%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [서울지방병무청](https://commons.wikimedia.org/wiki/File:20220531_%EC%84%9C%EC%9A%B8%EC%A7%80%EB%B0%A9%EB%B3%91%EB%AC%B4%EC%B2%AD%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [보라매병원](https://commons.wikimedia.org/wiki/File:20220531_%EB%B3%B4%EB%9D%BC%EB%A7%A4%EB%B3%91%EC%9B%90%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [서원](https://commons.wikimedia.org/wiki/File:20220529_%EC%84%9C%EC%9B%90%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [관악산](https://commons.wikimedia.org/wiki/File:Gwanaksan_station_S411.jpg)
- 안전문과 바닥: [샛강](https://commons.wikimedia.org/wiki/File:20240901_%EC%8B%A0%EB%A6%BC%EC%84%A0_%EC%83%9B%EA%B0%95%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5%28%EA%B4%80%EC%95%85%EC%82%B0%EC%97%AD_%EB%B0%A9%EB%A9%B4%29.jpg), [대방](https://commons.wikimedia.org/wiki/File:20260628_%EC%8B%A0%EB%A6%BC%EC%84%A0_%EB%8C%80%EB%B0%A9%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [당곡](https://commons.wikimedia.org/wiki/File:20220531_%EB%8B%B9%EA%B3%A1%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [관악산](https://commons.wikimedia.org/wiki/File:Gwanaksan_station_platform.jpg)
- 신림역은 섬식이고 흰 판을 두른 굵은 원기둥이 있다. [승강장](https://commons.wikimedia.org/wiki/File:20250817_%EC%8B%A0%EB%A6%BC%EC%84%A0_%EC%8B%A0%EB%A6%BC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)
- 보라매공원역 상행 승강장은 바깥쪽에도 안전문이 있다([사진](https://commons.wikimedia.org/wiki/File:20230404_%EB%B3%B4%EB%9D%BC%EB%A7%A4%EA%B3%B5%EC%9B%90%EC%97%AD_%EC%83%81%ED%96%89_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg)). 게임에는 아직 안쪽 문만 있다.

### 신림선 굴

역 사이는 두 선로가 말굽 모양 굴 하나를 함께 쓴다. 두 선로 가운데에 난간이 달린 점검 통로가 이어진다. 역 앞뒤와 역 사이 일부는 네모난 굴이며, 경계에는 막음벽이 있다. 굴의 단면과 구간은 운전실에서 찍은 영상으로 추정했고, 실제 도면으로 확인한 값이 아니다. 고무차륜 노선이라 천장의 전차선 걸이는 없다.

## 대합실

배치는 [지하 대합실](seoul-concourse.md)과 같고, 역마다 다른 모습은 `concourse.json`의 값과 [`line2_halls.rs`](../native/metal/src/port/scene/stations/line2_halls.rs)가 맡는다. 벽 무늬는 `hall-patterns.json`에 노선을 `K2 hall`로 적은 줄이고, 거리는 개찰구에서 잰다. 번호는 실사 사진 원장의 번호이다. 무늬의 재료와 색, 순서는 사진에서 보았고, 대합실 안의 자리와 크기는 모두 추정이다.

| 역 | 사진에서 본 것 | 사진 |
|---|---|---|
| 시청 | 붉은 벽돌 원기둥, 작은 돌을 둥글게 돌려 깐 바닥 | 30529, 32813, 24544 |
| 을지로입구 | 흰 타일 벽의 두 단 녹색 띠와 비스듬한 연두 띠 | 31649, 31650, 37660 |
| 을지로3가 | 승강장과 같은 색 벽돌 무늬, 스테인리스 원기둥 | 31643, 33482, 29689 |
| 을지로4가 | 크림 벽돌 사이의 회색 돌벽, 스테인리스 원기둥 | 32831, 40211, 30541 |
| 동대문역사문화공원 | 베이지 판벽의 갈색 세로 줄 | 40200, 40202, 40203 |
| 왕십리 | 베이지 판 원기둥, 회색 광택 바닥 | 30487, 32759, 40088 |
| 잠실새내 | 개찰구 뒤와 나가는 곳 사이의 나무 그림 벽, 아래쪽이 회색인 벽, 둥근 짙은 받침을 두른 굵은 기둥 | 23560, 31751, 29775, 37903 |
| 종합운동장 | 흰 줄로 나뉜 파란 천장 판, 가로줄로 그린 운동선수(승강장에도 있음), 회색 세로 판, 빨간 기둥 하나 | 35193, 39189, 3543, 3839, 30192 |
| 선릉 | 갈색 돌 바닥의 짙은 휜 띠, 네모 기둥 | 28327, 20708 |
| 강남 | 흰 육각 타일의 남색 꺾인 줄 | 31951 |
| 서초 | 세 단으로 엇갈린 파스텔 세로 줄 기둥, 회색 벽의 파스텔 세로 띠 | 27810, 38838, 38836 |
| 방배 | 베이지 판벽 사이의 벽돌, 베이지 원기둥 | 32173, 38823, 38825 |
| 낙성대 | 흰 판벽 위쪽에 흩어진 연두 조각 | 31685, 31686 |
| 서울대입구 | 흰 타일 벽의 비스듬한 주황 띠 | 38417, 38419, 28336 |
| 봉천 | 분홍과 하늘색 줄무늬 기둥, 개찰구 옆의 파란 사람 그림 | 24735, 31997 |
| 신림, 홍대입구 | 천장의 초록 판과 꺾인 초록 띠 | 24583, 28559, 29379, 33266 |
| 문래 | 비스듬한 연두와 회색 틈 줄, 파란 바탕의 흰 꽃 그림 | 31482, 37125 |
| 영등포구청 | 남색과 흰색이 번갈아 서는 육각 타일 벽 | 38061, 38068, 24365 |
| 충정로 | 회색 세로 타일 벽과 원기둥의 짙은 띠, 나무색 천장 | 31654, 37676, 33488 |

운동선수, 춤추는 사람, 나무, 꽃 그림은 실제 도안을 베끼지 않고 자세와 모양을 새로 그렸다. 서초 기둥 줄의 순서, 낙성대 조각의 자리, 홍대입구 띠의 길도 새로 정한 것이다.

### 승강장과 대합실의 시설

역마다의 시설은 구간별 파일이 맡는다: `line2_euljiro.rs`(시청~왕십리), `line2_teheran.rs`(잠실~교대), `line2_gwanak.rs`(서초~신림), `line2_sinchon.rs`(문래~충정로와 신정지선). 무엇이 있는지는 사진에서 보았고, 크기와 자리, 개수는 추정이다. 출구 계단의 벽은 한 출구의 사진을 양쪽 출구에 함께 썼다.

| 역 | 넣은 것 | 사진 |
|---|---|---|
| 을지로입구 | 승강장 벽의 세로 골 스테인리스 기둥, 역명판 뒤의 비스듬한 녹색 띠 | 2629, 25572, 2732, 28258 |
| 을지로3가, 을지로4가 | 대합실 계단 뒤 벽의 벽돌 바둑무늬와 적갈색 무늬 | 29691, 31642, 32830, 32831 |
| 신당 | 위가 벌어진 넓은 크림 판 기둥. 실제로는 벽에서 떨어져 있음 | 248, 25344, 26694 |
| 잠실 | 청록 판 아치. 실제로는 뚫려 있음 | 27544, 4182 |
| 잠실새내, 역삼, 강남, 교대 | 출구 계단 벽의 무늬 | 23561, 32179, 31951, 31935 |
| 종합운동장 | 노란 기둥, 나가는 곳 옆 안내 벽판 | 4647, 32326, 39186 |
| 서초 | 승강장의 파스텔 줄무늬 기둥, 대합실의 물결 그림 | 28762, 27811, 32177 |
| 방배, 서울대입구 | 안내 화면 판과 팔각 안내기 | 18749, 28336, 773 |
| 사당 | 천장의 옅은 녹색 막대 | 31219, 41881, 31217 |
| 낙성대 | 녹색 유리 판과 나무 울타리 | 37752 |
| 문래 | 나무와 의자, 기둥의 줄무늬 띠 | 37124, 37126 |
| 영등포구청 | 갈색과 크림색이 섞인 벽돌 | 38066 |
| 홍대입구 | 계단 위의 접힌 초록 판 | 31196, 31197 |
| 이대 | 연두 원통 천장과 바닥 원판 | 29903, 33612 |
| 아현 | 두 선로 사이 벽의 역명판, 널판 천장, 점무늬 판 | 3110, 25350, 32550, 32551 |
| 도림천, 양천구청, 신정네거리 | 대합실 천장의 널판, 골판 띠, 초록 격자 | 25309, 46248, 25658 |
| 까치산 | 녹색 띠 위의 보라 띠, 화강석 기둥 | 2827, 2885, 25310 |

## 남은 차이

- 백색을 맞춘 사진 색과 앱의 값을 견준 결과, 본선과 두 지선의 305개 값 가운데 104개는 사진들의 퍼짐 안에 들었다. 셋은 고쳤고(잠실새내 바닥, 홍대입구 천장, 신촌 벽 타일), 198개는 사진이 세 장이 안 되거나 밝기만 달라 판단하지 못했다. 한양대(209) 벽은 분홍·흰·황갈 벽돌이 섞였는데 앱은 한 색이다. 등 방향을 사진에서 가리지 못한 종합운동장, 삼성, 선릉, 강남, 봉천, 신도림, 용두, 양천구청은 그대로 두었다.
- 이대역 두 승강장 사이의 벽은 흰색 바탕에 연두색 판만 섞었다. 사진 속 분홍색 판과 통로 안쪽의 마감은 넣지 않았다([1](https://commons.wikimedia.org/wiki/File:Ehwst03.jpg), [2](https://commons.wikimedia.org/wiki/File:241ehwawomansuniv.jpg)).
- 시청역 대합실 안쪽 벽과 사당역 승강장 벽의 벽돌 아치는 얕은 벽감이다. 실제로는 통로와 계단으로 열린다. 아치의 자리와 크기는 추정이다(746, 5606, 25998, 24544, 32813).
- 이대역 대합실 벽 아래의 대리석(38284, 38287)과 문래역 대합실의 물레(37125)는 넣었지만 자리와 크기는 추정이다. 역삼역 기둥의 벽등(25964)도 자리는 추정이다. 문래역의 나무와 의자(37124)도 자리는 추정이다.
- 병기 역명에 들어가는 회사와 병원 이름은 일부러 뺐다.
