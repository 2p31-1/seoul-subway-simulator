# 이식 방식 검토와 작업 레인

Metal판을 웹판과 같게 만들기 위한 구현 방식을 비교하고, 동시에 진행할 작업 단위를 정한다. 항목별 격차는 [inventory.md](inventory.md), 영역별 세부는 [notes/](notes/)에 있다. 기준 커밋은 46893019다.

## 결론

**형상과 배치는 웹 장면 코드를 앱 안의 JavaScriptCore에서 실행해 얻고, Rust·wgpu는 그 결과를 그린다.** macOS에서는 이 방식이 웹과 완전히 같은 장면을 얻는 가장 확실한 길이다.

- 모델의 형태와 배치를 같은 코드가 만들므로 옮기면서 틀릴 여지가 없다. 새 기준에서 옥수·자양·한대앞·한양대 네 지점을 실행했고, 옥수와 한양대에서 V8과 JavaScriptCore의 메쉬 수, 인스턴스 수, 정점·행렬 체크섬이 같았다.
- 손으로 옮긴 결과는 같아지지 않는다. 지금 Metal의 장면과 차량 코드는 5만 줄이 넘지만 639개 항목 가운데 `동일`은 8개이고, 그중 장면 모델은 하나도 없다. 난수 순서와 좌표 부호까지 옮겨야 같아지는데 웹은 계속 바뀐다. 이번 기준까지의 변경만 해도 `src/` 파일 58개, 약 2,000줄이다.
- 가까운 선례가 이미 있다. `build.rs`는 선형, 방음벽 단면, 구로 배선, 한양대역 형상, 승객 모델을 웹 모듈에서 내보낸다. 이 부분이 웹과 가장 잘 맞는다.

이 방식이 **해결하지 않는 것**도 분명하다.

