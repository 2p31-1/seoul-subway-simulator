# 수목·농지 이식

`woodland.ts`, `farmland.ts`, `fields.ts`를 `native/metal/src/port/scene/`의 같은 이름 파일로 옮겼다. `seoul-land.ts`에서 나무와 두렁을 심는 부분은 `seoul_land_planting.rs`로 나눴다. 공통 규칙은 [rust-port.md](rust-port.md)에 있다.

| 함수 | 만드는 것 |
|---|---|
| `woodland::woodland` | 실제 피복도의 빈 숲에 심을 나무의 자리·크기·난수 |
| `farmland::farm_structures` | 250 m 칸의 채소 이랑과 비닐하우스 인스턴스 |
| `farmland::soil_shade` | 나무·건물 밑의 접지 그림자 인스턴스와 재질 |
| `farmland::jeongok_lots` | 전곡 주택 터. `SeoulBlock`의 앞 일곱 값 |
| `fields::land_mask` | 지면 셰이더가 읽는 258×258 토지 이용 마스크 |
| `fields::embankments` | 필지 경계의 두렁 위치 |
| `fields::crop_index`, `FIELD_COS`, `FIELD_SIN` | 셰이더와 심는 형상이 공유하는 필지 계산 |
| `Planting::grove` | 가까운 250 m 칸의 숲, 관목, 한양대 언덕의 나무 |
| `Planting::bunds` | 같은 칸의 흙 두렁과 그 위의 덤불 |
| `Planting::crowns`, `distant_forest` | 먼 칸의 숲. 큰 나무만 그린다 |
| `Planting::houses`, `garden` | 전곡 마을에서 그릴 집, 집마다 붙는 지붕·담·나무 |

- `grove`와 `bunds`는 난수 하나를 이어 쓴다. `random(i*7821+j*1309)`을 만들어 `grove`, `farm_structures`, `oksu_park`, `bunds` 순서로 한 묶음에 넣는다. 앞에서 측선이나 도로가 이 난수를 쓰지 않는다.
- 칸은 지도 자료만으로 정해진다. 어느 스레드에서 어떤 순서로 만들어도 같다. 먼 칸의 `crowns`는 화면에 있는 동안 부르는 쪽이 보관한다.
- 높이와 설치 가능 여부는 클로저로 받는다. `height`는 `pavement`이고, `clear(x, z, r)`은 도로(`on_street`), 측선(`on_track`), 건축한계(`Clearance::floor`)를 함께 판정한다. 부르는 쪽이 조합한다.
- 지면 셰이더 문자열 `fields`는 옮기지 않았다. 앱을 빌드할 때 웹 원문에서 번역한다.
- 비닐하우스와 작물 종류는 웹과 같이 위성 영상을 참고한 추정 배치이며 실측이 아니다.

## 대조 시험

```sh
cd native/metal
cargo test -p seoul-port --release --locked --lib -- scene::woodland scene::farmland scene::fields scene::seoul_land_planting
PORT_FLORA=0,40 cargo test …      # 피복도의 4096 m 타일을 순서대로 40장
```

실제 피복도·수목·도로 자료에 식으로 만든 땅 세 가지와 막힌 칸을 넣는다. 나무와 두렁은 웹의 `stream`과 `skyline`을 실제로 실행해 비교한다.

- `seoul-land-planting`: 땅, 측선, 지붕, 식재 가능 판정을 양쪽에 같은 식으로 넣는다. 지붕에 막히는 한양대 언덕처럼 자료만으로는 드물게 나오는 분기를 본다.
- `seoul-land-planting-line`: 8개 노선(K1, K2, K3, K4, K7, K9, Kc, Ke)의 실제 지형, 도로, 측선, 건축한계 위에서 노선마다 선로 둘레 250 m 칸 40개 남짓과 먼 숲 한두 곳을 만든다. 같은 묶음에 들어가는 옥수공원도 함께 본다. 칸을 만드는 시간도 적는다.

나머지 계통은 `PORT_LINES`에 적어 양 끝에서 떠나는 노선으로 대조한다. 한 번에 서너 계통씩 넘긴다. 38계통 양방향이 모두 비트까지 같았다(2026-12-19).

```sh
PORT_LINES=K5,K5M,K6 cargo test -p seoul-port --release --locked --lib -- seoul_land_planting::tests::lines
```

지도 건물의 지붕(`roof_at`)은 실제 자료로 비교하지 않았다. 웹에서도 도시가 준비된 뒤에만 쓰며 한양대 언덕에만 영향을 준다.

웹의 `Batch`는 회전에 쓰는 물체 하나를 돌려쓰고, `place`를 한 번 부른 뒤에야 회전 순서가 `YXZ`로 남는다. 게임에서는 선로가 먼저 부르므로 사례도 먼저 상자를 하나 만든다. 빼먹으면 행렬의 `0`과 `-0`이 달라진다.

## 생성 시간

```sh
cargo test -p seoul-port --release --locked --lib -- --ignored seoul_land_planting::tests::timing --nocapture
```

다른 작업이 많은 기계에서도 잴 수 있게 스레드의 CPU 시간을 잰다. 벽시계로 재면 같은 칸이 100 ms를 넘기도 하는데, 계산이 아니라 CPU를 기다린 시간이다. 도로는 넣지 않아 두렁과 이랑이 실제보다 조금 많다.

M2 Pro, 부하 평균 240에서 여섯 노선의 선로가 지나는 칸 2,207개를 처음 만들 때(2026-12-19):

| 노선 | 칸 | 중앙값 | 95% | 먼 숲 전체 처음 / 다시 |
|---|---|---|---|---|
| K1 | 476 | 0.10 ms | 0.53 ms | 18.9 / 13.1 ms |
| K2 | 220 | 0.06 ms | 0.59 ms | 6.5 / 6.7 ms |
| K3 | 264 | 0.11 ms | 0.45 ms | 14.0 / 7.7 ms |
| K4 | 402 | 0.16 ms | 0.60 ms | 15.4 / 12.0 ms |
| K7 | 271 | 0.05 ms | 0.34 ms | 18.9 / 11.2 ms |
| Kc | 574 | 0.22 ms | 0.72 ms | 12.8 / 8.8 ms |

2 ms를 넘긴 것은 옥수공원의 칸 두 개뿐이다(27 ms, 62 ms). 다시 만들면 1 ms 안팎이다. 안내판 그림을 처음 한 번 그리는 시간으로 보이며 따로 재지는 않았다. 먼 숲은 작업 스레드에서 만들고, 움직일 때는 새로 들어온 줄의 `crowns`만 계산한다.
