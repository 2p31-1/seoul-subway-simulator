# 운행 모듈 이식

시각표, 주변 열차, 신호, 노선 자료를 웹 판과 같은 값으로 계산하는 Rust 모듈이다. 장면 자료를 만들지 않고 값만 돌려준다. 모두 크레이트 `seoul-port`(`native/metal/src/port`)에 있다.

| 웹 | Rust | 내는 값 |
| --- | --- | --- |
| `src/seoul/network.ts`, `guro-profile.ts`, `gyeongin-*.ts` | `seoul/network.rs`, `guro_profile.rs`, `gyeongin_*.rs` | 노선과 운행 구간(`departure`) |
| `src/seoul/service.ts` | `seoul/service.rs` | 시각표 읽기, 예약, 마주 오는 열차의 위치 |
| `src/seoul/{calendar,dispatch,drive-guide,brake-blend,terminal,branches}.ts` | 같은 이름의 `seoul/*.rs` | 요일과 시각, 열차 위치 표시, 운전 안내, 제동 혼합, 종착 방호, 분기 |
| `src/seoul/changeover.ts` | `seoul/changeover.rs` | 전원·신호 전환 구간 |
| `src/scene/signal-traffic.ts` | `scene/signal_traffic.rs` | 신호 현시 |
| `src/scene/traffic.ts` | `scene/traffic.rs` | 마주 오는 열차와 앞지르는 급행의 차량 자세, 문, 전조등 |
| `src/scene/intercity.ts` | `seoul/intercity_schedule.rs`, `scene/intercity.rs` | 일반열차의 경로와 차량 자세 |

운전 계산 본체(`src/simulation.ts`)는 `simulation.rs`다. 주변 열차 모듈은 `Simulation::state()`가 빌려 주는 `DriveState`를 읽는다.

## 장면에 넘기는 값

차량 모델은 장면 쪽이 갖는다. 운행 모듈은 보이는 차량의 순서, 자리, 회전만 적는다. 회전은 x, y, z축의 라디안이고 YXZ 순서로 적용한다.

- `Traffic::update(course, d, elapsed)` 뒤에 `other`, `passing`, `light`, `distance`를 읽는다. `cars`가 비어 있으면 편성을 숨긴다. `updated`가 참인 틱에는 칸이 없어도 `motion`을 모델에 넘긴다. 추월 편성은 보이지 않는 동안에도 이동 거리가 쌓인다.
- `IntercityTraffic::update(state, opposing)`의 `opposing`은 `Traffic::other`에서 보이는 차량의 x, z다. `trains()`의 `id`가 사라지면 모델을 버린다.

## 대조 시험

`scripts/port/cases/`의 사례가 웹 모듈을 실행하고 Rust 시험이 같은 입력으로 만든 값과 비트를 비교한다.

| 사례 | 범위 |
| --- | --- |
| `seoul/network` | 전 계통 양방향의 출발역 다섯 곳, 시각표가 있는 계통의 모든 종별과 요일 |
| `seoul/service` | 시각표 파일 전부 |
| `seoul/operations` | 0.5초 간격으로 운행한 20개 궤적 |
| `scene/traffic` | 전 계통의 시각표 없는 운행 네 편(멈춤, 배속, 시간 정지 포함), 시각표가 있는 계통은 종별·방향마다 한 편을 자기 시각표대로 종점까지 |
| `scene/intercity` | 일반열차가 다니는 계통과 3호선 양방향, 최대 24개 운행의 70틱씩 |

`scene/traffic`과 `scene/intercity`는 실제로 열차가 보인 칸 수의 하한도 검사한다. 아무것도 나타나지 않아서 통과하는 일을 막는다.

## 옮기지 않은 것

- `Traffic`의 실시간 위치 자료(`vehicles`): 도쿄 노선용이다. 수도권 노선은 빈 목록을 넘긴다.
- `src/seoul/namtaeryeong-twist.ts`: 웹 장면이 쓰지 않는다.
