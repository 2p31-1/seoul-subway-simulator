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

대조 사례가 지나지 않는 웹 코드는 조기 반환을 빼면 두 곳이다. 구로 삼각선 고가 아래의 매달린 지지대(guro-junction.ts)와, 9호선 표지가 없을 때 가양역 먼 쪽 문의 머리 표지(gayang.ts)다.

## 화면 비교

웹 장면 묶음에서 선로 칸만 이식한 코드의 출력으로 바꿔 같은 렌더러로 그린다(1440×810). 역과 주변은 웹의 것이다.

```sh
node scripts/port/scene-base.mjs front-guro <폴더>
cargo run --release -p seoul-port --features oracle --example scn-swap -- <폴더>/front-guro
seoul-metal --headless --mute --scene <폴더>/front-guro.native.scn --capture native.png
```

| 포즈 | 값이 다른 화소 | 선로 칸을 뺐을 때 8단계 넘게 다른 화소 |
|---|---|---|
| cab-k1-yongsan | 0 | 139,436 |
| front-gaehwa | 0 | 267,139 |
| front-oryu | 0 | 671,881 |
| world-guil | 2 | 78,486 |
| front-noryangjin | 3 | 603,937 |
| front-guro | 5 | 600,950 |

남은 화소의 원인은 확인하지 않았다. 그리기 자료는 비트까지 같고 바꿔 끼운 그리기의 순서는 웹과 다르므로, 깊이가 같은 면의 순서 차이로 짐작한다.

`Range::far`는 숨어 있던 부분에 대해 `hysteresis`만큼 줄어든다. 정지 화면은 모두 처음 보는 것이므로 줄어든 거리를 쓴다. 이것을 빼먹으면 먼 풀이 웹보다 많이 보인다.

## 생성 시간

`cost_of_the_west`(무시된 시험)가 60 m 칸의 생성 시간을 잰다. 다른 작업으로 부하가 170~650인 기계에서 잰 값이라 절대 성능이 아니며, 최댓값은 쓸 수 없다.

| 모듈 | 중앙값 |
|---|---|
| guro-yard | 0.82 ms |
| oryu-yard | 0.67 ms (같은 단면을 다시 구하지 않게 고치기 전 8.11 ms) |
| guil | 0.39 ms |
| guro-junction | 0.36 ms |
| yongsan-north-yard | 0.29 ms |
