# 수인선 구간 지상역의 지붕과 역사

[역 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/suin.ts)은 어천, 월곶, 소래포구, 인천논현, 호구포, 원인재와 분당선 죽전처럼 큰 지붕 하나가 두 승강장을 덮는 역의 지붕, 바깥 창벽, 승강장 기둥, 선로 아래 역사를 만든다. 의자, 역명판, 행선판, 안전문, 계단은 공용 승강장 모델을 그대로 쓴다. 승강장마다 지붕이 따로 있는 역은 아래 두 번째 표에 적었다.

도면은 구하지 못했다. 처마와 마루 높이, 뼈대 간격, 벽판 크기는 사진 속 사람, 안전문, 표지 크기로 추정했다. 승강장 길이와 폭, 두 승강장 사이의 거리는 기존 노선 자료를 쓴다.

| 역 | 사진에서 확인한 모습 | 근거 | 추정한 값 |
|---|---|---|---|
| 어천 | 초록 곡선 보가 선로와 승강장을 함께 덮고 채광창은 없다. 흰 벽기둥 사이마다 윗변이 휜 창이 있다. 선로 아래층에도 같은 간격의 휜 창이 이어진다. | [2020년 승강장](https://commons.wikimedia.org/wiki/File:20201002_%EC%96%B4%EC%B2%9C%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [출입구](https://commons.wikimedia.org/wiki/File:20201002_%EC%96%B4%EC%B2%9C%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg), [2019년 공사 중 단면](https://commons.wikimedia.org/wiki/File:Eocheon_Station_20190630_135857.jpg) | 처마 5.6 m, 마루 9.1 m, 한 칸 6.5 m |
| 월곶 | 흰 곡선 뼈대에 흰 막을 씌웠다. 바깥에서는 뾰족하게 늘어진 막과 가는 기둥이 한 칸마다 되풀이된다. 선로 위에는 긴 채광창이 있다. | [승강장](https://commons.wikimedia.org/wiki/File:Q547111_Wolgot_A02.jpg), [외관](https://commons.wikimedia.org/wiki/File:Seoul_K252_Wolgot_Building.jpg) | 처마 5.7 m, 마루 9.6 m, 한 칸 8.2 m |
| 소래포구 | 구멍 난 곡선 보와 갈색 골판 천장이 선로와 승강장을 함께 덮는다. 바깥벽은 거의 전부 유리다. 표지 기둥은 가는 관 네 개와 금속 받침으로 되어 있다. | [2021년 승강장](https://commons.wikimedia.org/wiki/File:20210803_%EC%86%8C%EB%9E%98%ED%8F%AC%EA%B5%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [외관](https://commons.wikimedia.org/wiki/File:%EC%86%8C%EB%9E%98%ED%8F%AC%EA%B5%AC%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EA%B5%AC_%EC%86%8C%EB%9E%98%EC%97%AD%EB%A1%9C_%EB%B0%A9%EB%A9%B4.jpg) | 처마 5.9 m, 마루 9.7 m |
| 인천논현 | 곧은 지붕면 두 개가 선로 위 채광창 쪽으로 올라간다. 굵은 흰 원기둥에 벽돌색의 가는 줄눈이 있고, 바깥 창 위에 반원 틀이 줄지어 있다. | [승강장](https://commons.wikimedia.org/wiki/File:Incheon_Nonhyeon_Station_platform.JPG), [외관](https://commons.wikimedia.org/wiki/File:%EC%9D%B8%EC%B2%9C%EB%85%BC%ED%98%84%EC%97%AD_2026%EB%85%84_1%EC%9B%94%EC%9D%98_%ED%92%8D%EA%B2%BD.jpg) | 처마 6.7 m, 마루 9.3 m. 반원 틀 간격 5.4 m |
| 호구포 | 낮은 맞배지붕과 회색 철골, 좁은 채광창이 있다. 벽은 위쪽이 막혀 있고 비스듬한 유리 띠가 벽을 가른다. | [승강장](https://commons.wikimedia.org/wiki/File:Hogupo_Station_platform.JPG), [외관](https://commons.wikimedia.org/wiki/File:Hogupo_Station.JPG) | 처마 7.1 m, 마루 9.2 m. 유리 띠 간격 9.4 m |
| 원인재 | 얕은 곡면 지붕의 보에 둥근 구멍이 있다. 베이지색 벽판 위에 큰 창이 있고 벽 기둥에 역명판이 붙는다. | [승강장](https://commons.wikimedia.org/wiki/File:Q20399_Woninjae_A02.jpg) | 처마 5.9 m, 마루 8.9 m. 둥근 구멍은 네모난 틈으로 줄여 표현했다. |
| 죽전 | 넓은 지붕 하나가 섬식 승강장 두 개와 네 선로를 덮는다. 지붕 끝은 창 쪽으로 휘어 내려오고, 밝은 철골 사이에 네모난 채광창이 있다. 흰 원기둥은 아래쪽이 올리브색이다. | [2025년 승강장](https://commons.wikimedia.org/wiki/File:20250713_%EC%A3%BD%EC%A0%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [안전문이 없던 때](https://commons.wikimedia.org/wiki/File:Jukjeon_Station_Flatform.jpg) | 처마 5.3 m, 마루 9.6 m, 뼈대 간격 7.6 m. 채광창 자리는 고르게 폈다. 대합실의 굵은 기둥을 근거로 계단이 아래로 내려가게 했다. |

높이는 모두 레일 윗면 기준이다.

선로 아래 역사는 승강장 가운데 40~46 m 구간에만 둔다. 어천은 사진에서 아래층 벽이 끝까지 이어져 승강장 전체에 둔다. 출입구 유리와 색 띠, 역명은 양쪽에 같은 모양으로 넣었다. 실제 건물의 길이와 출입구 위치는 확인하지 못했다.

월곶, 소래포구, 인천논현의 바깥은 [정면 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/suin-front.ts)이 따로 만든다.

- 소래포구: 가운데 60 m가 거리 쪽으로 활처럼 나온다. 유리 출입구, 청록 기둥 네 개와 처마, 역명을 붙인 흰 띠, 높은 청록 창이 차례로 쌓인다. [1번 쪽과 2번 쪽](https://commons.wikimedia.org/wiki/File:Soraepogu_Station_exit_2..JPG) 사진이 같은 모양이어서 양쪽에 두었다. 내민 폭 3.4 m는 추정이다.
- 월곶: 하늘색 사각 기둥 사이로 어두운 유리와 가로 살이 보이고 파란 처마가 앞에 걸린다. 천막은 돛대 아래로 깔때기처럼 모이고 끝마다 난간벽에 뾰족한 회색 받침이 있다. [외관 사진](https://m.blog.naver.com/jeon704/222418977911)을 따랐다.
- 인천논현: 대합실이 땅에서 떠 있고 바깥에 흰 계단참과 양쪽으로 내려가는 지붕 덮인 계단이 붙는다. [한쪽 전경](https://commons.wikimedia.org/wiki/File:%EC%9D%B8%EC%B2%9C%EB%85%BC%ED%98%84%EC%97%AD_2026%EB%85%84_1%EC%9B%94%EC%9D%98_%ED%92%8D%EA%B2%BD.jpg)만 확인했으며 반대쪽도 같은 모양이라고 보았다.
- 월곶 지붕은 흰 막이라 낮에 안쪽까지 밝다. 막을 비쳐 들어온 빛은 공항철도 채광 면과 같은 재질로 나타내며 낮·저녁·밤에 따라 색이 바뀐다. 막의 이음선은 그리지 않았다.

## 건물 밑 승강장

[건물 밑 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/deck-hall.ts)은 분당선 청량리와 왕십리를 만든다. 사진에서는 역 건물의 어두운 바닥판이 선로와 승강장 위를 모두 덮는다. 전에는 선로 위로 하늘이 보였다.

| 역 | 사진에서 확인한 모습 | 근거 |
|---|---|---|
| 청량리 | 밝은 회색 판 천장, 갈색 테두리, 아래쪽이 갈색인 굵은 원기둥 | [2020년 승강장](https://commons.wikimedia.org/wiki/File:20201017_%EC%88%98%EC%9D%B8%EB%B6%84%EB%8B%B9%EC%84%A0_%EC%B2%AD%EB%9F%89%EB%A6%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg) |
| 왕십리 | 밝은 격자 보 사이가 짙은 회색으로 들어간 천장, 네모 기둥 | [2024년 승강장](https://commons.wikimedia.org/wiki/File:202403_Bundang_Line_Platform_of_Wangsimni_Station.jpg) |

바닥판 아랫면 7.3 m, 보 간격 8.4 m, 기둥 굵기 0.84 m는 추정이다. 위층 건물은 만들지 않고 바닥판 둘레의 낮은 벽까지만 두었다. 바닥판이 옆 승강장 쪽으로 얼마나 이어지는지는 확인하지 못해 바깥으로 6 m만 냈다.

안전문 위의 주황 띠는 세 역 모두 사진으로 확인했다.

## 승강장마다 지붕이 따로 있는 역

[역사 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/suin-hall.ts)은 야목, 사리, 달월, 남동인더스파크, 연수, 송도의 건물을 만든다. 야목, 사리, 연수, 송도의 승강장 지붕은 경강선과 같은 형식이라 [같은 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/gyeonggang-canopy.ts)에 역별 색을 넣어 쓴다. 가운데 보에서 휜 갈비보가 양쪽으로 올라가는 지붕이다.

| 역 | 사진에서 확인한 모습 | 근거 | 추정하거나 줄인 것 |
|---|---|---|---|
| 야목 | 초록 원기둥과 보. 기둥과 빗물관의 1.4 m 높이에 노랑·검정 사선 띠를 감았다. 선로 옆에 3층 역사가 있고 주황 판, 푸른 유리, 비스듬히 올라가는 노란 띠가 정면을 이룬다. | [승강장](https://commons.wikimedia.org/wiki/File:20201007_%EC%95%BC%EB%AA%A9%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역사](https://commons.wikimedia.org/wiki/File:Yamok_Station_20240719_%2808%29_01.jpg) | 층높이, 노란 띠의 기울기. 반대쪽 끝의 둥근 유리면은 만들지 않았다. |
| 사리 | 초록 원기둥과 보. 기둥 밑에 퍼진 은색 받침이 있고 빗물관 아래쪽에 노랑·검정 사선 띠를 감았다. 흰 역사가 선로 위를 건너고 얕게 휜 지붕의 끝이 황토색이다. | [승강장](https://commons.wikimedia.org/wiki/File:20200917_%EC%82%AC%EB%A6%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [출입구](https://commons.wikimedia.org/wiki/File:20200917_%EC%82%AC%EB%A6%AC%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) | 옆에 붙은 유리 건물은 생략했다. |
| 달월 | 바깥벽에 주황 판, 이어진 창, 베이지색 처마가 층을 이루고 아래는 콘크리트 옹벽이다. 옆의 단층 역사는 주황 판과 휘어진 유리 정면이다. | [승강장](https://commons.wikimedia.org/wiki/File:Darwol_Station_Platform_20240728.jpg), [역사](https://commons.wikimedia.org/wiki/File:Darwol_Station_20240728.jpg), [바깥벽](https://commons.wikimedia.org/wiki/File:Darwol_Station_Flagpole_20240728_%2802%29.jpg) | 창 간격 1.5 m, 역사 높이 6.4 m |
| 남동인더스파크 | 출입구 위에 역명을 단 반투명 유리벽이 있고 흰 삼각 철탑 다섯 개가 붙어 있다. 그 아래에 노란 차양이 있다. | [정면](https://commons.wikimedia.org/wiki/File:Namdong_Induspark_Station_2.JPG), [2024년 정면](https://commons.wikimedia.org/wiki/File:%EB%82%A8%EB%8F%99%EC%9D%B8%EB%8D%94%EC%8A%A4%ED%8C%8C%ED%81%AC%EC%97%AD_2_2024.jpg) | 유리벽 길이 54 m, 철탑 간격 12 m. 승강장 지붕은 공용 모델이다. |
| 연수 | 네모 기둥과 흰 갈비보. 선로 위 역사는 밝은 판 위에 초록 유리층이 있고 모서리에 탑이 선다. | [승강장](https://commons.wikimedia.org/wiki/File:20260708_%EC%97%B0%EC%88%98%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역사](https://commons.wikimedia.org/wiki/File:Yeonsu_Station.JPG) | 지도에서는 큰 건물이 승강장 끝에 있다. 모형은 승강장이 짧아 가운데로 옮겼다. |
| 송도 | 녹이 비친 베이지색 기둥과 보. 흰 판 역사에 초록 창이 한 줄 있고 유리 승강기 탑이 붙어 있다. | [승강장](https://commons.wikimedia.org/wiki/File:20260708_%EC%86%A1%EB%8F%84%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [역사](https://commons.wikimedia.org/wiki/File:Q20400_Songdo_A03.jpg) | 녹 얼룩은 색으로만 나타냈다. |

앱에서는 어천, 사리, 호구포, 남동인더스파크, 연수, 송도 역사의 좌우를 지도의 출구 번호와 정면 사진으로 다시 맞췄다. 웹에서는 인천에서 돌아오는 열차로 달릴 때 역명, 승강기탑, 에스컬레이터가 거울처럼 반대편에 선다. 남동인더스파크는 두 정면 모두 호구포 쪽 끝에 역명이 있다. 1번 출구 쪽 정면은 승강장과 역사 사이의 유치선 네 줄 바깥에 선다. 선로까지의 거리는 OpenStreetMap의 유치선과 출구 자리로 정했다.

분당선 옛 구간의 대합실은 답사 사진과 견줘 천장, 벽, 바닥의 색과 기둥 굵기를 역마다 다시 적었다([대합실 자료](../native/metal/src/port/data/concourse.json)). 기둥 반지름은 사진 속 사람과 개찰구의 크기로 어림한 값이다.

연수 역사는 앱에서 새로 지었다([모듈](../native/metal/src/port/scene/stations/yeonsu.rs)). OpenStreetMap 402809850의 윤곽을 따라 선로 위 건물은 길이 방향으로 46 m이고 승강장 가운데에서 오이도 쪽으로 13 m 치우친다. 실제 길이는 38 m인데, 앱의 계단이 승강장 가운데로 올라와 계단 끝과 그 앞의 방이 들어가도록 8 m를 더했다. 광장 쪽 정면은 아래부터 회색 돌 문틀, 창 한 줄과 붉은 띠, 민 판, 전체가 초록 유리인 층이고 지붕 위에 역명이 선다. 1번 출구는 광장으로 나온 날개 끝의 기둥 넷이 받친 처마 아래에 있다. 층 높이는 문과 윤곽의 폭으로 어림했고, 2번 출구 쪽은 사진이 없어 같은 모양으로 보았다.

어천의 덮인 길은 광장으로 나오며 왼쪽으로 벌어지고, 문 앞에 볼라드가 선다.

건물의 위치와 크기는 OpenStreetMap의 역사 윤곽(842929990, 842929999, 402809850·402809851, 488054810, 553259151)을 따랐다. 모형의 승강장 폭이 지도와 다른 역은 승강장 바깥쪽에 맞춰 옮겼다. 층높이와 판 크기는 사람과 문 크기로 추정했다.

공사 중 사진과 승강장 사진에서 야목은 낮은 둑 위에, 사리와 연수, 송도는 땅과 거의 같은 높이에 선로가 있다. 모든 지상역을 땅보다 6.5 m 높게 두던 값을 네 역만 고쳤다. 레일 높이는 야목 9.5 m, 사리 16.2 m, 연수 17.9 m, 송도 36.0 m이며 [높이 자료](../native/metal/src/port/data/height.json)의 땅 높이와 사진으로 추정했다.

인천논현은 거꾸로 3 m를 더 올려 레일이 24.5 m에 있다. 역사가 두 차도 위에 떠 있는데 6.5 m로는 그 밑이 1.7~3.2 m만 비어 버스가 지나지 못했다. 사진(25256)에서 길은 옆 보도와 거의 같은 높이이고, 밑에 선 승용차와 견준 역사의 밑면은 길에서 5.2 m쯤 위에 있다(추정, ±0.5 m). 바깥 계단이 길어진 만큼 출구 네 곳도 선로를 따라 5.4~5.7 m 바깥으로 옮겼다. 앞뒤의 비탈은 소래포구 쪽 13‰, 호구포 쪽 10‰쯤이 된다(셈).

안전문 위의 띠는 어천~사리, 달월~송도, 인하대, 숭의에서 주황색이고 초지에서는 하늘색이다. 모두 승강장 사진으로 확인했다.

[큰 지붕 검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/suin-station.test.mjs)와 [역사 검사](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/tests/suin-hall.test.mjs)는 두 방향 모두에서 뼈대, 기둥, 벽이 차량과 전차선 공간을 침범하지 않는지 확인한다.

## 역 앞마당과 정면

청량리·왕십리, 어천·야목·사리와 달월~송도의 점자판은 승강장을 따라 이어지지 않고 문 앞에만 주황색 조각으로 놓인다. 안전문을 단 뒤의 사진(청량리, 왕십리, 어천, 야목, 사리, 달월, 소래포구, 남동인더스파크, 원인재, 송도)에서 확인했다. 월곶, 인천논현, 호구포, 연수는 안전문 설치 전 사진에 노란 줄이 있지만 이웃 역처럼 바뀐 것으로 추정했다. 4호선과 함께 쓰는 한대앞~오이도는 그대로 두었다.

왕십리와 소래포구 회색 바닥에는 짙은 0.6 m 판을 드문드문 [섞었다](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/dark-slabs.ts). 사진에서 확인한 무늬이지만 줄 수와 간격(왕십리 3.6 m, 소래포구 4.8 m)은 추정이다.

[앞마당 모듈](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/stations/forecourt.ts)은 바닥 포장, 세로 역명 기둥, 출입구 위 파란 판, 지붕 덮인 보행로, 깃대를 만든다. 포장은 지형 높이를 따라가고, 지도에 차도나 측선이 있는 곳에서는 끊긴다. 색과 줄눈은 사진에 맞췄고, 포장 넓이와 높이 값은 모두 문 높이 2.1 m를 기준으로 한 추정이다.

| 역 | 사진에서 옮긴 것 |
|---|---|
| 어천 | 아치 창 사이의 남색 글자, 갈색 출입구 처마와 보행로, 세로 역명 기둥, 밝은 포장 |
| 야목 | 왼쪽 아래에서 오른쪽 위로 휘어 오르는 노란 지붕선, 그 아래 물결 모양의 밝은 벽과 푸른 유리, 지붕선을 가로지르는 승강기 탑, 주황 벽 위의 글자, 끝 벽의 유리와 글자 |
| 사리 | 황토색 테와 초록 기둥 아래로 오르는 에스컬레이터 출입구, 붉은 벽돌 포장 |
| 달월 | 활처럼 휜 주황 벽, 가운데가 넓은 흰 처마, 벽돌색 기둥 사이의 긴 창, 옆문과 세로 역명 기둥 |
| 월곶 | 유리창 위의 파란 글자, 하늘색 기둥 사이의 유리 출입구, 파란 처마, 밝은 광장 |
| 소래포구 | 흰 띠 위의 큰 파란 글자, 청록 처마와 굵은 기둥 네 개 |
| 호구포 | 지붕보다 높은 역명 탑. 황토색, 풀색, 회색 판을 흩어 붙였고 옆면은 유리다. 탑이 선 쪽은 확인하지 못했다. |
| 남동인더스파크 | 유리 위의 글자, 노란 처마의 파란 판, 벽돌 포장 |
| 연수 | 옥상 철망 틀에 세운 글자, 깃대, 벽돌 포장 |
| 송도 | 높은 흰 벽의 큰 글자, 흩어진 분홍 판, 깃대와 세로 역명 기둥, 어두운 줄이 있는 광장 |

월곶, 소래포구, 인천논현, 호구포의 외벽 역명은 파란 판이 아니라 벽에 붙인 글자다. 앞마당의 나무와 화단, 자전거 거치대는 만들지 않았다.

## 역 사이의 고가와 둑

OpenStreetMap에서 다리로 표시된 수인선 구간을 [둑과 고가 자료](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/src/scene/rail-ground.ts)에 넣었다. 달월을 나선 뒤부터 인천논현 뒤까지는 거의 이어진 고가이고, 야목→사리에도 약 1.6 km 고가가 있다. 이전에는 이 구간이 모두 흙 둑이었다. 교각 간격과 모양은 공용 모델이다. 20 m보다 짧은 다리는 대부분 넣지 않았다. 고가 가장자리의 가로대 난간은 [야목→사리 운전실 영상](https://www.youtube.com/watch?v=9Ea7jFvnkZQ) 69~81초를 보고 만들었고, 월곶부터 인천 쪽의 난간과 방음벽은 확인하지 못해 같은 난간을 썼다.

오목천→어천에서는 굴을 나온 선로가 논 위의 둑과 다리로 간다. 두 역의 지면을 직선으로 이은 기준면이 실제 땅보다 높아 2.6 km 동안 옹벽이 서 있던 것을 없앴고, 선로 높이는 지형에 견주어 어림했다. 굴 바로 뒤 양쪽과 그다음 오른쪽의 회색 방음벽은 같은 영상 18~36초에서 확인했다. 빠르게 돌린 영상이라 벽이 시작하고 끝나는 자리는 정확하지 않다.

호구포 바깥벽은 답사 사진처럼 옅은 회갈색 가로판에 기운 유리 띠가 1층 위까지 내려오고, 1층은 짙은 청록 유리다. 역명 글자는 승강기 탑에만 있다. 띠 간격은 추정이다.
