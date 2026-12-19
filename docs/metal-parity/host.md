# 장면 호스트

웹 장면 코드(`RailWorld`)를 앱 안의 JavaScriptCore에서 실행해 [장면 묶음](scn-format.md)을 만드는 부분이다. 웹 소스는 고치지 않는다. 묶을 때 `world.ts`의 `new T.WebGLRenderer(`와 `new T.PMREMGenerator(`만 대역으로 바꾸며, 둘 중 하나라도 소스에서 찾지 못하면 빌드가 실패한다.

## 빌드

JavaScriptCore는 비교할 때만 쓴다. 기본 빌드와 배포본에는 JavaScriptCore 연결도 웹 코드 묶음도 들어가지 않는다. Cargo 기능 `web-oracle`을 켜야 `--live`(웹 게임 전체), 포즈 JSON을 `--native` 없이 그리는 `--scene`, `--legacy` 창의 웹 운행이 생긴다. 이 기능이 없으면 `--legacy`는 자체 운전 규칙으로 돈다.

```sh
cargo build --release --locked --target-dir target --features web-oracle
codesign -f -s - --entitlements jit.entitlements target/release/seoul-metal
```

`--native`와 `.scn` 파일을 그리는 `--scene`은 기본 빌드에도 있다.

## 구성 (`native/metal/`)

| 파일 | 역할 |
|---|---|
| `js/host/dom.js` | 장면 코드가 쓰는 만큼의 브라우저 대역. 파일·시계·압축 해제는 `native` 함수가 맡는다 |
| `js/host/canvas.js` | 2D 캔버스 명령 기록. Chrome에서는 진짜 컨텍스트에도 함께 그린다 |
| `js/host/renderer.js`, `hdr.js` | WebGL 렌더러, PMREM, HDR 로더 대역 |
| `js/host/pack.js` | 변경 감지와 묶음 직렬화 |
| `js/host/index.js` | 포즈 배치와 `host.open / frame / take / snapshot / adopt` |
| `js/host/app.js` | 웹 시작 화면·운행(`js/game`)과 장면을 한 문맥으로 합친 진입점 |
| `js/host/build.mjs` | rolldown으로 파일 하나로 묶음. `build.rs`가 실행 파일에 넣는다(축소 후 2.8 MB) |
| `src/host/jsc.rs`, `canvas.rs` | 시스템 JavaScriptCore 연결. 파일 읽기는 `public/` 안으로 제한한다 |
| `src/host/pose.rs` | 포즈 하나를 JavaScript 없이 이식한 장면으로 그림(`--native`) |
| `src/host/web.rs` | `Scene`(한 스레드에서 직접 사용)과 `Host`(장면 스레드와 명령·이벤트 통로) |
| `scripts/scene-dump.mjs` | 포즈를 `.scn` 파일로 저장 |
| `examples/scene-host.rs` | 창 없이 앱 쪽 결과를 덤프와 비교 |

## 부르는 규칙

- `render()`(또는 `game.tick()`)마다 `host.take()`를 한 번 부른다. 강 반사와 CCTV는 시간과 거리로 갱신을 거르므로, 여러 프레임을 한 묶음으로 합치면 반사 카메라와 물체 행렬의 시점이 어긋난다.
- 노선이나 포즈를 새로 열면 첫 묶음이 `full:true`다. 받는 쪽은 이전 레코드를 모두 버린다. 받는 쪽만 다시 시작할 때는 `host.resync()`를 부른다. 역 반사 프로브까지 다시 찍는다. `host.snapshot()`은 시험용이고 프로브 패스가 없다.
- 묶음의 배열 포인터는 다음 JavaScriptCore 호출까지만 유효하다. `Engine::eval_bytes`는 복사해 돌려준다.

## 메모리

- 묶음 기록기는 형상·재질·텍스처에 `dispose` 듣개를 단다. 모듈이 쥔 형상은 장면보다 오래 살기 때문에, 기록을 지울 때 듣개도 떼고 장면이 끝나면 `Packer.release()`로 참조를 모두 끊는다. 그러지 않으면 노선을 바꿀 때마다 지난 장면이 통째로 남는다.
- 새 장면의 첫 묶음을 넘긴 직후 한 번 수거한다(`native.garbage`). 장면 스레드에서는 `JSGarbageCollect`만으로 늦게 듣거나 일부만 들어서, 같은 스레드의 실행 고리를 0.3초 돌린다. 그동안 장면 갱신이 한 번 멈춘다.

