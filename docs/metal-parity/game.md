# 운행·입력·시점

앱은 웹의 `src/seoul/main.ts`와 `src/game.ts`를 고치지 않고 JavaScriptCore에서 실행한다. 노치, 역전기, 문, 시각표, 분기, 시점, 설정의 규칙을 Rust로 다시 쓰지 않으므로 웹이 바뀌면 다시 묶기만 하면 된다.

## 구성

| 파일 | 역할 |
|---|---|
| `native/metal/js/game/page.js` | 브라우저 대역. 시계·타이머·애니메이션 프레임, 파일, 저장소, 소리와 음성 명령 |
| `js/game/dom.js` | 템플릿 해석, 선택자, 이벤트만 있는 작은 DOM. 배치와 스타일 계산은 없다 |
| `js/game/camera.js` | 장면 없이 `RailWorld`의 카메라 함수를 그대로 실행 |
| `js/game/world.js` | `game.useWorld(factory)`로 전체 장면과 카메라 전용을 바꾸는 자리 |
| `js/game/state.js` | 운행 상태를 JSON으로 정리 |
| `js/game/index.js` | 앱이 부르는 `globalThis.game` |
| `js/game/plugin.mjs`, `build.mjs` | 모듈 교체 규칙, 묶기(`build.rs`가 호출) |
| `src/sim/page.rs` | 엔진을 소유하고 입력과 시각을 전달, 상태를 읽음 |
| `src/sim/mirror.rs` | 상태를 기존 화면 코드가 읽는 `Drive`로 변환 |
| `src/app/trip.rs` | 창 이벤트를 전달하고 기존 선택창·지도·도움말이 열리면 시계를 멈춤 |

교체하는 모듈은 `main.ts`가 부르는 `Game`(실행 중인 인스턴스를 기억하는 상속 클래스)과 `game.ts`가 부르는 `RailWorld` 두 개뿐이다.

## 시간

`game.tick(now, wall)`만 시간을 움직인다. 예약된 타이머를 시각 순서로 실행하고 애니메이션 프레임을 한 번 돌린다. `now`는 멈출 수 있는 화면 시계(ms), `wall`은 실제 시각(1970년 기준 ms)이다. 같은 입력과 시각이면 결과가 같다. 한 프레임이 2초를 넘으면 웹과 같이 일시정지한다. 정차 중에도 계속 호출해야 승강장, 방송, 혼합기가 이어진다.

## 입력

`key(code, down, repeat, 보조키)`의 code는 DOM 이름이고 winit의 `KeyCode` 이름과 같다. 주행 화면의 마우스는 `pointer`와 `wheel`, 단추는 `press`와 `click`, 입력란은 `set`을 쓴다. 휠은 아래쪽이 양수다. `depart(계통, 방향, 역번호, 'drive'|'ride')`는 시작 화면의 양식을 채우고 출발한다.

숫자 키는 웹과 같다: 1 비상제동, 2 운전실, 3 객실, 4 창가, 5 외부, 6 전방, 7 열차 위치·시각표, 8 드론, 9 자유, 0 비행. T는 배속이다. 승강장 시점은 웹에 없으므로 창에서는 고를 수 없고 `--view platform` 캡처로만 쓴다.

Tab(운행 선택), F1(도움말), G(노선도)는 웹 화면을 그릴 수 있을 때까지 기존 Rust 화면을 연다.

## 상태

`game.state()`의 최상위는 `screen`(select, loading, trip), `stage`(on, pause, route, finish), `rate`, `preferences`, `trip`, `view`, `toast`다.

- `trip`: 단계(`phase`), 위치·속도·가속도(m, m/s), 노치, 역전기, 문 개도 0~1과 좌우, 부저, 자동문, 제한·권장·탈선 속도, 종착 방호, 현재·목표·종착역, 절연구간과 신호, 차량별 제동, 시각표, 탈선, 마지막 평가. 무한대는 `null`이다.
- `trip.span`: 열차 앞뒤의 역. 2호선은 웹이 출발역을 0 m로 돌리고 급행은 선로가 달라 거리가 Rust 노선과 다르다. `mirror.rs`가 두 역 사이의 비율로 환산한다.
- `view`: 카메라 위치(f64), 사원수, 화각, 근평면, 선로를 불러올 중심 거리.

## 소리

`game.drain()`은 웹 `RailAudio`가 워클릿에 보내는 `open`, `frame`, `event`, `dispose`를 그대로, 방송은 `speak`와 `silence`, 환승곡은 `music`, `music-volume`, `music-stop`으로 준다. 음성의 시작과 끝은 `spoken(id, 'start'|'end'|'error')`로 돌려준다.

## 확인

```sh
node --test native/metal/js/game/*.test.mjs
node native/metal/js/game/check-cameras.mjs <비교 결과 폴더>/web-cache
cd native/metal && cargo test --release --locked --target-dir target -- page:: mirror:: trip::
```

시험은 DOM과 Node 전역이 없는 컨텍스트에서 실제 묶음을 실행한다. 카메라 검사는 브라우저에서 잰 포즈별 값과 1 mm, 0.001° 안에서 같아야 한다. 지형을 싣지 않으므로 드론·자유·비행의 높이 제한은 판정에서 빼고 차이만 출력한다.

시험 실행 파일은 `allow-jit`로 서명하지 않아 엔진이 해석기로 돈다.

## 남은 차이

- 시작 화면, HUD, 일시정지 화면은 아직 Rust 화면이다. 분기 단추, 배속, 정차역 목록, 시각표 선택은 동작하지만 그려지지 않는다.
- 다른 열차와의 충돌은 전체 장면을 연결해야 판정된다. 카메라 전용에서는 검사하지 않는다.
- 자유·비행 시점의 지면 높이는 Rust 지형을 쓴다. 웹 지형과 다른 곳이 있다.
- `--speed`, `--offset`, `--ato`, `--frames`로 시작한 창과 캡처는 기존 Rust 운전 계산을 쓴다.
