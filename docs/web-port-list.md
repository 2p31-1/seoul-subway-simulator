# 웹에 옮길 때 볼 목록

45회차부터 앱에서 바뀐 것을 한 줄씩 적는다. 형식은 `무엇이 달라졌나 | Rust 파일 | 대응하는 웹 파일`이다.

| 달라진 것 | Rust | 웹 |
|---|---|---|
| 문제 신고의 공개 안내를 단추 아래에서 단추 안으로 옮기고, 안내가 가린 채 누르면 먼저 다 보이게 올림 | `ui/native/sheet/settings.rs`, `ui/native/interface/mod.rs`의 `covered` | `src/seoul/main.ts`, `src/seoul/style.css`의 `#report` |
| FPS 표시(F3)에는 fps만 두고, 앱 버전·노선·위치와 성능 수치는 따로 켜는 디버그 모드(Shift+F3, 설정의 '개발자' 칸)에 적음 | `ui/native/sheet/settings.rs`, `ui/native/desk/mod.rs`의 `debug`, `play/lib.rs`, `port/game.rs`, `sim/native.rs` | `src/ui.ts`의 `Preferences`, `src/game.ts`의 F3, `src/hud.ts`, `src/seoul/main.ts` |
| 휴대폰 화면에서 디버그 모드의 수치를 시계·FPS 줄 아래, 분기 단추가 있으면 그 아래에 놓음 | `ui/touch/frame.rs`의 `debug`, `upper` | `src/touch-hud.ts`, `src/touch-hud.css` |
