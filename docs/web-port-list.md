# 웹에 옮길 때 볼 목록

45회차부터 앱에서 바뀐 것을 한 줄씩 적는다. 형식은 `무엇이 달라졌나 | Rust 파일 | 대응하는 웹 파일`이다.

| 달라진 것 | Rust | 웹 |
|---|---|---|
| 대합실마다 사진에서 읽은 가게·기계·기둥 광고를 두고, 개찰구 수와 대합실 길이를 역에 맞춤 | `port/scene/stations/hall_stands.rs`, `hall_plans.json`, `port/scene/concourse.rs`의 `plan_hall`, `build_hall` | `src/scene/concourse.ts` |
| 1~8호선 대합실 바닥에 비친 등을 사진처럼 흐리게 함 | `port/scene/concourse.rs`의 `hall_shine` | `src/scene/concourse.ts` |
