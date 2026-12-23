# 웹에 옮길 때 볼 목록

45회차부터 앱에서 바뀐 것을 한 줄씩 적는다. 형식은 `무엇이 달라졌나 | Rust 파일 | 대응하는 웹 파일`이다.

| 달라진 것 | Rust | 웹 |
|---|---|---|
| 문제 신고의 공개 안내를 단추 아래에서 단추 안으로 옮기고, 안내가 가린 채 누르면 먼저 다 보이게 올림 | `ui/native/sheet/settings.rs`, `ui/native/interface/mod.rs`의 `covered` | `src/seoul/main.ts`, `src/seoul/style.css`의 `#report` |
