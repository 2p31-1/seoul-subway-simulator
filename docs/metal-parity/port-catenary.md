# 전차선·전력선 이식

`catenary.ts`, `catenary-types.ts`, `rigid-ocs.ts`, `powerlines.ts`, `clearance.ts`를 `native/metal/src/port/scene/`의 같은 이름 파일로 옮겼다. 공통 규칙은 [rust-port.md](rust-port.md)에 있다.

| 함수 | 만드는 것 |
|---|---|
| `catenary::support`, `han_support` | 30 m 간격의 전주·빔·완철·애자. 뒤의 것은 한강 교량용 |
| `catenary::aerial` | 전차선, 조가선, 드로퍼, 급전선, 귀선 |
| `catenary::suspension`, `cheongdam_suspension` | 빔에 매다는 곡선당김 장치. 뒤의 것은 청담대교용 |
| `catenary::overhead` | 한 지점의 전차선 좌우 치우침과 높이 |
| `rigid_ocs::rigid_ocs`, `tunnel_ocs` | 강체 전차선과 터널 천장의 지지물 |
| `powerlines::build` | 250 m 칸 하나의 전봇대나 송전탑과 전선. 칸을 넣고 빼는 일은 `world/ground.rs`가 맡는다 |
| `clearance::Clearance` | 건물·도로 시설이 침범하면 안 되는 선로 둘레의 높이 |

- `post.ts`의 `Film`과 `blendProbe`는 GPU 처리뿐이라 장면 크레이트로 옮기지 않았다. 렌더러의 `render/web/film.rs`와 `environment.rs`가 맡고, 셰이더는 빌드할 때 웹 원문에서 번역한다. `port/scene/post.rs`에는 이 위치만 적혀 있다.
- `seoul-power.bin`은 `build.rs`가 이진 자료(3.0 MB)로 묶어 실행 파일에 넣고 `seoul/pack.rs`의 `Power`가 읽는다. 시작할 때는 칸 목록만 만들고 지지물은 쓸 때 푼다. 좌표는 0.1 m 단위 정수이며 x가 -0인 전봇대 하나도 그대로 보존한다. `power_pack_equals_the_file` 시험이 원본 JSON의 모든 값, 칸, 순서와 비교한다.
- 전차선의 치수, 전봇대의 장비 구성, 종류 0인 전봇대의 위치는 웹과 같이 사진과 도로를 참고한 추정이며 실측이 아니다.

## 대조 시험

```sh
cd native/metal
cargo test -p seoul-port --release --locked --lib -- scene::catenary scene::rigid_ocs scene::powerlines scene::clearance seoul::pack
```

| 시험 | 입력 |
|---|---|
| `scene/catenary` | 13개 노선의 18개 경우(그중 5개 노선은 양방향). 지지물 종류가 바뀌는 곳은 모두, 나머지는 솎아서 |
| `scene/rigid-ocs` | 7개 노선 양방향. 터널은 약 1.8 km 간격, 개착 구간은 역 앞뒤 |
| `scene/powerlines` | 식으로 만든 비탈 위의 전봇대 칸, 송전탑 칸, 4회선 대형 철탑 칸 |
| `scene/powerlines-line` | 12개 노선 13개 경우. 실제 지형(`SeoulLand`)과 건축 한계 위에서 노선 둘레의 전봇대 칸과 송전탑 칸을 40개씩 |
| `scene/clearance` | 16개 경우에서 각 6,000곳 |

송전탑 전선의 지면 여유 4 m를 1 mm 바꾸면 `scene/powerlines-line`의 13개 경우 중 12개가 실패한다. 칸을 넣고 빼는 순서는 대조 시험이 없다.

## 화면 비교

웹 장면에서 전봇대와 송전탑만 이식 코드의 결과로 바꿔 그린다. 지형도 이식한 것을 쓴다.

```sh
node scripts/port/power-base.mjs front-portal-gapyeong <폴더>
cd native/metal
cargo run --release -p seoul-port --features oracle --example power-swap -- <폴더>/front-portal-gapyeong
```

`.native.scn`이 바꾼 장면, `.bare.scn`이 전력선을 뺀 장면이다. 1440×810에서 웹 원본과 다른 화소 수는 다음과 같다.

