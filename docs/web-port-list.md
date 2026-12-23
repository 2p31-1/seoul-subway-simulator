# 웹판으로 옮길 변경

앱에서 먼저 바뀌고 웹판에는 아직 없는 것이다. 한 줄에 하나씩, 빌드 순서대로 적는다.

| 빌드 | 달라진 것 | 앱의 파일 | 웹판의 파일 |
|---|---|---|---|
| 45 | 차 안에 66·112 Hz 차체 공진을 더하고, 정차 중 험을 50 Hz 배음에서 60 Hz 전원과 송풍기의 배음으로 바꿈. 0.8을 넘는 출력은 자르지 않고 눌러 줌(`audio/engine.rs`의 `bend`)([근거](seoul-audio.md#차체의-저음과-보조-전원의-험)) | `native/metal/src/audio/rail/body.rs`, `audio/rail.rs` | `public/audio/rail.js`(`RailMixer`의 `traction`) |
| 45 | 노선, 지형, 위성, 재질, 소리 자료를 `native/assets`로 옮김. 내용은 44회차와 같고 `public/`에는 링크를 남김 | `native/assets` | `public/data`, `public/materials`, `public/art`, `public/licenses`, `public/audio/field.wav` |
| 45 | 코드가 읽는 JSON을 앱 쪽으로 옮김. 내용은 44회차와 같음 | `native/metal/src/port/data/*.json`, `native/metal/src/ui/native/report.json` | `src/seoul/*.json`, `src/train/transfer-doors.json`, `src/report.json` |
| 45 | 금천구청~광명 선로를 절대좌표 지도 하나로 옮기고, 광명셔틀이 서는 10량 승강장을 역의 실제 길이로 놓음. 4량 정차 위치([설명](rail-map.md)) | `native/metal/src/port/seoul/rail_map.rs`, `scene/mapped_roads.rs` | `feature/web`에 이미 있음(`src/seoul/rail-map.ts`, `src/scene/mapped-roads.ts`) |
