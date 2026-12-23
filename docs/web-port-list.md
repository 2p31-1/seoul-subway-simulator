# 웹에 옮길 때 볼 목록

45회차부터 앱에서 바뀐 것을 한 줄씩 적는다. 형식은 `무엇이 달라졌나 | Rust 파일 | 대응하는 웹 파일`이다.

| 달라진 것 | Rust | 웹 |
|---|---|---|
| 포장으로 칠하던 풀밭·학교 언덕·비탈을 위성 영상의 초록과 기울기로 가려 풀로 칠함 | `render/web/shaders/look.rs`의 `ground` | `src/scene/fields.ts` |
| 재질마다 광택을 두고 화면에서 찾은 반사를 바닥·타일·안전문 유리에 더함 | `port/polish.rs`, `render/web/gloss.rs`, `shaders/gloss.wgsl`, `shaders/look.rs`의 `chunks` | `src/scene/post.ts`, 재질은 `src/scene/materials.ts` |
| 안전문 유리를 따로 된 재질로 나눔 | `port/scene/materials.rs`, `port/scene/open_station.rs` | `src/scene/materials.ts`, `src/scene/openStation.ts` |
| 한양대역 승강장을 실내 조명으로 비추고 창을 낮빛으로 채움 | `port/scene/world/lighting.rs`, `port/scene/world.rs` | `src/scene/world.ts` |
| 한양대역의 벽돌, 등 배치, 환기구, 철제 의자, 역명판 글자 | `port/scene/stations/line2_campus.rs`, `line2_finish.rs`, `line2_signs.rs` | `src/scene/stations/line2-campus.ts`, `line2-finish.ts`, `line2-signs.ts` |
| 점광원이 가까운 면을 하얗게 태우지 않게 감쇠 상한을 둠 | `render/web/shaders/look.rs`의 `chunks` | three.js `lights_pars_begin` |
| 지상역 대합실 안에서 햇빛을 끄고 실내 등으로 비춤 | `port/scene/world/lighting.rs`의 `in_hall`, `port/scene/concourse.rs`의 `Hall::around` | `src/scene/world.ts`, `src/scene/concourse.ts` |
| 붉은 벽돌집 벽과 보도블록을 실제 크기의 줄눈과 장마다 다른 색으로 그림 | `render/web/shaders/look.rs`의 `bricks`, `pavers` | `src/scene/seoul-facades.ts`, `src/scene/street-finish.ts` |
| 이어 붙인 지붕과 벽도 햇빛에 그림자를 던짐 | `render/web/scene.rs`의 `shadow_items` | `src/scene/world.ts` |
| 해의 그림자가 덮는 범위를 시점 거리에 맞춰 넓히고 가장자리를 흐림 | `render/web/frame.rs`의 `widen`, `shaders/look.rs`의 `chunks` | `src/scene/world.ts` |
| 한양대역 지붕 판의 난간·이음·때 | `port/scene/hanyang_seoul.rs`의 `hanyang_roof` | `src/scene/hanyang-seoul.ts` |
| 옥수·원당·한양대 점자블록을 탁한 황토색으로 | `port/scene/station.rs`의 `warm` | `src/scene/station.ts` |
