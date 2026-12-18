# 일치 작업 현황

통합 브랜치에서 잰 웹·Metal 비교 지표와 남은 차이를 적는다. 화면은 [비교 도구](harness.md)로 만들고 아래 표는 `scripts/parity/status.mjs`로 갱신한다. 항목별 전체 목록은 [격차 목록](inventory.md)에 있다.

SSIM과 구도는 1에, ΔE는 0에 가까울수록 같다. 웹 기준은 커밋 4689301의 정적 배포본이다. 카메라는 웹에서 읽은 값을 Metal에 그대로 전달한다.

## 남은 차이

비교 화면을 눈으로 확인한 것이다. 화면에 크게 드러나는 순서로 적었다.

| 영역 | 웹 | Metal |
| --- | --- | --- |
| 지면·측선 | 회갈색 마른 풀과 자갈, 필지 구획 | 채도 높은 초록·갈색 얼룩, 주황색 측선 노반 |
| 터널 | 어두운 원형 단면과 중앙 기둥, 등 주변만 밝음 | 밝은 갈색 상자 단면, 기둥 없음 |
| 운전실 | 노선군별 운전대, CCTV와 열차 위치 화면 | 공용 운전대를 색만 바꿔 사용 |
| 무인 계통 앞자리 | 아래까지 트인 전면창 | 창 아래가 검은 벽으로 막히고 와이퍼가 두 개 |
| 차량 전면 | 차종별 형상과 등화, 행선 표시 | 비슷한 전면과 공통 행선 표시 |
| 승강장 | 편성 정차 LED, 노선별 마감과 광고 | 노란 화살표 정차 표지, 사진을 따른 별도 마감 |
| 건물 | 단지별 외벽과 발코니, 용산 아이파크몰의 옥상 구장 | 격자 외벽이 많고 아이파크몰 형상이 다름 |
| 하늘·시각 | 낮·해질녘·밤 세 단계와 계절별 시각 | 연속으로 바뀌며 계절을 반영하지 않음 |
| 날씨 | 흐림·비·눈·안개 | 맑음만 구현 |
| 주변 열차 | 시각표에 따른 반대편·병행 열차 | 없음. 배경 화물열차만 있음 |
| 조작 화면 | 지도와 카드로 된 시작 화면, 운전 조작판, 시점 막대, 설정·시간표·역 검색·정차역 목록 | 목록형 선택 창과 간단한 주행 안내. 설정·시간표·역 검색·정차역 목록 없음 |
| 객실 | 차종별 좌석 배치와 통로, 입석 승객, 광고 | 교통약자석과 통로문 배치가 다르고 입석 승객 없음 |

주간 드론과 비행 시점의 원경은 비교적 가깝다. 카메라 수식은 공용 시점에서 웹과 0.03m 이내로 맞지만, 주행 창의 기본 시점에는 아직 적용하지 않았다.

## 진행 중인 구조

웹 장면 코드를 앱 안에서 실행해 형상을 얻는 경로를 준비하고 있다. 병합한 것은 다음 부품이며, **화면을 그리는 경로에는 아직 연결하지 않았다.**

- 장면 묶음 형식([scn-format.md](scn-format.md))과 Node·JavaScriptCore 실행기. JavaScriptCore 실행기는 macOS에서만 빌드한다.
- 웹 셰이더를 WGSL로 옮기는 번역기([web-shaders.md](web-shaders.md)).
- 웹 주행음 합성의 Rust 이식과 파형 대조 시험. 기존 재생 경로는 그대로다.

## 지표

<!-- metrics -->
공통 포즈 99개의 평균

| 결과 | Metal 커밋 | 측정 포즈 | SSIM | 구도 | ΔE |
| --- | --- | ---: | ---: | ---: | ---: |
| baseline | 97ec41e+변경 | 99 | 0.384 | 0.289 | 21.32 |
| cycle-1 | 4547ecd | 106 | 0.384 | 0.289 | 21.32 |

포즈별 값은 cycle-1, 괄호는 baseline 대비 변화다. `새`는 처음 측정했거나 포즈를 고쳐 비교할 수 없는 항목이다.

