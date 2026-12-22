# 수인선 구간 고가역의 지붕

[역 모듈](../src/scene/stations/suin.ts)은 월곶, 소래포구, 인천논현, 호구포, 원인재의 지붕, 바깥 창벽, 승강장 기둥, 선로 아래 역사를 만든다. 의자, 역명판, 행선판, 안전문, 계단은 공용 승강장 모델을 그대로 쓴다. 달월과 남동인더스파크는 사진에서도 승강장마다 지붕이 따로 있어 공용 모델을 유지한다.

도면은 구하지 못했다. 처마와 마루 높이, 뼈대 간격, 벽판 크기는 사진 속 사람, 안전문, 표지 크기로 추정했다. 승강장 길이와 폭, 두 승강장 사이의 거리는 기존 노선 자료를 쓴다.

| 역 | 사진에서 확인한 모습 | 근거 | 추정한 값 |
|---|---|---|---|
| 월곶 | 흰 곡선 뼈대에 흰 막을 씌웠다. 바깥에서는 뾰족하게 늘어진 막과 가는 기둥이 한 칸마다 되풀이된다. 선로 위에는 긴 채광창이 있다. | [승강장](https://commons.wikimedia.org/wiki/File:Q547111_Wolgot_A02.jpg), [외관](https://commons.wikimedia.org/wiki/File:Seoul_K252_Wolgot_Building.jpg) | 처마 5.7 m, 마루 9.6 m, 한 칸 8.2 m |
| 소래포구 | 구멍 난 곡선 보와 갈색 골판 천장이 선로와 승강장을 함께 덮는다. 바깥벽은 거의 전부 유리다. 표지 기둥은 가는 관 네 개와 금속 받침으로 되어 있다. | [2021년 승강장](https://commons.wikimedia.org/wiki/File:20210803_%EC%86%8C%EB%9E%98%ED%8F%AC%EA%B5%AC%EC%97%AD_%EC%8A%B9%EA%B0%95%EC%9E%A5.jpg), [외관](https://commons.wikimedia.org/wiki/File:%EC%86%8C%EB%9E%98%ED%8F%AC%EA%B5%AC%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EA%B5%AC_%EC%86%8C%EB%9E%98%EC%97%AD%EB%A1%9C_%EB%B0%A9%EB%A9%B4.jpg) | 처마 5.9 m, 마루 9.7 m |
| 인천논현 | 곧은 지붕면 두 개가 선로 위 채광창 쪽으로 올라간다. 굵은 흰 원기둥이 있고, 바깥 창 위에 반원 틀이 줄지어 있다. | [승강장](https://commons.wikimedia.org/wiki/File:Incheon_Nonhyeon_Station_platform.JPG), [외관](https://commons.wikimedia.org/wiki/File:%EC%9D%B8%EC%B2%9C%EB%85%BC%ED%98%84%EC%97%AD_2026%EB%85%84_1%EC%9B%94%EC%9D%98_%ED%92%8D%EA%B2%BD.jpg) | 처마 6.7 m, 마루 9.3 m. 반원 틀 간격 5.4 m |
| 호구포 | 낮은 맞배지붕과 회색 철골, 좁은 채광창이 있다. 벽은 위쪽이 막혀 있고 비스듬한 유리 띠가 벽을 가른다. | [승강장](https://commons.wikimedia.org/wiki/File:Hogupo_Station_platform.JPG), [외관](https://commons.wikimedia.org/wiki/File:Hogupo_Station.JPG) | 처마 7.1 m, 마루 9.2 m. 유리 띠 간격 9.4 m |
| 원인재 | 얕은 곡면 지붕의 보에 둥근 구멍이 있다. 베이지색 벽판 위에 큰 창이 있고 벽 기둥에 역명판이 붙는다. | [승강장](https://commons.wikimedia.org/wiki/File:Q20399_Woninjae_A02.jpg) | 처마 5.9 m, 마루 8.9 m. 둥근 구멍은 네모난 틈으로 줄여 표현했다. |

높이는 모두 레일 윗면 기준이다.

선로 아래 역사는 승강장 가운데 40~46 m 구간에만 둔다. 출입구 유리와 색 띠, 역명은 양쪽에 같은 모양으로 넣었다. 실제 건물의 길이와 출입구 위치는 확인하지 못했다. 호구포의 역명 탑, 인천논현의 바깥 계단, 소래포구의 휘어진 정면은 만들지 않았다.

[검사](../tests/suin-station.test.mjs)는 두 방향 모두에서 뼈대, 기둥, 벽이 차량과 전차선 공간을 침범하지 않는지 확인한다.
