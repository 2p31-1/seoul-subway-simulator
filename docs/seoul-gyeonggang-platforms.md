# 경강선 곤지암~여주 지상역의 승강장 지붕

[지붕 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/gyeonggang-canopy.ts)은 곤지암, 신둔도예촌, 이천, 부발, 세종대왕릉, 여주의 승강장 지붕과 기둥, 바닥의 짙은 판석, 고객대기실을 만든다. 삼동과 경기광주는 선로까지 덮는 큰 지붕이 있어 [기존 모형](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/gyeonggang.ts)을 쓴다. 의자, 역명판, 행선판, 안전문, 계단은 공용 승강장 모델이다.

여섯 역의 지붕은 같은 형식이다. 승강장 가운데를 따라 굵은 보가 지나가고, 그 보에서 휘어진 갈비보가 양쪽으로 올라간다. 그래서 천장은 가운데가 가장 낮고 바깥쪽이 높다. 천장은 골이 진 짙은 회갈색 판이며 그 아래로 밝은 중도리가 선로와 나란히 놓인다. 기둥은 밝은 원기둥이고 옆에 반짝이는 빗물관이 붙어 있다.

| 역 | 사진에서 확인한 차이 | 근거 |
|---|---|---|
| 곤지암 | 상아색 보. 계단 양옆은 기둥이 두 줄이다. 바닥에 짙은 판석이 엇갈려 놓인다. | [2020년 승강장](https://commons.wikimedia.org/wiki/File:20200725_%EA%B3%A4%EC%A7%80%EC%95%94%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 신둔도예촌 | 바닥을 가로지르는 짙은 띠가 일정하게 되풀이된다. | [승강장과 연결 통로](https://elecs.tistory.com/193), [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/sindundoyechon) |
| 이천 | 흰 보와 흰 대기실, 바닥의 짙은 띠. | [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/icheon) |
| 부발 | 때가 탄 베이지색 보. 해 질 녘 사진 한 장만 보고 갈색으로 칠했다가 낮 사진 세 장에 맞춰 밝혔다. 대기실은 옅은 살구색 판이다. 기둥 밑은 둥근 판이 아니라 네모난 회색 마감이다. | [승강장](https://commons.wikimedia.org/wiki/File:%EB%B6%80%EB%B0%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png) |
| 세종대왕릉 | 붉은 벽판의 대기실. 창이 허리 높이에서 이어진다. | [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/sejongdaewangneung) |
| 여주 | 섬식 승강장이라 기둥이 끝까지 두 줄이다. 붉은 대기실이 승강장 가운데에 있다. 기둥 밑은 부발과 같은 네모 마감이다. | [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/yeoju) |

도면은 구하지 못했다. 다음 값은 사진 속 안전문, 표지, 사람 크기로 추정했다. 높이는 레일 윗면 기준이다.

- 가운데 천장 4.98 m, 가장 높은 곳 6.0 m
- 기둥 간격 약 7.3 m, 갈비보 간격 그 3분의 1
- 대기실 높이 2.95 m, 길이 5.6 m(여주 7.2 m). 승강장 안에서의 위치도 추정이다.

지붕의 이음매와 골은 형상으로 만들지 않고 색으로만 나타냈다.

## 신둔도예촌의 절개지

[신둔도예촌 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/sindun.ts)은 땅을 파낸 자리에 놓인 역을 따로 만든다. 사진에서 확인한 것은 다음과 같다.

- 승강장 양쪽에 돌무늬 옹벽이 서고, 그 위로 풀과 나무가 자란 비탈이 이어진다.
- 대합실은 선로 위를 가로지른다. 승강장에서 계단과 에스컬레이터로 올라간다.
- 승강장 뒤 옹벽은 자연석을 본뜬 밝은 회색 콘크리트다. 돌 하나가 0.4×0.34 m쯤 된다고 역명판 크기에 견주어 추정했고, 무늬는 사진을 쓰지 않고 따로 그렸다. 큰 역명판은 매달지 않고 이 벽에 붙인다.
- 대합실 지붕은 은색이며 완만하게 휘었다. 길 쪽에는 유리 정면과 승강기 탑, 항아리 모양 조형물이 있다.

근거는 [외관](https://commons.wikimedia.org/wiki/File:Shindun-Doyechon_Station_Panorama.jpg)과 위 표의 승강장 사진이다. 레일 높이 80.0 m, 옹벽 높이와 비탈 폭, 대합실 크기는 추정이다. 이전 모형은 레일을 땅보다 6.5 m 높은 90.5 m에 두었다. 절개지가 되도록 [역 높이](../native/metal/src/port/data/height.json)와 [앞뒤 구간의 높이점](../native/metal/src/port/data/tunnel-dips.json)을 함께 낮췄다. 길 쪽 조형물의 무늬와 매장은 만들지 않았다.

맞이방 상판이 덮는 30 m에는 승강장 지붕이 없다. 운전실 영상에서 지붕이 상판 앞에서 끊기고, 상판 밑 승강장 쪽은 크림색 판, 선로 위에는 짙은 보가 지난다. 상판 밑 등은 상판에 매단 것으로 추정했다.

[신둔도예촌 검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/sindun-station.test.mjs)는 옹벽과 대합실이 차량, 전차선 공간을 침범하지 않는지 확인한다.

[검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/gyeonggang-canopy.test.mjs)는 두 방향에서 지붕의 높낮이, 기둥과 대기실의 간격, 지붕 부재의 범위를 확인한다. 차량 공간은 [지상역 검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/open-station.test.mjs)가 확인한다.

## 지하역

[지하역 자료](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/gyeonggang.ts)는 판교, 성남, 이매, 초월의 벽, 기둥, 천장, 등을 정한다. 벽과 천장을 그리는 코드는 [공용 지하역 마감](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/fitout.ts)이다.

| 역 | 사진에서 확인한 모습 | 근거 |
|---|---|---|
| 판교 | 흰 벽판 위아래로 회색 석재 띠, 흰 원기둥 | [2024년 승강장](https://commons.wikimedia.org/wiki/File:20240429_%EA%B2%BD%EA%B0%95%EC%84%A0_%ED%8C%90%EA%B5%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역명판](https://commons.wikimedia.org/wiki/File:20240429_%EA%B2%BD%EA%B0%95%EC%84%A0_%ED%8C%90%EA%B5%90%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 성남 | 흰 벽판, 굵은 흰 원기둥과 바닥의 회색 원판, 십자로 놓인 등 | [2024년 승강장](https://commons.wikimedia.org/wiki/File:20240330_%EA%B2%BD%EA%B0%95%EC%84%A0_%EC%84%B1%EB%82%A8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [답사](https://m.blog.naver.com/digmon2001/223415192415) |
| 이매 | 벽판 사이에 회색 세로 띠, 화강석 바닥 | [역명판](https://commons.wikimedia.org/wiki/File:20240429_%EA%B2%BD%EA%B0%95%EC%84%A0_%EC%9D%B4%EB%A7%A4%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/imae) |
| 초월 | 벽 아래 회색 띠, 계단 옆의 짙은 초록 타일 기둥 | [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/chowol), [답사](https://elecs.tistory.com/195) |

판교와 이매는 두 선로 사이에 긴 콘크리트 벽이 서고 군데군데 틈으로 맞은편 승강장이 보인다. 운전실 영상에서 확인했다. 벽 길이(판교 8.2 m, 이매 7.2 m)와 간격(9.6 m, 9 m)은 추정이다.

지하 네 역의 승강장은 열차보다 길다. 경강선은 6량 기준으로 지어 4량이 다닌다. 운전실 영상에서 침목 간격(0.6 m)으로 화각을 구해 재면, 초월은 정차한 열차 앞에서 승강장 끝까지 40~50 m쯤 남는다. 지하역은 도면이 없어 지상역 지도 길이와 같은 144 m로 두었고, 정차 위치를 가운데로 잡은 것은 추정이다. 판교는 이보다 길 수 있다.

지하역 선로 위는 안전문 바로 위부터 천장까지 막은 콘크리트 면과 세로 이음이 있는 평평한 콘크리트 판이다. 초월, 이매, 판교 영상에서 확인했고 성남은 같은 형식으로 보았다. 판의 높이 6.04 m는 공용 단면 값이며, 초월 출구 장면으로 어림한 높이와 비슷하다.

초월은 승강장만 덮인 역이다. 운전실 영상에서 곤지암 쪽 승강장 끝 바로 뒤로 바깥 빛이 들어와, 터널 끝을 정차 위치에서 141 m가 아니라 약 75 m로 당겼다. 이 거리는 영상으로 어림한 값이다.

건너편 선로 쪽 승강장의 전광판과 방면판은 반대 방향 열차를 알린다. 전광판은 그날 시간표에서 맞은편으로 오는 열차 가운데 이 역에 서는 다음 열차를 찾고, 시간표가 없는 운행에서는 종점 이름만 띄운다. 신분당선, 수인분당선, 경강선, GTX-A의 지하역과 용인경전철에 같게 적용했다([전광판](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/board.ts), [검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/board-arrivals.test.mjs)).

지하역 바닥은 천장 등이 또렷이 비치는 윤 나는 석재로 그린다([성남](https://m.blog.naver.com/digmon2001/223415192415), [이매](https://m.blog.naver.com/qkrtmdwns0x/222698195042), [초월](https://m.blog.naver.com/qkrtmdwns0x/220820286597) 답사 사진). 역명판 아래 의자 두 개, 음료 자판기와 보관함, 안내 게시판은 분당선 지하역과 같은 모형이고 자리와 간격은 어림한 공통값이다.

네 역 모두 안전문 위에 파란 띠가 있고 벽에 파란 타원 역명판이 붙는다. 벽판 크기, 기둥 간격과 굵기, 천장 높이는 문과 역명판에 견주어 추정했다. 판교와 이매의 계단 옆 구조와 성남의 에스컬레이터 배치는 공용 모델이다.

삼동 기둥은 옅은 청록색 원기둥에 검은 굽을 둘렀고 지붕 안쪽은 짙은 갈색이다. 기둥 위에서는 같은 색의 굵은 보가 양쪽으로 휘며 퍼진다([원기둥](https://sta.nuttari.net/overseas/korea/gyeonggang/samdong), [천장](https://m.blog.naver.com/qkrtmdwns0x/220820281134)). 경기광주 가운데 72 m는 낮은 지붕과 가운데 기둥을 걷어 두 선로를 덮는 트러스 아치가 승강장에서 바로 보인다([사진](https://m.blog.naver.com/qkrtmdwns0x/222900369882)). 양 끝의 낮은 지붕 구간과 아치 구간의 경계는 추정이다.

지상역 안전문의 띠도 회색에서 파란색으로 고쳤다. 삼동, 경기광주, 곤지암, 신둔도예촌, 이천, 세종대왕릉의 승강장 사진에서 확인했고, 부발과 여주는 같은 형식으로 보고 맞췄다.

[대피선 난간](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/loop-rail.ts)은 곤지암 승강장의 바깥쪽과 부발 판교 방면 승강장의 바깥쪽에 안전문 대신 스테인리스 난간을 세우고 그 뒤에 점자 줄을 잇는다. [곤지암](https://sta.nuttari.net/overseas/korea/gyeonggang/gonjiam)과 [부발](https://sta.nuttari.net/overseas/korea/gyeonggang/bubal) 답사 사진을 따랐다. 부발의 여주·충주 방면 승강장은 [양쪽 모두 안전문](https://commons.wikimedia.org/wiki/File:%EB%B6%80%EB%B0%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png)이라 그대로 두었다. 곤지암은 한쪽 승강장 사진만 있어 맞은편도 같다고 보았다. 난간 한 칸의 길이와 높이는 사진 추정이다.

## 지상역 바닥과 승강기

지상역 점자판은 승강장을 따라 이어지지 않고 문 앞에만 주황색 조각으로 놓인다. [이천 답사 사진](https://sta.nuttari.net/overseas/korea/gyeonggang/icheon) 등 삼동·경기광주·신둔도예촌·이천·세종대왕릉 사진에서 확인했고, 나머지 지상역에도 같게 적용했다. 지하역인 판교와 이매는 점자 줄이 문 쪽으로 승강장을 따라 이어지고, 벽 쪽에는 줄이 없다. 승강장 바닥은 그늘에서 찍힌 사진의 화강석 색에 맞춰 회색으로 두었다. 승강기 탑은 흰 상자가 아니라 강철 틀에 뿌연 녹색 유리를 끼운 모양이다. 세종대왕릉은 승강기 앞면이 분홍 판이다. 탑의 크기와 자리는 추정이다. 초월역 계단 옆 기둥은 작은 녹색 모자이크 타일이고 천장에 같은 색 테가 있다.

지상역의 의자는 공용 좌석이 아니라 등받이 없는 나무 평상에 낮은 쇠 손잡이를 단 것이다. 경기광주, 부발, 여주 승강장 사진에서 확인했고 다른 지상역은 같은 것으로 보았다. 승강기 통은 속이 비치는 녹색 유리로 바꿨다. 경기광주, 세종대왕릉, 여주 사진이 근거이고 삼동, 곤지암, 신둔도예촌, 부발은 추정이다. 이천만 뿌연 유리다. 세종대왕릉은 틀이 녹색이다. 나가는 곳 표지는 주황빛 노랑 바탕이며(지하역 성남과 초월은 사진대로 레몬빛 노랑), 아래 대합실로 내려가는 역은 화살표가 아래를, 신둔도예촌은 위를 가리킨다. 곤지암·부발·여주에는 출구 번호를 함께 적는다.

곤지암과 여주의 지붕 기둥에는 역 이름을 한 글자씩 세로로 쓴 파란 역명판을 둘러 붙였다. 답사 사진에서 두 역만 확인했고, 신둔도예촌·이천·부발·세종대왕릉 기둥에는 보이지 않아 넣지 않았다. 높이 0.9 m와 붙은 자리는 사진에서 기둥 굵기와 견준 추정이다. 삼동역 큰 지붕의 안쪽은 답사 사진의 적갈색 골판에 맞췄다.

지상역 행선판은 화살표 바로 옆에 ‘경강선’ 원을 두고, 여러 역을 적을 때는 가까운 역을 화살표 쪽에 놓는다. 삼동, 곤지암, 신둔도예촌, 이천, 세종대왕릉, 여주의 답사 사진에서 순서를 확인했다. 부발의 판교 방면 글은 확인하지 못해 이웃 역과 같게 적었다. 경기광주 대기실은 민 회색 머리판과 네모 기둥 사이에 유리를 끼웠고, 초월 승강장 벽은 [블로그 사진](https://elecs.tistory.com/195)처럼 위쪽이 둥글게 천장으로 이어진다.

## 여주의 측선

[여주 측선 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/yeoju-yard.ts)은 북쪽 본선 바로 옆에 한 가닥을 더 놓는다. 도착 직전 운전실 영상(3,033초)에는 같은 높이의 자갈 바닥에 측선이 붙어 있고, 풀이 난 띠 너머로 또 한 가닥이 있다. 이전에는 가까운 측선이 차량 공간과 겹친다고 빠졌고 바깥 가닥만 옹벽 위에 떠 있었다. 본선에서 잰 거리(승강장 옆 4.1 m, 바깥 가닥 14 m)와 갈라지는 자리는 OpenStreetMap 선로에서 재었다. 풀밭 띠의 높이는 추정이다. [검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/yeoju-yard.test.mjs)는 두 방향에서 같은 쪽에 놓이는지, 지도에서 온 중복 선로가 빠지는지 확인한다.

## 역 사이의 다리와 선로 높이

역 사이는 판교에서 여주까지 이어지는 [운전실 영상](https://youtu.be/y1SC3C0GhiI)을 3초 간격으로 놓고 견주었다. 다리의 양 끝은 OpenStreetMap에서 읽어 [둑과 고가 자료](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/rail-ground.ts)에 넣었다. 승강장을 지나는 다리는 승강장 끝에서 나누었다.

[곤지암역의 바깥벽](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/gonjiam.ts)은 대피선 바깥에 선 긴 녹색 유리벽 둘과 양 끝의 문형으로 되어 있다. 유리벽은 입구 위에서 가장 낮고 끝으로 갈수록 높아지며, 노란 테두리를 두른 상아색 날개벽으로 끝난다. 양 끝에서는 판으로 싼 보와 파이프 격자가 네 선로를 건넌다. 운전실 영상 1311~1317초와 1377~1386초, 길에서 찍은 사진([역사 전경](https://commons.wikimedia.org/wiki/File:Gonjiam_stn_1.jpg), [답사](https://sta.nuttari.net/overseas/korea/gyeonggang/gonjiam))이 근거다. 전체 길이 144 m, 날개벽 높이 레일 위 13.4 m, 파이프 높이 9.6 m는 승강장 중심 간격과 화각으로 어림한 값이다. 유리벽이 가장 낮은 자리와 비탈의 정도도 사진 추정이다.

선로 높이는 측량값이 아니다. 두 역의 높이를 직선으로 이으면 초월→곤지암은 2.4 km가 땅 밑으로 내려가고 부발→세종대왕릉은 언덕보다 최대 18 m 낮아진다. 영상에서 고가와 들판이 보이는 자리와 64 m 간격 지형을 견주어 [중간 높이](../native/metal/src/port/data/tunnel-dips.json)를 어림했고, 기울기는 3%를 넘지 않는다. 초월역을 나선 뒤 실제 옹벽은 백여 미터에서 끝나지만 모형은 이 기울기 때문에 약 310 m까지 이어진다. OpenStreetMap의 고가는 정차 위치에서 약 200 m에 시작하고 모형은 330 m에 시작한다.

[초월 고가 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/chowol-viaduct.ts)은 흰 가로대 난간과 탑이 낮은 사장교를 만든다. 난간 높이, 탑의 간격과 높이, 케이블 수는 영상의 화각으로 어림했다. 신둔도예촌→이천의 굴 앞 약 200 m를 뺀 구간은 논 위의 둑이라 옹벽을 세우지 않는다. [검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/chowol-viaduct.test.mjs)는 두 방향의 다리 위치와 기울기를 본다.

[도로 밑 상자 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/road-boxes.ts)은 이천, 부발, 세종대왕릉 뒤에서 도로와 다른 선로 밑을 지나는 짧은 콘크리트 상자 네 곳을 만든다. 앞뒤 끝은 OpenStreetMap에서 읽었고, 안쪽 폭과 높이, 부발 상자의 기둥 간격, 옆 둑의 크기는 추정이다. 상자 안에서는 전차선을 천장에 매단다. 같은 모듈이 철길을 넘는 농로 육교도 세운다. 두 어깨가 비스듬한 콘크리트 틀이고 옆벽이 비탈 속으로 이어진다. 지도에 있는 길 셋(신둔도예촌 앞뒤, 부발과 세종대왕릉 사이. 영상 1673, 1752, 2590초)은 이미 그려진 상판 밑에 다리와 옆벽만 넣고, 지도에 없는 셋(2611, 2824, 2916초)은 굴 출구와 고가 끝을 지난 시각으로 자리를 나누어 상판까지 만든다. 지도에 없는 육교의 자리와 기울기, 모든 틀의 치수는 추정이다. [검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/road-boxes.test.mjs)는 벽과 기둥이 차량 공간에 들어오지 않는지 본다. 부발역 앞뒤의 초록 철망은 두 본선 옆에만 있고 측선이 갈라지는 구간에는 아직 없다.

[부발 앞 아치교 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/bubal-arch.ts)은 부발역 앞 도로를 건너는 다리에 안쪽으로 기운 주황색 아치 두 줄과 가로보를 세운다. 다리의 앞뒤 끝 222 m는 OpenStreetMap에서 읽었다. 아치 길이 72 m, 높이 13.4 m, 발 사이 간격은 영상 2262–2271초의 화각으로 어림했고, 가로보 세 개와 매단 줄의 수는 추정이다. 왼쪽 회색 방음벽은 다리 약 290 m 앞에서 시작하고, 다리 위에서는 가운데가 비치는 판으로 바뀐다. 오른쪽 판은 아치 가운데쯤부터 있다.

같은 모듈이 삼동역을 나선 뒤 첫 굴의 네모난 콘크리트 앞벽과 위 난간, 오른쪽 검은 옹벽을 만든다. 굴까지의 둑에는 낮은 짙은 망을 두르고, 왼쪽은 굴 앞 약 80 m에 회색 기둥 사이 투명판을 세운다. 영상 540–558초에서 확인한 것이며 치수는 어림이다. 투명판이 시작되는 자리 왼쪽 바깥에는 유리 승강기 탑이 서고, 파란 둥근 지붕을 덮은 계단이 역 쪽으로 내려간다. 같은 지붕의 통로가 투명판 바깥으로 38 m 이어져 두 번째 탑에 닿는다. 537–552초 화면에서 어림했으며, 두 번째 탑까지의 거리는 열차가 지나는 시간으로 구했다. [검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/bubal-arch.test.mjs)는 아치가 다리 안에 서고 건축한계 폭과 전차선을 비키는지 본다.

둑 가장자리의 가는 철선 울타리는 경강선 전체와 수인선 오목천~한대앞에서 뺐다. 두 구간의 운전실 영상에서 둑에는 풀과 덤불만 있고, 난간은 다리 위에만 있다.

## 역사 정면

[곤지암 공장 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/gonjiam-works.ts)은 곤지암역과 첫 굴 사이 왼쪽에 지도에 없는 공장 다섯 채와 상아색·주황색 물류 건물을 세운다. 운전실 영상 1440~1461초에서 순서와 색을 확인했다. 자리는 지도에 있는 다리의 끝과 굴 입구를 지나는 시각에서 나누었고, 크기와 뒤쪽 모습은 추정이다. 건물의 글자와 상표는 옮기지 않았다. [검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/gonjiam-works.test.mjs)는 선로에서 9.5 m 넘게 떨어지는지, 양방향에서 한자리에 서는지 본다.

[둑길 덤불 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/bank-scrub.ts)은 자갈 턱 바깥부터 땅 높이를 따라 덤불을 심고, 이천 뒤 도로 상자 앞의 왼쪽과 세종대왕릉 뒤 굴 앞의 양쪽에 낮은 콘크리트 턱과 깎은 비탈을 세운다. 운전실 영상 2226~2253초와 2796~2850초에서 확인했다. 초월 고가를 지나 굴 앞까지의 왼쪽은 턱 없이 산비탈이 자갈 옆까지 내려온다(1206~1212초). 세종대왕릉과 여주 사이의 굴을 나온 뒤에는 오른쪽 비탈이 먼저, 왼쪽 비탈이 두 번 이어진다(2904~2931초). 비탈 위에는 키 큰 나무가 선다. 이천 앞(2022~2043초), 부발과 세종대왕릉 사이의 육교 둘레(2583~2616초), 세종대왕릉 뒤 두 상자 사이(2820~2840초)도 깎은 비탈이다. 덤불의 빽빽한 정도와 키, 비탈의 길이와 높이(6.5~13 m)는 추정이다. 논 위 고가와 역 구내, 방음벽 앞에는 심지 않는다. [검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/bank-scrub.test.mjs)는 두 선로를 비키는지, 양방향에서 같은 자리에 서는지 본다.

[정면 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/gyeonggang-fronts.ts)은 삼동, 경기광주, 이천, 부발, 세종대왕릉, 여주의 길 쪽 역사를 만든다. 건물이 놓인 자리와 길이는 OpenStreetMap 윤곽에서 읽었고, 배치와 색은 [답사 사진](https://sta.nuttari.net/overseas/korea/gyeonggang)과 블로그 사진에서 확인했다. 높이와 폭은 문과 창에 견준 추정이다.

| 역 | 사진에서 확인한 것 | 추정이거나 없는 것 |
|---|---|---|
| 곤지암 | 날개벽 위쪽의 파란 역명 글자, 출입구 앞의 굵은 연노랑 기둥과 매단 파란 판, 건물 양 끝 쪽의 네모난 흰 기둥 줄과 보도 | 연노랑 기둥 다섯 개와 간격 7 m, 흰 기둥 간격 8 m, 보도 폭 |
| 삼동 | 역명이 붙은 흰 띠, 주황 판이 섞인 황토색 벽, 초록 승강기 탑, 청록 빗버팀, 회색 금속 지붕, 1층 네모 기둥 | 뒤쪽 출입구도 같은 모양으로 놓았다. 주황 판의 자리 |
| 경기광주 | 가지를 뻗은 굵은 기둥 네 개와 깊은 흰 처마, 돌벽의 반원 창, 둥근 현관, 흰 살에 매단 역명 | 반원 창의 수와 크기, 간판 기둥 자리 |
| 이천 | 모서리가 둥근 옅은 놋쇠빛 건물, 낮은 유리 통로, 빗금 창이 난 항아리 모양 건물, 문 옆의 금색 날개, 지붕 위 역명 | 빗금 창의 수와 자리. 앞마당 조형물은 없다 |
| 부발 | 푸른 유리벽 위의 긴 주황 처마, 역명 글자가 붙은 베이지 판벽, 왼쪽 주황 틀과 발코니, 네모난 조형물 | 왼쪽 낮은 건물의 깊이 |
| 세종대왕릉 | 왼쪽으로 길게 나온 짙은 지붕과 V자 기둥, 황갈색 판벽, 붉은 문틀, 붉은색과 파란색이 번갈아 선 오른쪽 벽 | 글자 타일은 색만 옮겼다 |
| 여주 | 유리 띠와 흰 띠가 번갈아 감긴 둥근 건물, 갈색 아래층과 뒤로 물린 흰 위층, 출입구 두 곳 | 창의 수. 앞마당 조형물과 안내소는 없다 |

앱에서는 두 역을 웹과 다르게 고쳤다. 곤지암의 역명은 초월 쪽 끝의 날개벽에만 있다(부발 쪽 끝 사진에는 글자가 없다). 신둔도예촌은 뒷면에도 이천 쪽 끝에 유리 승강기가 있고, 항아리 조형물은 앞면 승강기 앞에 선다.

초월은 앱에만 길 쪽 역사가 있다(`native/metal/src/port/scene/stations/chowol_hall.rs`). 승강장은 땅속에 있고 그 위에 은색 금속판 역사가 선다. 흰 원기둥 네 개가 선 굽은 개구부, 민트색 차양과 1번 출구 문, 좁은 세로창, 파란 역명 글자, 광주 쪽 끝의 초록 유리와 2번 출구, 계단과 경사로, 버스 정류장으로 가는 덮인 길, 파란 기둥 간판을 [1번 쪽 정면](https://commons.wikimedia.org/wiki/File:Chowol_Station_Panorama.jpg), [2번 출구](https://commons.wikimedia.org/wiki/File:Chowol_Station_Exit_2.jpg), [답사 사진](https://sta.nuttari.net/overseas/korea/gyeonggang)에서 읽었다. 건물 윤곽은 OpenStreetMap 584256550이다. 높이, 창 간격, 덮인 길의 자리는 추정이고 선로 뒤쪽 면은 사진이 없어 민무늬 판으로 두었다. 2번 출구로만 걸어 들어갈 수 있다.

여섯 역의 문 위 파란 판과 길가 기둥 간판도 사진을 따랐다. 앞마당 포장의 범위와 버스 정류장 자리는 추정이다. [검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/gyeonggang-fronts.test.mjs)는 양방향에서 건물이 선로를 비키는지, 역명이 길 쪽을 보는지, 이천의 두 건물 순서가 맞는지 본다.

## 역 앞마당

`native/metal/src/port/scene/stations/plaza.rs`가 역 앞의 버스 차로, 주차장, 보도와 그 위의 연석, 점자 띠, 가로수, 등, 꽃 화분, 버스 차양, 세워 둔 차를 놓는다. 자료는 `scripts/seoul/plazas.py`가 OpenStreetMap(ODbL)에서 뽑은 `data/plazas.json`이고, 모두 지도의 절대 좌표라 열차의 방향과 상관없이 한자리에 있다. 경강선 신둔도예촌, 이천, 세종대왕릉, 여주, 부발, 곤지암, 삼동, 경기광주와 수인선 월곶, 소래포구, 인천논현, 연수, 송도, 달월, 사리가 들어 있다.

- 지도에서 온 것: 차로의 가운데 선과 모양, 주차장 윤곽, 보행 광장, 주차 통로.
- 사진에서 온 것: 포장의 색과 무늬(신둔도예촌 보랏빛 회색, 이천 황토색과 벽돌색, 여주 밝은 판석, 세종대왕릉 짙은 판석과 밝은 띠, 경기광주와 연수 장밋빛 블록), 짙은 차양, 팔이 둘인 등, 청동색 화분, 둥근 의자를 두른 나무.
- 추정: 차로 폭(양방향 6 m, 일방통행 3.8 m), 보도가 끝나는 자리, 나무와 등의 간격, 주차 칸의 배치와 세워 둔 차, 차양의 정확한 자리와 크기.
