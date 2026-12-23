# 웹에 옮길 때 볼 목록

45회차부터 앱에서 바뀐 것을 한 줄씩 적는다. 형식은 `무엇이 달라졌나 | Rust 파일 | 대응하는 웹 파일`이다.

| 달라진 것 | Rust | 웹 |
|---|---|---|
| 노선, 지형, 위성, 재질, 소리 자료를 `native/assets`로 옮김. 내용은 44회차와 같고 `public/`에는 링크를 남김 | `native/assets` | `public/data`, `public/materials`, `public/art`, `public/licenses`, `public/audio/field.wav` |
| 코드가 읽는 JSON을 앱 쪽으로 옮김. 내용은 44회차와 같음 | `port/data/*.json`, `ui/native/report.json` | `src/seoul/*.json`, `src/train/transfer-doors.json`, `src/report.json` |
