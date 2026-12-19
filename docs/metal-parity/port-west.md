# 용산·서부 역의 Rust 이식

1호선 용산~오류동, 광명, 9호선 개화·가양, 공항철도 마곡대교의 특수 역사와 선로 묶음이다. 원칙과 시험 방법은 [rust-port.md](rust-port.md)를 따른다.

| 웹 모듈 | 이식 | 대조하는 것 |
|---|---|---|
| yongsan-roof | `scene/yongsan_roof.rs` | 승강장 지붕의 모든 그리기 |
| yongsan-north-yard | `scene/yongsan_north_yard.rs` | 선로 축, 지도 건물을 빼는 범위, 칸마다 모든 그리기 |
| yongsan-traffic | `scene/yongsan_traffic.rs` | 공개 시각표에서 고른 KTX-이음, 편성의 대차 위치 |
| noryangjin-market | `scene/noryangjin_market.rs` | 칸마다 모든 그리기 |
| guro-yard, guro-junction | `scene/guro_yard.rs`, `guro_junction.rs` | 선로 배치, 빼는 범위, 칸마다 모든 그리기 |
| guro-station, sindorim, yeongdeungpo | 같은 이름 | 역 하나의 모든 그리기, 영등포 안내판의 캔버스 명령 |
| guil | `scene/guil.rs` | 2층 선로, 안양천, 역, 안내판의 캔버스 명령 |
| oryu-yard | `scene/oryu_yard.rs` | 칸마다 모든 그리기 |
| gaehwa | `scene/gaehwa.rs` | 역과 차량기지, 나무가 있을 때와 없을 때 |
| magok | `scene/magok.rs` | 교량 상판과 재질 |
| gayang | `scene/gayang.rs` | 역, 안전문, 대피 열차에 맞춰 움직이는 문짝 |
| gwangmyeong | `scene/gwangmyeong.rs` | 역사 전체, 유리 재질, 안내판의 캔버스 명령 |

모두 웹과 비트까지 같다. 셰이더는 이름만 비교한다. 실제 표지를 단 역 전체는 `scene::station` 시험이 따로 본다(용산, 노량진, 영등포, 신도림, 구로, 구일, 오류동, 광명, 개화, 가양). yongsan-tracks는 선로 레인이 옮겼다.

```sh
cargo test -p seoul-port --release --lib -- scene::yongsan scene::guro scene::guil     # native/metal에서
```

대조 사례가 지나지 않는 웹 코드는 조기 반환을 빼면 두 곳이다. 지금 자료로는 게임에서도 지나지 않는다.

- 구로 삼각선 고가 아래의 매달린 지지대(guro-junction.ts): 시각표로 만든 서로 다른 선형 22개를 모두 실행해 한 번도 지나지 않음을 셌다.
- 9호선 표지가 없을 때 가양역 먼 쪽 문의 머리 표지(gayang.ts): 9호선 표지는 이 역에서 늘 만들어진다(코드로 확인).

## 장면 전체 비교

`world-scene`으로 만든 장면 전체를 웹 장면과 모듈별로 견준다. 담당 구간의 입력은 25개이며 `scripts/port/coverage-extra.json`에 오류동, 용산 북쪽, 구로 삼각선, 노량진 남쪽, 마곡대교를 더했다. 위 표의 모듈은 나온 곳마다(1~6곳) 차이 0이었다. yongsan-traffic은 직접 그리는 것이 없어 이 비교에 나오지 않으며 모듈 시험으로만 본다.

```sh
cargo run --release -p seoul-port --features oracle --example world-scene -- <폴더> K1a-s144 K1a-s135-600     # native/metal에서
node scripts/port/coverage.mjs run K1a-s144 K1a-s135-600 --native <폴더>
```

용산 구내의 자갈은 인스턴스 목록이 같고 놓인 자리만 다른 그리기가 여럿이다. 비교 도구가 짝을 지을 때 배치 행렬까지 본다.

## 화면 비교

웹 장면 묶음에서 선로 칸과 역을 빼고, 이식한 것을 렌더러에 바로 넣어 같은 조명과 카메라로 그린다(1440×810). 차량, 건물, 지형은 웹의 것이다.

