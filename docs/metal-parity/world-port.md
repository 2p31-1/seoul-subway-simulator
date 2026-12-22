# 장면 조립·시점·조명·날씨 이식

`src/scene/world.ts`와 그것이 부르는 `weather`, `flight`, `person`, `solids`, `passages`, `exterior`, `adaptive`, `seoul/environment`의 Rust 판이다. 규칙은 [rust-port.md](rust-port.md)를 따른다.

## 구성

`scene/world.rs`의 `RailWorld`가 장면의 모든 부분을 묶는다. 장면 객체는 없다. 만든 모델은 `SceneSink`로 렌더러에 바로 넘기고, 렌더러가 유니폼을 채울 값은 공개 필드에 둔다.

| 파일 (`native/metal/src/port/`) | 내용 |
|---|---|
| `scene/world.rs` | `RailWorld`: 열기, 한 프레임(`render`), 시점 전환, 충돌 판정, 치우기 |
| `scene/world/build.rs`, `work.rs` | 작업 스레드의 대기열 하나. 선로 → 역 → 지형 → 도로 → 건물 → 원경 순으로 만들고, 요청한 순서대로만 내보낸다 |
| `scene/world/stream.rs` | 있어야 할 60 m 칸과 역의 번호 |
| `scene/world/ground.rs` | 지형, 도로 칸, 밭과 숲, 원경 도로와 산, 송전선을 만들고 거두는 부분 |
| `scene/world/player.rs`, `trains.rs` | 타는 편성과 승객, 마주 오는·추월·일반열차 |
| `scene/world/view.rs`, `lighting.rs` | 조작과 눈의 자세, 등 10개와 하늘·반사·안개·노출 |
| `scene/world/state.rs` | 운행 계산에서 각 부분이 읽는 값 |
| `scene/world/pieces.rs` | 화면에 있는 모델과 그 모델이 쓰는 표지 |
| `scene/world/controls.rs` | 조작(`game::Scene`)을 `RailWorld`에 잇는다 |
| `scene/world/stage.rs` | 개발용 `SceneSink`. 장면을 메모리에 모아 웹과 비교하고, 프레임마다 렌더러가 받는 호출 수를 센다 |
| `scene/weather.rs` | 구름, 비·눈, 창의 물방울, 젖은 바닥의 값 |
| `scene/flight.rs`, `adaptive.rs`, `seoul/environment.rs` | 드론과 사람의 시점, 자동 화질, 설정과 환경 시각 |
| `scene/person.rs`, `solids.rs`, `passages.rs` | 걷기와 날기, 그린 삼각형과의 충돌, 출입구와 승강장 계단 사이의 이동 |
| `scene/world/footing.rs` | 충돌에 쓸 형상을 모은다. 선로 칸과 역은 받을 때 남겨 두고, 거리·건물·다리는 사람 가까이만 다른 스레드에서 다시 만든다 |

## 한 프레임의 순서

`render` 하나가 아래를 차례로 한다.

1. 비행 시점이면 자리를 옮긴다. 선로 칸과 역을 요청하고 거둔다
2. 지형·도로·원경, 건물, 먼 교량을 요청하고 거둔다. 강 교량은 그다음에 요청한다
3. 다 된 것을 화면에 올린다. 첫 프레임은 도로 칸까지, 캡처(`whole`)는 전부 기다린다. 열차가 곧 들어갈 역도 기다린다
4. 역의 문과 안내 화면, 신호등, 건널목
5. 차량 자세와 눈 → 편성과 계기판 → 승객
6. 조명 → 날씨 → 젖은 바닥 → 역 반사
7. 다른 열차, 보행자, 한강버스
8. 강 반사의 시점과 객실 감시 화면의 카메라

렌더러는 `view.eye`, `lighting`, `weather`, `reflection`, `feed`, `kit`을 읽는다. `reflection.mirror`와 `feed`가 있으면 장면보다 먼저 그린다.

