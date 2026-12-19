# 장면 호스트

웹 장면 코드(`RailWorld`)를 앱 안의 JavaScriptCore에서 실행해 [장면 묶음](scn-format.md)을 만드는 부분이다. 웹 소스는 고치지 않는다. 묶을 때 `world.ts`의 `new T.WebGLRenderer(`와 `new T.PMREMGenerator(`만 대역으로 바꾸며, `network.ts`의 `departure`에는 받은 인자를 남기는 기록만 더한다. 이 가운데 하나라도 소스에서 찾지 못하면 빌드가 실패한다.

## 구성 (`native/metal/`)

| 파일 | 역할 |
|---|---|
| `js/host/dom.js` | 장면 코드가 쓰는 만큼의 브라우저 대역. 파일·시계·압축 해제는 `native` 함수가 맡는다 |
| `js/host/canvas.js` | 2D 캔버스 명령 기록. Chrome에서는 진짜 컨텍스트에도 함께 그린다 |
| `js/host/renderer.js`, `hdr.js` | WebGL 렌더러, PMREM, HDR 로더 대역 |
| `js/host/pack.js` | 변경 감지와 묶음 직렬화 |
| `js/host/index.js` | 포즈 배치와 `host.open / frame / take / snapshot / adopt` |
| `js/host/trip.js` | 노선을 만든 `departure()` 인자의 기록 |
| `js/host/app.js` | 웹 시작 화면·운행(`js/game`)과 장면을 한 문맥으로 합친 진입점 |
| `js/host/build.mjs` | rolldown으로 파일 하나로 묶음. `build.rs`가 실행 파일에 넣는다(축소 후 2.8 MB) |
| `src/host/jsc.rs` | 시스템 JavaScriptCore 연결. 파일 읽기는 `public/` 안으로 제한한다 |
| `src/host/swap.rs` | 묶음의 `native`에 맞춰 이식 모델을 넣고 뺌 |
| `src/host/mod.rs` | `Scene`(한 스레드에서 직접 사용)과 `Host`(장면 스레드와 명령·이벤트 통로) |
| `scripts/scene-dump.mjs` | 포즈를 `.scn` 파일로 저장 |
| `examples/scene-host.rs` | 창 없이 앱 쪽 결과를 덤프와 비교 |

## 부르는 규칙

- `render()`(또는 `game.tick()`)마다 `host.take()`를 한 번 부른다. 강 반사와 CCTV는 시간과 거리로 갱신을 거르므로, 여러 프레임을 한 묶음으로 합치면 반사 카메라와 물체 행렬의 시점이 어긋난다.
- 노선이나 포즈를 새로 열면 첫 묶음이 `full:true`다. 받는 쪽은 이전 레코드를 모두 버린다. 받는 쪽만 다시 시작할 때는 `host.resync()`를 부른다. 역 반사 프로브까지 다시 찍는다. `host.snapshot()`은 시험용이고 프로브 패스가 없다.
- 묶음의 배열 포인터는 다음 JavaScriptCore 호출까지만 유효하다. `Engine::eval_bytes`는 복사해 돌려준다.

## 메모리

- 묶음 기록기는 형상·재질·텍스처에 `dispose` 듣개를 단다. 모듈이 쥔 형상은 장면보다 오래 살기 때문에, 기록을 지울 때 듣개도 떼고 장면이 끝나면 `Packer.release()`로 참조를 모두 끊는다. 그러지 않으면 노선을 바꿀 때마다 지난 장면이 통째로 남는다.
- 새 장면의 첫 묶음을 넘긴 직후 한 번 수거한다(`native.garbage`). 장면 스레드에서는 `JSGarbageCollect`만으로 늦게 듣거나 일부만 들어서, 같은 스레드의 실행 고리를 0.3초 돌린다. 그동안 장면 갱신이 한 번 멈춘다.

## 이식한 코드로 바꾸기

웹 장면의 한 부분을 [이식한 Rust 코드](rust-port.md)가 대신 그리게 하는 장치다. 웹 코드는 계속 돌지만 그 물체는 본 화면, 그림자, 강 반사, CCTV, 프로브의 모든 목록에서 빠진다. 이식이 끝난 부분을 나머지 웹 장면 안에서 확인하는 데 쓴다.

