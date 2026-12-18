# Rust 이식

웹 장면 코드를 Rust로 옮겨 앱에서 JavaScript 실행을 없애는 작업의 기준이다. 지금의 JavaScriptCore 장면([host.md](host.md))은 이식이 끝날 때까지의 임시 경로이자 정답이다.

## 원칙

1. **기계적 이식.** 웹 함수와 같은 이름(snake_case), 같은 인자 순서, 같은 연산 순서, 같은 난수 순서, 같은 좌표 부호로 옮긴다. 식을 정리하거나 근사하지 않는다. `a*b*c`와 `a*(b*c)`는 다른 값이다.
2. **f64로 계산하고 저장할 때만 f32로 바꾼다.** `mul_add`를 쓰지 않는다.
3. **`Math.*`는 `js::*`만 쓴다.** `f64::sin`, `powf`, `hypot`, `round`, `min`, `max`는 JavaScript와 값이 다르다. `+ - * / %`, `sqrt`, `abs`, `floor`, `ceil`은 같다.
4. **모듈마다 대조 시험을 둔다.** 같은 입력으로 웹 모듈과 Rust 이식을 실행해 정점, 행렬, 재질, 캔버스 명령의 비트를 비교한다.
5. 웹 소스는 고치지 않는다.

### Math의 기준은 Chrome이다

Node 26과 Chrome 158은 V8 버전이 달라 `Math.*`의 끝자리가 다르다. 20만 표본에서 `sin` 3.3%, `atan2` 17%, `exp` 7.9%가 달랐고 `pow`와 `hypot`은 같았다. Node는 fdlibm, Chrome은 LLVM libc를 쓴다. 웹 화면은 Chrome이 그리므로 Chrome의 값을 따른다. `seoul-math` 크레이트가 이 함수들을 제공하고, 오라클은 Node의 `Math.*`를 같은 크레이트의 WebAssembly로 바꿔 실행한다. 검증은 `scripts/port/math-truth.mjs`로 Chrome의 값을 기록해 비교한다.

## 구조

`native/metal/src/port/`는 독립 크레이트 `seoul-port`다. wgpu와 앱의 빌드 스크립트를 쓰지 않아 따로 빌드하고 시험한다. 앱 크레이트가 이 크레이트를 쓰며 반대 방향의 의존은 없다. 그래서 장면이 읽는 `src/course.ts`, `src/lines.ts`, `src/simulation.ts`, `src/seoul/*`도 여기에 둔다.

| 웹 | Rust |
|---|---|
| `src/scene/koreanSigns.ts` | `port/scene/korean_signs.rs` |
| `src/train/cab.ts` | `port/train/cab.rs` |
| `src/seoul/cover.ts` | `port/seoul/cover.rs` |
| `src/course.ts` | `port/course.rs` |
| three.js | `port/three/` |

모든 모듈의 파일과 `mod` 선언은 이미 있다. 담당자는 자기 파일의 내용만 바꾼다. 남의 파일에 있는 함수가 필요하면 그 담당자의 브랜치를 병합한다. 다른 모듈이 부르는 함수는 본문이 `todo!()`여도 서명을 먼저 커밋한다.

## 쓰는 법

```rust
use crate::{course::Course, js, lines::{clamp, mix, smoothstep}, scene::geometry::*, scene::materials::*, three::*};
```

- **값과 핸들.** `Vector3`, `Matrix4`, `Quaternion`, `Euler`, `Color`, `Box3`, `Sphere`는 `Copy` 값이다. 메서드는 자신을 바꾸고 `&mut Self`를 돌려주므로 `*v.clone().add(b)`로 이어 쓴다. 인자는 값으로 넘긴다. `BufferGeometry`, `BufferAttribute`, `Material`, `Texture`, `Canvas`, `Object3D`, `Batch`, `Surfaces`는 공유 핸들이다. Rust의 `clone()`은 같은 물건을 가리키고 JavaScript의 `.clone()`은 `dup()`이다.
- **도형.** 뒤쪽 인자를 생략할 수 있게 배열로 받는다. `CylinderGeometry(&[0.5, 0.5, 1., 10.])`. `translate`, `rotate_x` 등은 핸들을 돌려준다.
- **Batch.** 모든 메서드가 `&self`다. 콜백이 도는 동안 아무것도 빌리지 않으므로 콜백에서 같은 Batch를 다시 불러도 된다. 색은 `0xffffff`, `"#fff"`, `Color`를 받는다. 기본색은 `WHITE`, 단면 점은 `P(x, y)`와 `P3(x, y, 밝기)`다.

```rust
Batch::new(&Rc<Course>, &Surfaces, name)      b.course  b.kit  b.group  b.memo
b.frame(d)  b.coord(d, x, y)
b.box_(key, d, x, y, w, h, l, color)          b.box_r(…, color, ry, rx, rz)
b.block(key, x, y, z, w, h, l, color, yaw)    b.pole(key, d, x, y, r, h, color)
b.face(key, d, x, y, w, h, yaw, color, rx)    b.add(&shape, key, &matrix, color)
b.place(&shape, key, d, x, y, w, h, l, color) b.place_r(…, color, ry, rx, rz)
b.rod(key, a, b, r, color, width)             b.pipe(key, start, end, x, y, r, color)
b.quad(key, a, b, c, d, color, tile)
b.sweep(key, a, b, &[P(..)], color, tile, step)             // 웹 기본값 1, 3.2
b.sweep_with(…, tile, step, Sweep { shift: Some(&|d| ..), lum, banked, stretch, uv_origin, height, ..Default::default() })
b.finish()  b.slide(distance)  b.own_sign(key)  b.dispose()
```