## 이식한 장면과 비교하기

`--native`를 더하면 같은 포즈를 JavaScript 없이 그린다. `src/host/pose.rs`가 `departure`로 노선을 만들고 이식한 `Simulation`과 `RailWorld`를 웹과 같은 순서로 배치한 뒤 `Renderer::frame`을 부른다. 묶음(`.scn`)은 만들지 않는다.

```sh
seoul-metal --headless --mute --scene 포즈.json --capture 웹.png                # JavaScriptCore가 만든 장면
seoul-metal --headless --mute --scene 포즈.json --native --capture 이식.png     # 이식한 장면
node scripts/parity/run.mjs --run 이름 --scene native cab-k3-oksu               # Chrome 화면과 비교
```

포즈 JSON은 `scripts/parity/poses.json`의 항목 하나이며 `date`를 적어야 실행마다 같은 시각이 된다. 두 화면은 같은 렌더러를 쓰므로 차이는 모두 장면 코드의 것이다. `--frames N`을 주면 N-1번 1/60초씩 달린 뒤의 화면을 저장하고 걸린 시간을 적는다.

- 웹은 출발역에서 한 번 그린 뒤 열차를 옮긴다. 자동차처럼 앞선 상태가 남는 것이 같아지려면 이식 쪽도 같은 순서로 불러야 한다.
- 운전실 화면 네 칸은 한 프레임에 한 칸씩 그린다. 캡처는 네 번 그린 뒤에 저장한다.

## JIT

`com.apple.security.cs.allow-jit` 권한이 없으면 JavaScriptCore는 오류 없이 인터프리터로 돈다. 시작할 때 이 권한이 실제로 있는지 확인하고 없으면 경고한다. 반복문 시간을 재는 방법은 기계가 바쁠 때 잘못 경고해서 쓰지 않는다.

```sh
cargo build --release --locked --target-dir target --features web-oracle --example scene-host
codesign -f -s - --entitlements jit.entitlements target/release/examples/scene-host
target/release/examples/scene-host pose.json dump.scn --frames 240
```

## 확인 방법

1. **앱과 덤프 비교**: draw·지오메트리·인스턴스·재질·텍스처 수와 정점·인덱스 바이트가 같아야 한다. 인스턴스 행렬, 색, draw 행렬은 1e-9 이하이거나 f32 끝자리 하나(1 ulp) 이내여야 한다. 바이트로 비교하지 않는 이유는 V8과 JavaScriptCore의 `sin`·`cos` 마지막 비트가 다르기 때문이다. 같은 포즈를 Node에서 두 번 만들면 바이트까지 같다.
2. **변경분 누적**: `node --test js/host/replay.test.mjs`. 240걸음 달리며 시점과 날씨를 바꾸고, 받은 변경분을 누적한 상태가 `host.snapshot()`의 전체 묶음과 같은지 본다.
3. **운행과 장면**: `node --test js/host/app.test.mjs`. 웹 시작 화면에서 출발해 `game.tick()` 뒤 `host.take()`로 변경분을 받는다.
4. **여러 노선**: 포즈 배열을 주면 한 문맥에서 차례로 열고 오류와 메모리를 적는다.

## 남은 차이

- 화소를 읽는 곳(`oksu-park.ts`, `street-finish.ts`)과 글자 폭은 앱의 캔버스(`src/host/canvas.rs`)가 계산한다. Node 덤프에는 이것이 없어 빈 화소와 어림한 폭을 쓴다. Chrome 덤프는 실제 화소와 폭을 쓴다.
- 명령 목록은 임시 캔버스를 다시 그려 여러 번 옮기는 경우를 복원할 수 없다. 지금 웹 소스의 임시 캔버스(`ttukseom.ts`, `seoul-facades.ts`)는 한 번만 그리므로 해당하지 않는다.