```sh
PORT_MATH_WASM=<seoul_math.wasm> node scripts/port/scene-base.mjs free-sindorim-platform <폴더>
cargo run --release -p seoul-render --features oracle -- --scene-port <폴더>/free-sindorim-platform     # native/metal에서
```

| 포즈 | 값이 다른 화소 | 가장 큰 차이(0~255) |
|---|---|---|
| free-yongsan ¹ | 3 | 3 |
| drone-yongsan | 27 | 63 |
| front-noryangjin | 11 | 28 |
| front-yeongdeungpo | 1 | 1 |
| free-sindorim-platform | 42 | 124 |
| front-guro | 19 | 221 |
| drone-guro | 16 | 15 |
| world-guil | 44 | 130 |
| front-oryu | 3 | 38 |
| front-gaehwa | 74 | 22 |
| drone-gaehwa | 116 | 21 |
| front-k9-gayang | 2 | 81 |
| free-k1g-gwangmyeong | 137,279 | 1 |

¹ 아래의 재질 순서를 맞추기 전의 도구로 잰 값이다.

- 광명은 모두 1단계 차이다. 조립부가 프레임마다 고치는 지붕 유리색을 비교 도구가 고치지 않아서로 짐작한다.
- 신도림, 구로, 구일의 가장 큰 차이는 초록 신호등이다. 비교 도구는 신호 상태를 넣지 않고, 장면 조립부는 넣는다.
- 나머지는 레일, 승강장 모서리, 먼 구조물에 흩어진 화소다. 원인은 확인하지 않았다.

### 겹친 면과 재질의 순서

신도림 승강장 지붕 끝에서는 `base` 면과 `steel` 면이 한 평면에 정확히 겹친다. 깊이가 같으면 나중에 그린 쪽이 보이고, three.js는 불투명한 것을 재질 번호 순으로 그린다. 정점색 재질의 사본은 처음 쓰일 때 번호를 받으므로, **처음 쓰이는 순서가 화면을 바꾼다.**

- 일부만 바꿔 넣는 비교 도구는 처음 쓰는 칸이 웹과 달라 지붕 끝 14,674화소가 달랐다. 웹이 만든 순서를 `.port`에 적고 그대로 먼저 만들게 했더니 42화소가 되었다.
- 장면 전체를 조립할 때는 작업 스레드가 사본을 만드는 차례가 실행마다 다르다. 그래서 스레드를 띄운 뒤 생긴 재질은 렌더러에 처음 넣을 때 번호를 받는다(`Surfaces::order_by_draws`). 신도림, 용산, 개화, 가양, 광명, 영종대교 장면에서 순서가 웹과 같다. 자갈 조각(`track-ballast`)과 체결구(`base`) 한 쌍만 반대이며 두 면은 겹치지 않는다.
- 모델을 렌더러에 넣는 순서를 바꾸면 이런 면의 위아래가 바뀔 수 있다. `world-scene`이 정점색 재질의 순서를 적는다.

### 개화 인상선 옆 둑

`front-gaehwa`에서 둑 옆면이 Chrome은 흙색, Metal은 풀로 보인다. 웹의 `landscape`가 흙 판(`base`)과 풀 판(`depot grass`)의 옆면을 한 평면에 겹쳐 놓았기 때문이다. 두 판은 크기가 달라 깊이가 반올림 수준에서 갈리고, 어느 쪽이 앞인지는 셰이더 컴파일러가 정점 위치를 계산하는 방법에 달려 있다.

정점 위치에 `@invariant`를 붙이면 같은 장면에서 이 면의 일부가 흙색으로 바뀐다. 그래도 Chrome과 같아지지는 않고 다른 모든 장면의 깊이에도 영향을 주므로 쓰지 않았다. 형상, 재질, 그리는 순서는 웹과 같다.

## 생성 시간

`cost_of_the_west`(무시된 시험)가 60 m 칸의 생성 시간을 잰다. 다른 작업으로 부하가 170~650인 기계에서 잰 값이라 절대 성능이 아니며, 최댓값은 쓸 수 없다.

| 모듈 | 중앙값 |
|---|---|
| guro-yard | 0.82 ms |
| oryu-yard | 0.67 ms (같은 단면을 다시 구하지 않게 고치기 전 8.11 ms) |
| guil | 0.39 ms |
| guro-junction | 0.36 ms |
| yongsan-north-yard | 0.29 ms |