- `host.replace(['track'])` 뒤에 `host.resync()`를 부른다. 이름은 `track`(60 m 선로 칸), `stations`, `train`(편성과 바닥 그림자)이다. 빈 배열이면 원래대로 돌아간다.
- 그때부터 묶음의 JSON에 `native`가 실린다. 바꾸지 않을 때는 `null`이다.

```
{modules:['track'], track:[칸 번호...], stations:[역 번호...],
 signal:{position, elapsed, serviceTime, last, current, stopped, closed, departureTime|null},
 trip:{key, index, dir, vehicle, booking:{day, run, at}|null}|null}
```

- 칸 `i`는 `i*60` m에서 시작한다. `stations`에는 만들기가 끝난 역만 있다.
- `signal`은 신호등과 건널목이 읽는 운행 값이다. `last`와 `current`는 종착역과 현재 역의 번호다.
- `trip`은 웹이 `departure()`에 넘긴 인자이고 노선이 바뀐 묶음과 전체 묶음에만 있다. `booking.run`은 그날 시각표 파일을 `readRuns`로 읽은 배열의 번호다. 노선과 선로 값 자체는 싣지 않는다. Rust가 같은 자료로 만든다.
- `src/host/swap.rs`의 `Swap`이 이 목록에 맞춰 이식한 칸을 `SceneSink`에 넣고 뺀다. 노선은 `trip`의 인자로 `departure`를 불러 새로 만들고, 칸은 `scene/world/pieces.rs`의 `Pieces`가 작업 스레드에서 만든다. 신호등(`Lamps`)과 경원선 건널목(`CrossingMotion`)은 `signal`로 매 프레임 고친다.
- 지금 Rust로 바꿀 수 있는 것은 `track`뿐이다. `stations`와 `train`은 웹 물체를 빼기만 하고 대신 그리는 것이 없다.

```sh
seoul-metal --headless --mute --scene 포즈.json --capture 화면.png --frames 240 --ported track
```

포즈 JSON은 `scripts/parity/poses.json`의 항목 하나이며 `date`를 적어야 실행마다 같은 시각이 된다. 기본 창에는 이 옵션이 없다.

## JIT

`com.apple.security.cs.allow-jit` 권한이 없으면 JavaScriptCore는 오류 없이 인터프리터로 돈다. 시작할 때 이 권한이 실제로 있는지 확인하고 없으면 경고한다. 반복문 시간을 재는 방법은 기계가 바쁠 때 잘못 경고해서 쓰지 않는다.

```sh
cargo build --release --locked --target-dir target --example scene-host
codesign -f -s - --entitlements jit.entitlements target/release/examples/scene-host
target/release/examples/scene-host pose.json dump.scn --frames 240
```

## 확인 방법

1. **앱과 덤프 비교**: draw·지오메트리·인스턴스·재질·텍스처 수와 정점·인덱스 바이트가 같아야 한다. 인스턴스 행렬, 색, draw 행렬은 1e-9 이하이거나 f32 끝자리 하나(1 ulp) 이내여야 한다. 바이트로 비교하지 않는 이유는 V8과 JavaScriptCore의 `sin`·`cos` 마지막 비트가 다르기 때문이다. 같은 포즈를 Node에서 두 번 만들면 바이트까지 같다.
2. **변경분 누적**: `node --test js/host/replay.test.mjs`. 240걸음 달리며 시점과 날씨를 바꾸고, 받은 변경분을 누적한 상태가 `host.snapshot()`의 전체 묶음과 같은지 본다.
3. **운행과 장면**: `node --test js/host/app.test.mjs`. 웹 시작 화면에서 출발해 `game.tick()` 뒤 `host.take()`로 변경분을 받는다.
4. **여러 노선**: 포즈 배열을 주면 한 문맥에서 차례로 열고 오류와 메모리를 적는다.

## 남은 차이

- 앱에는 아직 캔버스 구현이 연결되지 않았다. 명령은 기록되지만 화소를 읽는 곳(`oksu-park.ts`, `street-finish.ts`)은 빈 화소를 받는다. 글자 폭은 어림값이다. Chrome 덤프는 실제 화소와 폭을 쓴다.
- 명령 목록은 임시 캔버스를 다시 그려 여러 번 옮기는 경우를 복원할 수 없다. 지금 웹 소스의 임시 캔버스(`ttukseom.ts`, `seoul-facades.ts`)는 한 번만 그리므로 해당하지 않는다.
