# 전차선·전력선 이식

`catenary.ts`, `catenary-types.ts`, `rigid-ocs.ts`, `powerlines.ts`, `clearance.ts`를 `native/metal/src/port/scene/`의 같은 이름 파일로 옮겼다. 공통 규칙은 [rust-port.md](rust-port.md)에 있다.

| 함수 | 만드는 것 |
|---|---|
| `catenary::support`, `han_support` | 30 m 간격의 전주·빔·완철·애자. 뒤의 것은 한강 교량용 |
| `catenary::aerial` | 전차선, 조가선, 드로퍼, 급전선, 귀선 |
| `catenary::suspension`, `cheongdam_suspension` | 빔에 매다는 곡선당김 장치. 뒤의 것은 청담대교용 |
| `catenary::overhead` | 한 지점의 전차선 좌우 치우침과 높이 |
| `rigid_ocs::rigid_ocs`, `tunnel_ocs` | 강체 전차선과 터널 천장의 지지물 |
| `powerlines::PowerLines` | 열차 둘레 250 m 칸의 전봇대와 송전탑. 칸을 넣고 빼는 일까지 맡는다 |
| `clearance::Clearance` | 건물·도로 시설이 침범하면 안 되는 선로 둘레의 높이 |

- `post.ts`의 `Film`과 `blendProbe`는 GPU 처리뿐이라 장면 크레이트로 옮기지 않았다. 렌더러의 `render/web/film.rs`와 `environment.rs`가 맡고, 셰이더는 빌드할 때 웹 원문에서 번역한다. `port/scene/post.rs`에는 이 위치만 적혀 있다.
- `seoul-power.bin`은 전용 해석기로 읽는다. 소수 15자리까지는 나눗셈 한 번으로 `JSON.parse`와 같은 값이 나오며, 시험이 파일의 모든 수를 JSON 해석기와 비교한다.
- 전차선의 치수, 전봇대의 장비 구성, 종류 0인 전봇대의 위치는 웹과 같이 사진과 도로를 참고한 추정이며 실측이 아니다.

## 대조 시험

```sh
cd native/metal
cargo test -p seoul-port --release --locked --lib -- scene::catenary scene::rigid_ocs scene::powerlines scene::clearance
```

| 시험 | 입력 |
|---|---|
| `scene/catenary` | 13개 노선의 18개 경우(그중 5개 노선은 양방향). 지지물 종류가 바뀌는 곳은 모두, 나머지는 솎아서 |
| `scene/rigid-ocs` | 7개 노선 양방향. 터널은 약 1.8 km 간격, 개착 구간은 역 앞뒤 |
| `scene/powerlines` | 전봇대 칸, 송전탑 칸, 4회선 대형 철탑 칸 |
| `scene/clearance` | 16개 경우에서 각 6,000곳 |

전력선 시험의 지형은 식으로 만든 비탈이다. 실제 지형(`SeoulLand`)과 이어서 비교하지는 않았다.
