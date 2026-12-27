# 일치 작업 현황

45회차까지는 웹판과 견주었고, 그 뒤로는 웹판을 돌리지 않고 실제 사진과 앱의 앞뒤 그림으로 판단한다. 바로 아래의 웹 비교 표는 45회차까지의 기록이다. 최근 상태는 맨 끝의 [배포 빌드 50](#배포-빌드-50-2026-12-27)에 있다.

통합 브랜치에서 잰 웹·Metal 비교 지표와 남은 차이를 적는다. 화면은 [비교 도구](harness.md)로 만들고 아래 표는 `scripts/parity/status.mjs`로 갱신한다. 항목별 전체 목록은 [격차 목록](inventory.md)에 있다.

SSIM과 구도는 1에, ΔE는 0에 가까울수록 같다. 웹 기준은 커밋 d0fe0465의 정적 배포본이다(44~45회차. 43회차는 2385845e, 42회차는 22cf94c9, 40~41회차는 09da7206, 39회차는 80712964, 38회차는 ad458d98, 37회차는 aee1e208, 36회차는 905f5ef3, 35회차는 61b646fb, 34회차는 310de5e4, 33회차는 bf8d71eb, 32회차는 aeea828d, 31회차는 2bb16b0f, 28~30회차는 ba8d8e3a, 27회차까지는 4689301). 카메라는 웹에서 읽은 값을 Metal에 그대로 전달한다.

## 화면 경로

| 경로 | 실행 | 상태 |
| --- | --- | --- |
| 웹 장면 실행 | `--live`([설명](game.md)). Cargo 기능 `web-oracle`을 켠 빌드에만 있음. macOS 배포본 2612190608까지의 기본 화면 | 비교용. 정지 화면은 아래 남은 차이를 빼면 웹과 같음 |
| JavaScript 없는 Rust 이식 | 옵션 없이 실행([설명](port-game.md)) | macOS와 iOS의 기본 화면. 장면·운행·화면을 모두 Rust로 옮긴 경로. 정지 화면은 아래 표의 포즈를 빼면 웹 장면 실행과 같음 |

### 웹 장면 경로에 남은 차이

- **겹친 면**: 9호선 개화 선로 옆(`front-gaehwa`)에서 웹은 옹벽이, Metal은 풀 사면이 앞에 보인다. 같은 자리에 겹친 두 면의 깊이가 거의 같아 앞뒤가 달라진 것으로 보이며 원인을 확정하지 않았다. 3D 포즈 가운데 구도가 가장 낮은 항목이다.
- **화면 UI**: 환경 설정의 "홈 화면에 추가" 버튼은 앱에 필요 없어 뺐다. 역 검색 창의 입력란 초점 테두리는 비교 화면에 나타나지 않는데, 캡처 스크립트가 초점을 해제하기 때문으로 보인다.
- **창에서의 주행**: 화면 밖 재생으로 확인했다. 실제 창의 프레임 속도, 긴 주행, 음성 재생은 확인하지 않았다.
- **첫 실행**: 설치 뒤 처음 열 때 셰이더를 준비하느라 첫 장면이 늦다. 조용한 Mac에서 1.7~1.8초(다시 열 때 1.0~1.1초)이다. iOS는 시뮬레이터에 새로 설치했을 때 처음 잰 값이 3.1~3.8초, 셰이더 언어의 상한을 고친 뒤 다시 잰 값이 3.6~4.1초로 3초를 넘고, 시작 화면에서 잠시 머문 뒤 출발하면 1.5~2.0초다(다시 열 때 1.1초). 실기기에서는 재지 않았다([측정](perf-native.md)).
- **iOS**: 웹 화면 위에 Metal 장면을 그리는 이전 구성은 Debug 빌드에서 실행 인자로만 열린다([설명](ios-scene.md)). 빌드 8까지의 기본 화면이었다.

### JavaScript 없는 경로에 남은 차이

조작판이 없는 3D 포즈 273개와, 기본 창과 같은 앱 전체로 그린 조작판·메뉴 포즈 20개를 웹과 비교했다.

| 포즈 | 차이 | 원인 |
| --- | --- | --- |
| `front-gaehwa` | 개화 인상선 옆 둑에서 풀 사면과 옹벽의 앞뒤가 다름 | 한 평면에 겹친 두 면의 깊이가 반올림에서 갈린다([설명](port-west.md)) |
| `then-high-hanyang` | 주행 중 화질을 높인 뒤의 그림자 | 웹이 이전 화질의 그림자 상태를 남기는 결함이라 옮기지 않음 |
| `menu-settings` | "홈 화면에 추가" 버튼이 없음 | 앱에 필요 없어 일부러 뺌 |
| `then-high-hanyang`, `then-low-dongho` | 주행 중에 화질을 바꾼 뒤의 그림자 | 웹은 이미 만든 재질의 셰이더를 다시 만들지 않아, 높여도 그림자가 없고 낮춰도 옛 그림자가 남는다. 앱은 처음부터 그 화질로 연 웹 화면과 같으며, 웹의 이 동작은 옮기지 않았다 |
| `hud-then-low-gangnam` | 화질을 낮춘 뒤 운전실 CCTV의 승객이 웹에서 더 어두움 | 바로 위와 같은 원인으로 보인다. 화질을 낮추기 전의 `cab-k2-gangnam`에서는 CCTV가 같다 |
| `east-ttukseom-pool`, `city-bikes-ttukseom`, `east-jabeolle` | 뚝섬 한강공원 바닥에서 길과 선의 가장자리가 조금 다름 | 캔버스로 그린 공원 지도를 크게 늘려 본 것이다. 사선 가장자리의 화소가 Chrome과 다르며 텍스처를 읽는 방법은 같다 |
| `city-cafe-ttukseom`, `cab-k9x-dongjak` | 간판 글자와 차량 번호의 가장자리 | 캔버스 글자의 가장자리 화소 |
| 노선 단추의 초점 테두리 | 마우스로 노선을 고른 뒤 Alt+M을 누르면 웹은 테두리를 계속 숨기고 앱은 보인다 | Chrome은 Alt와 함께 누른 키로는 초점 테두리를 켜지 않는 것으로 보인다 |
| `free-dongho-water-night` | 수평선의 강변 불빛 약 20화소 | 멀리 겹친 면의 앞뒤로 보이며 원인은 확인하지 않았다 |

위의 차이는 `scripts/parity/residual.py`로 286개 포즈에서 찾았다. 나머지 포즈에는 흐리게 한 화면에서 5단계를 넘게 다른 화소가 없거나 글자 가장자리 몇백 개뿐이다.

- 5회차에 남았던 잠실 부표의 강 반사, 우이신설선 역의 밝기, 공항철도 1터미널의 계단 밑면은 해결했다. 뒤의 두 가지는 앱이 아니라 비교 도구의 문제였다. 웹은 출발역 운전실에서 역 반사를 찍는데, 도구가 시점을 옮긴 뒤에 찍고 있었다.
- 정지 화면의 비교다. 실제 창(크기 조절, 전체 화면, 화면 배율이 다른 모니터), 스피커로 나오는 소리는 확인하지 않았다. 프레임 시간은 [성능 측정](perf-native.md)에 있다.

## 지표

웹 화면은 JPEG(품질 95)라서 같은 그림이어도 SSIM은 0.985~0.99, ΔE는 0.7~0.9에서 멈춘다.

### 웹 장면 경로

앱이 JavaScriptCore로 장면을 만들고 캔버스까지 직접 그린 결과다(`--scene app`). 조작판이 없는 3D 포즈 180개의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.76이고 구도 최저는 0.992다. 2회차와 공통인 170개는 SSIM 0.982에서 0.988, 구도 0.987에서 0.999, ΔE 0.91에서 0.76이 됐다. 2회차에 Chrome이 그린 캔버스 화소를 넣어 얻은 값과 같다.

조작판과 메뉴는 앱 전체를 실행해 잰다(`--live`). 이 결과는 cycle-3-live이며, 아래 표의 `hud-*` 값은 장면만 그린 것이라 조작판이 빠져 있다.

| 포즈 | SSIM | 구도 | ΔE |
| --- | --- | --- | --- |
| cab-k3-oksu | 0.989 | 0.998 | 0.8 |
| cab-k2-gangnam | 0.989 | 0.998 | 0.8 |
| cab-k7-night | 0.989 | 0.998 | 0.8 |
| front-hangang | 0.986 | 0.999 | 0.8 |
| drone-oksu | 0.987 | 0.999 | 0.9 |
| saloon-k3 | 0.990 | 0.999 | 0.7 |
| hud-cab-stop | 0.989 | 0.998 | 0.8 |
| hud-cab-run | 0.988 | 0.998 | 0.8 |
| hud-ext-brake | 0.989 | 0.999 | 0.8 |
| hud-drone | 0.986 | 0.998 | 0.9 |
| hud-doors | 0.989 | 0.998 | 0.9 |
| menu-select-k3 | 0.986 | 0.996 | 1.2 |
| menu-select-k9x | 0.984 | 0.994 | 1.2 |
| menu-help | 0.995 | 0.996 | 0.7 |
| menu-settings | 0.964 | 0.974 | 1.0 |
| menu-schedule | 0.986 | 0.993 | 0.8 |
| menu-search | 0.987 | 0.971 | 0.9 |
| menu-pause | 0.996 | 0.997 | 0.7 |
| menu-stops | 0.995 | 0.997 | 0.7 |
| menu-chart | 0.984 | 0.995 | 1.4 |
#### JavaScript 없는 경로와 비교

기본 창과 같은 앱 전체를 포즈에 세워 조작판과 메뉴까지 비교한 결과다(`--native`).

<!-- metrics:window -->
공통 포즈 20개의 평균

| 결과 | Metal 커밋 | 측정 포즈 | SSIM | 구도 | ΔE |
| --- | --- | ---: | ---: | ---: | ---: |
| cycle-45-app | 3917925d2 | 20 | 0.984 | 0.990 | 1.12 |

포즈별 값은 cycle-45-app이다.

| 포즈 | SSIM | 구도 | ΔE | 미구현·오류 |
| --- | --- | --- | --- | --- |
| hud-cab-stop | 0.972 | 0.985 | 1.5 |  |
| hud-cab-run | 0.981 | 0.984 | 1.3 |  |
| hud-ext-brake | 0.966 | 0.970 | 2.0 |  |
| hud-drone | 0.981 | 0.995 | 1.2 |  |
| hud-doors | 0.966 | 0.970 | 1.5 |  |
| menu-select-k3 | 0.990 | 0.998 | 1.2 |  |
| menu-select-k9x | 0.991 | 0.998 | 1.1 |  |
| menu-help | 0.993 | 0.992 | 0.7 |  |
| menu-settings | 0.974 | 0.982 | 0.9 |  |
| menu-schedule | 0.990 | 0.995 | 0.7 |  |
| menu-search | 0.996 | 0.995 | 0.7 |  |
| menu-pause | 0.996 | 0.998 | 0.7 |  |
| menu-stops | 0.996 | 0.998 | 0.7 |  |
| menu-chart | 0.990 | 0.998 | 1.2 |  |
| hud-run-k9x | 0.982 | 0.987 | 1.2 |  |
| hud-run-k1-yongsan | 0.985 | 0.996 | 1.0 |  |
| hud-run-k3-stops | 0.996 | 0.998 | 0.7 |  |
| hud-run-k9x-chart | 0.991 | 0.998 | 1.1 |  |
| hud-then-night-oksu | 0.972 | 0.984 | 1.4 |  |
| hud-then-low-gangnam | 0.981 | 0.981 | 1.7 |  |
<!-- /metrics:window -->

장면만 그려 3D 포즈 전체로 잰 결과다(`--scene native`).

<!-- metrics:native -->
공통 포즈 508개의 평균

| 결과 | Metal 커밋 | 측정 포즈 | SSIM | 구도 | ΔE |
| --- | --- | ---: | ---: | ---: | ---: |
| cycle-45-native | 3917925d2, 1호선은 67b7cb54c | 508 | 0.952 | 0.956 | 2.43 |

포즈별 값은 cycle-45-native이다.

| 포즈 | SSIM | 구도 | ΔE | 미구현·오류 |
| --- | --- | --- | --- | --- |
| cab-k3-oksu | 0.972 | 0.985 | 1.6 |  |
| cab-k3-dongho | 0.989 | 0.999 | 0.9 |  |
| cab-k1-yongsan | 0.988 | 0.998 | 0.8 |  |
| cab-k2-gangnam | 0.966 | 0.969 | 1.5 |  |
| cab-k4-namtaeryeong | 0.986 | 0.993 | 0.9 |  |
| cab-k5-tunnel | 0.986 | 0.992 | 0.9 |  |
| cab-k7-night | 0.989 | 0.998 | 0.8 |  |
| cab-k9-gaehwa | 0.976 | 0.989 | 1.1 |  |
| cab-kd-sari | 0.988 | 0.997 | 0.8 |  |
| cab-ke-arex | 0.989 | 0.998 | 0.7 |  |
| cab-left-k3 | 0.979 | 0.991 | 1.1 |  |
| cab-desk-k3 | 0.986 | 0.997 | 0.9 |  |
| front-oksu | 0.954 | 0.967 | 2.3 |  |
| front-dongho-rain | 0.990 | 0.998 | 0.7 |  |
| front-hangang | 0.986 | 0.999 | 0.8 |  |
| front-noryangjin | 0.989 | 0.997 | 0.9 |  |
| front-namyeong | 0.965 | 0.983 | 1.2 |  |
| front-guro | 0.989 | 0.998 | 0.9 |  |
| front-cheongdam | 0.928 | 0.941 | 3.6 |  |
| front-cheongdam-night | 0.988 | 0.998 | 0.8 |  |
| front-seongsu | 0.978 | 0.992 | 0.9 |  |
| front-hanyang | 0.985 | 0.997 | 0.6 |  |
| front-hanyang-south | 0.982 | 0.987 | 1.0 |  |
| front-tunnel-k5 | 0.977 | 0.985 | 1.3 |  |
| front-tunnel-k9 | 0.986 | 0.997 | 0.7 |  |
| front-station-gangnam | 0.948 | 0.962 | 2.2 |  |
| front-station-k7 | 0.954 | 0.958 | 2.0 |  |
| front-portal-k7 | 0.979 | 0.981 | 1.2 |  |
| front-portal-gapyeong | 0.981 | 0.989 | 1.3 |  |
| front-portal-choowol | 0.984 | 0.997 | 1.0 |  |
| front-jungang-valley | 0.984 | 0.993 | 0.8 |  |
| front-gapyeong | 0.980 | 0.979 | 1.3 |  |
| front-yeoncheon | 0.983 | 0.993 | 1.1 |  |
| front-yeoncheon-snow | 0.986 | 0.998 | 0.7 |  |
| front-choowol | 0.983 | 0.998 | 0.7 |  |
| front-gaehwa | 0.986 | 0.997 | 0.8 |  |
| front-dusk-ichon | 0.981 | 0.994 | 1.1 |  |
| front-fog-ichon | 0.982 | 0.994 | 1.0 |  |
| ext-k3-oksu | 0.937 | 0.941 | 3.1 |  |
| ext-k1-noryangjin | 0.988 | 0.998 | 0.8 |  |
| ext-k2-ttukseom | 0.909 | 0.927 | 3.7 |  |
| ext-k5-banghwa | 0.959 | 0.969 | 1.7 |  |
| ext-k7-jayang | 0.953 | 0.959 | 2.8 |  |
| ext-k7-tunnel | 0.967 | 0.970 | 1.9 |  |
| ext-k9-night | 0.987 | 0.998 | 0.8 |  |
| ext-kc-gapyeong-side | 0.980 | 0.992 | 0.9 |  |
| ext-ke-cheongna | 0.989 | 0.999 | 0.7 |  |
| ext-kg-tunnel | 0.986 | 0.998 | 0.6 |  |
| ext-kl-ui | 0.944 | 0.951 | 2.6 |  |
| drone-oksu | 0.951 | 0.956 | 3.1 |  |
| drone-hangang | 0.977 | 0.993 | 1.4 |  |
| drone-yongsan | 0.967 | 0.980 | 1.7 |  |
| drone-noryangjin | 0.931 | 0.953 | 2.8 |  |
| drone-cheongdam | 0.981 | 0.990 | 0.9 |  |
| drone-cheongdam-night | 0.988 | 0.997 | 0.8 |  |
| drone-gaehwa | 0.940 | 0.982 | 2.2 |  |
| drone-seongsu | 0.925 | 0.959 | 3.5 |  |
| drone-hanyang | 0.885 | 0.911 | 6.1 |  |
| drone-unsil | 0.955 | 0.957 | 2.6 |  |
| drone-jeongok | 0.975 | 0.994 | 1.1 |  |
| drone-seongsu-snow | 0.984 | 0.997 | 1.1 |  |
| drone-tunnel-k5 | 0.984 | 0.995 | 0.6 |  |
| free-yongsan | 0.906 | 0.869 | 4.0 |  |
| free-oksu-platform | 0.969 | 0.982 | 1.5 |  |
| free-gangnam-platform | 0.974 | 0.989 | 1.2 |  |
| glide-yeouido | 0.986 | 0.997 | 0.6 |  |
| glide-night | 0.989 | 0.995 | 1.0 |  |
| saloon-k3 | 0.966 | 0.973 | 1.3 |  |
| saloon-k2-tunnel | 0.941 | 0.933 | 2.9 |  |
| saloon-k9 | 0.963 | 0.980 | 1.4 |  |
| window-hangang | 0.975 | 0.984 | 1.3 |  |
| hud-cab-stop | 0.819 | 0.783 | 7.0 | hud |
| hud-cab-run | 0.844 | 0.789 | 5.3 | hud |
| hud-ext-brake | 0.814 | 0.774 | 7.9 | hud |
| hud-drone | 0.799 | 0.751 | 9.2 | hud |
| hud-doors | 0.809 | 0.764 | 6.8 | hud |
| menu-select-k3 | – | – | – | screen:select |
| menu-select-k9x | – | – | – | screen:select |
| menu-help | – | – | – | screen:help |
| menu-settings | – | – | – | screen:settings |
| menu-schedule | – | – | – | screen:schedule |
| menu-search | – | – | – | screen:search |
| menu-pause | – | – | – | screen:pause |
| menu-stops | – | – | – | screen:stops |
| menu-chart | – | – | – | screen:chart |
| front-dangsan | 0.983 | 0.994 | 0.9 |  |
| front-jamsil | 0.982 | 0.993 | 0.9 |  |
| front-dongjak-night | 0.990 | 0.998 | 0.8 |  |
| front-sinnae-rain-night | 0.957 | 0.961 | 2.3 |  |
| front-sunrise-kangbyeon | 0.985 | 0.996 | 0.9 |  |
| drone-guro | 0.939 | 0.949 | 2.8 |  |
| drone-guro-junction | 0.935 | 0.901 | 4.6 |  |
| drone-hangang-dusk | 0.986 | 0.997 | 1.0 |  |
| ext-kos-suseo | 0.967 | 0.977 | 1.6 |  |
| free-sindorim-platform | 0.970 | 0.985 | 1.2 |  |
| saloon-kg-seated | 0.920 | 0.913 | 3.4 |  |
| world-seongsu-west | 0.949 | 0.974 | 2.7 |  |
| world-guil | 0.974 | 0.986 | 1.2 |  |
| world-hangang-window | 0.988 | 0.999 | 0.8 |  |
| world-yeouido-park | 0.986 | 0.997 | 0.7 |  |
| world-gapyeong | 0.984 | 0.996 | 0.7 |  |
| world-konkuk-platform | 0.935 | 0.935 | 4.3 |  |
| world-hanyang-platform | 0.728 | 0.706 | 9.2 |  |
| tail-k3-oksu | 0.987 | 0.997 | 0.9 |  |
| tail-k2-seongsu | 0.979 | 0.991 | 1.1 |  |
| tail-kc-oksu-night | 0.987 | 0.998 | 0.9 |  |
| cab-kj-balgok | 0.983 | 0.994 | 0.8 |  |
| cab-kn-saetgang | 0.964 | 0.959 | 1.8 |  |
| cab-lever-p5 | 0.986 | 0.998 | 0.8 |  |
| cab-lever-b7 | 0.986 | 0.998 | 0.8 |  |
| city-ttukseom-walk | 0.934 | 0.949 | 3.5 |  |
| city-ttukseom-stop | 0.949 | 0.959 | 2.2 |  |
| city-hanyang-signal-a | 0.965 | 0.984 | 1.9 |  |
| city-hanyang-signal-b | 0.965 | 0.983 | 1.9 |  |
| city-noryangjin-bus | 0.940 | 0.952 | 2.7 |  |
| city-noryangjin-rain-night | 0.980 | 0.995 | 0.9 |  |
| city-anyang-intercity | 0.945 | 0.948 | 4.0 |  |
| city-deokso-ktx | 0.964 | 0.966 | 1.8 |  |
| city-jeongok-village | 0.980 | 0.990 | 1.4 |  |
| city-yongsan-flyover | 0.956 | 0.962 | 2.9 |  |
| city-anyang-hump | 0.945 | 0.935 | 4.3 |  |
| city-seongsu-dusk | 0.962 | 0.981 | 2.3 |  |
| city-seongsu-night | 0.980 | 0.992 | 1.6 |  |
| city-street-day | 0.947 | 0.950 | 1.8 |  |
| city-street-night | 0.977 | 0.989 | 1.0 |  |
| city-skyline-day | 0.987 | 0.998 | 0.6 |  |
| city-skyline-night | 0.989 | 0.997 | 0.8 |  |
| front-k2-gangnam-near | 0.953 | 0.958 | 2.7 |  |
| window-k2-sicheong-open | 0.969 | 0.983 | 1.6 |  |
| free-k2-sicheong-open | 0.971 | 0.987 | 1.4 |  |
| cab-k4-sadang-dusk | 0.970 | 0.979 | 1.5 |  |
| free-k5-yeouido-platform | 0.898 | 0.860 | 5.5 |  |
| free-k9-yeouido-platform | 0.938 | 0.923 | 2.3 |  |
| cab-k9x-dongjak | 0.964 | 0.968 | 1.7 |  |
| front-k9-gimpo | 0.952 | 0.954 | 2.4 |  |
| front-ke-gimpo | 0.951 | 0.954 | 2.7 |  |
| front-k9-gayang | 0.978 | 0.986 | 1.1 |  |
| free-ke-t1 | 0.928 | 0.938 | 2.9 |  |
| free-ke-t1-night | 0.933 | 0.938 | 2.8 |  |
| front-k8-namwirye | 0.905 | 0.916 | 4.6 |  |
| front-k1-deokjeong | 0.926 | 0.941 | 3.6 |  |
| front-k1-gaebong | 0.920 | 0.909 | 3.8 |  |
| drone-k2-seongsu-station-dusk | 0.981 | 0.987 | 1.6 |  |
| drone-k1-incheon | 0.944 | 0.960 | 3.4 |  |
| drone-kc-wangsimni | 0.945 | 0.951 | 3.1 |  |
| free-k1g-gwangmyeong | 0.781 | 0.854 | 3.3 |  |
| front-kh-yeoju | 0.949 | 0.957 | 2.5 |  |
| front-ka-gyeyang | 0.889 | 0.904 | 6.3 |  |
| cab-ko-seoul | 0.971 | 0.977 | 1.4 |  |
| front-kl-ui-doors | 0.925 | 0.939 | 3.0 |  |
| free-k1-terminal-riders | 0.912 | 0.899 | 6.0 |  |
| free-k1-terminal-alight | 0.896 | 0.881 | 6.1 |  |
| front-kj-balgok | 0.981 | 0.992 | 1.1 |  |
| front-kn-seowon | 0.978 | 0.983 | 1.0 |  |
| front-kk-dunjeon | 0.975 | 0.982 | 1.4 |  |
| front-kp-maglev | 0.981 | 0.991 | 1.0 |  |
| front-oryu | 0.986 | 0.995 | 1.1 |  |
| front-dongam | 0.981 | 0.989 | 1.2 |  |
| front-jeongok-morning | 0.986 | 0.998 | 0.8 |  |
| front-cast-wall | 0.980 | 0.988 | 1.1 |  |
| front-galmae-wall | 0.976 | 0.981 | 1.7 |  |
| front-portal-namwirye | 0.987 | 0.998 | 0.7 |  |
| front-saetgang | 0.986 | 0.995 | 0.6 |  |
| front-buffer-incheon | 0.954 | 0.957 | 2.4 |  |
| front-k4-seonbawi | 0.983 | 0.993 | 0.8 |  |
| front-signal-night | 0.974 | 0.989 | 1.3 |  |
| drone-dongho-truss | 0.980 | 0.991 | 1.2 |  |
| drone-portal-maseok | 0.959 | 0.977 | 1.9 |  |
| drone-noryangjin-yard | 0.948 | 0.965 | 2.7 |  |
| drone-seongsu-east | 0.930 | 0.957 | 3.2 |  |
| drone-yeongjong | 0.974 | 0.984 | 1.5 |  |
| front-ballast-rain | 0.920 | 0.923 | 4.2 |  |
| front-ballast-snow | 0.986 | 0.997 | 0.7 |  |
| cab-k1-311047 | 0.988 | 0.998 | 0.7 |  |
| ext-k1-311047 | 0.987 | 0.998 | 0.8 |  |
| cab-k1-5111 | 0.988 | 0.998 | 0.8 |  |
| ext-k1-5111 | 0.988 | 0.998 | 0.8 |  |
| cab-k1-312014 | 0.988 | 0.998 | 0.8 |  |
| ext-k1-312014 | 0.988 | 0.998 | 0.8 |  |
| front-unsil-cloudy | 0.985 | 0.996 | 0.8 |  |
| front-yeoncheon-fog | 0.986 | 0.996 | 0.9 |  |
| front-cheongdam-rain | 0.985 | 0.996 | 1.1 |  |
| front-cheongdam-snow | 0.983 | 0.995 | 1.2 |  |
| cab-dongho-rain | 0.989 | 0.999 | 0.9 |  |
| saloon-dongho-rain | 0.988 | 0.997 | 0.7 |  |
| drone-seongsu-rain-dusk | 0.986 | 0.997 | 1.0 |  |
| drone-unsil-night | 0.975 | 0.989 | 1.4 |  |
| drone-yeoncheon-snow | 0.979 | 0.998 | 0.7 |  |
| free-yeoncheon-field | 0.975 | 0.989 | 1.2 |  |
| free-dongho-water | 0.988 | 0.998 | 0.6 |  |
| free-dongho-water-night | 0.989 | 0.997 | 0.7 |  |
| free-signal-seongsu | 0.982 | 0.994 | 0.8 |  |
| free-signal-dongam-night | 0.984 | 0.995 | 1.2 |  |
| free-signal-seonbawi | 0.985 | 0.996 | 0.7 |  |
| front-dongho-dusk-snow | 0.988 | 0.998 | 0.8 |  |
| front-dongho-dusk-cloudy | 0.988 | 0.998 | 0.7 |  |
| drone-yeoncheon-dusk-fog | 0.985 | 0.997 | 0.6 |  |
| free-dongho-water-dusk | 0.989 | 0.998 | 0.6 |  |
| drone-unsil-dawn | 0.962 | 0.972 | 2.0 |  |
| city-river-yeouido | 0.988 | 0.998 | 0.8 |  |
| city-river-oksu | 0.987 | 0.996 | 1.0 |  |
| city-river-jamsil | 0.989 | 0.998 | 0.8 |  |
| city-river-sailing | 0.989 | 0.998 | 0.6 |  |
| front-kc-baekbin | 0.980 | 0.994 | 1.1 |  |
| front-kc-hangang-church | 0.977 | 0.988 | 1.4 |  |
| front-ke-yeongjong | 0.988 | 0.999 | 0.7 |  |
| front-ke-susaek | 0.983 | 0.998 | 0.7 |  |
| front-yeongdeungpo | 0.957 | 0.975 | 1.7 |  |
| drone-ke-magok | 0.980 | 0.988 | 1.1 |  |
| city-stall-cup | 0.980 | 0.984 | 2.8 |  |
| city-cafe-noryangjin | 0.868 | 0.919 | 3.1 |  |
| city-store-noryangjin | 0.988 | 0.996 | 1.2 |  |
| city-cafe-ttukseom | 0.985 | 0.995 | 1.7 |  |
| city-shops-seongsu | 0.985 | 0.991 | 2.1 |  |
| city-bikes-ttukseom | 0.915 | 0.970 | 1.6 |  |
| city-shelter-ttukseom | 0.976 | 0.993 | 1.1 |  |
| city-shelter-hanyang | 0.972 | 0.983 | 1.2 |  |
| city-busstop-noryangjin | 0.969 | 0.989 | 2.4 |  |
| walkers-k2-seongsu | 0.898 | 0.921 | 2.6 |  |
| walkers-k2-seongsu-dusk | 0.901 | 0.923 | 2.5 |  |
| city-stall-pocha | 0.963 | 0.978 | 1.8 |  |
| city-stall-cloth | 0.956 | 0.966 | 2.9 |  |
| city-stall-fruit | 0.896 | 0.915 | 2.4 |  |
| east-jayang-front | 0.920 | 0.922 | 4.1 |  |
| east-jayang-back-night | 0.958 | 0.963 | 2.3 |  |
| east-handaeap-front | 0.969 | 0.984 | 1.5 |  |
| east-handaeap-drone | 0.945 | 0.962 | 2.6 |  |
| east-handaeap-suin | 0.963 | 0.975 | 2.2 |  |
| east-dobongsan-front | 0.967 | 0.970 | 2.0 |  |
| east-jangam-drone | 0.955 | 0.973 | 2.2 |  |
| east-oksu-gyeongui | 0.873 | 0.860 | 6.6 |  |
| east-oksu-gyeongui-drone | 0.965 | 0.973 | 2.1 |  |
| east-seongsu-front | 0.946 | 0.953 | 3.2 |  |
| east-ttukseom-pool | 0.948 | 0.965 | 2.2 |  |
| east-ttukseom-pools | 0.926 | 0.975 | 3.6 |  |
| east-ttukseom-fountain | 0.984 | 0.998 | 0.9 |  |
| east-jabeolle-lane | 0.939 | 0.972 | 3.0 |  |
| east-jabeolle | 0.957 | 0.962 | 1.9 |  |
| east-ttukseom-ramps | 0.966 | 0.976 | 2.0 |  |
| east-oksu-paving | 0.986 | 0.994 | 1.4 |  |
| east-oksu-park-night | 0.982 | 0.994 | 1.3 |  |
| ext-intercity-ktx | 0.946 | 0.955 | 3.6 |  |
| ext-intercity-sancheon | 0.908 | 0.894 | 5.4 |  |
| ext-intercity-cheongryong | 0.933 | 0.934 | 3.7 |  |
| ext-intercity-eum | 0.965 | 0.976 | 2.1 |  |
| ext-intercity-mugunghwa | 0.940 | 0.949 | 2.4 |  |
| ext-intercity-itx | 0.938 | 0.949 | 4.0 |  |
| ext-intercity-mugunghwa-tail | 0.922 | 0.933 | 4.0 |  |
| cab-k1-changeover | 0.988 | 0.999 | 0.7 |  |
| cab-k1-changeover-ahead | 0.988 | 0.999 | 0.7 |  |
| cab-k4-changeover | 0.983 | 0.991 | 0.9 |  |
| cab-k4-changeover-ahead | 0.986 | 0.994 | 0.9 |  |
| bare-oksu-drone | 0.963 | 0.974 | 1.7 |  |
| car-311047 | 0.962 | 0.980 | 1.6 |  |
| car-312014 | 0.953 | 0.962 | 2.4 |  |
| car-5111 | 0.984 | 0.995 | 0.9 |  |
| empty-gangnam-platform | 0.949 | 0.958 | 2.0 |  |
| low-gapyeong-snow | 0.977 | 0.992 | 1.4 |  |
| low-dongho-drone | 0.992 | 0.998 | 0.7 |  |
| low-gangnam-ext | 0.978 | 0.990 | 1.7 |  |
| low-hanyang-rain | 0.774 | 0.744 | 14.6 |  |
| low-jayang-night | 0.992 | 0.998 | 0.7 |  |
| low-oksu-cab | 0.986 | 0.995 | 1.5 |  |
| nocars-yongsan | 0.967 | 0.980 | 1.7 |  |
| noroads-hanyang | 0.883 | 0.899 | 6.4 |  |
| run-k1-guro-back | 0.949 | 0.946 | 2.6 |  |
| run-k1-yongsan | 0.961 | 0.976 | 1.6 |  |
| run-k3-oksu | 0.954 | 0.967 | 2.3 |  |
| run-k4-changdong | 0.962 | 0.973 | 2.2 |  |
| run-k5-gangdong | 0.955 | 0.950 | 2.1 |  |
| run-k9-dongjak | 0.964 | 0.968 | 1.7 |  |
| run-k9x-yeouido | 0.949 | 0.958 | 2.4 |  |
| run-kc-deokso | 0.966 | 0.969 | 1.8 |  |
| then-empty-gangnam | 0.949 | 0.958 | 2.0 |  |
| then-crowd-gangnam | 0.946 | 0.954 | 2.0 |  |
| then-night-rain-oksu | 0.971 | 0.983 | 1.4 |  |
| then-noon-gapyeong | 0.954 | 0.959 | 2.9 |  |
| then-dusk-yongsan | 0.984 | 0.995 | 1.1 |  |
| then-low-dongho | 0.991 | 0.997 | 0.8 |  |
| then-high-gangnam | 0.962 | 0.974 | 1.9 |  |
| then-high-hanyang | 0.881 | 0.909 | 6.3 |  |
| then-terrain-hanyang | 0.885 | 0.911 | 6.1 |  |
| then-bare-hanyang | 0.929 | 0.946 | 2.4 |  |
| then-roads-oksu | 0.951 | 0.956 | 3.1 |  |
| then-noroads-oksu | 0.944 | 0.936 | 3.8 |  |
| hud-run-k9x | 0.843 | 0.791 | 5.2 | hud |
| hud-run-k1-yongsan | 0.826 | 0.789 | 7.0 | hud |
| hud-run-k3-stops | – | – | – | screen:stops |
| hud-run-k9x-chart | – | – | – | screen:chart |
| hud-then-night-oksu | 0.822 | 0.792 | 6.9 | hud |
| hud-then-low-gangnam | 0.823 | 0.778 | 7.6 | hud |
| world-banghwa-night | 0.989 | 0.997 | 0.7 |  |
| city-sign-pool | 0.980 | 0.998 | 0.8 |  |
| tgis-k1 | 0.983 | 0.997 | 0.8 |  |
| tgis-k1-311047 | 0.988 | 0.998 | 0.7 |  |
| tgis-k2 | 0.987 | 0.998 | 0.8 |  |
| tgis-k3 | 0.987 | 0.998 | 0.9 |  |
| tgis-k4 | 0.987 | 0.998 | 0.8 |  |
| tgis-k5 | 0.987 | 0.998 | 0.8 |  |
| tgis-k6 | 0.987 | 0.998 | 0.8 |  |
| tgis-k7 | 0.980 | 0.990 | 1.1 |  |
| tgis-k8 | 0.977 | 0.983 | 1.3 |  |
| tgis-k9 | 0.988 | 0.998 | 0.8 |  |
| tgis-ka | 0.988 | 0.998 | 0.8 |  |
| tgis-kb | 0.988 | 0.998 | 0.8 |  |
| tgis-kc | 0.988 | 0.998 | 0.7 |  |
| tgis-ke | 0.988 | 0.999 | 0.8 |  |
| tgis-kg | 0.988 | 0.998 | 0.8 |  |
| tgis-ko | 0.987 | 0.998 | 0.7 |  |
| join-soyosan | 0.970 | 0.980 | 1.8 |  |
| join-kwangwoon | 0.974 | 0.985 | 1.9 |  |
| join-uijeongbu | 0.984 | 0.990 | 1.4 |  |
| join-anyang | 0.979 | 0.992 | 1.4 |  |
| join-paldang | 0.990 | 0.999 | 0.9 |  |
| join-haengsin | 0.979 | 0.987 | 1.4 |  |
| portal-onam | 0.985 | 0.998 | 0.7 |  |
| portal-byeollae | 0.958 | 0.961 | 3.1 |  |
| daebang-approach | 0.980 | 0.988 | 1.3 |  |
| daebang-box | 0.980 | 0.990 | 0.8 |  |
| daebang-local | 0.939 | 0.952 | 2.5 |  |
| daebang-south | 0.966 | 0.972 | 2.0 |  |
| join-gunpo | 0.984 | 0.995 | 1.3 |  |
| join-gunpo-drone | 0.945 | 0.947 | 3.6 |  |
| yongsan-link | 0.902 | 0.919 | 5.2 |  |
| platform-magongnaru | 0.944 | 0.959 | 2.5 |  |
| platform-noryangjin | 0.983 | 0.992 | 1.1 |  |
| platform-yeongdeungpo | 0.929 | 0.929 | 3.1 |  |
| join-susaek | 0.981 | 0.991 | 1.1 |  |
| portal-onam-side | 0.962 | 0.975 | 1.5 |  |
| dip-byeollae | 0.955 | 0.963 | 1.7 |  |
| dip-songdo | 0.966 | 0.976 | 1.4 |  |
| dip-han | 0.984 | 0.995 | 0.7 |  |
| dip-gimpo | 0.986 | 0.998 | 0.6 |  |
| dip-suseo | 0.965 | 0.948 | 3.6 |  |
| dip-nokcheon | 0.969 | 0.982 | 1.4 |  |
| portal-banwol | 0.986 | 0.997 | 0.7 |  |
| portal-yeonsu | 0.978 | 0.990 | 1.1 |  |
| cut-geumjeong | 0.978 | 0.987 | 1.5 |  |
| cut-geumjeong-drone | 0.987 | 0.997 | 0.6 |  |
| derail-chase | 0.948 | 0.935 | 2.1 |  |
| derail-side | 0.967 | 0.988 | 1.0 |  |
| derail-top | 0.947 | 0.952 | 3.5 |  |
| derail-drone | 0.969 | 0.985 | 1.9 |  |
| derail-help | 0.943 | 0.970 | 2.6 |  |
| derail-tunnel | 0.982 | 0.998 | 0.7 |  |
| derail-street | 0.951 | 0.974 | 1.9 |  |
| derail-night | 0.950 | 0.953 | 4.1 |  |
| derail-cab | 0.988 | 0.998 | 0.6 |  |
| derail-saloon | 0.990 | 0.998 | 0.7 |  |
| derail-dark | 0.988 | 0.999 | 0.7 |  |
| derail-crash | 0.926 | 0.901 | 4.1 |  |
| derail-replay | 0.932 | 0.912 | 2.5 | hud |
| derail-report | 0.786 | 0.792 | 10.9 | hud |
| derail-field | 0.964 | 0.965 | 1.7 |  |
| derail-wall | 0.966 | 0.985 | 2.4 |  |
| derail-yard | 0.975 | 0.989 | 1.8 |  |
| derail-crest | 0.986 | 0.997 | 0.8 |  |
| derail-free | 0.946 | 0.959 | 2.3 | hud |
| free-k9-yeouido-spare | 0.920 | 0.918 | 3.8 |  |
| free-k9-dangsan-spare | 0.931 | 0.931 | 2.5 |  |
| front-k9-yeouido-stop | 0.951 | 0.961 | 2.3 |  |
| front-k9-bongeunsa-stop | 0.949 | 0.961 | 2.4 |  |
| free-k9-gaehwa-spare | 0.932 | 0.933 | 2.7 |  |
| drone-k9-gaehwa-platform | 0.935 | 0.983 | 2.1 |  |
| free-k9-gayang-spare | 0.960 | 0.960 | 2.1 |  |
| front-k9-songpa-stop | 0.962 | 0.969 | 1.9 |  |
| front-dangsan-in | 0.896 | 0.907 | 6.4 |  |
| free-dangsan-platform | 0.956 | 0.968 | 2.1 |  |
| free-dangsan-platform-back | 0.930 | 0.945 | 4.4 |  |
| drone-dangsan | 0.942 | 0.959 | 2.8 |  |
| world-dangsan-hall | 0.939 | 0.912 | 2.9 |  |
| world-dangsan-exits | 0.963 | 0.971 | 2.3 |  |
| world-dangsan-walk | 0.949 | 0.965 | 2.6 |  |
| world-dangsan-street | 0.980 | 0.993 | 0.9 |  |
| front-geumjeong-k4 | 0.930 | 0.939 | 3.4 |  |
| free-geumjeong-k4 | 0.914 | 0.908 | 4.2 |  |
| free-geumjeong-k4-back | 0.927 | 0.915 | 5.2 |  |
| front-geumjeong-k1 | 0.942 | 0.952 | 2.1 |  |
| free-geumjeong-k1-back | 0.932 | 0.922 | 5.1 |  |
| drone-geumjeong | 0.955 | 0.950 | 3.1 |  |
| drone-geumjeong-south | 0.948 | 0.961 | 3.3 |  |
| free-seongsu-platform | 0.917 | 0.912 | 3.6 |  |
| free-konkuk-back | 0.954 | 0.963 | 2.9 |  |
| free-k9-gimpo-b3 | 0.945 | 0.950 | 2.0 |  |
| free-k9-gimpo-b4 | 0.941 | 0.943 | 2.1 |  |
| free-ke-gimpo-b4 | 0.948 | 0.957 | 1.7 |  |
| free-ke-gimpo-b3 | 0.946 | 0.956 | 1.8 |  |
| exit-seongsu | 0.906 | 0.927 | 1.8 |  |
| exit-sindaebang | 0.957 | 0.955 | 2.0 |  |
| exit-guui | 0.956 | 0.963 | 2.3 |  |
| exit-sosa | 0.969 | 0.981 | 2.0 |  |
| exit-ichon | 0.886 | 0.920 | 7.3 |  |
| exit-daebang | 0.922 | 0.932 | 2.5 |  |
| free-nokcheon-glazing | 0.906 | 0.903 | 7.2 |  |
| free-daelim-glazing | 0.932 | 0.936 | 3.8 |  |
| free-sangnoksu-roof | 0.900 | 0.891 | 4.8 |  |
| free-sanggye-glazing | 0.916 | 0.908 | 4.0 |  |
| free-yongdap-glazing | 0.941 | 0.940 | 2.6 |  |
| free-sindap-garden | 0.937 | 0.933 | 4.0 |  |
| free-uline-beomgol | 0.920 | 0.930 | 3.8 |  |
| free-gwanggyo | 0.939 | 0.941 | 3.1 |  |
| free-forest-panel | 0.952 | 0.959 | 2.2 |  |
| free-jayang-deck | 0.905 | 0.896 | 6.1 |  |
| drone-gangbyeon | 0.949 | 0.950 | 3.2 |  |
| front-dangsan-walls | 0.980 | 0.983 | 1.3 |  |
| front-k1-cut | 0.981 | 0.992 | 1.2 |  |
| drone-guui-roof | 0.930 | 0.931 | 3.4 |  |
| drone-sangnoksu-roof | 0.950 | 0.957 | 2.7 |  |
| drone-nokcheon-roof | 0.951 | 0.965 | 2.2 |  |
| free-hanyang-platform | 0.778 | 0.635 | 16.3 |  |
| free-hanyang-hall | 0.983 | 0.995 | 0.8 |  |
| cover-baegun | 0.961 | 0.970 | 2.0 |  |
| cover-nokcheon | 0.972 | 0.984 | 1.3 |  |
| cover-songdo | 0.960 | 0.966 | 3.2 |  |
| cover-jungnang | 0.977 | 0.985 | 1.3 |  |
| ramp-wangsimni | 0.985 | 0.997 | 1.0 |  |
| ramp-wangsimni-back | 0.981 | 0.998 | 0.7 |  |
| ramp-wangsimni-drone | 0.947 | 0.956 | 3.4 |  |
| cover-han | 0.986 | 0.996 | 0.6 |  |
| cover-ydpgu | 0.941 | 0.953 | 3.4 |  |
| cover-jayang | 0.971 | 0.983 | 1.3 |  |
| cover-front-baegun | 0.906 | 0.913 | 3.6 |  |
| cover-front-yeonsu | 0.973 | 0.986 | 1.3 |  |
| cover-front-changdong | 0.973 | 0.985 | 1.6 |  |
| finish-k2-seolleung | 0.906 | 0.880 | 4.8 |  |
| finish-k2-snu | 0.918 | 0.893 | 3.5 |  |
| finish-k3-wonheung | 0.918 | 0.891 | 3.4 |  |
| finish-k3-gyodae | 0.928 | 0.917 | 3.3 |  |
| finish-k4-ssangmun | 0.925 | 0.908 | 3.3 |  |
| finish-k4-myeongdong | 0.920 | 0.904 | 3.2 |  |
| finish-k5-gwanghwamun | 0.920 | 0.898 | 3.2 |  |
| finish-k5-wangsimni | 0.932 | 0.912 | 3.1 |  |
| finish-k6-yeokchon | 0.913 | 0.885 | 3.5 |  |
| finish-k6-noksapyeong | 0.908 | 0.885 | 3.9 |  |
| finish-k7-nowon | 0.926 | 0.906 | 3.0 |  |
| finish-k7-terminal | 0.912 | 0.882 | 3.2 |  |
| finish-k8-jamsil | 0.905 | 0.879 | 5.3 |  |
| finish-k8-munjeong | 0.917 | 0.889 | 3.3 |  |
| finish-kd-hanti | 0.901 | 0.871 | 5.1 |  |
| finish-ka-imhak | 0.916 | 0.915 | 3.4 |  |
| finish-front-k5-gwanghwamun | 0.954 | 0.958 | 2.2 |  |
| finish-front-k7-terminal | 0.952 | 0.957 | 2.4 |  |
| open-kb-oryu | 0.886 | 0.863 | 5.6 |  |
| open-kb-geomam | 0.874 | 0.846 | 6.3 |  |
| open-kb-grandpark | 0.899 | 0.885 | 6.9 |  |
| open-drone-geomam | 0.950 | 0.951 | 2.7 |  |
| open-k3-jichuk | 0.885 | 0.864 | 6.4 |  |
| open-k3-hwajeong | 0.913 | 0.886 | 3.6 |  |
| open-k4-nowon | 0.888 | 0.861 | 6.9 |  |
| open-k4-surisan | 0.916 | 0.947 | 5.1 |  |
| open-k4-banwol | 0.953 | 0.965 | 2.3 |  |
| open-drone-banwol | 0.950 | 0.958 | 2.1 |  |
| open-kk-kangnam | 0.919 | 0.939 | 2.8 |  |
| open-kk-gimnyangjang | 0.887 | 0.891 | 4.7 |  |
| open-front-kk-jiseok | 0.972 | 0.977 | 1.7 |  |
| open-k2-ttukseom | 0.900 | 0.886 | 5.1 |  |
| open-k2-gangbyeon | 0.944 | 0.934 | 3.9 |  |
| open-k2-sindaebang | 0.891 | 0.868 | 6.3 |  |
| open-k2-guro | 0.889 | 0.850 | 6.3 |  |
| open-k2-hanyang | 0.835 | 0.782 | 8.4 |  |
| open-k2-seongsu | 0.933 | 0.945 | 2.9 |  |
| open-drone-guro | 0.941 | 0.950 | 3.1 |  |
| open-k7-dobongsan | 0.874 | 0.836 | 5.9 |  |
| open-k7-jangam | 0.982 | 0.998 | 0.7 |  |
| open-drone-dobongsan | 0.934 | 0.956 | 3.2 |  |
| open-drone-jangam | 0.956 | 0.973 | 2.1 |  |
| photo-kf-sangbong | 0.929 | 0.923 | 4.8 |  |
| photo-front-kf-sangbong | 0.939 | 0.941 | 2.9 |  |
| photo-drone-sangbong | 0.928 | 0.949 | 3.4 |  |
| photo-front-kf-jungnang | 0.913 | 0.911 | 5.4 |  |
| photo-front-kf-cheongpyeong | 0.926 | 0.924 | 4.8 |  |
| photo-kf-chuncheon | 0.899 | 0.859 | 5.1 |  |
| photo-kc-ilsan | 0.880 | 0.829 | 7.1 |  |
| photo-kc-yangpyeong | 0.882 | 0.840 | 7.0 |  |
| photo-front-k1-sindorim | 0.909 | 0.919 | 4.3 |  |
| photo-k1-sindorim | 0.849 | 0.822 | 6.6 |  |
| photo-drone-sindorim | 0.947 | 0.936 | 3.8 |  |
| photo-k1-jihaeng | 0.885 | 0.845 | 5.4 |  |
| photo-drone-wolgot | 0.958 | 0.966 | 1.9 |  |
| photo-drone-sorae | 0.950 | 0.942 | 3.3 |  |
| photo-drone-nonhyeon | 0.949 | 0.949 | 3.8 |  |
| photo-kd-songdo | 0.926 | 0.911 | 3.0 |  |
| photo-kd-sunae | 0.914 | 0.884 | 3.2 |  |
| photo-drone-terminal | 0.960 | 0.965 | 2.3 |  |
| photo-drone-gaehwa | 0.945 | 0.987 | 2.1 |  |
| photo-drone-gimnyangjang | 0.934 | 0.940 | 2.5 |  |
| photo-front-kos-dongtan | 0.958 | 0.964 | 1.6 |  |
| photo-kl-hwagye | 0.917 | 0.914 | 3.3 |  |
| photo-kj-uijeongbu | 0.886 | 0.873 | 5.0 |  |
| photo-k7-taereung | 0.920 | 0.898 | 3.5 |  |
| photo-k8-jamsil | 0.905 | 0.879 | 5.3 |  |
| photo-ke-gyeyang | 0.938 | 0.943 | 2.9 |  |
| photo-front-k3-daegok | 0.985 | 0.997 | 0.9 |  |
| photo-kd-wangsimni | 0.845 | 0.798 | 7.0 |  |
| photo-kc-sinwon | 0.958 | 0.965 | 2.1 |  |
| photo-k5-gangdong | 0.920 | 0.889 | 3.1 |  |
| photo-k6-saejeol | 0.929 | 0.921 | 3.2 |  |
| photo-k7-gwangmyeong | 0.919 | 0.892 | 3.0 |  |
| photo-k5-sangildong | 0.914 | 0.885 | 4.0 |  |
| photo-drone-bopyeong | 0.942 | 0.950 | 2.7 |  |
| photo-drone-jiseok | 0.973 | 0.966 | 2.2 |  |
| photo-drone-grandpark | 0.941 | 0.954 | 2.6 |  |
| photo-drone-geombawi | 0.955 | 0.967 | 2.4 |  |
| photo-ka-gyulhyeon | 0.877 | 0.844 | 6.7 |  |
| cut-namwirye | 0.968 | 0.980 | 1.6 |  |
| cut-sinhyeon | 0.972 | 0.989 | 1.4 |  |
| cut-onam | 0.975 | 0.993 | 1.1 |  |
| cut-wangsimni | 0.950 | 0.956 | 3.1 |  |
| cut-geombawi | 0.961 | 0.978 | 2.1 |  |
| cut-namwirye-cab | 0.984 | 0.993 | 1.0 |  |
| cut-dangsan-cab | 0.913 | 0.903 | 3.8 |  |
| cut-sillim | 0.984 | 0.996 | 0.9 |  |
| cut-konkuk | 0.983 | 0.994 | 1.0 |  |
| cut-ydpgu-drone | 0.929 | 0.933 | 4.1 |  |
| mouth-airport | 0.979 | 0.993 | 0.8 |  |
| mouth-dangsan | 0.971 | 0.977 | 2.1 |  |
| mouth-onam | 0.970 | 0.988 | 1.1 |  |
| mouth-park | 0.977 | 0.993 | 1.0 |  |
| mouth-sinhyeon | 0.976 | 0.994 | 1.0 |  |
<!-- /metrics:native -->

#### 웹 장면 실행의 포즈별 값

<!-- metrics:app -->
공통 포즈 175개의 평균

| 결과 | Metal 커밋 | 측정 포즈 | SSIM | 구도 | ΔE |
| --- | --- | ---: | ---: | ---: | ---: |
| cycle-2-app | 6a9e518 | 175 | 0.977 | 0.981 | 1.09 |
| cycle-3-app | 83ceb05 | 185 | 0.983 | 0.993 | 0.94 |

포즈별 값은 cycle-3-app, 괄호는 cycle-2-app 대비 변화다. `새`는 처음 측정했거나 포즈를 고쳐 비교할 수 없는 항목이다.

| 포즈 | SSIM | 구도 | ΔE | 미구현·오류 |
| --- | --- | --- | --- | --- |
| cab-k3-oksu | 0.990 | 0.999 | 0.8 |  |
| cab-k3-dongho | 0.990 | 0.999 | 0.8 |  |
| cab-k1-yongsan | 0.990 | 0.999 | 0.7 |  |
| cab-k2-gangnam | 0.990 | 0.999 | 0.8 |  |
| cab-k4-namtaeryeong | 0.989 | 0.999 | 0.7 |  |
| cab-k5-tunnel | 0.989 | 0.998 | 0.7 |  |
| cab-k7-night | 0.990 | 0.999 | 0.8 |  |
| cab-k9-gaehwa | 0.989 | 0.999 | 0.7 |  |
| cab-kd-sari | 0.990 (+0.012) | 0.999 (+0.019) | 0.7 (-0.2) |  |
| cab-ke-arex | 0.989 | 0.999 | 0.7 |  |
| cab-left-k3 | 0.990 | 0.999 | 0.7 |  |
| cab-desk-k3 | 0.988 | 0.998 | 0.8 |  |
| front-oksu | 0.989 | 0.999 | 0.7 |  |
| front-dongho-rain | 0.990 | 0.999 | 0.7 |  |
| front-hangang | 0.986 | 0.999 | 0.8 |  |
| front-noryangjin | 0.991 | 0.999 | 0.8 |  |
| front-namyeong | 0.990 | 0.999 | 0.8 |  |
| front-guro | 0.992 | 0.999 | 0.8 |  |
| front-cheongdam | 0.989 | 0.999 | 0.7 |  |
| front-cheongdam-night | 0.989 | 0.999 | 0.8 |  |
| front-seongsu | 0.990 | 0.999 | 0.7 |  |
| front-hanyang | 0.986 | 0.998 | 0.6 |  |
| front-hanyang-south | 0.989 (+0.001) | 0.999 (+0.001) | 0.7 |  |
| front-tunnel-k5 | 0.984 | 0.998 | 0.7 |  |
| front-tunnel-k9 | 0.986 | 0.998 | 0.7 |  |
| front-station-gangnam | 0.987 | 0.999 | 0.8 |  |
| front-station-k7 | 0.986 | 0.998 | 0.8 |  |
| front-portal-k7 | 0.989 | 0.999 | 0.8 |  |
| front-portal-gapyeong | 0.986 | 0.999 | 0.9 |  |
| front-portal-choowol | 0.986 | 0.999 | 0.8 |  |
| front-jungang-valley | 0.988 (+0.001) | 0.999 (+0.001) | 0.7 |  |
| front-gapyeong | 0.987 | 0.999 | 0.7 |  |
| front-yeoncheon | 0.989 | 0.999 | 0.8 |  |
| front-yeoncheon-snow | 0.987 | 0.999 | 0.7 |  |
| front-choowol | 0.985 | 0.998 | 0.7 |  |
| front-gaehwa | 0.986 | 0.992 | 0.9 |  |
| front-dusk-ichon | 0.987 (+0.009) | 0.999 (+0.013) | 0.8 (-0.2) |  |
| front-fog-ichon | 0.988 (+0.008) | 0.999 (+0.013) | 0.7 (-0.2) |  |
| ext-k3-oksu | 0.989 | 0.999 | 0.9 |  |
| ext-k1-noryangjin | 0.989 | 0.999 | 0.8 |  |
| ext-k2-ttukseom | 0.989 | 0.999 | 0.8 |  |
| ext-k5-banghwa | 0.988 | 0.999 | 0.9 |  |
| ext-k7-jayang | 0.989 | 0.999 | 0.7 |  |
| ext-k7-tunnel | 0.987 | 0.998 | 0.6 |  |
| ext-k9-night | 0.987 | 0.998 | 0.8 |  |
| ext-kc-gapyeong-side | 0.988 | 0.999 | 0.7 |  |
| ext-ke-cheongna | 0.989 | 0.999 | 0.7 |  |
| ext-kg-tunnel | 0.986 | 0.998 | 0.6 |  |
| ext-kl-ui | 0.988 | 0.999 | 0.9 |  |
| drone-oksu | 0.987 (+0.032) | 0.999 (+0.080) | 0.9 (-0.8) |  |
| drone-hangang | 0.988 | 0.999 | 0.9 |  |
| drone-yongsan | 0.988 (+0.011) | 0.999 (+0.015) | 0.8 (-0.1) |  |
| drone-noryangjin | 0.988 (+0.030) | 0.999 (+0.052) | 0.9 (-0.8) |  |
| drone-cheongdam | 0.987 | 0.998 | 0.6 |  |
| drone-cheongdam-night | 0.988 | 0.998 | 0.7 |  |
| drone-gaehwa | 0.985 (+0.017) | 0.999 (+0.037) | 0.8 (-0.3) |  |
| drone-seongsu | 0.991 (+0.005) | 0.999 (+0.011) | 0.8 (-0.1) |  |
| drone-hanyang | 0.985 (+0.078) | 0.999 (+0.165) | 0.9 (-2.3) |  |
| drone-unsil | 0.982 (+0.046) | 0.999 (+0.092) | 0.9 (-0.7) |  |
| drone-jeongok | 0.980 (+0.005) | 0.999 (+0.006) | 0.8 |  |
| drone-seongsu-snow | 0.989 (+0.002) | 0.999 (+0.004) | 0.6 |  |
| drone-tunnel-k5 | 0.985 | 0.997 | 0.6 |  |
| free-yongsan | 0.990 | 0.999 | 0.8 |  |
| free-oksu-platform | 0.989 | 0.999 | 0.8 |  |
| free-gangnam-platform | 0.988 | 0.999 | 0.8 |  |
| glide-yeouido | 0.988 | 0.998 | 0.6 |  |
| glide-night | 0.990 (+0.005) | 0.998 (+0.009) | 0.9 |  |
| saloon-k3 | 0.990 | 0.999 | 0.6 |  |
| saloon-k2-tunnel | 0.990 | 0.999 | 0.7 |  |
| saloon-k9 | 0.989 | 0.999 | 0.8 |  |
| window-hangang | 0.991 | 0.999 | 0.7 |  |
| hud-cab-stop | 0.837 | 0.797 | 6.3 | hud |
| hud-cab-run | 0.854 | 0.806 | 5.0 | hud |
| hud-ext-brake | 0.824 | 0.776 | 9.4 | hud |
| hud-drone | 0.806 | 0.754 | 9.2 | hud |
| hud-doors | 0.833 | 0.793 | 6.0 | hud |
| menu-select-k3 | – | – | – | screen:select |
| menu-select-k9x | – | – | – | screen:select |
| menu-help | – | – | – | screen:help |
| menu-settings | – | – | – | screen:settings |
| menu-schedule | – | – | – | screen:schedule |
| menu-search | – | – | – | screen:search |
| menu-pause | – | – | – | screen:pause |
| menu-stops | – | – | – | screen:stops |
| menu-chart | – | – | – | screen:chart |
| front-dangsan | 0.990 | 0.999 | 0.7 |  |
| front-jamsil | 0.990 | 0.999 | 0.7 |  |
| front-dongjak-night | 0.990 | 0.999 | 0.8 |  |
| front-sinnae-rain-night | 0.989 (+0.008) | 0.999 (+0.010) | 0.9 (-0.1) |  |
| front-sunrise-kangbyeon | 0.989 | 0.999 | 0.7 |  |
| drone-guro | 0.990 (+0.014) | 0.999 (+0.023) | 0.9 (-0.2) |  |
| drone-guro-junction | 0.985 (+0.021) | 0.999 (+0.034) | 0.9 (-0.3) |  |
| drone-hangang-dusk | 0.988 | 0.998 | 1.0 |  |
| ext-kos-suseo | 0.988 | 0.999 | 0.9 |  |
| free-sindorim-platform | 0.988 | 0.999 | 0.7 |  |
| saloon-kg-seated | 0.990 | 0.999 | 0.7 |  |
| world-seongsu-west | 0.988 (+0.014) | 0.999 (+0.035) | 0.8 (-0.4) |  |
| world-guil | 0.989 (+0.002) | 0.999 (+0.002) | 0.7 |  |
| world-hangang-window | 0.988 | 0.999 | 0.8 |  |
| world-yeouido-park | 0.988 (+0.001) | 0.998 (+0.001) | 0.7 |  |
| world-gapyeong | 0.987 | 0.998 | 0.7 |  |
| world-konkuk-platform | 0.988 | 0.999 | 0.8 |  |
| world-hanyang-platform | 0.986 | 0.999 | 0.8 |  |
| tail-k3-oksu | 0.989 | 0.999 | 0.8 |  |
| tail-k2-seongsu | 0.990 (+0.008) | 0.999 (+0.013) | 0.7 (-0.2) |  |
| tail-kc-oksu-night | 0.988 (+0.006) | 0.999 (+0.009) | 0.9 (-0.1) |  |
| cab-kj-balgok | 0.988 | 0.999 | 0.6 |  |
| cab-kn-saetgang | 0.988 | 0.998 | 0.6 |  |
| cab-lever-p5 | 0.986 | 0.998 | 0.8 |  |
| cab-lever-b7 | 0.986 | 0.998 | 0.8 |  |
| city-ttukseom-walk | 0.989 (+0.030) | 0.999 (+0.064) | 0.8 (-1.0) |  |
| city-ttukseom-stop | 0.986 (+0.032) | 0.999 (+0.053) | 0.8 (-1.0) |  |
| city-hanyang-signal-a | 0.989 (+0.054) | 0.999 (+0.112) | 0.8 (-1.5) |  |
| city-hanyang-signal-b | 0.989 (+0.055) | 0.999 (+0.113) | 0.8 (-1.5) |  |
| city-noryangjin-bus | 0.987 (+0.021) | 0.999 (+0.043) | 0.9 (-0.4) |  |
| city-noryangjin-rain-night | 0.989 (+0.009) | 0.998 (+0.014) | 0.8 (-0.1) |  |
| city-anyang-intercity | 0.987 (+0.048) | 0.999 (+0.104) | 0.9 (-1.3) |  |
| city-deokso-ktx | 0.989 (+0.001) | 0.999 (+0.001) | 0.8 |  |
| city-jeongok-village | 0.988 (+0.004) | 0.999 (+0.006) | 0.7 (-0.1) |  |
| city-yongsan-flyover | 0.988 (+0.023) | 0.999 (+0.054) | 0.9 (-0.7) |  |
| city-anyang-hump | 0.988 (+0.031) | 0.999 (+0.073) | 0.9 (-0.6) |  |
| city-seongsu-dusk | 0.986 (+0.014) | 0.999 (+0.033) | 0.9 (-0.4) |  |
| city-seongsu-night | 0.987 (+0.012) | 0.999 (+0.030) | 0.9 (-0.3) |  |
| city-street-day | 0.989 (+0.029) | 0.999 (+0.044) | 0.7 (-1.3) |  |
| city-street-night | 0.989 (+0.026) | 0.998 (+0.038) | 0.7 (-0.9) |  |
| city-skyline-day | 0.987 | 0.998 | 0.6 |  |
| city-skyline-night | 0.989 | 0.997 | 0.7 |  |
| front-k2-gangnam-near | 0.987 | 0.999 | 0.8 |  |
| window-k2-sicheong-open | 0.989 | 0.999 | 0.8 |  |
| free-k2-sicheong-open | 0.986 | 0.999 | 0.8 |  |
| cab-k4-sadang-dusk | 0.990 | 0.999 | 0.8 |  |
| free-k5-yeouido-platform | 0.988 | 0.999 | 0.8 |  |
| free-k9-yeouido-platform | 0.987 | 0.999 | 0.7 |  |
| cab-k9x-dongjak | 0.988 | 0.998 | 0.8 |  |
| front-k9-gimpo | 0.985 | 0.999 | 0.8 |  |
| front-ke-gimpo | 0.986 | 0.999 | 0.8 |  |
| front-k9-gayang | 0.985 | 0.998 | 0.7 |  |
| free-ke-t1 | 0.984 | 0.998 | 0.9 |  |
| free-ke-t1-night | 0.986 | 0.998 | 0.8 |  |
| front-k8-namwirye | 0.990 | 0.999 | 0.7 |  |
| front-k1-deokjeong | 0.989 | 0.999 | 0.8 |  |
| front-k1-gaebong | 0.989 | 0.999 | 0.8 |  |
| drone-k2-seongsu-station-dusk | 0.988 (+0.007) | 0.999 (+0.013) | 0.9 (-0.1) |  |
| drone-k1-incheon | 0.988 (+0.060) | 0.999 (+0.124) | 0.9 (-1.6) |  |
| drone-kc-wangsimni | 0.987 (+0.033) | 0.999 (+0.069) | 0.8 (-1.0) |  |
| free-k1g-gwangmyeong | 0.986 | 0.999 | 0.8 |  |
| front-kh-yeoju | 0.988 (+0.001) | 0.999 (+0.001) | 0.8 |  |
| front-ka-gyeyang | 0.989 (+0.001) | 0.999 (+0.001) | 0.8 |  |
| cab-ko-seoul | 0.990 | 0.999 | 0.8 |  |
| front-kl-ui-doors | 0.988 | 0.999 | 0.8 |  |
| free-k1-terminal-riders | 0.987 (+0.002) | 0.999 (+0.001) | 0.8 |  |
| free-k1-terminal-alight | 0.987 (새) | 0.999 (새) | 0.8 (새) |  |
| front-kj-balgok | 0.987 | 0.999 | 0.8 |  |
| front-kn-seowon | 0.987 | 0.998 | 0.7 |  |
| front-kk-dunjeon | 0.988 (+0.002) | 0.999 (+0.002) | 0.7 |  |
| front-kp-maglev | 0.988 (+0.006) | 0.999 (+0.011) | 0.7 (-0.1) |  |
| front-oryu | 0.992 (+0.002) | 0.999 (+0.002) | 0.9 |  |
| front-dongam | 0.990 (+0.010) | 0.999 (+0.024) | 0.8 (-0.3) |  |
| front-jeongok-morning | 0.988 | 0.999 | 0.7 |  |
| front-cast-wall | 0.988 (+0.004) | 0.999 (+0.006) | 0.6 (-0.1) |  |
| front-galmae-wall | 0.988 | 0.999 | 0.7 |  |
| front-portal-namwirye | 0.988 | 0.999 | 0.7 |  |
| front-saetgang | 0.987 | 0.997 | 0.6 |  |
| front-buffer-incheon | 0.987 | 0.999 | 0.8 |  |
| front-k4-seonbawi | 0.986 | 0.998 | 0.7 |  |
| front-signal-night | 0.986 | 0.998 | 0.8 |  |
| drone-dongho-truss | 0.988 | 0.998 | 0.9 |  |
| drone-portal-maseok | 0.980 (+0.031) | 0.999 (+0.085) | 0.9 (-1.1) |  |
| drone-noryangjin-yard | 0.987 (+0.030) | 0.999 (+0.074) | 1.0 (-0.7) |  |
| drone-seongsu-east | 0.989 (+0.020) | 0.999 (+0.050) | 0.9 (-0.8) |  |
| drone-yeongjong | 0.982 (+0.027) | 0.999 (+0.052) | 0.8 (-0.4) |  |
| front-ballast-rain | 0.988 | 0.999 | 0.9 |  |
| front-ballast-snow | 0.987 (+0.002) | 0.998 (+0.002) | 0.6 |  |
| cab-k1-311047 | 0.990 (새) | 0.999 (새) | 0.7 (새) |  |
| ext-k1-311047 | 0.988 (새) | 0.999 (새) | 0.8 (새) |  |
| cab-k1-5111 | 0.990 (새) | 0.999 (새) | 0.7 (새) |  |
| ext-k1-5111 | 0.989 (새) | 0.999 (새) | 0.8 (새) |  |
| cab-k1-312014 | 0.990 (새) | 0.999 (새) | 0.7 (새) |  |
| ext-k1-312014 | 0.989 (새) | 0.999 (새) | 0.8 (새) |  |
| front-unsil-cloudy | 0.988 (+0.015) | 0.999 (+0.032) | 0.7 (-0.4) |  |
| front-yeoncheon-fog | 0.988 | 0.998 | 0.7 |  |
| front-cheongdam-rain | 0.988 | 0.998 | 0.7 |  |
| front-cheongdam-snow | 0.988 | 0.999 | 0.7 |  |
| cab-dongho-rain | 0.990 | 0.999 | 0.9 |  |
| saloon-dongho-rain | 0.991 | 0.999 | 0.7 |  |
| drone-seongsu-rain-dusk | 0.988 (+0.003) | 0.999 (+0.007) | 0.8 (-0.1) |  |
| drone-unsil-night | 0.980 (+0.037) | 0.998 (+0.070) | 0.9 (-0.5) |  |
| drone-yeoncheon-snow | 0.979 (+0.002) | 0.998 (+0.001) | 0.6 |  |
| free-yeoncheon-field | 0.985 | 0.998 | 0.6 |  |
| free-dongho-water | 0.989 | 0.998 | 0.6 |  |
| free-dongho-water-night | 0.989 | 0.997 | 0.7 |  |
| free-signal-seongsu | 0.990 (새) | 0.999 (새) | 0.7 (새) |  |
| free-signal-dongam-night | 0.989 (새) | 0.999 (새) | 0.8 (새) |  |
| free-signal-seonbawi | 0.984 (새) | 0.998 (새) | 0.7 (새) |  |
<!-- /metrics:app -->

### 이전의 손이식 장면 (지움)

사진을 보고 따로 만들었던 장면의 마지막 측정이다. 지금의 이식 장면과 무관하다.

<!-- metrics -->
공통 포즈 99개의 평균

| 결과 | Metal 커밋 | 측정 포즈 | SSIM | 구도 | ΔE |
| --- | --- | ---: | ---: | ---: | ---: |
| baseline | 97ec41e+변경 | 99 | 0.384 | 0.289 | 21.32 |
| cycle-1 | 4547ecd | 106 | 0.384 | 0.289 | 21.32 |
| cycle-2 | 6401b1f | 180 | 0.384 | 0.289 | 21.32 |
| cycle-3 | 83ceb05 | 190 | 0.384 | 0.289 | 21.32 |

포즈별 값은 cycle-3, 괄호는 baseline 대비 변화다. `새`는 처음 측정했거나 포즈를 고쳐 비교할 수 없는 항목이다.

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
| menu-select-k3 | 0.267 | 0.099 | 30.3 |  |
| menu-select-k9x | 0.354 | 0.173 | 21.0 |  |
| menu-help | 0.374 | 0.218 | 24.6 |  |
| menu-settings | – | – | – | screen:settings |
| menu-schedule | – | – | – | screen:schedule |
| menu-search | – | – | – | screen:search |
| menu-pause | 0.505 | 0.280 | 19.5 |  |
| menu-stops | – | – | – | screen:stops |
| menu-chart | 0.426 | 0.192 | 15.6 |  |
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
| city-ttukseom-walk | 0.305 (새) | 0.293 (새) | 19.0 (새) |  |
| city-ttukseom-stop | 0.430 (새) | 0.292 (새) | 17.0 (새) |  |
| city-hanyang-signal-a | 0.314 (새) | 0.222 (새) | 21.9 (새) |  |
| city-hanyang-signal-b | 0.317 (새) | 0.222 (새) | 21.9 (새) |  |
| city-noryangjin-bus | 0.270 (새) | 0.286 (새) | 19.0 (새) |  |
| city-noryangjin-rain-night | 0.594 (새) | 0.513 (새) | 13.1 (새) | weather:rain |
| city-anyang-intercity | 0.284 (새) | 0.279 (새) | 18.7 (새) |  |
| city-deokso-ktx | 0.327 (새) | 0.224 (새) | 25.0 (새) |  |
| city-jeongok-village | 0.546 (새) | 0.475 (새) | 14.0 (새) |  |
| city-yongsan-flyover | 0.227 (새) | 0.191 (새) | 20.8 (새) |  |
| city-anyang-hump | 0.247 (새) | 0.303 (새) | 19.1 (새) |  |
| city-seongsu-dusk | 0.374 (새) | 0.302 (새) | 14.6 (새) |  |
| city-seongsu-night | 0.305 (새) | 0.199 (새) | 21.2 (새) |  |
| city-street-day | 0.398 (새) | 0.292 (새) | 16.8 (새) |  |
| city-street-night | 0.439 (새) | 0.325 (새) | 17.4 (새) |  |
| city-skyline-day | 0.817 (새) | 0.711 (새) | 12.1 (새) |  |
| city-skyline-night | 0.771 (새) | 0.724 (새) | 12.3 (새) |  |
| front-k2-gangnam-near | 0.350 (새) | 0.215 (새) | 20.4 (새) |  |
| window-k2-sicheong-open | 0.263 (새) | 0.096 (새) | 36.6 (새) | view:window |
| free-k2-sicheong-open | 0.362 (새) | 0.203 (새) | 27.6 (새) |  |
| cab-k4-sadang-dusk | 0.294 (새) | 0.166 (새) | 26.4 (새) |  |
| free-k5-yeouido-platform | 0.348 (새) | 0.248 (새) | 27.7 (새) |  |
| free-k9-yeouido-platform | 0.311 (새) | 0.213 (새) | 33.0 (새) |  |
| cab-k9x-dongjak | 0.323 (새) | 0.158 (새) | 25.7 (새) |  |
| front-k9-gimpo | 0.420 (새) | 0.251 (새) | 20.6 (새) |  |
| front-ke-gimpo | 0.323 (새) | 0.205 (새) | 23.3 (새) |  |
| front-k9-gayang | 0.394 (새) | 0.264 (새) | 33.2 (새) |  |
| free-ke-t1 | 0.283 (새) | 0.192 (새) | 26.5 (새) |  |
| free-ke-t1-night | 0.261 (새) | 0.141 (새) | 28.2 (새) |  |
| front-k8-namwirye | 0.267 (새) | 0.131 (새) | 23.3 (새) |  |
| front-k1-deokjeong | 0.263 (새) | 0.188 (새) | 25.0 (새) |  |
| front-k1-gaebong | 0.293 (새) | 0.242 (새) | 23.4 (새) |  |
| drone-k2-seongsu-station-dusk | 0.340 (새) | 0.231 (새) | 18.9 (새) |  |
| drone-k1-incheon | 0.352 (새) | 0.318 (새) | 18.7 (새) |  |
| drone-kc-wangsimni | 0.330 (새) | 0.276 (새) | 21.2 (새) |  |
| free-k1g-gwangmyeong | 0.416 (새) | 0.348 (새) | 24.1 (새) |  |
| front-kh-yeoju | 0.353 (새) | 0.236 (새) | 29.0 (새) |  |
| front-ka-gyeyang | 0.274 (새) | 0.139 (새) | 28.0 (새) |  |
| cab-ko-seoul | 0.299 (새) | 0.147 (새) | 22.1 (새) |  |
| front-kl-ui-doors | 0.321 (새) | 0.191 (새) | 23.0 (새) |  |
| free-k1-terminal-riders | 0.210 (새) | 0.133 (새) | 32.2 (새) |  |
| free-k1-terminal-alight | 0.210 (새) | 0.131 (새) | 31.6 (새) |  |
| front-kj-balgok | 0.340 (새) | 0.253 (새) | 22.7 (새) |  |
| front-kn-seowon | 0.373 (새) | 0.269 (새) | 22.4 (새) |  |
| front-kk-dunjeon | 0.529 (새) | 0.435 (새) | 15.8 (새) |  |
| front-kp-maglev | 0.495 (새) | 0.400 (새) | 15.0 (새) |  |
| front-oryu | 0.200 (새) | 0.163 (새) | 19.1 (새) |  |
| front-dongam | 0.350 (새) | 0.271 (새) | 19.3 (새) |  |
| front-jeongok-morning | 0.543 (새) | 0.442 (새) | 12.8 (새) |  |
| front-cast-wall | 0.597 (새) | 0.494 (새) | 16.0 (새) |  |
| front-galmae-wall | 0.457 (새) | 0.382 (새) | 16.7 (새) |  |
| front-portal-namwirye | 0.376 (새) | 0.324 (새) | 22.7 (새) |  |
| front-saetgang | 0.310 (새) | 0.227 (새) | 25.9 (새) |  |
| front-buffer-incheon | 0.439 (새) | 0.304 (새) | 22.6 (새) |  |
| front-k4-seonbawi | 0.522 (새) | 0.486 (새) | 17.9 (새) |  |
| front-signal-night | 0.501 (새) | 0.438 (새) | 16.7 (새) |  |
| drone-dongho-truss | 0.536 (새) | 0.488 (새) | 19.4 (새) |  |
| drone-portal-maseok | 0.397 (새) | 0.325 (새) | 22.4 (새) |  |
| drone-noryangjin-yard | 0.198 (새) | 0.172 (새) | 22.8 (새) |  |
| drone-seongsu-east | 0.264 (새) | 0.196 (새) | 18.2 (새) |  |
| drone-yeongjong | 0.485 (새) | 0.429 (새) | 15.3 (새) |  |
| front-ballast-rain | 0.265 (새) | 0.192 (새) | 23.4 (새) | weather:rain |
| front-ballast-snow | 0.616 (새) | 0.489 (새) | 19.5 (새) | weather:snow |
| cab-k1-311047 | 0.314 (새) | 0.194 (새) | 25.9 (새) |  |
| ext-k1-311047 | 0.330 (새) | 0.265 (새) | 22.1 (새) |  |
| cab-k1-5111 | 0.312 (새) | 0.188 (새) | 25.6 (새) |  |
| ext-k1-5111 | 0.329 (새) | 0.267 (새) | 22.7 (새) |  |
| cab-k1-312014 | 0.294 (새) | 0.175 (새) | 25.8 (새) |  |
| ext-k1-312014 | 0.336 (새) | 0.274 (새) | 21.2 (새) |  |
| front-unsil-cloudy | 0.500 (새) | 0.404 (새) | 16.1 (새) | weather:cloudy |
| front-yeoncheon-fog | 0.499 (새) | 0.424 (새) | 25.4 (새) | weather:fog |
| front-cheongdam-rain | 0.539 (새) | 0.442 (새) | 14.6 (새) | weather:rain |
| front-cheongdam-snow | 0.449 (새) | 0.353 (새) | 19.1 (새) | weather:snow |
| cab-dongho-rain | 0.324 (새) | 0.226 (새) | 26.2 (새) | weather:rain |
| saloon-dongho-rain | 0.441 (새) | 0.222 (새) | 24.8 (새) | weather:rain |
| drone-seongsu-rain-dusk | 0.296 (새) | 0.230 (새) | 26.1 (새) | weather:rain |
| drone-unsil-night | 0.424 (새) | 0.392 (새) | 14.8 (새) |  |
| drone-yeoncheon-snow | 0.468 (새) | 0.387 (새) | 46.3 (새) | weather:snow |
| free-yeoncheon-field | 0.456 (새) | 0.467 (새) | 21.5 (새) |  |
| free-dongho-water | 0.737 (새) | 0.642 (새) | 14.2 (새) |  |
| free-dongho-water-night | 0.824 (새) | 0.786 (새) | 9.8 (새) |  |
| free-signal-seongsu | 0.365 (새) | 0.278 (새) | 21.2 (새) |  |
| free-signal-dongam-night | 0.437 (새) | 0.348 (새) | 20.9 (새) |  |
| free-signal-seonbawi | 0.385 (새) | 0.316 (새) | 26.4 (새) |  |
<!-- /metrics -->

## 회차 기록

### 1회차 (2026-12-19)

- 비교 도구와 포즈, 격차 목록, iPhone·iPad 앱과 TestFlight 스크립트를 병합했다.
- `scenery.rs`와 `coach.rs`를 기능별 파일로 나눴다. 장면은 바꾸지 않는 분할이다.
- 화면이 바뀌는 수정은 후미등 추가, 무인 계통의 운전대 제거, 주간제어기 방향뿐이다. 그래서 공통 포즈의 평균 지표는 그대로다.
- 후미 전면, 무인 계통, 레버를 보는 포즈 7개를 추가했다. 한양대 승강장 포즈에서 카메라가 지면 위로 밀려나던 문제를 고쳤다.
- 검사: `cargo test --release --locked` 326개 통과(29개 제외), 전체 포즈 110개 실행 성공. 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다.

### 2회차 (2026-12-19)

- 웹 장면 렌더러, 앱 안 장면 실행, 웹 운행·화면 UI, 웹 음향 믹서, 영역별 재질 대조와 비교 포즈 74개, iOS 개발용 장면 경로, 휴대폰·태블릿 웹 조작 화면을 병합했다.
- 통합하면서 `--live`의 3D 화면이 검게 나오던 조건, 화면 밖 재생에서 강 반사와 CCTV가 갱신되지 않던 문제, 장면 묶음의 지하 카메라 위치를 고쳤다.
- 실행·패키지·배포 서명에 JIT 권한을 넣고, 앱 번들에 빠져 있던 열차 소리 구간 자료를 추가했다.
- 기존 Rust 장면의 지표는 1회차와 같다. 비교 도구에 앱 경로를 재는 `--scene app`을 추가했다.
- 검사: `cargo test --release --locked` 349개 통과(28개 제외), `npm test` 1,259개 통과, `npm run build`, 운행·장면 호스트 시험 27개, iOS Release 빌드, 터치 조작·가림 비율·비행 시점·운전실 브라우저 검사 통과. `native/core`는 바뀌지 않아 WASM 절차는 실행하지 않았다.

### 3회차 (2026-12-19)

- 앱 캔버스의 화소 읽기와 글자 폭 측정, Chrome과 맞춘 글자 굵기·기준선, 인스턴스 전송량 축소, 화면 UI의 전이·터치 조작계, 앱 전체 경로를 재는 `--live` 비교, 실제 웹 화면과 비교하는 움직임 시험, iOS 개발용 웹 게임 실행 경로를 병합했다.
- 2회차에 장면만 실행하는 경로에서 검게 나오던 보도블록이 고쳐졌다. 구도가 낮았던 다섯 포즈를 웹, 이전 결과와 나란히 놓고 확인했다.
- 조작판과 메뉴 포즈 14개를 처음으로 수치로 쟀다.
- 통합하면서 UI 합성 시험의 흐림 기댓값을 표준편차 16의 이론값으로 고쳤다. 흐림 계산은 바꾸지 않았다. 브라우저 검사 세 개에 음소거 인자를 추가했다.
- 기존 Rust 장면의 지표는 그대로다. 기본 창도 아직 이 장면이다.
- TestFlight에는 올리지 않았다. 앱 번들에 웹 장면용 자료를 넣는 작업이 병합된 뒤에 올린다.
- 검사: `cargo test --release --locked` 357개 통과(28개 제외), 운행·장면 호스트·iOS 페이지 시험 33개, `npm test` 1,259개, `npm run build`, iOS Release 빌드, 터치 조작·장애 안내·가림 비율 브라우저 검사 통과. `native/core`는 바뀌지 않아 WASM 절차는 실행하지 않았다.

### 4회차 (2026-12-19)

- 옵션 없이 여는 창을 웹 장면으로 바꿨다. 기존 Rust 장면은 `--legacy`로 연다.
- 휴대폰과 작은 창의 네이티브 조작계, iOS의 네이티브 게임 화면(아직 기본 아님), 노선을 바꿀 때 지난 장면이 메모리에 남던 문제의 수정, 이식 공통 크레이트(`seoul-port`, `seoul-canvas`, `seoul-math`)와 웹 대조 도구를 병합했다.
- 장면 지표는 3회차와 같다. 앱 전체 경로 20개 포즈는 병합을 마친 코드에서, 장면 경로 대표 포즈 29개는 그 앞 단계에서 쟀고 모두 변화가 없었다. 장면 경로 전체는 다시 재지 않아 위 표는 3회차 값이다.
- 역·선로·도시·차량 모듈의 이식은 넣지 않았다. 모두 합친 상태에서 웹 대조 시험 12개가 실패했기 때문이다(104개 통과).
- 검사: `cargo test --release --locked` 368개 통과(32개 제외), 장면 호스트·운행·iOS 페이지 시험 36개, iOS Release 빌드 통과. 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 옵션 없이 여는 실제 창은 화면에 띄워 보지 않았다.

### 5회차 (2026-12-19)

- 역, 선로, 도시, 차량, 승객, 표지, 운행, 음향, 화면 UI의 Rust 이식과 이를 바로 그리는 렌더러를 병합했다. `--native`로 JavaScript 없이 시작 화면부터 운전까지 돈다. 기본 창은 바꾸지 않았다.
- `--native` 장면을 전체 포즈로 처음 쟀다. 조작판이 없는 3D 195개의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.76이고, 웹 장면 실행 경로(3회차)와 공통인 180개의 평균은 세 자리까지 같다(ΔE는 0.76으로 같음). 중간 병합본에서 빠져 있던 마주 오는 열차의 전조등과 역 반사의 세기를 고친 결과다.
- 노선을 바꾼 뒤 지난 장면을 한 번 수거하게 했다. 성능·메모리 측정 도구와 결과를 추가했다.
- 검사: 앱 `cargo test --release --locked` 353개(30개 제외), 렌더러·화면·캔버스·운행 연결 크레이트 62개(6개 제외) 통과. 이식 크레이트(`seoul-port`)는 웹 대조를 포함해 165개(20개 제외) 통과했다. 앱 전체 경로 20개 포즈는 4회차와 같고, iOS Release 빌드와 운전 규칙 재생도 통과했다. 기준 자료의 위치를 환경 변수로 지정해야 비교하는 시험(Chrome 수학 함수 값 등)은 이번에 비교하지 않았다.
- 장면 호스트·운행·iOS 페이지 시험은 iOS 페이지의 한 항목이 부하가 높을 때 시간 초과로 실패했고, 단독으로 다시 돌려 통과했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다.
- TestFlight 내부 테스트에 macOS 2612190608과 iOS 6을 올렸고 둘 다 처리가 끝났다. 올리기 전에 macOS 번들은 샌드박스 안에서, iOS는 시뮬레이터의 실제 터치 시험으로 확인했다. 실기기에서는 확인하지 않았다.

### 6회차 (2026-12-19)

- macOS의 기본 창을 JavaScript 없이 도는 화면으로 바꿨다. 웹 코드를 실행하는 화면(`--live`)은 Cargo 기능 `web-oracle`을 켠 빌드에만 남겼다. 배포본에는 이전 화면으로 되돌리는 방법이 없다.
- 기본 창과 같은 앱 전체를 포즈에 세우는 재생 명령(`pose`, `pick`)과 비교 도구의 `--native`를 추가해 조작판과 메뉴를 처음으로 이 경로에서 Chrome과 견줬다. 이 비교에서 명령줄로 바로 출발하면 주행 중 지도에 다른 노선이 선택되어 있던 문제를 찾아 고쳤다.
- 3D 포즈를 195개에서 238개로 늘렸다. 공통 195개의 평균은 5회차와 같고 나빠진 포즈는 없다. 배경 일반열차, 교직 절환 구간, 한강공원, 정류장과 좌판이 새로 들어갔다.
- 휴대기기를 돌리면 장면이 늘어난 채 남던 iOS의 문제를 고쳤다. 시험하던 중 장면을 그리는 스레드의 스택이 512 KB라 디버그 빌드가 셰이더를 해석하다 종료되는 것을 찾아 macOS와 같은 16 MB로 늘렸다.
- 앱 시험의 수가 줄었다(353개에서 329개). 추정으로 소리를 만들던 옛 코드와 함께 시험 10개를 지웠고, 웹 코드를 실행하는 시험은 `web-oracle`을 켜야 돈다. 나머지는 이름만 바뀌었다. `web-oracle` 구성에서는 346개가 통과했다. 옛 코드를 지워 `--legacy`와 iOS의 `-SceneWeb 0` 화면은 소리가 나지 않는다.
- 검사: 앱 `cargo test --release --locked` 329개(28개 제외), 이식·렌더러·화면·캔버스·운행 연결 크레이트 실패 0(`seoul-port` 169개 통과, 20개 제외), 운전 규칙 재생, iOS Release 빌드, iPhone 시뮬레이터의 회전·터치 시험 3개 통과. 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 macOS 2612191013과 iOS 7을 올렸다.

같은 날 두 번째 묶음에서 1호선 갱구의 끊김을 고쳤다.

- 지상으로 나올 때 새 셰이더를 만들며 화면이 멈추던 것을 고쳤다. 환경맵 크기를 셰이더 상수에서 유니폼으로 바꿔 새 변형이 생기지 않게 하고, 그래도 처음 나온 셰이더는 뒤에서 만든다. 웹 장면 코드를 쓰는 화면은 건물·지형·선로를 여러 프레임에 나눠 만든다.
- 조용한 기계(M2 Pro, 부하 2~5)에서 웹 장면 코드 경로로 서울역→남영을 달린 결과, 장면 코드의 가장 긴 프레임은 99.6 ms에서 35.7 ms로, 적용과 기록은 276 ms에서 28 ms로 줄었다. CPU 합이 33 ms를 넘은 프레임은 21개에서 3개가 됐다. 한 번씩 잰 값이고 iPhone에서는 재지 않았다.
- 화면 UI의 글자 자리를 레티나 화면의 Chromium과 맞췄다. 조작판·메뉴 14개 포즈가 모두 조금씩 나아졌다. 3D 포즈 238개는 그대로다.
- 첫 묶음을 합치며 표지의 테두리 글자 그리기가 옛 코드로 되돌아갔던 것을 찾아 고쳤다. macOS 2612191013에는 이 문제가 있으며 글자 테두리가 1화소 안에서 어긋나는 정도다.
- 검사: 앱 시험 328개, 이식·렌더러·화면 크레이트와 장면 코드 시험 37개 실패 0, iPhone 시뮬레이터의 회전·갱구·터치 시험 11개 통과. 옛 iOS 화면을 지우면서 그 시험 8개도 지웠다.
- TestFlight 내부 테스트에 iOS 8과 macOS 2612191231을 올렸다. 새 샌드박스에서 처음 연 장면은 첫 그림까지 24초쯤 걸렸고, 이어서 연 장면은 2초였다.

### 7회차 (2026-12-20)

- iPhone·iPad 앱의 기본 화면을 JavaScript 없이 도는 화면으로 바꿨다. WKWebView를 쓰던 화면은 실행 인자 `-SceneWeb 1`로만 열린다. 시뮬레이터에서만 확인했고 실기기에서는 실행하지 않았다.
- 손으로 만들었던 이전 Rust 장면과 `--legacy`를 지웠다(약 7만 줄). `--capture`와 README 이미지는 이식한 장면으로 바뀌었고, 배포본의 JIT 권한과 쓰지 않는 글꼴도 뺐다.
- 첫 화면이 거기에 필요한 셰이더만 기다리게 했다. 셰이더 캐시가 빈 Mac(M2 Pro, 부하 4 안팎)에서 노선을 고른 뒤 첫 화면까지 9.5~9.9초에서 3.5~3.6초가 됐다. 목표 3초에는 아직 못 미친다. iOS에서는 조용한 상태로 재지 못했다.
- 역 반사를 섞는 비율만 바뀔 때 역 환경맵을 처음부터 다시 거르던 것을 고쳤다. 남영→서울역 구간에서 환경맵 패스가 돈 프레임이 1,345개에서 57개로 줄었다. GPU가 33 ms를 넘은 프레임은 고치기 전 두 번의 측정에서 72개와 30개, 고친 뒤 한 번의 측정에서 1개였다.
- 여러 스레드가 반투명한 색을 함께 칠할 때 CoreGraphics가 다른 색을 섞던 것과, 주행 중 화질을 바꾸면 새 셰이더가 준비될 때까지 열차가 사라지던 것을 고쳤다.
- 낮은 화질, 환경 설정, 시간표 열차, 1호선 편성 포즈 21개를 더해 3D 포즈가 259개가 됐다. 평균은 SSIM 0.988, 구도 0.999, ΔE 0.76이고 6회차와 공통인 238개의 변화는 ΔE 0.003 안쪽이다. 조작판·메뉴 14개에서는 나빠진 포즈가 없다.
- 앱 시험은 328개에서 42개로 줄었다. 대부분 지운 장면과 화면을 시험하던 것이다. 이식한 코드의 시험은 하위 크레이트에 있다.
- 검사: 앱 42개(2개 제외), 이식 크레이트 `seoul-port` 171개(21개 제외)와 그 밖의 크레이트 실패 0, 운전 규칙과 내구 주행 재생, iPhone 17 Pro와 iPad Pro 시뮬레이터의 터치·회전·갱구 시험 각 11개, `web-oracle` 구성의 앱 시험 52개 통과. 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 9와 macOS 2612191551을 올렸다.

### 8회차 (2026-12-20)

- 주행 중 역 반사의 찍기와 거르기를 네 프레임에 나눴다. 조용한 M2 Pro에서 1호선 갱구부터 다음 역까지 네 방향을 여섯 번 달린 결과 CPU와 GPU 모두 33 ms를 넘은 프레임이 없었다. iPhone에서는 재지 않았다.
- 운전대 화면이 상태가 바뀐 그 프레임에 나오게 했다(프레임 끝에서 최대 33 ms 기다림). 도로 표지의 자리를 정해진 순서로 배정해 실행마다 같은 그림이 나온다. 신호등, 보행 신호, 횡단보도 보행자와 제동등은 웹처럼 앞면만 그린다.
- 지하역에서 설정을 바꾸면 웹처럼 역 반사를 다시 찍는다. 방화대교 조명 띠에 빠져 있던 먼 다리용 안개를 넣었다.
- GPU에 올린 캔버스의 화소를 놓아 앱 힙이 120~140 MB 줄었다. 음향 큐를 닫을 때 실행 중인 콜백이 해제된 메모리를 쓸 수 있던 문제를 고쳤다.
- 단추의 색이 웹처럼 0.16초에 걸쳐 바뀐다. 합치는 동안 휴대폰에서 메뉴를 열면 호선 표지와 진행 막대가 검정이 되는 문제가 생겼고, 배포 전에 주행 비교에서 찾아 고쳤다. iOS는 기기를 돌려도 열어 둔 판을 유지한다.
- 주행 중 설정 변경 12개와 방화대교 야경 포즈를 더해 3D 포즈가 272개가 됐다. 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이다. 7회차와 공통인 포즈에서 ΔE가 나빠진 폭은 최대 0.0001이고, 낮은 화질의 드론과 야간 포즈 둘은 비교 도구가 화소 상한을 지키게 되어 0.07 좋아졌다. 장면 포즈는 휴대폰 메뉴 수정과 셰이더 목록 추가 전의 e7f56c61에서, 조작판·메뉴 14개는 최종 eb848646에서 쟀다.
- 선로 칸 대조 시험이 Node의 메모리 한도(4 GB)를 넘겨 멈춘 적이 있어, 비교 값을 버퍼 하나에 적게 했다. 적는 바이트는 같고 최대 점유는 8.2 GB에서 0.77 GB로 줄었다.
- 남은 것: 휴대폰의 알림 글이 운전대 서랍을 가리는 위치, 길게 누름이 한 프레임 늦는 것. 횡단보도 재질이 바뀐 뒤 셰이더 목록을 다시 모으지 않아 처음 보는 횡단보도 신호가 잠깐 늦게 나타날 수 있다.
- 검사: 앱과 하위 크레이트 134개(13개 제외), 이식 크레이트 `seoul-port` 177개(측정용이거나 따로 만든 자료가 필요한 시험은 제외), `web-oracle` 구성의 앱 시험 54개, 운전 규칙과 내구 주행 재생, iPhone 17 Pro와 iPad Pro 시뮬레이터 시험 각 14개 통과. `seoul-port`와 `web-oracle` 시험은 휴대폰 메뉴 수정 전의 코드에서 돌렸고 최종 코드에서 다시 돌리지 않았다. 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 10과 macOS 2612191756을 올렸다.

### 9회차 (2026-12-20)

- iOS 배포본에서 웹 페이지와 WebKit, JavaScriptCore를 뺐다. 비교용 이전 화면은 Debug 빌드에만 있고, 아카이브에 웹 코드가 있으면 업로드 스크립트가 멈춘다.
- 마우스를 쓰는 작은 Mac 창(640×400까지)에서 웹의 좁은 데스크톱 조작판을 보인다. 어느 단추로 끌어도 시점이 돌고 두 손가락으로 확대된다. Chrome과 앱에 같은 입력을 넣은 70개 사례에서 시점의 값이 같다.
- 역 검색에서 한글을 조합하다가 결과를 누르면 운전 키가 막히던 것을 고쳤다. 실제 창에서는 확인하지 않았다.
- 휴대폰의 알림을 위쪽으로 옮기고 길게 누름의 한 프레임 지연을 없앴다. 합치는 동안 진행 막대가 0.16초씩 가득 차 보이는 문제가 생겼고, 배포 전에 주행 비교에서 찾아 고쳤다.
- 음성 목록이 늦게 오는 iOS 기기에서 출발할 때 화면이 멈출 수 있던 것을 고쳤다. 시뮬레이터에서 목록이 늦는 것은 확인했지만 앱 화면에서 멈춤을 재현하지는 않았다.
- 512 KB 이상의 메모리를 시스템에서 직접 받아, 노선을 여섯 번 오간 뒤의 점유가 1.7~2.1 GB에서 1.4 GB로 줄었다(macOS). 앱이 실행하는 명령어는 1.7% 늘었다.
- 첫 화면과 화질 변경이 미리 만든 파이프라인을 버리고 다시 만들던 것을 고쳤다. 도로를 끄면 그 길의 보행자도 숨긴다.
- 성능 목표를 95% 값으로 판정했다. 갱구 33 ms는 만족, 옥수 주행 8 ms와 용산의 선로 칸 2 ms는 아직 넘는다([표](perf-native.md)).
- 3D 272개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이고 나빠진 포즈가 없다. 조작판·메뉴는 6개를 더해 20개가 됐다. 3D 포즈는 2552bc87에서, 조작판·메뉴는 최종 ab538d34에서 쟀다. 그 사이의 변경은 화면 UI, 음성, iOS 묶음과 시험 도구다.
- 검사(ab538d34): 앱과 하위 크레이트 144개, 운전 규칙과 내구 주행 재생, iPhone 17 Pro와 iPad Pro 시뮬레이터에서 Release 앱 시험 각 11개, iPhone Debug의 회전과 이전 화면 시험 4개 통과. `seoul-port` 177개는 2552bc87에서 통과했고 그 뒤 바뀐 코드가 없다.
- `web-oracle` 시험 58개 중 `a_released_scene_is_collected_on_a_worker_thread`가 한 번 실패했다. 따로 돌리면 20번에 2번 실패하고, 전체를 세 번 더 돌렸을 때는 모두 통과했다. JavaScriptCore가 쓰레기 수집을 미룰 때 실패하는 것으로 보이며 배포본에는 없는 코드다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 11과 macOS 2612191946을 올렸다.

### 10회차 (2026-12-20)

- iOS에서 통화나 알람이 소리를 가져가면 화면까지 굳던 것을 고쳤다. 운행만 일시정지하고, 소리 없이 이어서 운행할 수 있다. 시뮬레이터에 중단 알림을 보내 확인했고 실제 통화로는 확인하지 않았다.
- iPhone과 iPad에서 장면의 글자가 웹보다 가늘고 버스 행선판의 `↔`가 컬러 이모지로 나오던 것을 고쳤다. 서울남산체와 코레일체가 없는 기기의 한자와 기호도 Chrome과 같은 글꼴로 그린다. macOS의 캔버스는 바뀌지 않았다.
- iOS에서 키보드나 시간 휠이 나오면 입력란이 보이도록 대화상자와 시작 화면을 옮긴다. Mac의 역 검색란에서는 글자를 골라 복사하고 잘라낼 수 있다.
- 셰이더를 MSL 2.2로 컴파일하고 역 반사용 파이프라인을 뒤로 미뤘다. 셰이더 캐시가 빈 조용한 Mac에서 첫 화면이 3.5~3.6초에서 1.7~1.8초가 되어 목표 3초를 만족한다. iOS에서는 다시 재지 않았다.
- 운전대 화면을 명령 기록이 끝난 뒤에 받고, 초마다 다시 그리는 열차 위치 화면을 다른 스레드로 나눴다. 조용한 Mac의 옥수 주행 CPU 95% 값이 7.09 ms로 목표 8 ms를 만족하고 늦은 화면은 없다. GPU의 95%는 10.21 ms로 아직 넘는다([표](perf-native.md)).
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이다. 9회차와 공통인 272개에서 ΔE가 나빠진 폭은 최대 0.00001이다. 조작판·메뉴 20개 가운데 `menu-chart`의 ΔE가 0.04 올랐는데, 찍힌 시계의 초가 달라 옆의 단추가 밀린 것이다. 나머지는 같다.
- 검사(dfb9a4e9): 앱과 하위 크레이트 154개, `web-oracle` 구성의 앱 시험 61개, `seoul-port` 178개, 운전 규칙 재생 통과. iPhone 17 Pro와 iPad Pro 시뮬레이터에서 Release 앱 시험 각 14개, Debug의 통화 시험 각 1개, iPhone Debug의 회전과 이전 화면 시험 4개 통과. 내구 주행 재생은 d0e6acdb에서 통과했다.
- 비교용 이전 화면의 `WebSceneTests`는 바쁜 기계(1분 부하 약 500)에서 한 번 실패했고, 다시 돌린 두 번은 통과했다. 배포본에 없는 화면이다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 12와 macOS 2612192324를 올렸다.

### 11회차 (2026-12-20)

- 원점에서 28 km 넘게 떨어진 터널에서 기둥과 침목의 자기 그림자가 웹과 다른 자리에 생기던 것을 고쳤다. 인천공항2터미널로 들어가는 주행에서 웹과 다르던 163장이 0장이 됐다([주행 비교](motion.md)).
- 새로 설치한 iOS 앱의 첫 장면이 조용한 기계의 시뮬레이터에서 12.8~17.9초에서 3.1~3.9초가 됐다. 목표 3초는 조금 넘는다. 시작 화면에서 잠시 머문 뒤 출발하면 1.5~2.0초다([측정](perf-native.md)). 실기기에서는 재지 않았다.
- 시작 화면과 일시정지 메뉴의 단추를 키보드의 Tab, Enter, Space로 고르고 누를 수 있다. 역 검색의 띄어쓰기와 시각 입력란의 키도 웹과 같다([설명](port-game.md)).
- iOS에서 키보드나 시간 휠이 떠 있을 때 누른 단추가 손가락 아래에서 움직여 눌리지 않던 것을 고쳤다.
- iPhone과 iPad에서 옥수역 안내판과 환승 통로 표지의 화살표를 웹과 같은 모양으로 그린다.
- 일시정지 화면 뒤에서 도구 막대와 하늘의 경계가 흐려지는 모양을 Chrome에 맞췄다. 노선 지도를 축소할 때 바닥 그림을 줄이는 비용도 낮췄다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이다. 10회차보다 ΔE가 나빠진 폭은 최대 0.0003이고, `front-signal-night`가 0.006으로 가장 많이 좋아졌다. 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이며 나빠진 폭은 최대 0.00002다.
- 검사(bb344380): 앱과 하위 크레이트 164개, `web-oracle` 구성의 앱 시험 62개, `seoul-port` 178개, 운전 규칙과 내구 주행 재생 통과. iPhone 17 Pro와 iPad Pro 시뮬레이터에서 Release 앱 시험 각 14개, Debug의 통화 시험 각 1개, iPhone Debug의 회전과 이전 화면 시험 4개 통과. 그 뒤에 더한 것은 문서, 시험, 측정 도구뿐이다.
- 시험 도구(XCTest)가 Esc를 앱에 보내지 못해 iOS 외장 키보드의 Esc는 확인하지 못했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 13과 macOS 2612200137을 올렸다.

### 12회차 (2026-12-20)

- Tab과 Shift+Tab이 시간표와 역 검색에서 그려지지 않은 줄까지 차례로 지난다. 시각 입력란의 칸을 Delete와 Backspace로 비울 수 있고, 출발 시각을 비우면 웹처럼 현재 시각으로 출발한다. 계기판을 숨긴 뒤와 작은 창의 일시정지 메뉴에서 단추를 고르는 순서도 웹과 맞췄다([설명](port-game.md)).
- iOS의 화면 낭독기가 스크롤 밖의 요소에도 닿고, 고르면 그 자리까지 스크롤한다. 작은 iPhone에서 아래 단추에 가린 출발 시각 칸을 고르면 운행이 시작되던 것을 고쳤다. 크레이트 시험으로 확인했고 VoiceOver를 켜고 확인하지는 않았다.
- iOS에서 눌러도 듣지 않던 전체 화면 단추를 뺐다. iPhone의 웹판에도 이 단추가 없다.
- 휴대폰 조작판의 글줄 위치를 Apple의 WebKit과도 비교하는 시험을 더했다([설명](touch-ui.md)).
- README의 조작판 화면 8장과 웹 비교 이미지 2장을 현재 화면으로 바꿨다. 조작판 화면은 `native/metal/scripts/refresh-readme.sh`로 다시 찍을 수 있다. 장면 사진은 다시 찍어도 눈에 띄는 차이가 없어 그대로 두었다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이고 모든 포즈의 ΔE가 11회차와 같다. 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이며 나빠진 포즈가 없다. 3D 포즈는 c88332f7에서, 조작판·메뉴는 최종 567be01d에서 쟀다. 그 사이의 변경은 조작판과 iOS 코드뿐이고, 3D 포즈 6개를 최종 코드로 다시 재 같은 값을 얻었다.
- 11회차부터 내구 주행의 사용 중인 힙이 약 50 MB 늘어 있다. 역 반사용 셰이더 모듈을 두 벌 쥐는 것이 원인이며 다음 회차에 고친다.
- 검사(567be01d): 앱과 하위 크레이트 167개, `web-oracle` 구성의 앱 시험 62개, 운전 규칙 재생 통과. iPhone 17 Pro와 iPad Pro 시뮬레이터에서 Release 앱 시험 각 15개, Debug의 통화 시험 각 1개, iPhone Debug의 회전과 이전 화면 시험 4개 통과. `seoul-port` 178개와 내구 주행은 c88332f7에서 통과했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 14와 macOS 2612200306을 올렸다.

### 13회차 (2026-12-20)

- 11회차부터 늘어 있던 힙을 줄였다. 본 화면과 역 반사의 작업이 셰이더 모듈 하나를 나눠 쓴다([설명](native-renderer.md)). 내구 주행에서 사용 중인 힙이 394, 398, 468, 437 MB에서 345, 343, 398, 367 MB가 됐다. 10회차보다는 아직 13~15 MB 많고 그 이유는 확인하지 않았다.
- 1호선 동인천발 용산행 급행에서 iPhone 앱이 "3D 장면을 불러오지 못했습니다"를 냈다는 신고가 있었다. Mac과 시뮬레이터에서 재현하지 못했고 **원인은 모른다.** iOS 앱이 장면을 열지 못하면 오류와 패닉 문구, 메모리, 발열, 열차, 설정, GPU 한도를 경고창에 보이고 복사할 수 있게 했다([설명](ios-scene.md)). 이 급행이 평일과 휴일 시각표에서 출발하는지 보는 시험도 더했다. 시험은 고치기 전의 코드에서도 통과하므로 고장을 잡아낸 것은 아니다.
- iPad에서 창으로 쓸 때 시스템의 창 단추와 상태 막대가 로고와 주행 정보를 가리지 않는다.
- 목록에 초점이 있을 때 글자를 쳐서 고르는 동작과, 운행 중 연 시트를 닫은 뒤의 Tab 순서를 웹과 맞췄다([설명](port-game.md)).
- 화면 전체를 흐리는 덮개가 가장자리 밖을 거울처럼 이어 읽는다. `menu-pause`에서 웹과의 차이가 왼쪽, 오른쪽, 아래 가장자리는 줄고 위 가장자리는 조금 늘었다(40화소 띠의 평균 화소 차이 0.54 → 0.49, 위는 0.34 → 0.38). 이 덮개가 나오는 세 포즈의 ΔE는 0.0016 올랐다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이고 모든 포즈가 12회차와 같다. 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이다. 3D 포즈는 6e8f75a4에서, 조작판·메뉴는 최종 55fce5a9에서 쟀다. 그 사이에 그리기 코드는 바뀌지 않았고, 3D 포즈 6개를 최종 코드로 다시 재 같은 값을 얻었다.
- `menu-chart`의 ΔE는 실행마다 1.308과 1.346 사이를 오간다. 찍힌 시계의 초가 달라 옆의 단추가 밀리는 것이며, 12회차에 좋아진 0.038도 이것이다.
- 장면이 열리는 중에 앱을 떠나는 iPad 시험이 한 번 실패했다. 장면이 먼저 열려 앱이 일시정지한 것을 시험이 받지 않았다. 두 경우를 모두 받게 고쳤다.
- 검사(55fce5a9): 앱과 하위 크레이트 172개, `web-oracle` 구성의 앱 시험 64개, `seoul-port` 179개, 운전 규칙 재생 통과. iPhone 17 Pro 시뮬레이터에서 Release 앱 시험 16개, iPad Pro 11에서 17개 통과. iPad Pro의 창 시험 `testResizes`는 두 번 모두 실패했다. 기기를 가로로 돌리면 iPadOS가 창을 전체 화면으로 바꾸는데 시험은 창으로 남는다고 가정한다. 전체 화면의 배치는 정상이고, iPad Air 11에서는 통과한다. Debug의 통화 시험은 두 기기에서, 회전과 이전 화면 시험 4개는 iPhone에서 통과했다. 내구 주행은 6e8f75a4에서 통과했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 15를 올렸다. macOS는 2612200306 그대로다.

### 14회차 (2026-12-20)

- 재질의 파이프라인을 만들다 실패하면 최대 세 번 더 만들어 본다. GPU 장치를 잃으면 시스템이 알려 준 이유를 iOS의 경고창에 적는다([설명](ios-scene.md)). 컴파일러가 일시적으로 실패할 수 있다는 가정에서 넣은 대비책이다. 이번 주행에서는 다시 만든 일이 없었고, 시험은 재시도하는 순서만 확인한다. 동인천발 용산행 급행이 iPhone에서 열리지 않았다는 신고의 원인은 여전히 모른다.
- 키보드 비교 도구가 앱에서도 단추를 눌러 출발하고, 풍경의 시작 시각을 같은 단위로 비교한다.
- 위의 오류 기록을 보는 두 시험이 같은 목록을 비워 가끔 실패했다. 차례로 돌게 고친 뒤 60번 반복해 실패가 없었다. 앱의 결함은 아니다.
- 13회차에 실패한 iPad Pro의 창 시험 `testResizes`는 기기를 돌렸을 때 전체 화면이 되는 경우도 받게 고쳐 통과했다. Debug에서만 되는 시험은 Release에서 건너뛴다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이고 모든 포즈가 13회차와 같다. 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이며, 달라진 것은 시계의 초에 따라 흔들리는 `menu-chart`(ΔE +0.038)뿐이다. 실행 파일은 b94cd51d이고 그 뒤의 변경은 시험과 문서뿐이다.
- 내구 주행에서 사용 중인 힙은 346, 355, 408, 377 MB로 13회차보다 1~12 MB 많다. 다른 작업이 많은 때 한 번 잰 값이라 늘어난 것인지 판단하지 않았다. 같은 이유로 프레임 시간도 13회차와 비교하지 않는다.
- 검사: 앱과 하위 크레이트 174개, `web-oracle` 구성의 앱 시험 65개, `seoul-port` 179개, 운전 규칙과 내구 재생 통과. Release 앱 시험은 iPhone 17 Pro에서 16개, iPad Pro 11에서 18개 통과. Debug의 통화 시험은 두 기기에서, 회전 시험 2개는 두 기기에서, 이전 화면 시험 2개는 iPhone에서 통과했다.
- iPad의 화면 시험 `testDriving`이 처음 두 번은 시스템 화면이 멈추기를 60초씩 기다리다 시간을 넘겨 실패했다. 그 뒤 세 번은 모두 80~89초에 통과했다. 그때의 앱 화면은 정상이었고 원인은 확인하지 못했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- 배포하지 않았다. TestFlight에는 iOS 15와 macOS 2612200306이 그대로 있다.

### 15회차 (2026-12-20)

- iOS의 오류 경고창이 패닉을 처음 4개만 남겨, 배경 작업이 먼저 여러 번 패닉하면 장면을 멈춘 패닉이 빠질 수 있었다. 이제 앞의 2개와 마지막 4개를 남긴다. 그리기 스레드가 멈춘 경우에도 이유를 보이고 복사할 수 있다([설명](ios-scene.md)). 동인천발 용산행 급행이 iPhone에서 열리지 않았다는 신고의 원인은 여전히 모른다.
- 메뉴를 닫았을 때 운행 화면의 같은 단추로 초점이 옮겨 가던 것을 고쳐, Tab이 있던 자리에서 이어진다. 목록에서 고르려고 친 글자는 초점이 떠나면 잊는다([설명](port-game.md)).
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이고 모든 포즈의 ΔE가 14회차와 같다. 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이며, 달라진 것은 시계의 초에 따라 흔들리는 `menu-chart`와 `hud-run-k9x-chart`(ΔE −0.038)뿐이다.
- 내구 주행에서 사용 중인 힙은 336, 334, 391, 360 MB로 13회차(345, 343, 398, 367 MB)보다 적다. 14회차의 346, 355, 408, 377 MB는 실행마다 흔들리는 폭으로 본다.
- README의 Metal 이미지를 모두 다시 찍어 보았다. 눈에 띄는 차이가 없어 그대로 두었다.
- 검사(5afd94a5): 앱과 하위 크레이트 177개, `web-oracle` 구성의 앱 시험 66개, `seoul-port` 179개, 운전 규칙과 내구 재생 통과. Release 앱 시험은 iPhone 17 Pro 시뮬레이터에서 16개, iPad Pro 11에서 18개 통과. 14회차에 두 번 실패했던 iPad의 `testDriving`도 이번에는 한 번에 통과했다. Debug의 통화 시험은 두 기기에서, 회전과 이전 화면 시험 4개는 iPhone에서 통과했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 다른 작업이 많은 때 돌려 프레임 시간은 비교하지 않는다.
- TestFlight 내부 테스트에 iOS 16과 macOS 2612200757을 올렸다.

### 16회차 (2026-12-20)

- 환경 설정의 시간대와 시각이 웹처럼 창을 연 때의 값을 지키고, 시각을 비워도 설정값이 바뀌지 않는다. 목록에서 이미 고른 역을 다시 골라도 예약한 열차가 남는다. 승객 모드의 정차역 보기에서 직접 운전으로 바꾼 뒤의 Tab도 웹과 같은 곳에서 이어진다([설명](port-game.md)).
- 시간표 시트의 제목과 `자유 운행` 단추가 1화소 낮던 것을 고쳤다([설명](native-ui.md)).
- iOS에서 그리기 스레드가 멈추면 경고창을 닫을 때 시작 화면을 새로 연다. 운행은 이어지지 않는다([설명](ios-scene.md)). 스레드를 일부러 멈추는 확인은 병합 전 코드의 시뮬레이터에서만 했다. 동인천발 용산행 급행이 iPhone에서 열리지 않았다는 신고의 원인은 여전히 모른다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이고 모든 포즈의 ΔE가 15회차와 같다. 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이며, 나빠진 것은 시계가 1초 달라 흔들리는 `menu-chart`와 `hud-run-k9x-chart`(ΔE +0.038, 14회차와 같은 값)뿐이다.
- 내구 주행에서 사용 중인 힙은 335, 334, 405, 373 MB로 15회차(336, 334, 391, 360 MB)와 비슷하다.
- 검사(502db682): 앱과 하위 크레이트 179개, `web-oracle` 구성의 앱 시험 66개, `seoul-port` 179개, 운전 규칙과 내구 재생 통과. Release 앱 시험은 iPhone 17 Pro 시뮬레이터에서 16개, iPad Pro 11에서 18개 통과. Debug의 통화 시험은 두 기기에서, 회전과 이전 화면 시험 4개는 iPhone에서 통과했다. 그 뒤에 고친 iPad의 `testDrivesWithTouches`도 통과했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 다른 작업이 많은 때 돌려 프레임 시간은 비교하지 않는다.
- 배포하지 않았다. TestFlight에는 iOS 16과 macOS 2612200757이 그대로 있다.

### 17회차 (2026-12-20)

- 마우스로 누르기, 끌기, 휠을 웹과 같게 했다. 시트 바깥을 눌러도 닫히지 않고, 이름표를 누르면 그 칸으로 가며, 낮은 창에서 넘치는 일시정지 메뉴를 휠과 손가락으로 내린다. 역 검색에서 두 음절 노선의 배지를 두 줄로 그린다. 노선도에서 바꾼 출발 시각은 세워 둔 운행의 풍경을 바꾸지 않는다([설명](port-game.md)).
- 새 시드 네 개로 Chrome과 다시 견줬다(`keys.mjs --mouse`, 1,154개 상태). 운행·시점·설정·시트는 모두 같고 키보드 초점만 15개 상태에서 다르다. 설정의 스위치에서 누른 채 밖으로 끌 때와, 운행 화면이나 시작 화면의 어떤 자리를 누른 뒤의 Tab이다. 아직 고치지 않았다.
- iOS에서 시간 휠을 돌린 뒤 화면 낭독기가 옛 시각을 읽던 것을 고쳤다. 시험은 시스템 입력란의 값으로 확인했고 화면 낭독기를 켜고 듣지는 않았다.
- 휴대폰 화면의 글줄 위치를 WebKit과 견주는 도구를 더했다([설명](native-ui.md)).
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이고 모든 포즈의 ΔE가 16회차와 같다. 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이며, 달라진 것은 시계가 1초 흔들리는 `menu-chart`(ΔE -0.038)뿐이다.
- 내구 주행에서 사용 중인 힙은 337, 340, 402, 370 MB로 16회차(335, 334, 405, 373 MB)와 비슷하다.
- 검사(4d5d60df): 앱과 하위 크레이트 184개, `web-oracle` 구성의 앱 시험 66개, `seoul-port` 179개, 운전 규칙과 내구 재생 통과. Release 앱 시험은 iPhone 17 Pro 시뮬레이터에서 16개, iPad Pro 11에서 18개 통과. Debug의 통화 시험은 두 기기에서, 회전과 이전 화면 시험 4개는 iPhone에서 통과했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 다른 작업이 많은 때 돌려 프레임 시간은 비교하지 않는다.
- 동인천발 용산행 급행이 iPhone에서 열리지 않았다는 신고의 원인은 여전히 모른다.
- 배포하지 않았다. TestFlight에는 iOS 16과 macOS 2612200757이 그대로 있다.

### 18회차 (2026-12-20)

- 시각 입력란에서 고른 칸의 바탕을 Chrome과 같은 높이로 그린다. 시간표의 위아래 화살표는 목록만 밀고, 음량의 손잡이를 누르기만 하면 값이 그대로다. 일시정지 메뉴에서 소리를 바꾼 뒤의 Tab은 메뉴의 처음부터 이어진다. 도움말의 `자료 출처`는 글자만 눌린다([설명](port-game.md)).
- iOS의 화면 낭독기에 설정의 스위치는 `켬`·`끔`으로, 시각 입력란은 값이 있는 단추로 알린다. 넓은 화면의 작은 닫기 단추는 둘레 44pt까지 손가락을 받는다. 닫기 단추의 범위는 웹의 크기보다 넓힌 것이다([설명](ios-scene.md)). Apple의 접근성 검사를 시험에 더했고, 화면 낭독기를 켜고 듣지는 않았다.
- 시드 여섯 개로 Chrome과 견줬다(`keys.mjs --mouse`, 1,521개 상태). 운행·시점·설정·시트는 모두 같고 키보드 초점만 11개 상태에서 다르다. 설정의 `지형` 스위치에서 누른 채 밖으로 끌 때, 운행 화면의 한 자리를 누른 뒤의 Shift+Tab, 시트의 닫기에 초점이 있을 때 다른 곳을 누른 뒤의 테두리다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77, 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이다. 모든 포즈의 ΔE가 17회차와 같다.
- 내구 주행에서 사용 중인 힙은 337, 338, 395, 364 MB로 17회차(337, 340, 402, 370 MB)와 비슷하다.
- README의 Metal 이미지 36장을 다시 찍어 화소 차이를 쟀다. 평균 차이가 가장 큰 것도 0.21/255여서 그대로 두었다. 웹과 나란히 놓은 비교 이미지 2장은 다시 만들지 않았다.
- 검사(c5f387cb): 앱과 하위 크레이트 186개, `web-oracle` 구성의 앱 시험 66개, `seoul-port` 179개, 운전 규칙과 내구 재생 통과. Release 앱 시험은 iPhone 17 Pro 시뮬레이터에서 17개, iPad Pro 11에서 19개 통과. Debug의 통화 시험은 두 기기에서, 회전과 이전 화면 시험 4개는 iPhone에서 통과했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 다른 작업이 많은 때 돌려 프레임 시간은 비교하지 않는다.
- 동인천발 용산행 급행이 iPhone에서 열리지 않았다는 신고의 원인은 여전히 모른다.
- TestFlight 내부 테스트에 iOS 17과 macOS 2612201139를 올렸다.

### 19회차 (2026-12-20)

- **동인천발 용산행 급행이 iPhone에서 열리지 않던 원인을 찾아 고쳤다.** 셰이더 언어의 상한을 2.2로 두었는데, iOS에서는 무게중심 좌표를 2.3부터 쓸 수 있다. 그래서 실기기에서만 셰이더 컴파일이 실패했다. 10회차의 iOS 12부터 18회차의 iOS 17까지 있던 결함이고, 이 급행만이 아니라 그런 재질이 나오는 모든 장면에 해당한다. iOS의 상한을 2.3으로 올렸다([설명](native-renderer.md)). 12월 21일 실기기에서 iOS 앱 빌드 20으로 이 급행이 열리는 것을 확인했다(30회차).
- 앱의 셰이더를 실기기용으로 미리 컴파일하는 `check-msl.py`를 더했다. 302개 가운데 옛 상한에서는 96개가 신고와 같은 이유로 실패하고, 지금은 iOS와 macOS 모두 실패가 없다. 기기의 GPU용으로 바꾸는 마지막 단계는 보지 못하며, **실기기에서 열리는지는 아직 확인하지 않았다.**
- iOS에서 앱이 화면에 없는 동안 셰이더 컴파일과 환경맵 제출도 기다리게 했다. 대비책이며 그런 실패를 본 것은 아니다([설명](ios-scene.md)).
- 설정의 이름표를 누르거나 끌 때와 시트를 열 때의 키보드 초점을 웹에 맞췄다. 18회차와 같은 여섯 시드의 1,521개 상태가 모두 Chrome과 같다(18회차에는 초점 11개가 달랐다).
- 휴대폰 조작계에서 메뉴 판과 이름이 열리고 사라지는 때를 웹에 맞추고, 손가락 조작을 Chrome과 견주는 `fingers.mjs`를 더했다. 새 시드 네 개(휴대폰 세로·가로, 작은 휴대폰, 태블릿)의 1,170개 상태가 같다. 일부러 다르게 둔 것은 [설명](port-game.md)에 있다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77, 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이다. 모든 포즈의 ΔE가 18회차와 같다.
- 내구 주행에서 사용 중인 힙은 336, 340, 394, 363 MB로 18회차(337, 338, 395, 364 MB)와 비슷하다.
- 검사(0324157c): 앱과 하위 크레이트 190개, `web-oracle` 구성의 앱 시험 66개, `seoul-port` 179개, 운전 규칙과 내구 재생 통과. Release 앱 시험은 iPhone 17 Pro 시뮬레이터에서 19개, iPad Pro 11에서 21개 통과. 배포한 af48cd83은 여기에 iOS의 상한 한 줄과 개발 도구, 문서만 더한 것이다. Debug의 통화 시험은 두 기기에서, 회전과 이전 화면 시험 4개는 iPhone에서 통과했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 다른 작업이 많은 때 돌려 프레임 시간은 비교하지 않는다. README 이미지는 다시 찍지 않았다.
- TestFlight 내부 테스트에 iOS 18을 올렸다. macOS는 18회차의 2612201139가 그대로 있다. macOS의 상한 2.2는 맞는 값이라 이 결함과 관계없다.

### 20회차 (2026-12-20)

- 휴대폰에서 장면을 두 번 두드리면 시점이 처음으로 돌아가고, 지도에 두 손가락을 댔다 떼도 역을 고르지 않으며, 후진해 `정차 위치 초과`가 되어도 잡고 있던 레버를 놓지 않는다. 두드리는 시간과 거리는 휴대폰을 흉내 낸 Chrome에서 잰 값이다([설명](port-game.md)).
- iOS에서 무게중심 좌표를 읽지 않는 셰이더는 컴파일이 빠른 2.2로 만든다. 새로 설치한 첫 장면이 시뮬레이터에서 4.41초에서 3.94초로 줄었지만, 무게중심 좌표가 있는 새 iPhone에서는 이득이 없을 것으로 짐작한다([측정](native-renderer.md)).
- `check-msl.py`가 iPhone GPU용 코드까지 만들어 본다. 소스 302개와 A12, A13, A14, A17 Pro용 파이프라인 474개씩에서 실패가 없다. 도구에 없는 A18 이후는 보지 못한다. 동인천발 용산행 급행이 실기기에서 열리는지는 이때 확인하지 못했고, 12월 21일 iOS 앱 빌드 20에서 열리는 것을 확인했다(30회차).
- 손가락 비교에 시작 화면(`--menu`)과 기기 돌리기를 더했다. 여섯 시드의 1,649개 상태와, 마우스·키보드 비교 여섯 시드의 1,521개 상태가 모두 Chrome과 같다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77, 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이다. 모든 포즈의 ΔE가 19회차와 같다.
- 내구 주행에서 사용 중인 힙은 330, 330, 386, 366 MB로 19회차(336, 340, 394, 363 MB)와 비슷하다.
- 검사(1b831207): 앱과 하위 크레이트 192개, `web-oracle` 구성의 앱 시험 66개, `seoul-port` 179개, 운전 규칙과 내구 재생 통과. Release 앱 시험은 iPhone 17 Pro 시뮬레이터에서 19개, iPad Pro 11에서 21개 통과. Debug의 통화 시험은 두 기기에서, 회전과 이전 화면 시험 4개는 iPhone에서 통과했다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 다른 작업이 많은 때 돌려 프레임 시간은 비교하지 않는다. README 이미지는 다시 찍지 않았다.
- 배포하지 않았다. TestFlight에는 iOS 18과 macOS 2612201139가 그대로 있다.

### 21회차 (2026-12-21)

- 휴대폰의 목록과 시트가 손가락을 Chrome이 아니라 iPhone의 Safari처럼 따른다. 끝을 넘겨 당기기, 놓는 속도, 돌아오는 용수철, 움직이는 동안의 막대를 시뮬레이터의 웹 화면에서 재어 맞췄고, 시험이 그 기록 25개를 따라간다([값과 다른 점](port-game.md)). 실기기에서 재지는 않았다.
- iOS의 화면 낭독기에 지도를 웹과 같은 이름으로 알린다. 장면 두 번 두드리기와 지도의 두 손가락을 시뮬레이터의 실제 터치로 시험한다([설명](ios-scene.md)).
- 마우스·키보드 비교 여섯 시드의 1,521개 상태와 손가락 비교 여섯 시드의 1,649개 상태가 모두 Chrome과 같다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77, 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이다. 20회차와 같다(포즈별 ΔE 차이 0.0001 미만).
- 내구 주행에서 사용 중인 힙은 330, 338, 394, 363 MB로 20회차(330, 330, 386, 366 MB)와 비슷하다.
- README의 Metal 이미지 36장을 다시 찍어 화소 차이를 쟀다. 평균 차이가 가장 큰 것도 0.20/255여서 그대로 두었다. 웹과 나란히 놓은 비교 이미지 2장은 다시 만들지 않았다.
- 검사(72c7541f): 앱과 하위 크레이트 195개, `web-oracle` 구성의 앱 시험 66개, `seoul-port` 179개, 운전 규칙과 내구 재생 통과. Release 앱 시험은 iPhone 17 Pro 시뮬레이터에서 21개, iPad Pro 11에서 23개 통과. Debug의 통화 시험은 두 기기에서, 회전과 이전 화면 시험 4개는 iPhone에서 통과했다. `check-msl.py`는 셰이더 소스 302개와 GPU 네 종의 파이프라인 474개씩에서 실패가 없다.
- 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 다른 작업이 많은 때 돌려 프레임 시간은 비교하지 않는다. 동인천발 용산행 급행이 실기기에서 열리는지는 이때 확인하지 못했고, 12월 21일 iOS 앱 빌드 20에서 열리는 것을 확인했다(30회차).
- TestFlight 내부 테스트에 iOS 19와 macOS 2612201618을 올렸다.

### 22회차 (2026-12-21)

- 앱의 동작은 21회차에 배포한 72c7541f와 같다. 앱 소스에서는 함수와 주석의 자리만 바뀌었고, 나머지는 비교 도구와 문서다.
- `keys.mjs`가 페이지 밖에서 휠을 굴리거나, 포인터 밑에서 떠오르는 노선 단추의 테두리를 누르지 않는다([이유](port-game.md)). 고친 도구로 웹부터 다시 기록한 마우스·키보드 여섯 시드의 1,521개 상태와 손가락 여섯 시드의 1,649개 상태가 모두 Chrome과 같다.
- 3D 273개 포즈의 평균은 SSIM 0.988, 구도 0.999, ΔE 0.77이고 포즈별 ΔE는 21회차와 같다(차이 0.0001 미만). 조작판·메뉴 20개는 평균 SSIM 0.990, 구도 0.997, ΔE 0.87이며 19개가 21회차와 같다.
- `menu-chart`만 SSIM 0.990에서 0.988로, ΔE 1.31에서 1.35로 달라졌다. 화면 위 시계의 초가 02에서 01로 바뀌고 글자 폭만큼 옆 단추가 밀린 것이 전부다(웹은 00초). 재생 도구가 장면을 기다리는 동안에도 벽시계를 올려, 컴퓨터가 바쁜 정도에 따라 초가 달라진다. 앱의 결함이 아니며 도구는 아직 고치지 않았다.
- 내구 주행에서 사용 중인 힙은 335, 333, 388, 358 MB로 21회차(330, 338, 394, 363 MB)와 비슷하다.
- 검사(cda55f9b): 앱과 하위 크레이트 195개, `web-oracle` 구성의 앱 시험 66개, `seoul-port` 179개, 운전 규칙과 내구 재생 통과. `check-msl.py`는 GPU 네 종의 파이프라인 474개씩에서 실패가 없다.
- iOS 앱은 빌드하거나 시험하지 않았다(21회차의 결과를 쓴다). 웹 소스와 `native/core`는 바뀌지 않아 웹 시험과 WASM 절차도 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 다른 검사와 함께 돌려 프레임 시간은 비교하지 않는다. README 이미지는 다시 찍지 않았다.
- 배포하지 않았다. TestFlight에는 iOS 19와 macOS 2612201618이 그대로 있다.

### 23회차 (2026-12-21)

- 앱의 동작은 21회차에 배포한 72c7541f와 같다. 바뀐 것은 비교에 쓰는 재생 도구(`app/native.rs`의 `Replay`)뿐이다.
- 재생 도구가 장면을 기다리는 동안 화면 위 시계의 시각을 멈춘다. 기다린 시간만큼 초가 밀려 `menu-chart`와 `hud-run-k9x-chart`의 시계가 웹과 달랐고, 실행마다 값도 달랐다. 이제 둘 다 웹과 같은 12:00:00이며, `menu-chart`를 한꺼번에 여섯 번 실행해도 지표가 같다(SSIM 0.991, ΔE 1.30).
- 조작판·메뉴 20개의 평균은 SSIM 0.990, 구도 0.997, ΔE 0.87이다. 위의 두 포즈만 ΔE가 0.042씩 줄었고 나머지 18개는 22회차와 같다. 3D 273개 포즈도 22회차와 같다(SSIM 0.988, 구도 0.999, ΔE 0.77).
- 22회차에 기록한 웹과 다시 견준 마우스·키보드 1,521개, 손가락 1,649개 상태가 모두 같다.
- 검사(a7dd82ef): 앱과 하위 크레이트 196개, `seoul-port` 179개, `web-oracle` 구성의 앱 시험 66개, 운전 규칙 재생 통과. 앱과 하위 크레이트가 22회차보다 하나 많은 것은 `seoul-port`와 함께 빌드해 `seoul-canvas`의 시험이 하나 더 켜졌기 때문으로 보이며, 새로 쓴 시험은 없다.
- 내구 재생, `check-msl.py`, iOS 앱, 웹 시험, WASM 절차는 실행하지 않았다. 셰이더, iOS 코드, 웹 소스, `native/core`가 바뀌지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았고 README 이미지는 다시 찍지 않았다.
- 배포하지 않았다. TestFlight에는 iOS 19와 macOS 2612201618이 그대로 있다.

### 24회차 (2026-12-21)

- 앱의 동작은 21회차에 배포한 72c7541f와 같다. 그 뒤 앱 소스에서 바뀐 것은 비교에 쓰는 재생 도구의 시계와 함수의 자리뿐이다. 이번 회차에 병합할 새 코드는 없었다.
- 23회차에 검사한 a7dd82ef와 문서만 달라 포즈 비교와 조작 비교는 다시 돌리지 않았다. 지표는 23회차의 값을 쓴다(3D 273개 SSIM 0.988, 구도 0.999, ΔE 0.77, 조작판·메뉴 20개 SSIM 0.990, 구도 0.997, ΔE 0.87).
- 다른 작업이 없는 때라 프레임 시간을 다시 쟀다. 옥수 주행의 CPU 95%가 8.63 ms로 목표 8 ms를 넘는다. 20일에 잰 실행 파일도 지금은 같은 8.63 ms라 코드가 느려진 것은 아니지만, 20일의 "만족" 판정은 거둔다. 60 Hz로 보낸 2,700프레임에서 놓친 프레임은 없다([측정](perf-native.md#한가한-기계와-효율-코어)).
- 검사(c517b0f3): 앱과 하위 크레이트 196개, `seoul-port` 179개 통과, macOS Release 빌드와 실기기용 iOS Release 컴파일(서명 안 함) 통과.
- `web-oracle` 구성의 시험, 내구 재생, `check-msl.py`, iOS 시뮬레이터 시험, 웹 시험, WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았고 README 이미지는 다시 찍지 않았다.
- 앱 동작이 같아 새 빌드를 배포하지 않았다. TestFlight에는 iOS 19와 macOS 2612201618이 그대로 있다.

### 25회차 (2026-12-21)

- 옥수 주행의 CPU 95%가 8 ms를 넘던 원인을 찾아 고쳤다. 기계가 한가하면 시스템이 프레임의 3분의 1쯤을 느린 효율 코어에서 돌린다. macOS 창의 그리는 스레드에 화면 갱신의 마감을 알리니 95%가 8.78 ms에서 7.15 ms로 줄었고, 다섯 번 모두 8 ms 안이다([측정](perf-native.md#한가한-기계와-효율-코어)). GPU 95%는 10.22 ms로 그대로다. 화면 밖에서 잰 값이며 실제 창, 120 Hz 화면, 전력 소모는 재지 않았다.
- 바뀐 앱 코드는 macOS에서 창을 열 때만 실행된다(`src/app/cadence.rs`). 그리기, 조작, iOS의 동작은 21회차와 같다. 배포본의 샌드박스 검사에서 찍은 화면 네 장(3호선 옥수와 5호선 광화문의 시작 화면과 운전실)은 21회차 배포본과 화소까지 같다.
- 그래서 포즈 비교와 조작 비교는 다시 돌리지 않았다. 지표는 23회차의 값을 쓴다(3D 273개 SSIM 0.988, 구도 0.999, ΔE 0.77, 조작판·메뉴 20개 SSIM 0.990, 구도 0.997, ΔE 0.87).
- 검사(269efa67): 앱과 하위 크레이트 198개, `seoul-port` 179개 통과, macOS Release 빌드와 실기기용 iOS Release 컴파일(서명 안 함) 통과.
- `web-oracle` 구성의 시험, 내구 재생, `check-msl.py`, iOS 시뮬레이터 시험, 웹 시험, WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았고 README 이미지는 다시 찍지 않았다.
- TestFlight 내부 테스트에 macOS 2612201934를 올렸다. iOS는 동작이 같아 19를 그대로 둔다.

### 26회차 (2026-12-21)

- 병합할 새 코드가 없었다. 앱 소스는 25회차에 검사한 269efa67과 같아 시험, 포즈 비교, 조작 비교는 다시 돌리지 않았다. 지표는 23회차의 값을 쓴다.
- TestFlight에 새 충돌 보고와 스크린샷 피드백은 없다. iOS 19와 macOS 2612201934가 그대로 있다.

### 27회차 (2026-12-21)

- 웹과 앱을 함께 바꾼 사용자 요청을 넣었다. 정차 중이면 제동을 건 채로도 역전기를 바꾸고, 후진 제한은 25 km/h다. 1호선 등이 쓰는 운전대 모니터에 시각 칸이 생겼고 휴대폰 화면의 시계는 늘 보인다. 시간표 없이 고른 운행도 그날 시각표의 맞은편 열차를 만난다([설명](port-game.md)). 설정에 '옛 환승 음악' 스위치(기본 꺼짐)가 생겼고 차내 방송 문안을 운영사별 실제 문구에 맞췄다([설명](../seoul-audio.md)).
- 이번부터 바뀐 화면은 기준 배포본(4689301)과 견주면 차이가 난다. 기준과 견준 3D 273개 포즈 가운데 62개가 달라졌고 평균은 SSIM 0.980, 구도 0.989, ΔE 1.07이다. 모두 맞은편 열차의 자리가 바뀐 것이다. 조작판·메뉴 20개에서는 `menu-settings`(새 스위치)와 `menu-help`(바뀐 도움말)만 달라졌다.
- 그래서 같은 커밋의 웹을 따로 빌드해 달라진 포즈를 다시 견줬다. 3D 62개 포즈는 SSIM 0.989, 구도 0.999, ΔE 0.77로 23회차에 기준과 견준 값과 같다. 조작판·메뉴 20개는 SSIM 0.991, 구도 0.997, ΔE 0.87이고 `menu-settings`는 SSIM 0.978(23회차 0.964)이다. 남은 차이는 일부러 뺀 "홈 화면에 추가" 버튼이다.
- 같은 커밋의 웹과 견준 마우스·키보드 여섯 시드와 손가락 여섯 시드의 상태가 모두 같다.
- 검사(18aa2bc2): 웹 시험 1,261개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 377개, macOS Release 빌드, 실기기용 iOS 컴파일(서명 안 함), iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·2개 건너뜀, iPad Pro 11 23개), Debug의 웹 장면 시험과 통화 시험 통과. 배포 앱의 샌드박스 검사 통과.
- `web-oracle` 구성의 시험, 내구 재생, `check-msl.py`, WASM 절차는 실행하지 않았다. 셰이더와 `native/core`가 바뀌지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- README 화면 가운데 맞은편 열차나 길 위 차가 바뀐 8장을 다시 찍었다.
- TestFlight 내부 테스트에 iOS 20("개인 테스트" 배정)과 macOS 2612202252(배정 안 함)를 올렸고 둘 다 `VALID`다.

### 28회차 (2026-12-21)

- 병합할 새 코드가 없었다. 앱 소스는 27회차에 검사한 18aa2bc2와 같다.
- 비교의 웹 기준을 4689301에서 ba8d8e3a(18aa2bc2와 웹 소스가 같다)로 올리고 저장된 웹 화면을 모두 새로 찍었다. 27회차의 맞은편 열차 시각표, 운전대 모니터 시각, 새 설정 스위치처럼 웹과 앱을 함께 바꾼 변경이 기준에 들어가 있지 않아, 기준과 견준 지표가 앱의 차이가 아닌 이유로 떨어졌기 때문이다. 위 표는 이 회차부터 새 기준의 값이며 이전 회차의 값과 바로 견줄 수 없다.
- 새 기준과 견준 3D 273개 포즈는 SSIM 0.988, 구도 0.999, ΔE 0.77이다(27회차 옛 기준과 0.980, 0.989, 1.07). 23회차까지와 같은 수준이며, 27회차에 떨어졌던 맞은편 열차 포즈가 모두 돌아왔다. 조작판·메뉴 20개는 SSIM 0.991, 구도 0.997, ΔE 0.86이다. 위 장면 표의 282개에는 조작판 없이 장면만 그려 웹과 크게 다른 `hud-*` 9개가 들어 있어 평균(SSIM 0.983)이 낮다.
- 웹 화면을 다시 찍는 김에 비교 도구가 웹의 단추를 누른 뒤 포인터를 그 자리에 두던 것을 고쳤다(`scripts/parity/web.mjs`). 메뉴를 연 포즈는 찍기 전에 포인터를 화면 구석으로 옮긴다. `menu-chart`와 `hud-run-k9x-chart`의 "직접 운전" 단추 호버 색이 사라져 ΔE가 0.105씩 줄었다.
- 시험, 조작 비교, iOS, 배포는 하지 않았다. 앱 코드가 27회차와 같다. TestFlight에는 iOS 20과 macOS 2612202252가 그대로 있다.

### 29회차 (2026-12-21)

- 앱의 동작은 27회차에 배포한 18aa2bc2와 같다. 바뀐 것은 휴대폰 조작판의 시험 기준과 문서뿐이다.
- 휴대폰 화면에서 3D 장면이 보이는 비율은 90% 미만이면 시험이 실패하고, 주행 중 95% 미만이면 경고만 출력한다. 화면을 만져 보조 표시가 나온 동안도 90%를 검사한다. 진로 선택, 절연구간 안내, 과속 경고, 대비 증가 설정, 판이나 메뉴를 연 상태는 검사하지 않으며, 작은 화면에서는 이 가운데 일부가 90% 아래로 내려간다([값](touch-ui.md#결과)).
- 2배율 928개와 3배율 232개 화면에서 글자 위치가 모두 웹과 같다. 90% 미만은 없고 가장 낮은 값은 320×568의 90.1%다. 주행 중 95%에 못 미치는 크기는 320×568과 568×320뿐이다(가장 낮은 값 94.8%). WebKit 배치와 견준 232개도 통과했다.
- 문서에 적힌 비교 명령 두 개([터치 조작계](touch-ui.md), [화면 UI](native-ui.md)의 `ui::reference`)는 시험을 하나도 고르지 못한 채 성공으로 끝났다. 크레이트와 구성을 넣어 고쳤다.
- 검사: 앱과 하위 크레이트와 `seoul-port` 377개 통과, macOS Release 빌드 통과. 포즈 비교, 조작 비교, iOS, 웹 시험, WASM 절차는 앱 코드와 웹 소스가 같아 실행하지 않았다. 지표는 28회차의 값을 쓴다.
- 배포하지 않았다. TestFlight에는 iOS 20과 macOS 2612202252가 그대로 있다.

### 30회차 (2026-12-21)

- 동인천발 용산행 급행이 실기기의 iOS 앱 빌드 20에서 열리는 것을 확인했다. 19회차에 셰이더 언어의 상한을 2.3으로 고친 것([설명](native-renderer.md))의 결과다. 확인한 것은 이 급행이 열리는 것뿐이며, 실기기의 다른 장면, 프레임, 발열, 메모리, 소리는 여전히 확인하지 않았다.
- 병합할 새 코드가 없었다. 앱 소스는 29회차에 검사한 것과 같고, 배포한 18aa2bc2와는 시험 코드만 다르다. 시험, 포즈 비교, 조작 비교는 다시 돌리지 않았으며 지표는 28회차의 값을 쓴다.
- 배포하지 않았다. TestFlight에는 iOS 20과 macOS 2612202252가 그대로 있다. README 이미지는 27회차의 것을 쓴다.

### 31회차 (2026-12-21)

- 웹과 앱을 함께 바꾼 변경 두 가지를 넣었다. 운전실의 열차 정보 화면과 속도 표시를 편성마다 실제 차량의 것에 맞춰 새로 그렸고(근거가 사진인 편성과 추정한 편성은 [표](../seoul-tgis.md)에 구분했다), 선로를 완화곡선이 있는 선형으로 맞추고 대방역 앞에서 경부 본선이 전철 네 선로 밑을 지나게 했다([설명](../seoul-alignment.md)).
- 선형과 운전실이 거의 모든 장면에 나오므로 비교의 웹 기준을 ba8d8e3a에서 이 변경을 합친 2bb16b0f로 올리고 웹 화면을 새로 찍었다. 위 표는 새 기준의 값이다. 운전실 화면 비교 포즈 16개(`tgis-*`)가 늘었다.
- 새 기준과 견준 3D 289개 포즈는 SSIM 0.988, 구도 0.999, ΔE 0.77이다. 28회차에도 있던 273개만 보면 평균이 28회차와 같고(ΔE 0.767), SSIM이 0.0003보다 많이 떨어진 포즈는 없다. 새 운전실 화면 포즈 16개는 SSIM 0.988, 구도 0.998, ΔE 0.78이다. 위 장면 표에는 조작판 없이 그린 `hud-*` 9개가 더 들어 있어 평균이 낮다. 조작판·메뉴 20개는 SSIM 0.991, 구도 0.997, ΔE 0.86이다.
- 마우스·키보드 여섯 시드(1,521개 상태)와 손가락 여섯 시드(1,649개 상태)가 모두 웹과 같다.
- 검사: 웹 시험 1,271개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 378개, macOS Release 빌드, 실기기용 iOS 컴파일(서명 안 함), iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·2개 건너뜀, iPad Pro 11 23개), Debug의 웹 장면 시험과 통화 시험 통과. 배포 앱의 샌드박스 검사 통과.
- 새 운전실 화면은 iPhone 시뮬레이터에서도 제자리에 나온다. 화면이 작아 열차 정보의 작은 글자는 읽기 어렵다.
- 선형이 바뀌어 일부 곡선의 제한 속도도 달라졌다. 예를 들어 3호선 압구정 앞은 60에서 55 km/h, 1호선 노량진 앞은 85에서 75 km/h다. 선형을 푸는 계산이 늘었지만 노선을 여는 시간은 그대로다. 옛 선형의 실행 파일과 번갈아 다섯 번씩 재니 장면이 열리기까지의 중앙값이 1호선 신창행은 587에서 587 ms, 3호선은 487에서 449 ms다(M2 Pro, 부하 13).
- `web-oracle` 구성의 시험, 내구 재생, `check-msl.py`, WASM 절차는 실행하지 않았다. 셰이더와 `native/core`가 바뀌지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- README 화면 9장을 다시 찍었다.
- TestFlight 내부 테스트에 iOS 21("개인 테스트" 배정)과 macOS 2612210334(배정 안 함)를 올렸고 둘 다 `VALID`다.

### 32회차 (2026-12-21)

- 선로가 끊기거나 구조물과 겹친 곳을 전 계통에서 찾아 웹과 앱을 함께 고쳤다. 본선 6~10 m 앞에서 끊기던 측선을 지도의 분기 선형을 따라 본선까지 잇고, 그 자리의 담장과 방음벽을 열었다. 옆 선로 위에 서던 신호기, 거리표, 전주, 문형 기둥을 옮기고 단선 쌍굴의 반대편 갱구와 갱구 뒤로 드러난 터널 일부를 고쳤다. 4호선 별내별가람~오남의 터널은 여전히 땅 위로 드러나 있다(포즈 `portal-byeollae`). 웹도 같으며 이번에 생긴 것은 아니다.
- 겹침과 끊김을 찾는 검사 두 개(`scripts/seoul/audit-envelope.mjs`, `audit-loose-ends.mjs`)가 생겼다. 모델끼리의 겹침을 재는 것이며 실제 차량 한계의 검사는 아니다. 시간표의 114개 경로를 모두 훑은 결과 끊김은 개봉~오류동 건넘선의 27 cm 한 곳, 겹침은 42건이 남았다. 겹침은 대부분 1호선 서울 급행의 서울역~남영~용산(38건, 옆 선로에서 가장 깊은 것 1.6 m)에 있고, 나머지는 구로~가산디지털단지, 군포~당정, 9호선 송파나루~석촌이다. 승강장과 측선까지 포함한 검사는 아직 끝나지 않았다.
- 측선과 갱구가 여러 장면에 나오므로 비교의 웹 기준을 2bb16b0f에서 이 변경을 합친 aeea828d로 올리고 웹 화면을 새로 찍었다. 위 표는 새 기준의 값이다. 측선 연결부 6개, 갱구 2개, 대방역 앞 입체교차 4개의 비교 포즈(`join-*`, `portal-onam`, `portal-byeollae`, `daebang-*`)를 추가했다.
- 새 기준과 견준 3D 301개 포즈는 SSIM 0.988, 구도 0.999, ΔE 0.77이다. 31회차에도 있던 289개의 평균은 31회차와 같고, SSIM이 0.0002보다 많이 떨어진 포즈는 없다. 새 포즈 12개는 SSIM 0.988, 구도 0.999, ΔE 0.77이다. 위 장면 표에는 조작판 없이 그린 `hud-*` 등이 더 들어 있어 평균이 낮다. 조작판·메뉴 20개는 SSIM 0.991, 구도 0.997, ΔE 0.86이다.
- 마우스·키보드 여섯 시드와 손가락 여섯 시드의 상태가 모두 웹과 같다.
- 검사: 웹 시험 1,273개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 378개, macOS Release 빌드, 실기기용 iOS 컴파일(서명 안 함), iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·2개 건너뜀, iPad Pro 11 23개), Debug의 웹 장면 시험과 통화 시험 통과. 배포 앱의 샌드박스 검사 통과.
- README 화면은 다시 찍어 보니 눈에 띄게 달라진 것이 없어 그대로 두었다.
- `web-oracle` 구성의 시험, 내구 재생, `check-msl.py`, WASM 절차는 실행하지 않았다. 셰이더와 `native/core`가 바뀌지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 22("개인 테스트" 배정)와 macOS 2612210504(배정 안 함)를 올렸고 둘 다 `VALID`다.

### 33회차 (2026-12-21)

- 선로에 걸린 구조물과 끊긴 선로를 계속 고쳤다. 9호선 급행 통과역의 승강장 끝 벽, 영등포 스크린도어, 노량진 저상 승강장, 공항철도 수색 쪽 난간, 용산~남영 연결선의 상판과 난간, 4·8호선 단선 쌍굴의 옆 선로 입구다. 1호선 군포~당정에서 끊기던 선로는 분기기로 이었다. 위치별 목록은 [평면선형 문서](../seoul-alignment.md#겹침과-끊김)에 있다.
- 같은 검사로 시간표의 114개 경로를 다시 훑으니 겹침이 42건에서 3건으로 줄었다. 남은 것은 9호선 석촌 앞의 케이블 받침(0.69 m)과 구로에서 가산디지털단지로 가는 급행선의 난간 2건(1.59 m, 시각표의 열차는 지나지 않음)이다. 끊김은 개봉 분기기의 27 cm 한 곳이 그대로다. 승강장까지 포함한 검사에서는 9호선의 같은 받침과 3호선 옥수의 4 cm 이하 겹침 두 건, 구조물이 아닌 바닥 그림자판만 나왔다. 측선을 포함한 검사는 용산 연결선을 고치기 전(e3352bdd)의 결과까지만 있다. 지하 구간에는 터널이 땅 위로 드러난 곳이 약 270구간 53 km(한 방향) 남아 있다. 대부분 갱구 앞 100 m 안팎이지만 4호선 별내별가람~오남, 수인분당선 송도~인하대, 수서~복정처럼 긴 곳도 있다. 지하 선로의 높이를 역 깊이 사이의 직선으로 추정한 탓이며 웹도 같다.
- 비교의 웹 기준을 aeea828d에서 이 변경을 합친 bf8d71eb로 올리고 웹 화면을 새로 찍었다. 위 표는 새 기준의 값이다. 군포~당정 분기기, 용산 연결선, 마곡나루·노량진·영등포 승강장, 수색 쪽 측선, 오남의 옆 굴 입구를 비교 포즈 8개로 추가했다.
- 새 기준과 견준 3D 309개 포즈는 SSIM 0.988, 구도 0.999, ΔE 0.77이다. 32회차에도 있던 301개의 평균은 32회차와 같고, SSIM이 눈에 띄게 떨어진 포즈는 없다. 새 포즈 8개는 SSIM 0.989, 구도 0.999, ΔE 0.77이다. 조작판·메뉴 20개는 SSIM 0.991, 구도 0.997, ΔE 0.86이다.
- 마우스·키보드 여섯 시드와 손가락 여섯 시드의 상태가 모두 웹과 같다.
- 검사: 웹 시험 1,273개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 378개, macOS Release 빌드, 실기기용 iOS 컴파일(서명 안 함), iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·2개 건너뜀, iPad Pro 11 23개), Debug의 웹 장면 시험과 통화 시험(두 기기) 통과. 배포 앱의 샌드박스 검사 통과.
- README 화면은 다시 찍어 보니 눈에 띄게 달라진 것이 없어 그대로 두었다.
- `web-oracle` 구성의 시험, 내구 재생, `check-msl.py`, WASM 절차는 실행하지 않았다. 셰이더와 `native/core`가 바뀌지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 23("개인 테스트" 배정)과 macOS 2612210655(배정 안 함)를 올렸고 둘 다 `VALID`다.

### 34회차 (2026-12-21)

- 분기기와 공기압축기 소리를 웹과 앱에 함께 넣었다. 승강장 앞 45 m를 크게 울리던 규칙 대신 장면이 그리는 선로의 간격에서 분기기 위치를 구한다. 압축기는 주공기통 압력에 따라 돌고, 운전실 화면의 '가동' 표시도 같은 신호를 쓴다. 편성별 압축기 방식, 기동·정지 압력과 음량은 추정이다. 장면에 분기기가 없는 노선(3·5·6·8호선, 인천 1·2호선, 경전철, GTX-A)에서는 분기기 소리가 나지 않는다. 자세한 내용은 [음향 문서](../seoul-audio.md)에 있다.
- 땅 위로 드러나던 터널을 지면 아래로 내렸다. 역 깊이만 이어 정하던 지하 선로 높이에 골짜기와 강 밑의 낮은 점을 67개 역간에 넣고, 갱구 앞의 땅은 필요한 만큼만 깎고, 남는 곳에는 흙을 돋웠다. 한 방향으로 53.6 km이던 것이 15.4 km가 됐다. 남은 것은 대부분 갱구 뒤 100 m 안쪽이며 `portal-byeollae`와 `dip-nokcheon`에서 보인다. 웹도 같다. 낮은 점의 높이는 실측이 아니라 지형에 맞춘 추정이다([평면선형 문서](../seoul-alignment.md#땅-위로-드러난-터널)).
- 처음 넣은 값은 지상 구간과 다리까지 함께 낮췄다. 가평 철교가 4.4 m, 신둔도예촌 부근이 16.9 m 내려갔고 README 그림을 다시 찍다가 찾았다. 지상에서는 갱구 앞 150 m 안에서만 내려가게 고친 뒤 전 계통을 20 m 간격으로 다시 재니 지상의 하강은 최대 4.6 m이고 가평 철교는 원래 높이다. 4호선이 지하로 들어가는 금정 북쪽에서 옆 경부선 선로가 꺼지던 것도 함께 고쳤다. 이 자리의 경부선은 그림으로 확인하지 않았다.
- 고친 값으로 시간표의 114개 경로를 다시 훑은 결과는 33회차와 같이 겹침 3건, 틈 2건(개봉 분기기의 27 cm 등)이다. 측선까지 넣으면 서해선 능곡 남쪽에 측선 옆 전주 하나(0.6 m)가 더 있다.
- 비교의 웹 기준을 bf8d71eb에서 이 변경을 합친 310de5e4로 올리고 웹 화면을 새로 찍었다. 위 표는 새 기준의 값이다. 터널을 내린 자리 6개(`dip-*`)와 굴 입구와 그 안 4개(`portal-banwol`, `portal-yeonsu`, `cut-geumjeong*`)를 비교 포즈로 추가했다.
- 새 기준과 견준 3D 319개 포즈는 SSIM 0.988, 구도 0.999, ΔE 0.77이다. 33회차에도 있던 309개의 평균은 33회차와 같고, SSIM이 0.0005보다 많이 떨어진 포즈는 없다. 새 포즈 10개는 SSIM 0.984, 구도 0.998, ΔE 0.70이다. 조작판·메뉴 20개는 SSIM 0.991, 구도 0.997, ΔE 0.86이다.
- 마우스·키보드 여섯 시드와 손가락 여섯 시드의 상태가 모두 웹과 같다. 처음에는 손가락 두 시드가 어긋났다. 여러 시드를 동시에 돌리자 화면을 돌린 뒤 Chrome에 안전 여백이 들어가지 않은 채 잰 것이었다. `fingers.mjs`가 여백을 확인하게 고친 뒤 여섯 시드를 처음부터 다시 돌렸다.
- README 화면은 다시 찍어 보니 눈에 띄게 달라진 것이 없어 그대로 두었다.
- 검사: 웹 시험 1,278개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 379개, macOS Release 빌드, iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·2개 건너뜀, iPad Pro 11 23개), Debug의 웹 장면 시험(iPhone)과 통화 시험(두 기기) 통과. 배포 앱의 샌드박스 검사 통과.
- 분기기 소리의 웹·앱 대조(`sound-parity.mjs`)는 병합 전 가지에서 한 결과(조작 8개, 다른 프레임 0)이며 병합 뒤에는 다시 하지 않았다. `web-oracle` 구성의 시험, 내구 재생, `check-msl.py`, WASM 절차도 실행하지 않았다. 셰이더와 `native/core`는 바뀌지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 24("개인 테스트" 배정)와 macOS 2612210910(배정 안 함)을 올렸고 둘 다 `VALID`다. 지상 선로가 낮아지는 결함이 든 macOS 2612210806도 올라가 있으나 배정하지 않았다.

### 35회차 (2026-12-21)

- 탈선 연출을 웹과 앱에 함께 넣었다. 차량이 연결부에서 꺾이고 충격이 큰 차량은 찌그러지거나 끊어지며, 전원이 꺼지고 비상등만 남는다. 금속 충돌음과 승객의 비명, 여러 시점, 탈선 전으로 돌아가기, 긴급차량이 온 현장의 결과 창이 있다. 움직임과 파손 정도는 실제 사고의 계산이 아니라 추정으로 정한 연출이다. 식과 조작, 남은 차이는 [탈선 연출](derailment.md)에 있다.
- 비교의 웹 기준을 310de5e4에서 이 변경을 합친 61b646fb로 올리고 웹 화면을 새로 찍었다. 위 표는 새 기준의 값이다. 탈선 비교 포즈 15개(`derail-*`)를 추가했다.
- 34회차에도 있던 3D 319개 포즈는 SSIM 0.988, 구도 0.999, ΔE 0.77로 34회차와 같다. 새 장면 포즈 12개는 SSIM 0.980~0.990, 구도 0.998 이상이다. 조작판이 나오는 탈선 포즈 3개는 앱 전체로 재서 `derail-replay` 0.986, `derail-free` 0.985, `derail-report` 0.943이다. 결과 창의 차이는 앱에만 그려진 첫 버튼의 초점 테두리와 경광등이 깜빡이는 순간이다. 이 셋은 장면만 그린 표에도 있으나 조작판이 빠져 낮게 나온다. 기존 조작판·메뉴 20개는 SSIM 0.991, 구도 0.997, ΔE 0.86으로 같다.
- 마우스·키보드 여섯 시드와 손가락 여섯 시드의 상태가 모두 웹과 같다. 이 가운데 탈선이 든 것은 손가락 한 시드(37단계)뿐이라, 탈선 뒤의 시점 키, 결과로 건너뛰기, 이전으로 돌아가기, 다시 탈선하기를 순서대로 누르는 키보드 비교 셋을 더 돌렸고 모두 같다. 터치로 누르는 '이전으로 돌아가기'는 비교에 들어 있지 않다. 처음에는 되감은 자리가 어긋났는데, 비교 도구가 웹에서 되감을 상태를 저장하지 않은 탓이어서 도구를 고쳤다. 화살표를 누르고 있을 때의 시점 회전은 이 도구가 비교하지 못한다.
- 3호선 지축에서 구파발 쪽으로 출발해 계속 최대로 가속하면 제한속도 초과로 탈선해 결과 창까지 가는 것을 앱 재생으로 확인했다.
- 결과 화면을 노선과 역을 달리해 24곳에서 찍은 결과 22곳에서 긴급차량이 보인다. 1호선 덕계 출발 890 m에서는 나무에 가리고 천안 출발 600 m에서는 화면 밖에 있다. 탈선하는 순간 Mac에서 한 프레임이 120~150 ms 걸린다. 순간 목표인 33 ms를 넘는다.
- README에 탈선 화면 두 장을 넣었다. 나머지 화면은 다시 찍어 보니 눈에 띄게 달라진 것이 없어 그대로 두었다.
- 검사: 웹 시험 1,289개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 385개, macOS Release 빌드, iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·2개 건너뜀, iPad Pro 11 22개 통과), Debug의 웹 장면 시험(iPhone)과 통화 시험(두 기기) 통과. 배포 앱의 샌드박스 검사 통과. 차체 셰이더가 바뀌어 `check-msl.py`를 돌렸고 GPU 네 종의 파이프라인 474개씩에서 실패가 없다. iPad에서는 접근성 시험이 일시정지 화면에서 이름 없는 요소 2개로 한 번 실패했으나, 같은 실행 파일로 세 번 다시 돌려 모두 통과했다. 원인은 확인하지 못했다.
- 시뮬레이터 시험에는 탈선이 들어 있지 않다. iPhone에서 탈선하는 순간의 프레임 시간, `web-oracle` 구성의 시험, 내구 재생, 병합 뒤의 소리 대조, WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리도 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 25("개인 테스트" 배정)와 macOS 2612211147(배정 안 함)을 올렸고 둘 다 `VALID`다.

### 36회차 (2026-12-21)

- 9호선 1·2단계 역(개화~종합운동장)의 승강장을 8량 길이인 165 m로 늘렸다. 6량 열차는 같은 자리에 서고, 남는 칸에는 열리지 않는 안전문과 체인이 있다. 체인의 모양과 도면이 없는 역의 길이는 추정이다. 근거와 추정은 [9호선 8량 승강장](../seoul-line9-platforms.md)에 나눠 적었다.
- 탈선 화면의 비행 버튼 7개와 시점 초기화 버튼에 화면 낭독용 이름을 붙였다.
- 비교의 웹 기준을 61b646fb에서 905f5ef3으로 올리고 웹 화면을 새로 찍었다. 위 표는 새 기준의 값이다. 9호선 승강장 포즈 8개(`@k9-eight`)를 추가했다. 3D 포즈는 905f5ef3의 앱으로 찍었다. 배포한 c3a857cb와는 버튼의 낭독용 이름과 시험만 다르다.
- 35회차에도 있던 3D 포즈의 값은 35회차와 같고, SSIM이 0.0005보다 많이 떨어진 포즈는 없다. 새 포즈 8개는 SSIM 0.987, 구도 0.999, ΔE 0.74다. 조작판·메뉴 20개는 SSIM 0.991, 구도 0.997, ΔE 0.86으로 같다. 탈선 결과 창은 0.941이다. 비교 시각을 경광등이 바뀌지 않는 때로 옮겼으나 값은 거의 그대로다.
- 마우스·키보드와 손가락 비교를 새 시드 12개로 돌렸고 9호선 운행 두 개를 넣었다. 10개는 상태가 모두 웹과 같고 마우스·키보드 두 개가 다르다. 시드 282(메뉴)는 301단계 가운데 7단계에서 설정 창의 스크롤이 9픽셀 다르다. 시드 273(강남 출발, 820×560)은 6단계에서 열차 시간표의 목록 위치가 다르고, 그 때문에 같은 자리를 눌러 고른 열차도 다르다. 둘 다 다시 돌려도 같은 단계에서 같은 차이가 난다. 원인은 위 남은 차이의 시각 입력란과 운행 도표다. 조작판과 메뉴의 배치 코드는 이번에 바뀌지 않아 전부터 있던 차이로 본다.
- 35회차에 적은 탈선 순간의 한 프레임 120~150 ms는 차체가 다 만들어지기를 기다리는 재생 도구에서만 나온 값이다. 앱과 같은 조건에서는 Mac에서 23~30 ms다. 실제로 가장 느린 것은 결과 창이 뜨는 프레임으로 Mac에서 약 80 ms, iOS 시뮬레이터에서 약 105 ms이고 순간 목표 33 ms를 넘는다([측정](derailment.md)).
- README 화면은 다시 찍어 보니 35회차와 같아 그대로 두었다.
- 검사: 웹 시험 1,299개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 385개, macOS Release 빌드, iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·2개 건너뜀, iPad Pro 11 23개 통과), Debug의 웹 장면 시험(iPhone)과 통화 시험(두 기기) 통과. 배포 앱의 샌드박스 검사 통과. `check-msl.py`는 GPU 네 종의 파이프라인 474개씩에서 실패가 없다.
- `web-oracle` 구성의 시험, 내구 재생, 병합 뒤의 소리 대조, WASM 절차(`native/core` 변경 없음)는 실행하지 않았다. 시뮬레이터 시험에는 9호선 승강장과 탈선이 들어 있지 않다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 26("개인 테스트" 배정)과 macOS 2612211300(배정 안 함)을 올렸고 둘 다 `VALID`다.

### 37회차 (2026-12-22)

- 병합한 가지는 없다. `4a9ebd98..aee1e208`의 21개 커밋(역별·방향별 승강장 마감, 당산역 전용 모델, 금정 환승 승강장, 성수 고가, 출구와 차양, 방음벽)을 검증만 했다.
- 비교의 웹 기준을 905f5ef3에서 aee1e208로 올리고 웹 화면을 새로 찍었다. 새 기준에서 웹 화면이 눈에 띄게 달라진 포즈는 362개 중 112개이고, 앱도 같은 모습으로 달라졌다. 3D 포즈 342개(탈선 조작판 포함)의 평균은 SSIM 0.987, 구도 0.998, ΔE 0.80으로 36회차와 같다.
- 이 포즈에는 당산역 2호선 승강장·대합실·보행교, 금정역 승강장, 새 출구가 거의 들어 있지 않다. 새 모듈 가운데 당산, 금정, 출구는 이 커밋에서 웹과의 대조 시험이 없다. 시험과 포즈를 따로 추가하는 중이다.
- **찾은 결함(웹과 앱이 같음, 고치지 않음)**: 지상 승강장의 지붕 단면을 한 색으로 칠해, 사진에서 관찰한 밑면의 색이 지붕 윗면에도 나타난다. 노량진을 위에서 보면 지붕이 밝은 회색에서 짙은 갈색으로 바뀌었다(`drone-noryangjin`). 다른 지상역에 얼마나 있는지는 확인하지 않았다.
- 마우스·키보드 6개와 손가락 6개의 새 임의 조작 순서에서 웹과 앱이 모두 같았다. 36회차에 찾은 작은 차이 두 가지는 이 순서에 나오지 않았고 고친 것도 아니다.
- 검사: 웹 시험 1,372개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 390개, macOS Release 빌드, iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·6개 건너뜀, iPad Pro 11 23개 통과·4개 건너뜀), Debug의 웹 장면 시험(iPhone)과 통화 시험(두 기기) 통과. `check-msl.py`는 GPU 네 종의 파이프라인 474개씩에서 실패가 없다.
- `web-oracle` 구성의 시험, 내구 재생, 소리 대조, 첫 화면과 프레임 시간, WASM 절차(`native/core` 변경 없음)는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- 위의 결함과 진행 중인 검수 때문에 TestFlight에는 올리지 않았다. README 화면도 다시 찍지 않았다.

### 38회차 (2026-12-22)

- 37회차에 찾은 승강장 지붕의 결함을 웹과 이식에서 함께 고쳤다. 지붕 윗면은 원래 색이고, 사진에서 관찰한 천장색은 밑면에만 쓴다. 검암·운서·광교, 개화, 건대입구의 지붕은 면이 한 겹이라 안팎의 색이 같다.
- 당산·금정·출구 이식의 삼각함수와 반올림을 웹과 같게 맞추고 대조 사례를 추가했다. 모든 역 2,088곳과 출구 881곳의 도형이 웹과 비트까지 같다([이식 문서](station-port.md)).
- 김포공항역 9호선·공항철도 승강장의 안전문 구간을 200 m에서 역사 평면도의 165 m로 바꿨다. 안전문 바깥 대합실과 지하 3층 에스컬레이터 일부는 없다.
- 탈선 결과 창이 뜨는 프레임이 Mac에서 약 80 ms였던 것이 21~32 ms, iOS 시뮬레이터에서 약 105 ms였던 것이 29~38 ms가 됐다. 시뮬레이터에서는 목표 33 ms를 넘는 때가 있다. 결과 화면 24곳 모두에서 긴급차량이 보이고, 객실 안으로 들어오던 자갈과 울타리를 없앴다([탈선 연출](derailment.md)).
- 36회차에 찾은 조작의 차이 두 가지(시각 입력란의 스크롤, 멈춘 마우스 아래에서 열린 운행 도표)를 고쳤다.
- 비교의 웹 기준을 aee1e208에서 ad458d98로 올리고 웹 화면을 새로 찍었다. 당산·금정·김포공항·출구와 탈선의 비교 포즈 47개를 추가했다. 37회차에도 있던 3D 포즈 342개(탈선 조작판 포함)는 SSIM 0.987, 구도 0.998, ΔE 0.80으로 같다. 새 포즈 47개는 SSIM 0.987, 구도 0.999, ΔE 0.78이다. 조작판·메뉴 20개도 SSIM 0.991, 구도 0.997, ΔE 0.86으로 같다.
- 마우스·키보드 6개와 손가락 7개의 새 임의 조작 순서 가운데 12개는 웹과 앱이 모두 같았다. 가로 휴대폰의 9호선 운행 두 개는 조작 중 운행을 끝내 35단계와 56단계에서 멈췄다. 다른 하나는 시드 412(메뉴, 1024×700)로, 창보다 긴 설정 창에서 스크롤이 두 번 달랐다(위 남은 차이). 첫 차이 뒤로는 같은 자리를 눌러도 다른 스위치가 눌려 301단계 가운데 88단계만 같다. 이번에 바뀐 코드의 경로가 아니어서 전부터 있던 차이로 보며, 옛 실행 파일로 확인하지는 않았다.
- README의 화면 가운데 역 마감이 달라진 것을 다시 찍었다.
- 검사: 웹 시험 1,372개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 397개, macOS Release 빌드, iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·6개 건너뜀, iPad Pro 11 23개 통과·4개 건너뜀), Debug의 웹 장면 시험(iPhone)과 통화 시험(두 기기) 통과. 배포 앱의 샌드박스 검사 통과. `check-msl.py`는 GPU 네 종의 파이프라인 474개씩에서 실패가 없다.
- 역 마감과 출구가 늘어 당산 주행이 무거워졌다. 부하가 있는 기계에서 프레임당 명령어의 중앙값이 12.6에서 14.4백만으로, 최대 메모리가 1,782에서 2,014 MB로 늘었다(지붕을 고치기 전 코드). 부하 없는 프레임 시간은 재지 않았다.
- `web-oracle` 구성의 시험, 내구 재생, 병합 뒤의 소리 대조, WASM 절차(`native/core` 변경 없음)는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 27("개인 테스트" 배정)과 macOS 2612220407(배정 안 함)을 올렸고 둘 다 `VALID`다.

### 39회차 (2026-12-22)

- **34~38회차 배포본에 있던 결함을 고쳤다.** 1호선 백운역 뒤 네 선로 터널에서 땅(풀밭)이 달리는 선로를 132 m 덮었다. 땅을 오려 내는 폭이 넓은 터널보다 좁은 탓이었다. 중랑천과 한강 밑에서 강바닥이 터널 안에 들어와 있던 것도 함께 고쳤다. 38회차의 앱과 나란히 찍어 고쳐진 것을 확인했다.
- 터널 입구 뒤와 얕은 구간에서 내벽이 밖으로 드러나던 4.4 km에 흙 둑과 옹벽을 씌웠다. 모양은 추정이다. 분당선 압구정로데오의 레일 추정 높이를 12 m에서 8 m로 낮춰 터널이 한강 물 밑에 있다. 중랑천에서는 터널 입구에서 강까지 430 m뿐이라 노선의 구배 한도 안에서 물 밑으로 내릴 수 없어, 물 위의 콘크리트 상자로 남아 있다([선형](../seoul-alignment.md)).
- 긴 설정 창의 스크롤 두 가지, 포인터가 단추에 닿는 범위, 휴대폰 노선 단추의 누르는 범위를 웹과 맞췄다. 38회차에 적은 시드 412의 차이는 36회차의 앱으로 같은 기록을 재생해 전부터 있던 것임을 확인했고, 이번에 없어졌다.
- 당산역이 커지며 늘어난 메모리를 항목별로 쟀다. 제품 코드는 바꾸지 않았다([메모리](memory.md)).
- 비교의 웹 기준을 ad458d98에서 80712964로 올리고 웹 화면을 새로 찍었다. 38회차에도 있던 3D 포즈 389개의 평균은 SSIM 0.987, 구도 0.998, ΔE 0.80으로 같고 SSIM이 0.0005보다 많이 떨어진 포즈는 없다. 터널 덮개의 새 포즈 10개(`cover-*`)는 SSIM 0.985, 구도 0.999, ΔE 0.73이다. 조작판·메뉴 20개는 SSIM 0.991, 구도 0.997, ΔE 0.86, 탈선 결과 창은 0.937로 같다.
- 마우스·키보드 7개, 손가락 6개, 탈선 3개의 조작 순서 가운데 15개가 웹과 모두 같다. 나머지 하나(시드 501, 메뉴)는 301단계 중 한 단계에서 초점 테두리가 다르다. 38회차의 앱도 같으므로 전부터 있던 차이다(위 남은 차이).
- README 화면은 다시 찍어 보니 눈에 띄게 달라진 것이 없어 그대로 두었다.
- 검사: 웹 시험 1,373개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 402개, macOS Release 빌드, iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·2개 건너뜀, iPad Pro 11 23개 통과), Debug의 웹 장면 시험(iPhone)과 통화 시험(두 기기) 통과. 배포 앱의 샌드박스 검사 통과. `check-msl.py`는 GPU 네 종의 파이프라인 모두에서 실패가 없다. 전 계통 차량 공간 검사 114경로에는 전부터 문서에 있던 구로→가산 난간 2건만 남아 있다.
- 당산과 옥수의 주행 프레임을 역 마감 변경 전(4a9ebd98), 38회차, 39회차의 순서를 바꿔 가며 세 번씩 쟀다. 당산은 프레임당 명령어가 12.5에서 13.9백만으로 늘었으나 CPU의 95% 값은 4.8 ms로 목표 8 ms 안이다. GPU의 95% 값은 세 판 모두 10~11 ms로 같다. 다른 작업이 함께 돌아 조용한 기계의 값은 아니다([표](perf-native.md#역-마감-뒤의-당산과-옥수)).
- `web-oracle` 구성의 시험, 내구 재생, 소리 대조, WASM 절차(`native/core` 변경 없음)는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 28("개인 테스트" 배정)과 macOS 2612220620(배정 안 함)을 올렸고 둘 다 `VALID`다.

### 40회차 (2026-12-23)

- 분당선이 중랑천을 물 밑으로 지나게 했다. 39회차에는 구배 한도 때문에 내릴 수 없다고 적었으나, 원인은 분당선 왕십리의 레일이 나란한 중앙선보다 6.2 m 높게 잡힌 것이었다. 레일을 중앙선과 같은 22.3 m로 맞추고 30‰로 내려가 물 위의 콘크리트 상자가 없어졌다. 선로 밑에 깔리던 왕십리로는 경사로 위를 넘어간다. 종단 도면을 찾지 못해 레일 높이는 추정이다([선형](../seoul-alignment.md)).
- 웹에서 터널 덮개를 만들 때 도로와 측선을 찾는 방법을 바꿔 1호선의 가장 느린 칸이 17.7 ms에서 1.2 ms가 됐다. 그림은 같다.
- 앱이 낮과 밤의 하늘 가운데 보이는 쪽만 큐브로 두고, 쓰지 않는 하늘 텍스처를 놓는다. Mac의 Metal 텍스처가 579 MB에서 495 MB로 줄었다. 하늘이 바뀔 때는 새로 만드는 동안 잠깐 늘고, 놓은 쪽을 다시 올리는 작업이 한 프레임에 최대 25 ms 걸린 적이 있다. 부하가 큰 기계에서 잰 값이다([메모리](memory.md)).
- 비교의 웹 기준을 80712964에서 09da7206으로 올리고 웹 화면을 새로 찍었다. 웹 화면이 눈에 띄게 달라진 기존 포즈는 419개 중 `cover-jungnang` 하나다. 39회차에도 있던 3D 포즈 399개(탈선 조작판 포함)의 평균은 SSIM 0.987, 구도 0.998, ΔE 0.79로 같고, 0.0005보다 많이 달라진 포즈는 없다. 왕십리 경사로의 새 포즈 3개(`ramp-wangsimni*`)는 SSIM 0.985, 구도 0.999, ΔE 0.76이다. 조작판·메뉴 20개도 SSIM 0.991, 구도 0.997, ΔE 0.86으로 같다.
- 마우스·키보드 7개, 손가락 6개, 탈선 3개의 조작 순서가 모두 웹과 같다. 가로 휴대폰의 9호선 운행 하나와 분당선 왕십리 운행 하나는 조작 중 운행을 끝내 45단계와 179단계에서 멈췄다.
- 검사: 웹 시험 1,376개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 403개, macOS Release 빌드, iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개 통과·6개 건너뜀, iPad Pro 11 23개 통과·4개 건너뜀) 통과. `check-msl.py`는 GPU 네 종의 파이프라인 모두에서 실패가 없다.
- Debug의 웹 장면 시험과 통화 시험, `web-oracle` 구성의 시험, 내구 재생, 소리 대조, 프레임 시간, WASM 절차(`native/core` 변경 없음)는 실행하지 않았다. README 화면도 다시 찍지 않았다. 역 구조를 넣은 분당선 차량 공간 검사는 시간 제한에 걸려 결과가 없다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- **배포본에 남은 결함**: iPhone에서 안내방송이 나오지 않고, 다른 앱에 다녀온 뒤 열차 소리가 나지 않는다는 신고가 있다. 원인은 조사 중이고 이 회차에는 고치지 않았다.
- TestFlight 내부 테스트에 iOS 29("개인 테스트" 배정)와 macOS 2612221524(배정 안 함)를 올렸고 둘 다 `VALID`다.

### 41회차 (2026-12-23)

- 소리만 바꾼 회차다. 40회차에 적은 iPhone의 두 문제를 고치려고 했다. 웹 코드와 비교의 웹 기준(09da7206)은 그대로다.
- **안내방송이 자막으로만 나오던 문제**: 한 줄을 다 합성한 뒤에야 재생했고 1.8초 안에 시작하지 못하면 자막으로 넘어갔다. 이제 다음 역의 방송을 미리 합성하고, 늦으면 기다리며, 메모리 합성이 되지 않으면 시스템이 직접 읽는다([음향](audio.md)). 시뮬레이터에서 합성이 3초 걸리게 하면 고치기 전 코드는 한 줄도 말하지 못했고, 고친 뒤에는 3초, 10초, 무응답 모두에서 방송이 나온다.
- **다른 앱에 다녀온 뒤의 무음**: 돌아올 때마다 출력 장치를 새로 열고 오디오 세션을 다시 요청한다. 시뮬레이터에서는 고치기 전 코드로도 이 문제가 재현되지 않아 **원인은 추정이다.** 두 문제 모두 실제 iPhone에서 확인하지 않았다. 설정의 'FPS 표시'를 켜면 소리 상태가 함께 나온다.
- iOS의 새 소리 시험(`SoundTests`)은 iPhone 17 Pro와 iPad Pro 11에서 정차 중·주행 중·방송 중에 5초와 60초 다녀오기, 늦은 합성, 직접 재생을 통과했다. 통화 중의 복귀도 Debug로 두 기기에서 통과했다. iPhone의 '방송 중 60초'는 처음에 실패하고 다시 돌려 통과했다. 떠나는 사이에 줄이 끝까지 나와 시험이 기대한 '도중에 멈춤'이 아니었고, 그때도 돌아온 뒤 소리는 났다.
- 탈선 연출을 넣은 뒤로 `web-oracle` 구성이 빌드되지 않고, 웹 운행을 JavaScriptCore에서 녹음하지 못하던 것을 고쳤다. 소리 대조는 웹 쪽을 새로 녹음해 조작 8개 모두 다른 프레임이 0이다. 과속 탈선은 처음에 196프레임이 달랐다. 다른 값은 탈선한 시각 하나로, 웹이 보낸 값을 비교용 해독 코드가 읽지 않고 0으로 채운 탓이다. 믹서는 이 값을 쓰지 않아 비교에서 뺐고, 그 뒤 차이는 0이다. 탈선 프레임의 시각과 충격 목록은 웹과 같다. `web-oracle` 구성의 음향 시험 33개도 통과했다.
- `js/game`의 시험 두 개(`simulation.test.mjs`의 1호선 종각, 9호선 급행 가양)는 탈선할 때 `this.gaps is not iterable`로 실패한다. 비교용 코드이고 배포본에는 없다. 고치지 않았다.
- 화면 코드는 바뀌지 않아 일부만 비교했다. 앱 전체 20개, 탈선 조작판 3개, 3D 표본 41개의 지표가 40회차와 같다(최대 변화 0.000003). 앱 그림 64개 가운데 58개는 화소까지 같고 나머지 6개는 최대 4/255 다르다.
- 조작 비교는 새 시드 4개 중 3개가 웹과 같다. 휴대폰의 시드 713은 27단계부터 다르다. 시점 판을 바깥을 눌러 닫은 바로 그 순간에 '문 닫기'를 누르면 앱이 받지 않는다. 40회차의 앱도 같아 전부터 있던 차이다.
- 검사: 웹 시험 1,376개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 413개, macOS Release 빌드와 샌드박스 검사, iOS 시뮬레이터 Release 앱 시험(iPhone 17 Pro 21개, iPad Pro 11 23개), Debug의 웹 장면 시험(iPhone)과 통화 시험(두 기기), `check-msl.py` 통과.
- 나머지 3D 포즈, 탈선 조작 순서, 내구 재생, 프레임 시간, README 화면, WASM 절차(`native/core` 변경 없음)는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 30("개인 테스트" 배정)과 macOS 2612221810(배정 안 함)을 올렸고 둘 다 `VALID`다. 642dd629에서 만들었고, 그 뒤의 커밋은 대조 도구와 문서뿐이다.

### 42회차 (2026-12-23)

- **마지막부터 계속하기**: 운행 상태를 약 5초마다 저장해, 도중에 앱이 꺼져도 첫 화면의 '계속하기'로 이어 간다. 앱을 강제로 끝낸 뒤 다시 여는 검사에서 일시정지, 주행, 문이 열린 때, 날기 시점의 네 경우가 이어졌고, 마지막 저장은 길어야 끝나기 4.5초 전이었다. 운행을 나가거나 저장이 깨졌으면 단추가 없다([운행](saved-ride.md)).
- **걷기와 날기**: 자유 이동 시점을 걷기와 날기로 바꾸고, 계단으로 승강장과 거리를 드나들게 했다. 지하 대합실을 모두 만든 것은 아니며, 지도 자료에 출구가 없는 역 225곳의 출구 자리는 추정이다.
- **자막 스위치**를 설정에 더했다.
- **절개부의 땅**을 옹벽 높이까지 올렸다([선형](../seoul-alignment.md)). 병합한 직후에는 공항철도 디지털미디어시티 서쪽(`join-susaek`)에서 옹벽 없이 난간만 있는 구간까지 땅이 올라가, 난간 너머가 비고 측선이 묻혔다. 웹과 앱이 똑같이 틀려 지표에는 나타나지 않았고, 웹 화면을 40회차와 견주다 찾았다. 그 구간을 빼서 `join-susaek`은 40회차의 웹 화면과 같아졌다.
- 걷거나 날 때 화면을 두 번 두드리면 앱만 시점이 처음으로 돌아가던 것을 웹과 같게 했다.
- **비교**: 웹 기준을 22cf94c9로 올리고 웹 화면을 모두 새로 찍었다. 3D 포즈 414개의 평균은 SSIM 0.987, 구도 0.998, ΔE 0.79이고, 40회차와 공통인 402개의 평균은 그때와 같다. 새 12개(절개부 10개, 한양대 2개)는 SSIM 0.986, 구도 0.999, ΔE 0.77이다. 조작판·메뉴 20개(0.991, 0.997, 0.85)와 탈선 조작판 3개도 40회차 수준이다. 웹 화면이 눈에 띄게 달라진 기존 포즈 15개는 옹벽 옆의 땅, 사람 키로 내려온 걷기와 날기 시점, 설정 메뉴에서 나온 것이다.
- **조작 비교** 18개 순서 가운데 17개가 단계마다 웹과 같다. 나머지는 휴대폰에서 걷다가 객실로 바꾼 뒤 웹만 칸 선택 단추가 25px 밀리는 것으로, 웹 스타일의 결함이라 고치지 않았다. 비교 도구가 웹에서 걷기와 날기를 움직이지 않던 것도 고쳤다.
- **검사**: 웹 시험 1,408개, 웹 빌드, 앱과 하위 크레이트와 `seoul-port` 423개, macOS Release 빌드와 샌드박스 검사, iOS 시뮬레이터 Release 앱 시험과 소리 시험(iPhone 17 Pro, iPad Pro 11), Debug의 통화 시험(두 기기)과 웹 장면 시험(iPhone), `check-msl.py`(GPU 네 종) 통과. iPhone의 소리 시험 두 개는 처음에 실패했다. 하나는 시험이 바뀌는 상태 줄을 두 번 읽은 탓으로 보여 시험을 고쳤고, 하나는 다른 작업으로 기계가 바쁠 때 방송을 제때 만들지 못한 것이다. 부하가 내려간 뒤 둘 다 통과했다.
- **소리 대조**: 조작 8개를 대조 구성과 배포 구성으로 돌려 모두 다른 프레임이 0이다. `web-oracle` 구성의 음향 시험 33개도 통과했다.
- 돌아온 뒤 늦게 온 중단 알림의 시험은 건너뛰었다. 이 경우의 무음이 고쳐졌는지는 모른다. 내구 재생, 프레임 시간, 전 계통 차량 공간 검사, WASM 절차는 실행하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 31("개인 테스트" 배정)과 macOS 2612222151(배정 안 함)을 올렸고 둘 다 `VALID`다. 305db56a에서 만들었고, 그 뒤의 커밋은 문서와 사진뿐이다.

### 43회차 (2026-12-23)

- **역 마감과 배치**: 사진과 운전실 영상에 맞춘 역 마감(바닥, 벽, 기둥, 지붕, 역명판, 점자 블록)과 승강장 배치를 웹과 앱에 함께 넣었다. 상봉·외대앞·아산·배방·온양온천·탕정·신내·수원의 승강장, 용인경전철·김포골드라인·신분당선의 굴과 건넘선이 크게 달라졌다. 값에는 실측, 영상으로 추정한 것, 여러 역이 함께 쓰는 모델이 섞여 있다([역 이식](station-port.md)).
- **땅과 옹벽**: 깊은 터널 입구 앞에서 옹벽 뒷면이 드러나던 땅을 옹벽 높이까지 올리고, 절개지 역에서 옆 땅이 승강장을 덮지 않게 했다.
- **앱만 멈추던 자리 두 곳**을 배포 전에 찾아 고쳤다. 이촌과 서빙고의 덩굴 옹벽은 앱에 재질이 등록되지 않았고, 수원은 구내를 역보다 먼저 만들 때(수원에서 바로 시작할 때) 바닥 재질이 없었다. 웹은 마감 재질을 처음 찾을 때 등록하며 앱도 같게 했다. 지금까지의 대조 시험은 도형만 견주어 이 결함을 놓쳤다.
- **모든 자리를 만드는 시험**(`tests/every_place.rs`)을 더했다. 38개 계통 양방향 13,908곳에서 이어 달린 장면과 막 연 장면을 만들어 멈춘 곳이 없다. 급행 등 다른 정차 방식의 선로, 사고 장면, 걷기와 거리 출구, 밤과 날씨는 만들지 않는다([설명](rust-port.md)).
- **안내방송**: iOS가 음성 목록을 주지 않으면 자막만 나오던 것을, 2초 뒤부터 기본 음성으로 방송하게 했다. 시뮬레이터에서 목록을 막아 재현한 조건이며, 실제 iPhone에서 방송이 없던 원인인지는 모른다.
- 앱에 돌아와 첫 프레임 전에 '계속 운행'을 누르면 다시 멈추던 것을 고쳤다.
- **비교**: 웹 기준을 2385845e로 올리고 웹 화면을 모두 새로 찍었다. 3D 포즈 499개의 평균은 SSIM 0.987, 구도 0.998, ΔE 0.77이다. 42회차와 공통인 414개는 0.987, 0.998, 0.78이고, 새 85개는 0.987, 0.999, 0.74다. 조작판·메뉴 20개(0.991, 0.997, 0.85)와 탈선 조작판 3개는 42회차 수준이다. 새 웹 화면을 42회차 웹 화면과 견주어 달라진 곳이 모두 의도한 변경임을 눈으로 확인했다. 인천공항1터미널의 두 포즈는 카메라가 새로 세운 승강기 벽 속에 들어가 자리를 옮겼다.
- **조작 비교** 18개 순서가 모두 단계마다 웹과 같다. 42회차에 남았던 칸 선택 단추의 밀림은 웹 스타일을 고쳐 없앴다.
- **남은 결함**: 상봉·청평·가평에서는 계단을 끝까지 내려가면 출구가 아니라 역 아래 땅에 내려선다. 팔당도 같은 걷기 검사에 실패한다. 백운은 출구로 들어간 직후 돌아서면 바로 나가지 못한다. 상봉의 대피선과 능곡 부근에서 전차선 기둥이 옆 선로의 차량 공간에 최대 0.30 m 들어간다(운전하는 선로와는 겹치지 않음).
- **검사**: 웹 시험 1,612개, `audit-cuts` 전 노선(묻힌 역과 도로 0), 앱과 하위 크레이트와 `seoul-port`, 모든 선로 칸·표지의 전체 대조와 선로 검수, `check-msl.py`(GPU 네 종), macOS Release 빌드와 샌드박스 검사 통과. iOS 시뮬레이터는 iPhone 17 Pro와 iPad Pro 11에서 막 부팅한 뒤의 첫 시험으로 소리 시험을 돌리고, 이어서 Release 앱 시험, Debug의 통화·늦은 중단 알림 시험, 웹 장면 시험(iPhone)에서 실패가 없다(창 크기 시험 2개는 iPad에서만 돈다). 42회차에 건너뛴 늦은 중단 알림 시험도 두 기기에서 통과했다.
- 앱 시험 429개 가운데 2개가 처음에 실패했다. 하나는 AudioToolbox가 막 시작한 큐의 첫 버퍼(512프레임)를 드물게 건너뛰는 것으로, 앱 코드 없이 같은 큐만 쓰는 프로그램에서도 2,356번 가운데 한 번 나타났다. 첫 버퍼만 허용하고 중간의 빠짐은 여전히 실패하게 시험을 고쳐 2,000번 통과했다. 다른 하나는 역 대조의 웹 쪽이 Node의 메모리 한도 4 GB를 넘긴 것으로, 한도를 올린 뒤 모든 역이 웹과 같았다.
- **소리 대조**: 조작 8개를 대조 구성과 배포 구성으로 돌려 모두 다른 프레임이 0이다. `web-oracle` 구성의 음향 시험 35개도 통과했다.
- 상봉의 삼각형은 273.6만, 그리기는 822로 42회차(273만, 846)와 비슷하고 CPU 시간도 늘지 않았다. 다른 작업이 도는 중에 잰 값이다.
- 내구 재생, 급행 정차 방식의 전 계통 확인, 차량 공간 검사의 나머지 노선(최종 코드로는 8호선·1호선 연천~신창·수인분당선만 함), 전 노선 걷기 검사, 조용한 기계의 프레임 시간은 하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 32("개인 테스트" 배정)와 macOS 2612230347(배정 안 함)을 올렸고 둘 다 `VALID`다. 75642b3c에서 만들었고, 그 뒤의 커밋은 시험 코드와 문서, 사진뿐이다.

### 44회차 (2026-12-23)

- **대합실**: 공용 대합실을 놓은 역이 크게 늘었다. 계단을 걸어 오르내리면 개찰구와 안내판이 있는 층이 나온다. 부품과 배치는 여러 역이 함께 쓰는 모델이고, 역별 색과 기둥만 사진에 맞췄다([대합실](../seoul-concourse.md)). 1호선의 동두천·의정부·회룡·창동·녹천·월계·신이문·외대앞·구로·역곡·부천·제물포에는 아직 없다.
- **걷기**: 상봉·청평·가평에서 계단 끝이 역 아래 땅으로 떨어지던 것과 팔당·백운에서 막히던 것을 고쳤다. 승강장에서 대합실까지 걸어 보는 시험을 더했다.
- **역과 선로변**: 신도림 2호선과 신정지선 승강장, 합정·건대입구~자양·광운대~상봉의 선로 덮개, 출구 1,043곳의 추가와 수정, 지하역 둘레의 집 5만여 채를 웹과 앱에 함께 넣었다. 출구 자료는 1,103곳에서 1,991곳이 되었다. 지도 자료에 없는 출구의 자리는 추정이다.
- **선로**: 상봉 대피선과 능곡에서 전차선 기둥이 차량 공간에 들어가던 것을 고쳤다. 금정·한대앞·죽전·용인경전철의 분기기 소리를 그려진 선로에 맞췄다.
- 설정 맨 아래에 '문제 신고'를 넣었다. 앱 버전과 기기, 노선과 역, 시점을 채운 GitHub 이슈 작성 화면을 브라우저에서 연다.
- **앱만 멈추던 자리**를 배포 전에 찾아 고쳤다. 9호선 안내소 유리의 색 표기를 앱이 읽지 못해 여의도와 당산에서 멈췄고, 대합실 벽의 광고 그림이 등록되지 않아 백운에서 멈췄다. 43회차 배포본에는 없던 결함이다.
- **누르던 손가락을 놓치던 것**: 앱의 소리 상태 줄이 나타나며 배치가 다시 되면 화면 크기가 그대로인데도 누르고 있던 손가락이 풀렸다. '계속 운행'을 누른 순간과 겹치면 눌리지 않았다. 크기가 바뀔 때만 알리게 고쳤다. 전부터 있던 결함이다.
- **비교**: 웹 기준을 d0fe0465로 올리고 웹 화면을 모두 새로 찍었다. 3D 포즈 501개의 평균은 SSIM 0.987, 구도 0.998, ΔE 0.77이고, 43회차와 공통인 499개도 같은 값이다. 새 2개(대방 측선, 탈선 교각)는 0.988, 0.999, 0.81이다. 조작판·메뉴 20개(0.991, 0.997, 0.85)와 탈선 조작판 3개(0.969, 0.995, 0.97)는 43회차 수준이다. 새 웹 화면을 43회차 웹 화면과 견주어 달라진 곳이 의도한 변경임을 눈으로 확인했다.
- **조작 비교** 18개 순서가 모두 단계마다 웹과 같다.
- **모든 자리를 만드는 시험**에 정차 방식별 선로, 사고, 걷기와 거리 출구를 더해 네 시험이 되었다([설명](rust-port.md)). 38개 계통 양방향에서 역과 선로 13,908곳, 선로가 다른 열차 16,939곳, 사고 8,048번, 걷기와 거리 출구 26,348곳을 만들어 멈춘 곳이 없다.
- **검사**: 웹 시험 1,720개, 앱과 하위 크레이트 436개, 강제 종료 뒤 계속하기, 모든 선로 칸·표지의 전체 대조와 선로 검수, `check-msl.py`(GPU 네 종), macOS Release 빌드와 샌드박스 검사 통과. iOS 시뮬레이터는 iPhone 17 Pro와 iPad Pro 11에서 소리 시험, Release 앱 시험, Debug의 통화·늦은 중단 알림 시험, 웹 장면 시험(iPhone)을 통과했다(창 크기 시험 2개는 iPad에서만 돈다). iPhone에서 처음에 세 묶음이 실패했다. 하나는 위의 누름 결함이고, 둘은 시험 실행기가 뜨지 못하거나 도중에 꺼진 것으로 다시 돌려 통과했다.
- **소리 대조**: 분기기 운행을 더한 조작 9개를 대조 구성과 배포 구성으로 돌려 모두 다른 프레임이 0이다. `web-oracle` 구성의 음향 시험 35개도 통과했다.
- 바뀐 역 11개 포즈에서 신도림의 그리기 횟수가 8~11%, 상봉을 처음 열 때의 메모리가 16% 늘었다. 프레임 시간은 다른 작업이 도는 중이라 판단하지 않았다.
- 내구 재생, clippy, 차량 전체의 운행 검수(`audit-operations`), WASM 절차, 조용한 기계의 프레임 시간은 하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다.
- TestFlight 내부 테스트에 iOS 33("개인 테스트" 배정)과 macOS 2612231003(배정 안 함)을 올렸고 둘 다 `VALID`다. iOS는 f99402cc, macOS는 9899bce0에서 만들었다. 두 커밋의 차이는 iOS 화면 파일 하나뿐이고, 그 뒤의 커밋은 문서뿐이다.

### 45회차 (2026-12-24)

이번부터는 앱(Rust)만 고친다. 웹과 일부러 달라진 곳은 [목록](../web-port-list.md)에 적고, 대조 시험에서도 이름과 까닭을 적은 것만 뺀다.

- **금천구청~광명**: 상·하행과 지나가는 KTX가 지도 하나에서 나온 같은 선로를 쓴다([설명](../rail-map.md)). 광명 셔틀의 승강장을 실제 길이로 늘리고 4량이 서는 자리와 표지를 맞췄다. 광명역 구내의 여덟 선로를 이어 KTX가 승강장을 지나 터널로 들어가고, 역 양 끝의 하늘이 트인 구간과 터널 입구, 역 둘레를 새로 만들었다. 남쪽 입구의 모양과 높이는 추정이다.
- **독산·금천구청 계단**: 지도를 옮기며 드러난 계단에서 지붕의 골판과 전차선 빔에 머리가 걸려 끝까지 오르지 못했다. 1호선 계열의 외줄 기둥 지붕을 계단 위에서 열고 빔을 계단에서 끊었다. 역 34곳의 지붕이 바뀌었다. 독산 북쪽에는 계단을 두지 않았으며, 이것은 추정이다. 서동탄·평택·천안의 육교 옆에는 지붕에 작은 틈이 남았다.
- **빛과 바닥**: 바닥과 타일, 안전문 유리에 주변이 비친다. 해의 그림자가 멀리서도 끊기지 않고, 고가 상판과 이어 붙인 지붕도 그림자를 던진다. 풀밭과 벽돌, 보도블록의 색과 줄눈을 실제 크기로 고쳤다.
- **역과 승객**: 한양대역 승강장의 마감을 사진에 맞추고, 정차 위치 앞의 승강장 감시 모니터와 편성별 정차 표지를 놓았다. 승객의 손, 소매, 배낭, 신발이 더 자세하다.
- **소리**: 차 안의 낮은 울림과 정차 중 전기 소리를 새로 만들었다. 파일로만 검사했고 귀로 듣지 않았다.
- **화면**: FPS 표시에는 초당 장면 수만 나온다. 성능 수치는 설정 맨 아래 '개발자'의 디버그 모드에서 켠다. '문제 신고'의 공개 안내를 단추 안으로 옮겼다.
- **비교**: 3D 포즈 499개의 평균은 SSIM 0.954, 구도 0.960, ΔE 2.35다. 44회차(0.987, 0.998, 0.77)보다 웹과 멀어진 것은 위의 빛, 바닥 반사, 승객을 웹과 다르게 고쳤기 때문이며, 많이 바뀐 화면 96장을 44회차 화면과 나란히 놓고 보아 사라지거나 깨진 것이 없음을 확인했다. 앱 전체 20개는 0.984, 0.990, 1.12, 탈선 조작판 3개는 0.937, 0.961, 2.14다.
- **모양 지문**: 모든 역과 선로 칸 61,058개의 꼭짓점과 재질을 노선마다 지문으로 적어 고치기 전과 후를 견주는 시험을 더했다. 계단을 고친 뒤 달라진 것은 1호선 계열의 역 칸뿐이고 나머지 34개 계통은 같다.
- **모든 자리를 만드는 시험** 네 개를 38개 계통 양방향으로 돌려 멈춘 곳이 없다. 계단을 고친 뒤에는 모양이 바뀐 1호선 계열 네 계통을 다시 돌려 역시 없다.
- **계단**: 1호선 계열의 모든 역을 고치기 전과 후로 걸어 견주었다. 끝까지 걸을 수 없는 자리가 307곳에서 106곳으로 줄었고 새로 생긴 곳은 없다. 영등포·구로·가산디지털단지와 경인선 여러 역 등에 남은 106곳은 전부터 있던 것이다.
- **조작 비교** 18개 가운데 15개가 단계마다 웹과 같다. 나머지 셋은 설정에 '개발자' 칸이 늘어 줄이 밀린 탓이다. 그 가운데 태블릿 순서는 설정 안에서 누른 세 곳을 밀린 만큼 옮기면 301단계가 모두 같다.
- **검사**: 앱과 하위 크레이트 252개, 계단 수정 전의 `seoul-port`까지 더한 476개, 역 전체의 웹 대조, 강제 종료 뒤 계속하기, macOS Release 빌드와 샌드박스 검사가 통과했다. 계단을 고친 뒤에는 앱과 하위 크레이트 252개, 역 전체의 웹 대조, 모든 선로 칸과 표지의 대조, 캔버스 대조, 선로 검수, `check-msl.py`를 다시 돌려 통과했다. 이 대조에서는 일부러 바꾼 광명역 구내와 광운대~상봉의 벽돌집 여섯 채를 이름을 적어 뺐다. iOS 시뮬레이터는 계단을 고친 코드로 iPhone 17 Pro와 iPad Pro 11에서 소리 시험, Release 앱 시험, Debug의 통화 시험을 통과했다(창 크기 시험 2개는 iPad에서만 돈다). 늦은 중단 알림(두 기기), 화면 시험(`PictureTests`, `PortalTests`), 웹 장면(iPhone) 시험은 고치기 전 코드로만 통과했다.
- **소리 대조** 9개를 대조 구성과 배포 구성으로 돌려 모두 다른 프레임이 0이다. `web-oracle` 구성의 음향 시험 37개도 통과했다.
- iPad에서 시각 휠 시험이 처음 실패했다. 늘어난 설정 칸 때문에 휠이 떠 있는 동안 '완료'가 시트 아래로 가려진 것으로, 밀면 누를 수 있다. 시험이 먼저 시트를 밀게 고쳤다.
- 조용한 기계의 프레임 시간, 내구 재생, clippy, `audit-operations`는 하지 않았다. 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 보도의 보수 자국, 노량진 좌판 옆 쓰레기, 광운대~상봉 벽돌집의 벽돌은 그림으로 확인하지 못했다.
- TestFlight 내부 테스트에 iOS 34("개인 테스트" 배정)와 macOS 2612232012(배정 안 함)를 올렸고 둘 다 처리가 끝났다. 67b7cb54c에서 만들었고, 그 뒤의 커밋은 시험 코드와 문서, 사진뿐이다.

### 46회차 (2026-12-24)

웹과 견주지 않은 첫 회차다. 웹 코드는 돌리지 않았고 사진과 영상, 앱의 앞뒤 그림으로 판단했다.

- **지하 역**: 벽과 천장을 밝히고 안전문 유리 너머를 어둡게 했다. 역마다 다른 천장과 설비, 광택 바닥에 비친 등, 가상 광고와 노선도, 주의 표를 넣었다. 사진으로 확인하지 못한 역의 배치는 추정이다.
- **대합실**: 사진에서 읽은 가게와 기계, 개찰구 수, 안내판을 역마다 두었다. 청량리·수서·강동·광명사거리에 승강장에서 이어지는 대합실을 놓았다.
- **계단과 출구**: 이번 회차 안에서 고치기 전(862c3f374)과 후(eee3ba331)를 38개 계통 양방향으로 걸어 견주었다. 끝까지 걷지 못한 줄이 계단은 1,324에서 373으로, 출구는 295에서 64로 줄었다. 같은 자리를 여러 계통과 방향에서 센 수다. 새로 막힌 계단은 왕십리의 두 줄이고, 어정의 출구 하나는 전에는 들어가기에서, 지금은 나오기에서 막힌다. 막힌 줄만 세면 계단이 통째로 없어진 역을 놓쳐서 걸은 수도 견주게 했고, 이 비교로 신대방삼거리의 없어진 계단을 찾아 고쳤다.
- **땅**: 승강장 밑 대합실 위의 땅을 지붕 높이로 덮어 석계·신길·오빈의 구멍을 막았다.
- **안전문**: 열릴 때 문짝의 유리와 스티커가 객차 안으로 밀려 들어가던 것을 고쳤다. 모든 역에서 유리가 문짝과 함께 움직이는지 보는 시험(`tests/door_leaves.rs`)을 더했다.
- **선로변**: 방음벽과 담, 터널 입구, 깎은 비탈, 지상 역사의 정면을 영상과 사진에 맞췄다.
- **소리**: 열차 문 소리를 실제 녹음에 맞춰 새로 만들고, 추월하는 열차, 큰 다리, 비, 발소리와 거리·대합실 소리를 더했다. 파일로만 검사했고 귀로 듣지 않았다.
- **그림 확인**: 534자세를 찍어 앞의 코드와 견주고, 1% 넘게 바뀐 151장을 축소해 모두 보았다. 이상해 보인 것은 원본 크기로 다시 보았다.
- **앱 시험** 259개가 통과했다(18개 제외). `seoul-port`는 웹을 부르지 못하게 하고 돌려 203개가 통과, 43개가 실패했다. 실패한 43개는 웹 결과가 저장되지 않아 판정하지 못한 것과 그 여파다. 이 가운데 13개는 신호, 시각표, 선형, 선로변, 충돌처럼 사실을 보는 시험이다. 고치기 직전의 eee3ba331에서는 웹 대조가 섞인 채 앱 259개와 `seoul-port` 245개가 통과했다.
- **소리 대본** 9개가 저장해 둔 녹음과 같다. 일부러 앞당긴 문 닫힘 방송과 알림음은 이름을 적어 뺐다.
- **프레임과 메모리**: 45회차 앱과 번갈아 네 번씩 강남 객실과 승강장에서 쟀다. 다른 작업이 조금 섞인 기계다. GPU 중앙값은 45회차 12.1~12.6 ms, 46회차 11.5·11.9·12.4 ms이고 한 번은 30.7 ms였다. 그 한 번의 까닭은 모른다. 메모리 최대값의 평균은 1.85 GB에서 1.94 GB로 늘었다. 프레임 시간은 모든 일이 끝난 뒤 다시 잰다.
- **모든 자리를 만드는 시험**은 배포 구성으로 노선 시험을 38개 계통 양방향에서 돌렸다. 13908곳을 만들어 멈춘 곳이 없다. 사고는 1호선 본선·연천~신창, 2호선 본선, 경의중앙선, 경춘선, 자기부상의 여섯 계통에서 2128번 일으켜 실패가 없다. 나머지 32개 계통의 사고와, 급행 등 선로가 다른 열차의 시험은 46회차에서 돌리지 않았다.
- **iOS 시뮬레이터**: iPhone 17 Pro와 iPad Pro 11에서 소리 시험 6개씩, 조작 시험 18개(iPhone)와 20개(iPad), 통화 시험 2개씩이 통과했다. 창 크기 시험 2개는 iPad에서만 돌고, 문제 신고에서 돌아온 뒤와 늦은 중단 알림의 소리 시험은 두 기기에서 건너뛰었다.
- 실제 창, 실기기, 스피커 소리는 확인하지 않았다. 화면 시험(`PictureTests`, `PortalTests`), 내구 재생, `check-msl.py`는 최종 코드로 돌리지 않았다.
- **알려진 문제**: 구로·영등포·금정·노량진·용산·왕십리 등의 계단, 드나들 수 없는 출구 수십 곳, 용인경전철 지석~둔전 열두 역에서 계단 끝에 바닥이 없는 것이 남았다. 초월 굴 앞 비탈의 나무가 납작하고, 덕소 담의 자리와 인천2호선 안전문 노선도는 다시 보아야 한다.
- 앱은 3eec3b767의 코드로 만들었다. 보관본을 지은 5926e015f는 문서 사진과 비교 자세만 더한 커밋이다.
- TestFlight 내부 테스트에 iOS 35("개인 테스트" 배정)와 macOS 2612241004(배정 안 함)를 올렸고 둘 다 처리가 끝났다.

### 배포 빌드 46 (2026-12-26)

**전체 시험을 거치지 않은 중간판이다.** 배포 빌드 36~45도 같은 중간판이며, 전체 시험은 마지막 빌드에서 한다. 아래는 빌드 45(924ea8d64)와 견준 것이다.

- **역사**: 청량리, 왕십리, 상봉, 회기, 홍대입구역의 역사를 사진과 지도 윤곽에 맞춰 지었다. 1호선 지상역 대합실의 천장과 개찰구, 벽 색을 역별 사진에 맞췄다.
- **계단과 출구**: 수색, 디지털미디어시티, 서빙고, 응봉, 옥수의 계단이 이어진다. 출구 여덟 역을 걸어 견주니 막힌 자리가 15에서 6으로 줄었고 새로 막힌 곳은 없다. 남은 여섯은 합정, 등촌, 개화다.
- **선로변**: 옆 선로와 기지의 레일을 본선의 재료로 맞췄다. 강매 고가 밑의 벽, 능곡과 행신에서 열차 자리로 나오던 구조물, 이촌~옥수의 덤불을 치웠다. 춘천역을 섬 둘과 선로 넷으로 고쳤다.
- **승객**: 얼굴과 옷의 종류를 늘리고 9호선 대합실에 사람을 두었다.
- **앱과 하위 크레이트 시험** 302개가 통과했다(9개 제외).
- **`seoul-port`는 바뀐 곳의 시험만** 골라 돌렸다. 실패로 남은 것은 다음과 같다.
  - 열린 문 앞 14곳(논현, 광교, 삼가)에서 승강장 안쪽 1.2 m쯤에 선 것이 문 폭에 걸린다. 빌드 45 전의 기록과 줄까지 같다.
  - 옆 선로가 끊기는 세 곳(도봉산, 상봉 둘)도 전부터 있던 것이다.
  - 봉은사 대합실의 길 시험은 서 있는 승객에 닿아 실패한다. 벽에 막힌 곳은 없다.
  - 광장 하나가 시험의 크기 한도 260 m를 1.6 m 넘는다. 화면에는 영향이 없다.
- **차량 공간 시험**은 경의중앙선, 경춘선, 서해선의 일곱 계통이 최종 코드에서 통과했다. 바로 앞의 코드에서는 경춘선 광운대 계통이 신내와 망우 사이에서 실패했는데, 마지막에 합친 청량리·능곡의 고침으로 풀렸는지는 따로 가리지 않았다.
- **보이는 흠**: 청량리에서 1호선이 굴로 내려가는 비탈 옆에 하늘색 구멍이 있고, 능곡 남쪽에서 서해선 굴길이 흙에 덮여 레일이 보이지 않는다. 경의중앙선 하행의 강매 근처에는 분기기의 검은 막대가 옆 노반까지 길게 뻗은 곳(빌드 46에서 생김)이, 능곡 근처에는 선로 옆 바닥이 네모나게 꺼진 곳(전부터 있음)이 있다. 회기 역사 옆에는 흰 삼각 조각이 떠 보인다.
- **훑어보기**: 켜진 31개 계통을 1 km마다, 바뀐 열한 구간을 100 m마다 운전실에서 찍은 5,769장에서 앱이 꺼지거나 앞이 막힌 곳이 없다. 대부분 축소판으로 보아 작은 흠은 놓쳤을 수 있다.
- **춘천역 계단** 여덟 곳은 막히지 않는다. 출구를 걷는 시험은 올릴 때까지 끝나지 않았다.
- 실제 창, 실기기, 스피커 소리, 프레임 시간은 확인하지 않았다.
- 앱은 44dc2d70e의 코드로 만들었다. 그 뒤의 커밋은 README와 문서, 사진 찍는 스크립트뿐이다.
- TestFlight 내부 테스트에 iOS 46("개인 테스트" 배정)을 올렸고 처리가 끝났다. macOS는 이번에 올리지 않았다.

### 배포 빌드 47 (2026-12-26)

**전체 시험을 거치지 않은 중간판이다.** 아래는 빌드 46과 견준 것이다. 한 지도로 켜진 계통은 31개로 46과 같고, 1호선과 2호선은 아직 옛 지도를 쓴다.

- **다른 열차의 문**: 역에 선 다른 열차의 문과 안전문이 승강장 쪽에서 함께 열린다. 9호선 급행이 지나는 샛강, 사평, 송파나루, 삼성중앙, 삼전과 공항철도에서 비켜 선 일반열차도 같다. 급행이 지나는 역에서 선로 위에 서 있던 승객을 승강장으로 옮겼다.
- **승객**: 굴 안에서 얼굴과 손이 검게 보이던 것을 객실 등으로 비추게 했다.
- **김포공항역**: 9호선과 공항철도 승강장의 두 층이 에스컬레이터와 계단으로 이어진다.
- **운전**: 노치를 바꾸면 힘이 차종별로 추정한 시간에 걸쳐 바뀐다. 휴대폰 마스콘은 기본 140%이고 크기와 위치를 설정에서 고른다. 한 번에 당기면 B8에서 멎는다.
- **선로변과 대합실**: 능곡, 강매, 청량리, 백마 근처의 흠을 고치고, 용인경전철과 자기부상철도 역에 대합실을 두었다.
- **앱과 하위 크레이트 시험** 320개가 통과했다(10개 제외). 형 검사는 최종 코드에서 통과했다.
- **`seoul-port` 시험**은 마지막 문 고침들 앞의 코드에서 67개 통과, 7개 실패, 3개 제외다. 마지막 고침 뒤에는 문 시험만 다시 돌렸다. 9호선 시험은 통과했고, 전체 문 시험은 아래 네 곳 때문에 실패로 남았다. 최종 코드 전체로는 돌리지 않았다.
  - 용산과 불암산에서 열차 넷이 문을 닫고 20초 서 있다. 전부터 있던 것이다.
  - 열린 문 앞 14곳, K5005의 73.5 km, 양정의 늦은 완행, 환자 하차 30초도 전부터 있던 것이다.
  - 9호선 신논현에서 차량 공간이 2.3 cm 모자란다고 나온다. 시험의 짝짓기 잘못인지 가리는 중이다.
- **그림**: 객실 38계통의 역과 굴 76장, 가양과 샛강의 문 12장을 보았고 이상이 없다. 46처럼 전 계통을 1 km마다 훑지는 않았다.
- **보이는 흠**: 1호선 외대앞, 구로, 신도림, 동암, 부평, 개봉에서 반대 방향 열차가 승강장 반대쪽 문을 연다. 경춘선에서 본 청량리 근처에 하늘색 구멍이 있다. 2호선 순환 열차가 성수에서 운행을 끝내고, GTX-A의 가속이 느리며 맞은편 열차가 너무 잦다. 김포공항역 표지 두 곳에 평범한 노선 이름 대신 김포골드라인이 적혀 있다.
- 새 대합실은 김포공항역 말고는 걸어서 확인하지 않았다. 실제 창, 실기기, 스피커 소리, 프레임 시간도 확인하지 않았다.
- 앱은 5eb891af4의 코드로 만들었다. TestFlight 내부 테스트에 iOS 47("개인 테스트" 배정)을 올렸고 처리가 끝났다. macOS는 올리지 않았다.

### 배포 빌드 48 (2026-12-27)

**전체 시험을 거치지 않은 중간판이다.** 아래는 빌드 47과 견준 것이다. 한 지도로 켜진 계통은 31개로 47과 같고, 1호선과 2호선은 아직 옛 지도를 쓴다.

- **일반열차와 고속열차**: 청량리에 일반열차 승강장(7·8번)이 생기고, 서울역, 행신, 상봉, 안양, 평택지제에도 일반열차 승강장을 지었다. 동탄에서는 GTX와 고속열차가 한 승강장의 양쪽에 선다.
- **운행**: 2호선 순환 열차가 성수에서 끝나지 않는다. GTX-A, 신림선, 우이신설선이 시각표대로 다닌다. 굴의 저항을 반영한 가속은 GTX-A에만 적용했다. 9호선에도 적용했을 때 앞 열차와 겹쳤고, 까닭은 아직 모른다.
- **전차선**: 받침 사이에서 곧게 걸리고 구간이 바뀌는 자리에서 두 줄이 겹친다. 남영 옆 고가, 성수 분기, 용산, 영등포 구내는 아직 선로를 따라 휘어 있다.
- **조작**: 메뉴와 정차역 목록에서 고른 역으로 옮겨 가고, 뛰기 단추, 나는 속도, 이동 단추의 크기를 더했다. 손잡이 소리를 짧은 잡음으로 다시 만들었다.
- **지도와 역**: 김포공항, 가양, 염창의 승강장을 도면의 자리로 옮기고, 지상역 역명판과 큰길, 역 둘레의 동네를 사진과 자료에 맞췄다.
- **앱과 하위 크레이트 시험** 329개가 통과했다(10개 제외). 형 검사는 최종 앱 코드에서 통과했다. 앱 시험은 임진강행 문산 역사 하나를 빼기 바로 앞의 코드에서 돌렸다.
- **`seoul-port` 시험**은 묶음마다 필요한 것만 돌렸고 최종 코드 전체로는 돌리지 않았다. 47에서는 통과하고 48에서 실패하는 것은 다음과 같다.
  - 강촌과 김유정 사이의 굴 어귀에 전주 둘이 벽과 겹친다. 선로 밖이다.
  - 상봉의 경춘선 선로 옆에 신호가 없다.
  - 새 동네의 집 열 채가 물 위에, 한 채가 출구 앞에 있다.
  - 김포공항에서 9호선 2·3번, 공항철도 하행 1·4번 출구로 나오지 못한다. 다른 출구로는 나올 수 있다.
- **47에서 재지 않아 견줄 수 없는 실패**: GTX-A의 연신내~서울역은 시각표보다 27초 늦다. 1호선 유치선의 전선 가운데 전주 없이 끝나는 것이 있고, 강체 전차선의 이음 일부가 겹치지 않는다.
- **47에도 있는 실패**: 용산에서 효창공원앞 쪽 167 m에서 콘크리트가 레일 위 3.8 m 높이로 열차 자리에 0.80 m 들어온다(47은 0.75 m). 죽전, 금정, 용산의 선로 시험, 양정의 늦은 완행, 두 번 놓인 분기기, 1호선의 벽, 회기·부천종합운동장·원종·기흥의 계단.
- **그림**: 바뀐 역과 구간의 앞뒤 그림을 보았다. 전 계통을 1 km마다 훑지는 않았다.
- 경의중앙선, 경춘선, 서해선, 4호선, 7호선 등의 출구를 걷는 시험은 올릴 때까지 하지 않았다. 실제 창, 실기기, 스피커 소리, 프레임 시간도 확인하지 않았다.
- 앱은 8c49486d1의 코드로 만들었다. TestFlight에 iOS 48을 올렸다. 처리가 끝나 내부 그룹에 배정하고 테스트 내용을 넣었다. macOS는 올리지 않았다.

### 배포 빌드 49 (2026-12-27)

**전체 시험을 거치지 않은 중간판이다.** 아래는 빌드 48과 견준 것이다. 한 지도로 켜진 계통은 31개로 48과 같고, 1호선과 2호선은 아직 옛 지도를 쓴다.

- **문제 신고**: 설정과 일시 정지 메뉴에서 GitHub의 이슈 양식을 연다. 앱 번호, 노선, 역, 시점을 미리 채운다. 로그인한 화면에서 칸이 모두 채워지는지는 확인하지 않았다.
- **역**: 개찰구를 운영사마다 다시 만들고, 대합실과 승강장, 길가에 승강기를 놓았다. 3·5·6호선 역의 기둥, 벽, 안내판과 왕십리 수인분당선의 대합실, 김포공항 지하 1층의 벽을 더했다. 안양에 둘째 일반열차 승강장이 생겼다.
- **선로 둘레**: 자갈 가장자리의 붉은 갈색 띠를 없애고, 상록수 앞과 오목천~사리의 두 선로 사이를 메웠다. 전차선은 남영 옆 고가, 성수 분기, 용산, 영등포 구내에서도 받침 사이로 곧게 걸린다.
- **망우**는 48의 배선을 그대로 쓴다. 상행 승강장을 사진대로 바꾼 배치에서는 급행이 대피선에 선 완행과 같은 선로를 지나, 되돌렸다. 되돌린 코드에서 두 열차의 선로는 12.30 m 떨어진다.
- **마지막 앱 코드에서 돌린 것**: 형 검사, 추월과 간선열차 추월 시험, 망우의 출구와 계단 걷기가 통과했다. 선로를 견주는 시험은 용산 한 자리에서만 떨어지고, 47과 48에서도 같았다. 그림 20장을 보았다.
- **바로 앞 코드(작은 고침 몇 가지와 망우의 되돌림 전)에서 돌린 것**: 운행과 땅의 시험 429개 가운데 416개가 통과했다. 떨어진 13개 가운데 48에서 통과했던 것은 망우의 추월과 회기의 전차선 끝이고, 둘 다 고쳐 다시 통과했다. 왕십리, 김포공항, 청량리, 신내, 망우의 출구 228가지를 모두 걸었다.
- **앱과 하위 크레이트 시험**은 331개가 통과하고 둘이 떨어졌다. 하나는 시험을 돌린 폴더에 이슈 양식이 없던 탓이고, 하나는 여럿이 함께 돌 때만 떨어진다. 다시 돌린 결과는 아직 없다.
- **48에서는 통과하고 49에서 떨어지는 것**: 방화, 상일동, 상월곡, 봉화산과 3호선 지축 앞뒤, 경춘선 회기 쪽에서 옆 선로의 열차 자리에 물건이 들어온다. 타고 있는 열차의 선로는 비어 있다. 원종 계단 하나가 되돌아 걸을 때 막히고, 기흥 에버라인의 계단 하나는 가운데로 걸으면 막힌다.
- **남은 흠**: 능곡의 환승 계단이 벽에 막힌다고 나온다. 구로디지털단지 6번 출구 앞에 고가 기둥이 서 있다. 바닥에 비친 등에 점무늬가 보인다. 풍산과 백마 사이의 육교를 같은 자리에 두 번 그린다.
- 전 계통을 훑지 않았고, 실제 창, 실기기, 스피커 소리, 프레임 시간, 메모리는 확인하지 않았다.
- 앱은 3dc240c4c의 코드로 만들었다. TestFlight에 iOS 49를 올렸고, 처리가 끝나 내부 그룹에 배정하고 테스트 내용을 넣었다. macOS는 올리지 않았다.

### 배포 빌드 50 (2026-12-27)

**전체 시험을 거치지 않은 중간판이다.** 아래는 빌드 49와 견준 것이다. 1호선(서울 급행, 광명셔틀 포함)과 2호선(두 지선 포함)을 옮겨 38개 계통이 모두 한 지도를 쓴다.

- **1호선**: 서울역 지상의 급행 승강장, 남영과 용산 사이, 영등포 남쪽의 옆 선로, 구로의 갈림을 실제 배선에 맞췄다.
- **운행**: 6호선이 응암순환을 돌아 이어서 달리고, 직접 운전하면 응암에서 결과가 나온다.
- **열차와 역**: KTX, KTX-산천, KTX-이음, 무궁화호의 앞머리와 운전실, 객실을 고쳤다. 망우, 상봉, 청량리의 선로와 경전철, 경강선, 인천 1·2호선, 7·8호선 역을 사진에 맞췄다.
- **표지와 바닥**: 코레일 역 대합실 표지에 승강장 번호를 적고, 화살표를 계단 쪽에 맞췄다. 문 앞의 줄서기 표시를 바닥에 붙이고, 인천1호선 비상문 표지와 출구의 휠체어 안내판을 고쳤다.
- **마지막 앱 코드에서 돌린 것**: 형 검사와 앱 시험 338개가 통과했다(10개 제외). 승강장 승객, 땅, 광명셔틀을 뺀 1호선 세 계통의 걸림 시험도 통과했다. 1호선 급행의 운전대 그림 114장과 역, 출구, 선로 그림 58장, 성수 순환의 그림 17장을 보았다.
- **떨어진 시험**: 신호기 둘, 광명셔틀의 걸림(구로와 가산디지털단지 근처에서 0.2 m), 계통마다 둘레가 같은지 견주는 시험(261곳이 다름), 선로 자리를 10 m마다 견주는 표(가산디지털단지와 구로 사이의 약 15 m에서 서울 급행 장면에 옆 선로 하나가 빠짐), 타는 곳 표지의 화살표를 보는 시험(3·4호선 14개 역의 맞은편 표지가 행선이 다른 선로를 가리킴), 승강장 옆 선로의 자갈을 세는 시험(경춘선에서 두 선로가 자갈을 함께 쓰는 역이 하나도 없다고 나옴).
- **바로 앞 1호선 코드에서 떨어진 것**: 레일의 이음이 옆으로 2~7 cm 어긋난 곳이 다섯이다. 레일 위에 물체가 있다고 나온 10곳은 그림에서 물체가 보이지 않았다. 남영의 일곱은 유치선 끝의 차막이와 옹벽 속에 겹쳐 그린 선로이고, 용산의 셋은 까닭을 모른다.
- **남은 흠**: 병점, 광운대, 의정부, 양주에서 일부 열차가 실제와 다른 선로에 선다. 영등포와 용산의 일반열차 승강장에 승객이 없다. 2호선에서 내려다본 신도림에 1호선 승강장 지붕과 역사가 없다. 상봉의 일반열차 승강장 남쪽 면이 실제와 다르다. 야목의 측선에 전철주가 서 있다.
- 올릴 때까지 전체 시험은 끝나지 않았다. 실제 창, 실기기, 스피커 소리, 프레임 시간, 메모리는 확인하지 않았다.
- 앱은 7b27eee31의 코드로 만들었다. TestFlight에 iOS 50을 내부 테스트용으로 올렸고, 처리가 끝나 내부 그룹에 배정하고 테스트 내용을 넣었다. macOS는 올리지 않았다.
