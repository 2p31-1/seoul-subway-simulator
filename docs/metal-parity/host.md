# 장면 호스트

웹 장면 코드(`RailWorld`)를 앱 안의 JavaScriptCore에서 실행해 [장면 묶음](scn-format.md)을 만드는 부분이다. 웹 소스는 고치지 않는다. 묶을 때 `world.ts`의 `new T.WebGLRenderer(`와 `new T.PMREMGenerator(`만 대역으로 바꾸며, 둘 중 하나라도 소스에서 찾지 못하면 빌드가 실패한다.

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
| `src/host/jsc.rs` | 시스템 JavaScriptCore 연결. 파일 읽기는 `public/` 안으로 제한한다 |
| `src/host/mod.rs` | `Scene`(한 스레드에서 직접 사용)과 `Host`(장면 스레드와 명령·이벤트 통로) |
| `scripts/scene-dump.mjs` | 포즈를 `.scn` 파일로 저장 |
| `examples/scene-host.rs` | 창 없이 앱 쪽 결과를 덤프와 비교 |

## 부르는 규칙

- `render()`(또는 `game.tick()`)마다 `host.take()`를 한 번 부른다. 강 반사와 CCTV는 시간과 거리로 갱신을 거르므로, 여러 프레임을 한 묶음으로 합치면 반사 카메라와 물체 행렬의 시점이 어긋난다.
- 노선이나 포즈를 새로 열면 첫 묶음이 `full:true`다. 받는 쪽은 이전 레코드를 모두 버린다. 받는 쪽만 다시 시작할 때는 `host.resync()`를 부른다. 역 반사 프로브까지 다시 찍는다. `host.snapshot()`은 시험용이고 프로브 패스가 없다.
- 묶음의 배열 포인터는 다음 JavaScriptCore 호출까지만 유효하다. `Engine::eval_bytes`는 복사해 돌려준다.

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
