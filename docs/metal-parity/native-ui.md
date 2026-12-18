# 화면 UI와 캔버스

시작 화면, 주행 HUD, 메뉴는 웹판의 HTML 문자열과 스타일시트를 앱 안에서 그대로 해석해 그린다. 좌표와 색을 Rust에 옮겨 적지 않으므로 `src/hud.ts`, `src/hud.css` 같은 웹 파일이 바뀌면 다음 빌드에 함께 반영된다.

## 구조

| 단계 | 파일(`native/metal/`) | 내용 |
|---|---|---|
| 문서 | `js/ui/dom.js`, `src/ui/dom.rs`, `src/ui/script.rs` | 노드는 Rust에 있고 JavaScript에는 번호를 감싼 객체만 있다. HTML 조각 해석, 속성, 폼 값 |
| 스타일 | `src/ui/css.rs`, `src/ui/style.rs` | 선택자(`:has`, `:is`, `:not`, `:lang`, 중첩 규칙), 미디어·컨테이너 질의, `var()`, `calc()`, `clamp()` |
| 배치 | `src/ui/layout.rs`, `src/ui/inline.rs` | flex·grid·블록은 taffy, 글줄과 인라인 요소는 직접 계산. `anchor()`와 sticky 포함 |
| 그리기 | `src/ui/paint.rs`, `src/ui/svg.rs` | 그리기 목록을 직전 목록과 비교해 바뀐 사각형만 다시 그린다 |
| 합성 | `src/ui/pass.rs`, `src/ui/glass.wgsl` | 장면을 흐린 유리 패널과 UI 비트맵을 sRGB 값으로 합성 |
| 입력 | `js/ui/input.js` | 적중 판정, 포인터·휠, 글자 입력과 조합 중 글자, 선택 목록 |

`Page::update()`는 필요한 만큼만 다시 계산한다. 글자만 바뀌면 배치부터, 클래스나 구조가 바뀌면 스타일부터 다시 한다.

## 캔버스

`src/canvas/`는 `CanvasRenderingContext2D`를 CoreGraphics와 CoreText로 구현한다.

- `js/canvas/context.js`가 호출을 숫자 배열에 모아 한 번에 넘기고 `context.rs`가 실행한다. 명령 번호는 두 파일이 공유한다.
- 장면 묶음(`.scn`)의 캔버스 명령은 `replay.rs`가 같은 실행기로 그린다. 렌더러는 `Replay::run(ops, pictures)` 뒤에 `context.surface.pixels()`(승산 알파) 또는 `context.read()`(비승산 알파)를 읽는다.
- 지원하지 않는 명령과 속성은 조용히 넘기지 않고 오류로 돌려준다. `filter`, `letterSpacing`, 원뿔형 그라디언트가 여기에 해당한다.

## 글꼴

- `Inter Variable`과 `Barlow Condensed`는 웹과 같은 woff2 파일을 실행 파일에 넣고 CoreText로 읽는다. `unicode-range` 밖의 글자는 다음 글꼴로 넘긴다.
- `Korail`과 `Seoul`은 웹의 `@font-face`처럼 설치된 글꼴만 찾는다. 없으면 목록의 다음 글꼴로 그린다.
- `Apple SD Gothic Neo`의 굵기는 Chromium과 같은 순서로 고른다. 400~500은 500까지 올림, 500 초과는 다음으로 굵은 면이다.
- `sans-serif`는 Helvetica이고 한글은 시스템 대체 글꼴이다. Helvetica·Times·Courier의 줄 높이는 Blink처럼 15% 늘린다.
- 글자 폭은 Chromium의 `measureText()`와 0.05 px 안에서 같다(`canvas::font::tests`).

## 웹과 비교하기

같은 UI 코드를 Chromium과 앱에서 실행해 요소 상자와 화면을 비교한다. 3D 장면이 필요 없어 빠르다.

```sh
node native/metal/scripts/ui-reference.mjs <출력 폴더> [상태...] [--size 1440x810,1024x700] [--scale 2] [--touch]
```

상태 이름은 `native/metal/js/ui/states.js`에 있다. 상태마다 `<이름>.json`(모든 요소와 글줄의 좌표)과 `<이름>.png`가 생긴다.
