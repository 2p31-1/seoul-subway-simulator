# 터치 조작계의 네이티브 구현

휴대폰·태블릿과 macOS의 작은 창에서 쓰는 주행 조작계다. 설계와 치수의 근거는 [mobile-immersive-ui.md](../mobile-immersive-ui.md)에 있고 이 문서는 Rust 구현과 검증 방법을 다룬다. DOM이나 CSS를 해석하지 않는다. 웹의 `src/touch-hud.css`와 `src/hud.css`에서 이 화면에 적용되는 값을 상수로 옮겼다.

## 구조

`native/metal/src/ui/touch/`는 `canvas`(CoreGraphics·CoreText)만 사용한다.

| 파일 | 내용 | 웹 |
|---|---|---|
| `trip.rs` | 조작계가 운행에서 읽는 값 | `Simulation` |
| `guide.rs`, `reading.rs` | 감속 예고·통과역, 화면의 문구와 숫자 | `drive-guide.ts`, `hud.ts`의 `update` |
| `frame.rs` | 화면 크기·안전 영역에 따른 배치. 그리기 목록과 누를 수 있는 영역을 만든다 | `touch-hud.css` |
| `mod.rs` | 손가락의 주인, 레버, 판, 보조 표시 시간 | `touch-hud.ts` |
| `draw.rs` | 그리기 목록을 직전 목록과 비교해 바뀐 부분만 다시 그린다 | |
| `icons.rs` | `scripts/touch-icons.mjs`가 lucide에서 만든 경로 | `ui.ts` |

앱은 포인터를 `TouchHud::pointer`에 먼저 준다. `false`를 돌려주면 카메라의 몫이다. 운행을 한 걸음 진행한 뒤 `update`를 부르고 `commands`를 순서대로 처리한다. `due`는 입력이 없어도 화면이 바뀌는 다음 시각이다. `spots`는 누를 수 있는 영역과 이름의 목록으로 손쉬운 사용에도 쓴다. `haptic`은 노치에 맞는 진동 종류를 고른다.

적용 조건은 `Screen::small`(폭 900 미만 또는 높이 570 이하)이고 iOS는 항상 적용한다.

## 웹 운행 코드와의 임시 연결

운행이 아직 JavaScript에서 계산되는 동안 `src/ui/touch_link.rs`와 `touch_link.js`가 운행 값을 JSON으로 읽고 명령을 웹 게임의 함수로 전달한다. 웹의 조작계는 숨기고, 네이티브 조작계를 대화상자와 알림 아래에 합성한다. 운행 이식이 끝나면 두 파일을 지운다. `touch/`는 이 파일들을 참조하지 않는다.

```sh
seoul-metal --live --play 동작.txt --size 393x852 --insets 59,0,34,0 --mute   # 휴대폰
seoul-metal --live --play 동작.txt --size 800x520 --mute                      # 작은 창
```

동작 파일에서 `point down|move|up x y`로 조작계를 누른다.

## 검증

```sh
node native/metal/scripts/touch-reference.mjs <기준 폴더> [상태...] [--device 15-p,320-l]
cd native/metal
TOUCH_REFERENCE=<기준 폴더> TOUCH_OUTPUT=<그림 폴더> cargo test --release --locked --target-dir target -- --ignored --nocapture ui::touch
```

- **배치와 그림**: 기기 크기 16개에서 상태 53개를 Chromium으로 저장한다. 같은 운행 값으로 네이티브 화면을 만들어 글자와 그림의 좌표(허용 0.06px), 크게(48단계 넘게) 다른 화소의 비율, 가시 비율을 비교한다. 모의 브라우저는 상자를 CSS 1px 단위로 맞추므로 시험에서만 `Screen::whole_points`를 켠다. 실제 화면은 기기 화소 단위로 맞춘다.
- **레버와 판**: 무작위 손가락 동작 160묶음 3,840개를 웹 `TouchHud`에 주고 명령, 노치, 보조 표시, 열린 판, 상황별 버튼을 기록했다(`touch/gestures.json`). 브라우저 없이 `cargo test`가 같은 동작을 재생해 모두 같은지 본다. 다시 기록할 때는 `touch-reference.mjs --gestures <파일>`을 쓴다.
- **누르는 크기와 겹침**: 열 가지 화면 크기와 왼손 배치에서 레버와 다른 버튼이 겹치지 않고 버튼이 44pt 이상인지 확인한다. 폭 320에서 시점 판의 타일만 40pt다(웹과 같음).

@RESULT@

## 웹과 다른 점

- `ATO 해제` 버튼: 웹에서는 `flex-basis:40%`와 `min-width:0`이 겹쳐 바탕이 글자보다 좁아진다. 네이티브는 글자 양옆 여백 11을 지킨다.
- 테두리 굵기: 1.5·3.5px 테두리는 기기 화소 단위로 내림한다. 2배 화면에서 그대로 1.5·3.5pt다.
- 버튼을 누를 때의 0.97배 축소는 전이 없이 바로 바뀐다. 색 전이(0.16초)도 없다. 손잡이 이동(0.09초)과 비상 버튼이 차는 효과(0.3초)는 웹과 같다.

## 남은 일

- 실제 iPhone·iPad에서 안전 영역, 시스템 제스처와 레버의 간섭, 햇빛 아래 대비를 확인하지 않았다.
- 진동 종류는 `haptic`으로 고르지만 iOS 앱에서 재생하는 연결은 없다.
- 영어 문구, 고대비 배경(`prefers-contrast`)은 옮기지 않았다. 동작 줄이기(`still`)와 VoiceOver용 고정 표시(`steady`)는 값만 있고 시스템 설정과 연결하지 않았다.
