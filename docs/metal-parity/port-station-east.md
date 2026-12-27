# 동부·2호선 역사와 한강공원 이식

3호선·경의중앙선 옥수역과 한강공원, 7호선 자양역·청담대교·뚝섬한강공원, 2호선 성수 합류부·한양대·건대입구, 한대앞, 도봉산·장암역을 Rust로 옮긴 범위와 대조 방법이다. 공통 원칙은 [rust-port.md](rust-port.md)에 있다. 치수 가운데 사진과 영상에서 추정한 값은 웹 소스의 주석을 그대로 옮겨 두었다.

| 웹 모듈 | Rust(`port/scene/`) | 내용 | 부르는 곳 |
|---|---|---|---|
| `oksu-station` | `oksu_station` | 옥수역 두 승강장, 지상 건물, 지형 깎기 | open_station, 지형 |
| `oksu-bank` | `oksu_bank` | 강변 축과 폭, 지형, 강변북로 높이 | 지형, 도로 |
| `oksu-park` | `oksu_park` | 산책로, 화단, 램프, 강변북로 교각, 표지 | 도로, 강변 |
| `jayang` | `jayang` | 자양역 승강장·대합실·출입구·자벌레 연결 통로 | open_station |
| `cheongdam` | `cheongdam` | 청담대교 거더와 교각, 자벌레, 투광 | seoul_bridges, 도로 |
| `ttukseom` | `ttukseom` | 공원 지형과 그림, 수영장, 주차장, 진입 램프 | cheongdam, 도로, 지형 |
| `seongsu` | `seongsu` | 합류부와 유치선의 선로 | way |
| `hanyang-seoul` | `hanyang_seoul` | 한양대역과 언덕, 왕십리로 차로 | open_station, 도로, 지형 |
| `hanyang-platform`, `hanyang-yard` | 같은 이름 | 한대앞 역사와 양쪽 유치선 | open_station, 지형 |
| `konkuk`, `dobong` | 같은 이름 | 건대입구 대합실, 도봉산역과 장암역 | open_station |
| `seoul/seongsu` | `seoul/seongsu` | 합류부와 유치선의 선로 자리 | 노선, way |

## 대조

| 사례 | Rust 시험 | 범위 |
|---|---|---|
| `scene/east` | `oksu_bank` | 강변·언덕·공원의 지형 함수를 점 격자에서 |
| `scene/east-stations` | `oksu_station` | 역 9곳을 양방향으로, 지형이 있을 때와 없을 때. 합류부 전 구간, 한대앞 배선 자료 |
| `scene/east-park` | `oksu_park` | 공원 250 m 칸 196개, 교각, 청담대교와 자벌레, 램프와 난간, 왕십리로. 이 모듈이 만드는 재질의 값 |
| `seoul/seongsu` | `seoul/seongsu` | 합류부의 자리와 종단 |
| 그림 `canvas/east.mjs` | `oksu_park` | 표지, 출입구 탑, 포장, 자벌레 벽, 공원 그림, 투광의 그리기 명령 16장 |

정점, 색인, 인스턴스, 색, 그림자 설정을 비트까지 비교한다. 지면 높이는 시험용 식이고, 역의 안내 표지는 이름만 같은 대역 재질이다. 선착장 앞 포장의 좌표 셰이더(`Oksu paving`)는 이름만 비교하고, 무늬가 같은지는 포즈 `east-oksu-paving`의 화면으로 확인했다.

```sh
cd native/metal
CARGO_TARGET_DIR=<작업 폴더마다 다른 폴더> cargo test --release -p seoul-port --lib -- oksu_ seongsu
PORT_COST=1 cargo test --release -p seoul-port --lib -- --nocapture oksu_     # 생성 시간도 출력
```

### 조립한 장면에서

