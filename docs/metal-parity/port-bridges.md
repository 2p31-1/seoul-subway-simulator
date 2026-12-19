# 터널·교량 이식

`src/scene`의 터널, 갱구, 한강 교량, 용산 고가를 `native/metal/src/port/scene`으로 옮긴 상태와 확인 방법이다. 공통 원칙은 [rust-port.md](rust-port.md)를 따른다.

## 구성

| 파일 | 내용 | 대조 범위 |
|---|---|---|
| `bridges.rs`, `han_crossings.rs`, `han.rs` | 교량 구간, 한강 교량 목록과 교면 높이, 한강철교 선로 배치 | 값 |
| `dongho_truss.rs` | 동호대교 트러스 부재. 근경과 원경이 함께 쓴다 | 값 |
| `far_bridges.rs` | 원경 교량 24개. 거리별 두 단계, 낮·황혼·밤 | 형상, 재질 값, 주행 중 표시 전환 |
| `seoul_bridges.rs` | 한강철교, 동호·동작·잠실 등 주행 중인 교량과 도로 접속 | 형상, 도로 자료 |
| `seoul_tunnel.rs` | 상자형·아치형·원형 터널, 9호선 이른 분기와 샛강 구간 | 60 m 칸, 갱구 |
| `mountain_tunnel.rs` | 산악 터널 안쪽과 갱구 절토, 식재 | 갱구, 안쪽 벽 |
| `yongsan_flyover.rs`, `yongsan_tracks.rs`, `seoul/yongsan_profile.rs` | 용산 고가와 구내 선로의 선형·종단면 | 형상, 값 |

모두 웹과 비트까지 같다. 갱구의 땅은 시험용 식이며 실제 지형이 아니다. 7호선과 경의중앙선의 교량 본체는 `cheongdam.rs`와 `jungang.rs`에 있다.

## 재질에서 주의할 점

- `Surfaces::set`은 모든 재질을 양면으로 만든다. 웹에서 앞면만 그리는 재질은 `edit`로 되돌린다.
- `Draw::vertex_colors`를 켜면 정점색 사본을 쓰며, 사본에는 셰이더 이름이 없다. 셰이더가 있는 재질은 재질 값의 `vertex_colors`를 켜고 `Draw` 쪽은 끈다. 원경 교량이 원경 안개를 잃은 원인이었다.

## 화면으로 확인하기

`bridge-swap`은 웹 장면에서 교량을 빼고 이식 코드가 만든 교량을 넣은 장면을 만든다. 같은 렌더러로 그려 웹 장면과 비교한다.

```sh
# PORT_MATH_WASM: wasm32로 빌드한 seoul_math.wasm
PORT_MATH_WASM=… node scripts/port/bridge-base.mjs cab-k3-dongho /tmp/swap
cd native/metal
cargo run --release -p seoul-port --features oracle --example bridge-swap -- /tmp/swap/cab-k3-dongho
seoul-metal --headless --mute --scene /tmp/swap/cab-k3-dongho.native.scn --capture native.png
```

마지막 인자로 `track`을 주면 선로 칸도 바꾼다. 지형을 넘기지 않으므로 지하에서만 쓴다. `.bare.scn`은 교량을 뺀 장면으로, 바꾼 물체가 화면에 실제로 보이는지 확인하는 데 쓴다.

1440×810에서 다음 열 포즈의 차이가 0픽셀이다: 동호대교 낮, 잠실철교, 동작대교 밤, 한강철교 전경, 가평 북한강 철교, 동호대교 전경, 동호대교 밤 수면, 9호선 석촌 원형 터널, 샛강 갱구, 5호선 광화문 터널(뒤의 셋은 `track` 포함). 이 비교는 형상과 배치, 재질 이름, 그리는 순서를 확인한다. 재질 값은 웹 장면의 것을 쓰므로 대조 시험으로 따로 확인한다.

## 생성 시간

M2 Pro에서 같은 작업을 다섯 번에서 아홉 번 반복해 얻은 가장 짧은 스레드 CPU 시간이다. 다른 작업이 함께 돌고 있었고 값이 최대 25% 흔들린다.

| 대상 | CPU 시간 |
|---|---|
| 도시철도 터널 60 m, 432칸 | 중앙값 0.22 ms, 최대 0.76 ms |
| 산악 갱구, 19곳 | 중앙값 0.61 ms, 최대 0.66 ms |
| 교량 하나 전체(1.1~1.6 km) | 0.5~2.3 ms |

실제 지형에서 갱구를 만드는 시간은 재지 않았다.

## 남은 일

- 앱의 장면 경로에 연결한 뒤 하네스로 전체 화면을 비교한다.
- 산악 갱구와 용산 고가를 실제 지형 위에서 화면으로 비교한다.
