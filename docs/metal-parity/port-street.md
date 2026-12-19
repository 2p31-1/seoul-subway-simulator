# 상가·버스·한강버스 이식

상가 간판, 편의점, 카페, 포장마차, 버스 정류장, 한강버스, 캠퍼스 길, 공원 자전거, 야적장을 옮긴 Rust 모듈의 쓰는 법과 확인 방법이다. 공통 원칙은 [rust-port.md](rust-port.md)에 있다.

| 웹 | Rust | 부르는 곳 |
|---|---|---|
| shop-map.ts | `scene/shop_map.rs` | 지형을 열 때 `load_shop_map` |
| shopfronts.ts, korean-cafes.ts, storefronts.ts | `scene/{shopfronts,korean_cafes,storefronts}.rs` | 건물 칸(`seoul_facades.rs`) |
| korean-stalls.ts, park-bikes.ts, campus.ts | 같은 이름 | 지형과 도로 |
| bus-routes.ts, bus-shelter.ts | 같은 이름 | 도로(`seoul_roads.rs`) |
| yard-supplies.ts | `scene/yard_supplies.rs` | 선로 칸(`way.rs`) |
| riverbus.ts, riverbus-route.ts | `scene/{riverbus,riverbus_route}.rs` | `world.rs`가 프레임마다 `RiverBus::update` |

점포의 층·위치·밀도와 부표의 자리는 웹과 같이 추정한 값이다. 한강버스의 운항 시각은 서울시 동계 시간표를 쓴다.

## 한강버스

- 선착장, 배, 부표는 처음 사거리(높음 3.2 km, 낮음 2.1 km)에 들 때 만들고 그 뒤에는 숨기거나 옮기기만 한다.
- 간판, 물거품, 등불 그림은 첫 `update`에서 별도 스레드로 그리기 시작한다. 강이 보일 때 아직 끝나지 않았으면 그 프레임이 기다린다.
- 부표 등불은 점 하나를 인스턴스 8개로 놓고 색만 매 프레임 다시 쓴다. 이식 전체에서 점을 인스턴스로 놓는 유일한 곳이다.

## 확인

모듈별 대조는 `cargo test -p seoul-port --release same_as_web`에 들어 있다. 조립된 장면은 다음과 같이 비교한다.

```sh
cargo run --release -p seoul-port --features oracle --example world-scene -- <폴더> K2b-s212 K1Da-s136
node scripts/port/coverage.mjs run K2b-s212 K1Da-s136 --native <폴더>
```

6곳(K1Da-s136, K1Sa-sp142, K2b-s209, K2b-s212, K7a-surface, K3a-bridge)에서 이 문서의 모듈이 만든 정점과 인스턴스가 웹과 비트까지 같다. 비교표에 남는 두 가지는 이 모듈들의 차이가 아니다.

- K2b-s209의 riverbus `missing` 10,208개: 웹이 숨겨 둔 선착장을 비교기가 함께 센다.
- K3a-bridge의 shopfronts `off` 47개: 앞에 있는 건물의 부품 수가 달라 번호가 밀린다. 순서를 빼고 내용만 비교하면 빠진 것이 없다.

한강버스의 화면은 웹 장면 묶음에서 한강버스만 이식한 것으로 바꿔 비교한다.

```sh
node scripts/port/river-base.mjs city-river-yeouido,city-river-oksu,city-river-jamsil,city-river-sailing <폴더>
cargo run --release -p seoul-port --features oracle --example river-swap -- <폴더>/city-river-jamsil
seoul-metal --headless --mute --scene <폴더>/city-river-jamsil.native.scn --capture native.png
```

네 포즈 모두 웹 묶음을 그린 화면과 화소 차이가 0이다.

앱 안의 이식 장면만으로 그린 화면은 하네스로 Chrome 화면과 비교한다.

```sh
node scripts/parity/run.mjs --run street --scene native 'city-river-*' 'city-street-*' 'city-cafe-*' 'city-store-*' 'city-shelter-*' 'city-stall-*' city-shops-seongsu city-bikes-ttukseom city-busstop-noryangjin
```

25개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.81이다. 웹 화면이 JPEG라서 같은 화면이어도 이 정도에서 멈춘다. 카페·편의점·식당 간판과 실내, 승차대와 기둥형 정류장 표지, 컵밥·포장마차·침구·청과 좌판, 따릉이 거치대, 한양대 캠퍼스, 선착장과 배를 눈으로 확인했다. 주행 중 화면은 비교하지 않았다.

- 물에 비친 부표 등불: 점의 크기는 화면 배율이 아니라 **그리는 타깃의 화소**로 센다. 반사 화면은 480×256이라 같은 9화소 점이 본 화면보다 크게 비친다. 네이티브 반사 패스가 창 크기를 쓰던 것을 고쳐 웹과 같아졌다.

## 생성 시간

스레드가 실제로 일한 시간이며 다른 작업이 많은 기계에서 쟀다. 건물 칸은 작업 스레드에서 만든다.

| 항목 | 시간 |
|---|---|
| 선착장 하나 | 0.17~0.32 ms |
| 배 하나 | 0.11 ms |
| 한강버스 프레임 갱신 | 0.7 µs |
| 강이 처음 보이는 프레임 | 3.5 ms |
| 간판 60개의 그림 | 57~85 ms (전에는 103~186 ms) |
| 상가가 가장 많은 건물 칸, 첫 방문 | 23 ms (전에는 43 ms) |
| 같은 칸, 다시 방문 | 9 ms (전에는 35 ms) |

시험에서 잰 간판 시간에는 캔버스 명령 기록(`trace`, 약 14%)이 들어 있다. 앱에는 이 기능이 없다. 나머지는 외곽선 채우기와 합성에 고르게 나뉜다.

간판의 명조 글자는 굵은 글꼴이 없어 글자에 테두리를 두르는데, 이 외곽선을 채우는 일이 대부분이었다. 지금은 글자마다 한 번 채운 농도를 보관한다. 칸의 중앙값은 0.1 ms 안팎이다.

```sh
cargo test -p seoul-port --release --lib -- --ignored --nocapture cost_of_the_signs cost_of_the_city riverbus
```
