# 운전실·객실 이식

`src/train/`의 운전실, 객실, 차내 화면과 `src/scene/world.ts`의 플레이어 열차 조립을 `native/metal/src/port/train/`으로 옮긴 기록이다. 공통 원칙은 [rust-port.md](rust-port.md), 차체와 편성은 [rust-port-train.md](rust-port-train.md)에 있다.

## 구조

| 웹 | Rust | 내용 |
|---|---|---|
| `world.ts`의 `buildTrain`, `passengerChoice` | `player.rs` | `PlayerTrain`: 편성, 인쇄물, 노선 화면, 객실 감시 화면 |
| `cab.ts`, `metro-desk.ts`, `airport-desk.ts`, `line2-controls.ts` | 같은 이름(밑줄) | 운전대와 제어기, 계기판 |
| `interior.ts`, `seoul-saloon.ts`, `saloon-*.ts`, 차종별 `*-interior.ts` | 같은 이름 | 객실 |
| `tgis.ts`, `cab-speed.ts`, `airport-display.ts` | 같은 이름(밑줄) | [편성별 열차 정보 화면과 속도 표시](../seoul-tgis.md) |
| `metro-display.ts` | `metro_display.rs` | 열차 위치 화면, 종이 시각표, 압력계, 표시등 |
| `lcd.ts`와 차종별 `*-lcd.ts`, `carriage-*.ts`, `passenger-*.ts`, `printing.ts` | 같은 이름 | 안내 화면, 노선도, 인쇄물 |
| `cctv.ts` | `cctv.rs` | 감시 카메라의 자리와 찍을 차례 |

## 플레이어 열차를 쓰는 차례

1. `PlayerTrain::new(kit, id, &line, &Run)`을 작업 스레드에서 부른다. `Run`에는 행선, 열차번호, 종별, 정차역을 넣는다.
2. `show(kit, sink)`가 모델을 넘기고 선두 칸의 객실을 연다.
3. 프레임마다 칸의 자리를 `place`로, 운행 값을 `update`로 준다. 값은 시뮬레이션의 것을 그대로 넣는다. 반올림은 안에서 한다. 시각표가 없는 운행은 `PrintState::clock`에 지금 시각을 준다.
   차내 화면은 전용 스레드에서 그리므로 바뀐 숫자가 다음 프레임 이후에 나온다. 첫 화면과 캡처에서는 `settle`로 마지막 상태까지 기다린다.
4. 승객이 칸을 옮기면 `open_car`를 부른다. `needs_saloon`이 종류를 알려 주면 그 객실을 작업 스레드에서 먼저 만들 수 있다.
5. 운전실 시점이면 `feed(밀리초, 낮은 화질인지)`를 부르고, 돌려받은 카메라로 `SALOON_FEED` 텍스처에 그린다.

## 렌더러가 지킬 것

- `write_texture`는 텍스처를 쓰는 모델을 `insert`한 뒤에만 부른다. 아직 GPU에 없는 텍스처라면 재질에 든 처음 그림을 먼저 올리고 그 위에 쓴다. 재질의 그림은 갱신되지 않으므로 나중에 다시 올리면 안 된다.
- 노선 화면과 `atlas`에는 밉맵이 있다. 일부를 고친 뒤 밉맵을 다시 만든다. `display`에는 없다.
- 감시 화면은 `FeedShots::hidden`을 빼고, 그림자 지도는 그대로 두고, `viewport` 안만 지우고 그린다. `viewport`는 왼쪽 아래 기준이다.
- 플레이어 열차는 투명하지 않은 모든 면이 그림자를 드리운다. 선두 칸의 겉 차체만 본체 재질로 제한된다. 웹에서 그림자를 정하는 순간에 그 차체가 장면에 없기 때문이다.

## 대조

| 사례 | 범위 |
|---|---|
| `tests/coach.rs` | 46개 편성의 운전실·객실, 상세·보통·원거리, 좌석과 승객 자리 499개 |
| `canvas/lcd.mjs`, `cab.mjs`, `printing.mjs` | 차내 화면과 인쇄물의 그리기 명령 |
| `cases/train/cctv.mjs` | 감시 카메라의 자리와 차례 |
| `cases/train/player.mjs` | 16개 편성의 `buildTrain`. 칸마다 보이는 물체의 자리, 정점 수, 그림자, 재질 종류와 노선 화면을 다시 그린 횟수 |

```sh
cargo test --release -p seoul-port train::player
cargo test --release -p seoul-port player_costs -- --ignored --nocapture   # 만드는 시간과 프레임당 시간
```

### 실제 장면에서

