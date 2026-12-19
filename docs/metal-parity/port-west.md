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

같은 장면 묶음으로 원인을 좁혔다(1440×810, 둑 둘레 390×160 화소에서 채널 차이가 8을 넘는 화소 수).

| 조건 | 화소 |
|---|---|
| 지금의 렌더러와 Chrome | 5,978 |
| 양쪽의 모든 정점 위치에 `invariant` | **0** |
| 흙 재질만 양쪽에 `invariant` | 3,455 |
| 풀 재질만 양쪽에 `invariant` | 4,790 |

양쪽이 적힌 순서대로 계산하면 완전히 같으므로 형상, 행렬, 재질 순서는 웹과 같다. 차이는 Metal 컴파일러가 빠른 수학에서 곱셈과 덧셈을 다시 묶는 순서에만 있고, 흙과 풀의 셰이더 모두에 있다. 깊이를 0~1로 옮기는 식 여덟 가지, MSL 2.4와 3.0, 수학 모드(빠름, 완화, 안전)로는 Chrome과 같아지지 않았다. 평소의 Chrome은 `invariant`를 쓰지 않으므로 우리만 붙여도 같아지지 않는다. 그래서 그대로 둔다.

실험에서 하나 더 알아낸 것은 둑 밖의 화소다. wgpu-hal은 늘 `preserveInvariance`를 켜고 정점을 버퍼에서 직접 읽는다. 둘을 ANGLE처럼 바꾸고(끄기, `stage_in`) 인스턴스 행렬의 0을 늘 0인 유니폼에서 얻으면, 값이 조금이라도 다른 화소가 50,929개에서 27,043개로 준다. 8을 넘게 다른 화소는 둑 밖에서 54개에서 11개가 된다. 눈에 보이지 않는 차이이고 wgpu-hal을 고쳐야 하므로 쓰지 않았다.

## 이식한 장면만으로 그린 화면

웹 코드를 실행하지 않고(`--scene native`) 담당 구간 14개 포즈를 그려 웹 화면과 견줬다. 구도는 `front-gaehwa`의 0.992를 빼면 모두 0.998 이상이다. 웹 화면이 JPEG라 같은 화면이어도 SSIM은 0.985~0.99에서 멈춘다([harness.md](harness.md)).

```sh
node scripts/parity/run.mjs --run west --scene native front-yeongdeungpo drone-ke-magok front-gaehwa
```

## 생성 시간

`cost_of_the_west`(무시된 시험)가 60 m 칸과 역 전체를 만드는 데 쓴 스레드 CPU 시간을 잰다. 부하가 700을 넘는 기계에서 낮은 우선순위로 잰 값이다. 순서를 빼앗긴 시간은 들어가지 않지만 캐시와 코어의 영향은 남으므로 조용한 기계에서는 이보다 짧을 것이다.

| 모듈 | 중앙값 | 최대 |
|---|---|---|
| guro-yard | 0.64 ms | 30.62 ms |
| oryu-yard | 0.63 ms | 2.02 ms |
| guro-junction | 0.38 ms | 1.37 ms |
| guil | 0.25 ms | 0.70 ms |
| yongsan-north-yard | 0.25 ms | 2.92 ms |
| noryangjin-market | 0.01 ms 미만 | 0.11 ms |

모듈 하나가 칸에 더하는 시간이며, 선로와 전차선까지 넣은 칸 전체의 시간은 아니다. guro-yard의 최댓값이 어느 칸에서 나왔는지는 확인하지 않았다.

| 역 | 처음 | 다시 만들 때 |
|---|---|---|
| 용산 | 11.7 ms | 6.1 ms |
| 노량진 | 7.5 ms | 7.9 ms |
| 영등포 | 55.0 ms | 2.8 ms |
| 신도림 | 10.9 ms | 5.1 ms |
| 구로 | 15.4 ms | 5.5 ms |
| 구일 | 10.0 ms | 2.8 ms |
| 오류동 | 5.8 ms | 5.0 ms |
| 개화 | 6.9 ms | 7.0 ms |
| 가양 | 7.9 ms | 5.2 ms |
| 광명 | 9.0 ms | 6.3 ms |

안내판을 다른 스레드에서 그리는 시간은 들어 있지 않다. '처음'은 한 번만 잰 값이고 '다시'는 여섯 번 가운데 가장 짧은 값이다.
