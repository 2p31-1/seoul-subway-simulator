# 역 공통 구조 이식

`src/scene`의 station, openStation, platform-access, platform-screens, stop-guide, board, terminal-markers를 Rust로 옮긴 것이다. 규칙은 [rust-port.md](rust-port.md)를 따른다.

## 구성

| 파일 (`native/metal/src/port/scene/`) | 내용 |
|---|---|
| `station.rs` | `Station::new`가 역 하나를 만든다. 작업 스레드에서 불러도 된다 |
| `open_station.rs` | 지상역의 지붕, 벽, 계단, 승강장문, 역 앞 선로 |
| `platform_access.rs` | 계단 자리. `platform_exits(course, st)`를 승객이 읽는다 |
| `platform_screens.rs` | 행선 안내판의 화면 열 종류 |
| `board.rs` | 시각표와 열차 위치로 안내판에 적을 내용을 정한다 |
| `stop_guide.rs` | 정지 위치 표지와 정차 표시기 |
| `spare_cars.rs` | 9호선 8량 승강장에서 6량이 닿지 않는 칸과 체인([설명](../seoul-line9-platforms.md)) |
| `terminal_markers.rs` | 종점의 정지 한계, 량 수 표지, 승강장 루프 |

## 한 역을 그리는 순서

1. `Station::new(&course, &kit, st, &net)`
2. `passing`의 문짝, `model`, `slide_a`, `slide_b`, `steps` 차례로 렌더러에 넘긴다. 이 차례가 웹의 그리기 순서다
3. 매 프레임 `update(문 열림 0~1, 경과 초)`. 돌려준 `Moved`에서 참인 쪽만 인스턴스를 다시 보낸다
4. `labels.update_guide(열차 위치, 문 열림, 경과 초)`. 지금 서거나 다가가는 역이 아니면 위치에 무한대를 준다
5. `update_board(&BoardInput)`. 적을 내용이 바뀌었을 때만 다시 그리고 참을 돌려준다

웹은 첫 화면이 끊기지 않게 역을 여러 프레임에 나눠 만든다. 이식은 한 번에 만들어 완성된 것을 넘기므로 그 대기열이 없다.

## 대조

| 사례 파일 (`scripts/port/cases/scene/`) | 범위 |
|---|---|
| `station.mjs` | 역 59곳의 모든 그리기(정점, 인스턴스, 재질, 순서)와 계단 자리. 문을 63% 연 상태 |
| `station-doors.mjs` | 역 8곳에서 문을 열고 닫는 110프레임 동안의 모든 인스턴스 행렬 |
| `board.mjs` | 실제 시각표로 열차를 옮기며 안내판을 다시 그린 명령, 화면 종류마다 임의의 내용 |
| `stop-guide.mjs` | 상태표, 11개 노선의 위치와 부착물, 표지와 표시기 그림 |
| `terminal-markers.mjs` | 모든 노선 양 끝의 60 m 칸과 번호판 그림 |

```sh
cargo test -p seoul-port --release -- scene::station scene::board scene::stop_guide scene::terminal
STATION=K2:222,K3:335 cargo test …   # 고른 역만
STATION=all:K2#0 cargo test …        # 2호선 양방향 모든 역의 첫 열두 역
BOARD=all cargo test …               # 모든 노선의 안내판
```

역 하나의 비교 자료가 3 MB쯤이라 한 노선을 한 번에 돌리면 Node의 메모리가 모자란다. `#` 뒤의 번호로 나눈다.

## 화면 비교

웹 장면 묶음에서 역만 이식한 것으로 바꿔 그린다. 재질의 텍스처와 나머지 장면은 웹의 것이므로 표지 그림은 이 방법으로 확인되지 않는다.

```sh
node scripts/port/station-base.mjs free-oksu-platform <폴더>
cargo run --release -p seoul-port --features oracle --example station-swap -- <폴더>/free-oksu-platform
seoul-metal --headless --mute --scene <폴더>/free-oksu-platform.native.scn --capture native.png
```

2026년 12월 19일, 옥수·강남·한양대·여의도(5호선)·김포공항(공항철도)·가양에서 웹 장면과 이식한 역으로 바꾼 장면의 PNG 파일이 서로 같았다.

## 비용

`cost_of_a_station`이 스레드 CPU 시간을 잰다. 다른 작업으로 부하가 높은 M2 Pro에서 여러 번 잰 최솟값이 대부분 3~10 ms였다. 다른 스레드가 나눠 그리는 표지의 시간은 들어 있지 않다. 한가한 때의 값은 아직 재지 않았다.

역에 걸리지 않는 표지는 그리지 않는다(`paint_shown`). 가양역은 지나는 급행의 문짝이 먼저 완성되어 모든 표지를 그린다.

## 전 역 대조 결과

2026년 12월 19일 38개 계통의 양방향 모든 역을 `STATION=all:<계통>#<번호>`로 비교했다. 같은 역도 계통과 방향마다 따로 센 2,088곳에서 그리기와 계단 자리가 모두 비트까지 같았다. 걸리지 않는 표지를 건너뛰는 변경보다 먼저 빌드한 시험으로 돌렸고, 그 변경 뒤에는 기본 55곳을 다시 확인했다.