| 포즈 | SSIM | 구도 | ΔE | 미구현·오류 |
| --- | --- | --- | --- | --- |
| cab-k3-oksu | 0.290 | 0.132 | 27.1 |  |
| cab-k3-dongho | 0.336 | 0.240 | 24.6 |  |
| cab-k1-yongsan | 0.300 | 0.179 | 25.0 |  |
| cab-k2-gangnam | 0.291 | 0.139 | 25.3 |  |
| cab-k4-namtaeryeong | 0.370 | 0.249 | 23.0 |  |
| cab-k5-tunnel | 0.356 | 0.230 | 23.6 |  |
| cab-k7-night | 0.322 | 0.226 | 19.4 |  |
| cab-k9-gaehwa | 0.291 | 0.152 | 30.7 |  |
| cab-kd-sari | 0.291 | 0.153 | 28.1 |  |
| cab-ke-arex | 0.333 | 0.197 | 22.4 |  |
| cab-left-k3 | 0.396 | 0.210 | 27.2 |  |
| cab-desk-k3 | 0.349 | 0.251 | 23.3 |  |
| front-oksu | 0.381 | 0.261 | 20.4 |  |
| front-dongho-rain | 0.513 | 0.391 | 19.8 | weather:rain |
| front-hangang | 0.283 | 0.280 | 27.2 |  |
| front-noryangjin | 0.345 | 0.347 | 17.1 |  |
| front-namyeong | 0.317 | 0.254 | 20.4 |  |
| front-guro | 0.256 | 0.181 | 19.4 |  |
| front-cheongdam | 0.445 | 0.350 | 15.6 |  |
| front-cheongdam-night | 0.465 | 0.396 | 13.7 |  |
| front-seongsu | 0.422 | 0.399 | 16.1 |  |
| front-hanyang | 0.384 | 0.303 | 21.2 |  |
| front-hanyang-south | 0.488 | 0.468 | 14.2 |  |
| front-tunnel-k5 | 0.474 | 0.366 | 21.4 |  |
| front-tunnel-k9 | 0.304 | 0.227 | 27.4 |  |
| front-station-gangnam | 0.356 | 0.227 | 20.8 |  |
| front-station-k7 | 0.422 | 0.281 | 23.8 |  |
| front-portal-k7 | 0.387 | 0.278 | 19.1 |  |
| front-portal-gapyeong | 0.325 | 0.278 | 19.8 |  |
| front-portal-choowol | 0.260 | 0.273 | 26.0 |  |
| front-jungang-valley | 0.520 | 0.438 | 16.2 |  |
| front-gapyeong | 0.502 | 0.428 | 16.0 |  |
| front-yeoncheon | 0.461 | 0.379 | 19.6 |  |
| front-yeoncheon-snow | 0.463 | 0.371 | 28.5 | weather:snow |
| front-choowol | 0.352 | 0.314 | 28.5 |  |
| front-gaehwa | 0.378 | 0.328 | 19.3 |  |
| front-dusk-ichon | 0.390 | 0.301 | 23.0 |  |
| front-fog-ichon | 0.338 | 0.238 | 23.6 | weather:fog |
| ext-k3-oksu | 0.249 | 0.145 | 21.6 |  |
| ext-k1-noryangjin | 0.355 | 0.324 | 19.6 |  |
| ext-k2-ttukseom | 0.257 | 0.170 | 24.9 |  |
| ext-k5-banghwa | 0.349 | 0.222 | 24.3 |  |
| ext-k7-jayang | 0.380 | 0.330 | 18.6 |  |
| ext-k7-tunnel | 0.399 | 0.304 | 22.0 |  |
| ext-k9-night | 0.474 | 0.393 | 16.3 |  |
| ext-kc-gapyeong-side | 0.423 | 0.294 | 21.9 |  |
| ext-ke-cheongna | 0.457 | 0.284 | 20.4 |  |
| ext-kg-tunnel | 0.371 | 0.263 | 27.9 |  |
| ext-kl-ui | 0.315 | 0.168 | 24.4 |  |
| drone-oksu | 0.257 | 0.217 | 18.9 |  |
| drone-hangang | 0.441 | 0.399 | 17.7 |  |
| drone-yongsan | 0.343 | 0.266 | 17.8 |  |
| drone-noryangjin | 0.327 | 0.238 | 21.3 |  |
| drone-cheongdam | 0.605 | 0.563 | 14.9 |  |
| drone-cheongdam-night | 0.740 | 0.691 | 6.9 |  |
| drone-gaehwa | 0.536 | 0.394 | 18.6 |  |
| drone-seongsu | 0.265 | 0.314 | 20.2 |  |
| drone-hanyang | 0.381 | 0.383 | 17.3 |  |
| drone-unsil | 0.384 | 0.346 | 18.0 |  |
| drone-jeongok | 0.445 | 0.423 | 16.4 |  |
| drone-seongsu-snow | 0.295 | 0.337 | 20.6 | weather:snow |
| drone-tunnel-k5 | 0.372 | 0.294 | 22.8 |  |
| free-yongsan | 0.246 | 0.197 | 21.6 |  |
| free-oksu-platform | 0.303 | 0.199 | 25.2 |  |
| free-gangnam-platform | 0.360 | 0.222 | 21.5 |  |
| glide-yeouido | 0.787 | 0.662 | 10.6 |  |
| glide-night | 0.398 | 0.318 | 19.6 |  |
| saloon-k3 | 0.361 | 0.166 | 32.5 |  |
| saloon-k2-tunnel | 0.395 | 0.234 | 25.0 |  |
| saloon-k9 | 0.340 | 0.213 | 24.7 |  |
| window-hangang | 0.419 | 0.269 | 21.9 | view:window |
| hud-cab-stop | 0.253 | 0.102 | 26.5 |  |
| hud-cab-run | 0.321 | 0.156 | 23.5 |  |
| hud-ext-brake | 0.329 | 0.248 | 22.1 |  |
| hud-drone | 0.401 | 0.326 | 17.2 |  |
| hud-doors | 0.261 | 0.119 | 24.2 |  |
| menu-select-k3 | 0.267 | 0.098 | 30.3 |  |
| menu-select-k9x | 0.354 | 0.173 | 21.0 |  |
| menu-help | 0.374 | 0.218 | 24.6 |  |
| menu-settings | – | – | – | screen:settings |
| menu-schedule | – | – | – | screen:schedule |
| menu-search | – | – | – | screen:search |
| menu-pause | 0.505 | 0.280 | 19.5 |  |
| menu-stops | – | – | – | screen:stops |
| menu-chart | 0.426 | 0.191 | 15.6 |  |
| front-dangsan | 0.522 | 0.417 | 15.3 |  |
| front-jamsil | 0.460 | 0.379 | 17.3 |  |
| front-dongjak-night | 0.469 | 0.377 | 20.1 |  |
| front-sinnae-rain-night | 0.320 | 0.219 | 21.3 | weather:rain |
| front-sunrise-kangbyeon | 0.502 | 0.421 | 20.1 |  |
| drone-guro | 0.301 | 0.232 | 15.9 |  |
| drone-guro-junction | 0.318 | 0.347 | 16.3 |  |
| drone-hangang-dusk | 0.369 | 0.271 | 19.0 |  |
| ext-kos-suseo | 0.378 | 0.243 | 22.1 |  |
| free-sindorim-platform | 0.367 | 0.287 | 25.5 |  |
| saloon-kg-seated | 0.360 | 0.182 | 25.7 |  |
| world-seongsu-west | 0.314 | 0.352 | 17.0 |  |
| world-guil | 0.511 | 0.434 | 18.1 |  |
| world-hangang-window | 0.384 | 0.296 | 25.0 |  |
| world-yeouido-park | 0.646 | 0.504 | 16.0 |  |
| world-gapyeong | 0.671 | 0.564 | 14.4 |  |
| world-konkuk-platform | 0.207 | 0.084 | 31.0 |  |
| world-hanyang-platform | 0.250 | 0.152 | 32.6 |  |
| tail-k3-oksu | 0.405 (새) | 0.341 (새) | 22.1 (새) |  |
| tail-k2-seongsu | 0.379 (새) | 0.329 (새) | 18.9 (새) |  |
| tail-kc-oksu-night | 0.411 (새) | 0.339 (새) | 18.6 (새) |  |
| cab-kj-balgok | 0.303 (새) | 0.211 (새) | 32.7 (새) |  |
| cab-kn-saetgang | 0.443 (새) | 0.328 (새) | 21.2 (새) |  |
| cab-lever-p5 | 0.379 (새) | 0.301 (새) | 22.4 (새) |  |
| cab-lever-b7 | 0.381 (새) | 0.302 (새) | 22.1 (새) |  |
<!-- /metrics -->

## 회차 기록

### 1회차 (2026-12-19)

- 비교 도구와 포즈, 격차 목록, iPhone·iPad 앱과 TestFlight 스크립트를 병합했다.
- `scenery.rs`와 `coach.rs`를 기능별 파일로 나눴다. 장면은 바꾸지 않는 분할이다.
- 화면이 바뀌는 수정은 후미등 추가, 무인 계통의 운전대 제거, 주간제어기 방향뿐이다. 그래서 공통 포즈의 평균 지표는 그대로다.
- 후미 전면, 무인 계통, 레버를 보는 포즈 7개를 추가했다. 한양대 승강장 포즈에서 카메라가 지면 위로 밀려나던 문제를 고쳤다.
- 검사: `cargo test --release --locked` 326개 통과(29개 제외), 전체 포즈 110개 실행 성공. 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다.