[이식 진행표](https://github.com/2p31-1/seoul-subway-simulator/blob/eefe6a58ae3b6afc455db3b108ec1531b8115fc9/docs/metal-parity/port-progress.md)의 기준 입력으로 장면 전체를 이식 코드만으로 만들고, 웹 장면에서 이 모듈들이 만든 인스턴스와 꼭짓점이 모두 들어 있는지 비트로 찾았다. 지형, 도로망, 안내 표지가 시험용이 아닌 실제 값이다.

| 입력 | 모듈: 인스턴스와 꼭짓점 수 | 없는 것 |
|---|---|---|
| K3a-s335 옥수 | oksu-station 19,958 · oksu-park 14,080 | 0 |
| K3a-bridge 동호대교 | oksu-park 12,590 | 0 |
| Kca-sk114 옥수 | oksu-station 13,807 · oksu-park 28,340 | 0 |
| K7b-s728 자양 | jayang 22,801 · cheongdam 23,120 · ttukseom 1,766 | 0 |
| K7a-bridge 청담대교 | cheongdam 23,118 | 0 |
| K2b-s209 한양대 | hanyang-seoul 2,557 | 0 |
| K2b-s212 건대입구 | konkuk 500 | 0 |
| K2a-s211, K2Sa-s211 성수 | seongsu 18,662 · 56,730 | 0 |
| K4a-s449, Kda-sk251 한대앞 | 각각 hanyang-platform 378 · hanyang-yard 25,148 | 0 |
| K7a-s709 장암, K7a-s710 도봉산 | dobong 1,903 · 6,792 | 0 |

```sh
cargo run --release -p seoul-port --features oracle --example world-scene -- <폴더> K3a-s335
node scripts/port/coverage.mjs dump K3a-s335 src/scene/oksu-station.ts -o web.pmd
node scripts/port/coverage-find.mjs web.pmd <폴더>/K3a-s335/world.pmd
```

`coverage.mjs run --native`의 모듈별 표에는 그 밖의 차이가 남아 보일 수 있다. 재질과 크기가 같은 그리기를 순서대로 짝짓기 때문에 순서가 다르면 다른 것끼리 비교한다. 위 표는 순서를 보지 않으며, 그리기 순서는 확인하지 않았다.

### 화면에서

공통 [비교 도구](harness.md)의 `native` 엔진으로 웹 화면과 비교했다. 이 엔진은 JavaScript를 실행하지 않고 이식한 장면만 그린다. 이 영역의 38포즈는 SSIM 0.979~0.991(평균 0.988), ΔE 0.64~0.95(평균 0.82)다. 이 가운데 18포즈(`east-*`)는 이 모듈의 가까운 자리를 보려고 새로 넣었다. 자양, 한대앞, 도봉산, 장암, 경의중앙선 옥수, 뚝섬 수영장과 자벌레, 선착장 앞 포장이다.

```sh
node scripts/parity/run.mjs --run <이름> --scene native 'east-*' front-oksu drone-oksu front-cheongdam drone-hanyang
```

눈으로 견줘 본 16포즈에서는 역사, 공원 그림, 표지, 조명, 나무, 도로의 차량이 같은 자리에 있다. 수영장 입구의 차이 그림에서는 나무와 가는 선의 가장자리, 공원 그림의 가까운 자전거길 경계만 옅게 남는다. 달리는 동안의 화면은 비교하지 않았다.

### 생성 비용

다른 빌드가 함께 도는 M2 Pro에서 잰 스레드 CPU 시간이다. 목표는 칸 하나에 2 ms다. 역은 나누지 않고 한 번에 만든다.

| 대상 | 두 번째부터의 중앙값 |
|---|---|
| 자양역 | 0.9~1.5 ms |
| 옥수역 | 0.9~2.0 ms |
| 한대앞역과 유치선 | 1.3~3.3 ms |
| 한양대, 건대입구, 도봉산, 장암 | 0.04~0.34 ms |
| 청담대교 전체(자벌레와 뚝섬한강공원 포함) | 1.0~2.6 ms |
| 옥수 한강공원의 가장 촘촘한 칸 | 0.13 ms |

같은 일을 되풀이해도 값이 두 배쯤으로 갈린다. 성능 코어와 효율 코어의 차이로 보이지만 어느 코어에서 돌았는지는 재지 않았다. 빠른 쪽 값은 모두 2 ms 안이고, 한대앞은 느린 쪽에서 넘는다.

한대앞을 표본 추출로 보면 정점 법선, 경계구, 가까운 역 찾기에 시간이 많이 들었다. 세 계산을 결과의 비트를 바꾸지 않고 줄였으며(`geom/geometry.rs`, `lines.rs`의 `segment`) 다른 역과 선로에도 함께 쓰인다. 역마다 가장 빠른 중앙값끼리 견주면 9~26% 줄었다.

청담대교는 처음 만들 때 재질 그림까지 165~220 ms가 든다. 대부분 공원 그림(3072×960) 한 장이며 141~171 ms다. 그림을 가로띠 8개로 나누어 동시에 그려 보았으나 색 채널 28,820개가 최대 139까지 달라져 쓰지 않았다. 작업 스레드에서 한 번만 그린다.

## 조명

웹의 자벌레 벽과 청담대교 투광은 `Street LEDs` 재질의 색을 매 프레임 따라간다. Rust에서는 가로등 색을 바꾼 쪽이 `cheongdam::cheongdam_lighting(kit)`을 한 번 부른다. 값이 바뀔 때만 부르면 된다.
