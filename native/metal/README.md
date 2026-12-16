# 서울 지하철 시뮬레이터 · macOS Metal

macOS에서 Rust와 winit으로 창을 열고 wgpu의 Metal 백엔드로 그리는 직접 운전용 프로그램입니다. 웹판과 선형·정차역, 노치 전환 규칙, 종방향 가감속 계산을 공유합니다. 실행 중에는 브라우저나 Node.js가 필요하지 않습니다.

## 시작하기

경의중앙선 본선(`Kc`, 망우~지평)과 경부선(`K1S`, 구로~천안 / `K1D`, 구로~병점)에서는 기관차와 컨테이너 화차 14량이 반대편 선로를 따라갑니다. 게임 시각 기준 20분 간격, 초속 17m로 설정한 배경 교통이며 실제 운행표·배선·신호 연동을 재현하지 않습니다. `--route Kc --station 덕소 --time 12:00 --seconds 5 --view front`로 확인할 수 있습니다.

객실에서 앞을 보려면 `--view saloon --yaw 180`을 사용합니다. 신분당선과 우이신설선은 전방 창을 열어 두었고, 나머지는 기본적으로 운전실 격벽을 사용합니다. 다른 무인운전 차종과 편성별 문 형상은 아직 구분하지 않았습니다.

메뉴·주행 안내와 운전대 글자는 Pretendard Medium/Bold, 서울 지하철 역명판은 서울남산체, 코레일 구간 역명판은 코레일체를 우선 사용합니다. `~/Library/Fonts` 또는 `/Library/Fonts`의 설치된 TTF를 읽으며 앱에 글꼴 파일을 포함하지 않습니다. 전용 서체가 없으면 UI 서체로, Pretendard도 없으면 macOS 기본 한글 서체로 표시합니다.

저장소 루트에서 실행합니다. Metal을 지원하는 Mac, Xcode 명령줄 도구, rustup의 stable 도구 모음, TypeScript를 직접 읽을 수 있는 Node.js 22.18 이상과 저장소의 npm 의존성이 필요합니다. Cargo 의존성은 최초 빌드 때 내려받습니다.

```sh
./native/metal/scripts/run.sh
./native/metal/scripts/run.sh --menu
./native/metal/scripts/run.sh --list
./native/metal/scripts/run.sh --route K1 --station 용산 --direction 1 --view cab
./native/metal/scripts/run.sh --route K7 --station 자양 --offset 360 --view front --night
```

기본 위치는 3호선 옥수역 오금 방향입니다. 처음에는 문이 닫혀 있고 역전기는 전진에 있습니다. **0.8초 동안 출발 부저가 울린 뒤** W를 눌러 가속합니다. N으로 역행을 멈추고 S로 제동합니다. 부저가 끝나기 전에 누른 W·Z·F는 예약되지 않으므로 키를 떼고 다시 누르세요.

기본은 수동 출입문입니다. 정차역 중심에서 앞뒤 1.25m 이내에 완전히 멈춘 뒤 Space로 문을 열고 닫습니다. X로 자동 출입문을 켜면 완전히 정차했을 때 같은 허용 범위에서 문이 열리고 8.5초 뒤 닫힙니다. Space로 먼저 닫으면 자동 모드가 유지됩니다. 닫힌 문을 Space로 다시 열면 수동 모드로 전환됩니다. 문이 닫힐 때마다 출발 부저가 끝날 때까지 역행이 차단됩니다. 정차 위치는 실제 감속으로 멈춘 지점에 유지되고, 출입문 동작과 부저는 수동 운전의 제동 노치와 역전기 위치를 바꾸지 않습니다.

Tab으로 **운행 선택**을 열고 ← →로 계통, V로 반대 방향, ↑ ↓로 출발역을 고릅니다. Enter로 출발하거나 Esc로 기존 운전을 이어갑니다. 통과역과 종점은 메뉴에서 출발역으로 선택되지 않습니다. 진행 방향 자체를 바꾸는 것과 지금 타고 있는 선로에서 후진하는 것은 별개입니다.

