# 3~8호선 지상 출구의 모양

지상 출구의 위치와 크기는 [수도권 역 외부 출입구](seoul-subway-entrances.md)의 자료를 쓴다. 이 문서는 그 위에 더한 표지 기둥, 돌기둥, 난간, 경사 지붕을 설명한다. 자료는 `native/metal/src/port/data/exit-form.json`, 형상은 `src/scene/stations/exit-form.ts`에 있다.

사진에서 모양을 확인한 출구를 자료에 넣었다. 다만 3·4호선에 새로 더한 출구 가운데 사진이 없는 곳은 같은 역의 번호가 가까운 출구를 따랐다. 어느 출구가 사진을 본 것인지는 [3·4호선에 더한 출구](seoul-subway-entrances.md#34호선에-더한-출구) 표에 있다. 자료에 없는 출구와 다른 노선은 공용 형상을 그대로 쓴다.

| 자료 | 모양 | 출구 수 |
|---|---|---:|
| `teal` | 노란 머리와 청록 몸체를 원기둥 위에 올린 표지. 역명을 세로로 쓴다. | 200 |
| `blue` | 청록 표지와 같은 모양에 파란 몸체. 일산선·과천선·안산선 역에 있다. | 115 |
| `black` | 땅에서 바로 서는 검은 사각 표지 기둥. 노란 머리 아래에 출구 번호가 있다. 7·8호선 역은 아래 두 형식으로 따로 만든다. | 196 |
| `slope` | 계단을 따라 뒤로 낮아지는 유리 지붕과 옆 유리 | 147 |
| `stone` | 덮개 없는 계단 입구 양쪽의 화강암 기둥. "지하철입구"를 새겼다. | 139 |
| `iron` | 낮은 벽 위의 검은 무늬 난간 | 150 |
| `cap` | 둥근 기둥에 얹은 두꺼운 금속 지붕. 모서리가 둥글고 옆이 트였다. | 45 |
| `bow` | `slope` 가운데 지붕이 활처럼 휘어 뒤쪽 턱까지 내려오고 입구 앞으로 내민 출구 | 6 |
| `fan` | `bow` 가운데 옆 턱의 한 점에서 지붕 테두리로 철골이 부챗살처럼 퍼지는 출구 | 1 |
| `city` | `slope` 가운데 서울교통공사 표준 차양. 테두리와 앞 기둥은 짙은 보랏빛 회색, 안쪽 살은 은회색이고 앞 보 아래에 가는 짙은 갈색 역명판을 매단다. 사진을 보았거나 차양 색 자료가 같은 출구에만 적었다. | 44 |
| `beak` | `city` 가운데 지붕 앞선이 한쪽으로 비스듬히 튀어나오고 그쪽 기둥이 휜 출구. 값은 들어가면서 본 방향(`left`, `right`)이고 출구 사진에서 읽었다. 튀어나온 길이 1 m는 추정이다. | 22 |
| `truss` | 격자 보가 받치는 얇은 판 지붕. 길 쪽이 높고 옆 기둥이 바깥으로 기운다. | 3 |
| `gable` | `truss` 가운데 지붕이 낮은 박공인 출구 | 1 |
| `barrel` | 입구의 곧은 가로대 뒤로 솟은 반원통 유리 지붕 | 1 |
| `poleSide` | 표지 기둥이 선 쪽. 들어가면서 본 방향(`left`, `right`)이고 사진에서 읽었다. 적지 않은 출구는 자리가 있는 왼쪽부터 세운다. | 6 |
| `flare` | 길 쪽으로 갈수록 높고 넓어지는 얇은 금속판 지붕. 앞은 둥근 기둥, 뒤는 짙은 각기둥이 받치고 지붕에 역명판이 없다. 앞 끝 3.2 m, 뒤 끝 2.55 m는 추정이다. | 4 |
| `plate` | 돌기둥에 `편의시설 이용안내` 판이 붙은 쪽. 들어가면서 본 방향(`left`, `right`)이고 사진에서 읽었다. 적지 않은 출구에는 판이 없다. | 94 |
| `pier` | 굵은 돌기둥 두 개에 얹어 길 쪽으로 들린 얇은 지붕과 뒤의 유리 상자. 번호판이 지붕 밑에 달린다. | 42 |
| `round` | 난간 없이 뒤로 갈수록 높아지는 둥근 화강암 옆벽 | 2 |
| `glaze` | 청록이나 갈색이 도는 유리. 첫 색은 지붕, 둘째 색은 옆 유리이다. | 22 |
| `visor` | 입구 위로 솟은 유리 상자와 앞으로 내민 유리 차양 | 2 |
| `head` | `slope` 지붕의 입구 쪽 모양. `board`는 뒤로 기운 하늘색 관 둘과 그 사이의 흰 머리판, `frame`은 넓고 밝은 테, `lip`은 앞으로 내민 평평한 유리 지붕 | 8 |
| `shell` | 흰 강관을 삼각형으로 엮은 그물에 유리를 끼운 큰 자유 곡면 지붕. 나뭇가지처럼 갈라진 기둥 넷과 낮은 쪽의 승강기 집이 함께 있다. `shell-roof.ts`에서 만들고, 크기와 높이, 기둥 자리는 사진과 지도의 길에 맞춘 추정이다. 지붕 밑 땅속 광장과 위층으로 트인 홀은 만들지 않았다 | 1 |
| `mouth` | 입구를 채운 에스컬레이터(`e`)와 계단(`s`)의 순서. 길에서 볼 때 왼쪽부터 적는다. | 253 |
| `steps` | 보도에서 입구 앞 화강암 바닥까지 오르는 단의 수(1~4) | 380 |

## 7·8호선의 검은 표지 기둥

`native/metal/src/port/scene/stations/exit_pillar.rs`가 47역의 검은 기둥을 사진의 두 형식으로 만든다.

| 형식 | 역 | 모양 | 사진 |
| --- | --- | --- | --- |
| 세 칸 | 1996~2000년에 연 역 | 0.455 m 각, 3.7 m. 노란 머리, 번호 칸, 역명 칸 사이가 갈라지고 볼트 박은 바닥판에 선다 | 1418, 20750, 20763, 20812 |
| 한 몸, 가로 홈 | 부천종합운동장~굴포천 | 0.32 m 각, 4.1 m. 아래쪽에 가는 가로 홈 | 5706, 41969, 41972 |
| 한 몸, 세로 홈 | 별내~암사역사공원 | 같은 크기, 더 짙은 색. 아래쪽에 세로 홈, 승강기 그림 | 24678, 29285, 29288 |
| 한 몸, 민무늬 | 산곡, 석남 | 같은 크기, 홈 없음 | 43533, 44420 |

- 색과 글자의 차례는 사진에서 읽었고 높이와 굵기는 옆의 차양과 계단에 견준 추정이다.
- 노선 원에는 1~9호선과 별내의 경춘선, 석남의 인천 2호선만 있다. 상봉 같은 역의 다른 노선은 빠져 있다.
- 병기역명, 별내 4번의 노란 빗금 띠, 최근에 새로 바꾼 중계 4번과 내방 3번의 기둥은 만들지 않았다. 철도 그림은 상표가 없는 일반 모양이다.

높이와 굵기는 사진 속 사람과 계단에 견준 추정이다. 청록 표지의 꼭대기는 약 4.0 m, 검은 표지는 약 3.8 m, 돌기둥은 약 1.5 m, 난간 위는 약 1.5 m, 금속 지붕의 아랫면은 약 2.6 m, 돌기둥 지붕의 앞 끝은 약 3.1 m로 두었다. 표지 기둥은 출구 옆이나 앞에 빈 보도가 있을 때만 세우며, 실제로 선 쪽과 다를 수 있다.

단의 수는 5·6호선 출구 사진 126장에서 단이 또렷이 보이는 곳만 세었다. 한 단의 높이 15.5 cm, 디딤 32 cm, 입구 앞 바닥 1.1 m는 추정이다. 사진이 아래쪽에서 잘렸거나 경사로가 앞을 차지한 출구, 지도에서 앞 여유가 없는 거여 2번·답십리 7번·마천 1번·안암 1번은 넣지 않았다. 실제 단은 옆으로도 돌아가는 곳이 많지만 앞쪽만 만들고 옆은 조금 넓히기만 했다.

에스컬레이터가 있는 입구는 사진에서 손잡이와 감지 기둥이 보이는 5·6호선 출구에만 넣었다. 손잡이 높이 0.93 m와 기울기 30도는 흔한 에스컬레이터를 따랐고, 입구 안쪽 끝은 어둡게 막혀 있어 내려가는 손잡이가 바닥 밑으로 사라진다. 청구 3번은 넓은 계단 가운데에 난간이 있다.

이 출구들과 사진에서 폭이 넓은 양평 1번, 광화문 1·8번, 목동 3·4번은 입구 폭을 3.9~6.0 m로 넓혔다. 폭은 사람과 에스컬레이터에 견준 추정이다. 양옆의 빈 보도 안에서만 넓혔기 때문에 한쪽이 막힌 신정 1번, 역촌 2번, 디지털미디어시티 2번, 광화문 5번, 버티고개 3번은 중심이 0.4~0.9 m 옮겨졌고, 여유가 없는 대흥 1번은 3.0 m에 그쳤다.

## 출구별 적용

| 역 | 출구 | 적용 | 사진 |
|---|---:|---|---|
| 가산디지털단지 | 3 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-746-Gasan-digital-complex-station-entrance-3-20191023-180232.jpg) |
| 가산디지털단지 | 9 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:%EA%B0%80%EC%82%B0%EB%94%94%EC%A7%80%ED%84%B8%EB%8B%A8%EC%A7%80%EC%97%AD_9%EB%B2%88_%EC%B6%9C%EA%B5%AC%2C_2025%EB%85%84_12%EC%9B%94_%EA%B2%A8%EC%9A%B8_%ED%92%8D%EA%B2%BD.jpg) |
| 강남구청 | 1 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-730-Gangnam-gu-office-station-entrance-1-20181123-114554.jpg) |
| 강남구청 | 2 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-730-Gangnam-gu-office-station-entrance-2-20181123-112200.jpg) |
| 강동 | 1 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223281423925) |
| 강동구청 | 3 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-812-Gangdong-gu-office-station-entrance-3-20181125-125938.jpg) |
| 강동구청 | 5 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-812-Gangdong-gu-office-station-entrance-5-20181125-125502.jpg) |
| 개롱 | 3 | 청록 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P553-Gaerong-station-entrance-3-20180915-103206.jpg) |
| 개롱 | 4 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P553-Gaerong-station-entrance-4-20180915-103020.jpg) |
| 개화산 | 1 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-511-Gaehwasan-station-entrance-1-20180914-171430.jpg) |
| 거여 | 1 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:20230401_%EA%B1%B0%EC%97%AC%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 거여 | 2 | 검은 표지, 경사 지붕 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222657347635) |
| 거여 | 4 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P554-Geoyeo-station-entrance-4-20180915-104914.jpg) |
| 고덕 | 3 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:%EA%B3%A0%EB%8D%95%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC_03.jpg) |
| 고덕 | 4 | 청록 표지, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-552-Godeok-station-entrance-4-20180914-124006.jpg) |
| 고려대 | 4 | 청록 표지, 경사 지붕 | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4061) |
| 공릉 | 3 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-716-Gongneung-station-entrance-2-20181122-145122.jpg) |
| 공릉 | 4 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-716-Gongneung-station-entrance-4-20181122-145024.jpg) |
| 광나루 | 1 | 검은 표지, 들린 판 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-546-Gwangnaru-station-entrance-1-20180914-112648.jpg) |
| 광나루 | 2 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-546-Gwangnaru-station-entrance-2-20180914-112532.jpg) |
| 광나루 | 4 | 청록 표지, 돌기둥 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-546-Gwangnaru-station-entrance-4-20180914-112816.jpg) |
| 광화문 | 1 | 돌기둥, 둥근 옆벽 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-533-Gwanghwamun-station-entrance-1-20180915-125414.jpg) |
| 광화문 | 5 | 계단·에스컬레이터 | [사진](https://commons.wikimedia.org/wiki/File:20260509_%EA%B4%91%ED%99%94%EB%AC%B8%EC%97%AD_5%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 광화문 | 7 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:20240413_%EA%B4%91%ED%99%94%EB%AC%B8_7%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 광화문 | 8 | 돌기둥, 둥근 옆벽 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-533-Gwanghwamun-station-entrance-8-20180915-125516.jpg) |
| 광흥창 | 1 | 청록 표지, 경사 지붕 | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220178&key=2211220005) |
| 광흥창 | 2 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:SMRT_Seoul_Subway_Line_6_Gwangheungchang_Station_Entrancde_No.2.jpg) |
| 광흥창 | 4 | 경사 지붕 | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220156&key=2211220005) |
| 광흥창 | 5 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-624-Gwangheungchang-station-entrance-5-20191022-074504.jpg) |
| 광흥창 | 6 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-624-Gwangheungchang-station-entrance-6-20191022-074558.jpg) |
| 구산 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-615-Gusan-station-entrance-1-20191022-114100.jpg) |
| 구산 | 2 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-615-Gusan-station-entrance-2-20191022-113934.jpg) |
| 굴포천 | 1 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Gulpocheon-20121030-3.JPG) |
| 굽은다리 | 1 | 청록 표지, 유리색, 유리 차양, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-entrance-1-20180914-120624.jpg) |
| 굽은다리 | 2 | 청록 표지, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-entrance-2-20180914-120520.jpg) |
| 굽은다리 | 3 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-entrance-3-20180914-120234.jpg) |
| 굽은다리 | 4 | 청록 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-550-Gubeundari-station-entrance-4-20180914-120132.jpg) |
| 길동 | 1 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-549-Gil-dong-station-entrance-1-20180914-114910.jpg) |
| 길동 | 2 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-549-Gil-dong-station-entrance-2-20180914-115104.jpg) |
| 길동 | 3 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-549-Gil-dong-station-entrance-3-20180914-115226.jpg) |
| 김포공항 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223145775520) |
| 까치산 | 3 | 검은 표지, 경사 지붕 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222659644944) |
| 남구로 | 2 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-745-Namguro-station-entrance-2-20191023-160716.jpg) |
| 남성 | 2 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-737-Namseong-station-entrance-2-20191023-131620.jpg) |
| 남성 | 3 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-737-Namseong-station-entrance-3-20191023-131712.jpg) |
| 남한산성입구 | 2 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-822-Namhansanseong-station-entrance-2-20181124-133700.jpg) |
| 남한산성입구 | 3 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-822-Namhansanseong-station-entrance-3-20181124-132856.jpg) |
| 내방 | 3 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-735-Naebang-station-entrance-3-20191022-164240.jpg) |
| 내방 | 4 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-735-Naebang-station-entrance-4-20191022-163838.jpg) |
| 내방 | 5 | 청록 표지, 난간 | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507230197&key=2211220005) |
| 녹사평 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Noksapyeong_Station_20140228_162101.JPG) |
| 녹사평 | 4 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-629-Noksapyeong-station-entrance-4-20181126-160944.jpg) |
| 논현 | 4 | 청록 표지, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-732-Nonhyeon-station-entrance-4-20181123-124316.jpg) |
| 논현 | 5 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-732-Nonhyeon-station-entrance-5-20181123-124254.jpg) |
| 논현 | 6 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-732-Nonhyeon-station-entrance-6-20181123-124102.jpg) |
| 논현 | 10 | 청록 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222853360651) |
| 다산 | 4 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223549812739) |
| 단대오거리 | 1 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-823-Dandaeogeori-station-entrance-1-20181124-134750.jpg) |
| 단대오거리 | 2 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-823-Dandaeogeori-station-entrance-2-20181124-135220.jpg) |
| 단대오거리 | 3 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-823-Dandaeogeori-station-entrance-3-20181124-141230.jpg) |
| 단대오거리 | 7 | 검은 표지, 돌기둥 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222813205640) |
| 답십리 | 5 | 청록 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:%EB%8B%B5%EC%8B%AD%EB%A6%AC%EC%97%AD_5%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 답십리 | 7 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-542-Dapsimni-station-entrance-7-20180915-075210.jpg) |
| 답십리 | 8 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-542-Dapsimni-station-entrance-8-20180915-075050.jpg) |
| 대흥 | 1 | 검은 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-625-Daeheung-station-entrance-1-20191022-072540.jpg) |
| 대흥 | 2 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-625-Daeheung-station-entrance-2-20191022-072420.jpg) |
| 대흥 | 4 | 청록 표지, 경사 지붕 | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220136&key=2211220005) |
| 도곡 | 1 | 하늘색 표지, 경사 지붕 | [사진](https://blog.hamatokotan.com/station/kr/dogok/) |
| 도곡 | 4 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:%E9%81%93%E8%B0%B7%E9%A7%85%E3%81%AE4%E7%95%AA%E5%87%BA%E5%85%A5%E3%82%8A%E5%8F%A3.jpg) |
| 독바위 | 1 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-613-Dokbawi-station-entrance-1-20191022-111418.jpg) |
| 돌곶이 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-643-Dolgoji-station-entrance-1-20181125-142920.jpg) |
| 돌곶이 | 2 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-643-Dolgoji-station-entrance-2-20181125-143056.jpg) |
| 돌곶이 | 5 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-643-Dolgoji-station-entrance-5-20181125-143348.jpg) |
| 동구릉 | 1 | 검은 표지 | [사진](https://mediahub.seoul.go.kr/archives/2011979) |
| 동구릉 | 5 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223545492586) |
| 둔촌동 | 1 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P549-Dunchon-dong-station-entrance-1-20180915-092112.jpg) |
| 디지털미디어시티 | 1 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-618-Digital-media-city-station-entrance-1-20191023-090018.jpg) |
| 디지털미디어시티 | 2 | 청록 표지, 경사 지붕, 에스컬레이터·에스컬레이터·계단 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-618-Digital-media-city-station-entrance-2-20191022-092106.jpg) |
| 디지털미디어시티 | 5 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-618-Digital-media-city-station-entrance-5-20191023-085902.jpg) |
| 마곡 | 1 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:20241026_%EB%A7%88%EA%B3%A1%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 마들 | 6 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-712-Madeul-station-entrance-6-20181122-134200.jpg) |
| 마들 | 7 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-712-Madeul-station-entrance-7-20181122-134440.jpg) |
| 마들 | 8 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-712-Madeul-station-entrance-8-20181122-134622.jpg) |
| 마장 | 1 | 검은 표지, 돌기둥 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222657261571) |
| 마장 | 3 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-541-Majang-station-entrance-3-20180915-073814.jpg) |
| 마장 | 4 | 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-541-Majang-station-entrance-4-20180915-073644.jpg) |
| 마천 | 1 | 청록 표지, 유리색, 반원통 지붕, 계단·에스컬레이터·에스컬레이터 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P555-Macheon-station-entrance-1-20180915-110058.jpg) |
| 마포 | 3 | 검은 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-528-Mapo-station-entrance-3-20180915-140440.jpg) |
| 마포 | 4 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-528-Mapo-station-entrance-4-20180915-140644.jpg) |
| 마포구청 | 1 | 청록 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-620-Mapo-gu-office-station-entrance-1-20191022-085310.jpg) |
| 마포구청 | 2 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-620-Mapo-gu-office-station-entrance-2-20191022-085034.jpg) |
| 마포구청 | 4 | 청록 표지 | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2512220271&key=2211220005) |
| 먹골 | 5 | 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-718-Meokgol-station-entrance-5-20181122-150514.jpg) |
| 먹골 | 6 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-718-Meokgol-station-entrance-6-20181122-150352.jpg) |
| 면목 | 1 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222659461437) |
| 면목 | 2 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-721-Myeonmok-station-entrance-2-20181123-091706.jpg) |
| 명일 | 2 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-entrance-2-20180914-123022.jpg) |
| 명일 | 3 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-entrance-3-20180914-122746.jpg) |
| 명일 | 4 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-551-Myeongil-station-entrance-4-20180914-122700.jpg) |
| 목동 | 1 | 경사 지붕, 유리색, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Mokdong_Station_exit_1_in_2018.jpg) |
| 목동 | 3 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-520-Mok-dong-station-entrance-3-20180915-154820.jpg) |
| 목동 | 4 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-520-Mok-dong-station-entrance-4-20180915-154712.jpg) |
| 목동 | 7 | 경사 지붕 | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507250345&key=2211220005) |
| 목동 | 8 | 검은 표지, 돌기둥, 난간 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222672586213) |
| 몽촌토성 | 4 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-813-Mongchontoseong-station-entrance-4-20181125-123526.jpg) |
| 몽촌토성 | 5 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-813-Mongchontoseong-station-entrance-5-20181125-123700.jpg) |
| 문정 | 1 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-818-Munjeong-station-entrance-1-20181124-161714.jpg) |
| 문정 | 2 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-818-Munjeong-station-entrance-2-20181124-161546.jpg) |
| 미사 | 1 | 검은 표지 | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=3765) |
| 미사 | 2 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:20200808_%EB%AF%B8%EC%82%AC%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 미사 | 9 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222295540120) |
| 반포 | 6 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:733_Banpo_Exit_No.6.jpg) |
| 발산 | 1 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-515-Balsan-station-entrance-1-20180915-164746.jpg) |
| 발산 | 8 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-515-Balsan-station-entrance-8-20180915-164420.jpg) |
| 발산 | 9 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-515-Balsan-station-entrance-9-20180915-164706.jpg) |
| 방이 | 1 | 청록 표지, 들린 판 지붕, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P551-Bangi-station-entrance-1-20180915-095508.jpg) |
| 방화 | 1 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-510-Banghwa-station-entrance-1-20180914-173302.jpg) |
| 방화 | 2 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-510-Banghwa-station-entrance-2-20180914-173134.jpg) |
| 방화 | 3 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-510-Banghwa-station-entrance-3-20180914-172916.jpg) |
| 방화 | 4 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-510-Banghwa-station-entrance-4-20180914-173018.jpg) |
| 버티고개 | 2 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-632-Beotigogae-station-entrance-2-20181125-161614.jpg) |
| 버티고개 | 3 | 청록 표지, 격자 보 지붕, 에스컬레이터·계단·에스컬레이터 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-632-Beotigogae-station-entrance-3-20181125-161416.jpg) |
| 별내 | 4 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223559869677) |
| 보라매 | 5 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-742-Boramae-station-entrance-5-20191023-150722.jpg) |
| 보라매 | 6 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:20240130_%EB%B3%B4%EB%9D%BC%EB%A7%A4%EC%97%AD_6%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 보라매 | 7 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-742-Boramae-station-entrance-7-20191023-150302.jpg) |
| 보라매 | 8 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-742-Boramae-station-entrance-8-20191023-150142.jpg) |
| 보문 | 3 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-638-Bomun-station-entrance-3-20181125-164240.jpg) |
| 복정 | 1 | 검은 표지, 난간 | [사진](https://commons.wikimedia.org/wiki/File:820_Bokjeong_exit_1.JPG) |
| 봉화산 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Bonghwasan_Seouruiryowon_Station_20140228_171922.JPG) |
| 봉화산 | 3 | 청록 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223587721570) |
| 봉화산 | 4 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-647-Bonghwasan-station-entrance-4-20181125-135838.jpg) |
| 봉화산 | 5 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-647-Bonghwasan-station-entrance-5-20181125-135642.jpg) |
| 부천종합운동장 | 1 | 검은 표지 | [사진](https://m.blog.naver.com/digmon2001/223242304101) |
| 부천종합운동장 | 2 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223659081221) |
| 부천종합운동장 | 5 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:20230629_%EB%B6%80%EC%B2%9C%EC%A2%85%ED%95%A9%EC%9A%B4%EB%8F%99%EC%9E%A5%EC%97%AD_5%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 사가정 | 1 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-722-Sagajeong-station-entrance-1-20181123-092938.jpg) |
| 사가정 | 2 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-722-Sagajeong-station-entrance-2-20181123-093122.jpg) |
| 산곡 | 7 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222787059768) |
| 산성 | 1 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-821-Sanseong-station-entrance-1-20181124-131612.jpg) |
| 산성 | 2 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-821-Sanseong-station-entrance-2-20181124-130556.jpg) |
| 산성 | 3 | 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul_subway_821_Sanseong_station_entrance_3.jpg) |
| 삼각지 | 7 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:628_Samgakji_Exit_7.JPG) |
| 삼산체육관 | 3 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223322026460) |
| 상도 | 1 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20211115_%EC%83%81%EB%8F%84%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 상도 | 3 | 난간 | [사진](https://commons.wikimedia.org/wiki/File:20211115_%EC%83%81%EB%8F%84%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 상도 | 4 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-739-Sangdo-station-entrance-4-20191023-140102.jpg) |
| 상동 | 1 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223466753296) |
| 상봉 | 1 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-720-Sangbong-station-entrance-1-20181122-160352.jpg) |
| 상수 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-623-Sangsu-station-entrance-1-20191022-080026.jpg) |
| 상수 | 2 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-623-Sangsu-station-entrance-2-20191022-075832.jpg) |
| 상수 | 3 | 경사 지붕, 유리색 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-623-Sangsu-station-entrance-3-20191022-075652.jpg) |
| 상월곡 | 2 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-642-Sangwolgok-station-entrance-2-20181125-142130.jpg) |
| 상일동 | 1 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-553-Sangil-dong-station-entrance-1-20180914-125506.jpg) |
| 상일동 | 4 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:553_%EC%83%81%EC%9D%BC_4%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 상일동 | 8 | 검은 표지, 경사 지붕 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222657289792) |
| 새절 | 3 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-616-Saejeol-station-entrance-3-20191022-095518.jpg) |
| 새절 | 4 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-616-Saejeol-station-entrance-4-20191022-095412.jpg) |
| 서대문 | 1 | 검은 표지, 돌기둥, 난간 | [사진](https://www.kric.go.kr/jsp/board/portal/sub05/res/themeEssayDetail.jsp?board_seq=4055) |
| 서대문 | 3 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-532-Seodaemun-station-entrance-3-20180915-131416.jpg) |
| 서대문 | 4 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-532-Seodaemun-station-entrance-4-20180915-131258.jpg) |
| 석촌 | 1 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-815-Seokchon-station-entrance-1-20181125-115826.jpg) |
| 석촌 | 6 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:20230325_%EC%84%9D%EC%B4%8C%EC%97%AD_6%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 송정 | 1 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-513-Songjeong-station-entrance-1-20180915-170942.jpg) |
| 송정 | 2 | 경사 지붕 | [사진](https://history.seoul.go.kr/archive/bbsctt/view.do?bbscttSn=2507250182&key=2211220005) |
| 송정 | 3 | 검은 표지, 경사 지붕 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222800015621) |
| 송파 | 1 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-816-Songpa-station-entrance-1-20181125-113952.jpg) |
| 송파 | 2 | 검은 표지, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-816-Songpa-station-entrance-2-20181125-114118.jpg) |
| 수락산 | 2 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-711-Suraksan-station-entrance-2-20181122-132624.jpg) |
| 수락산 | 3 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-711-Suraksan-station-entrance-3-20181122-132432.jpg) |
| 수진 | 3 | 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-825-Sujin-station-entrance-3-20181124-143822.jpg) |
| 수진 | 4 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-825-Sujin-station-entrance-4-20181124-144022.jpg) |
| 숭실대입구 | 3 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:20200905_%EC%88%AD%EC%8B%A4%EB%8C%80%EC%9E%85%EA%B5%AC%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 숭실대입구 | 4 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-738-Soongsil-university-station-entrance-4-20191023-133924.jpg) |
| 신금호 | 3 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-538-Singeumho-station-entrance-3-20180914-075834.jpg) |
| 신대방삼거리 | 3 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-741-Sindaebangsamgeori-station-entrance-3-20191023-145228.jpg) |
| 신대방삼거리 | 4 | 난간 | [사진](https://commons.wikimedia.org/wiki/File:20210604_%EC%8B%A0%EB%8C%80%EB%B0%A9%EC%82%BC%EA%B1%B0%EB%A6%AC%EC%97%AD_4%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 신정 | 1 | 검은 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-519-Sinjeong-station-entrance-1-20180915-160058.jpg) |
| 신정 | 3 | 검은 표지, 돌기둥, 난간 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222672579947) |
| 신중동 | 1 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Sinjungdong-20121030-3.JPG) |
| 신풍 | 1 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20201004_%EC%8B%A0%ED%92%8D%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신풍 | 2 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:20201004_%EC%8B%A0%ED%92%8D%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신풍 | 3 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-743-Sinpung-station-entrance-3-20191023-152218.jpg) |
| 신풍 | 4 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:20201004_%EC%8B%A0%ED%92%8D%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신풍 | 5 | 청록 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:20201004_%EC%8B%A0%ED%92%8D%EC%97%AD_5%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 신흥 | 3 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-824-Sinheung-station-entrance-3-20181124-142852.jpg) |
| 신흥 | 4 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-824-Sinheung-station-entrance-4-20181124-142740.jpg) |
| 아차산 | 3 | 청록 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-545-Achasan-station-entrance-3-20180914-110946.jpg) |
| 아차산 | 4 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-545-Achasan-station-entrance-4-20180914-111112.jpg) |
| 아차산 | 5 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-545-Achasan-station-entrance-5-20180914-111208.jpg) |
| 안암 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-639-Anam-station-entrance-1-20181125-151542.jpg) |
| 안암 | 2 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-639-Anam-station-entrance-2-20181125-151826.jpg) |
| 안암 | 3 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:An-am_Subway_Station_-_panoramio.jpg) |
| 암사 | 4 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-810-Amsa-station-entrance-4-20180914-134226.jpg) |
| 암사역사공원 | 3 | 검은 표지 | [사진](https://mediahub.seoul.go.kr/archives/2011952) |
| 애오개 | 1 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-530-Aeogae-station-entrance-1-20180915-134656.jpg) |
| 애오개 | 2 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-530-Aeogae-station-entrance-2-20180915-134548.jpg) |
| 양평 | 1 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-522-Yangpyeong-station-entrance-1-20180915-153342.jpg) |
| 양평 | 2 | 청록 표지, 유리색, 유리 차양, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-522-Yangpyeong-station-entrance-2-20180915-153254.jpg) |
| 어린이대공원 | 2 | 검은 표지, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-726-Childrens-grand-park-station-entrance-2-20181123-102538.jpg) |
| 어린이대공원 | 3 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-726-Childrens-grand-park-station-entrance-3-20181123-102814.jpg) |
| 어린이대공원 | 4 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Q68853_Children%27s_Grand_Park_A04.jpg) |
| 여의나루 | 1 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222717695603) |
| 여의나루 | 2 | 검은 표지, 들린 판 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20260424_%EC%97%AC%EC%9D%98%EB%82%98%EB%A3%A8%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 여의나루 | 4 | 검은 표지, 경사 지붕, 유리색, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-527-Yeouinaru-station-entrance-4-20180915-141950.jpg) |
| 역촌 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-entrance-1-20191022-103912.jpg) |
| 역촌 | 2 | 검은 표지, 격자 보 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-entrance-2-20191022-115052.jpg) |
| 역촌 | 4 | 격자 보 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-611-Yeokchon-station-entrance-4-20191022-104708.jpg) |
| 영등포시장 | 1 | 청록 표지, 유리색, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-524-Yeongdeungpo-market-station-entrance-1-20180915-150126.jpg) |
| 영등포시장 | 4 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-524-Yeongdeungpo-market-station-entrance-4-20180915-150302.jpg) |
| 오목교 | 4 | 돌기둥, 난간 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222672593819) |
| 온수 | 2 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-750-Onsu-station-entrance-2-20191023-172152.jpg) |
| 올림픽공원 | 1 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P550-Olympic-park-station-entrance-1-20180915-093908.jpg) |
| 올림픽공원 | 2 | 청록 표지, 들린 판 지붕, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-P550-Olympic-park-station-entrance-2-20180915-094106.jpg) |
| 용마산 | 1 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-723-Yongmasan-station-entrance-1-20181123-094814.jpg) |
| 용마산 | 3 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul_subway_723_Yongmasan_station_entrance_3_20080605.jpg) |
| 우장산 | 3 | 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-516-Ujangsan-station-entrance-3-20180915-163042.jpg) |
| 우장산 | 4 | 돌기둥 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222800051157) |
| 월곡 | 5 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-641-Wolgok-station-entrance-5-20181125-145306.jpg) |
| 응암 | 3 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-610-Eungam-station-entrance-3-20191022-102126.jpg) |
| 응암 | 4 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-610-Eungam-station-entrance-4-20191022-101948.jpg) |
| 이태원 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-630-Itaewon-station-entrance-1-20181126-155826.jpg) |
| 이태원 | 3 | 청록 표지, 경사 지붕 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222663537364) |
| 장승배기 | 5 | 청록 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-740-Jangseungbaegi-station-entrance-5-20191023-143420.jpg) |
| 장자호수공원 | 1 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223543796251) |
| 장지 | 2 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-819-Jangji-station-entrance-2-20181124-160116.jpg) |
| 장지 | 3 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Q75348_jangji_A03.jpg) |
| 장한평 | 5 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-543-Janghanpyeong-station-entrance-5-20180915-080522.jpg) |
| 장한평 | 6 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-543-Janghanpyeong-station-entrance-6-20180915-080410.jpg) |
| 중계 | 1 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222750266683) |
| 중계 | 4 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-714-Junggye-station-entrance-4-20181122-141824.jpg) |
| 중계 | 6 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-714-Junggye-station-entrance-6-20181122-142250.jpg) |
| 중곡 | 2 | 검은 표지, 경사 지붕 | [사진](https://data.si.re.kr/photo/06F03503Dc60000) |
| 중곡 | 3 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-724-Junggok-station-entrance-3-20181123-100346.jpg) |
| 중화 | 3 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-719-Junghwa-station-entrance-3-20181122-154902.jpg) |
| 증산 | 3 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-617-Jeungsan-station-entrance-3-20191022-093746.jpg) |
| 증산 | 4 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-617-Jeungsan-station-entrance-4-20191022-093634.jpg) |
| 창신 | 3 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-637-Changsin-station-entrance-3-20181125-155054.jpg) |
| 창신 | 4 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-637-Changsin-station-entrance-4-20181125-154930.jpg) |
| 천왕 | 1 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-749-Cheonwang-station-entrance-1-20191023-170900.jpg) |
| 천왕 | 4 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-749-Cheonwang-station-entrance-4-20191023-170724.jpg) |
| 철산 | 3 | 검은 표지, 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-747-Cheolsan-station-entrance-3-20191023-162414.jpg) |
| 철산 | 4 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-747-Cheolsan-station-entrance-4-20191023-162220.jpg) |
| 청구 | 3 | 돌기둥 지붕, 가운데 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Cheonggu-station-entrance-3-20180914-073702.jpg) |
| 청담 | 10 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-729-Cheongdam-station-entrance-10-20181123-110100.jpg) |
| 청담 | 11 | 난간, 돌기둥 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-729-Cheongdam-station-entrance-11-20181123-110216.jpg) |
| 청담 | 12 | 청록 표지, 난간, 돌기둥 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222928107790) |
| 춘의 | 1 | 검은 표지 | [사진](https://m.blog.naver.com/digmon2001/220027742815) |
| 춘의 | 3 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/223466738904) |
| 춘의 | 4 | 검은 표지 | [사진](https://m.blog.naver.com/digmon2001/220027742815) |
| 춘의 | 5 | 검은 표지 | [사진](https://m.blog.naver.com/digmon2001/220027742815) |
| 춘의 | 8 | 검은 표지 | [사진](https://m.blog.naver.com/digmon2001/220027742815) |
| 하계 | 2 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-715-Hagye-station-entrance-2-20181122-143526.jpg) |
| 하계 | 3 | 검은 표지, 경사 지붕 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222750273408) |
| 하남검단산 | 3 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222295561659) |
| 하남시청 | 2 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222295554024) |
| 하남풍산 | 1 | 검은 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222295547157) |
| 한강진 | 2 | 청록 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-entrance-2-20181126-162918.jpg) |
| 한강진 | 3 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-631-Hangangjin-station-entrance-3-20181126-163040.jpg) |
| 행당 | 1 | 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-539-Haengdang-station-entrance-1-20180914-081426.jpg) |
| 행당 | 2 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-539-Haengdang-station-entrance-2-20180914-081532.jpg) |
| 행당 | 4 | 청록 표지 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222866258017) |
| 화곡 | 2 | 검은 표지, 경사 지붕 | [사진](https://m.blog.naver.com/qkrtmdwns0x/222800069424) |
| 화곡 | 3 | 청록 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-517-Hwagok-station-entrance-3-20180915-161604.jpg) |
| 화곡 | 4 | 검은 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-517-Hwagok-station-entrance-4-20180915-161708.jpg) |
| 화랑대 | 6 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-646-Hwarangdae-station-entrance-6-20181125-134904.jpg) |
| 화랑대 | 7 | 청록 표지, 경사 지붕, 유리색, 에스컬레이터·계단 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-646-Hwarangdae-station-entrance-7-20181125-134532.jpg) |
| 효창공원앞 | 1 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-627-Hyochang-park-station-entrance-1-20191021-075840.jpg) |
| 효창공원앞 | 2 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-627-Hyochang-park-station-entrance-2-20191021-080242.jpg) |
| 효창공원앞 | 3 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-627-Hyochang-park-station-entrance-3-20190121-080330.jpg) |
| 효창공원앞 | 6 | 청록 표지, 경사 지붕, 에스컬레이터 둘 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-627-Hyochang-park-station-entrance-6-20191023-072724.jpg) |

