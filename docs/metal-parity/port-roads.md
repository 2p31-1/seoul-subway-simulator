# 도로·교통 이식

웹의 도로 모듈을 Rust로 옮긴 구조와 대조 방법이다. 공통 원칙은 [rust-port.md](rust-port.md)에 있다.

## 모듈

| Rust(`native/metal/src/port/scene/`) | 웹 | 하는 일 |
|---|---|---|
| `road_network.rs` | road-grade.ts의 `Roads` | 공용 도로 지도, 노선마다 달라지는 도로, 측량 보정 |
| `road_grade.rs` | road-grade.ts | 노선 주변 도로의 높이를 한 번에 풀고 지형을 깎을 높이를 줌 |
| `seoul_roads.rs` | seoul-roads.ts | 250 m 칸 하나의 포장, 연석, 차선, 시설, 차로, 보행자 |
| `road_junction.rs`, `road_survey.rs`, `road_features.rs` | 같은 이름 | 교차로 여백, 측량 보정, 지도에 실린 신호·횡단 시설 |
| `road_models.rs`, `road_commercial.rs` | 같은 이름 | 차체 |
| `road_traffic.rs`, `road_flow.rs` | 같은 이름 | 차로 위의 차량과 신호 대기 |
| `road_crossing.rs`, `street_signals.rs` | 같은 이름 | 보행 신호, 횡단하는 사람, 신호등 |
| `road_signs.rs`, `street_finish.rs`, `street_trees.rs` | 같은 이름 | 표지 그림, 포장 재질, 가로등, 가로수 |
| `traffic.rs` | traffic.ts | 마주 오는 열차와 추월 열차의 위치, 문, 전조등 |

## 웹과 다른 구조

출력은 같고 만드는 방식만 다르다.

- **도로는 번호로 가리킨다.** 웹은 행 배열의 동일성으로 도로를 구별한다. Rust는 도시 전체 지도(`RoadMap`)를 모든 노선이 함께 쓰고, 노선이 고친 도로만 `RoadNetwork`에 더한다.
- **도로 높이는 만들 때 푼다.** `RoadGrade::new`가 노선 주변을 모두 풀어 두므로 읽을 때 잠금이 없고, 여러 칸을 동시에 만들 수 있다. 도로별 초깃값과 마지막 완화는 병렬로 계산한다. 지형을 깎을 높이는 1024 m 구획마다 처음 물을 때 한 번 계산한다.
- **표지 그림은 한 장을 나눠 쓴다.** 칸이 쓰는 표지만 자리를 잡고, 칸이 사라지면 돌려준다(`StreetSigns`). 그림은 칸을 만들 때가 아니라 프레임마다 한 번 `SignSheet::upload`에서 새 것만 그려 텍스처의 그 부분만 갱신한다.
- **지형과 열차 여유는 함수로 받는다.** `Land`와 `road_grade::Clear`다. 시험에서는 식이나 기록한 값으로 바꿔 넣는다.

## 대조 시험

| 사례(`scripts/port/cases/scene/`) | 비교하는 것 |
|---|---|
| `road-network` | 보정된 도로 행과 교차로 여백 |
| `road-grade` | 5개 운행(1호선 양방향, 2·4호선, 경춘선) 주변 도로의 높이와 지형 깎기. 식으로 만든 지형 |
| `seoul-roads` | 동네 6곳, 각각 5×5칸의 도로 형상과 차로, 버스 정류장 자리. 식으로 만든 지형 |
| `seoul-roads-real` | 노선별 도로망, 실제 지형, 실제 열차 여유로 지은 11개 구간, 각각 5×5칸 |
| `road-models`, `road-traffic`, `road-features`, `street-finish`, `street-signals`, `street-walkers` | 차체, 시간에 따른 차량과 보행자, 시설 |
| `traffic` | 모든 계통의 마주 오는 열차와 추월 열차. 시각표가 있을 때와 없을 때 |

모두 비트까지 같다. 캔버스로 그리는 표지와 포장 무늬는 그리기 호출을 비교한다.

`seoul-roads-real`은 웹이 지형과 열차 여유에 물은 자리와 답을 모두 기록해 Rust에 넘긴다. Rust가 웹이 묻지 않은 자리를 물으면 그 자리를 적고 비교를 계속하므로, 두 쪽이 갈라지는 첫 지점을 알 수 있다. 실제 지형 이식은 `seoul-land` 사례가 따로 대조한다.

2호선은 성수역 선로(`track.seongsu`)가 열차 여유에 들어간다. 입력에서 빠지면 도로 높이와 지형까지 달라진다.

## 알려진 차이

- **풀이 범위를 벗어난 도로.** 노선에서 먼 곳까지 날아갔을 때, 웹은 먼저 본 도로의 값이 나중에 본 도로에 남아 방문 순서에 따라 높이가 달라진다. Rust는 순서와 상관없이 도로 자체의 높이를 쓰고, 풀린 도로와 만나는 끝만 그 높이에 맞춘다.
- **칸 만드는 시간.** 부하가 큰 기계(1분 평균 부하 약 180)에서 칸 하나의 중앙값이 0.19~0.42 ms, 1호선 전체의 높이 풀이가 255 ms였다. 같은 측정의 최댓값은 137 ms로, 부하 때문인지 특정 칸 때문인지 가리지 못했다. 조용한 기계에서 다시 재야 한다. `cargo test --release -p seoul-port seoul_roads::tests::speed -- --ignored --nocapture`.