| 포즈 | 바꾼 장면 | 전력선을 뺀 장면 |
|---|---|---|
| front-seongsu | 0 | 2,450 |
| front-portal-gapyeong | 0 | 10,829 |
| front-portal-namwirye | 0 | 8,608 |
| ext-kc-gapyeong-side | 1 (값 1 차이, 원인은 찾지 않음) | 558 |

2호선은 성수역 둘레의 네 선로가 건축 한계에 들어가야 한다. 이 선로를 빼고 만들면 성수 지선을 가로지르는 전선이 생긴다.

## 남영~세류의 전철주

남영에서 구로까지 역 밖은 앵글을 엮은 기둥의 문형이다(`gyeongbu_masts::seoul_portals`). 길과 역사가 위로 지나는 자리의 70 m 안과 승강장 옆에는 낮은 전주가 선다. 남영에서 세류까지는 약 4 m 떨어진 두 선로가 빔에서 내린 기둥 하나에 함께 매달리고(`drop_pairs`), 승강장 옆의 기둥은 둥글다. 역마다 본 사진은 코드의 주석에 있고, 역 사이는 같다고 추정했다. 버팀대의 길이는 눈으로 어림한 값이다. 견줄 자세는 `poses.json`의 `masts-*`이다.

## 전선을 받치는 부품

가동 브래킷은 `catenary::cantilever` 하나가 그린다. 외기둥, 빔에서 내린 기둥, 지붕에서 내린 기둥이 모두 이것을 쓴다. 표의 "규격"은 철도 전철전력설비 시설지침(2008년 개정)의 값이고, "비율"은 사진에서 팔 길이에 견주어 잰 값이며, 나머지는 추정이다.

| 부품 | 값 | 근거 |
|---|---|---|
| 가고(지지점의 조가선과 전차선 사이) | 0.96 m | 규격 112조 |
| 드로퍼 간격 | 5 m | 규격 119조 |
| 수평관과 경사관 | 발에서 위 관까지 1.19 m, 팔 2~2.6 m | 비율 0.41(수원, 신도림, 영등포) |
| 관의 지름 | 경사관 60, 수평관 48, 곡선당김 관 34 mm | 추정 |
| 장간애자 | 두 관의 기둥 쪽에 하나씩, 0.7 m와 0.64 m, 갓 12개 | 자리는 규격 111조와 사진, 길이는 비율 |
| 곡선당김쇠 | 활꼴, 옆으로 0.8 m, 약 11° | 규격 125조, 길이는 비율 |
| 급전선의 애자 | 지름 250 mm 현수애자 4개 | 규격 111조와 사진 |
| 내린 기둥 | 지름 0.16 m | 비율 |
| 빔의 아랫면 | 7.1 m(남영~천안의 표로 확인한 구간), 다른 곳 6.36 m | 비율. 위 관에서 1.4~1.9 m 위 |

전차선은 레일 위 4.60 m에 있다. 규격은 5.0~5.4 m이다. 차량의 집전장치와 역의 천장이 이 값에 맞춰져 있어 그대로 두었다. 급전선 말고 보호선이나 부급전선이 어느 전주에 몇 가닥 걸리는지는 확인하지 못해 그리지 않는다.

## 노선마다의 전주

역 둘레에서 사진으로 본 꼴을 `catenary_types.rs`의 표 넷이 정한다. `suburban`은 안산선, 수인분당선, 서해선의 기둥, `platform_columns`는 승강장 옆의 기둥, `pair_portals`는 두 선로를 문형 하나가 건너는 역, `single_masts`는 2, 3, 4호선의 단독주 구간이다. 본 사진의 번호는 각 함수의 주석에 있다. 역과 역 사이의 먼 구간은 가까운 역과 같다고 짐작했다. 승강장 옆의 급전선은 실물에서 빔 위에 있는 곳이 많지만, 역 지붕과의 간격을 확인하지 못해 6.02 m로 두었다.

2, 3, 4, 7호선의 문형은 급전선을 빔 아래에 매단다. 사진에서 빔 위의 틀을 확인한 용답, 신답, 신대방, 지축, 동작, 도봉산의 역 밖만 `raised_feeders`가 위로 올린다. 급전선은 앞뒤 전주와의 한 칸에서 비스듬히 오르내린다. 당산과 동작에서는 문형이라도 팔이 양쪽 기둥에서 나온다(`arms_from_masts`). 2, 3호선의 네 곳에서는 두 선로의 급전선이 너비 약 1.3 m의 틀 하나에 모인다(`feeders_together`).
