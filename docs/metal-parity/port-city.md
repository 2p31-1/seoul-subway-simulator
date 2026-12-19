# 건물·원경 이식

`src/scene`의 건물, 랜드마크, 원경 도시를 `native/metal/src/port/scene`으로 옮긴 방법과 확인 방법이다. 공통 원칙은 [rust-port.md](rust-port.md)를 따른다.

## 구성

| 파일 | 내용 |
|---|---|
| `infill.rs` | 건물 기록 읽기 |
| `building_clearance.rs` | 도로를 침범하는 건물 외곽선 자르기 |
| `seoul_facades.rs` | 건물 한 채의 벽·지붕·간판·나무, 외벽 무늬 그림 |
| `seoul_landmarks.rs` | 노량진 수산시장, 63빌딩 등 따로 만든 건물의 규칙, 농촌 지붕 |
| `seoul_icons.rs` | 멀리서도 보이는 서울의 탑을 한 메시로 |
| `distant_city.rs` | 원경 건물의 인스턴스 선택 |
| `concrete_weathering.rs` | 콘크리트·흡음판 풍화 재질의 이름과 잡음 텍스처 |
| `cityscape.rs` | 자세한 칸, 지평선, 원경을 시점에 맞춰 갈아 끼우기 |

서울 밖 노선(도쿄)의 건물 경로는 옮기지 않았다. 앱은 서울 계통만 쓴다.

## 웹과 다른 구조

- **만들기와 보이기를 나눈다.** `Skyline::update`는 만들 것(`Job`)의 목록만 돌려준다. `City::make`가 작업 스레드에서 만들고 `Skyline::accept`가 장면에 넣는다. 시점이 이미 떠난 칸의 결과는 버린다. 웹은 한 프레임 안에서 모두 만든다.
- **칸마다 다시 쓰는 값.** 도로에 맞춰 자른 외곽선은 건물마다 한 번만 계산한다. 원경 건물의 행렬은 칸이 처음 범위에 들어올 때 만들어 둔다.
- **건물 기록.** 정수 목록뿐인 파일이라 범용 JSON 해석기 대신 전용 해석기로 읽는다. 같은 결과인지 시험이 확인한다.
- **랜드마크.** 웹은 메시 하나의 색인을 고쳐 쓰고, 이식판은 탑마다 그리기를 나눠 보이고 감춘다. 삼각형은 같다.
- **도로 판정.** 웹의 `onStreet`는 지금 화면에 있는 도로 칸만 본다. 이식판은 그 칸 목록을 `City::streets`로 받는다.

## 대조

모듈 시험은 시험용 지면 위에서 웹과 비트를 비교한다. 사례는 `scripts/port/cases/scene/buildings.mjs`와 `city.mjs`에 있다.

```sh
cargo test --release -p seoul-port --lib -- scene::cityscape scene::seoul_facades scene::infill
```

화면 비교는 웹 장면에서 건물만 빼고 이식한 건물을 넣어, 같은 렌더러로 그린다. 지형과 도로망도 이식한 것을 쓴다.

```sh
PORT_MATH_WASM=<seoul_math.wasm> node scripts/port/city-base.mjs city-skyline-day <폴더>
cargo run --release -p seoul-port --features oracle --example city-swap -- <폴더>/city-skyline-day
seoul-metal --headless --mute --scene <폴더>/city-skyline-day.native.scn --capture native.png
```

`.scn`은 웹, `.bare.scn`은 건물을 뺀 장면, `.native.scn`은 이식한 건물을 넣은 장면이다. 비교할 때 주의할 점:

- 웹 장면은 `seoul-math`의 값으로 만들어야 한다. Node의 `Math`를 쓰면 끝자리가 달라진다.
- 2호선은 성수역의 네 갈래 선로(`track.seongsu`)가 있어야 한다. 빠지면 건축 한계가 달라져 지면과 건물 높이까지 틀린다.
- 한양대 캠퍼스 길은 웹이 행 객체로 표시해 두므로 JSON으로 옮긴 도로망에는 표시가 없다. 이식한 도로망을 쓴다.

<!-- 결과 -->
