# 경강선 곤지암~여주 지상역의 승강장 지붕

[지붕 모듈](../src/scene/stations/gyeonggang-canopy.ts)은 곤지암, 신둔도예촌, 이천, 부발, 세종대왕릉, 여주의 승강장 지붕과 기둥, 바닥의 짙은 판석, 고객대기실을 만든다. 삼동과 경기광주는 선로까지 덮는 큰 지붕이 있어 [기존 모형](../src/scene/gyeonggang.ts)을 쓴다. 의자, 역명판, 행선판, 안전문, 계단은 공용 승강장 모델이다.

여섯 역의 지붕은 같은 형식이다. 승강장 가운데를 따라 굵은 보가 지나가고, 그 보에서 휘어진 갈비보가 양쪽으로 올라간다. 그래서 천장은 가운데가 가장 낮고 바깥쪽이 높다. 천장은 골이 진 짙은 회갈색 판이며 그 아래로 밝은 중도리가 선로와 나란히 놓인다. 기둥은 밝은 원기둥이고 옆에 반짝이는 빗물관이 붙어 있다.

| 역 | 사진에서 확인한 차이 | 근거 |
|---|---|---|
| 곤지암 | 상아색 보. 계단 양옆은 기둥이 두 줄이다. 바닥에 짙은 판석이 엇갈려 놓인다. | [2020년 승강장](https://commons.wikimedia.org/wiki/File:20200725_%EA%B3%A4%EC%A7%80%EC%95%94%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 신둔도예촌 | 바닥을 가로지르는 짙은 띠가 일정하게 되풀이된다. | [승강장과 연결 통로](https://elecs.tistory.com/193), [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/sindundoyechon) |
| 이천 | 흰 보와 흰 대기실, 바닥의 짙은 띠. | [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/icheon) |
| 부발 | 갈색으로 바랜 보. 다른 역보다 짙다. 대기실은 주황색이다. | [승강장](https://commons.wikimedia.org/wiki/File:%EB%B6%80%EB%B0%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png) |
| 세종대왕릉 | 붉은 벽판의 대기실. 창이 허리 높이에서 이어진다. | [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/sejongdaewangneung) |
| 여주 | 섬식 승강장이라 기둥이 끝까지 두 줄이다. 붉은 대기실이 승강장 가운데에 있다. | [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/yeoju) |

도면은 구하지 못했다. 다음 값은 사진 속 안전문, 표지, 사람 크기로 추정했다. 높이는 레일 윗면 기준이다.

- 가운데 천장 4.98 m, 가장 높은 곳 6.0 m
- 기둥 간격 약 7.3 m, 갈비보 간격 그 3분의 1
- 대기실 높이 2.95 m, 길이 5.6 m(여주 7.2 m). 승강장 안에서의 위치도 추정이다.

지붕의 이음매와 골은 형상으로 만들지 않고 색으로만 나타냈다.

## 신둔도예촌의 절개지

[신둔도예촌 모듈](../src/scene/stations/sindun.ts)은 땅을 파낸 자리에 놓인 역을 따로 만든다. 사진에서 확인한 것은 다음과 같다.

- 승강장 양쪽에 돌무늬 옹벽이 서고, 그 위로 풀과 나무가 자란 비탈이 이어진다.
- 대합실은 선로 위를 가로지른다. 승강장에서 계단과 에스컬레이터로 올라간다.
- 승강장 뒤 옹벽은 자연석을 본뜬 밝은 회색 콘크리트다. 돌 하나가 0.4×0.34 m쯤 된다고 역명판 크기에 견주어 추정했고, 무늬는 사진을 쓰지 않고 따로 그렸다. 큰 역명판은 매달지 않고 이 벽에 붙인다.
- 대합실 지붕은 은색이며 완만하게 휘었다. 길 쪽에는 유리 정면과 승강기 탑, 항아리 모양 조형물이 있다.

근거는 [외관](https://commons.wikimedia.org/wiki/File:Shindun-Doyechon_Station_Panorama.jpg)과 위 표의 승강장 사진이다. 레일 높이 80.0 m, 옹벽 높이와 비탈 폭, 대합실 크기는 추정이다. 이전 모형은 레일을 땅보다 6.5 m 높은 90.5 m에 두었다. 절개지가 되도록 [역 높이](../src/seoul/height.json)와 [앞뒤 구간의 높이점](../src/seoul/tunnel-dips.json)을 함께 낮췄다. 길 쪽 조형물의 무늬와 매장은 만들지 않았다.

[신둔도예촌 검사](../tests/sindun-station.test.mjs)는 옹벽과 대합실이 차량, 전차선 공간을 침범하지 않는지 확인한다.

[검사](../tests/gyeonggang-canopy.test.mjs)는 두 방향에서 지붕의 높낮이, 기둥과 대기실의 간격, 지붕 부재의 범위를 확인한다. 차량 공간은 [지상역 검사](../tests/open-station.test.mjs)가 확인한다.

## 지하역

[지하역 자료](../src/scene/stations/gyeonggang.ts)는 판교, 성남, 이매, 초월의 벽, 기둥, 천장, 등을 정한다. 벽과 천장을 그리는 코드는 [공용 지하역 마감](../src/scene/stations/fitout.ts)이다.

| 역 | 사진에서 확인한 모습 | 근거 |
|---|---|---|
| 판교 | 흰 벽판 위아래로 회색 석재 띠, 흰 원기둥 | [2024년 승강장](https://commons.wikimedia.org/wiki/File:20240429_%EA%B2%BD%EA%B0%95%EC%84%A0_%ED%8C%90%EA%B5%90%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역명판](https://commons.wikimedia.org/wiki/File:20240429_%EA%B2%BD%EA%B0%95%EC%84%A0_%ED%8C%90%EA%B5%90%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg) |
| 성남 | 흰 벽판, 굵은 흰 원기둥과 바닥의 회색 원판, 십자로 놓인 등 | [2024년 승강장](https://commons.wikimedia.org/wiki/File:20240330_%EA%B2%BD%EA%B0%95%EC%84%A0_%EC%84%B1%EB%82%A8%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [답사](https://m.blog.naver.com/digmon2001/223415192415) |
| 이매 | 벽판 사이에 회색 세로 띠, 화강석 바닥 | [역명판](https://commons.wikimedia.org/wiki/File:20240429_%EA%B2%BD%EA%B0%95%EC%84%A0_%EC%9D%B4%EB%A7%A4%EC%97%AD_%EC%97%AD%EB%AA%85%ED%8C%90.jpg), [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/imae) |
| 초월 | 벽 아래 회색 띠, 계단 옆의 짙은 초록 타일 기둥 | [승강장](https://sta.nuttari.net/overseas/korea/gyeonggang/chowol), [답사](https://elecs.tistory.com/195) |

초월은 승강장만 덮인 역이다. 운전실 영상에서 곤지암 쪽 승강장 끝 바로 뒤로 바깥 빛이 들어와, 터널 끝을 정차 위치에서 141 m가 아니라 약 75 m로 당겼다. 이 거리는 영상으로 어림한 값이다.

지하역 바닥은 천장 등이 또렷이 비치는 윤 나는 석재로 그린다([성남](https://m.blog.naver.com/digmon2001/223415192415), [이매](https://m.blog.naver.com/qkrtmdwns0x/222698195042), [초월](https://m.blog.naver.com/qkrtmdwns0x/220820286597) 답사 사진). 역명판 아래 의자 두 개, 음료 자판기와 보관함, 안내 게시판은 분당선 지하역과 같은 모형이고 자리와 간격은 어림한 공통값이다.

네 역 모두 안전문 위에 파란 띠가 있고 벽에 파란 타원 역명판이 붙는다. 벽판 크기, 기둥 간격과 굵기, 천장 높이는 문과 역명판에 견주어 추정했다. 판교와 이매의 계단 옆 구조와 성남의 에스컬레이터 배치는 공용 모델이다.

삼동 기둥은 옅은 청록색 원기둥에 검은 굽을 둘렀고 지붕 안쪽은 짙은 갈색이다. 기둥 위에서는 같은 색의 굵은 보가 양쪽으로 휘며 퍼진다([원기둥](https://sta.nuttari.net/overseas/korea/gyeonggang/samdong), [천장](https://m.blog.naver.com/qkrtmdwns0x/220820281134)). 경기광주 가운데 72 m는 낮은 지붕과 가운데 기둥을 걷어 두 선로를 덮는 트러스 아치가 승강장에서 바로 보인다([사진](https://m.blog.naver.com/qkrtmdwns0x/222900369882)). 양 끝의 낮은 지붕 구간과 아치 구간의 경계는 추정이다.

지상역 안전문의 띠도 회색에서 파란색으로 고쳤다. 삼동, 경기광주, 곤지암, 신둔도예촌, 이천, 세종대왕릉의 승강장 사진에서 확인했고, 부발과 여주는 같은 형식으로 보고 맞췄다.

[대피선 난간](../src/scene/stations/loop-rail.ts)은 곤지암 승강장의 바깥쪽과 부발 판교 방면 승강장의 바깥쪽에 안전문 대신 스테인리스 난간을 세우고 그 뒤에 점자 줄을 잇는다. [곤지암](https://sta.nuttari.net/overseas/korea/gyeonggang/gonjiam)과 [부발](https://sta.nuttari.net/overseas/korea/gyeonggang/bubal) 답사 사진을 따랐다. 부발의 여주·충주 방면 승강장은 [양쪽 모두 안전문](https://commons.wikimedia.org/wiki/File:%EB%B6%80%EB%B0%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.png)이라 그대로 두었다. 곤지암은 한쪽 승강장 사진만 있어 맞은편도 같다고 보았다. 난간 한 칸의 길이와 높이는 사진 추정이다.

## 지상역 바닥과 승강기

지상역 점자판은 승강장을 따라 이어지지 않고 문 앞에만 주황색 조각으로 놓인다. [이천 답사 사진](https://sta.nuttari.net/overseas/korea/gyeonggang/icheon) 등 삼동·경기광주·신둔도예촌·이천·세종대왕릉 사진에서 확인했고, 나머지 지상역에도 같게 적용했다. 지하역인 이매는 점자 줄이 승강장을 따라 이어진다. 승강장 바닥은 그늘에서 찍힌 사진의 화강석 색에 맞춰 회색으로 두었다. 승강기 탑은 흰 상자가 아니라 강철 틀에 뿌연 녹색 유리를 끼운 모양이다. 세종대왕릉은 승강기 앞면이 분홍 판이다. 탑의 크기와 자리는 추정이다. 초월역 계단 옆 기둥은 작은 녹색 모자이크 타일이고 천장에 같은 색 테가 있다.

지상역의 의자는 공용 좌석이 아니라 등받이 없는 나무 평상에 낮은 쇠 손잡이를 단 것이다. 경기광주, 부발, 여주 승강장 사진에서 확인했고 다른 지상역은 같은 것으로 보았다. 승강기 통은 속이 비치는 녹색 유리로 바꿨다. 경기광주, 세종대왕릉, 여주 사진이 근거이고 삼동, 곤지암, 신둔도예촌, 부발은 추정이다. 이천만 뿌연 유리다. 세종대왕릉은 틀이 녹색이다. 나가는 곳 표지는 주황빛 노랑 바탕이며, 아래 대합실로 내려가는 역은 화살표가 아래를, 신둔도예촌은 위를 가리킨다. 곤지암·부발·여주에는 출구 번호를 함께 적는다.

## 여주의 측선

[여주 측선 모듈](../src/scene/stations/yeoju-yard.ts)은 북쪽 본선 바로 옆에 한 가닥을 더 놓는다. 도착 직전 운전실 영상(3,033초)에는 같은 높이의 자갈 바닥에 측선이 붙어 있고, 풀이 난 띠 너머로 또 한 가닥이 있다. 이전에는 가까운 측선이 차량 공간과 겹친다고 빠졌고 바깥 가닥만 옹벽 위에 떠 있었다. 본선에서 잰 거리(승강장 옆 4.1 m, 바깥 가닥 14 m)와 갈라지는 자리는 OpenStreetMap 선로에서 재었다. 풀밭 띠의 높이는 추정이다. [검사](../tests/yeoju-yard.test.mjs)는 두 방향에서 같은 쪽에 놓이는지, 지도에서 온 중복 선로가 빠지는지 확인한다.
