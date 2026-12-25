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
| 46 | 대합실마다 사진에서 읽은 가게·기계·기둥 광고를 두고, 개찰구 수와 대합실 길이를 역에 맞춤 | `port/scene/stations/hall_stands.rs`, `hall_plans.json`, `port/scene/concourse.rs`의 `plan_hall`, `build_hall` | `src/scene/concourse.ts` |
| 46 | 1~8호선 대합실 바닥에 비친 등을 사진처럼 흐리게 함 | `port/scene/concourse.rs`의 `hall_shine` | `src/scene/concourse.ts` |
| 46 | 3·4호선 역의 의자, 역명판, 안전문 머리, 한대앞 지붕, 신길온천 울타리, 대합실 세 곳의 기둥([목록](seoul-line34-platforms.md#앱에서-더-맞춘-것)) | `port/scene/stations/plastic_seats.rs`의 `outer_seat`, `line_plaques.rs`, `column_sheet.rs`의 `pier_sheet`, `line_sheds.rs`의 `girder_roof`, `platform_hedge.rs`, `line34_halls.rs`, `platform-form.json` | `src/scene/stations/plastic-seats.ts`, `line-plaques.ts`, `column-sheet.ts`, `line-sheds.ts`, `line34-halls.ts`, `src/seoul/platform-form.json` |
| 46 | 대합실 천장에 피난 표지등, 제연경계벽, 환기구, 감시카메라, 안내판을 달고 기둥 간격을 7 m에서 5.2 m로 줄임 | `port/scene/stations/hall_fittings.rs`, `port/scene/concourse.rs`의 `build_hall`, `columns` | `src/scene/concourse.ts` |
| 46 | 미아사거리 바닥 무늬, 창동 창벽, 동대문 기둥의 1호선 안내판, 원당 대화 방면 행선판과 코레일 구간 행선판의 파랑을 사진에 맞춤 | `port/scene/stations/line_floors.rs`, `platform_form.rs`, `line_sheds.rs`, `hall_fittings.rs`, `line34_boards.rs` | `src/scene/stations/line-floors.ts`, `platform-form.ts`, `line-sheds.ts`, `line34-boards.ts` |
| 45 | 1호선 계열의 외줄 기둥 지붕을 대합실 계단 위에서 열고 전차선 빔을 계단에서 끊음. 독산 북쪽 계단을 없앰([설명](seoul-line1-surface-stations.md)) | `port/scene/stations/gyeongin.rs`, `gyeongin_halls.rs`, `port/scene/open_station.rs`, `catenary.rs` | `src/scene/stations/gyeongin.ts`, `gyeongin-halls.ts`, `src/scene/openStation.ts`, `catenary.ts` |
| 46 | 승객과 보행자의 몸을 뼈 23개로 움직이고, 사람마다 체형·옷·머리·가방·버릇이 다르게 함. 발은 디딘 자리에 머묾([설명](metal-parity/passengers.md)) | `port/scene/passengers/`, `passengers.rs`, `street_walkers.rs` | `src/scene/passengers.ts`, `src/scene/street-walkers.ts` |
| 46 | 살갗, 눈, 머리카락, 옷감과 옷 주름을 그리는 셰이더 | `render/web/shaders/rider.rs` | `src/scene/passengers.ts` |
| 46 | 32 m 안의 승객과 보행자에 그림이 있는 얼굴과 머리 여덟([자료](metal-parity/passengers.md#얼굴-자료)) | `port/scene/passengers/faces.rs`, `portrait.rs`, `scripts/passengers/faces.py` | `src/scene/passengers.ts` |
| 46 | 휴대전화를 쥔 손, 옆 사람과 이야기하는 승객, 무릎에 올린 배낭 | `port/scene/passengers/hand.rs`, `act.rs`, `passengers.rs`의 `in_talk` | `src/scene/passengers.ts` |
| 46 | 지하철 위 거리에도 정류장·신호등·가로등을 세운 뒤로 출구 다섯 곳(합정 2, 천호 10, 숭실대입구 1, 노량진 8)이 막힌 것을 고침. 정류장 유리와 신호등 기둥이 출구 앞을 비켜 서고, 바닥의 가로등 불빛에는 부딪히지 않으며, 땅보다 높은 보도에서는 보도 위에 섬. 출구가 보도보다 낮게 앉은 곳(경복궁 4, 남태령 3)도 보도에서 들어감. 웹판도 앞의 다섯 곳이 막힘 | `port/scene/seoul_roads.rs`, `street_signals.rs`, `solids.rs`, `flight.rs`, `passages.rs` | `src/scene/seoul-roads.ts`, `street-signals.ts`, `solids.ts`, `flight.ts`, `passages.ts` |
| 46 | 경의중앙선·경춘선 대합실을 역마다 다르게 하고 안내판·전광판·개찰구를 사진에 맞춤. 상봉은 경춘선 승강장에서도 같은 대합실로 이어짐 | `port/scene/stations/rail_halls.rs`, `port/data/concourse.json`, `hall_plans.json` | `src/scene/concourse.ts` |
| 46 | 양평·원덕 바닥과 덕소 기둥 띠를 사진에 맞춤 | `port/scene/station_survey.rs`의 `FLOORS`, `open_station.rs`, `stations/line_floors.rs` | `src/scene/station-survey.ts` |
| 46 | 야당역 뒷면의 유리 띠와 청록 승강기 탑, 승강장 바깥 나무 울타리 | `port/scene/stations/houses_unjeong.rs`, `rear_fences.rs` | `src/scene/stations/houses-unjeong.ts`, `rear-fences.ts` |
| 46 | 승강장 아래에 대합실이 있는 역에서 둑의 옹벽이 계단과 대합실을 지나지 않게 함(청평 등) | `port/scene/rail_ground.rs`의 `rail_bank` | `src/scene/rail-ground.ts` |
| 46 | 용인경전철에서 계단 옆에 에스컬레이터가 있는 역(지석, 초당 등)의 계단통을 그 폭만큼 넓힘 | `port/scene/platform_access.rs`, `stations/everline.rs`의 `side_belt` | `src/scene/platform-access.ts` |
| 46 | 풍무 천장 살이 계단통 위로 지나가지 않게 함 | `port/scene/stations/fitout.rs` | `src/scene/stations/fitout.ts` |
| 46 | 출구 번호가 없는 역의 나가는 곳 판에 남던 흰 자리를 없애고, 오른쪽 벽에 가게가 있으면 공지 게시대를 놓지 않음 | `port/scene/concourse.rs` | `src/scene/concourse.ts` |
| 46 | 설정의 FPS 표시 옆 빈칸과 아래 줄에 붙은 것을 없애고 스위치를 한 표에 모음. '완료'를 모든 화면 크기에서 설정 바닥에 고정함 | `ui/native/sheet/settings.rs`, `ui/native/interface/mod.rs`의 `bring` | `src/seoul/main.ts`와 `style.css`의 설정 |
| 46 | 땅이 승강장 아래 계단과 대합실을 가로지르는 역에서 땅에 구멍을 내고 대합실을 놓음([설명](seoul-concourse.md)) | `port/scene/pits.rs`, `port/scene/seoul_land.rs`, `port/scene/stations/bridge_hall.rs`, `port/scene/concourse.rs` | `src/scene/seoul-land.ts`, `src/scene/stations/bridge-hall.ts`, `src/scene/concourse.ts` |
| 46 | 8호선의 상행과 하행이 한 선형과 한 역 모형을 함께 씀. 정차 표지와 안내 표시기를 양쪽 끝에 모두 놓음([설명](rail-map.md#옮긴-계통)) | `port/seoul/lanes.rs`, `port/seoul/network.rs`의 `MOVED`, `port/scene/lane_station.rs`, `port/scene/station.rs` | `src/seoul/network.ts`, `src/scene/station.ts` |
| 46 | 좁은 길 가장자리의 풀 턱을 길 윗면 0.17 m 아래에서 0.04 m 아래로 올림 | `port/scene/seoul_roads.rs`의 `VERGE_DROP` | `src/scene/seoul-roads.ts` |
| 46 | 서동탄·평택·천안의 육교를 속이 빈 대합실로 바꿈 | `port/scene/stations/bridge_hall.rs`, `gyeongin.rs` | `src/scene/stations/bridge-hall.ts`, `gyeongin.ts` |
| 46 | 걸을 때 승강장 안전문이 열차 소리를 막고, 문이 열리면 커지게 함([근거](seoul-audio.md#승강장-안전문)) | `native/metal/src/port/around/screens.rs`, `port/scene/station.rs`의 `screens`, `native/metal/src/audio/rail/screen.rs` | `src/audio.ts`(보낼 값), `src/scene/station.ts`(안전문 자리), `public/audio/rail.js`(새 소리) |
| 46 | 비탈의 넓은 도로가 높은 쪽에 맞춰져 보도가 땅보다 1.6 m 넘게 뜬 곳에서, 묻히던 출구(시청 5, 경복궁 3-1, 가락시장 2 등)를 보도 높이로 올리고 아래를 받침. 보도와 닿지 않는 가장자리에는 난간을 두름. 높이 뜬 길의 난간은 출구 앞에서 끊고, 가게 차양은 보도 위로 2 m가 남지 않으면 달지 않음(학동 1) | `port/scene/subway_entrances.rs`, `seoul_land.rs`, `land.rs`, `passages.rs`, `seoul_roads.rs`, `seoul_facades.rs` | `src/scene/subway-entrances.ts`, `seoul-land.ts`, `passages.ts`, `seoul-roads.ts`, `seoul-facades.ts` |
| 47 | 보도에 15 cm 넘게 묻힌 출구를 모두 보도 높이에 세움. 둘레 포장은 보도로 비스듬히 잇고, 60 cm 넘게 떨어지는 곳에만 받침과 난간을 둠. 출구나 그 앞에 걸친 건물은 2 m 안에서 옆으로 비킴(동대문 4, 미사 1, 가산디지털단지 10 등). 관악 2의 방향을 사진대로 뒤집음 | `port/scene/subway_entrances.rs`, `cityscape.rs`, `port/data/subway-entrances.json` | `src/scene/subway-entrances.ts`, `cityscape.ts`, `src/seoul/subway-entrances.json` |
| 46 | 문 닫힘 소리를 실제 녹음에 맞춰 새로 만듦: 방송이 문보다 먼저 나오고, 경고음의 빠르기를 고치고, 공기식과 전기식 문을 나누고, 스피커와 객실의 울림을 더함([근거](seoul-audio.md#출입문)) | `native/metal/src/audio/rail/doors.rs`, `port/audio.rs`의 `announce_doors`, `port/seoul/announcement.rs`의 `natural` | `public/audio/rail.js`, `src/audio.ts`, `src/seoul/announcement.ts` |
| 46 | 비친 등을 더 밝게 함 | `render/web/shaders/gloss.wgsl` | `src/scene/post.ts` |
| 46 | 객실의 승객이 받는 빛에 하한을 둠 | `render/web/shaders/look.rs`의 `cabin`, `render/web/material.rs` | `src/scene/passengers.ts` |
| 46 | 한양대역의 바닥돌, 등 간격, 문 앞 삼각 표시, 안전문 유리의 문구와 포스터 | `port/scene/stations/line2_campus.rs`, `line2_finish.rs`, `scene/open_station.rs` | `src/scene/stations/line2-campus.ts`, `line2-finish.ts`, `src/scene/openStation.ts` |
| 46 | 지붕이나 땅에 덮인 전 역에서 안전문 유리를 승강장 쪽에서만 어둡게. 한양대역 기둥을 흰 법랑 패널로 | `port/scene/materials.rs`의 `dark-glass`, `scene/open_station.rs`의 `glaze`, `stations/line2_campus.rs` | `src/scene/materials.ts`, `src/scene/openStation.ts`, `src/scene/stations/line2-campus.ts` |
| 46 | 한양대역 위의 빈 판을 한 층짜리 건물로 바꿈(45의 난간·이음·때를 대신함) | `port/scene/hanyang_seoul.rs`의 `hanyang_hall` | `src/scene/hanyang-seoul.ts` |
| 46 | 2호선 지상역 안전문의 막대 색과 발빠짐 주의 표, 바닥 줄 없앰. 건대입구·강변의 갈색 유리. 성수 바닥돌 | `port/scene/open_station.rs`, `scene/konkuk.rs`, `stations/line2_finish.rs` | `src/scene/openStation.ts`, `src/scene/konkuk.ts`, `src/scene/stations/line2-finish.ts` |
| 46 | 기와지붕의 골 간격을 0.3 m로 줄이고 무늬 그림으로 그림 | `port/scene/stations/house_parts.rs` | `src/scene/stations/house-parts.ts` |
| 46 | 안전문 머리를 등이 비치는 법랑 판으로 | `port/material.rs`의 `DOOR_HEAD`, `port/polish.rs` | `src/scene/materials.ts`, `src/scene/openStation.ts` |
| 46 | 지하 역에서 흩어진 빛을 늘리고 바로 위에서 내리는 빛을 줄여 벽과 천장을 밝힘. 5~8호선 천장에 따로 곱하던 값은 그만큼 낮춤. 한양대역 천장판을 더 희게 | `port/scene/world/lighting.rs`의 `lights`, `scene/platform_finish.rs`의 `ceiling_glow`, `stations/line2_finish.rs`의 `Tile::Panels` | `src/scene/world.ts`, `src/scene/platform-finish.ts`, `src/scene/stations/line2-finish.ts` |
| 46 | 법랑 패널 기둥에 등이 비치게 하고 둥근 기둥에 세로 이음을 넣음 | `port/scene/materials.rs`의 `post-enamel`, `scene/station.rs` | `src/scene/materials.ts`, `src/scene/station.ts` |
| 46 | 서울역(1호선)·잠실·홍대입구의 안전문 머리와 천장 사이 틈을 자주색 법랑 띠로 막음 | `port/scene/stations/line2_finish.rs`의 `door_lining`, `scene/station.rs` | `src/scene/station.ts` |
| 46 | 1호선(서울역~동대문)·2호선 지하 역의 안전문 고정 유리에 빛나는 광고, 노선도, 어두운 판을 번갈아 두고 붉은 막대와 발빠짐 주의 표를 붙임. 바닥의 노선색 짧은 줄을 없앰. 승강장 바닥의 광택을 높임 | `port/scene/stations/metro_doors.rs`, `scene/open_station.rs`, `port/polish.rs` | `src/scene/openStation.ts`, `src/scene/post.ts` |
| 46 | 노선 거리로 세는 무늬 좌표에서 온전한 반복 횟수를 빼 32비트 소수의 자릿수를 아낌. 앱 화면에서 달라진 곳은 확인하지 못함 | `port/scene/geometry.rs`의 `sweep_with` | `src/scene/geometry.ts` |
| 46 | 고속터미널역(7호선)의 벽·기둥·바닥 돌을 흰색·회색·갈색이 섞인 휘어진 결로 새로 그림 | `port/scene/platform_finish.rs`의 `folded_marble`, `stations/platform_form.rs`의 `Floor::Folded` | `src/scene/platform-finish.ts`, `src/scene/stations/platform-form.ts` |
| 46 | 강남역(2호선) 천장, 사당역(2호선) 벽과 바닥, 고속터미널역(7호선) 벽 색을 사진에서 다시 읽음 | `port/scene/station_survey.rs` | `src/seoul/station-survey.json` |
| 46 | 한양대역 위 건물의 길이를 위성 영상에 맞추고 외벽 판의 줄눈을 넣음. 벽돌의 장마다 색 차이를 반으로 줄임 | `port/scene/hanyang_seoul.rs`의 `hanyang_hall`, `stations/line2_finish.rs`의 `glazed` | `src/scene/hanyang-seoul.ts`, `src/scene/stations/line2-finish.ts` |
| 46 | 지하 역에서 승강장이 없는 쪽(선로 건너편) 벽을 어둡게. 안전문이 등을 가려 유리 너머가 거의 검게 보임 | `port/scene/station.rs`의 `shut` | `src/scene/station.ts` |
| 46 | 법랑 판, 돌판, 광고판에 비친 등이 타일처럼 조각나지 않고 길게 이어짐. 신도림역(2호선) 바닥 색을 사진에서 다시 읽음. 바닥에 비친 등을 밝게 | `render/web/shaders/gloss.wgsl`의 `tiled`, `port/polish.rs`, `port/scene/station_survey.rs` | `src/scene/post.ts`, `src/seoul/station-survey.json` |
| 46 | 3·4호선 지하 역 안전문에 발빠짐 주의 표와 드문드문 빛나는 광고, 노선도. 7·8호선 지하 역(부천·인천·별내 구간 빼고)에도 드문 광고를 넣고 바닥의 노선색 줄을 없앰. 교대(3호선)의 자주색 띠를 넣고 명동의 붉은 띠를 자주색 법랑으로 | `port/scene/stations/metro_doors.rs`, `line2_finish.rs`의 `door_lining`, `platform_form.rs`의 `coping` | `src/scene/openStation.ts`, `src/scene/station.ts` |
| 46 | 가상 광고를 네 가지에서 열 가지로 늘리고 역마다 네 가지를 골라 씀 | `port/scene/campaigns.rs`, `signs.rs` | `src/scene/koreanSigns.ts`, `src/scene/signs.ts` |
| 46 | 바닥·벽·유리에 비친 상의 점무늬를 없앰(비친 면의 방향을 그 화소의 자리에서 구함) | `render/web/shaders/gloss.wgsl`의 `trace` | `src/scene/post.ts` |
| 46 | 가산디지털단지역(7호선) 천장 색을 사진에서 다시 읽음 | `port/scene/station_survey.rs` | `src/seoul/station-survey.json` |
| 46 | 출구 계단 위의 터널 윗벽을 계단 천장 아래로 내리지 않게 함. 간석오거리의 막힌 출구가 열리고 마산(김포골드라인)의 윗벽이 낮아짐 | `port/scene/station.rs`의 `ends` | `src/scene/station.ts` |
| 46 | 탑석역 받침 층이 승강장 아래 대합실로 들어오지 않게 함 | `port/scene/stations/uline.rs`의 `storey` | `src/scene/stations/uline.ts` |
| 46 | 일산역 1번 출구를 역 건물 안에서 건물 앞으로 옮김 | `port/data/subway-entrances.json` | `src/seoul/subway-entrances.json` |
| 46 | 승강장 바닥 보를 아래 대합실로 가는 계단 구멍 앞에서, 오르는 사람의 머리가 나오는 자리까지 끊음(안산·수리산 등) | `port/scene/open_station.rs` | `src/scene/openStation.ts` |
| 47 | 5~8호선 벽 역명판 옆에 휴대용 비상조명등 함과 소화전함을 둠(사진에서 본 역은 `wall_safety.rs`에 적음, 나머지는 추정) | `port/scene/stations/wall_safety.rs`, `scene/station.rs` | `src/scene/station.ts` |
| 47 | 승강장 바닥 테라초의 알갱이를 뚜렷하게. 9호선 지하 역 바닥에 등이 거울처럼 비침 | `port/scene/platform_finish.rs`의 `paving`, `floor_finish` | `src/scene/platform-finish.ts` |
| 47 | 천호역(5호선)의 유도 띠를 기둥과 문 사이로 옮기고, 옅은 유도 띠에 골을 넣음 | `port/scene/stations/platform_form.rs` | `src/scene/stations/platform-form.ts` |
| 47 | 비친 사람과 물건의 윤곽이 옆으로 길게 번지지 않게, 두께를 넘은 반사를 흐리게 없앰 | `render/web/shaders/gloss.wgsl` | 해당 없음(화면 공간 반사는 앱에만 있음) |
| 47 | 3~8호선 평평한 천장에 매단 스피커, 환기구, 흡입구, 감지기, 카메라를 두고 계단 표지 옆에 비상구 표지를 둠(본 역은 `ceiling_props.rs`에 적음, 나머지와 간격은 추정) | `port/scene/stations/ceiling_props.rs`, `platform_form.rs`, `scene/station.rs` | `src/scene/stations/platform-form.ts` |
| 47 | 5~8호선 벽에 낮은 유도등, 점검구, 중계기 함을 더함(자리는 추정) | `port/scene/stations/wall_safety.rs` | `src/scene/station.ts` |
| 47 | 건대입구(7호선) 벽 역명판을 띠 안 한 줄로 바꾸고, 5~8호선 띠에 알루미늄 테두리를 두름 | `port/scene/station_plaques.rs` | `src/scene/station-plaques.ts` |
| 47 | 구로역 양쪽 목에 건넘선 열 개와 시셔스를 넣음. 6·7번과 기지선이 옆 선로와 겹치던 자리는 한 벌만 그림 | `port/scene/guro_links.rs`, `guro_junction.rs`, `guro_yard.rs` | `src/scene/guro-junction.ts`, `src/scene/guro-yard.ts` |
| 47 | 수도권 차량기지 스무 곳에 열차를 세우고 검수고를 지음. 시각에 따라 수가 다름 | `port/scene/depots/`, `seoul_land.rs`의 `siding_level`, `world/ground.rs` | `src/scene/seoul-land.ts` |
| 47 | 경의·중앙선 용산역의 옆 선로 열두 줄과 승강장 다섯을 지도 자리로 옮겨 역 밖의 선로와 이음 | `port/scene/open_station.rs`의 `YONGSAN_ROADS` | `src/scene/openStation.ts` |
| 47 | 영등포역 양쪽 목의 5~9번 선로를 지도 자리로 옮기고, 남쪽 측선 네 선과 막다른 선로의 차막이를 넣음 | `port/scene/yeongdeungpo_tracks.rs`, `yeongdeungpo_tracks.txt`, `yeongdeungpo.rs`, `wayside.rs` | `src/scene/yeongdeungpo.ts` |
| 47 | 운전실 앞유리에 비와 눈이 맺히고 와이퍼가 닦음(정지·간헐·저속·고속, `;` 키와 화면 버튼, 설정 "와이퍼 자동"). 마주 오는 전동차의 와이퍼도 움직임 | `port/drive/wiper.rs`, `port/scene/windscreen.rs`, `render/web/windscreen.rs`, `render/web/shaders/windscreen.wgsl`, `CoachMesh::wiper`와 차종별 `train/photo/` | 없음. 운전실의 `beads`(`src/scene/weather.ts`)를 대신함 |
| 47 | 객실에서 의자·봉·승객에 막히며 걷고 연결 통로로 다음 칸에 감. 가까운 빈자리에 앉기, 걷던 자리 저장 | `port/scene/world/stroll.rs`, `world/view.rs`, `game.rs`의 `steps` | `src/scene/world.ts`의 `walk` |

## 웹판(`feature/web`)의 알려진 문제

갈라질 때의 웹판(d3df1d5f6)을 검사해서 나온 것이다. 따로 적지 않은 것은 앱에서도 같은지 보지 않았다.

- **막힌 출구**: 합정 2번, 천호 10번(5호선 두 계통 모두), 숭실대입구 1번, 노량진 8번(9호선)은 `audit-walk`에서 출구 입구에 걸린다. 앱의 45 빌드에서는 다섯 곳 모두 지나간다. 그 밖에 걷기 실패가 더 있으며, 이 가운데 34건은 전부터 있던 것인지 가리지 못했다.
- **풍무역 계단**: 고촌 방면 승강장에서 계단 끝까지 10.5 m를 남기고 멈춘다. 천장 살이 승강장이 아니라 계단 구멍 위에 깔리기 때문으로 보인다(`src/scene/stations/fitout.ts`).
- **광명셔틀의 옆 선로**: `audit-envelope --stations K1G`에서 걸림 1,141건, `jump` 2건이 나온다. 운전하는 선로에는 걸림이 없다. 대부분 광명역 가까이에서 여러 선로의 침목이 겹치는 자리이고, 터널 안에서는 갈라지는 선로에 벽 설비가 최대 1.6 m 들어온다. K1D와 K1S는 0건이다. 앱에서는 45 빌드에서 이 구내를 새로 만들었다.
- **가평 터널 앞 다리**: 다리가 끝나는 곳에서 난간이 끊겨 있다.