운행 선택에서 **출발 시각**을 네 자리로 입력합니다. 예를 들어 `0745`는 오전 7시 45분입니다. H와 J로 한 시간씩, K와 L로 1분씩 앞뒤로 조절하거나 시각 옆 버튼을 누르세요. 기본은 12:00이며 계통이나 방향을 바꿔도 선택한 시각과 마우스 설정을 유지합니다. Enter로 적용하고 Esc로 취소합니다. 주행 중 시계는 정차 중에도 진행하고 일시정지·도움말·운행 선택 중에는 멈춥니다. 해의 방향과 하늘색, 그림자, 낮과 밤의 밝기는 춘분 무렵을 가정한 게임 시계에 따라 변합니다.

루트에서 `native/package-metal.sh`를 실행하면 지형·도로·건물 등 구동 자료를 포함한 `native/metal/target/release/SeoulMetal.app`을 만듭니다. 로컬 임시 서명 앱입니다. 별도 개발 서버 없이 Finder로 열 수 있습니다.

### 한양대역 기준 장면

기존 WebKit 앱(`SeoulSubway.app`)과 별도인 **SeoulMetal.app**을 사용하세요. 저장소 루트에서 다음 명령으로 패키지를 검사하고 한양대역에서 시작할 수 있습니다.

```sh
native/package-metal.sh --smoke-test
open native/metal/target/release/SeoulMetal.app --args --route K2 --station 한양대 --direction -1 --time 08:07
```

