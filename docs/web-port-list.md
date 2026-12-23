# 웹판으로 옮길 변경

앱에서 먼저 바뀌고 웹판에는 아직 없는 것이다. 한 줄에 하나씩, 빌드 순서대로 적는다.

| 빌드 | 달라진 것 | 앱의 파일 | 웹판의 파일 |
|---|---|---|---|
| 45 | 차 안에 66·112 Hz 차체 공진을 더하고, 정차 중 험을 50 Hz 배음에서 60 Hz 전원과 송풍기의 배음으로 바꿈. 0.8을 넘는 출력은 자르지 않고 눌러 줌(`audio/engine.rs`의 `bend`)([근거](seoul-audio.md#차체의-저음과-보조-전원의-험)) | `native/metal/src/audio/rail/body.rs`, `audio/rail.rs` | `public/audio/rail.js`(`RailMixer`의 `traction`) |
| 45 | 문제 신고의 공개 안내를 단추 아래에서 단추 안으로 옮기고, 안내가 가린 채 누르면 먼저 다 보이게 올림 | `ui/native/sheet/settings.rs`, `ui/native/interface/mod.rs`의 `covered` | `src/seoul/main.ts`, `src/seoul/style.css`의 `#report` |
| 45 | FPS 표시(F3)에는 fps만 두고, 앱 버전·노선·위치와 성능 수치는 따로 켜는 디버그 모드(Shift+F3, 설정의 '개발자' 칸)에 적음 | `ui/native/sheet/settings.rs`, `ui/native/desk/mod.rs`의 `debug`, `play/lib.rs`, `port/game.rs`, `sim/native.rs` | `src/ui.ts`의 `Preferences`, `src/game.ts`의 F3, `src/hud.ts`, `src/seoul/main.ts` |
| 45 | 휴대폰 화면에서 디버그 모드의 수치를 시계·FPS 줄 아래, 분기 단추가 있으면 그 아래에 놓음 | `ui/touch/frame.rs`의 `debug`, `upper` | `src/touch-hud.ts`, `src/touch-hud.css` |
| 45 | 금천구청~광명 선로를 절대좌표 지도 하나로 옮기고, 광명셔틀이 서는 10량 승강장을 역의 실제 길이로 놓음. 4량 정차 위치([설명](rail-map.md)) | `native/metal/src/port/seoul/rail_map.rs`, `scene/mapped_roads.rs` | `feature/web`에 이미 있음(`src/seoul/rail-map.ts`, `src/scene/mapped-roads.ts`) |
| 46 | 설정의 FPS 표시 옆 빈칸과 아래 줄에 붙은 것을 없애고 스위치를 한 표에 모음. '완료'를 모든 화면 크기에서 설정 바닥에 고정함 | `ui/native/sheet/settings.rs`, `ui/native/interface/mod.rs`의 `bring` | `src/seoul/main.ts`와 `style.css`의 설정 |