`cab-swap` 예제는 웹 장면 묶음에서 플레이어 열차의 인쇄물, 계기·안내 화면, 노선 화면을 이식 코드가 그린 화소로 바꾼다. `train-swap`을 먼저 돌리면 차체·운전실·객실의 정점도 이식한 것이 된다. 두 묶음을 같은 렌더러로 그려 비교하므로 남는 차이는 이식의 차이다. 조명, 셰이더, 재질 값, 나머지 장면은 웹 묶음의 것이다.

```sh
cargo build --release -p seoul-port --features oracle --example ruler --example train-swap --example cab-swap
PORT_RULER=<ruler 실행 파일> node scripts/port/scene-base.mjs cab-k3-oksu <폴더>
train-swap <폴더>/cab-k3-oksu && cab-swap <폴더>/cab-k3-oksu      # 텍스처마다 다른 화소 수를 적는다
seoul-metal --headless --mute --scene <폴더>/cab-k3-oksu.cab.scn --capture port.png
```

`PORT_RULER`를 주지 않으면 Node가 글자 폭을 추정식으로 재서 일부 글자의 크기가 실제 앱과 달라진다. 폭으로 글자 크기를 고르는 운행표에서 780~3,538화소가 달랐고, 실제 폭을 쓰자 0이 됐다.

2026년 12월 19일 결과(1440×810):

- 완성된 화면 7장면(옥수, 강남, 영종대교, 용산, 개화 운전실과 3·9호선 객실): 다른 화소 0
- 텍스처 23장면(위 장면에 남태령, 5호선 터널, 7호선, 사리, 발곡, 샛강, 동작, 서울역 GTX, 1호선 세 편성, 제어기 두 단계, 객실 두 곳): 인쇄물, 계기·안내 화면, 노선 화면 모두 다른 화소 0

안내 화면은 역이 바뀐 때부터 쪽을 센다. `scene-base.mjs`와 `cab-swap`이 같은 순서로 화면을 갱신해 그때를 맞춘다.

`PORT_CANVAS=1`로 그리기 명령까지 견주면 `train/player`의 9호선 인쇄물 한 장은 웹 쪽이 더 길다. 웹은 칸을 옮길 때 문 옆 표기 여덟 장을 `atlas`에 이어 그리고, 이식 코드는 작은 그림 여덟 장을 따로 그려 보내기 때문이다. 그 그림은 `train::printing` 시험이 확인한다. 전용 스레드에서 그린 화면은 이 대조에 잡히지 않아 "웹에만 있음"으로 나온다.

## 화면이 바뀌는 때

계기와 안내 화면은 전용 스레드가 그린다. 초마다 바뀌는 열차 위치 화면은 스레드를 따로 쓰고, 옆의 종이 시각표는 적힌 내용이 바뀔 때만 다시 그린다. 웹은 시각표도 초마다 그리지만 화소는 같다. 프레임의 앞부분에서 그릴 상태를 넘기고(`PlayerTrain::update`), 렌더러가 명령을 모두 기록한 뒤 GPU에 보내기 직전에 결과를 받는다(`SceneSink::write_late`). 웹처럼 같은 프레임에 나타나면서, 그리는 시간은 장면 갱신과 기록에 겹친다. 그리기가 기록보다 늦게 끝난 프레임만 그 차이만큼 기다린다. 기다림은 최대 33 ms이며, 그보다 오래 걸린 그림은 다음 프레임에 나온다. 기다린 시간과 넘긴 여부는 `Stats::awaited`와 `Stats::behind`에 적히고, `perf-native frame`이 "화면 기다림"과 `late_screens`로 낸다.

`display` 텍스처는 1152×672이다. 맨 아래 줄에 1·4호선 운전대의 AC·DC·ATS·ATC 표시창이 들어간다. 목표 거리를 보이는 화면은 거리를 1·10·50 m로 끊어, 보이지 않는 변화로 다시 그리지 않는다.

## 비용

2026년 12월 19일, M2 Pro, 다른 작업이 함께 도는 상태에서 잰 스레드 CPU 시간이다. 16개 편성, 속도가 프레임마다 바뀌는 60프레임의 중앙값이다.

| 일 | 시간 |
|---|---|
| 프레임 쪽 `update` | 0.02 ms (최대 0.07) |
| 그리기 스레드에서 화면 갱신 | 4.2~8.7 ms (최대 16) |
| 인쇄물 한 벌 | 39~71 ms |

편성 전체를 만드는 경과 시간은 0.17~2.5초였지만 부하의 영향이 커서 기준으로 쓸 수 없다. 조용한 상태에서 다시 재야 한다.

편성별 화면으로 바꾼 뒤인 2026년 12월 21일에 `display_time`으로 잰 갱신 한 번의 경과 시간은 중앙값 1.7~3.2 ms, 95% 2.6~8.2 ms다(2·3·7호선과 공항철도, 다른 작업이 함께 도는 상태).
