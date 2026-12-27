# 용인경전철 역 구조

[역 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/everline.ts)은 기흥부터 전대·에버랜드까지 15개 역의 승강장, 지붕, 창벽, 역사 외벽을 만든다.

사진과 영상은 형태와 색의 근거로만 썼다. 역사 도면은 구하지 못했다. 높이, 기둥 간격, 창 분할은 화면 속 사람과 차량, 안전문 크기를 기준으로 추정했다. 차량 폭과 승강장 위치는 기존 차량 제원과 노선 자료를 쓴다.

## 지붕 형식

| 형식 | 역 | 사진에서 확인한 모습 | 추정한 값 |
|---|---|---|---|
| 한쪽이 높은 지붕 | 지석, 어정, 동백, 초당, 삼가, 고진, 보평 | 두 선로와 승강장을 한 지붕이 덮는다. 지붕 가운데에 채광창이 길게 이어지고, 옆에서 보면 완만하게 휘며 한쪽 끝이 높다. | 낮은 쪽 바닥 위 3.75 m, 높은 쪽 6.6 m. 높은 쪽은 모두 에버랜드 방향으로 두었다. 삼가는 사진 한 장뿐이라 추정이다. |
| 아치 지붕 | 명지대, 김량장, 용인중앙시장, 둔전 | 앞에서 보면 둥근 단면이다. 기둥은 머리 위에서 안쪽으로 휘어 들보와 이어진다. 바깥쪽에 불룩하게 휜 살과 가로 차양이 층층이 붙고, 양 끝이 벽보다 조금 튀어나온다. | 중앙 높이 바닥 위 6.5 m, 살 간격 2.35 m, 벽에서 내민 폭 1.4 m, 차양 14단 |
| 대합실 아래 승강장 | 강남대, 전대·에버랜드 | 선로 위에 유리 대합실이 있어 승강장 천장이 평평하다. 계단은 위로 올라가고, 두 역 모두 창 쪽에 에스컬레이터가 나란히 있다. 강남대에는 흰 타일 원기둥과 넓어지는 금속 기둥머리가, 전대·에버랜드에는 회색 원기둥이 보인다. | 승강장 천장 높이 3.62 m. 바깥 지붕은 길이 방향으로 휘었고 가장 높은 곳이 바닥 위 9.5 m. 앱에서는 대합실의 천장이 들어가도록 10.65 m로 올렸다(추정). 두 역 모두 강남대의 원기둥을 넣었다. |
| 한쪽만 말린 지붕 | 시청·용인대 | 에버랜드 방향으로 오른쪽은 다른 아치역처럼 살이 불룩하게 감싼다. 왼쪽은 얇은 처마가 유리벽 밖으로 뻗고 V자 버팀대가 받친다. 왼쪽의 에버랜드 쪽 끝 한 칸만 골판이 승강장 아래까지 말려 내려온다([들어가는 쪽](https://www.youtube.com/watch?v=RPyeaOIIqRE&t=861), [반대쪽](https://www.youtube.com/watch?v=Jt-wJk5vgaQ)). | 처마가 벽에서 나온 폭 2.5 m, 처마 끝 높이는 가운데보다 1.75 m 낮게, 말린 칸 길이 8.6 m |
| 종점 아치 지붕 | 기흥 | 두 선로 사이에 넓은 승강장이 있고, 선로 바깥에도 유리 난간을 두른 좁은 승강장이 있다. 얕은 아치 지붕을 격자 트러스가 받치고 가운데에 채광창이 있다. 강남대 쪽 끝은 선로 두 곳만 뚫린 황갈색 벽이고, 밖에서 본 지붕은 가운데가 평평하고 두 어깨가 둥글다. | 중앙 높이 바닥 위 7.1 m, 바깥 승강장 폭 3.2 m. 두 선로 간격 11.9 m는 공용 섬식 승강장 폭에서 나온 값이다. |

지붕을 얹은 13개 역은 대합실이 선로 아래에 있다. 계단은 승강장에서 아래로 내려가고, 둘레에 녹색 유리 난간이 있다. 계단 끝에는 대합실 바닥을 놓았다. 바닥의 높이는 계단 단수에서 나온 추정이고, 앱에는 그 안에 벽, 개찰구, 매표소, 창을 두어 거리까지 걸어 나갈 수 있다. 벽과 기둥의 타일, 개찰구의 꼴, 역마다 다른 판의 색은 사진에서 보았고, 길이와 자리는 추정이다. 타는 방향에 따라 대합실이 역의 반대쪽 끝에 놓인다. 삼가의 개찰구는 사진에서 둘로 나뉘지만 한 줄로 두었다.

## 역별 근거

| 역 | 외관과 접근 선로 | 승강장 |
|---|---|---|
| 기흥 | [기흥행 전면 영상의 동쪽 벽](https://www.youtube.com/watch?v=Jt-wJk5vgaQ) | [승강장](https://commons.wikimedia.org/wiki/File:Everline_Giheung_Station_3.JPG), [2014년 답사](https://m.blog.naver.com/ianhan/221640080003) |
| 강남대 | [기흥행 전면 영상](https://www.youtube.com/watch?v=Jt-wJk5vgaQ) | [승강장](https://commons.wikimedia.org/wiki/File:Gangnam_university-s.jpg) |
| 지석 | [외벽과 역명](https://commons.wikimedia.org/wiki/File:Jiseok-o.JPG), [정면](https://commons.wikimedia.org/wiki/File:Jiseok_Station_2.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Jiseok-s.JPG) |
| 어정 | [외벽과 연결 통로](https://commons.wikimedia.org/wiki/File:Eojeong-o.JPG), [선로 바닥](https://commons.wikimedia.org/wiki/File:Everline_116.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Eojeong-s.JPG) |
| 동백 | [외벽](https://commons.wikimedia.org/wiki/File:Dongbaek-o.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Dongbaek-s.JPG) |
| 초당 | [외벽](https://commons.wikimedia.org/wiki/File:Chodang-o.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Chodang-s.JPG) |
| 삼가 | [외벽](https://commons.wikimedia.org/wiki/File:Samga-o.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Samga-s.JPG) |
| 시청·용인대 | [외벽](https://commons.wikimedia.org/wiki/File:Sicheongyongindae-o.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Sicheongyongindae-s.JPG) |
| 명지대 | [외벽](https://commons.wikimedia.org/wiki/File:Myeongjidae-o.JPG), [정면 단면](https://commons.wikimedia.org/wiki/File:Myongji_University_Station.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Myeongjidae-s.JPG) |
| 김량장 | [외벽](https://commons.wikimedia.org/wiki/File:Gimnyangjang-o.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Gimnyangjang-s.JPG) |
| 용인중앙시장 | [외벽](https://commons.wikimedia.org/wiki/File:Undongjangsongdamdae-o.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Undongjangsongdamdae-s.JPG) |
| 고진 | [외벽](https://commons.wikimedia.org/wiki/File:Gojin-o.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Gojin-s.JPG) |
| 보평 | [외벽](https://commons.wikimedia.org/wiki/File:Bopyeong-o.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Bopyeong-s.JPG) |
| 둔전 | [외벽](https://commons.wikimedia.org/wiki/File:Dunjeon-o.JPG) | [승강장](https://commons.wikimedia.org/wiki/File:Dunjeon-s.JPG) |
| 전대·에버랜드 | [외벽](https://commons.wikimedia.org/wiki/File:Jeondae_Everland-o.jpg) | [승강장](https://commons.wikimedia.org/wiki/File:Jeondae_Everland-s.jpg) |

외관 사진은 대부분 2013년 무렵에 찍혔다. 용인중앙시장은 당시 역 이름이 운동장·송담대였고, 외벽 역명은 지금 이름으로 적었다.

## 외벽과 높이

외벽 색, 창 띠와 환기구의 자리, 역명 위치는 위 외관 사진에서 역마다 읽었다. 사진을 찍은 쪽은 출구 계단이 건물 앞에 있는지 너머에 있는지를 지도와 맞춰 정했다. 동백, 초당, 시청·용인대, 보평, 둔전은 두 면을 따로 두었고, 동백의 광장 반대쪽 면은 추정이다. 나머지는 한쪽 사진만 있어 반대쪽도 같은 모양으로 두었다. 용인중앙시장은 사진 한 장에서 읽은 추정이다.

| 역 | 외벽 |
|---|---|
| 기흥 | 벽 대부분이 청록 유리이고 짙은 가로 살이 지난다. 막힌 쪽 끝은 외장판이 지붕에서 바닥까지 둥글게 말려 내려온다. 내민 길이 5.6 m는 [외관 사진](https://m.blog.naver.com/qkrtmdwns0x/223182325313)의 비례로 추정했다. |
| 지석, 삼가 | 넓은 격자창 하나. 삼가는 폭 14.4 m에 가로 여덟 칸 |
| 어정 | 큰 창 없이 작은 환기구만 있는 갈색 벽 |
| 동백, 초당 | 환기구가 있는 갈색 벽. 광장 쪽 면의 기흥 쪽 끝에 큰 창 |
| 시청·용인대 | 한 면은 끝에 짧은 창 띠, 다른 면은 거의 전체에 낮고 긴 창 띠(기흥 쪽 시작점은 추정) |
| 명지대, 용인중앙시장 | 한쪽 절반에 낮고 긴 창 띠. 사진이 한 면뿐이라 다른 면도 같게 두고 출구 문 자리만 비웠다 |
| 김량장, 보평 | 끝에 짧은 창 띠 |
| 고진 | 벽 전체를 지나는 창 띠 |
| 둔전 | 작은 환기구 |
| 강남대 | 에버랜드 쪽 끝면은 네 칸짜리 작은 창 두 묶음이 나란한 판벽이고, 승강기탑은 산 쪽에 하나 있다. 도로 쪽 위층은 에버랜드 방면이 베이지 판, 기흥 방면이 유리다([2024년 사진](https://m.blog.naver.com/digmon2001/223499621187)). 반대쪽은 사진이 없어 유리로 두었다. |

시청·용인대, 명지대, 김량장, 용인중앙시장, 둔전은 벽 아래에 가로 루버를 두른다.

지석, 어정, 삼가, 명지대, 김량장, 용인중앙시장, 고진, 보평, 둔전은 역사가 교각 위에 떠 있다. 사진에 함께 보이는 차와 난간으로 땅에서 레일까지를 8.7~11.4 m로 잡아 [높이 자료](../native/metal/src/port/data/height.json)에 넣었다. 실측값은 아니다. 교각은 세 줄 두 개씩으로 정리했고 도로와 겹치는 자리는 비운다.

## 출입 계단과 연결 통로

[출입 시설 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/everline-access.ts)은 대합실 옆문에서 나오는 지붕 덮인 통로, 거리로 내려가는 계단, 유리 승강기탑, 노선색 기둥 간판을 만든다. 통로와 계단의 자리는 [OpenStreetMap 기여자](https://www.openstreetmap.org/copyright)의 2026년 12월 자료에 있는 출구·계단·육교 좌표를 따랐다([ODbL](https://opendatacommons.org/licenses/odbl/)). 계단은 모두 선로와 나란히 내려가게 정리했으므로 발 디디는 곳이 지도와 몇 미터 다를 수 있다.

| 역 | 만든 출입 시설 | 모양의 근거 |
|---|---|---|
| 강남대 | 도로 쪽 양방향 계단과 가운데 승강기, 반대쪽 계단 하나 | [2024년](https://m.blog.naver.com/digmon2001/223499621187), [2021년](https://m.blog.naver.com/qkrtmdwns0x/222392688436) |
| 지석 | 계단과 승강기, 하천 건너 양방향 계단 | [외관](https://commons.wikimedia.org/wiki/File:Jiseok_Station_2.JPG) |
| 어정 | 긴 통로 끝의 계단과 승강기, 반대쪽 계단 둘 | [2021년](https://m.blog.naver.com/qkrtmdwns0x/222300631740) |
| 동백 | 광장 쪽 양방향 계단과 승강기, 반대쪽 계단 | [2021년](https://m.blog.naver.com/qkrtmdwns0x/222302359776) |
| 초당 | 광장의 넓은 돌계단과 휜 차양, 반대쪽 계단 | [외벽](https://commons.wikimedia.org/wiki/File:Chodang-o.JPG) |
| 시청·용인대 | 유리 승강기탑과 옆의 계단 하나 | [2024년](https://m.blog.naver.com/qkrtmdwns0x/223635485924) |
| 고진 | 역사 끝 모퉁이에서 거리까지 내려오는 승강기탑과 기둥 간판 | [2026년](https://m.blog.naver.com/jeon704/224256047611), [외벽](https://commons.wikimedia.org/wiki/File:Gojin-o.JPG) |
| 삼가, 명지대, 용인중앙시장 | 길 양쪽 또는 한쪽의 계단과 승강기 하나 | 위치는 지도, 모양은 같은 형식의 다른 역 |
| 김량장 | 한쪽 계단 둘과 승강기 | [2021년](https://m.blog.naver.com/qkrtmdwns0x/222390390228) |
| 보평 | 도로 쪽 계단과 승강기 | [2026년](https://m.blog.naver.com/qkrtmdwns0x/224328207786) |
| 둔전 | 한쪽 계단 둘과 승강기 | [2026년](https://m.blog.naver.com/qkrtmdwns0x/224492021125) |
| 전대·에버랜드 | 양방향 계단과 승강기, 길 건너로 가는 75 m 육교와 계단 | [2021년](https://m.blog.naver.com/qkrtmdwns0x/222273520301) |

지붕의 베이지색 골판과 가운데 채광판, 아래쪽의 평평한 처마는 어정·김량장·전대·에버랜드 사진에서 확인했다. 폭 2.7 m, 단 높이 0.17 m, 통로 폭 3.4 m, 승강기탑 2.3 m는 추정이다. 승강기가 어느 출구에 붙는지는 어정·동백·보평에서 사진으로, 강남대·지석에서 지도로 확인했고 나머지는 추정이다. 간판에는 출구 번호 대신 "출구"만 적었다.

동백 앞에는 밝은 판석, 초당과 어정의 출입구 앞에는 황토색 블록을 깔았다. 색은 위 사진을 따랐고 깔린 범위는 추정이다. 차도와 겹치는 자리는 비운다.

[지석](https://commons.wikimedia.org/wiki/File:Jiseok_Station_2.JPG), 초당, 김량장, 보평은 기흥 쪽, 삼가, 시청·용인대, 명지대, 고진, 둔전은 에버랜드 쪽 끝벽 바깥 양쪽에 철골 계단과 유리 승강로를 세웠다. 승강장과 대합실 높이 사이를 네 번 꺾어 잇는다. 고진은 이 승강로가 거리까지 내려간다. 있는 것은 사진으로 확인했고 치수와 꺾는 횟수, 양쪽이 같은 모양이라는 점은 추정이다.

보평에서 경안천을 건너는 육교와 지석 승강기에서 1번 출구로 내려가는 경사로는 OpenStreetMap의 꺾인 점을 따랐다(408516807, 1307357196). 보평 육교는 [열차 전면 영상](https://www.youtube.com/watch?v=Jt-wJk5vgaQ)에서도 보인다. 폭 3.2 m, 교각 간격 30 m, 마지막 구간이 경사로로 땅에 닿는 것은 추정이다.

고진 끝을 가로지르는 지붕 덮인 계단, 시청·용인대 앞의 큰 버스 정류장 지붕, 기흥에서 분당선으로 가는 통로는 만들지 않았다.

## 모든 역에 같은 모양으로 넣은 것

- 나무 의자, 음료 자판기, 소화전함, 승강기, 행선판은 있는 것만 확인했다. 놓인 자리는 추정이며 역마다 같다.
- 역명판의 다섯 색은 [표지 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/koreanSigns.ts)에서 기흥부터 보라, 파랑, 하늘, 청록, 초록 순으로 되풀이한다.

## 바닥과 강남대역 에스컬레이터

승강장 바닥은 2013년과 2024년 사진처럼 윤이 나는 회색 화강석으로 했다. 천창이 비치는 밝은 조각은 승강장 끝에서 1.75 m 안쪽에 고정해 그린 것이라 보는 자리에 따라 움직이지 않는다. 강남대역은 [2024년 7월 사진](https://m.blog.naver.com/digmon2001/223499621187)을 따라 천장을 갈색에서 옅은 베이지 판으로 바꾸고, 계단의 창 쪽에 에스컬레이터를 붙였다. 사진은 한쪽 승강장만 보여 주므로 반대쪽은 같은 배치로 추정했다. 에스컬레이터는 움직이지 않는다.

지석부터 둔전까지 고가역의 골판 천장은 갈색, 보는 크림색으로 했다. 햇빛을 받은 [동백](https://m.blog.naver.com/qkrtmdwns0x/223635122550)·[고진](https://m.blog.naver.com/qkrtmdwns0x/223638574435)·[용인중앙시장](https://m.blog.naver.com/qkrtmdwns0x/223635512063) 사진에서 확인한 색을 같은 형식의 역에 함께 썼다. 그늘에서 찍은 지석(18833)과 동백(18835) 사진의 골판은 회갈색이라, 두 색의 가운데로 붉은 기를 줄였다.

지석·어정·동백·초당·김량장·고진·보평은 내려가는 계단의 창 쪽에, 삼가는 선로 쪽에 에스컬레이터가 나란히 있다. 2013년 역별 승강장 사진([지석](https://commons.wikimedia.org/wiki/File:Jiseok-s.JPG), [보평](https://commons.wikimedia.org/wiki/File:Bopyeong-s.JPG) 등)에서 확인했다. 바닥 구멍을 계단과 에스컬레이터 폭만큼 넓히고 바깥 유리 난간도 그 둘레로 옮겼다. 폭 0.84 m와 기울기 30도, 내려가는 깊이는 추정이고, 사진이 한쪽 승강장만 보여 주므로 반대쪽도 같은 배치로 놓았다. 삼가는 선로 쪽 통로가 남도록 계단을 창 쪽으로 0.9 m 옮겼다. 시청·용인대, 명지대, 용인중앙시장, 둔전 사진에는 계단만 보인다.

## 선로와 안전문

[선로 바닥](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/guideway.ts)은 밝은 콘크리트 판 위에 레일 받침을 따로 놓는다. 두 선로 사이에는 노란 선을 그은 점검 통로가 있다. 형태는 어정과 둔전의 정면 사진을 따랐고 폭과 높이는 추정이다. 점검 통로의 폭은 직선에서 0.58 m쯤이고 굽은 곳에서는 차체가 안쪽으로 들어오는 만큼 좁아져 가장 급한 굽이에서 0.28 m가 된다. 차체와 닿지 않도록 계산한 값이며, 지석~어정 영상에 폭이 줄어드는 턱이 보인다. 점검 통로는 레일보다 0.5 m 높은 낮은 벽처럼 서 있고, 바깥쪽은 난간이 없는 1.14 m 콘크리트 옆벽이다. 두 가지 모두 전 구간 [운전실 영상](https://www.youtube.com/watch?v=RPyeaOIIqRE)에서 확인했고 높이는 앞창 높이에 견주어 추정했다. 급전 레일은 역 사이에서 옆벽 쪽에 놓이고 승강장을 지나는 동안만 점검 통로 쪽으로 옮겨 간다. 동백과 초당을 드나드는 영상에서 확인한 배치이고, 선로 중심에서 1.5 m라는 거리와 흰 덮개의 크기는 추정이다. 옆벽 위에는 영상에 보이는 자리마다 연두색 철망, 낮은 갈색 투명 판, 투명 판과 비늘살을 쌓은 두 단 벽을 세웠다. 구간과 근거 초는 [방음벽 조사표](noise-walls/cab-survey.md)에 있다.

[끝역 선로 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/everline-yard.ts)은 기흥의 강남대 쪽, 삼가의 시청·용인대 반대쪽, 전대·에버랜드의 둔전 쪽에 건넘선을 놓고 그 구간의 점검 통로를 끊는다. 세 곳의 옆벽 바깥에는 흰 난간을 두른 좁은 점검 보도가 붙는다. 건넘선 여섯 곳의 자리는 OpenStreetMap 선형(1026259146, 1026259147, 1026259157, 1026259158, 554528008, 554528009)에서 재었고 방향은 [운전실 영상](https://www.youtube.com/watch?v=Jt-wJk5vgaQ)과 맞춰 보았다. 기흥과 전대·에버랜드는 화면 속 승강장 중심이 지도와 15~40 m 달라, 승강장에서 잰 거리가 같도록 옮겼다. 삼가 서쪽에는 차량기지로 가는 삼각선 고가를 지도 선형(486791130, 486791131)대로 놓았다. 고가는 남쪽 산비탈에 닿는 곳에서 끝나고 그 뒤의 차량기지는 만들지 않았다. 고가의 폭, 난간벽 높이, 교각 간격은 본선에 맞춘 추정이다.

전대·에버랜드의 둔전 쪽 정면은 창이 없는 회색 판 상자가 선로 위로 나온 모양이다. 북쪽 모서리는 둥글고 아래로 갈수록 안으로 들어가며, 반대쪽은 얇은 지붕판이 길게 나온다. 선로 양옆에 머리가 벌어진 둥근 기둥이 선다. 치수는 같은 영상의 비례로 추정했다.

낮은 난간에 녹색 유리를 끼운 문은 안전문을 바꾸기 전 모습이다. 2023~2024년에 올라온 여러 역 사진은 모두 전체 높이 문이어서 그쪽을 따랐다. 안전문은 넓은 흰 틀 안쪽에 검은 테를 두르고, 고정문에는 납작한 붉은 띠를, 가동문에는 문 번호가 적힌 회색 띠와 아래쪽 노란 경고 띠를 붙였다. 지석, 어정, 동백, 초당, 시청·용인대, 명지대, 김량장, 보평의 사진에서 확인했다. 틀 폭 0.1 m와 띠 높이는 사진 비례로 추정했다. 문 위치와 여닫는 묶음은 기존 차량 자료와 같다.

[검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/everline.test.mjs)는 두 방향 모두에서 15개 역의 부재가 차량 옆 20 cm 안으로 들어오지 않는지, 계단 방향과 역명판이 빠지지 않는지, 지붕이 에버랜드 쪽으로 높아지는지, 출입 계단이 지도와 같은 쪽에 놓이고 선로에서 떨어져 있는지 확인한다.

## 경안천

용인중앙시장에서 전대·에버랜드 쪽으로 가는 길에는 왼쪽에 경안천이 붙어 흐른다. 위성 지형 분류는 16 m 칸이라 폭 40 m 남짓한 물길을 대부분 강가 나무로 읽었고, 화면에는 숲과 논만 보였다. `src/scene/gyeongan.ts`가 용인경전철에서만 물길을 따로 낸다.

- **위치:** OpenStreetMap 중심선(way 160461741)의 용인중앙시장 앞부터 둔전 북쪽까지 약 6.9 km. 선로에서 물길 가운데까지 18~60 m인 곳이 많다.
- **폭:** 물가에서 물가까지 약 42 m. 운전실 영상(둔전→보평 360 m, 보평→고진 727 m, 고진→용인중앙시장 395 m)과 위성 분류의 물 칸을 보고 정한 추정값이며 구간마다 다르게 재지는 않았다.
- **수위:** 64 m 고도 자료의 골짜기 바닥보다 높지 않게 86.4 m에서 66 m까지 내려간다. 실측 수위가 아니다.
- **둔치:** 물가에서 18 m까지는 나무와 논 대신 풀밭으로 둔다.

보, 징검다리, 모래톱, 둔치의 자전거길과 산책로, 금어천·양지천 합류부는 아직 그리지 않는다.