## 남은 차이

- 표지 기둥의 열차 그림은 단순한 도형이고, 아래쪽의 노선 번호 원은 넣지 않았다.
- 난간의 주물 무늬는 엇갈린 살로 줄였다.
- 덮개가 있는 출구 일부에 있는 화강암 기둥, 승강기 출입구, 입구 앞 계단은 만들지 않았다.
- 같은 출구라도 촬영 시기에 따라 표지가 청록에서 검정으로 바뀐 곳이 있다. 두 사진이 있으면 뒤에 찍은 쪽을 따랐다.

## 3·4호선 출구

혜화 1번은 입구의 머리판이 지붕보다 높이 솟고, 동대입구 6번은 지붕의 테가 넓고 밝으며, 선바위 1번은 높은 평지붕이 입구 앞을 덮는다([혜화 1번](https://commons.wikimedia.org/wiki/File:Seoul-metro-420-Hyehwa-station-entrance-1-20181126-093500.jpg), [동대입구 6번](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-entrance-6-20181124-091128.jpg), [선바위 1번](https://commons.wikimedia.org/wiki/File:SMS_435_Seonbawi_Exit_1.jpg)). 선바위의 다른 출구는 사진이 없어 1번 모양을 따랐다. 높이와 내민 길이는 사진 추정이고, 혜화 머리판의 글과 그림은 넣지 않았다.

돌기둥은 지붕 없는 출구에만 세운다. 과천·길음·선바위·숙대입구·인덕원은 유리 지붕 앞에도 돌기둥이 있지만 지붕 기둥과 자리가 겹쳐 아직 만들지 않았다.

양재와 남태령의 금속 지붕은 낮은 벽 바깥에 거칠게 쪼갠 화강암 판을 세워 붙인 모습이다([양재 12번](https://commons.wikimedia.org/wiki/File:Seoul-metro-342-Yangjae-station-entrance-12-20181125-105834.jpg), [남태령 2번](https://commons.wikimedia.org/wiki/File:Namtaeryeong_Stn._434.jpg)). 사진에서 본 출구는 이 둘과 양재 2번이고, 두 역의 나머지 금속 지붕은 같은 모양으로 보았다. 판의 너비 약 36 cm와 튀어나온 정도는 사진 추정이다. 두 역의 옛 사진에는 지붕 위에 검은 네모 표지가 있지만 뒤에 찍은 양재 2·12번과 남태령 1번에는 없어서 만들지 않았다.

| 역 | 출구 | 적용 | 사진 |
|---|---:|---|---|
| 경복궁 | 3 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-entrance-3-20181126-084122.jpg) |
| 경복궁 | 3-1 | 검은 표지, 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-entrance-3-1-20181126-084036.jpg) |
| 경복궁 | 4 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-327-Gyeongbokgung-station-entrance-4-20181126-083958.jpg) |
| 경찰병원 | 1 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-351-National-police-hospital-station-entrance-1-20181124-163824.jpg) |
| 경찰병원 | 2 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-351-National-police-hospital-station-entrance-2-20181124-164122.jpg) |
| 고속터미널 | 5 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Express-bus-terminal-station-entrance-5-20181123-131236.jpg) |
| 과천 | 7 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:438_Gwacheon_Exit_7.JPG) |
| 구파발 | 2 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-320-Gupabal-station-entrance-2-20191022-124400.jpg) |
| 구파발 | 3 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-320-Gupabal-station-entrance-3-20191022-124040.jpg) |
| 금호 | 3 | 청록 표지, 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-334-Geumho-station-entrance-3-20181125-092304.jpg) |
| 금호 | 4 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-334-Geumho-station-entrance-4-20181125-092446.jpg) |
| 길음 | 5 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-417-Gireum-station-entrance-05-20181126-101022.jpg) |
| 길음 | 6 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-417-Gireum-station-entrance-06-20181126-101110.jpg) |
| 남부터미널 | 5 | 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-341-Nambu-bus-terminal-station-entrance-5-20181125-103512.jpg) |
| 남부터미널 | 6 | 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-341-Nambu-bus-terminal-station-entrance-6-20181125-103246.jpg) |
| 남태령 | 3 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-434-Namtaeryeong-station-entrance-3-20181121-133912.jpg) |
| 남태령 | 4 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-434-Namtaeryeong-station-entrance-4-20181121-134016.jpg) |
| 녹번 | 4 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-323-Nokbeon-station-entrance-4-20191022-130814.jpg) |
| 녹번 | 5 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-323-Nokbeon-station-entrance-5-20191022-130700.jpg) |
| 대청 | 3 | 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-347-Daecheong-station-entrance-3-20181123-155036.jpg) |
| 대화 | 1 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20241020_%EB%8C%80%ED%99%94%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 독립문 | 2 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-326-Dongnimmun-station-entrance-2-20181123-170906.jpg) |
| 동대입구 | 5 | 검은 표지, 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-entrance-5-20181124-090452.jpg) |
| 동대입구 | 6 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-332-Dongguk-university-station-entrance-6-20181124-091128.jpg) |
| 매봉 | 1 | 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-343-Maebong-station-entrance-1-20181124-172342.jpg) |
| 매봉 | 2 | 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-343-Maebong-station-entrance-2-20181124-172506.jpg) |
| 명동 | 1 | 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-424-Myeongdong-station-entrance-01-20181124-082338.jpg) |
| 명동 | 2 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-424-Myeongdong-station-entrance-02-20181124-082650.jpg) |
| 명동 | 3 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-424-Myeongdong-station-entrance-03-20181124-082756.jpg) |
| 무악재 | 1 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-325-Muakjae-station-entrance-1-20191022-141758.jpg) |
| 무악재 | 2 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-325-Muakjae-station-entrance-2-20191022-141910.jpg) |
| 미아 | 1 | 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-415-Mia-station-entrance-1-20181126-103904.jpg) |
| 미아 | 7 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-415-Mia-station-entrance-7-20181126-104132.jpg) |
| 미아사거리 | 1 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-416-Miasageori-station-entrance-1-20181126-102424.jpg) |
| 범계 | 7 | 파란 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Beomgye_Station_Exit_7.jpg) |
| 별내별가람 | 2 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20240910_%EB%B3%84%EB%82%B4%EB%B3%84%EA%B0%80%EB%9E%8C%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 별내별가람 | 3 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:20240910_%EB%B3%84%EB%82%B4%EB%B3%84%EA%B0%80%EB%9E%8C%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 별내별가람 | 4 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20240910_%EB%B3%84%EB%82%B4%EB%B3%84%EA%B0%80%EB%9E%8C%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 삼각지 | 2 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-Samgakji-station-entrance-02-20181126-153836.jpg) |
| 삼각지 | 6 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:428_Samgakji_Exit_6.JPG) |
| 선바위 | 1 | 파란 표지, 경사 지붕, 평평한 앞 지붕, 청록 유리 | [사진](https://commons.wikimedia.org/wiki/File:SMS_435_Seonbawi_Exit_1.jpg) |
| 성신여대입구 | 1 | 검은 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-418-Sungshin-womens-university-station-entrance-1-20181126-095608.jpg) |
| 성신여대입구 | 2 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Sungshin_Women%27s_Univ._Station_Exit_2_Pole_Sign_1.jpg) |
| 수서 | 4 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-349-Suseo-station-entrance-4-20181123-160506.jpg) |
| 수서 | 5 | 검은 표지, 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-349-Suseo-station-entrance-5-20181123-160600.jpg) |
| 수유 | 7 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-414-Suyu-station-entrance-7-20181126-105722.jpg) |
| 신사 | 2 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-337-Sinsa-station-entrance-2-20181125-100252.jpg) |
| 신사 | 3 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-337-Sinsa-station-entrance-3-20181125-100156.jpg) |
| 신용산 | 2 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-429-Sinyongsan-station-entrance-2-20191022-153402.jpg) |
| 신용산 | 3 | 검은 표지, 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-429-Sinyongsan-station-entrance-3-20191022-153642.jpg) |
| 쌍문 | 1 | 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20220108_%EC%8C%8D%EB%AC%B8%EC%97%AD_1%EB%B2%88_%EC%B6%9C%EA%B5%AC.jpg) |
| 안국 | 2 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-entrance-2-20181126-081342.jpg) |
| 안국 | 3 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-328-Anguk-station-entrance-3-20181126-081446.jpg) |
| 압구정 | 4 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-336-Apgujeong-station-entrance-4-20181125-094348.jpg) |
| 압구정 | 5 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-336-Apgujeong-station-entrance-5-20181125-094010.jpg) |
| 양재 | 11 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-342-Yangjae-station-entrance-11-20181125-105934.jpg) |
| 양재 | 12 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-342-Yangjae-station-entrance-12-20181125-105834.jpg) |
| 이촌 | 1 | 청록 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-430-Ichon-station-entrance-1-20191022-152014.jpg) |
| 이촌 | 5 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-430-Ichon-station-entrance-5-20191022-151744.jpg) |
| 인덕원 | 8 | 파란 표지, 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20200903_%EC%9D%B8%EB%8D%95%EC%9B%90%EC%97%AD_8%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 일원 | 1 | 검은 표지, 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-entrance-1-20181123-150448.jpg) |
| 일원 | 6 | 검은 표지, 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-entrance-6-20181123-150644.jpg) |
| 일원 | 7 | 검은 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-348-Irwon-station-entrance-7-20181123-150548.jpg) |
| 잠원 | 3 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-338-Jamwon-station-entrance-3-20181125-101326.jpg) |
| 잠원 | 4 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-338-Jamwon-station-entrance-4-20181125-101444.jpg) |
| 주엽 | 1 | 파란 표지 | [사진](https://commons.wikimedia.org/wiki/File:310_Juyeop_Station_Exit_1.JPG) |
| 진접 | 2 | 유리 그물 지붕, 승강기 집 | [1](https://mediahub.seoul.go.kr/archives/2004060), [2](https://commons.wikimedia.org/wiki/File:20220319_%EC%A7%84%EC%A0%91%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg), [3](https://m.blog.naver.com/qkrtmdwns0x/223061825159) |
| 진접 | 3 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20220319_%EC%A7%84%EC%A0%91%EC%97%AD_3%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 초지 | 4 | 파란 표지 | [사진](https://commons.wikimedia.org/wiki/File:20241026_%EC%B4%88%EC%A7%80%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 총신대입구 | 11 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:20220209_%EC%9D%B4%EC%88%98%EC%97%AD11%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 총신대입구 | 2 | 금속 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-432-Chongshin-university-station-entrance-02-20191022-161758.jpg) |
| 총신대입구 | 3 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-736-Isu-station-entrance-03-20191022-162030.jpg) |
| 한성대입구 | 4 | 청록 표지, 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-419-Hansung-university-station-entrance-4-20181126-092346.jpg) |
| 한성대입구 | 5 | 검은 표지, 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-419-Hansung-university-station-entrance-5-20191021-124120.jpg) |
| 혜화 | 1 | 경사 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-420-Hyehwa-station-entrance-1-20181126-093500.jpg) |
| 혜화 | 2 | 청록 표지 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-420-Hyehwa-station-entrance-2-20181126-093746.jpg) |
| 회현 | 2 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-425-Hoehyeon-station-entrance-2-20181124-080908.jpg) |
| 회현 | 6 | 돌기둥, 난간 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-425-Hoehyeon-station-entrance-6-20181125-080746.jpg) |
| 회현 | 7 | 검은 표지, 돌기둥 지붕 | [사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-425-Hoehyeon-station-entrance-7-20181125-080818.jpg) |

