# 역 표지의 Rust 이식

승강장 하나에 걸리는 표지 그림과 9호선 지하역 형상을 Rust로 옮긴 부분의 설명이다. 공통 규칙은 [rust-port.md](rust-port.md)에 있다.

| 웹 | Rust (`native/metal/src/port/`) | 내용 |
|---|---|---|
| `src/scene/signs.ts` | `scene/signs.rs` | 역마다 표지 한 벌을 정하고 재질 키를 돌려줌 |
| `src/scene/koreanSigns.ts` | `scene/korean_signs.rs` | 역명판, 기둥, 출구, 승강장, 문 위 안내, 광고 |
| `src/scene/station-plaques.ts` | `scene/station_plaques.rs` | 사진으로 확인한 역의 전용 명판과 공항철도 노선도 |
| `src/scene/nine-signs.ts` | `scene/nine_signs.rs` | 9호선 표지, 급행·일반 섬 |
| `src/scene/nine-station.ts` | `scene/nine_station.rs` | 9호선 지하역 벽, 천장, 계단, 기둥 |
| `src/scene/signReadings.ts` | `scene/sign_readings.rs` | 한자·가나 병기 |
| `src/identity.ts`, `src/i18n.ts` | `identity.rs`, `i18n.rs` | 노선 이름표와 번호 원 |
| `src/seoul/stock.ts`, `src/seoul/ko.ts` | `seoul/stock.rs`, `seoul/ko.rs` | 노선색과 차량 제원, 한국어 문구 |

## 구조

- `signs()`는 그림을 바로 그리지 않고 `Sheet` 목록으로 돌려줄 수 있다. 키(`Mat`)는 처음부터 유효하고, `sheet.paint(&kit)`를 부를 때 그림과 재질이 생긴다. `Sheet`는 `Send + Sync`라 다른 스레드에서 그릴 수 있다.
- 목록을 넘기지 않으면 `paint_all`이 최대 네 스레드로 나눠 그린다. 재질은 목록 순서대로 등록하므로 불투명 물체의 그리기 순서는 스레드 수와 관계없이 같다.
- 웹은 역의 표지를 모두 그리지만 노선도나 광고가 걸리지 않는 역도 있다. `Sheet` 목록을 받아 두었다가 `Batch::finish` 전에 `paint_shown(kit, sheets, batches)`를 부르면 형상에 쓰인 표지만 그린다. `station.rs`는 아직 이 함수를 쓰지 않는다.
- 광고 네 장은 모든 역에서 같으므로 화소를 한 번만 만들어 공유하고, 텍스처 설정만 역마다 따로 둔다.
- LED 전광판의 첫 그림은 `led` 인자로 받는다. 전광판은 운행 중에 계속 바뀌므로 역(`station.rs`)이 갖고 갱신한다.
- 정차 위치 표시기는 `Signs::update_guide`가 표시 내용이 바뀔 때만 다시 그린다. 서지 않는 역과 아직 그려지지 않은 표시기는 건너뛴다.
- 노선 코드는 모두 `K`로 시작한다. 웹 코드에 남아 있는 도쿄 노선용 그림은 서울 화면에서 쓰이지 않아 옮기지 않았다. `i18n.rs`도 한국어 화면만 다룬다.

표지의 글자와 배치는 웹과 같다. 근거가 되는 사진과 추정 범위는 각 함수의 주석에 웹 원문 그대로 남겼다. 9호선 역의 치수는 승강장 사진에서 추정한 값이며 실측이 아니다.

## 대조 시험

처음에는 Node와 wasm32 대상이 필요하다.

```sh
cd native/metal
cargo test --release --locked -p seoul-port signs          # 전용 표지 역과 표본 역
SIGNS=all cargo test --release --locked -p seoul-port signs # 38개 계통 양방향 전 역
cargo test --release --locked -p seoul-port nine_station
cargo test --release --locked -p seoul-port identity
```

- `signs`: 표지의 이름, 크기, 밝기, 한쪽 면 여부, 투명 기준, 명판 치수와 함께 실제 그리기 호출의 도형, 변환, 색, 글꼴, 정렬을 웹과 비교한다. 2026-12-19에 전 역 35,496장이 같았다. LED 그림은 이 시험에서 건너뛴다. 시각표가 있는 노선의 행선지는 4호선 한 사례로 확인한다.
- `nine_station`: 12개 역의 27개 사례에서 정점, 인스턴스 행렬, 색, 재질 이름이 비트 단위로 같다.
- `identity`: 노선 이름표, 번호 원, 문구 변환.

화소는 글자 윤곽을 그리는 방식 때문에 완전히 같지 않다. 10개 역의 표지 183장을 Chrome과 비교했을 때 채널당 평균 차이는 255단계 중 0.11, 가장 큰 그림(정차 위치 표지)이 0.80이고 차이는 윤곽 한 화소에 모여 있다.

## 화면 비교

역 조립부가 앱에 연결되기 전에도 표지만 바꿔 볼 수 있다. 웹 장면 묶음에서 표지 재질의 그림을 이식 코드의 화소로 바꾸고, 같은 렌더러로 전후를 그린다.

```sh
node scripts/port/sign-base.mjs free-gangnam-platform <폴더>
cd native/metal
cargo run --release --locked -p seoul-port --features oracle --example sign-swap -- <폴더>/free-gangnam-platform
seoul-metal --headless --mute --scene <폴더>/free-gangnam-platform.native.scn --capture native.png
```

- `sign-swap`은 재질과 텍스처의 설정(색, 면, 투명 기준, 필터, 이방성 등)도 웹과 비교하고, 다르거나 한쪽에만 있는 표지가 있으면 실패한다.
- `.marked.scn`은 같은 표지를 마젠타로 칠한 묶음이다. 교체가 화면의 어디에 닿는지 보여 준다.
- 바탕 묶음의 캔버스도 같은 Rust 캔버스가 그리므로, 이 비교는 표지의 내용과 연결을 확인한다. 글자 윤곽이 Chrome과 다른 정도는 위의 화소 비교가 맡는다.
- 같은 묶음을 두 번 그려도 몇 화소가 255단계 중 1만큼 달라질 수 있다. 렌더러의 실행별 차이다.

## 남은 일

- 앱 화면에는 아직 연결되지 않았다. `station.rs`가 `signs()`를 부르고 장면이 Rust 역을 쓰게 되면 연결된다.
- LED 전광판은 `board.rs`의 시험에서 비교해야 한다.