한양대역에서는 왕십리로 쪽 창문과 교정 쪽 타일 벽, 북쪽 터널과 남쪽 고가를 구분했습니다. 한양대역과 안산의 한대앞역은 다른 역입니다. [실제 역 참고 자료와 추정 범위](../../public/licenses/seoul.md#2호선-한양대역)를 참조하세요.

| 실사 · 2018년 9월 16일 | Metal 렌더링 · 같은 구도를 추정한 장면 |
| --- | --- |
| ![LERK 촬영, 한양대역 승강장](../../docs/images/seoul/metal/lerk-hanyang-2018.jpg) | ![한양대역 승강장 네이티브 렌더링](../../docs/images/seoul/metal/hanyang-platform.jpg) |

왼쪽은 [LERK의 사진](https://commons.wikimedia.org/wiki/File:Seoul-metro-209-Hanyang-university-station-platform-20180916-095226.jpg)을 1440×810으로 축소해 다시 인코딩한 것입니다([CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)). 사진은 비교에만 사용하며 게임에 포함하지 않습니다. 오른쪽은 3D 모델로 그린 화면입니다. 카메라의 위치·화각, 마감재와 조명, 시설물 치수는 추정값입니다.

저장소 루트에서 다음과 같이 재현합니다. 비교 도구는 두 영상을 같은 크기의 sRGB로 변환해 구역별 채널 절대오차, 평균 색상과 명암을 출력합니다. 수치가 비슷해도 문자, 반사, 사람과 물체의 배치는 눈으로 별도 확인해야 합니다.

```sh
(cd native/metal && cargo build --release --locked)
native/metal/scripts/hanyang-photo.sh
swift native/metal/scripts/compare-hanyang.swift \
  docs/images/seoul/metal/lerk-hanyang-2018.jpg \
  native/metal/target/hanyang-photo.png
```

게임에서 `6`키를 누르거나 `--route K2 --station 한양대 --view platform --time 09:52`로 시작하면 같은 위치에서 열차를 볼 수 있습니다. 정차역을 벗어나면 외부 추적 시점으로 바뀝니다. 비교용 스크립트는 열차를 역 밖으로 옮기고 `--eye`, `--look-at`(월드 좌표, m), `--fov`(수직 화각, 도)로 카메라를 고정합니다.

빌드 때 `scripts/hanyang.mjs`가 웹판의 지형·역사·건물 경계 계산을 사용해 양방향 단면과 교정 지도를 내보냅니다. `scripts/commuters.mjs`는 공용 승객 모델을, `scripts/environment.mjs`와 `build.rs`는 [Poly Haven 재질과 환경광](../../public/licenses/data.md)을 GPU용으로 변환합니다. 실행 파일에는 변환된 자료가 들어가며 JavaScript 런타임은 필요 없습니다.

## 조작

| 키 | 동작 |
| --- | --- |
| W / S | 제동 8단부터 중립을 거쳐 역행 5단까지 한 단계씩 가속·제동 |
| Z / A / Q | 역행 쪽 한 단계 / 중립 쪽 한 단계 / 제동 쪽 한 단계 |
| , / . | 제동 완해 / 제동 투입 |
| N | 중립 |
| 1 또는 숫자패드 1 | 비상제동. B와 슬래시도 사용 가능 |
| ↑ / ↓ | 정차하고 노치를 N에 둔 뒤 전진·중립·후진을 한 단계씩 전환 |
| `[` / `\` / `]` | 정차 및 노치 N에서 전진 / 중립 / 후진 직접 선택 |
| X | 자동·수동 출입문 전환 |
| Space 또는 D | 정차 시 문 열기·닫기. 자동 모드에서 수동 재개방하면 수동으로 전환 |
| 2 / 3 / 4 / 5 / 6 / 7 | 운전실 / 전방 / 외부 추적 / 드론 추적 / 승강장 / 객실. 숫자패드도 사용 가능 |
| ← → / Shift + ↑ ↓ | 좌우·상하 시선 회전 |
| Y | 마우스 따라보기 켜기·끄기. 기본은 꺼짐이며 운행 선택에서도 설정 가능 |
| 마우스 드래그 / 휠 | 시선 회전 / 시야각 조절 |
| Page Up / Page Down / R | 운전실 앞 / 뒤 이동, Shift와 함께 높이 조절 / 현재 시점 초기화 |
| U / O / L | 전조등 / 안개등 / 주야간 전환 |
| P / H / F3 / M | 일시정지 / 운전 안내 표시 / FPS / 음소거 |
| F | 지원 계통에서 다음 정차역까지 ATO 운전 또는 해제 |
| Tab / F1 | 운행 선택 / 조작 도움말 |

기본 수인분당선처럼 손잡이가 분리된 차량에서는 Q가 중립에서 멈추며 제동 중 Z로 제동이 풀리지 않습니다. 쉼표와 마침표로 제동을 조작하거나 W와 S를 사용합니다. 노치 키는 310ms 이후 135ms 간격으로 반복됩니다. Mac 키보드에 따라 기능 키와 Page Up·Down은 Fn 조합이 필요합니다.

마우스 따라보기를 켜면 버튼을 누르지 않아도 커서가 화면 중심에서 벗어나는 정도에 따라 시선이 부드럽게 이동합니다. R로 시선을 초기화합니다. L은 현재 시계를 12시간 이동하며 선택한 출발 시각은 유지합니다.

후진은 재정차를 위해 최고 5km/h로 제한합니다. 정차 위치를 지날 때도 직접 제동해야 합니다. 운행 계통을 반대로 바꾸려면 Tab에서 V를 누르세요. 운전실에서 Shift와 휠을 같이 사용해도 앞뒤로 움직입니다.

### 한 정차역 자동운전

지원 계통에서는 정차 후 역전기 전진, 출입문 닫힘, 노치 N을 확인하고 출발 부저가 끝난 뒤 F를 누르세요. 2호선은 실증 운전을 가정합니다. 급행은 통과역을 건너뛰고 다음 정차역에서 멈춥니다. 정차 후 문은 선택한 출입문 모드에 따라 작동합니다. F를 다시 누르거나 노치를 조작하면 직접 운전으로 전환합니다. 네이티브판은 역까지 남은 거리와 앞 구간의 제한속도, 구배를 바탕으로 속도를 조절합니다. 시각표에 맞춰 출발 시각을 기다리는 기능은 웹판에서 이용하세요.

### 음향과 안내

48kHz 스테레오 구동음·제동음과 출입문 경고음은 Rust에서 합성합니다. 녹음에서 확인한 대역과 추정치는 [편성별 구동음](../../docs/traction.md)을 참고하세요. 웹판과 합성 방식과 음색이 일부 다릅니다. 안내 문안은 웹판의 출발·접근 안내를 공유하며 macOS에서 한국어와 영어 음성을 각각 찾아 재생합니다. 설치되지 않은 언어의 음성은 생략합니다. M은 합성음과 안내를 함께 켜거나 끕니다.

## 명령줄과 검사

`--list`에서 계통 코드와 정방향 시종점을 확인합니다. `--direction -1`은 반대 방향입니다. `--station`은 역명 또는 역 번호입니다. `--offset`은 선택한 역에서 운행 방향을 따라 이동하는 거리(m)입니다. `--view`는 `cab`, `front`, `chase`, `drone`, `platform`, `saloon`을 지원합니다. `--yaw`와 `--pitch`는 기본 시선에서 회전할 각도(°)입니다.

`./scripts/check-fleet.sh K1 K2 Ko Kp`는 차량 측면·하부·객실을 `target/check/fleet/`에 캡처합니다. `./scripts/refresh-readme.sh`는 출시 빌드와 검사를 거쳐 두 README의 Metal 화면만 갱신합니다. ImageMagick과 Python 3가 필요합니다. 실사 기준 사진은 교체하지 않습니다.

[전 역 검토 기록](../../docs/seoul-station-audit.md)과 같은 주간 화면을 만들려면 `native/metal`에서 다음을 실행합니다. 두 번째 명령은 Pillow가 설치된 Python 3와 macOS의 Apple SD 산돌고딕 Neo를 사용합니다. 목록에서 역을 클릭하면 512×288 원본을 엽니다.

```sh
cargo test --release --locked --offline metal_station_audit -- --ignored --nocapture
python3 scripts/station-sheets.py
open target/check/stations/sheets/index.html
```

```sh
cd native/metal
cargo test --release --locked
./scripts/check.sh
WINDOW_TEST=1 ./scripts/check.sh
./scripts/check-realism.sh
target/release/seoul-metal --route K2 --station 한양대 --view front --offset -65 --speed 28 --time 08:07 --frames 180
target/release/seoul-metal --route K3 --station 옥수 --notch 5 --seconds 22 --capture target/oksu.png
target/release/seoul-metal --route K1 --station 용산 --offset 1400 --hide-hud --view drone --capture target/hangang.png
```

`--time 07:45`는 시작 시각을 지정합니다. `--night`는 22:00으로 시작합니다. `--ato`는 지원 역에서 자동운전을 시작합니다. 캡처·프레임 검사와 초기 속도·시간·ATO를 지정한 재현은 첫 출발 부저 0.8초를 미리 경과시킨 상태에서 시작합니다. `--mute`는 소리를 끕니다. `--capture`와 `--frames` 검사는 무음입니다. `--capture`는 같은 Metal 렌더러로 1440×810 PNG를 저장합니다. `--speed`로 초기 속도(km/h), `--notch`로 초기 노치(-9~5), `--seconds`로 렌더링 전 물리 연산 시간을 지정합니다. `--frames 120`은 실제 창에서 120프레임 후 종료합니다.

일반 단위 시험은 선형·역 선택과 노치 반복, 출입문, 정차·후진, 시점·등화, 유휴 상태를 검사합니다. `check.sh`는 Metal 기기에서 38개 계통의 정방향 주간과 반대 방향 야간마다 P5로 22초 가속한 뒤 화면을 그립니다. `target/check/routes/`에 76장을, `target/check/`에 대표 시점들을 저장합니다. `WINDOW_TEST=1`이면 창을 열어 추가로 실행합니다. 렌더 성공 검사는 구간별 육안 검수와 구분됩니다.

`check-realism.sh`는 `check.sh`로 만든 출시 바이너리에서 한양대역 양방향·승강장·주야간과 옥수역 등 13장을 `target/realism/`에 저장합니다. 승강장에서 정차한 열차를 정면으로 바라보는 장면과 북쪽을 향한 장면도 포함합니다. Swift와 ImageIO로 PNG 크기, 명암과 장면 간 차이를 검사합니다. 같은 구도에서 실사와 얼마나 가까운지 판정하는 검사는 아닙니다. `--frames`의 p50·p95는 첫 10개 간격을 제외한 화면 갱신 시작 시각 간 차이입니다. GPU 실행 시간이나 최소 보장 FPS가 아닙니다.

## 데이터와 구현 범위

- 빌드할 때 `scripts/routes.mjs`가 [서울 노선 데이터](../../public/data/seoul.json)와 웹판의 Course·운행계획을 읽어 양방향 선형을 4m 간격으로 표본화합니다. 구배·캔트·궤도 간격·터널·제한속도와 역 위치를 실행 파일에 포함합니다. 웹판의 노치 규칙도 이때 변환합니다. 주행 물리에는 [공유 Rust 모듈](../core)을 씁니다.
- 실행 중 `public/data/`의 `seoul-buildings.bin`, `seoul-cover.bin`, `seoul-dem.bin`, `seoul-hills.bin`, `seoul-han-water.bin`, `seoul-infill.bin`, `seoul-streets.bin`, `seoul-yards.bin`을 읽습니다. `SEOUL_DATA`를 설정하면 해당 폴더를 먼저 사용합니다. 앱 번들은 `Contents/Resources/data/`를 사용합니다. 글꼴은 macOS 시스템 한글 글꼴을 읽습니다. [자료 출처와 라이선스](../../public/licenses/seoul.md)를 참조하세요.
- 주행 위치 주변 약 2.2km의 지형과 구조물을 이동하면서 백그라운드에서 갱신합니다. 원경 지형은 128m 격자로 약 12km까지 이어지고 한양대 교정은 2m 격자를 사용합니다. 수목은 웹판의 투명 이미지 4종을 사용합니다. 드론은 열차를 따라갑니다.
- 실내외 HDR 환경광, 근거리·원거리 햇빛과 전조등 그림자, 4배 멀티샘플링, 화면 깊이를 이용한 접촉 음영과 노출 보정을 적용합니다. 바닥의 조명 반사와 유리·수면 반사는 조명 위치와 환경 지도로 근사하며 화면 속 사람이나 물체가 그대로 비치는 방식은 아닙니다. 안내 UI는 후처리 뒤에 그립니다.
- 상대식 복선 승강장에 시각에 따라 대기 승객을 배치하고 고개와 무게중심을 움직입니다. 정차 상태에서 창에 포커스가 있고 대기 승객을 표시할 때는 초당 최대 약 15회, 그 외 유휴 상태에서는 초 단위로 갱신합니다. FPS 표시와 프레임 검사는 연속 렌더링합니다.
- 차량과 선로 주변은 계통별 데이터를 적용한 공용 형상과 일부 개별 구조물을 사용합니다. 건물 입면과 교각·가선·신호의 위치에는 추정이 포함됩니다. 역이나 터널 입구에서 지형과 구조물이 겹치거나 외부 카메라가 구조물을 통과할 수 있습니다.
- 네이티브판의 운전 범위는 한 편성의 직접 운전과 한 정차역 ATO입니다. 객실 시점은 첫 번째 차량에 고정됩니다. 웹판의 시각표 기반 주변 열차와 신호 연동, 승하차, 섬식·단선 승강장 대기 승객, 차량 선택, 기상 변화는 포함하지 않습니다. 신호와 기기 표시는 게임용 모사입니다. DLSS나 하드웨어 레이 트레이싱은 사용하지 않습니다.