## 인천1·2호선과 서해선

2016~2023년에 찍힌 출구 사진에서 단과 에스컬레이터를 세고 폭을 어림했다. 폭은 문틀 높이 약 3 m와 에스컬레이터 폭에 견준 추정이고, 양옆 빈 보도 안에서만 넓혔다. 단이 다섯이 넘는 시흥시청 1번도 4단으로 두었다.

| 역 | 출구 | 적용 | 사진 |
|---|---|---|---|
| 검단사거리 | 1 | 단 1, 에스컬레이터와 계단, 폭 5.0 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823457_Geomdan_sa%284%29geori_Station_Exit_1.jpg) |
| 마전 | 3 | 단 1, 폭 4.2 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823458_Majeon_Station_Exit_3.jpg) |
| 마전 | 1 | 단 1, 에스컬레이터와 계단, 폭 4.6 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823458_Majeon_Station_Exit_1.jpg) |
| 마전 | 2 | 단 1 | [사진](https://commons.wikimedia.org/wiki/File:Q20823458_Majeon_Station_Exit_2.jpg) |
| 완정 | 1 | 단 2, 에스컬레이터 둘, 폭 4.6 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823459_Wanjeong_Station_Exit_1.jpg) |
| 완정 | 2 | 단 2, 에스컬레이터 둘, 폭 4.6 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823459_Wanjeong_Station_Exit_2.jpg) |
| 완정 | 4 | 단 2, 폭 3.9 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823459_Wanjeong_Station_Exit_4.jpg) |
| 완정 | 3 | 단 2, 폭 4.2 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823459_Wanjeong_Station_Exit_3.jpg) |
| 독정 | 3 | 단 2, 에스컬레이터 둘, 폭 4.2 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823460_Dokjeong_Station_Exit_3.jpg) |
| 독정 | 1 | 단 1, 에스컬레이터 둘, 폭 4.6 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823460_Dokjeong_Station_Exit_1.jpg) |
| 독정 | 2 | 단 2, 폭 4.2 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823460_Dokjeong_Station_Exit_2.jpg) |
| 아시아드경기장 | 1 | 단 1, 에스컬레이터 둘, 폭 3.9 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823463_Asiad_Stadium_Station_Exit_1.jpg) |
| 아시아드경기장 | 2 | 단 2 | [사진](https://commons.wikimedia.org/wiki/File:Q20823463_Asiad_Stadium_Station_Exit_2.jpg) |
| 아시아드경기장 | 3 | 단 1 | [사진](https://commons.wikimedia.org/wiki/File:Q20823463_Asiad_Stadium_Station_Exit_3.jpg) |
| 아시아드경기장 | 4 | 단 1, 에스컬레이터 둘, 폭 3.9 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823463_Asiad_Stadium_Station_Exit_4.jpg) |
| 서해구청 | 1 | 단 1, 에스컬레이터 둘, 폭 4.4 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823464_Seo-gu_Office_I210_Exit1.jpg) |
| 서해구청 | 2 | 단 2, 폭 3.4 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823464_Seo-gu_Office_I210_Exit2.jpg) |
| 서해구청 | 3 | 단 3, 폭 3.6 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823464_Seo-gu_Office_I210_Exit3.jpg) |
| 가정중앙시장 | 1 | 단 1, 에스컬레이터 둘, 폭 6.0 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823466_Gajeong_Jungang_Market_Exit_1.jpg) |
| 가정중앙시장 | 2 | 단 1 | [사진](https://commons.wikimedia.org/wiki/File:Q20823466_Gajeong_Jungang_Market_Exit_2.jpg) |
| 석남 | 1 | 단 2 | [사진](https://commons.wikimedia.org/wiki/File:ITC-Seongnam_Stn-Exit_1.jpg) |
| 석남 | 8(옛 2) | 단 3 | [사진](https://commons.wikimedia.org/wiki/File:Q20823467_Seoknam_Station_Exit_2.jpg) |
| 서부여성회관 | 1 | 단 3 | [사진](https://commons.wikimedia.org/wiki/File:Q20823468_Seobu_Woman%27s_Community_Center_Station_Exit_1.jpg) |
| 인천가좌 | 1 | 단 2 | [사진](https://commons.wikimedia.org/wiki/File:Q20823470_Incheon_Gajwa_Station_Exit_1.jpg) |
| 가재울 | 4 | 단 1 | [사진](https://commons.wikimedia.org/wiki/File:ITC-Gajaeul_Stn-Exit_4.jpg) |
| 가재울 | 2 | 단 3, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:ITC-Gajaeul_Stn-Exit_2.jpg) |
| 주안국가산단 | 1 | 단 2, 폭 3.6 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823472_Juan_National_Industrial_Complex_Exit_1.jpg) |
| 주안국가산단 | 2 | 단 3, 폭 3.6 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823472_Juan_National_Industrial_Complex_Exit_2.jpg) |
| 석바위시장 | 1 | 단 2, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:Q20823474_Seokbawi_Market_Station_Exit_1.jpg) |
| 석바위시장 | 2 | 단 1, 폭 4.2 m | [사진](https://commons.wikimedia.org/wiki/File:%EC%84%9D%EB%B0%94%EC%9C%84%EC%8B%9C%EC%9E%A5%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC.jpg) |
| 남동구청 | 1 | 단 2, 폭 3.4 m | [사진](https://commons.wikimedia.org/wiki/File:%EB%82%A8%EB%8F%99%EA%B5%AC%EC%B2%AD%EC%97%AD_1%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC.jpg) |
| 남동구청 | 2 | 단 3, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:%EB%82%A8%EB%8F%99%EA%B5%AC%EC%B2%AD%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC_2.jpg) |
| 남동구청 | 3 | 단 4, 폭 3.6 m | [사진](https://commons.wikimedia.org/wiki/File:%EB%82%A8%EB%8F%99%EA%B5%AC%EC%B2%AD%EC%97%AD_3%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC_2.jpg) |
| 남동구청 | 4 | 단 4, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:%EB%82%A8%EB%8F%99%EA%B5%AC%EC%B2%AD%EC%97%AD_4%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC_2.jpg) |
| 신현 | 1 | 단 4, 에스컬레이터 둘, 폭 4.2 m | [사진](https://commons.wikimedia.org/wiki/File:Sinhyeon_Stn._Entrance_1.jpg) |
| 신현 | 2 | 단 2, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:Sinhyeon_Stn._Entrance_2.jpg) |
| 시흥시청 | 1 | 단 4, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:Siheung_City_Hall_Stn._Entrance_1.jpg) |
| 시흥시청 | 3 | 단 1, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:Siheung_City_Hall_Stn._Entrance_3.jpg) |
| 시흥시청 | 2 | 단 4, 폭 3.6 m | [사진](https://m.blog.naver.com/qkrtmdwns0x/223203168460) |
| 시흥능곡 | 2 | 단 2, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:SIheung_Neunggok_Stn._Entrance_2.jpg) |
| 시흥능곡 | 1 | 단 2, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:SIheung_Neunggok_Stn._Entrance_1.jpg) |
| 선부 | 1 | 단 4, 계단과 에스컬레이터 둘, 폭 6.0 m | [사진](https://commons.wikimedia.org/wiki/File:Seonbu_Stn._Entrance_1.jpg) |
| 선부 | 3 | 단 3, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:Seonbu_Stn._Entrance_3.jpg) |
| 선부 | 5 | 단 1, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:Seonbu_Stn._Entrance_5.jpg) |
| 선부 | 4 | 단 3, 에스컬레이터 둘, 폭 5.0 m | [사진](https://commons.wikimedia.org/wiki/File:Seonbu_Stn._Entrance_4.jpg) |
| 시우 | 4 | 단 4, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:20211123_%EC%8B%9C%EC%9A%B0%EC%97%AD_4%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 시우 | 1 | 단 2, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:20211123_%EC%8B%9C%EC%9A%B0%EC%97%AD_1%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 시우 | 2 | 단 2, 에스컬레이터 둘, 폭 4.0 m | [사진](https://commons.wikimedia.org/wiki/File:20211123_%EC%8B%9C%EC%9A%B0%EC%97%AD_2%EB%B2%88%EC%B6%9C%EA%B5%AC.jpg) |
| 원시 | 1 | 단 3, 에스컬레이터 둘, 폭 4.8 m | [사진](https://commons.wikimedia.org/wiki/File:Wonsi_Stn._Entrance_1.jpg) |
| 원시 | 2 | 단 3, 에스컬레이터 둘, 폭 4.4 m | [사진](https://commons.wikimedia.org/wiki/File:Wonsi_Stn._Entrance_2.jpg) |
| 송도달빛축제공원 | 1 | 단 4, 계단과 에스컬레이터, 폭 4.8 m | [사진](https://commons.wikimedia.org/wiki/File:Songdo_Moonlight_Festival_Park_Station_exit_1.jpg) |
| 캠퍼스타운 | 1 | 단 3, 폭 4.2 m | [사진](https://commons.wikimedia.org/wiki/File:Campus_Town_Station_20150304_140303.jpg) |
| 센트럴파크 | 4 | 단 3, 폭 4.2 m | [사진](https://commons.wikimedia.org/wiki/File:Central_Park_Stn._Exit_4.jpg) |
| 인천시청 | 8 | 단 3, 폭 5.4 m | [사진](https://commons.wikimedia.org/wiki/File:%EC%9D%B8%EC%B2%9C%EC%8B%9C%EC%B2%AD%EC%97%AD_8%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC.jpg) |
| 동춘 | 1 | 단 1, 폭 5.6 m | [사진](https://commons.wikimedia.org/wiki/File:Dongchun_Stn._Exit_1.jpg) |
| 동수 | 1 | 단 3, 폭 3.4 m | [사진](https://commons.wikimedia.org/wiki/File:%EB%8F%99%EC%88%98%EC%97%AD_1%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC.jpg) |
| 석천사거리 | 2 | 단 1, 계단과 에스컬레이터, 폭 4.6 m | [사진](https://commons.wikimedia.org/wiki/File:%EC%84%9D%EC%B2%9C%EC%82%AC%EA%B1%B0%EB%A6%AC%EC%97%AD_2%EB%B2%88_%EC%B6%9C%EC%9E%85%EA%B5%AC_%EC%95%BC%EA%B0%84.jpg) |
