# 시점·조명·날씨 이식

`src/scene/world.ts`와 그것이 부르는 `weather`, `flight`, `glide`, `exterior`, `adaptive`, `seoul/environment`의 Rust 판이다. 규칙은 [rust-port.md](rust-port.md)를 따른다.

## 구성

| 파일 (`native/metal/src/port/`) | 내용 |
|---|---|
| `scene/world/view.rs` | `View`: 조작, 차량과 바닥 그림자의 자세, 눈의 위치·방향·화각. `buffer_size`는 화질별 화소 수 |
| `scene/world/lighting.rs` | `lights()`가 한 프레임의 `Lighting`을 만든다. 등 9개, 하늘, 반사, 안개, 노출 |
| `scene/world/stream.rs` | `Stream`: 있어야 할 60 m 칸과 역의 번호. 바뀐 것만 `Change`로 준다 |
| `scene/world/build.rs` | `Builder`: 칸과 역을 작업 스레드에서 만든다. 취소한 것은 나오지 않는다 |
| `scene/weather.rs` | `WeatherEffects`: 구름, 비·눈, 창의 물방울, 젖은 바닥의 값. `Lighting`을 고친다 |
| `scene/flight.rs`, `glide.rs` | 드론·자유·비행 시점 |
| `scene/adaptive.rs` | 자동 화질의 해상도 비율 |
| `seoul/environment.rs` | 설정 값과 환경 시각 |

웹의 장면 객체에 해당하는 것은 없다. 모두 값이며, 렌더러는 `Lighting`, `View::eye`, `WeatherEffects`를 읽어 유니폼을 채운다.

## 한 프레임의 순서

1. `view.flight.update` (비행 시점일 때)
2. `stream.update(course, 위치, 비행 중)` → 빠진 칸을 `Builder`에 요청하고 사라진 칸을 지운다. 첫 화면과 캡처는 `wait`로 모두 기다린다. `stream::urgent`인 역도 기다린다
3. `view.locate` → 차량 자세와 눈
4. `lights` → `weather.update` → `Lighting::reflect_station`. 낮은 화질에서는 마지막을 부르지 않는다

`weather.update`는 방금 만든 `Lighting`을 고치므로 매 프레임 `lights`부터 다시 부른다.

- `Terrain::ground`는 물 위의 높이, `Terrain::bed`는 강바닥까지의 땅 높이다. 웹도 비행 높이와 근평면에 서로 다른 값을 쓴다.
- `Reflection::Probe`의 `index`가 바뀌면 렌더러가 `probe_position`에서 열차와 전조등을 빼고 반사를 다시 찍는다.
- 정거장 이름을 바꾸면 `Stream::rebuild_stations`를 부른다. 선로 칸은 그대로 둔다.
- 구름과 빗방울 셰이더의 `seconds`는 운행 경과 시간이며 `WeatherEffects`에 들어 있지 않다.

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

선로와 역 이식이 함께 빌드될 때까지 `view`, `lighting`, `weather`, `flight`, `exterior`와 이 시험은 Cargo 기능 `world` 뒤에 있다.

```sh
cargo test -p seoul-port --release --features world -- world::
```

## 남은 일

- 칸, 역, 도시, 강, 다른 열차, 승객을 묶어 `SceneSink`로 넘기는 조립부
- 실제 선로 이식을 쓴 재시험
- 앱 연결과 화면 비교, 성능 측정
