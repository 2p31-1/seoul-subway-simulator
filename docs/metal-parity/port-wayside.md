# 선로변·신호 이식

신호기, 거리표·속도표, 지상자, 신호 현시, 열차 접촉, 탈선 자세를 계산하는 Rust 코드와 웹과의 대조 방법이다. 공통 원칙은 [rust-port.md](rust-port.md), 칸을 만드는 쪽은 [port-track.md](port-track.md)에 있다.

| 파일 | 웹 | 내용 |
|---|---|---|
| `scene/wayside_plan.rs` | `waysidePlan.ts` | 노선 하나의 신호기·표지·지상자 위치 |
| `scene/wayside.rs` | `wayside.ts` | 한 칸의 시설 형상, 신호등 색 |
| `scene/wayside_boards.rs` | `waysideBoards.ts` | 표지 35종의 그림 |
| `scene/signal_traffic.rs` | `signal-traffic.ts` | 앞뒤 열차에 따른 현시(R, YY, Y, YG, G) |
| `scene/train_contact.rs` | `train-contact.ts` | 움직이는 두 편성이 닿은 차량과 방향 |
| `scene/derailment.rs` | `derailment.ts` | 탈선한 차량의 자세 |

## 매 프레임 하는 일

- **신호등.** `Lamps::update(&state::signals(sim, &estimates))`가 현시가 바뀐 신호기만 다시 칠하고 바뀐 인스턴스 범위를 돌려준다. 그 범위만 `write_instances`로 보낸다. 갓 만든 칸의 렌즈는 모두 꺼져 있으므로 첫 프레임에도 불러야 한다. `Estimates`는 다른 열차의 위치를 0.25초마다 한 번만 계산하게 하며 노선마다 하나다.
- **접촉.** 편성을 만들 때 칸마다 불투명한 차체의 상자를 정해 두고(`Bounds::is_shell`), 매 프레임에는 칸의 행렬만 바꾼다. 웹은 매번 물체를 훑어 차체를 찾는다.

## 대조 시험

```sh
cargo test -p seoul-port --release --lib -- scene::wayside scene::signal_traffic scene::train_contact scene::derailment   # native/metal에서
```

| 시험 | 비교하는 것 |
|---|---|
| `scene/wayside_plan` | 모든 계통·방향 76조합의 모든 시설 |
| `scene/wayside` | 조합마다 300 m 구간 최대 16개의 형상·인스턴스, 신호등 색 4상태, 지주 위치 |
| `scene/wayside_boards` | 표지의 크기와 캔버스 명령. 글꼴로 그린 화소는 비교하지 않는다 |
| `scene/signal_traffic` | 모든 신호기에 열차 위치 24가지를 준 현시 |
| `scene/signal_run` | 시각표 열차로 최대 20분씩 45번 달리는 동안 노선 전체 신호등의 색이 바뀐 순간과 색. 운행 계산부터 `write_instances`의 범위까지 이식 코드만 쓴다. 신호등이 없는 노선은 뺐다 |
| `scene/train_contact` | 상자 모양 차량의 난수 자세 4,000가지 |
| `scene/contact_trains` | 실제 편성 46종과 일반 열차 6종을 앞뒤·좌우·위아래로 떼며 이분법으로 찾은 접촉 거리. 차체를 고르는 규칙과 크기가 틀리면 거리가 달라진다 |
| `scene/derailment` | 탈선 252가지에서 10량의 자세 |

모두 비트까지 같다(2026년 12월 19일).
