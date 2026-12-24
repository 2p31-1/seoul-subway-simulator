# 거리, 선로변, 승강장의 소품과 도로 차량

소품은 `native/metal/src/port/scene/props/`에 있다. 놓을 자리와 방향, 거리 단계는 부르는 쪽(거리, 선로, 역)이 정하고 여기서는 모양만 만든다. 단위는 m다. +Z는 읽거나 쓰는 쪽이고 +X는 그쪽에서 보아 오른쪽이다.

## 쓰는 법

| 파일 | 부르는 함수 | 돌려주는 것 |
|---|---|---|
| `street_kr.rs` | `model(b, p, yaw, seed, lod, Street::…)` | 차지하는 크기 |
| `trackside_kr.rs` | `model(b, p, yaw, lod, Trackside::…)` | 크기와 글자 면 |
| `shop_frames_kr.rs` | `model(b, p, yaw, lod, Frontage::…, [폭, 높이], 색)` | 글자 면 목록. 양면 간판은 두 면 |
| `shelter_kr.rs` | `dress(b, p, yaw, 큰 셸터인지)` | 없음. `bus_shelter.rs`가 부른다 |
| `platform_korail.rs` | `hang_sized(b, p, yaw, lod, 종류, 늘어뜨린 길이, Housing)` | 글자 배치 |
| `road_cars.rs` | `road_body(차종, 먼 것인지, 노선 번호)` | 차체 도형 |

`Lod::at(거리)`는 25m까지 `Near`, 80m까지 `Mid`이고 그 밖은 그리지 않는다. 같은 종류는 도형과 재질을 함께 써서 몇 개를 놓아도 그리기 호출이 늘지 않는다. 간판의 폭과 높이는 5cm로 반올림해, 비슷한 가게끼리 도형을 나눠 쓴다.

## 모양을 만드는 도구

`form.rs`의 `Form`은 모서리를 깎은 상자, 회전체, 관, 얇은 판을 쌓아 한 물건을 만든다. 재질은 무광, 유광, 금속, 유리 넷뿐이고 색은 정점에 담는다. 법선은 50°보다 작게 꺾인 곳에서만 이어진다.

## 도로 차량

`road_cars/shape.rs`가 가까운 차체를 마무리한다.

- 긴 판을 약 0.34m로 나누고 보닛, 지붕, 옆면, 앞유리를 몇 mm에서 몇 cm까지 부풀린다. 깊이는 추정이다.
- 칸 수는 모서리의 길이만으로 정한다. 이웃한 판이 같은 모서리에서 다르게 나뉘면 작은 턱이 생기고, 옆면에 긁힌 자국 같은 그림자가 진다.
- 바퀴, 번호판, 제동등은 움직이지 않는다. 제동등 덮개와 차로 폭 계산이 그 자리를 쓴다.
- 전조등은 칸마다 반사경 테두리와 가운데 광원으로 나뉜다.

도장과 유리는 `render/web/shaders/cars.rs`가 맡는다. 투명 도막에 환경맵의 하늘을 비추고, 지평선에는 들쭉날쭉한 건물 띠와 어두운 길을 넣는다. 가까운 물체는 비치지 않는다.

## 치수의 근거

| 물건 | 근거 |
|---|---|
| 말뚝 0.8~1.0m, 지름 0.1~0.2m, 간격 약 1.5m | [보행안전시설 기준을 다룬 기사](https://m.dailian.co.kr/news/view/1674232) |
| 판류형 간판 세로 0.80m 이하, 입체형 0.45m 이하, 벽에서 0.30m 이하 | [서울시 조례 안내](https://www.easylaw.go.kr/CSA/template/hwp/ordin/1152/1-2-1-2/parsed/content.view.html) |
| 돌출간판 벽에서 1m, 두께 0.30m, 세로 3.5m 이하, 아래 끝 3m 이상 | 위와 같음 |
| 궤간 1.435m | 표준궤 |
| 노란 방벽 | 산곡역 6번 출구 앞 [사진](https://m.blog.naver.com/digmon2001/222381841330). 크기는 추정 |
| 그 밖의 소품 | 사진 속 문, 사람, 차와 견준 추정. 코드 주석에 `est.`로 표시 |

글자 면에는 지어낸 상호만 넣는다. 운영사 표지, 상표, 전화번호는 넣지 않는다.

## 그림으로 확인하기

`prop-studio`는 창을 열지 않고 소품만 앱과 같은 빛과 재질로 찍는다.

```
cargo run --release -p seoul-render --features captures --example prop-studio -- 자리.txt 폴더
```

자리 파일 한 줄은 `이름 묶음 시각 날씨 눈xyz 표적xyz 화각`이다. 묶음은 `cars`, `street`, `track`, `shops`, `stop`, `korail`이고 뒤에 `-far`를 붙이면 `Mid` 단계가 나온다. 폴더의 `costs.tsv`에는 소품마다 삼각형 수와 크기가 적힌다.