- 재질 셰이더(고친 재질 키 33종과 전용 셰이더), 조명, 후처리, 캔버스 그림, HUD, 음향은 따로 만들어야 한다. 화면의 인상은 대부분 여기에서 갈린다.
- iOS에는 그대로 쓸 수 없다. 앱 안의 JavaScriptCore에 JIT를 켤 수 없어 장면 준비가 20~33초로 늘어난다(macOS에서 JIT를 끄고 잰 값). iOS용은 아래 ["iOS"](#ios) 절의 방법을 따로 시험한다.
- **아직 GPU로 그려 보지 않았다.** 관문 0을 통과한 뒤 확정하고, 실패하면 [대안](#대안-손으로-옮기는-경우)으로 바꾼다.

### 기존 Rust 장면은 어떻게 하나

- 관문 1까지는 현재 장면이 기본이다. 웹 장면은 선택 인자로 켜는 두 번째 경로로 넣어 같은 포즈를 비교한다.
- 관문 1을 통과하면 웹 장면이 기본이 된다. 사진을 따라 만든 역 마감, 남태령 분리 보어, 코레일 차호처럼 [웹보다 근거가 나은 것](inventory.md#metal에만-있는-것)은 Rust에 남기지 않고 **웹 모듈로 옮긴다.** 그러면 두 판이 함께 나아진다.
- 관문 0 결과가 나오기 전에는 새 역이나 건물을 Rust로 더 만들지 않는다. 장면 레인은 두 경로에 모두 쓰이는 일(재질, 배선 자료, 결함)부터 한다.

## 방식 비교

| 방식 | 형상 일치 | 만들 것 | 문제 | 판정 |
|---|---|---|---|---|
| A. TypeScript를 Rust로 손으로 옮김(현재 방식) | 난수 순서, 부호, 좌표 키까지 옮겨야 같아짐 | 격차 639행 전부 | 웹이 바뀔 때마다 다시 옮김 | 형상에는 쓰지 않음 |
| B. 빌드 때 Node로 메쉬를 구움 | 같음 | 추출기, 렌더러, 캔버스 | 전 노선은 용량이 너무 큼(아래) | 시험 자료, 한정된 장소, iOS 후보 |
| C. 실행 중 JavaScriptCore로 생성 | 같음(확인함) | 호스트, 렌더러, 캔버스 | JIT 서명, 메모리, 칸을 만드는 순간의 부하 | **macOS에 권고** |
| D. WKWebView로 웹판을 그대로 표시 | 같음 | 없음 | `native/desktop`이 이미 하고 있음. Metal 렌더러가 아님 | 제외 |

B의 용량: 60 m 간격으로 달리며 새로 생긴 지오메트리와 인스턴스만 더했다. 38계통 가운데 21계통, 한 방향, 1,252 km에서 압축 전 35.6 GB였다. 캔버스 텍스처는 32,608장, 53억 화소다. 같은 형상을 공유하고 압축하더라도 전 노선을 배포하기는 어렵다. 지형과 도로 높이, 건물 제외 규칙이 계통·방향마다 달라 자료를 나눠 쓰기도 어렵다.

## 실험 결과

`src/scene/world.ts`의 `RailWorld`를 묶어 실행했다. 바꾼 것은 `WebGLRenderer`와 `PMREMGenerator`를 만드는 두 곳뿐이고 나머지 장면·열차·운행 코드는 그대로다. 캔버스는 그리기를 무시하는 대역을 썼다. 장비는 Apple Silicon Mac 한 대다.

새 기준에서 잰 정차 화면(낮 12시, 맑음, 정방향, Node):

| 지점·시점 | 메쉬 | 인스턴스 | 펼친 삼각형 | 지오메트리 | 텍스처(캔버스) | 재질 | 프로그램 조합 | 준비 |
|---|---|---|---|---|---|---|---|---|
| K3 옥수, 운전실 | 1,534 | 181,394 | 6,172,680 | 51.9 MB | 78 (46) | 111 | 45 | 2.0초 |
| K7 자양, 드론 | 1,401 | 195,667 | 6,929,104 | 49.3 MB | 81 (57) | 114 | 48 | 2.4초 |
| K4 한대앞, 운전실 | 1,635 | 215,728 | 6,887,039 | 44.8 MB | 83 (58) | 112 | 39 | 2.1초 |
| K2 한양대, 운전실 | 1,710 | 189,307 | 5,888,275 | 58.3 MB | 87 (60) | 120 | 45 | 2.2초 |

이전 기준(c361464)에서 잰 값 가운데 다시 재지 않은 것: K1 용산 운전실이 가장 무겁다(인스턴스 537,413개, 삼각형 1,606만 개, 73.4 MB). K2 강남은 20,920개와 146만 개다.

옥수역에서 잰 속도:

| 환경 | 장면 준비 | 6 m씩 240걸음 갱신 p50 / p95 / 최대 | 기준 |
|---|---|---|---|
| Node 26(V8) | 2.0초 | 0.4 / 33 / 54 ms | 새 기준 |
| Rust 프로세스에 포함, `allow-jit` 서명 | 1.8초 | 0.4 / 33 / 115 ms(갱신은 이전 기준) | 새 기준 |
| 위와 같고 hardened runtime 사용 | 1.9초 | 0.4 / 39 / 68 ms(갱신은 이전 기준) | 새 기준 |
| Rust 프로세스에 포함, 권한 없음 | 20.8초 | 3.0 / 169 / 962 ms | 이전 기준, 다른 작업과 함께 실행 |
| 시스템 `jsc`(JIT 끔) | 32.9초 | 3.6 / 362 / 1,175 ms | 이전 기준, 다른 작업과 함께 실행 |

- **`com.apple.security.cs.allow-jit` 권한으로 서명해야 한다.** 권한이 없으면 오류 없이 인터프리터 수준으로 느려진다. 개발용 실행 파일도 빌드 뒤 이 권한으로 임시 서명해야 한다. App Sandbox와 함께 쓴 앱이 스토어 심사를 통과하는지는 확인하지 않았다.
- p95와 최대값은 60 m 칸과 도시 타일을 새로 만드는 순간이다. 장면 스레드를 나누면 그리기는 멈추지 않는다.
- Rust는 `JSObjectGetTypedArrayBytesPtr`로 TypedArray를 복사 없이 읽는다. 옥수의 인스턴스 배열 1,139개(12.4 MB)를 Rust에서 순회하는 데 약 3 ms가 걸렸고 체크섬이 JavaScript 쪽과 같았다.
- 실험 프로세스의 최대 메모리는 1.7 GB였다(이전 기준). 풀어 놓은 JSON과 묶음 문자열이 포함된 값이다.

확인하지 않은 것: GPU 업로드와 실제 프레임 속도, 캔버스 글자의 화소 일치, 장시간 주행의 가비지 수집과 메모리, 다른 macOS 버전, 스토어 심사.

### 쟁점별 판단

- **three.js 의존성**: 수학, `BufferGeometry`, `InstancedMesh`, `Object3D`는 WebGL 없이 동작한다. 렌더러 대역이 `render`, `setRenderTarget`, `initTexture` 호출을 기록해 그리기 목록으로 넘긴다. 강 반사(480×256)와 운전실 CCTV도 같은 목록으로 처리할 수 있다.
- **캔버스 텍스처**: 캔버스 생성은 대부분 `materials.ts:canvasMap`을 지나고, 쓰는 API는 40종 남짓이다. `filter`와 `letterSpacing`은 쓰지 않는다. `globalCompositeOperation`은 `source-atop` 한 곳, 화소 읽기·쓰기는 네 파일에만 있다. CoreGraphics와 CoreText로 구현한다. 안티에일리어싱이 Chromium과 다르므로 글자 가장자리의 화소까지 같지는 않을 것이다.
- **글꼴**: CoreText가 저장소에서 쓰는 woff2(Inter, Barlow Condensed)를 직접 읽는 것은 확인했다. `Korail`과 `Seoul`은 `local()` 글꼴이라 설치되지 않은 컴퓨터에서는 웹도 Apple SD Gothic Neo로 그린다. 같은 대체 순서를 구현한다.
- **셰이더**: 자동으로 넘어오지 않는다. 고친 재질과 전용 셰이더를 WGSL로 옮긴다. 재질 이름과 `customProgramCacheKey`를 식별자로 쓴다. 등록되지 않은 키는 기본 재질로 그리고 시험에서는 실패로 처리한다.
- **시각과 난수**: `scene/`과 `train/`에 `Math.random`이 없다. `Date.now`는 시작 시각과 도쿄용 분기 등 몇 곳에만 있어 고정할 수 있다.
- **좌표 정밀도**: 노선은 원점에서 수십 km 떨어진다. 카메라 위치를 먼저 빼는 현재 정점 셰이더의 방식을 인스턴스와 조명에도 적용한다.

### 받아들이는 비용

- 앱에 JavaScript 묶음(압축·축소 전 6.4 MB)이 들어간다. 빌드에는 지금처럼 Node와 npm 의존성이 필요하다.
- 장면 오류를 찾으려면 Rust와 JavaScript 양쪽 호출 위치가 필요하다. 예외에 스택을 붙여 전달한다.
- 인스턴싱 렌더러가 먼저 있어야 한다. 현재 렌더러로 펼쳐 올리면 옥수역 한 화면이 삼각형 617만 개다.

### iOS

결과: 아래 2번을 골라 구현했다. 방법과 측정은 [ios-scene.md](ios-scene.md)에 있다. 다음은 시험하기 전의 계획이다.

장면 묶음 형식(아래)을 공유하면 렌더러, 셰이더, UI, 음향은 같이 쓴다. 장면을 만드는 쪽만 다음 중에서 고른다. 셋 다 시험하지 않았다.

1. 역과 구간을 미리 구운 묶음을 노선별로 내려받는다. 실행이 가볍지만 용량을 먼저 줄여야 한다.
2. 화면에 보이지 않는 WKWebView에서 장면 코드를 돌려 묶음을 받는다. WebKit 프로세스는 JIT를 쓰지만 자료 전달 비용과 메모리 한도를 재야 한다.
3. 현재 Rust 장면을 iOS에만 유지한다. 웹과 같아지지 않는다.

## 공통 계약: 장면 묶음

레인이 서로를 기다리지 않도록 이 형식을 가장 먼저 고정한다. 만드는 쪽(호스트, Node 덤프)과 읽는 쪽(렌더러)은 이 형식만 공유한다.

| 레코드 | 내용 |
|---|---|
| `geometry` | id, 버전, 속성(이름, 성분 수, 자료형, 정규화 여부), 인덱스, 경계 구, 모프 대상 |
| `instances` | id, 버전, 행렬(f32×16), 색(f32×3, 선형), 개수, 부분 갱신 범위 |
| `texture` | id, 버전, 종류(파일, 캔버스, 화소 배열, 렌더 타깃), 크기, 색공간, 래핑, 필터, 이방성, UV 변환 |
| `material` | id, 버전, 종류, 이름, 셰이더 키, 색·거칠기·금속성·발광·투명도, alphaTest, 혼합, 깊이 쓰기, 양면, 맵 id, 추가 유니폼 |
| `draw` | geometry, material, instances, 월드 행렬, 레이어, renderOrder, 그림자 던짐·받음, 렌더링 전 콜백이 바꾼 값 |
| `pass` | 렌더 타깃, 뷰포트·시저, 카메라(위치, 투영, near), 레이어, 그릴 목록 |
| `frame` | 조명 세기·색·위치, 안개, 환경맵 종류·회전·세기, 노출, 하늘 주광 비율, 날씨, 품질 |
| `state` | 속도·노치·문·역 이름 등 HUD와 음향이 읽는 운행 상태 |

- 첫 묶음은 전체, 이후는 바뀐 레코드와 삭제 id만 보낸다.
- 같은 형식을 파일(`.scn`)로도 저장한다. Node 덤프로 만든 파일이 렌더러·셰이더 레인의 시험 자료이자 호스트의 정답이 된다. 파일은 커밋하지 않고 만드는 스크립트만 커밋한다.
- 배열 포인터는 JavaScriptCore 호출 사이에 유효하다고 보장되지 않는다. 장면 스레드에서 업로드 버퍼로 복사한 뒤 넘긴다.

스레드는 셋이다. 장면 스레드는 운행과 장면을 갱신하고, 주 스레드는 입력과 그리기를 맡고, 음향 큐는 따로 돈다. 새 묶음이 늦으면 주 스레드는 직전 장면으로 그린다.

## 레인

10개다. 파일은 한 레인만 소유한다. 경로는 `native/metal/` 기준이다. 추적 중인 `src/` 파일 전부가 아래 표 또는 통합 담당에 한 번씩 들어 있다.

| 레인 | 소유하는 기존 파일 | 새로 만들 자리 | 시작 조건 |
|---|---|---|---|
| 1 장면 호스트 | `build.rs`, `src/route.rs`, `scripts/{routes,guro,hanyang,environment,commuters,seated}.mjs` | `src/host/`, `js/host/`, `scripts/scene-dump.mjs` | 없음(가장 먼저) |
| 2 렌더러 | `src/render.rs`, `src/mesh.rs`, `src/scene.wgsl`, `src/film.wgsl`, `src/render/`의 나머지 | `src/render/skins/mod.rs`, `src/shaders/` | 장면 묶음 형식 |
| 3 선로·구조물 | 아래 목록 | `src/shaders/rail/`, `src/render/skins/rail.rs` | 레인 2의 Standard 재질 |
| 4 역·승객 | 아래 목록 | `src/shaders/station/`, `src/render/skins/station.rs` | 같음 |
| 5 도시·도로·교통 | 아래 목록 | `src/shaders/city/`, `src/render/skins/city.rs` | 같음 |
| 6 지형·수면·하늘·날씨 | 아래 목록 | `src/shaders/nature/`, `src/render/skins/nature.rs` | 같음 |
| 7 차량·객실·운전실 | `src/coach.rs`, `src/coach/` | `src/shaders/train/`, `src/render/skins/train.rs` | 같음 |
| 8 운행·입력·시점 | `src/app.rs`, `src/app/navigation.rs`, `src/sim.rs`, `src/sim/`, `src/ato.rs` | `js/game/` | 레인 1의 실행 환경 |
| 9 화면 UI·캔버스·글꼴 | `src/hud.rs`, `src/hud/`, `src/fonts.rs`, `src/map_data.rs`, `src/map_data/`, `src/app/map.rs` | `src/canvas/`, `js/canvas/`, `src/ui/` | 없음 |
| 10 음향 | `src/audio.rs`, `src/audio/`, `src/announcement.rs`, `scripts/announcement.mjs` | 없음 | 없음 |

장면 레인 3~6이 나눠 갖는 `src/scenery/` 파일(`.rs` 생략, 하위 폴더 포함):

- **레인 3**: `track_detail`, `yard_track`, `maglev`, `noise`, `solan`, `k1_gyeongin`, `k4_twist`, `k4_twist_finish`, `k4_changdong`, `k12_central_runs`, `k12_gyeongbu_runs`, `k12_incheon_runs`, `k12_north_runs`, `k12_south_runs`, `guro_junction`, `guro_depot`, `han_rail`, `dongho`, `dongjak_bridge`, `dangsan`, `jamsil`, `gapyeong`, `cheongdam`, `anyang`, `yangsu`, `yeongjong`
- **레인 4**: `platform_doors`, `door_motion`, `tactile`, `stop_target`, `seated`, `korail_signs`, `korail_led`, `south_tests`, `airport_t1`, `airport_t2`, `light_rail_halls`, `maglev_t1`, `incheon_skylight`, `gangnam_dx`, `gyeyang`, `bubal`, `icheon`, `yeoju`, `sinchon`, `geomdan`, `gojan`, `sari`, `suseo`, `seonyudo`, `bokjeong`, `dongjak`, `yeouinaru`, `seongsu`, `oksu`, `oksu_exterior`, `jayang`, `hanyang`, `enclosed_shed`, `kj_skylight`, `k1_dongdaemun`, `k1_dongmyo`, `k1_exterior`, `k1_jonggak`, `k1_jongno3`, `k1_sindorim_guro`, `k12_`로 시작하는 파일 중 `_runs`가 아닌 것, `k2_seongsu_streets`를 뺀 `k2_*`, `k3_*`, `k4_daylight`, `k4_north`, `k5_*`~`k9_*`. 추가로 `src/render/{commuters,seated,leaves}.rs`
- **레인 5**: `apartment_design`, `apartment_sites`, `distant_city`, `facades`, `midrise_windows`, `rooftops`, `shopfronts`, `footprint_audit`, `stream_tests`, `seobinggo`, `seongsu_blocks`, `kj_hoeryong_city_hall`, `noryangjin_market`, `yeouido`, `parked`, `road_car`, `road_traffic`, `street_finish`, `street_furniture`, `street_trees`, `street_walkers`, `k2_seongsu_streets`. 추가로 `src/render/{traffic,freight}.rs`
- **레인 6**: `dobong_banks`, `han_revetment`, `samdong`, `sorae`, `ttukseom`, `yeouido_park`

통합 담당은 `src/main.rs`, `src/scenery.rs`, `Cargo.toml`, `scripts/*.sh`, `scripts/*.py`, 병합 순서를 맡는다. 웹·Metal 비교 도구(`scripts/parity/`)와 앱 포장·배포는 레인과 별도다.

### 먼저 나눌 공용 파일

`src/scenery.rs`(5,288줄)는 자료 읽기, 지형, 도로, 선로, 역, 조립이 한 파일에 있어 네 레인이 동시에 고칠 수 없다. 동작을 바꾸지 않고 아래처럼 나눴다. `scenery.rs`에는 모듈 선언과 재수출만 남고, 각 파일은 `use super::*`로 서로의 공용 함수를 쓴다. 나눈 뒤의 소유는 다음과 같다.

| 옮길 함수 | 새 파일 | 소유 |
|---|---|---|
| `read`, `tile`, `River`, `Atlas`, `hash`, `shade`, `block`, `strip`, `level`, `City` | `scenery/atlas.rs`, `scenery/kit.rs` | 통합 |
| `Land`(`nearest`, `ground`, `coarse_ground`, `water`, `raised`), `tree`, `horizon`, `city_terrain`, `riverbank` | `scenery/land.rs`, `scenery/terrain.rs` | 6 |
| `building_with_clearance`, `footprint_*`, `city_road`, `seongdong_bridge`, `landscape` | `scenery/building.rs`, `scenery/road.rs` | 5 |
| `track`, `sleeper`, `verge`, `base`, `pier`, `sidetrack`, `railway_bridge`, `overhead`, `tunnel`, `buffer_stop`, `third_rail`, `adjacent_bridges`, `marker` | `scenery/track.rs`, `scenery/bridge.rs`, `scenery/overhead.rs`, `scenery/tunnel.rs` | 3 |
| `station`, `platform_bay`, `k12_bay`, `nameplate`, `hanging_sign`, `suspended_sign`, `landmark`, `inscription` | `scenery/station.rs`, `scenery/signs.rs`, `scenery/landmark.rs` | 4 |
| `build` | `scenery/assemble.rs` | 통합 |

`src/render.rs`(2,488줄)와 `src/scene.wgsl`(1,160줄)은 레인 2가 첫 작업으로 나눈다. `src/coach.rs`(2,446줄)는 레인 7만 고치므로 레인 안에서 나눈다.

### 공용 연결 지점

| 파일 | 필요한 변경 | 고치는 쪽 |
|---|---|---|
| `src/main.rs` | `host`, `canvas`, `ui` 모듈 선언, 장면 경로 선택 인자, 날씨·화질 인자 | 통합(요청은 각 레인) |
| `src/render.rs` | 장면 묶음 수신, 패스 순서(반사 → CCTV → 그림자 → 본 장면 → 후처리 → UI) | 레인 2 |
| `src/render/skins/mod.rs` | 셰이더 키 → 파이프라인 등록표. 레인 3~7은 자기 파일에 등록 함수 하나만 둔다 | 레인 2 |
| `src/scene.wgsl` | 삽입 지점 네 곳: 정점 변형, 표면(색·거칠기·법선), 조명 뒤 보정, 안개. 웹의 `#include` 교체 위치와 대응시킨다. 현재의 재질 플래그 분기는 Rust 장면용으로 남긴다 | 레인 2 |
| `src/scenery/assemble.rs`의 `build`, `src/scenery/station.rs`의 `station` | 전용 모듈 호출 순서. 관문 1까지는 결함 수정만 받는다 | 통합 |
| `src/app.rs` | 이벤트를 `js/game`으로 전달, 상태를 UI·음향에 배포, 유휴 때 다시 그리기 조건 | 레인 8 |
| `src/route.rs`, `scripts/routes.mjs` | 전차선 높이, 곡률, 권장속도, 승강장 폭 열 추가 | 레인 1 |
| `Cargo.toml` | JPEG·WebP·HDR 디코더. JavaScriptCore·CoreGraphics·CoreText는 프레임워크를 직접 연결 | 통합 |
| `scripts/check.sh`, `scripts/run.sh`, `../package-metal.sh` | 빌드 뒤 `allow-jit` 서명, 자료 복사 목록 | 통합(내용은 레인 1) |

웹 소스(`src/`)는 레인에서 고치지 않는다. 사진 근거가 있는 Metal 형태를 웹에 옮기는 일은 관문 1 뒤에 별도로 진행한다.

### 관문

0. **방식 확정**: `cab-k3-oksu` 화면 하나를 `.scn`으로 받아 기본 Standard 재질로 그리고, 앱에 포함한 JavaScriptCore의 결과가 `.scn`과 같은지 확인한다. 1440×810에서 프레임 시간을 잰다. 실패하면 아래 대안으로 바꾼다.
1. **전환**: 비교 도구의 `core` 태그 포즈가 호스트 경로로 그려지고 등록되지 않은 셰이더 키가 없다. 기본 경로를 웹 장면으로 바꾸고 Rust 장면 모듈을 비교용으로 내린다.
2. **1차 일치**: 레인별 검증 포즈를 나란히 비교해 빠진 물체와 뚜렷한 재질 차이가 없다.
3. **완료**: 38계통 양방향, 낮·황혼·밤, 날씨 5종을 훑고 남은 차이를 표로 남긴다.

레인 2~7은 `.scn`만 있으면 시작하므로 레인 1의 완성을 기다리지 않는다. 앞서야 하는 순서는 묶음 형식 → Node 덤프 → Standard 재질이다.

검증 포즈는 비교 도구(`scripts/parity/poses.json`)의 이름으로 적는다. 목록에 없는 포즈는 `계통 역 ±거리 시점` 형식으로 적었고, 해당 레인이 목록에 추가한다.

### 레인 1. 장면 호스트

범위: 웹 장면 코드의 묶음, JavaScriptCore 실행, 장면 묶음 생성, 노선 자료 내보내기.

- 1차: `.scn` 형식과 Node 덤프, `core` 포즈 자료. Rust에서 묶음을 실행하고 파일 읽기·gzip 해제·이미지 크기 조회를 Rust 함수로 제공한다. JIT가 꺼져 있으면 시작 때 경고한다. 같은 시기에 `routes.mjs`의 지상 전차선 높이를 편성 값으로 바꾸고 레인 3·7과 함께 확인한다.
- 2차: 변경분 전송, 장면 스레드, 예외와 스택 전달, 노선 변경 때 해제, 일시정지.
- 3차: 메모리(원본 자료 해제, 묶음 축소), 칸 생성 시간 분산, 장시간 주행.
- 검증: `core` 포즈에서 Node 덤프와 앱 결과의 메쉬 수·인스턴스 수·체크섬이 같아야 한다. 38계통 양방향 시작, 노선을 여러 번 바꾼 뒤의 메모리.

### 레인 2. 렌더러

범위: three.js의 Standard·Basic·Lambert·Points 재질, 조명, 그림자, 환경 반사, 후처리. [notes/cityB.md](notes/cityB.md)에 웹의 값이 있다.

- 1차: `render.rs`와 `scene.wgsl` 분할, 인스턴싱, 가변 정점 속성과 UV, 텍스처 배열, 불투명·반투명 순서(`renderOrder` 포함), 절두체 제외. 이미 있는 HDR 버퍼와 톤 곡선은 웹 값(채도, 비네트, 디더)으로 맞춘다.
- 2차: 환경맵 사전 필터링, 지하역 반사 프로브와 혼합, 스폿 2개와 점광원 5개, 그림자 범위·편향·반경, 블룸, SSAO, 사진 하늘 배경.
- 3차: 접지 그림자, 갱구 노출 전환, 자동 해상도, GPU 시간 계측.
- 주의: 색 변환은 구간별 sRGB 식을 쓴다. 해의 방향은 웹처럼 고정한다. 역방향 무한 깊이를 유지하면 SSAO의 깊이 복원식을 바꿔야 한다.
- 검증 포즈: `cab-k3-oksu`, `front-station-gangnam`, `front-cheongdam`, `front-cheongdam-night`, `front-portal-k7`, `front-dusk-ichon`, `drone-yongsan`(가장 무거운 장면).

### 레인 3. 선로·구조물

범위: `seoul-ballast`와 자갈 알갱이, `weathered-sleeper`, `oxidised-rail`, `seoul-pier`, `cast-panel`, `seoul-absorber`, 신호 등화, 교량·터널·전차선의 형상 대조.

- 1차: 자갈·침목·레일 재질과 교각 물때. Rust 장면에서는 두 경로에 모두 필요한 결함만 고친다: Kj·KjD·Kn 궤도, 남은 하천 트러스, 터널 소화전, 전차선 높이에 따른 지지물.
- 2차: 방음벽 재질, 터널 벽의 정점 밝기, 신호 현시와 표지, 분기기와 대피선 대조.
- 3차: 한강 교량, 갱구, 구로 분기, 성수 동서쪽을 포즈별로 대조.
- 검증 포즈: `cab-k3-dongho`, `front-tunnel-k5`, `front-tunnel-k9`, `front-hangang`, `front-dangsan`, `front-jamsil`, `front-dongjak-night`, `front-gapyeong`, `front-jungang-valley`, `drone-guro-junction`, `world-seongsu-west`, `Kj 발곡 +200 front`, `K1 오류동 +50 front`.

### 레인 4. 역·승객

범위: `built-surface-v1` 6종, 안전문, 역명판·안내판의 재질, 특수 역사, 승객의 자세와 배치. 이 레인의 기존 파일이 가장 많다(약 2만 2천 줄).

- 1차: `built-surface-v1`. 역과 선로 부품 대부분이 이 재질이라 효과가 가장 크다. 안전문 문짝의 이동과 시간을 웹 값으로 맞춘다.
- 2차: 전광판 갱신, 승하차 흐름, 승객 모프(웹 승객 모델이 이번 기준에서 새로 바뀌었다), 계단 경로.
- 3차: 특수 역사를 포즈별로 대조한다. 사진을 따른 기존 Rust 마감은 웹으로 옮길 목록으로 정리하고 새로 늘리지 않는다.
- 검증 포즈: `free-gangnam-platform`, `free-oksu-platform`, `free-sindorim-platform`, `world-konkuk-platform`, `world-hanyang-platform`, `world-guil`, `front-hanyang`, `drone-hanyang`, `drone-gaehwa`, `drone-noryangjin`, `ext-kos-suseo`, `K8 남위례 +0 front`, `Kc 왕십리 -350 drone`, `K1G 광명 +0 free`.

### 레인 5. 도시·도로·교통

범위: `seoul-blocks` 주·야, `river-skyline`, `distant-seoul`, `seoul-icons`, `far-han-bridges`, `seoul-distant-deck`, `seoul-distant-corridor`, `banghwa`, 원경 안개, 노면·도색·보도·간판, `Seoul road vehicles`.

- 1차: 건물 입면(`sheet` 속성, 칸 치환, 유리)과 노면·도색.
- 2차: 야간 발광과 점등, 간판 아틀라스, 차량 도장·번호판, 원경 단계 전환.
- 3차: 가산 빛 웅덩이, 신호·보행자·차량의 움직임, 근경과 원경의 경계. 배경 화물열차는 웹의 시각표 기반 일반열차로 바꾼다.
- 검증 포즈: `ext-k2-ttukseom`, `drone-seongsu`, `drone-oksu`, `drone-hangang`, `drone-hangang-dusk`, `front-namyeong`, `front-sunrise-kangbyeon`, `glide-yeouido`, `glide-night`, `world-hangang-window`.

### 레인 6. 지형·수면·하늘·날씨

범위: 지표(위성·풀·농지 합성, 터널 절단), `depot grass`·`depot ballast`, 원경 지형, 수목 `seoul-canopy`, 강·하천 수면과 평면 반사, 구름, 강수, 창 물방울, 젖음·적설.

- 1차: 위성 타일과 지표 셰이더, 수목 컷아웃, 하늘.
- 2차: 수면과 반사 패스(현재 정적 장면만 담음), 날씨 5종의 광량과 안개, 강수.
- 3차: Standard 재질에 덧씌우는 젖음·적설(레인 2의 표면 삽입 지점에 함수 하나로 제공), 교량 아래 강수 차폐, 필지 무늬와 이랑.
- 검증 포즈: `drone-jeongok`, `drone-unsil`, `front-yeoncheon`, `front-yeoncheon-snow`, `front-dongho-rain`, `front-fog-ichon`, `drone-seongsu-snow`, `front-sinnae-rain-night`, `ext-ke-cheongna`, `world-yeouido-park`.

### 레인 7. 차량·객실·운전실

범위: `rail-v3` 4종과 깊이 변형, 일반열차 `intercity` 2종, 문 슬라이드, 손잡이 흔들림, 운전실 화면, CCTV, 접지 그림자. [notes/exterior.md](notes/exterior.md)와 [notes/interior.md](notes/interior.md)에 계통별 대응표가 있다.

- 1차: `railFinish`·`railSlide` 속성과 외판·유리. 웹 차량은 장면과 같은 묶음으로 오므로 편성별 전면이 한꺼번에 해결된다. 관문 1 전까지 Rust 차량에는 후미등과 무인 계통 운전대 같은 결함만 고친다.
- 2차: 객실 조도식, 인쇄 아틀라스와 화면, 부분 텍스처 갱신, 운전실 계기와 레버(역행 때 운전자 쪽), 반대 열차.
- 3차: CCTV 패스, 일반열차 6종, 1호선 4편성과 공항철도 직통.
- 검증 포즈: `cab-desk-k3`, `cab-left-k3`, `cab-kd-sari`, `cab-ke-arex`, `cab-k9-gaehwa`, `ext-k5-banghwa`, `ext-k9-night`, `ext-kl-ui`, `ext-kg-tunnel`, `saloon-k3`, `saloon-k9`, `saloon-kg-seated`. 편성별 외관은 `scripts/seoul/previews.mjs --inspect`의 6면과 비교한다.

### 레인 8. 운행·입력·시점

범위: 웹 `Simulation`, 시각표, 신호·절연구간, 승객 모드, ATO, 분기 전환, 탈선, 평가, 배속, 9개 시점, 설정 저장. 웹의 동작과 수치는 [notes/ops.md](notes/ops.md)와 [inventory.md](inventory.md)의 운행 표에 있다.

- 1차: `game.ts`의 DOM 없는 부분을 `js/game/`에 두고 Rust 입력을 연결한다. 기존 직접 운전 시험(노치, 역전기, 문, 공차)을 새 경로에서 통과시킨다. 시점 번호를 웹과 같게 바꾼다. 승강장 시점은 남는 키로 옮긴다.
- 2차: 객실·창가·자유·비행·열차 위치 시점, 승객 모드, 시각표 운행과 대피, ATO 출발 대기.
- 3차: 절연구간·신호 전환, 회생 개방, 종착 방호, 탈선·충돌, 분기, 1호선 편성 선택.
- 판단: 종방향 계산은 웹의 `Simulation`을 기준으로 하고, `rail-core`는 같은 식의 네이티브 함수로 제공한다.
- 검증: `scripts/seoul/audit-operations.mjs`와 같은 입력으로 위치·속도를 비교한다. 포즈는 `cab-k4-namtaeryeong`, `window-hangang`, `free-yongsan`, `drone-tunnel-k5`, `saloon-k2-tunnel`, `K1 회기 +300 cab`(절연구간), `K7 장암 -400 cab`(종착 방호).

### 레인 9. 화면 UI·캔버스·글꼴

범위: `CanvasRenderingContext2D`의 CoreGraphics·CoreText 구현과 글꼴 대체, 시작 화면, 주행 HUD, 메뉴. 장면의 표지판과 객실 화면도 이 캔버스를 쓴다.

- 1차: 캔버스의 경로, 채움·선, 변환, 클립, 그라디언트, `fillText`(정렬, 기준선, 최대 폭 압축), `measureText`. 명령을 JavaScript에서 모아 한 번에 넘긴다(옥수 시작 때 약 7만 건). 주행 HUD의 운행 카드, 속도계, 조작대, 안내.
- 2차: 그림자, 점선, `drawImage`, 화소 읽기·쓰기, `createPattern`, 바뀐 캔버스만 다시 올리기. 시작 화면과 지도, 검색(한글 입력), 설정, 정차역 판, 일시정지·종착 메뉴.
- 3차: 글꼴 폭과 기준선을 Chromium과 대조해 보정. 시각표 다이아, 사고 보고, 비행 조작, 작은 창 배치. 터치 전용 배치와 PWA 설치는 뺀다.
- 주의: 문구는 `seoul/ko.ts`의 낱말을 쓴다. HTML과 CSS는 실행하지 않으므로 좌표·색은 `hud.css`와 `seoul/style.css`에서 옮긴다.
- 검증 포즈: `hud-cab-stop`, `hud-cab-run`, `hud-doors`, `hud-drone`, `menu-select-k3`, `menu-schedule`, `menu-search`, `menu-pause`, `menu-stops`, `menu-chart`. 캔버스는 같은 그리기 함수를 Chromium과 앱에서 실행한 PNG로 비교한다(역명판, 객실 LCD, TGIS).

### 레인 10. 음향

범위: `public/audio/rail.js`의 `RailMixer`, 현장음 23구간, 편성별 구동음, 문·부저·이음매, 잔향, 방송, 환승곡.

- 1차: `RailMixer`를 Rust로 옮기고 `field.wav`를 읽는다. 음향 큐에서는 JavaScript를 실행하지 않는다(가비지 수집이 소리를 끊을 수 있다). 문 닫힘 경고음이 들리지 않는 결함을 먼저 고친다.
- 2차: 편성별 공진과 동력차·부수차 음량(음역표는 이미 같다), 제동 배분, 시점별 음색, 잔향, 방송 시점, 자막.
- 3차: 환승곡, 교행 열차, 탈선음, 음량·배속, 방송과 환승곡이 겹칠 때의 음량 처리.
- 검증: `scripts/audio/render.mjs`를 서울 계통으로 바꿔 만든 기준 파형과 같은 입력의 Rust 출력을 시간축과 스펙트럼으로 비교한다. K3 옥수 P5 0→60 km/h, K1 312025 B5 60→0 km/h, K5·K7 문 닫힘.

## 대안: 손으로 옮기는 경우

관문 0에서 JavaScriptCore를 쓸 수 없다고 판단하면 다음으로 바꾼다. 레인 구분과 파일 소유는 그대로 유효하고 레인 3~7의 내용이 형상 이식으로 바뀐다.

- 렌더러, 재질, UI, 음향은 변하지 않는다. 캔버스는 호출하는 쪽만 Rust로 바뀐다.
- `.scn` 덤프를 정답으로 쓴다. 함수 하나를 옮길 때마다 인스턴스 행렬과 정점을 비교한다.
- `geometry.ts:Batch`와 `random`, `train/geometry.ts:CoachMesh`를 먼저 옮긴다. 같은 이름과 인자를 유지하면 나머지를 기계적으로 옮기기 쉽다.
- 개수가 정해진 것(편성 모델, 특수 역사)은 한양대역처럼 빌드 때 구워 앱에 넣는다. 현재 `scripts/hanyang.mjs`의 상자·단면 기록 방식을 다른 역에 넓히는 것이 가장 싸다.

## 데이터 공유

| 방법 | 지금 쓰는 곳 | 평가 | 권고 |
|---|---|---|---|
| 같은 `public/` 파일을 실행 때 읽기 | 건물, 피복, 고도, 도로 등 10종 | 자료는 같지만 해석 코드가 둘로 갈라져 열을 빠뜨리기 쉽다(도로 16~24열, 건물 외곽선) | 호스트가 웹 코드로 읽는다. Rust 해석기는 관문 1 뒤 제거 |
| `build.rs`가 웹 모듈을 Node로 실행해 표로 내보내기 | 선형, 방음벽, 구로, 성수, 한양대, 승객, 방송 문안 | 정확하고 실행 비용이 없다. 항목마다 전용 추출기를 써야 하고 동적인 것은 담지 못한다 | 관문 1까지 유지. 이후에는 방송 문안과 환경맵처럼 장면 밖의 것만 남김 |
| 실행 중 웹 코드를 실행해 메쉬·인스턴스 받기 | 없음(실험만) | 전체 장면이 한 번에 같아진다 | 기본 방법 |
| 재질 사진, 위성 영상 | 재질 5종을 512px로 줄여 실행 파일에 포함 | 크기와 종류가 웹과 다르다 | Rust가 원본을 디코드해 올리고 장면 코드에는 크기만 알려 줌 |
| 글꼴 | 시스템 한글 글꼴 | 웹은 Inter, Barlow Condensed와 대체 글꼴을 함께 씀 | 글꼴 파일과 라이선스를 앱에 포함 |

위성 영상(14 MB), 재질 사진과 HDR(31 MB), 음원(9 MB)이 앱에 추가된다. `public/licenses`의 `art.md`, `audio.md`와 글꼴 라이선스도 넣어야 한다.

## 위험

| 위험 | 대응 |
|---|---|
| JIT 권한이 빠진 실행 파일이 오류 없이 느려짐 | 시작 때 짧은 계산으로 JIT 여부를 확인하고 경고. `check.sh`에서 권한 검사 |
| 스토어용 서명에서 JIT 권한이 거부됨 | 관문 0과 함께 내부 배포로 먼저 확인. 거부되면 iOS와 같은 방법을 macOS에도 적용 |
| 장면 준비 때 메모리 급증(실험 1.7 GB) | 레인 1의 3차에서 원본 JSON을 파싱 뒤 해제하고 노선 전환 때 측정 |
| three.js 버전이 바뀌면 재질 패치 위치가 달라짐 | 셰이더 키와 패치 문자열의 해시를 시험에 고정. 시험이 실패하면 WGSL을 다시 검토 |
| 두 장면 경로를 함께 유지하는 부담 | 관문 0 전에는 Rust 장면에 새 모델을 추가하지 않고, 관문 1에서 기본 경로를 한 번에 바꿈 |
| 60 m 칸을 만드는 순간의 지연 | 장면 스레드 분리, 준비 거리 확대. 늦으면 직전 묶음으로 그림 |
| 용산의 삼각형 1,600만 개 | 경계 구 단위 제외와 그림자 패스 제한. 품질을 낮추기 전에 먼저 적용 |
| 글자 렌더링의 화소 차이 | 폭과 기준선을 먼저 맞추고, 가장자리 차이는 남은 차이로 기록 |
| 사진을 따른 역 마감이 웹 형태로 되돌아감 | 목록으로 남기고 웹 모듈에 옮긴다. 옮기기 전에는 README 화면을 바꾸지 않음 |
| 웹판의 결함까지 그대로 옮겨짐 | 활공 시점의 날씨 판정처럼 notes에 적은 항목은 웹을 먼저 고칠지 따로 정한다 |
