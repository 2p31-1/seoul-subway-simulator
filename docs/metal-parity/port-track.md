# 선로 이식

선로·노반·분기기를 60 m 칸으로 만드는 Rust 코드와 웹과의 대조 방법이다. 공통 원칙은 [rust-port.md](rust-port.md)에 있다.

## 들어가는 곳

```rust
let TrackSection { model, lamps } = track_section(&course, &kit, k * 60., (k + 1.) * 60.);
```

`scene/way.rs`의 `track_section`이 한 칸의 전부다. 레일, 침목, 자갈, 벽, 전차선, 선로변 시설과 그 칸에 걸친 역 구내·교량·터널을 모은다. 노선(`Course`)과 재질표(`Surfaces`)를 읽기만 하므로 여러 스레드에서 동시에 부를 수 있다.

- `lamps`는 그 칸의 신호등이다. 매 프레임 `Lamps::update`로 색을 바꾸고 `write_instances`로 보낸다. 버리면 신호가 켜지지 않는다.
- 지형을 불러온 뒤 `set_verge_land`로 지면 높이와 나무를 심어도 되는 곳을 알려 준다. 그 전에 만든 칸에는 둑의 풀과 나무가 없다. 웹도 같다.
- `set_streets`로 화면의 도로를 알려 준다. 부르지 않으면 선로 칸에 딸린 나무가 도로 위에도 선다.
- 나무가 있는 칸은 `Seoul foliage` 재질을 쓴다. 건물 재질을 먼저 준비해야 한다.

| 파일 | 내용 |
|---|---|
| `way.rs` | 칸을 구조가 바뀌는 곳에서 나누고 구간마다 레일·벽·고가·터널·갱구를 고른다 |
| `ballast.rs` | 자갈 단면과 흩어진 조각, PC 침목, 체결구. 조각과 체결구는 가까이에서만 보인다 |
| `rail_ground.rs` | 둑, 교각과 교대, 지상 고가 |
| `turnout.rs` | 승강장 앞뒤의 벌어짐과 분기기 |
| `verge.rs`, `seoul/noise*.rs` | 방음벽과 풀 |
| `guideway.rs` | 고무차륜 안내궤도와 선형 전동기 |
| `sidetrack_support.rs` | 지도에서 온 유치선의 높이와 받침 |
| `buffer_stop.rs`, `buffer_stop_model.rs` | 차막이 |

## 웹과의 차이

비트까지 같게 옮겼고 허용오차는 없다. 그리기 목록에서 두 가지만 다르며 화면은 같다.

- 조각이 하나도 남지 않은 그리기는 만들지 않는다. 웹은 개수 0인 메시를 둔다. Rust에서 빈 인스턴스 목록은 "한 개"라는 뜻이라 그대로 두면 돌 하나가 칸 가운데에 생긴다.
- 재질이 없는 동안 여러 스레드가 같은 재질을 함께 만들 수 있다. 값은 같고 나중 것이 남는다.

## 대조 시험

```sh
cargo test -p seoul-port --release --lib -- scene::way scene::ballast scene::sidetrack   # native/metal에서
PORT_ALL=1 cargo test ...                    # 표본 대신 모든 칸
PORT_ROUTE=K3 cargo test ...                 # 한 계통
PORT_ALL=1 PORT_ROUTE=K1 PORT_PART=1/4 ...   # 긴 노선은 네 번에 나눠서
PORT_ROUTE=K3 PORT_CELL=14 cargo test ...    # 한 칸. 배열을 그대로 비교해 다른 값의 위치를 보여 준다
```

| 시험 | 비교하는 것 |
|---|---|
| `scene/way` | 모든 계통과 방향. 지상·지하가 바뀌는 곳, 유치선, 역, 고가와 교량, 단선 구간, 한강 구간, 노선 양 끝과 고른 간격의 표본 칸. 짝수 칸은 지형이 있을 때도 비교한다. 선로 간격·바깥 선로의 위치 400곳 |
| `scene/ballast` | 선로 모듈이 직접 만드는 재질 여섯 가지의 값과 텍스처 화소, 방음벽 구간 |
| `scene/sidetrack-support` | 용산·구로·지축의 실제 유치선 자료. 지형과 이웃 선로는 식으로 대신한다 |

`scene/way`는 배열마다 길이와 FNV-1a 지문을 비교해 결과 크기를 줄인다. 지형은 양쪽에서 같은 식을 쓰며 실제 지형을 쓰는 대조는 장면 전체 비교([port-progress.md](port-progress.md))가 맡는다.

### 화면

웹 장면에서 선로만 이식한 것으로 바꿔 같은 렌더러로 그린다.

```sh
node scripts/port/scene-base.mjs front-seongsu <폴더>
cargo run --release -p seoul-port --features oracle --example scn-swap -- <폴더>/front-seongsu   # native/metal에서
seoul-metal --headless --mute --scene <폴더>/front-seongsu.native.scn --capture native.png
```

지상, 곡선, 고가, 교량, 터널, 갱구, 방음벽, 비, 밤, 고무차륜, 선형 전동기, 차막이, 노량진 기지를 담은 15개 포즈에서 웹 선로와 화소까지 같았다(1440×810). 지형의 답과 신호등의 색은 웹의 것을 기록해 썼으므로 이 비교는 지형과 신호 계산을 확인하지 않는다.

`.bare.scn`은 선로를 뺀 장면이다. 이것이 웹 그림과 달라야 교체가 실제로 일어난 것이다.

## 남은 일

- 터널의 km 표지(`plate`)는 웹에서 서울 계통이 지나지 않는 코드라 대조한 적이 없다.
- 1호선에는 2 ms를 넘는 칸이 있다. 부하가 큰 기계에서 스레드 CPU 시간으로 중앙값 1.4 ms, 최악 5.0 ms였다. 대부분 자갈 조각을 놓는 시간이며 조용한 기계에서 다시 재야 한다(`cost_of_a_cell`).