- `box`를 재정의하는 하위 클래스는 `b.on_box`에 함수를 넣고 `b.base_box(&call)`로 원래 동작을 부른다.
- **`WeakMap<Course, …>` 캐시**는 `course.memo.get(|| MyCache(..))`다. 캐시마다 자기 타입을 만든다. `Surfaces`, `Batch`에도 `memo`가 있다. 전역 id나 thread_local 맵을 만들지 않는다.
- **모듈 상단의 상수 도형**은 `thread_local!(static UNITS: Rc<Units> = …)`로 둔다. 예는 `scene/geometry.rs`.
- **삽입 순서를 지키는 `Map`과 `Set`**은 `js::Map`, `js::Set`이다. 수를 키로 쓸 때는 `js::Num`으로 감싼다.
- **재질.** `MeshStandardMaterial(|m| { m.color = color(0x8899aa); m.roughness = 0.6; })`. 읽기와 쓰기는 `material.get(|m| m.opacity)`, `material.edit(|m| m.opacity = 0.5)`. `onBeforeCompile`은 `material.on_before_compile(|shader| …)`이며 `shader.vertex_shader`와 `fragment_shader`에 웹과 같은 문자열 치환을 한다. `customProgramCacheKey`는 `material.set_program_key("이름")`이다.
- **재질 모음.** `kit.has(key)`, `kit.set(key, material)`, `kit.sign(key, texture, 0.92)`, `kit.material(key)`, `kit.vertex_material(key)`(웹의 `material(key,true)`), `kit.keep(texture)`.
- **캔버스.** `canvas_map(w, h, |c, w, h| { c.set_fill_style("#fff"); c.fill_rect(0., 0., w, h); })`. 명령을 [장면 묶음](scn-format.md)의 캔버스 명령과 같은 순서로 기록한다. 오라클과 앱 모두 `document`가 있는 쪽으로 실행한다.
- **운행 상태.** `simulation.rs`가 채워질 때까지 필요한 값만 담은 입력 구조체를 받는다.

## 담당

| 작업 | 파일 |
|---|---|
| 기반 | `js.rs`, `math/`, `memo.rs`, `record.rs`, `oracle.rs`, `three/`(canvas 제외), `course.rs`, `lines.rs`, `scene/{geometry,materials}.rs`, `seoul/{rail_curves,track_spacing}.rs`, `scripts/port/`, `mod.rs`, `lib.rs` |
| 캔버스 | `three/canvas.rs`, 캔버스를 그리는 함수 중 다른 담당이 없는 것 |
| 선로 a | way, ballast, rail_ground, turnout, verge, guideway, sidetrack_support, buffer_stop, buffer_stop_model |
| 선로 b | catenary, rigid_ocs, powerlines, post, clearance |
| 선로 c | 터널 전부, bridges, han_crossings, dongho_truss, far_bridges, yongsan_flyover, yongsan_tracks, `seoul/yongsan_profile.rs` |
| 선로 d | wayside, wayside_plan, wayside_boards, signal_traffic, train_contact, derailment, `seoul/{changeover,service}.rs` |
| 역 공통 | station, open_station, platform_*, stop_guide, board, terminal_markers |
| 역 표지 | signs, korean_signs, station_plaques, nine_signs, nine_station, sign_readings, `identity.rs`, `i18n.rs`, `seoul/{stock,ko}.rs` |
| 역 동부 | oksu_*, jayang, ttukseom, seongsu, hanyang_*, konkuk, cheongdam, dobong, `seoul/seongsu.rs` |
| 역 서부 | yongsan 역, noryangjin_*, guro_*, guil, sindorim, yeongdeungpo, oryu_yard, gaehwa, magok, gayang, gwangmyeong |
| 역 광역 | gyeongwon_*, gyeonggang, gyeongin_*, gyeongui, jungang, airport_stations, incheon_terminal, gimpo_transfer, arex_west, yeongjong, namwirye, intercity |
| 승객 | passengers, boarding, street_walkers |
| 건물 | seoul_facades, cityscape, infill, building_clearance, seoul_landmarks, seoul_icons, distant_city, concrete_weathering |
| 도로 | road_*(`Row`, `Roads`는 road_grade), seoul_roads, street_finish |
| 도시 기타 | riverbus, riverbus_route, bus_*, shop*, storefronts, korean_stalls, korean_cafes 등 나머지 도시 모듈 |
| 지형 | han, rivers, riverside, seoul_land(다른 모듈이 받는 `Land` 트레이트 포함), far_land, far_corridor, `seoul/{cover,city}.rs` |
| 식생 | woodland, farmland, fields |
| 월드 | world, adaptive, exterior, weather, flight, glide, `seoul/environment.rs` |
| 차체 | fleet(`TrainSpec` 형은 기반이 둠), line5, crew_window, coatings, printing, shell, nose, korail, woojin, arex, agt, automated, equipment, intercity, conventional, emu_ktx, photo, index |
| 객실·운전실 | `train/geometry.rs`(CoachMesh), cab, interior, seoul_saloon, saloon_*, handle_layout, metro_*, airport_*, lcd류, carriage_*, cctv, fittings, passenger_art, seated_load, cushion_data, gtx_interior, light_rail_interior, korail_seats, line2_controls, passenger_transfer |
| 운행 | `simulation.rs`와 위에 없는 `seoul/*` |
