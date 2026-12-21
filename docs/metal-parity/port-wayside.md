# 선로변·신호 이식

신호기, 거리표·속도표, 지상자, 신호 현시, 열차 접촉, 탈선 자세를 계산하는 Rust 코드와 웹과의 대조 방법이다. 공통 원칙은 [rust-port.md](rust-port.md), 칸을 만드는 쪽은 [port-track.md](port-track.md)에 있다.

| 파일 | 웹 | 내용 |
|---|---|---|
| `scene/wayside_plan.rs` | `waysidePlan.ts` | 노선 하나의 신호기·표지·지상자 위치 |
| `scene/wayside.rs` | `wayside.ts` | 한 칸의 시설 형상, 신호등 색 |
| `scene/wayside_boards.rs` | `waysideBoards.ts` | 표지 35종의 그림 |
| `scene/signal_traffic.rs` | `signal-traffic.ts` | 앞뒤 열차에 따른 현시(R, YY, Y, YG, G) |
| `scene/train_contact.rs` | `train-contact.ts` | 움직이는 두 편성이 닿은 차량과 방향 |
| `scene/derailment.rs` | `derailment.ts` | 탈선한 차량의 움직임과 파손 정도([탈선 연출](derailment.md)) |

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
| `scene/derailment` | 5개 자리에서 원인·속도·방향을 바꾼 탈선 24가지씩의 모든 차량 자세, 충격, 파손 정도 |

모두 비트까지 같다(2026년 12월 19일).

## 달리는 화면

같은 포즈를 웹 장면 코드로, 그리고 JavaScript 없이(`--native`) 진행시켜 마지막 프레임을 비교한다. 한 프레임은 1/60초다.

```sh
seoul-metal --headless --mute --scene 포즈.json --frames 420 --capture web.png
seoul-metal --headless --mute --scene 포즈.json --native --frames 420 --capture native.png
```

| 포즈 | 프레임 | 다른 픽셀 | 최대 차이(0~255) | 차이가 있는 곳 |
|---|---|---|---|---|
| `free-signal-seongsu` | 1 | 0.038% | 34 | 먼 건물 |
| `free-signal-seongsu` | 300 | 0.0003% | 1 | |
| `free-signal-seongsu` | 720 | 0.0001% | 9 | 픽셀 하나 |
| `free-signal-dongam-night` | 1 | 0.0066% | 100 | 건물 창과 지면 경계 |
| `free-signal-dongam-night` | 420 | 0.0064% | 74 | 건물 창과 지면 경계 |
| `free-signal-seonbawi` | 1, 30 | 0 | 0 | |
| `free-signal-seonbawi` | 420 | 0.0003% | 1 | |
| `front-signal-night` | 300 | 0.021% | 84 | 먼 들판 끝 |

동암에서는 열차가 신호기를 지나며 초록이 빨강으로 바뀌는 것이 양쪽에서 같다. 남은 차이는 선로변 시설이 아니다. 이 표의 비교 상대는 앱 안에서 실행한 웹 장면이다.

## Chrome 화면과의 비교

하네스의 native 엔진(`run.mjs --scene native`)으로 Chrome이 그린 웹 화면과 정지 화면을 비교했다. 주행한 뒤의 화면은 Chrome과 비교하지 않았다.

| 포즈 | SSIM | 구도 | ΔE |
|---|---|---|---|
| `free-signal-seongsu` | 0.990 | 0.999 | 0.7 |
| `free-signal-dongam-night` | 0.989 | 0.999 | 0.8 |
| `free-signal-seonbawi` | 0.984 | 0.998 | 0.7 |
| `front-signal-night` | 0.986 | 0.998 | 0.8 |
| `front-portal-namwirye` | 0.988 | 0.999 | 0.7 |
| `front-portal-gapyeong` | 0.986 | 0.999 | 0.9 |
| `cab-k4-namtaeryeong` | 0.989 | 0.999 | 0.7 |
| `cab-k1-yongsan` | 0.990 | 0.999 | 0.7 |

신호등 색, 표지, 터널 벽에 비치는 전조등이 눈으로 보아 같다. 웹 화면은 JPEG로 저장되므로 같은 그림이라도 지표가 1이 되지 않는다.

## 만드는 시간

`cost_of_a_chunk`와 `cost_of_a_face`(`--ignored --nocapture --test-threads=1`)가 60 m 칸 하나의 선로변 몫과 표지 한 장의 시간을 잰다. 칸은 작업 스레드에서 만든다. 다음은 표지를 처음 그리며 노선 전체를 지날 때의 값이고, 다른 작업이 많이 도는 기계(부하 약 250)에서 두 번 잰 것 가운데 큰 쪽이다.

| 노선 | 배치 계획 | 중앙값 | 95% CPU | 95% 벽시계 | 처음 두 칸의 최대 CPU | 그 뒤의 최대 CPU |
|---|---|---|---|---|---|---|
| K1 | 0.69 ms | 0.011 ms | 0.65 ms | 0.75 ms | 10.9 ms | 2.1 ms |
| K2 | 0.30 ms | 0.013 ms | 0.42 ms | 0.29 ms | 1.5 ms | 1.5 ms |
| K9 | 0.25 ms | 0.005 ms | 0.36 ms | 0.43 ms | 1.0 ms | 1.2 ms |

벽시계 시간은 두 번째에만 쟀다. 벽시계로는 40~190 ms 걸린 칸도 몇 개 있지만, 표지를 하나도 그리지 않을 때에도 41 ms가 나오므로 대부분 다른 작업에 밀려 기다린 시간으로 본다. 글꼴 서비스를 기다린 시간이 섞였는지는 조용한 기계에서 재야 알 수 있고, 아직 재지 못했다.

시간의 대부분은 새 표지를 그리는 데 든다. 처음 두 칸에는 글꼴을 처음 여는 시간과 신호등 렌즈를 그리는 시간(1~2.5 ms)이 들어 있다. 렌즈의 화소는 한 번만 그려 두고 같이 쓴다.