- 나무와 간판은 도로를 피한다. 웹은 만드는 순간에 떠 있는 도로 칸만 보므로, 요청할 때의 목록을 작업에 실어 보낸다. 선로와 역은 도로를 갱신하기 전, 교량은 갱신한 뒤의 목록을 쓴다.
- 대기열은 먼저 끝난 것이 있어도 요청한 순서를 지킨다. 넣은 순서가 투명한 면의 정렬 동률을 정하기 때문이다.
- `Terrain::ground`는 물 위의 높이, `Terrain::bed`는 강바닥까지의 땅 높이다. 웹도 비행 높이와 근평면에 서로 다른 값을 쓴다.
- 역 반사는 `Reflection::Probe`의 `index`가 바뀌면 `probe_position`에서 다시 찍는다. 이때 `hidden_from_probe`의 모델을 숨기고 `lamp`, `fill`, `bounce`, `beam`의 세기를 0으로 둔다. 환경 세기는 `probe_intensity`를 쓴다.
- 구름과 빗방울 셰이더의 `seconds`는 운행 경과 시간이며 `WeatherEffects`에 들어 있지 않다.
- 웹에 이름이 없던 재질 프로그램 셋에 이름을 붙였다: `seoul-terrain`(질감 지형), `seoul-tunnel-cut`(지형 끄기), `seoul-distant-terrain`(원경).

## 대조

`scripts/port/cases/scene/world.mjs`가 웹의 `RailWorld` 메서드를 장면 없이 실행한다. 노선 자료는 실제 값이고 지면과 지붕의 높이는 시험용 식이다.

| 사례 | 범위 |
|---|---|
| world | 15개 노선·방향마다 160번. 시점 8개, 조작, 탈선 3종, 낮·해질녘·밤, 날씨 5개, 터널 입구, 광명역, 용산역 지붕 |
| flight | 9개 노선에서 시점 3개를 120걸음씩 |
| lens | 외부 시점의 여유 거리, 노선마다 400개 |
| cover | 터널 앞뒤 44 m의 강수 범위, 청담대교와 영종대교의 지붕 |
| stream | 17개 노선을 160걸음 달리며 생기고 사라지는 칸과 역 |
| resolution, starts | 6만 프레임의 해상도 변화, 환경 시각 360개 |

2026년 12월 19일 결과는 모두 비트까지 같다. 0의 부호만 무시한다. 이때 `gapAt`과 `isTube`는 웹에서 기록한 값을, 광명역 범위와 영종대교 구간은 시험용으로 옮긴 식을 썼다. 교량 구간, 정차 완충기, 탈선 자세, 좌석 위치는 각 담당의 이식 코드를 얹어 시험했다.

```sh
cargo test -p seoul-port --release -- world::
```

## 장면 전체 비교

`examples/world-scene.rs`가 기준 입력마다 실제 자료로 장면 전체를 만들어 적고, `coverage.mjs`가 같은 입력의 웹 장면과 모듈별로 비교한다.

```sh
cargo run --release -p seoul-port --features oracle --example world-scene -- <폴더> K3a-bridge K9a-hall
node scripts/port/coverage.mjs run K3a-bridge K9a-hall --native <폴더>
```

웹은 출발역에서 한 번 그린 뒤 열차를 옮기므로 예제도 그렇게 한다. 그때 만든 칸이 남아 다음 장면에 영향을 준다.

남은 차이에는 그림이 같은 것이 섞여 있다.

- 강 수면과 랜드마크 아이콘은 정점이 같고 묶는 방식만 다르다.
- 강수와 구름은 모델이 아니라 `WeatherEffects`의 값으로 넘기므로 비교에 잡히지 않는다.
- 원경 띠는 웹이 버퍼를 넉넉히 잡아 빈 정점만큼 적게 세어진다.
- 도로 표지의 자리 번호는 작업 스레드가 정하는 순서에 따라 달라진다. 그림은 같다.

## 결과

2026년 12월 19일, 입력 10곳의 장면 전체에서 위 항목 말고는 차이가 없다. 기준 입력 444개는 모두 장면이 만들어진다. 같은 장면을 여러 번 만들면 도로 표지의 자리 번호만 빼고 비트까지 같다.

장면 쪽 프레임의 CPU 시간은 네 노선 주행에서 중앙값 0.3~0.6 ms, 99% 1.1 ms 이하다. GPU 시간은 들어 있지 않고, 조용한 기계에서 잰 값도 아니다.

```sh
cargo run --release -p seoul-port --features oracle --example play -- K3 옥수 1 60 drive
```

역 안내판과 편성의 화면은 작업 스레드에서 그린다. 글자가 많은 그림 한 장이 몇 ms를 쓰기 때문이다. 원경 건물은 자료에 나온 순서로 넣는다. 멀리서 겹친 면은 넣은 순서가 그림을 정하므로 해시 표의 순서를 쓰면 실행마다 화면이 달라진다.

## 남은 일

- 조용한 기계에서 GPU를 포함한 프레임 시간, 칸 생성 시간, 첫 화면 시간 측정
- 앱의 기본 경로 전환과 JavaScript 장면 실행기 제거
