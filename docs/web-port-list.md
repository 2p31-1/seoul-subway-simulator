# 웹판으로 옮길 변경

앱에서 먼저 바뀌고 웹판에는 아직 없는 것이다. 한 줄에 하나씩, 빌드 순서대로 적는다.

| 빌드 | 달라진 것 | 앱의 파일 | 웹판의 파일 |
|---|---|---|---|
| 45 | 차 안에 66·112 Hz 차체 공진을 더하고, 정차 중 험을 50 Hz 배음에서 60 Hz 전원과 송풍기의 배음으로 바꿈. 0.8을 넘는 출력은 자르지 않고 눌러 줌(`audio/engine.rs`의 `bend`)([근거](seoul-audio.md#차체의-저음과-보조-전원의-험)) | `native/metal/src/audio/rail/body.rs`, `audio/rail.rs` | `public/audio/rail.js`(`RailMixer`의 `traction`) |
| 45 | 노선, 지형, 위성, 재질, 소리 자료를 `native/assets`로 옮김. 내용은 44회차와 같고 `public/`에는 링크를 남김 | `native/assets` | `public/data`, `public/materials`, `public/art`, `public/licenses`, `public/audio/field.wav` |
| 45 | 코드가 읽는 JSON을 앱 쪽으로 옮김. 내용은 44회차와 같음 | `native/metal/src/port/data/*.json`, `native/metal/src/ui/native/report.json` | `src/seoul/*.json`, `src/train/transfer-doors.json`, `src/report.json` |
| 45 | 금천구청~광명 선로를 절대좌표 지도 하나로 옮기고, 광명셔틀이 서는 10량 승강장을 역의 실제 길이로 놓음. 4량 정차 위치([설명](rail-map.md)) | `native/metal/src/port/seoul/rail_map.rs`, `scene/mapped_roads.rs` | `feature/web`에 이미 있음(`src/seoul/rail-map.ts`, `src/scene/mapped-roads.ts`) |
| 46 | 큰 다리에서 차체의 저음을 키우고, 빗소리와 발소리, 거리·바람·대합실의 소리를 더함([근거](seoul-audio.md#큰-다리-비-걸어-다니는-곳)) | `native/metal/src/port/around.rs`, `native/metal/src/audio/rail/around.rs` | `src/audio.ts`(보낼 값), `public/audio/rail.js`(새 소리) |
| 45 | 문제 신고의 공개 안내를 단추 아래에서 단추 안으로 옮기고, 안내가 가린 채 누르면 먼저 다 보이게 올림 | `ui/native/sheet/settings.rs`, `ui/native/interface/mod.rs`의 `covered` | `src/seoul/main.ts`, `src/seoul/style.css`의 `#report` |
| 45 | FPS 표시(F3)에는 fps만 두고, 앱 버전·노선·위치와 성능 수치는 따로 켜는 디버그 모드(Shift+F3, 설정의 '개발자' 칸)에 적음 | `ui/native/sheet/settings.rs`, `ui/native/desk/mod.rs`의 `debug`, `play/lib.rs`, `port/game.rs`, `sim/native.rs` | `src/ui.ts`의 `Preferences`, `src/game.ts`의 F3, `src/hud.ts`, `src/seoul/main.ts` |
| 45 | 휴대폰 화면에서 디버그 모드의 수치를 시계·FPS 줄 아래, 분기 단추가 있으면 그 아래에 놓음 | `ui/touch/frame.rs`의 `debug`, `upper` | `src/touch-hud.ts`, `src/touch-hud.css` |
| 45 | 포장으로 칠하던 풀밭·학교 언덕·비탈을 위성 영상의 초록과 기울기로 가려 풀로 칠함 | `render/web/shaders/look.rs`의 `ground` | `src/scene/fields.ts` |
| 45 | 재질마다 광택을 두고 화면에서 찾은 반사를 바닥·타일·안전문 유리에 더함 | `port/polish.rs`, `render/web/gloss.rs`, `shaders/gloss.wgsl`, `shaders/look.rs`의 `chunks` | `src/scene/post.ts`, 재질은 `src/scene/materials.ts` |
| 45 | 안전문 유리를 따로 된 재질로 나눔 | `port/scene/materials.rs`, `port/scene/open_station.rs` | `src/scene/materials.ts`, `src/scene/openStation.ts` |
| 45 | 한양대역 승강장을 실내 조명으로 비추고 창을 낮빛으로 채움 | `port/scene/world/lighting.rs`, `port/scene/world.rs` | `src/scene/world.ts` |
| 45 | 한양대역의 벽돌, 등 배치, 환기구, 철제 의자, 역명판 글자 | `port/scene/stations/line2_campus.rs`, `line2_finish.rs`, `line2_signs.rs` | `src/scene/stations/line2-campus.ts`, `line2-finish.ts`, `line2-signs.ts` |
| 45 | 점광원이 가까운 면을 하얗게 태우지 않게 감쇠 상한을 둠 | `render/web/shaders/look.rs`의 `chunks` | three.js `lights_pars_begin` |
| 45 | 지상역 대합실 안에서 햇빛을 끄고 실내 등으로 비춤 | `port/scene/world/lighting.rs`의 `in_hall`, `port/scene/concourse.rs`의 `within_hall` | `src/scene/world.ts`, `src/scene/concourse.ts` |
| 45 | 붉은 벽돌집 벽과 보도블록을 실제 크기의 줄눈과 장마다 다른 색으로 그림 | `render/web/shaders/look.rs`의 `bricks`, `pavers` | `src/scene/seoul-facades.ts`, `src/scene/street-finish.ts` |
| 45 | 이어 붙인 지붕과 벽도 햇빛에 그림자를 던짐 | `render/web/scene.rs`의 `shadow_items` | `src/scene/world.ts` |
| 45 | 해의 그림자가 덮는 범위를 시점 거리에 맞춰 넓히고 가장자리를 흐림 | `render/web/frame.rs`의 `widen`, `shaders/look.rs`의 `chunks` | `src/scene/world.ts` |
| 45 | 한양대역 지붕 판의 난간·이음·때 | `port/scene/hanyang_seoul.rs`의 `hanyang_roof` | `src/scene/hanyang-seoul.ts` |
| 45 | 옥수·원당·한양대 점자블록을 탁한 황토색으로 | `port/scene/station.rs`의 `warm` | `src/scene/station.ts` |
| 45 | 한양대역의 영문과 한자 표기(Hanyang Univ. / 汉阳大学) | `port/scene/sign_readings.rs`, `stations/line2_signs.rs` | `src/scene/sign-readings.ts`, `src/scene/stations/line2-signs.ts` |
| 45 | 승객의 손과 손가락, 소매, 배낭과 가방, 신발, 드러난 귀를 더 자세한 모양으로 바꿈 | `port/scene/passengers/commuter.rs`, `port/scene/props/people/` | `src/scene/passengers.ts` |
| 45 | 정차 표시기 아래의 승강장 감시 모니터, 편성 길이별 정차 표지와 바닥 번호, 광명행 표지 | `port/scene/props/monitor_sites.rs`, `platform_sites.rs`, `port/scene/station.rs` | `src/scene/station.ts` |
| 45 | 조사한 자리의 보도블록과 낙엽, 노량진 좌판 옆 쓰레기, 전주 감싸개, 광운대~상봉 벽돌집의 벽돌 | `port/scene/props/street_sites.rs`, `facade_sites.rs` | `src/scene/street-finish.ts`, `korean-stalls.ts`, `powerlines.ts`, `sangbong-villas.ts` |
| 46 | 추월하는 급행과 간선 열차, 걸을 때 옆을 지나는 전동차의 소리를 더하고, 지하 열차가 땅 위와 다른 층에서 작게 들리게 함([근거](seoul-audio.md#옆을-지나는-열차)) | `native/metal/src/port/around/passers.rs`, `port/around.rs`의 `through`, `native/metal/src/audio/rail/passer.rs` | `src/audio.ts`(보낼 값), `public/audio/rail.js`(새 소리) |
| 45 | 광명역 구내의 선로 여덟을 지도 하나에서 이어 KTX가 터널 안까지 달리고, 역사 양 끝의 하늘이 트인 구간과 터널 입구, 승강장 지붕, 버스터미널을 놓음([설명](rail-map.md)) | `port/scene/gwangmyeong_yard.rs`, `gwangmyeong.rs`, `intercity.rs`, `way.rs`, `seoul_land.rs`, `port/seoul/rail-map.json` | `src/scene/gwangmyeong.ts`, `intercity.ts`, `way.ts`, `seoul-land.ts`, `src/seoul/rail-map.ts` |
| 45 | 1호선 계열의 외줄 기둥 지붕을 대합실 계단 위에서 열고 전차선 빔을 계단에서 끊음. 독산 북쪽 계단을 없앰([설명](seoul-line1-surface-stations.md)) | `port/scene/stations/gyeongin.rs`, `gyeongin_halls.rs`, `port/scene/open_station.rs`, `catenary.rs` | `src/scene/stations/gyeongin.ts`, `gyeongin-halls.ts`, `src/scene/openStation.ts`, `catenary.ts` |
| 46 | 대합실마다 사진에서 읽은 가게·기계·기둥 광고를 두고, 개찰구 수와 대합실 길이를 역에 맞춤 | `port/scene/stations/hall_stands.rs`, `hall_plans.json`, `port/scene/concourse.rs`의 `plan_hall`, `build_hall` | `src/scene/concourse.ts` |
| 46 | 1~8호선 대합실 바닥에 비친 등을 사진처럼 흐리게 함 | `port/scene/concourse.rs`의 `hall_shine` | `src/scene/concourse.ts` |
| 46 | 지하철 위 거리에도 정류장·신호등·가로등을 세운 뒤로 출구 다섯 곳(합정 2, 천호 10, 숭실대입구 1, 노량진 8)이 막힌 것을 고침. 정류장 유리와 신호등 기둥이 출구 앞을 비켜 서고, 바닥의 가로등 불빛에는 부딪히지 않으며, 땅보다 높은 보도에서는 보도 위에 섬. 출구가 보도보다 낮게 앉은 곳(경복궁 4, 남태령 3)도 보도에서 들어감. 웹판도 앞의 다섯 곳이 막힘 | `port/scene/seoul_roads.rs`, `street_signals.rs`, `solids.rs`, `flight.rs`, `passages.rs` | `src/scene/seoul-roads.ts`, `street-signals.ts`, `solids.ts`, `flight.ts`, `passages.ts` |
| 46 | 경의중앙선·경춘선 대합실을 역마다 다르게 하고 안내판·전광판·개찰구를 사진에 맞춤. 상봉은 경춘선 승강장에서도 같은 대합실로 이어짐 | `port/scene/stations/rail_halls.rs`, `port/data/concourse.json`, `hall_plans.json` | `src/scene/concourse.ts` |
| 46 | 양평·원덕 바닥과 덕소 기둥 띠를 사진에 맞춤 | `port/scene/station_survey.rs`의 `FLOORS`, `open_station.rs`, `stations/line_floors.rs` | `src/scene/station-survey.ts` |
| 46 | 야당역 뒷면의 유리 띠와 청록 승강기 탑, 승강장 바깥 나무 울타리 | `port/scene/stations/houses_unjeong.rs`, `rear_fences.rs` | `src/scene/stations/houses-unjeong.ts`, `rear-fences.ts` |
| 46 | 승강장 아래에 대합실이 있는 역에서 둑의 옹벽이 계단과 대합실을 지나지 않게 함(청평 등) | `port/scene/rail_ground.rs`의 `rail_bank` | `src/scene/rail-ground.ts` |
| 46 | 용인경전철에서 계단 옆에 에스컬레이터가 있는 역(지석, 초당 등)의 계단통을 그 폭만큼 넓힘 | `port/scene/platform_access.rs`, `stations/everline.rs`의 `side_belt` | `src/scene/platform-access.ts` |
| 46 | 풍무 천장 살이 계단통 위로 지나가지 않게 함 | `port/scene/stations/fitout.rs` | `src/scene/stations/fitout.ts` |
| 46 | 출구 번호가 없는 역의 나가는 곳 판에 남던 흰 자리를 없애고, 오른쪽 벽에 가게가 있으면 공지 게시대를 놓지 않음 | `port/scene/concourse.rs` | `src/scene/concourse.ts` |
| 46 | 걸을 때 승강장 안전문이 열차 소리를 막고, 문이 열리면 커지게 함([근거](seoul-audio.md#승강장-안전문)) | `native/metal/src/port/around/screens.rs`, `port/scene/station.rs`의 `screens`, `native/metal/src/audio/rail/screen.rs` | `src/audio.ts`(보낼 값), `src/scene/station.ts`(안전문 자리), `public/audio/rail.js`(새 소리) |

## 웹판(`feature/web`)의 알려진 문제

갈라질 때의 웹판(d3df1d5f6)을 검사해서 나온 것이다. 따로 적지 않은 것은 앱에서도 같은지 보지 않았다.

- **막힌 출구**: 합정 2번, 천호 10번(5호선 두 계통 모두), 숭실대입구 1번, 노량진 8번(9호선)은 `audit-walk`에서 출구 입구에 걸린다. 앱의 45 빌드에서는 다섯 곳 모두 지나간다. 그 밖에 걷기 실패가 더 있으며, 이 가운데 34건은 전부터 있던 것인지 가리지 못했다.
- **풍무역 계단**: 고촌 방면 승강장에서 계단 끝까지 10.5 m를 남기고 멈춘다. 천장 살이 승강장이 아니라 계단 구멍 위에 깔리기 때문으로 보인다(`src/scene/stations/fitout.ts`).
- **광명셔틀의 옆 선로**: `audit-envelope --stations K1G`에서 걸림 1,141건, `jump` 2건이 나온다. 운전하는 선로에는 걸림이 없다. 대부분 광명역 가까이에서 여러 선로의 침목이 겹치는 자리이고, 터널 안에서는 갈라지는 선로에 벽 설비가 최대 1.6 m 들어온다. K1D와 K1S는 0건이다. 앱에서는 45 빌드에서 이 구내를 새로 만들었다.
- **가평 터널 앞 다리**: 다리가 끝나는 곳에서 난간이 끊겨 있다.
